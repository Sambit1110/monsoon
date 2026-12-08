//! Turn Monsoon source into a syntax tree. Hand-written recursive descent.

use crate::assets::BUILTIN_PICTURES;
use crate::ast::*;
use crate::engine::ShapeKind;
use crate::errors::{
    ADD_GROUP_ONLY, CAMERA_SHAPE, COLOUR_UNKNOWN, ENTERS_SHAPE, EVENT_NESTED, GO_SHAPE, EVERY_NUMBER, EVERY_POSITIVE, GROUND_WHAT, HIDE_NOT_YET, ON_SCREEN,
    KEY_NAMES, LEGEND_KEYWORD, LEGEND_SHAPE, MOVES_WITH, MonsoonError, PICTURE_COLOUR, PICTURE_WHAT, PLAY_WHAT, SAY_WHAT, CHOOSE_FEW, CHOOSE_MANY, CHOOSE_WHERE, TALKS_SHAPE, TOO_BIG,
    THAT_NOT_GROUP, WHEN_SHAPE,
};
use crate::habits::{else_line, is_other_else_word};
use crate::tokenizer::tokenize;
use crate::tokens::{COLOURS, Token, TokenKind};

/// How many brackets may be open at once on a line (D4).
const MAX_BRACKETS: usize = 100;
/// How many blocks may be open at once (D5).
const MAX_BLOCKS: usize = 100;
/// How deep an expression tree may be (D11), and how deep the parser's own recursion may go.
const MAX_EXPR_DEPTH: usize = 200;

const TOO_MANY_BRACKETS: &str =
    "This line has too many brackets inside each other. Split it into smaller steps.";
const TOO_MANY_BLOCKS: &str = "This program has too many blocks inside each other. Move some of the inner lines into a `to` block.";
const TOO_COMPLICATED: &str =
    "This line is too long and complicated for Monsoon. Split it into smaller steps.";

type PResult<T> = Result<T, MonsoonError>;

pub fn parse(source: &str) -> Result<Program, MonsoonError> {
    let tokens = tokenize(source)?;
    // Same line splitting as the tokenizer: no BOM, `\n` ends a line, a trailing `\r` is dropped.
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let lines: Vec<&str> = source
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let has_world = tokens
        .windows(2)
        .any(|w| w[0].kind == TokenKind::Word && w[0].value == "world" && w[1].kind == TokenKind::Newline)
        || tokens.iter().any(|t| t.kind == TokenKind::AreaStart);
    let mut parser = Parser {
        tokens,
        lines,
        has_world,
        maps: Vec::new(),
        legend: Vec::new(),
        pos: 0,
        brackets: 0,
        expr_depth: 0,
        in_item_index: false,
    };
    parser.program()
}

struct Parser<'a> {
    tokens: Vec<Token>,
    lines: Vec<&'a str>,
    /// True if the program has a `world` line (so a loose `x is 5` is a broken legend line).
    has_world: bool,
    maps: Vec<WorldMap>,
    legend: Vec<Legend>,
    pos: usize,
    /// Brackets open right now.
    brackets: usize,
    /// Tree levels being built right now.
    expr_depth: usize,
    /// Reading the number in `item N of list`, where `x of` is the end of the number.
    in_item_index: bool,
}

fn bx(e: Expr) -> Box<Expr> {
    Box::new(e)
}

impl Parser<'_> {
    // ---- token helpers ----

    fn index(&self, ahead: usize) -> usize {
        (self.pos + ahead).min(self.tokens.len() - 1)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.index(0)]
    }

    fn peek_at(&self, ahead: usize) -> &Token {
        &self.tokens[self.index(ahead)]
    }

    fn next(&mut self) -> Token {
        let t = self.tokens[self.index(0)].clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn is_word(&self, value: &str) -> bool {
        let t = self.peek();
        t.kind == TokenKind::Word && t.value == value
    }

    fn is_symbol(&self, value: &str) -> bool {
        self.is_symbol_at(value, 0)
    }

    fn is_symbol_at(&self, value: &str, ahead: usize) -> bool {
        let t = self.peek_at(ahead);
        t.kind == TokenKind::Symbol && t.value == value
    }

    fn at_line_end(&self) -> bool {
        matches!(
            self.peek().kind,
            TokenKind::Newline | TokenKind::Eof | TokenKind::Dedent
        )
    }

    fn eat_word(&mut self, value: &str) -> bool {
        if !self.is_word(value) {
            return false;
        }
        self.next();
        true
    }

    // ---- errors ----

    /// "I didn't understand" for the token at `idx`.
    fn not_understood_at(&self, idx: usize) -> MonsoonError {
        let t = &self.tokens[idx];
        match t.kind {
            TokenKind::Newline | TokenKind::Eof | TokenKind::Dedent => {
                let before = if idx > 0 {
                    self.tokens[idx - 1].value.as_str()
                } else {
                    ""
                };
                MonsoonError::new(
                    t.line,
                    format!("This line stopped too early. Something is missing after `{before}`."),
                )
            }
            TokenKind::Indent => MonsoonError::new(
                t.line,
                "This line is indented, but the line above doesn't start a block. Remove the spaces at the start.",
            ),
            _ => {
                let shown = if t.kind == TokenKind::Text {
                    format!("\"{}\"", t.value)
                } else {
                    t.value.clone()
                };
                MonsoonError::new(t.line, format!("I didn't understand `{shown}` here."))
            }
        }
    }

    fn not_understood(&self) -> MonsoonError {
        self.not_understood_at(self.index(0))
    }

    fn keyword_as_name(&self, t: &Token) -> MonsoonError {
        MonsoonError::new(
            t.line,
            format!(
                "`{0}` is a Monsoon word, so it can't be used as a name. Try another name, like `my_{0}`.",
                t.value
            ),
        )
    }

    /// A name the student is making (a value name, loop name, word or input).
    fn new_name(&mut self, on_missing: impl FnOnce(&Self) -> MonsoonError) -> PResult<String> {
        let t = self.peek();
        if t.kind == TokenKind::Name {
            return Ok(self.next().value);
        }
        if t.kind == TokenKind::Word && !["from", "in", "with"].contains(&t.value.as_str()) {
            return Err(self.keyword_as_name(t));
        }
        Err(on_missing(self))
    }

    fn end_of_line(&mut self) -> PResult<()> {
        if self.peek().kind == TokenKind::Newline {
            self.next();
            return Ok(());
        }
        if matches!(self.peek().kind, TokenKind::Eof | TokenKind::Dedent) {
            return Ok(());
        }
        Err(self.not_understood())
    }

    // ---- depth limits ----

    /// One more tree level (D11).
    fn deeper(&mut self) -> PResult<()> {
        self.expr_depth += 1;
        if self.expr_depth > MAX_EXPR_DEPTH {
            return Err(MonsoonError::new(self.peek().line, TOO_COMPLICATED));
        }
        Ok(())
    }

    fn shallower(&mut self, levels: usize) {
        self.expr_depth -= levels;
    }

    // ---- statements ----

    fn program(&mut self) -> PResult<Program> {
        let body = self.statements(0)?;
        if self.peek().kind != TokenKind::Eof {
            return Err(self.not_understood());
        }
        Ok(Program {
            body,
            maps: std::mem::take(&mut self.maps),
            legend: std::mem::take(&mut self.legend),
        })
    }

    fn statements(&mut self, depth: usize) -> PResult<Vec<Stmt>> {
        let mut body = Vec::new();
        while !matches!(self.peek().kind, TokenKind::Eof | TokenKind::Dedent) {
            if depth == 0 && self.top_level_map_line()? {
                continue;
            }
            body.push(self.statement(depth)?);
        }
        Ok(body)
    }

    /// A `world` line with its rows, or a legend line, at the left edge. True if one was read.
    fn top_level_map_line(&mut self) -> PResult<bool> {
        let t = self.peek().clone();
        let is_world = t.kind == TokenKind::Word && t.value == "world" && self.peek_at(1).kind == TokenKind::Newline;
        if is_world || t.kind == TokenKind::AreaStart {
            self.next();
            self.next();
            let mut rows = Vec::new();
            while self.peek().kind == TokenKind::MapRow {
                let row = self.next();
                rows.push((row.line, row.value));
            }
            let name = (!is_world).then(|| t.value.clone());
            self.maps.push(WorldMap { line: t.line, name, rows });
            return Ok(true);
        }
        let is_char = t.kind == TokenKind::LegendChar;
        let one_letter = t.kind == TokenKind::Name
            && t.value.chars().count() == 1
            && self.peek_at(1).kind == TokenKind::Word
            && self.peek_at(1).value == "is";
        if !is_char && !one_letter {
            return Ok(false);
        }
        let start = self.pos;
        match self.legend_line(&t, is_char) {
            Ok(legend) => {
                self.legend.push(legend);
                Ok(true)
            }
            Err(e) if is_char || self.has_world => Err(e),
            Err(_) => {
                // `x is 5` in a program with no map: whatever it was before.
                self.pos = start;
                Ok(false)
            }
        }
    }

    /// `T is tree, solid, picture knight`, with the first token still to come.
    fn legend_line(&mut self, first: &Token, is_char: bool) -> PResult<Legend> {
        let line = first.line;
        let shape = || MonsoonError::new(line, LEGEND_SHAPE);
        let ch = if is_char {
            first.value.chars().next()
        } else {
            // Names are lower-case; the map is not, so read the character from the line itself.
            self.lines.get(line - 1).and_then(|l| l.chars().next())
        }
        .ok_or_else(shape)?;
        self.next();
        if !self.eat_word("is") {
            return Err(shape());
        }
        let name_token = self.peek().clone();
        if name_token.kind == TokenKind::Word {
            if BUILTIN_PICTURES.contains(&name_token.value.as_str()) {
                return Err(MonsoonError::new(
                    line,
                    LEGEND_KEYWORD
                        .replace("{name}", &name_token.value)
                        .replace("{c}", &ch.to_string()),
                ));
            }
            return Err(self.keyword_as_name(&name_token));
        }
        if name_token.kind != TokenKind::Name {
            return Err(shape());
        }
        self.next();
        let mut solid = false;
        let mut picture = None;
        while self.is_symbol(",") {
            self.next();
            if !solid && self.eat_word("solid") {
                solid = true;
            } else if picture.is_none() && self.eat_word("picture") {
                picture = Some(self.asset_source(line, LEGEND_SHAPE)?);
            } else {
                return Err(shape());
            }
        }
        if !self.at_line_end() {
            return Err(shape());
        }
        self.end_of_line()?;
        Ok(Legend {
            line,
            ch,
            name: name_token.value,
            solid,
            picture,
        })
    }

    /// The indented lines under a block line such as `if`.
    fn block(&mut self, keyword: &str, depth: usize, line: usize) -> PResult<Vec<Stmt>> {
        self.end_of_line()?;
        if self.peek().kind != TokenKind::Indent {
            return Err(MonsoonError::with_try(
                line,
                format!("The lines that belong to this `{keyword}` need to be indented under it."),
                "    print \"Hello\"",
            ));
        }
        if depth >= MAX_BLOCKS {
            return Err(MonsoonError::new(line, TOO_MANY_BLOCKS));
        }
        self.next();
        let body = self.statements(depth + 1)?;
        if self.peek().kind == TokenKind::Dedent {
            self.next();
        }
        Ok(body)
    }

    fn statement(&mut self, depth: usize) -> PResult<Stmt> {
        let t = self.peek().clone();
        let line = t.line;

        if t.kind == TokenKind::Indent {
            return Err(self.not_understood_at(self.index(0)));
        }
        if t.kind == TokenKind::Word && self.is_symbol_at("=", 1) {
            return Err(self.keyword_as_name(&t));
        }
        if let Some(prop) = self.prop_at(0)
            && self.peek_at(1).kind == TokenKind::Word
            && self.peek_at(1).value == "of"
        {
            return self.set_prop(prop);
        }
        if t.kind == TokenKind::Name {
            return self.name_statement();
        }
        if t.kind == TokenKind::Word
            && t.value == "that"
            && self.peek_at(1).kind == TokenKind::Name
            && self.behaviour_word_at(2)
        {
            // `that slime stops`: `that` is the thing, the same as anywhere else.
            let (thing, _) = self.primary()?;
            let behaviour = self.behaviour(line)?;
            self.end_of_line()?;
            return Ok(Stmt { line, kind: StmtKind::Behave { thing, behaviour } });
        }
        if t.kind != TokenKind::Word {
            return Err(self.not_understood_at(self.index(0)));
        }

        let kind = match t.value.as_str() {
            "print" => {
                self.next();
                StmtKind::Print(self.expr()?)
            }
            "choose" => return Err(MonsoonError::new(line, CHOOSE_WHERE)),
            "say" => {
                self.next();
                if self.at_line_end() {
                    return Err(MonsoonError::new(line, SAY_WHAT));
                }
                StmtKind::Say(self.expr()?)
            }
            "ask" => {
                self.next();
                StmtKind::AskStmt(self.additive()?)
            }
            "if" => return self.if_statement(depth),
            "else" => {
                return Err(MonsoonError::new(
                    line,
                    "`else` needs an `if` just above it, at the same indentation.",
                ));
            }
            "repeat" => return self.repeat(depth),
            "for" => return self.for_each(depth),
            "add" => {
                self.next();
                let value = self.expr()?;
                if self.is_word("at") {
                    let ExprKind::Name(group) = value.kind else {
                        return Err(MonsoonError::new(line, ADD_GROUP_ONLY));
                    };
                    self.next();
                    let x = self.additive()?;
                    if !self.is_symbol(",") {
                        return Err(self.not_understood());
                    }
                    self.next();
                    let y = self.additive()?;
                    self.end_of_line()?;
                    return Ok(Stmt { line, kind: StmtKind::AddToGroup { group, x, y } });
                }
                if !self.eat_word("to") {
                    return Err(self.not_understood());
                }
                StmtKind::ListAdd {
                    value,
                    list: self.expr()?,
                }
            }
            "remove" => {
                self.next();
                let value = self.expr()?;
                if self.eat_word("from") {
                    StmtKind::ListRemove {
                        value,
                        list: self.expr()?,
                    }
                } else {
                    StmtKind::RemoveThing(value)
                }
            }
            "move" => self.move_statement()?,
            "background" => {
                self.next();
                StmtKind::Background(self.expr()?)
            }
            "camera" => {
                self.next();
                if !self.eat_word("follows") || self.at_line_end() {
                    return Err(MonsoonError::new(line, CAMERA_SHAPE));
                }
                StmtKind::CameraFollows(self.additive()?)
            }
            "ground" => {
                self.next();
                StmtKind::Ground(self.asset_source(line, GROUND_WHAT)?)
            }
            "go" => {
                self.next();
                if !self.eat_word("to") || self.peek().kind != TokenKind::Name {
                    return Err(MonsoonError::new(line, GO_SHAPE));
                }
                StmtKind::GoTo(self.next().value)
            }
            "hide" => return Err(MonsoonError::new(line, HIDE_NOT_YET)),
            "when" => return self.when(depth),
            "every" => return self.every(depth),
            "forever" => {
                self.next();
                if depth > 0 {
                    return Err(MonsoonError::new(line, EVENT_NESTED));
                }
                let body = self.block("forever", depth, line)?;
                return Ok(Stmt {
                    line,
                    kind: StmtKind::Event {
                        trigger: EventTrigger::Forever,
                        body,
                    },
                });
            }
            "to" => return self.define(depth),
            "give" => {
                self.next();
                if !self.eat_word("back") {
                    return Err(self.not_understood());
                }
                StmtKind::GiveBack(self.expr()?)
            }
            "stop" => {
                self.next();
                if self.eat_word("music") {
                    StmtKind::StopMusic
                } else {
                    StmtKind::Stop
                }
            }
            // A picture on its own line is made but not named.
            "picture" => StmtKind::PictureLine(self.expr()?),
            "play" => {
                self.next();
                let music = if self.eat_word("sound") {
                    false
                } else if self.eat_word("music") {
                    true
                } else {
                    return Err(MonsoonError::new(line, PLAY_WHAT));
                };
                let source = self.asset_source(line, PLAY_WHAT)?;
                if music {
                    StmtKind::PlayMusic(source)
                } else {
                    StmtKind::PlaySound(source)
                }
            }
            "wait" => {
                self.next();
                let seconds = self.expr()?;
                if !self.eat_word("seconds") && !self.eat_word("second") {
                    return Err(self.not_understood());
                }
                StmtKind::Wait(seconds)
            }
            _ => return Err(self.not_understood_at(self.index(0))),
        };
        self.end_of_line()?;
        Ok(Stmt { line, kind })
    }

    /// The property named by the token `ahead` of here, if it is one.
    fn prop_at(&self, ahead: usize) -> Option<Prop> {
        let t = self.peek_at(ahead);
        match (t.kind, t.value.as_str()) {
            (TokenKind::Name, "x") => Some(Prop::X),
            (TokenKind::Name, "y") => Some(Prop::Y),
            (TokenKind::Name, "colour") => Some(Prop::Colour),
            (TokenKind::Word, "size") => Some(Prop::Size),
            (TokenKind::Word, "text") => Some(Prop::Text),
            (TokenKind::Word, "picture") => Some(Prop::Picture),
            (TokenKind::Word, "speed") => Some(Prop::Speed),
            _ => None,
        }
    }

    /// `x of ball = 5`, with the property word still to come.
    fn set_prop(&mut self, prop: Prop) -> PResult<Stmt> {
        let line = self.next().line;
        self.next(); // `of`
        let thing = self.primary()?.0;
        if !self.is_symbol("=") {
            return Err(self.not_understood());
        }
        self.next();
        if self.at_line_end() {
            return Err(self.not_understood());
        }
        let value = self.expr()?;
        self.end_of_line()?;
        Ok(Stmt {
            line,
            kind: StmtKind::SetProp { prop, thing, value },
        })
    }

    /// `move ball left 2` or `move ball to 3, 4`, with `move` still to come.
    fn move_statement(&mut self) -> PResult<StmtKind> {
        self.next();
        let thing = self.additive()?;
        if self.eat_word("to") {
            let x = self.additive()?;
            if !self.is_symbol(",") {
                return Err(self.not_understood());
            }
            self.next();
            let y = self.additive()?;
            return Ok(StmtKind::MoveTo { thing, x, y });
        }
        let dir = match self.peek().value.as_str() {
            "left" => Dir::Left,
            "right" => Dir::Right,
            "up" => Dir::Up,
            "down" => Dir::Down,
            _ => return Err(self.not_understood()),
        };
        if self.peek().kind != TokenKind::Word {
            return Err(self.not_understood());
        }
        self.next();
        let amount = self.additive()?;
        Ok(StmtKind::Move { thing, dir, amount })
    }

    /// A `when` block. Its line is one of the four shapes in `WHEN_SHAPE`.
    fn when(&mut self, depth: usize) -> PResult<Stmt> {
        let line = self.next().line;
        if depth > 0 {
            return Err(MonsoonError::new(line, EVENT_NESTED));
        }
        let is_word = |t: &Token, w: &str| t.kind == TokenKind::Word && t.value == w;
        let article = |t: &Token| t.kind == TokenKind::Name && (t.value == "a" || t.value == "an");
        // `a slime touches ...` and `a coin is clicked`: an article before a name that is
        // followed by `touches`, `enters`, `talks` or `is clicked`. `when a key` is still the letter A.
        let skip_article = article(self.peek())
            && self.peek_at(1).kind == TokenKind::Name
            && (is_word(self.peek_at(2), "touches")
                || is_word(self.peek_at(2), "enters")
                || is_word(self.peek_at(2), "talks")
                || (is_word(self.peek_at(2), "is") && is_word(self.peek_at(3), "clicked")));
        if skip_article {
            self.next();
        }
        let first = self.peek().clone();
        let second = self.peek_at(1).clone();
        let trigger = if is_word(&second, "key") {
            let key = match (first.kind, first.value.as_str()) {
                (TokenKind::Word, "left") => Some(Key::Left),
                (TokenKind::Word, "right") => Some(Key::Right),
                (TokenKind::Word, "up") => Some(Key::Up),
                (TokenKind::Word, "down") => Some(Key::Down),
                (TokenKind::Name, "space") => Some(Key::Space),
                (TokenKind::Name, v) if v.chars().count() == 1 => v
                    .chars()
                    .next()
                    .map(|c| Key::Letter(c.to_ascii_lowercase())),
                _ => None,
            };
            let Some(key) = key else {
                return Err(MonsoonError::new(line, KEY_NAMES));
            };
            self.next();
            self.next();
            EventTrigger::Key(key)
        } else if first.kind == TokenKind::Name && is_word(&second, "touches") {
            // After `touches`, `a` or `an` is an article when a name follows it.
            let mut ahead = 2;
            if article(self.peek_at(2)) && self.peek_at(3).kind == TokenKind::Name {
                ahead = 3;
            }
            let third = self.peek_at(ahead).clone();
            let other = if is_word(&third, "edge") {
                EventOther::Edge
            } else if third.kind == TokenKind::Name {
                EventOther::Thing(third.value)
            } else {
                return Err(MonsoonError::new(line, WHEN_SHAPE));
            };
            for _ in 0..=ahead {
                self.next();
            }
            EventTrigger::Touches {
                thing: first.value,
                other,
            }
        } else if first.kind == TokenKind::Name && is_word(&second, "enters") {
            let third = self.peek_at(2).clone();
            if third.kind != TokenKind::Name {
                return Err(MonsoonError::new(line, ENTERS_SHAPE));
            }
            self.next();
            self.next();
            self.next();
            EventTrigger::Enters {
                thing: first.value,
                area: third.value,
            }
        } else if first.kind == TokenKind::Name && is_word(&second, "talks") {
            // `talks to old_man`, or `talks to a villager` with an article.
            let mut ahead = 3;
            if article(self.peek_at(3)) && self.peek_at(4).kind == TokenKind::Name {
                ahead = 4;
            }
            let other = self.peek_at(ahead).clone();
            if !is_word(self.peek_at(2), "to") || other.kind != TokenKind::Name {
                return Err(MonsoonError::new(line, TALKS_SHAPE));
            }
            for _ in 0..=ahead {
                self.next();
            }
            EventTrigger::TalksTo {
                thing: first.value,
                other: other.value,
            }
        } else if first.kind == TokenKind::Name
            && is_word(&second, "is")
            && is_word(self.peek_at(2), "clicked")
        {
            self.next();
            self.next();
            self.next();
            EventTrigger::Clicked(first.value)
        } else {
            return Err(MonsoonError::new(line, WHEN_SHAPE));
        };
        let body = self.block("when", depth, line)?;
        Ok(Stmt {
            line,
            kind: StmtKind::Event { trigger, body },
        })
    }

    /// An `every N seconds` block.
    fn every(&mut self, depth: usize) -> PResult<Stmt> {
        let line = self.next().line;
        if depth > 0 {
            return Err(MonsoonError::new(line, EVENT_NESTED));
        }
        let negative = self.is_symbol("-") && self.peek_at(1).kind == TokenKind::Number;
        if negative {
            self.next();
        }
        let number = self.peek().clone();
        let unit = self.peek_at(1);
        if number.kind != TokenKind::Number
            || !(unit.kind == TokenKind::Word
                && (unit.value == "second" || unit.value == "seconds"))
        {
            return Err(MonsoonError::new(line, EVERY_NUMBER));
        }
        let seconds = match number.value.parse::<f64>() {
            Ok(n) if n.is_finite() => n,
            _ => return Err(MonsoonError::new(line, TOO_BIG)),
        };
        if negative || seconds <= 0.0 {
            return Err(MonsoonError::new(line, EVERY_POSITIVE));
        }
        self.next();
        self.next();
        let body = self.block("every", depth, line)?;
        Ok(Stmt {
            line,
            kind: StmtKind::Event {
                trigger: EventTrigger::Every(seconds),
                body,
            },
        })
    }

    /// `otherwise`, `elif`, `elsif`: point to `else` or `else if`, keeping the rest of the line.
    fn other_else(&self, t: &Token) -> MonsoonError {
        let (word, fixed) = else_line(self.lines.get(t.line - 1).copied().unwrap_or(""));
        MonsoonError::with_try(
            t.line,
            format!("`{}` isn't a Monsoon word. Did you mean `{word}`?", t.value),
            fixed,
        )
    }

    fn name_statement(&mut self) -> PResult<Stmt> {
        let t = self.next();
        let line = t.line;
        if is_other_else_word(&t.value) && !self.is_symbol("=") {
            return Err(self.other_else(&t));
        }
        let kind = if self.is_symbol("=") {
            self.next();
            if self.at_line_end() {
                return Err(MonsoonError::with_try(
                    line,
                    format!("`{} =` needs a value after the =.", t.value),
                    format!("{} = 0", t.value),
                ));
            }
            let value = if self.peek().kind == TokenKind::Word && self.peek().value == "choose" {
                self.choose()?
            } else {
                self.expr()?
            };
            StmtKind::Assign { name: t.value, value }
        } else if self.at_behaviour_word() {
            let thing = Expr { line, kind: ExprKind::Name(t.value) };
            let behaviour = self.behaviour(line)?;
            StmtKind::Behave { thing, behaviour }
        } else if self.eat_word("with") {
            StmtKind::CallStmt {
                name: t.value,
                args: self.comma_list()?,
                missing_with: false,
            }
        } else if self.at_line_end() {
            StmtKind::CallStmt {
                name: t.value,
                args: Vec::new(),
                missing_with: false,
            }
        } else {
            // `shw "hi"` or `greet "Asha"`: parse it as a call so the checker can explain.
            StmtKind::CallStmt {
                name: t.value,
                args: self.comma_list()?,
                missing_with: true,
            }
        };
        self.end_of_line()?;
        Ok(Stmt { line, kind })
    }

    /// Is the next word one that gives a thing a behaviour?
    fn at_behaviour_word(&self) -> bool {
        self.behaviour_word_at(0)
    }

    fn behaviour_word_at(&self, ahead: usize) -> bool {
        let t = self.peek_at(ahead);
        t.kind == TokenKind::Word && matches!(t.value.as_str(), "moves" | "chases" | "follows" | "wanders" | "stops")
    }

    /// What comes after the thing in `hero moves with arrow keys`, `slime chases hero`, ...
    fn behaviour(&mut self, line: usize) -> PResult<BehaviourSyntax> {
        let word = self.next().value;
        Ok(match word.as_str() {
            "moves" => {
                let bad = || MonsoonError::new(line, MOVES_WITH);
                if !self.eat_word("with") {
                    return Err(bad());
                }
                let set = match (self.peek().kind, self.peek().value.as_str()) {
                    (TokenKind::Name, "arrow") => KeySet::Arrows,
                    (TokenKind::Name, "wasd") => KeySet::Wasd,
                    _ => return Err(bad()),
                };
                self.next();
                if !(self.peek().kind == TokenKind::Name && self.peek().value == "keys") {
                    return Err(bad());
                }
                self.next();
                BehaviourSyntax::MovesWith(set)
            }
            "chases" | "follows" => {
                if self.at_line_end() {
                    return Err(self.not_understood());
                }
                let target = self.additive()?;
                if word == "chases" { BehaviourSyntax::Chases(target) } else { BehaviourSyntax::Follows(target) }
            }
            "wanders" => BehaviourSyntax::Wanders,
            _ => BehaviourSyntax::Stops,
        })
    }

    fn if_statement(&mut self, depth: usize) -> PResult<Stmt> {
        let line = self.next().line;
        let mut branches = Vec::new();
        if self.at_line_end() {
            return Err(MonsoonError::with_try(
                line,
                "You started an `if` but didn't say what to check.",
                "if age is more than 18",
            ));
        }
        let cond = self.expr()?;
        branches.push(Branch {
            cond,
            body: self.block("if", depth, line)?,
        });
        let mut else_body = None;
        while self.is_word("else") {
            let o_line = self.next().line;
            if self.eat_word("if") {
                if self.at_line_end() {
                    return Err(MonsoonError::with_try(
                        o_line,
                        "You started an `if` but didn't say what to check.",
                        "else if age is more than 18",
                    ));
                }
                let cond = self.expr()?;
                branches.push(Branch {
                    cond,
                    body: self.block("else if", depth, o_line)?,
                });
            } else {
                else_body = Some(self.block("else", depth, o_line)?);
                break;
            }
        }
        Ok(Stmt {
            line,
            kind: StmtKind::If {
                branches,
                else_body,
            },
        })
    }

    fn repeat(&mut self, depth: usize) -> PResult<Stmt> {
        let line = self.next().line;
        let need_how = || {
            MonsoonError::with_try(
                line,
                "`repeat` needs to know how many times or until when.",
                "repeat 3 times",
            )
        };
        if self.eat_word("until") {
            if self.at_line_end() {
                return Err(MonsoonError::with_try(
                    line,
                    "You started a `repeat until` but didn't say what to wait for.",
                    "repeat until guess is secret",
                ));
            }
            let cond = self.expr()?;
            let body = self.block("repeat until", depth, line)?;
            return Ok(Stmt {
                line,
                kind: StmtKind::RepeatUntil { cond, body },
            });
        }
        if self.at_line_end() {
            return Err(need_how());
        }
        let count = self.expr()?;
        if !self.eat_word("times") {
            return Err(need_how());
        }
        let body = self.block("repeat", depth, line)?;
        Ok(Stmt {
            line,
            kind: StmtKind::RepeatTimes { count, body },
        })
    }

    fn for_each(&mut self, depth: usize) -> PResult<Stmt> {
        let line = self.next().line;
        let need_what = || {
            MonsoonError::with_try(
                line,
                "`for each` needs a name and what to go through.",
                "for each n from 1 to 10",
            )
        };
        if !self.eat_word("each") {
            return Err(need_what());
        }
        let name = self.new_name(|_| need_what())?;
        if self.eat_word("from") {
            let from = self.expr()?;
            if !self.eat_word("to") {
                return Err(need_what());
            }
            let to = self.expr()?;
            let body = self.block("for each", depth, line)?;
            return Ok(Stmt {
                line,
                kind: StmtKind::ForRange {
                    name,
                    from,
                    to,
                    body,
                },
            });
        }
        if self.eat_word("in") {
            let list = self.expr()?;
            let body = self.block("for each", depth, line)?;
            return Ok(Stmt {
                line,
                kind: StmtKind::ForList { name, list, body },
            });
        }
        Err(need_what())
    }

    fn define(&mut self, depth: usize) -> PResult<Stmt> {
        let line = self.next().line;
        if depth > 0 {
            return Err(MonsoonError::new(
                line,
                "Make new words with `to` at the start of a line, not inside another block.",
            ));
        }
        let name = self.new_name(|p| p.not_understood())?;
        let mut params = Vec::new();
        if self.eat_word("with") {
            params.push(self.new_name(|p| p.not_understood())?);
            while self.is_symbol(",") {
                self.next();
                params.push(self.new_name(|p| p.not_understood())?);
            }
        }
        let body = self.block("to", depth, line)?;
        Ok(Stmt {
            line,
            kind: StmtKind::Define { name, params, body },
        })
    }

    /// `choose "Yes", "No"`, as the whole right side of a `=` line.
    fn choose(&mut self) -> PResult<Expr> {
        let line = self.peek().line;
        self.next();
        if self.at_line_end() {
            return Err(MonsoonError::new(line, CHOOSE_FEW));
        }
        self.deeper()?;
        let (items, d) = self.comma_list_d()?;
        self.shallower(1);
        let literal = |e: &Expr| matches!(e.kind, ExprKind::Num(_) | ExprKind::Text(_) | ExprKind::Bool(_));
        if items.len() == 1 && literal(&items[0]) {
            return Err(MonsoonError::new(line, CHOOSE_FEW));
        }
        if items.len() > 6 {
            return Err(MonsoonError::new(line, CHOOSE_MANY));
        }
        Ok(self.node(line, ExprKind::Choose(items), d + 1)?.0)
    }

    fn comma_list(&mut self) -> PResult<Vec<Expr>> {
        Ok(self.comma_list_d()?.0)
    }

    /// The items and the depth of the deepest one.
    fn comma_list_d(&mut self) -> PResult<(Vec<Expr>, usize)> {
        let (first, mut deepest) = self.expr_d()?;
        let mut items = vec![first];
        while self.is_symbol(",") {
            self.next();
            let (item, d) = self.expr_d()?;
            deepest = deepest.max(d);
            items.push(item);
        }
        Ok((items, deepest))
    }

    // ---- expressions ----
    //
    // Every parsing function below also returns the depth of the tree it built:
    // a leaf is depth 1 and a node is 1 + the deepest child, so `1 + 1 + 1`
    // (2 operators) has depth 3. A tree deeper than 200 fails (D11), so the
    // checker and compiler can walk any tree the parser hands them.
    // `expr_depth` separately bounds the parser's own recursion.

    fn expr(&mut self) -> PResult<Expr> {
        Ok(self.expr_d()?.0)
    }

    fn additive(&mut self) -> PResult<Expr> {
        Ok(self.additive_d()?.0)
    }

    /// Build a node of the given depth, failing if the tree is too deep.
    fn node(&self, line: usize, kind: ExprKind, depth: usize) -> PResult<(Expr, usize)> {
        if depth > MAX_EXPR_DEPTH {
            return Err(MonsoonError::new(line, TOO_COMPLICATED));
        }
        Ok((Expr { line, kind }, depth))
    }

    fn expr_d(&mut self) -> PResult<(Expr, usize)> {
        self.or()
    }

    fn or(&mut self) -> PResult<(Expr, usize)> {
        let (mut left, mut ld) = self.and()?;
        while self.is_word("or") {
            let line = self.next().line;
            let (right, rd) = self.and()?;
            let kind = ExprKind::Logic {
                op: LogicOp::Or,
                left: bx(left),
                right: bx(right),
            };
            (left, ld) = self.node(line, kind, 1 + ld.max(rd))?;
        }
        Ok((left, ld))
    }

    fn and(&mut self) -> PResult<(Expr, usize)> {
        let (mut left, mut ld) = self.not()?;
        while self.is_word("and") {
            let line = self.next().line;
            let (right, rd) = self.not()?;
            let kind = ExprKind::Logic {
                op: LogicOp::And,
                left: bx(left),
                right: bx(right),
            };
            (left, ld) = self.node(line, kind, 1 + ld.max(rd))?;
        }
        Ok((left, ld))
    }

    fn not(&mut self) -> PResult<(Expr, usize)> {
        if self.is_word("not") {
            let line = self.next().line;
            self.deeper()?;
            let (value, d) = self.not()?;
            self.shallower(1);
            return self.node(line, ExprKind::Not(bx(value)), 1 + d);
        }
        self.comparison()
    }

    fn comparison(&mut self) -> PResult<(Expr, usize)> {
        let (left, ld) = self.additive_d()?;
        let line = self.peek().line;
        let op = if self.eat_word("contains") {
            CompareOp::Contains
        } else if self.eat_word("is") {
            if self.eat_word("not") {
                CompareOp::IsNot
            } else if self.eat_word("more") {
                self.than(CompareOp::More)?
            } else if self.eat_word("less") {
                self.than(CompareOp::Less)?
            } else if self.eat_word("at") {
                if self.eat_word("least") {
                    CompareOp::AtLeast
                } else if self.eat_word("most") {
                    CompareOp::AtMost
                } else {
                    return Err(self.not_understood());
                }
            } else {
                CompareOp::Is
            }
        } else {
            return Ok((left, ld));
        };
        let (right, rd) = self.additive_d()?;
        let kind = ExprKind::Compare {
            op,
            left: bx(left),
            right: bx(right),
        };
        self.node(line, kind, 1 + ld.max(rd))
    }

    fn than(&mut self, op: CompareOp) -> PResult<CompareOp> {
        if !self.eat_word("than") {
            return Err(self.not_understood());
        }
        Ok(op)
    }

    fn additive_d(&mut self) -> PResult<(Expr, usize)> {
        let (mut left, mut ld) = self.multiplicative()?;
        while self.is_symbol("+") || self.is_symbol("-") {
            let t = self.next();
            let (right, rd) = self.multiplicative()?;
            let op = if t.value == "+" {
                BinOp::Add
            } else {
                BinOp::Sub
            };
            let kind = ExprKind::Binary {
                op,
                left: bx(left),
                right: bx(right),
            };
            (left, ld) = self.node(t.line, kind, 1 + ld.max(rd))?;
        }
        Ok((left, ld))
    }

    fn multiplicative(&mut self) -> PResult<(Expr, usize)> {
        let (mut left, mut ld) = self.unary()?;
        while self.is_symbol("*") || self.is_symbol("/") {
            let t = self.next();
            let (right, rd) = self.unary()?;
            let op = if t.value == "*" {
                BinOp::Mul
            } else {
                BinOp::Div
            };
            let kind = ExprKind::Binary {
                op,
                left: bx(left),
                right: bx(right),
            };
            (left, ld) = self.node(t.line, kind, 1 + ld.max(rd))?;
        }
        Ok((left, ld))
    }

    fn unary(&mut self) -> PResult<(Expr, usize)> {
        if self.is_symbol("-") {
            let line = self.next().line;
            self.deeper()?;
            let (value, d) = self.unary()?;
            self.shallower(1);
            return self.node(line, ExprKind::Neg(bx(value)), 1 + d);
        }
        self.primary()
    }

    fn primary(&mut self) -> PResult<(Expr, usize)> {
        let t = self.peek().clone();
        let line = t.line;
        match t.kind {
            TokenKind::Number => {
                self.next();
                match t.value.parse::<f64>() {
                    Ok(n) if n.is_finite() => self.node(line, ExprKind::Num(n), 1),
                    _ => Err(MonsoonError::new(line, TOO_BIG)),
                }
            }
            TokenKind::Text => {
                self.next();
                self.node(line, ExprKind::Text(t.value), 1)
            }
            TokenKind::Name => {
                if !self.in_item_index
                    && self.prop_at(0).is_some()
                    && self.peek_at(1).kind == TokenKind::Word
                    && self.peek_at(1).value == "of"
                {
                    return self.prop_expr();
                }
                self.next();
                if self.eat_word("with") {
                    self.deeper()?;
                    let (args, d) = self.comma_list_d()?;
                    self.shallower(1);
                    let kind = ExprKind::CallExpr {
                        name: t.value,
                        args,
                    };
                    return self.node(line, kind, 1 + d);
                }
                self.node(line, ExprKind::Name(t.value), 1)
            }
            TokenKind::Symbol if t.value == "(" => {
                if self.brackets >= MAX_BRACKETS {
                    return Err(MonsoonError::new(line, TOO_MANY_BRACKETS));
                }
                self.next();
                self.brackets += 1;
                let was_index = std::mem::replace(&mut self.in_item_index, false);
                let inner = self.expr_d()?;
                self.in_item_index = was_index;
                if !self.is_symbol(")") {
                    return Err(self.not_understood());
                }
                self.next();
                self.brackets -= 1;
                Ok(inner)
            }
            TokenKind::Word => self.word_expr(&t),
            _ => Err(self.not_understood_at(self.index(0))),
        }
    }

    fn word_expr(&mut self, t: &Token) -> PResult<(Expr, usize)> {
        let line = t.line;
        if COLOURS.contains(&t.value.as_str()) {
            self.next();
            return self.node(line, ExprKind::Text(t.value.clone()), 1);
        }
        let is_prop = self.peek_at(1).kind == TokenKind::Word && self.peek_at(1).value == "of";
        if is_prop && self.prop_at(0).is_some() {
            return self.prop_expr();
        }
        let (kind, d) = match t.value.as_str() {
            "circle" | "square" | "text" => {
                self.next();
                self.deeper()?;
                let shape = match t.value.as_str() {
                    "circle" => ShapeKind::Circle,
                    "square" => ShapeKind::Square,
                    _ => ShapeKind::Text,
                };
                let r = self.shape(shape)?;
                self.shallower(1);
                r
            }
            "picture" => {
                self.next();
                self.deeper()?;
                let r = self.picture(line)?;
                self.shallower(1);
                r
            }
            "yes" | "no" => {
                self.next();
                (ExprKind::Bool(t.value == "yes"), 0)
            }
            "that" => {
                self.next();
                let name = self.peek().clone();
                if name.kind != TokenKind::Name {
                    return Err(MonsoonError::new(line, THAT_NOT_GROUP));
                }
                self.next();
                (ExprKind::That(name.value), 0)
            }
            "choose" => return Err(MonsoonError::new(line, CHOOSE_WHERE)),
            "ask" => {
                self.next();
                self.deeper()?;
                let (prompt, d) = self.additive_d()?;
                self.shallower(1);
                (ExprKind::Ask(bx(prompt)), d)
            }
            "random" => {
                self.next();
                self.deeper()?;
                let r = if self.eat_word("item") {
                    if !self.eat_word("of") {
                        return Err(self.not_understood());
                    }
                    let (list, d) = self.primary()?;
                    (ExprKind::RandomItem(bx(list)), d)
                } else {
                    let (from, fd) = self.additive_d()?;
                    if !self.eat_word("to") {
                        return Err(self.not_understood());
                    }
                    let (to, td) = self.additive_d()?;
                    (
                        ExprKind::Random {
                            from: bx(from),
                            to: bx(to),
                        },
                        fd.max(td),
                    )
                };
                self.shallower(1);
                r
            }
            "round" => {
                self.next();
                self.deeper()?;
                let (value, d) = self.primary()?;
                self.shallower(1);
                (ExprKind::Round(bx(value)), d)
            }
            "item" => {
                self.next();
                self.deeper()?;
                let was_index = std::mem::replace(&mut self.in_item_index, true);
                let index = self.additive_d();
                self.in_item_index = was_index;
                let (index, id) = index?;
                if !self.eat_word("of") {
                    return Err(self.not_understood());
                }
                let (list, ld) = self.additive_d()?;
                self.shallower(1);
                (
                    ExprKind::Item {
                        index: bx(index),
                        list: bx(list),
                    },
                    id.max(ld),
                )
            }
            "length" => {
                self.next();
                if !self.eat_word("of") {
                    return Err(self.not_understood());
                }
                self.deeper()?;
                let (value, d) = self.primary()?;
                self.shallower(1);
                (ExprKind::Length(bx(value)), d)
            }
            "list" => {
                self.next();
                if self.at_line_end() || self.is_symbol(")") {
                    (ExprKind::ListLit(Vec::new()), 0)
                } else {
                    self.deeper()?;
                    let (items, d) = self.comma_list_d()?;
                    self.shallower(1);
                    (ExprKind::ListLit(items), d)
                }
            }
            _ => return Err(self.not_understood_at(self.index(0))),
        };
        self.node(line, kind, 1 + d)
    }

    /// `x of ball`, with the property word still to come.
    fn prop_expr(&mut self) -> PResult<(Expr, usize)> {
        let line = self.peek().line;
        let prop = self.prop_at(0).ok_or_else(|| self.not_understood())?;
        self.next();
        self.next(); // `of`
        self.deeper()?;
        let (thing, d) = self.primary()?;
        self.shallower(1);
        self.node(
            line,
            ExprKind::Prop {
                prop,
                thing: bx(thing),
            },
            1 + d,
        )
    }

    /// A built-in name (any single name or word) or a file name in quotes.
    fn asset_source(&mut self, line: usize, what: &str) -> PResult<AssetSource> {
        let t = self.peek().clone();
        match t.kind {
            TokenKind::Text => {
                self.next();
                Ok(AssetSource::File(t.value))
            }
            TokenKind::Name | TokenKind::Word => {
                self.next();
                Ok(AssetSource::BuiltIn(t.value))
            }
            _ => Err(MonsoonError::new(line, what)),
        }
    }

    /// The `screen` after an `on` (the `on` is the next token).
    fn on_screen(&mut self, line: usize) -> PResult<bool> {
        self.next();
        if !self.eat_word("screen") {
            return Err(MonsoonError::new(line, ON_SCREEN));
        }
        Ok(true)
    }

    /// The rest of a picture after `picture`: its source, then `size` and `at` in any order.
    fn picture(&mut self, line: usize) -> PResult<(ExprKind, usize)> {
        let source = self.asset_source(line, PICTURE_WHAT)?;
        let mut deepest = 0;
        let mut size = None;
        let mut at = None;
        let mut on_screen = false;
        loop {
            let t = self.peek().clone();
            if t.kind != TokenKind::Word {
                break;
            }
            if COLOURS.contains(&t.value.as_str()) {
                let message = PICTURE_COLOUR.replace("{word}", &t.value);
                return Err(MonsoonError::new(t.line, message));
            } else if t.value == "size" && size.is_none() {
                self.next();
                let (value, d) = self.additive_d()?;
                deepest = deepest.max(d);
                size = Some(bx(value));
            } else if t.value == "at" && at.is_none() {
                self.next();
                let (x, xd) = self.additive_d()?;
                if !self.is_symbol(",") {
                    return Err(self.not_understood());
                }
                self.next();
                let (y, yd) = self.additive_d()?;
                deepest = deepest.max(xd).max(yd);
                at = Some((bx(x), bx(y)));
            } else if t.value == "on" && !on_screen {
                on_screen = self.on_screen(t.line)?;
            } else {
                break;
            }
        }
        Ok((ExprKind::Picture { source, size, at, on_screen }, deepest))
    }

    /// The rest of a shape after `circle`, `square` or `text`: its text, then its options in any order.
    fn shape(&mut self, shape: ShapeKind) -> PResult<(ExprKind, usize)> {
        let mut deepest = 0;
        let mut text = None;
        if shape == ShapeKind::Text {
            if self.at_line_end() {
                return Err(self.not_understood());
            }
            let (words, d) = self.additive_d()?;
            deepest = d;
            text = Some(bx(words));
        }
        let mut colour = None;
        let mut size = None;
        let mut at = None;
        let mut on_screen = false;
        loop {
            let t = self.peek().clone();
            if t.kind == TokenKind::Name {
                let message = COLOUR_UNKNOWN.replace("{word}", &t.value);
                return Err(MonsoonError::new(t.line, message));
            }
            if t.kind != TokenKind::Word {
                break;
            }
            if COLOURS.contains(&t.value.as_str()) && colour.is_none() {
                self.next();
                colour = Some(t.value);
            } else if t.value == "size" && size.is_none() {
                self.next();
                let (value, d) = self.additive_d()?;
                deepest = deepest.max(d);
                size = Some(bx(value));
            } else if t.value == "at" && at.is_none() {
                self.next();
                let (x, xd) = self.additive_d()?;
                if !self.is_symbol(",") {
                    return Err(self.not_understood());
                }
                self.next();
                let (y, yd) = self.additive_d()?;
                deepest = deepest.max(xd).max(yd);
                at = Some((bx(x), bx(y)));
            } else if t.value == "on" && !on_screen {
                on_screen = self.on_screen(t.line)?;
            } else {
                break;
            }
        }
        let kind = ExprKind::Shape {
            shape,
            colour,
            size,
            at,
            text,
            on_screen,
        };
        Ok((kind, deepest))
    }
}
