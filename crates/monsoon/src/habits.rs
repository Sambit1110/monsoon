//! Habits: things people type out of habit from other languages. Each one
//! gets a friendly message and a "Try" line. Checked outside of text only.

use crate::errors::MonsoonError;

// ---------- the lead-word rule for Try lines ----------

/// Words from other languages (and the old Monsoon word) that mean `else` or `else if`.
pub fn is_other_else_word(word: &str) -> bool {
    matches!(word.to_lowercase().as_str(), "otherwise" | "elif" | "elsif")
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '“' | '”')
}

fn is_ascii_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `else if` when something follows the word and it isn't `if`; otherwise `else`.
pub fn else_suggestion(rest: &str) -> &'static str {
    let r = rest.trim();
    let starts_if = r.len() >= 2
        && r.is_char_boundary(2)
        && r[..2].eq_ignore_ascii_case("if")
        && !r[2..].chars().next().is_some_and(is_ascii_word);
    if r.is_empty() || starts_if {
        "else"
    } else {
        "else if"
    }
}

/// The text without a trailing `# note` (a # inside text is kept).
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

/// The line with its first word (`otherwise`, `elif`, `elsif`) swapped for `else` or `else if`.
/// Returns (word, new_line). A trailing `# note` is dropped.
pub fn else_line(line: &str) -> (&'static str, String) {
    let t = line.trim();
    let after_word = t.find(char::is_whitespace).map_or("", |i| &t[i..]);
    let rest = without_note(after_word).trim_end();
    let word = else_suggestion(rest);
    (word, format!("{word}{rest}"))
}

// ---------- helpers ----------

fn is_name_start(c: char) -> bool {
    c.is_alphabetic()
}

/// Combining marks (accents and the like) that may follow a letter.
pub(crate) fn is_combining_mark(c: char) -> bool {
    matches!(c as u32, 0x300..=0x36F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

fn is_name_cont(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || is_combining_mark(c)
}

/// End of a NAME starting at `i`, if there is one.
fn name_end(c: &[char], i: usize) -> Option<usize> {
    if i < c.len() && is_name_start(c[i]) {
        let mut j = i + 1;
        while j < c.len() && is_name_cont(c[j]) {
            j += 1;
        }
        Some(j)
    } else {
        None
    }
}

fn skip_ws(c: &[char], mut i: usize) -> usize {
    while i < c.len() && c[i].is_whitespace() {
        i += 1;
    }
    i
}

/// Does `c[i..]` start with `pat`?
fn starts_with_at(c: &[char], i: usize, pat: &[char]) -> bool {
    c.len() >= i + pat.len() && c[i..i + pat.len()] == *pat
}

/// The rest matches `\s*;?\s*$`.
fn tail_ok(c: &[char]) -> bool {
    let mut i = skip_ws(c, 0);
    if i < c.len() && c[i] == ';' {
        i += 1;
    }
    skip_ws(c, i) == c.len()
}

/// Split a line into pieces outside and inside text.
fn pieces(line: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for c in line.chars() {
        if is_quote(c) {
            if !quoted {
                if !current.is_empty() {
                    out.push((std::mem::take(&mut current), false));
                }
                current.push(c);
                quoted = true;
            } else {
                current.push(c);
                out.push((std::mem::take(&mut current), true));
                quoted = false;
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        out.push((current, quoted));
    }
    out
}

/// Apply `f` to the parts of the line that are not inside text.
fn outside_text(line: &str, f: impl Fn(&str) -> String) -> String {
    pieces(line)
        .into_iter()
        .map(|(text, quoted)| if quoted { text } else { f(&text) })
        .collect()
}

/// Replace every complete text with `""`, so symbols inside text can't be seen.
fn mask_text(line: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if let Some(off) = is_quote(c[i])
            .then(|| c[i + 1..].iter().position(|&x| is_quote(x)))
            .flatten()
        {
            out.push_str("\"\"");
            i += off + 2;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn tidy(line: &str) -> String {
    let mut out = String::new();
    let mut in_run = false;
    for c in line.chars() {
        if c == ' ' || c == '\t' {
            if !in_run {
                out.push(' ');
            }
            in_run = true;
        } else {
            out.push(c);
            in_run = false;
        }
    }
    out.trim().to_string()
}

fn drop_colon(line: &str) -> String {
    let t = line.trim_end();
    match t.strip_suffix(':') {
        Some(before) => before.trim_end().to_string(),
        None => line.to_string(),
    }
}

/// Replace `\s*PAT\s*` with `rep` everywhere.
fn replace_spaced(s: &str, pat: &str, rep: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let p: Vec<char> = pat.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let k = skip_ws(&c, i);
        if starts_with_at(&c, k, &p) {
            out.push_str(rep);
            i = skip_ws(&c, k + p.len());
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Replace `\s*==?\s*` with ` is `.
fn replace_equals(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let k = skip_ws(&c, i);
        if k < c.len() && c[k] == '=' {
            let mut e = k + 1;
            if e < c.len() && c[e] == '=' {
                e += 1;
            }
            out.push_str(" is ");
            i = skip_ws(&c, e);
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

// ---------- the habits ----------

/// A habit message with a Try line, with the lead-word rule applied to the Try line.
pub fn find_habit(line: &str, line_no: usize) -> Option<MonsoonError> {
    let mut found = find_raw_habit(line, line_no)?;
    if let Some(t) = &found.try_instead {
        let first = t.split(char::is_whitespace).next().unwrap_or("");
        if is_other_else_word(first) {
            found.try_instead = Some(else_line(t).1);
        }
    }
    Some(found)
}

fn find_raw_habit(line: &str, n: usize) -> Option<MonsoonError> {
    let masked = mask_text(line);
    let plain = line.trim();
    index_habit(&masked, plain, n)
        .or_else(|| step_habit(&masked, line, n))
        .or_else(|| comparison_habit(&masked, plain, n))
        .or_else(|| equals_habit(&masked, plain, n))
        .or_else(|| brace_habit(&masked, n))
        .or_else(|| semicolon_habit(&masked, plain, n))
        .or_else(|| colon_habit(&masked, plain, n))
}

/// `NAME\s*\[\s*\d+\s*\]` at `i`: (name end, digits start, digits end, match end).
fn index_at(c: &[char], i: usize) -> Option<(usize, usize, usize, usize)> {
    let ne = name_end(c, i)?;
    let k = skip_ws(c, ne);
    if k >= c.len() || c[k] != '[' {
        return None;
    }
    let ds = skip_ws(c, k + 1);
    let mut de = ds;
    while de < c.len() && c[de].is_ascii_digit() {
        de += 1;
    }
    if de == ds {
        return None;
    }
    let close = skip_ws(c, de);
    if close < c.len() && c[close] == ']' {
        Some((ne, ds, de, close + 1))
    } else {
        None
    }
}

/// Add one to a string of decimal digits.
fn plus_one(digits: &str) -> String {
    let trimmed = digits.trim_start_matches('0');
    let mut d: Vec<u8> = if trimmed.is_empty() {
        vec![b'0']
    } else {
        trimmed.bytes().collect()
    };
    let mut i = d.len();
    loop {
        if i == 0 {
            d.insert(0, b'1');
            break;
        }
        i -= 1;
        if d[i] == b'9' {
            d[i] = b'0';
        } else {
            d[i] += 1;
            break;
        }
    }
    String::from_utf8(d).unwrap_or_default()
}

fn rewrite_indexes(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if let Some((ne, ds, de, end)) = index_at(&c, i) {
            let name: String = c[i..ne].iter().collect();
            let digits: String = c[ds..de].iter().collect();
            out.push_str(&format!("item {} of {}", plus_one(&digits), name));
            i = end;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// H5: list[0]
fn index_habit(masked: &str, plain: &str, n: usize) -> Option<MonsoonError> {
    let c: Vec<char> = masked.chars().collect();
    if !(0..c.len()).any(|i| index_at(&c, i).is_some()) {
        return None;
    }
    Some(MonsoonError::with_try(
        n,
        "Lists start at 1 in Monsoon.",
        outside_text(plain, rewrite_indexes),
    ))
}

const H4: &str = "Monsoon changes a value with `=` and `+`.";

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `^\s*(NAME)\s*([+\-*/])=\s*(.+?)\s*;?\s*$`: (name, operator, value).
fn compound_parts(line: &str) -> Option<(String, char, String)> {
    let c: Vec<char> = line.chars().collect();
    let start = skip_ws(&c, 0);
    let ne = name_end(&c, start)?;
    let op_at = skip_ws(&c, ne);
    let op = *c.get(op_at)?;
    if !matches!(op, '+' | '-' | '*' | '/') || c.get(op_at + 1) != Some(&'=') {
        return None;
    }
    let pos = op_at + 2;
    let ws_end = skip_ws(&c, pos);
    // `\s*` is greedy but may give characters back to the value.
    for value_start in (pos..=ws_end).rev() {
        for len in 1..=c.len().saturating_sub(value_start) {
            if is_line_end(c[value_start + len - 1]) {
                break;
            }
            if tail_ok(&c[value_start + len..]) {
                let value: String = c[value_start..value_start + len].iter().collect();
                return Some((c[start..ne].iter().collect(), op, value));
            }
        }
    }
    None
}

/// `[=!<>]=\s*$`
fn ends_with_comparison(s: &str) -> bool {
    let c: Vec<char> = s.trim_end().chars().collect();
    c.len() >= 2 && c[c.len() - 1] == '=' && matches!(c[c.len() - 2], '=' | '!' | '<' | '>')
}

fn has_compound_op(masked: &str) -> bool {
    let c: Vec<char> = masked.chars().collect();
    c.windows(2)
        .any(|w| matches!(w[0], '+' | '-' | '*' | '/') && w[1] == '=')
}

/// H4: score++, score += 1
fn step_habit(masked: &str, line: &str, n: usize) -> Option<MonsoonError> {
    let c: Vec<char> = masked.chars().collect();
    let start = skip_ws(&c, 0);
    if let Some(ne) = name_end(&c, start) {
        let op_at = skip_ws(&c, ne);
        if op_at + 1 < c.len()
            && matches!(c[op_at], '+' | '-')
            && c[op_at + 1] == c[op_at]
            && tail_ok(&c[op_at + 2..])
        {
            let name: String = c[start..ne].iter().collect();
            return Some(MonsoonError::with_try(
                n,
                H4,
                format!("{name} = {name} {} 1", c[op_at]),
            ));
        }
    }
    let (name, op, value) = compound_parts(line)?;
    if has_compound_op(masked) && !ends_with_comparison(&value) {
        return Some(MonsoonError::with_try(
            n,
            H4,
            format!("{name} = {name} {op} {value}"),
        ));
    }
    None
}

/// H2: comparison symbols
fn comparison_habit(masked: &str, plain: &str, n: usize) -> Option<MonsoonError> {
    if !(masked.contains("!=") || masked.contains('<') || masked.contains('>')) {
        return None;
    }
    let fixed = outside_text(plain, |p| {
        let p = replace_spaced(p, "!=", " is not ");
        let p = replace_spaced(&p, ">=", " is at least ");
        let p = replace_spaced(&p, "<=", " is at most ");
        let p = replace_spaced(&p, ">", " is more than ");
        replace_spaced(&p, "<", " is less than ")
    });
    Some(MonsoonError::with_try(
        n,
        "Monsoon uses words instead of symbols.",
        tidy(&drop_colon(&fixed)),
    ))
}

/// The line starts like a check: if, else if, elif, elsif, otherwise if, repeat until.
fn is_check(masked: &str) -> bool {
    let c: Vec<char> = masked
        .trim_start()
        .chars()
        .map(|x| x.to_ascii_lowercase())
        .collect();
    let word_end = |i: usize| i >= c.len() || !is_ascii_word(c[i]);
    let word = |i: usize, w: &str| -> Option<usize> {
        let p: Vec<char> = w.chars().collect();
        (starts_with_at(&c, i, &p)).then_some(i + p.len())
    };
    // a word, then at least one space, then another word
    let pair = |a: &str, b: &str| -> bool {
        word(0, a).is_some_and(|e| {
            let k = skip_ws(&c, e);
            k > e && word(k, b).is_some_and(word_end)
        })
    };
    if word(0, "if").is_some_and(word_end)
        || pair("else", "if")
        || pair("otherwise", "if")
        || pair("repeat", "until")
    {
        return true;
    }
    for w in ["elif", "elsif"] {
        if let Some(e) = word(0, w) {
            // (?!\s*=[^=])
            let k = skip_ws(&c, e);
            let eq_then_other = k + 1 < c.len() && c[k] == '=' && c[k + 1] != '=';
            if !eq_then_other && word_end(e) {
                return true;
            }
        }
    }
    false
}

/// H3: = or == used to compare
fn equals_habit(masked: &str, plain: &str, n: usize) -> Option<MonsoonError> {
    if !(masked.contains("==") || (is_check(masked) && masked.contains('='))) {
        return None;
    }
    let fixed = outside_text(plain, replace_equals);
    Some(MonsoonError::with_try(
        n,
        "To compare, use `is`.",
        tidy(&drop_colon(&fixed)),
    ))
}

/// H8: braces
fn brace_habit(masked: &str, n: usize) -> Option<MonsoonError> {
    masked.contains(['{', '}']).then(|| {
        MonsoonError::new(
            n,
            "Monsoon uses indentation instead of { and }. Indent the lines that belong to a block.",
        )
    })
}

/// H7: semicolons
fn semicolon_habit(masked: &str, plain: &str, n: usize) -> Option<MonsoonError> {
    masked.contains(';').then(|| {
        MonsoonError::with_try(
            n,
            "Monsoon doesn't need `;` at the end of a line.",
            tidy(&outside_text(plain, |p| p.replace(';', ""))),
        )
    })
}

/// H6: colon at the end
fn colon_habit(masked: &str, plain: &str, n: usize) -> Option<MonsoonError> {
    masked.trim_end().ends_with(':').then(|| {
        MonsoonError::with_try(
            n,
            "Monsoon doesn't need a colon at the end of a line.",
            drop_colon(plain),
        )
    })
}
