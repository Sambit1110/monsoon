//! Turns Monsoon source text into tokens, with indentation as indent/dedent.

use crate::errors::{
    AREA_EMPTY, AREA_NAME, MAP_CHAR, MAP_DIGIT, MAP_EMPTY, MAP_HASH, MAP_ROW_INDENT, MAP_TWO, MonsoonError,
};
use crate::habits::{find_habit, is_combining_mark};
use crate::tokens::{Token, TokenKind, is_keyword};

const MIXED: &str =
    "This line mixes tabs and spaces at the start. Indent with only spaces or only tabs.";
const NAMES: &str = "uses letters Monsoon doesn't allow in names. Names use English letters, digits and `_`, like `score` or `player_2`.";

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '“' | '”')
}

fn is_symbol(c: char) -> bool {
    matches!(c, '+' | '-' | '*' | '/' | '(' | ')' | ',' | '=')
}

/// Space separators (Unicode `Zs`) become a plain space.
fn is_space_separator(c: char) -> bool {
    matches!(
        c as u32,
        0x20 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x202F | 0x205F | 0x3000
    )
}

/// Characters you can't see: format, control, and line/paragraph separators.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c as u32,
            0xAD | 0x600..=0x605
                | 0x61C
                | 0x6DD
                | 0x70F
                | 0x8E2
                | 0x180E
                | 0x200B..=0x200F
                | 0x202A..=0x202E
                | 0x2060..=0x2064
                | 0x2066..=0x206F
                | 0xFEFF
                | 0xFFF9..=0xFFFB
                | 0x110BD
                | 0x110CD
                | 0x13430..=0x1343F
                | 0x1BCA0..=0x1BCA3
                | 0x1D173..=0x1D17A
                | 0xE0001
                | 0xE0020..=0xE007F
                | 0x2028
                | 0x2029
        )
}

fn is_word_part(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || is_combining_mark(c)
}

struct Level {
    width: usize,
    ch: Option<char>,
}

fn tok(kind: TokenKind, value: impl Into<String>, line: usize) -> Token {
    Token {
        kind,
        value: value.into(),
        line,
    }
}

/// A map being read: the line `world` is on, how far rows are indented, and how many rows so far.
struct MapState {
    /// True for an `area` (digits are doors), false for the `world`.
    area: bool,
    line: usize,
    edge: Option<usize>,
    rows: usize,
}

/// Check one row of a map (already cut at the map's left edge), reporting the first bad character.
fn check_map_row(text: &str, row: usize, line: usize, doors: bool) -> Result<(), MonsoonError> {
    for c in text.chars() {
        let message = match c {
            ' ' | '.' => continue,
            '#' => MAP_HASH,
            '0'..='9' if doors => continue,
            '0'..='9' => MAP_DIGIT,
            c if c.is_ascii_graphic() => continue,
            _ => MAP_CHAR,
        };
        let shown = if c == '\t' { "tab".to_string() } else { c.to_string() };
        return Err(MonsoonError::new(
            line,
            message.replace("{row}", &row.to_string()).replace("{c}", &shown),
        ));
    }
    Ok(())
}

/// The first character of a legend line like `@ is hero`: a symbol or digit at the left edge,
/// then ` is `. Letters stay ordinary names; the parser reads those.
fn legend_char(rest: &str) -> Option<char> {
    let c = rest.chars().next()?;
    if !c.is_ascii_graphic() || c.is_ascii_alphabetic() || c == '#' {
        return None;
    }
    let after = rest[1..].strip_prefix(' ')?.trim_start();
    let is = after.get(..2)?;
    let end_ok = after[2..].chars().next().is_none_or(|n| n == ' ');
    (is.eq_ignore_ascii_case("is") && end_ok).then_some(c)
}

fn empty_map(area: bool) -> &'static str {
    if area { AREA_EMPTY } else { MAP_EMPTY }
}

/// The name in an `area NAME` line, if the line's first word is exactly `area` and a name-like
/// word follows. A line like that which isn't `area` and one ordinary name is an error. When
/// something else follows (`=`, `+`, a number, nothing), it isn't an area line: the parser gives
/// the usual error for a Monsoon word.
fn area_line(text: &str, line: usize) -> Result<Option<String>, MonsoonError> {
    let mut words = text.split_whitespace();
    if words.next() != Some("area") {
        return Ok(None);
    }
    let name_like = |w: &str| w.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_');
    let name = match words.next() {
        Some(w) if name_like(w) => Some(w.to_ascii_lowercase()),
        _ => return Ok(None),
    };
    let ordinary = |n: &str| {
        n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && n.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && !is_keyword(n)
    };
    match name {
        Some(n) if words.next().is_none() && ordinary(&n) => Ok(Some(n)),
        _ => Err(MonsoonError::new(line, AREA_NAME)),
    }
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, MonsoonError> {
    let mut tokens = Vec::new();
    let mut map: Option<MapState> = None;
    let mut world_line: Option<usize> = None;
    let mut levels = vec![Level { width: 0, ch: None }];
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source: String = source
        .chars()
        .map(|c| if is_space_separator(c) { ' ' } else { c })
        .collect();
    let lines: Vec<&str> = source
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();

    for (index, text) in lines.iter().enumerate() {
        let line = index + 1;
        let rest = text.trim_start_matches([' ', '\t']);
        let indent = &text[..text.len() - rest.len()];
        if let Some(m) = &mut map {
            if rest.trim().is_empty() {
                continue;
            }
            if !indent.is_empty() {
                let width = indent.chars().count();
                let edge = *m.edge.get_or_insert(width);
                m.rows += 1;
                if width < edge {
                    return Err(MonsoonError::new(
                        line,
                        MAP_ROW_INDENT.replace("{row}", &m.rows.to_string()),
                    ));
                }
                let row: String = text.chars().skip(edge).collect();
                check_map_row(&row, m.rows, line, m.area)?;
                tokens.push(tok(TokenKind::MapRow, row, line));
                continue;
            }
            if m.rows == 0 {
                return Err(MonsoonError::new(m.line, empty_map(m.area)));
            }
            map = None;
        }
        if rest.trim().is_empty() || rest.starts_with('#') {
            continue;
        }
        if indent.is_empty() && without_note(text).trim().eq_ignore_ascii_case("world") {
            if world_line.is_some() {
                return Err(MonsoonError::new(line, MAP_TWO));
            }
            world_line = Some(line);
            map = Some(MapState {
                area: false,
                line,
                edge: None,
                rows: 0,
            });
        } else if indent.is_empty()
            && let Some(name) = area_line(without_note(text), line)?
        {
            check_indent(indent, line, &mut levels, &mut tokens)?;
            tokens.push(tok(TokenKind::AreaStart, name, line));
            tokens.push(tok(TokenKind::Newline, "", line));
            map = Some(MapState {
                area: true,
                line,
                edge: None,
                rows: 0,
            });
            continue;
        }
        if let Some(habit) = find_habit(without_note(text), line) {
            return Err(habit);
        }
        check_indent(indent, line, &mut levels, &mut tokens)?;
        match legend_char(rest).filter(|_| indent.is_empty()) {
            Some(c) => {
                tokens.push(tok(TokenKind::LegendChar, c.to_string(), line));
                tokenize_line(&rest[1..], line, &mut tokens)?;
            }
            None => tokenize_line(rest, line, &mut tokens)?,
        }
        tokens.push(tok(TokenKind::Newline, "", line));
    }
    if let Some(m) = &map
        && m.rows == 0
    {
        return Err(MonsoonError::new(m.line, empty_map(m.area)));
    }

    let last = lines.len();
    while levels.len() > 1 {
        levels.pop();
        tokens.push(tok(TokenKind::Dedent, "", last));
    }
    tokens.push(tok(TokenKind::Eof, "", last));
    Ok(tokens)
}

/// The line without its note, so a note can hold anything.
fn without_note(text: &str) -> &str {
    let mut quoted = false;
    for (i, c) in text.char_indices() {
        if is_quote(c) {
            quoted = !quoted;
        } else if c == '#' && !quoted {
            return &text[..i];
        }
    }
    text
}

fn check_indent(
    indent: &str,
    line: usize,
    levels: &mut Vec<Level>,
    tokens: &mut Vec<Token>,
) -> Result<(), MonsoonError> {
    if indent.contains(' ') && indent.contains('\t') {
        return Err(MonsoonError::new(line, MIXED));
    }
    let ch = indent.chars().next();
    let width = indent.len();
    let top = levels.last().unwrap();

    if width > top.width {
        if top.width > 0 && ch != top.ch {
            return Err(MonsoonError::new(line, MIXED));
        }
        levels.push(Level { width, ch });
        tokens.push(tok(TokenKind::Indent, "", line));
        return Ok(());
    }
    while width < levels.last().unwrap().width {
        levels.pop();
        tokens.push(tok(TokenKind::Dedent, "", line));
    }
    let now = levels.last().unwrap();
    if width != now.width {
        return Err(MonsoonError::new(
            line,
            "This line doesn't line up with any line above it. Move it so it lines up with the block it belongs to.",
        ));
    }
    if now.width > 0 && ch != now.ch {
        return Err(MonsoonError::new(line, MIXED));
    }
    Ok(())
}

fn tokenize_line(text: &str, line: usize, tokens: &mut Vec<Token>) -> Result<(), MonsoonError> {
    let chars: Vec<char> = text.chars().collect();
    let digit_at = |j: usize| chars.get(j).is_some_and(|c| c.is_ascii_digit());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == ' ' || c == '\t' {
            i += 1;
        } else if c == '#' {
            return Ok(());
        } else if is_quote(c) {
            let mut j = i + 1;
            while j < chars.len() && !is_quote(chars[j]) {
                j += 1;
            }
            if j >= chars.len() {
                return Err(MonsoonError::with_try(
                    line,
                    "This text has no closing \". Add \" at the end of the text.",
                    format!("{}\"", text.trim()),
                ));
            }
            tokens.push(tok(
                TokenKind::Text,
                chars[i + 1..j].iter().collect::<String>(),
                line,
            ));
            i = j + 1;
        } else if c.is_ascii_digit() {
            let mut j = i;
            while digit_at(j) {
                j += 1;
            }
            if chars.get(j) == Some(&'.') && digit_at(j + 1) {
                j += 1;
                while digit_at(j) {
                    j += 1;
                }
            }
            tokens.push(tok(
                TokenKind::Number,
                chars[i..j].iter().collect::<String>(),
                line,
            ));
            i = j;
        } else if c.is_alphabetic() {
            let mut j = i;
            while j < chars.len() && is_word_part(chars[j]) {
                j += 1;
            }
            let run: String = chars[i..j].iter().collect();
            if !run.is_ascii() {
                return Err(MonsoonError::new(line, format!("`{run}` {NAMES}")));
            }
            let value = run.to_ascii_lowercase();
            let kind = if is_keyword(&value) {
                TokenKind::Word
            } else {
                TokenKind::Name
            };
            tokens.push(tok(kind, value, line));
            i = j;
        } else if is_symbol(c) {
            tokens.push(tok(TokenKind::Symbol, c.to_string(), line));
            i += 1;
        } else if is_hidden(c) {
            return Err(MonsoonError::new(
                line,
                "This line has a hidden character that Monsoon doesn't use. It often comes from copying code from a website. Delete it, or type the line again.",
            ));
        } else {
            return Err(MonsoonError::new(
                line,
                format!("Monsoon doesn't use the symbol `{c}`."),
            ));
        }
    }
    Ok(())
}
