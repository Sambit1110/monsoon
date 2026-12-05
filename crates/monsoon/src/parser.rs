//! Turn Monsoon source into a syntax tree. Hand-written recursive descent.

use crate::ast::*;
use crate::errors::{MonsoonError, TOO_BIG};
use crate::habits::{else_line, is_other_else_word};
use crate::tokenizer::tokenize;
use crate::tokens::{GAME_WORDS, Token, TokenKind};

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
    let mut parser = Parser {
        tokens,
        lines,
        pos: 0,
        brackets: 0,
        expr_depth: 0,
    };
    parser.program()
}

struct Parser<'a> {
    tokens: Vec<Token>,
    lines: Vec<&'a str>,
    pos: usize,
    /// Brackets open right now.
    brackets: usize,
    /// Tree levels being built right now.
    expr_depth: usize,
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
            TokenKind::Word if GAME_WORDS.contains(&t.value.as_str()) => self.game_word(t),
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

    fn game_word(&self, t: &Token) -> MonsoonError {
        MonsoonError::new(
            t.line,
            format!(
                "`{}` is a game word. Games are coming in a later version of Monsoon.",
                t.value
            ),
        )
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
        if t.kind == TokenKind::Word
            && !GAME_WORDS.contains(&t.value.as_str())
            && !["from", "in", "with"].contains(&t.value.as_str())
        {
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
        Ok(Program { body })
    }

    fn statements(&mut self, depth: usize) -> PResult<Vec<Stmt>> {
        let mut body = Vec::new();
        while !matches!(self.peek().kind, TokenKind::Eof | TokenKind::Dedent) {
            body.push(self.statement(depth)?);
        }
        Ok(body)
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
        if t.kind == TokenKind::Name {
            return self.name_statement();
        }
        if t.kind != TokenKind::Word {
            return Err(self.not_understood_at(self.index(0)));
        }
        if GAME_WORDS.contains(&t.value.as_str()) {
            return Err(self.game_word(&t));
        }

        let kind = match t.value.as_str() {
            "print" => {
                self.next();
                StmtKind::Print(self.expr()?)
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
                if !self.eat_word("from") {
                    return Err(self.not_understood());
                }
                StmtKind::ListRemove {
                    value,
                    list: self.expr()?,
                }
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
                StmtKind::Stop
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
            StmtKind::Assign {
                name: t.value,
                value: self.expr()?,
            }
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
                let inner = self.expr_d()?;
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
        if GAME_WORDS.contains(&t.value.as_str()) {
            return Err(self.game_word(t));
        }
        let (kind, d) = match t.value.as_str() {
            "yes" | "no" => {
                self.next();
                (ExprKind::Bool(t.value == "yes"), 0)
            }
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
                let (index, id) = self.additive_d()?;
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
}
