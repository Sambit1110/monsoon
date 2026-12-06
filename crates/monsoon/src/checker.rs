//! Finds mistakes a student can fix before running the program.

use crate::ast::{Expr, ExprKind, Program, Stmt, StmtKind};
use crate::errors::{MonsoonError, OUR_BUG};
use crate::suggest::closest_word;

#[derive(Debug, Clone, PartialEq)]
pub struct WordInfo {
    pub params: Vec<String>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckedProgram {
    pub body: Vec<Stmt>,
    /// Words made with `to`, in definition order.
    pub words: Vec<(String, WordInfo)>,
    /// Names assigned at the top level, in first-assignment order.
    pub globals: Vec<String>,
}

// Words a suggestion may offer, by where the mistake is.
const STATEMENT_WORDS: &[&str] = &[
    "print",
    "ask",
    "if",
    "else",
    "repeat",
    "for",
    "add",
    "remove",
    "give",
    "stop",
    "wait",
    "to",
    "move",
    "background",
    "when",
    "every",
    "forever",
];
const VALUE_WORDS: &[&str] = &[
    "ask", "not", "list", "item", "length", "random", "round", "yes", "no", "circle", "square",
    "text",
];
// Words other languages use to put text on the screen.
const PRINT_FAMILY: &[&str] = &["show", "say", "echo", "puts", "display"];

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Statement,
    Value,
}

struct Scope {
    known: Vec<String>,
    /// Every name assigned anywhere in this scope (to tell C2 from C1).
    assigned: Vec<String>,
    in_word: bool,
}

fn push_unique(list: &mut Vec<String>, name: &str) {
    if !list.iter().any(|n| n == name) {
        list.push(name.to_string());
    }
}

fn collect(body: &[Stmt], into: &mut Vec<String>) {
    for s in body {
        match &s.kind {
            StmtKind::Assign { name, .. } => push_unique(into, name),
            StmtKind::ForRange { name, body, .. } | StmtKind::ForList { name, body, .. } => {
                push_unique(into, name);
                collect(body, into);
            }
            StmtKind::If {
                branches,
                else_body,
            } => {
                for b in branches {
                    collect(&b.body, into);
                }
                if let Some(eb) = else_body {
                    collect(eb, into);
                }
            }
            StmtKind::RepeatTimes { body, .. } | StmtKind::RepeatUntil { body, .. } => {
                collect(body, into)
            }
            _ => {}
        }
    }
}

/// Names assigned directly in these statements (not inside `to` blocks), unique, in first-seen order.
pub fn assigned_names(body: &[Stmt]) -> Vec<String> {
    let mut into = Vec::new();
    collect(body, &mut into);
    into
}

/// Check a program for mistakes the student can fix before running it.
pub fn check(program: Program, source: &str) -> Result<CheckedProgram, MonsoonError> {
    let lines: Vec<String> = source.split('\n').map(String::from).collect();
    let globals = assigned_names(&program.body);
    let mut c = Checker {
        words: Vec::new(),
        globals,
        lines,
    };
    let mut body = program.body;
    c.run(&mut body)?;
    Ok(CheckedProgram {
        body,
        words: c.words,
        globals: c.globals,
    })
}

struct Checker {
    words: Vec<(String, WordInfo)>,
    globals: Vec<String>,
    lines: Vec<String>,
}

impl Checker {
    fn word(&self, name: &str) -> Option<&WordInfo> {
        self.words.iter().find(|(n, _)| n == name).map(|(_, w)| w)
    }

    fn run(&mut self, body: &mut [Stmt]) -> Result<(), MonsoonError> {
        for s in body.iter() {
            if let StmtKind::Define { name, params, .. } = &s.kind {
                if let Some(earlier) = self.word(name) {
                    return Err(MonsoonError::new(
                        s.line,
                        format!(
                            "You already made a word called `{name}` on line {}. Give this one a different name.",
                            earlier.line
                        ),
                    ));
                }
                self.words.push((
                    name.clone(),
                    WordInfo {
                        params: params.clone(),
                        line: s.line,
                    },
                ));
            }
        }
        let mut top = Scope {
            known: Vec::new(),
            assigned: self.globals.clone(),
            in_word: false,
        };
        self.statements(body, &mut top)
    }

    fn statements(&self, body: &mut [Stmt], scope: &mut Scope) -> Result<(), MonsoonError> {
        for s in body.iter_mut() {
            self.statement(s, scope)?;
        }
        Ok(())
    }

    fn statement(&self, s: &mut Stmt, scope: &mut Scope) -> Result<(), MonsoonError> {
        let line = s.line;
        match &mut s.kind {
            StmtKind::Assign { name, value } => {
                self.expr(value, scope)?;
                if self.word(name).is_some() {
                    return Err(MonsoonError::new(
                        line,
                        format!(
                            "`{name}` is a word you made with `to`, so it can't also hold a value."
                        ),
                    ));
                }
                push_unique(&mut scope.known, name);
            }
            StmtKind::Print(v) | StmtKind::AskStmt(v) | StmtKind::Wait(v) => self.expr(v, scope)?,
            StmtKind::If {
                branches,
                else_body,
            } => {
                for b in branches.iter_mut() {
                    self.expr(&mut b.cond, scope)?;
                    self.statements(&mut b.body, scope)?;
                }
                if let Some(eb) = else_body {
                    self.statements(eb, scope)?;
                }
            }
            StmtKind::RepeatTimes { count, body } => {
                self.expr(count, scope)?;
                self.statements(body, scope)?;
            }
            StmtKind::RepeatUntil { cond, body } => {
                self.expr(cond, scope)?;
                self.statements(body, scope)?;
            }
            StmtKind::ForRange {
                name,
                from,
                to,
                body,
            } => {
                self.expr(from, scope)?;
                self.expr(to, scope)?;
                push_unique(&mut scope.known, name);
                self.statements(body, scope)?;
            }
            StmtKind::ForList { name, list, body } => {
                self.expr(list, scope)?;
                push_unique(&mut scope.known, name);
                self.statements(body, scope)?;
            }
            StmtKind::ListAdd { value, list } | StmtKind::ListRemove { value, list } => {
                self.expr(value, scope)?;
                self.expr(list, scope)?;
            }
            StmtKind::Define { params, body, .. } => {
                let locals = assigned_names(body);
                let mut known = self.globals.clone();
                let mut assigned = self.globals.clone();
                for p in params.iter() {
                    push_unique(&mut known, p);
                    push_unique(&mut assigned, p);
                }
                for l in &locals {
                    push_unique(&mut assigned, l);
                }
                let mut inner = Scope {
                    known,
                    assigned,
                    in_word: true,
                };
                self.statements(body, &mut inner)?;
            }
            StmtKind::CallStmt {
                name,
                args,
                missing_with,
            } => {
                if self.word(name).is_none()
                    && (scope.known.contains(name) || scope.assigned.contains(name))
                {
                    return Err(MonsoonError::with_try(
                        line,
                        format!(
                            "`{name}` is a name, not a word you can run. To see what's in it, use `print`."
                        ),
                        format!("print {name}"),
                    ));
                }
                self.call(name, args, line, scope, *missing_with, Place::Statement)?;
            }
            StmtKind::GiveBack(v) => {
                if !scope.in_word {
                    return Err(MonsoonError::new(
                        line,
                        "`give back` only works inside a `to` block.",
                    ));
                }
                self.expr(v, scope)?;
            }
            StmtKind::Stop => {}
            // Task 5 checks the game statements.
            StmtKind::Move { .. }
            | StmtKind::MoveTo { .. }
            | StmtKind::SetProp { .. }
            | StmtKind::Background(_)
            | StmtKind::RemoveThing(_)
            | StmtKind::Event { .. } => return Err(MonsoonError::new(line, OUR_BUG)),
        }
        Ok(())
    }

    fn call(
        &self,
        name: &str,
        args: &mut [Expr],
        line: usize,
        scope: &Scope,
        missing_with: bool,
        place: Place,
    ) -> Result<(), MonsoonError> {
        let Some(word) = self.word(name) else {
            return Err(self.unknown(name, line, scope, place));
        };
        if missing_with {
            return Err(MonsoonError {
                line,
                message: format!("To give `{name}` its inputs, use `with`."),
                try_instead: self.line_with(line, name, &format!("{name} with")),
            });
        }
        if args.len() != word.params.len() {
            let k = word.params.len();
            let message = if k == 0 {
                format!("`{name}` doesn't need any inputs, but got {}.", args.len())
            } else {
                format!(
                    "`{name}` needs {k} {} ({}), but got {}.",
                    if k == 1 { "input" } else { "inputs" },
                    word.params.join(", "),
                    args.len()
                )
            };
            return Err(MonsoonError::new(line, message));
        }
        for a in args.iter_mut() {
            self.expr(a, scope)?;
        }
        Ok(())
    }

    fn unknown(&self, name: &str, line: usize, scope: &Scope, place: Place) -> MonsoonError {
        if scope.assigned.iter().any(|n| n == name) {
            return MonsoonError::with_try(
                line,
                format!("`{name}` doesn't have a value yet. Give it one first, like `{name} = 0`."),
                format!("{name} = 0"),
            );
        }
        let mut candidates: Vec<&str> = if place == Place::Statement {
            STATEMENT_WORDS.to_vec()
        } else {
            VALUE_WORDS.to_vec()
        };
        candidates.extend(self.words.iter().map(|(n, _)| n.as_str()));
        if place == Place::Value {
            candidates.extend(scope.known.iter().map(|n| n.as_str()));
        }
        let suggestion = if place == Place::Statement && PRINT_FAMILY.contains(&name) {
            Some("print")
        } else {
            closest_word(name, &candidates)
        };
        match suggestion {
            Some(s) => MonsoonError {
                line,
                message: format!("`{name}` isn't a Monsoon word. Did you mean `{s}`?"),
                try_instead: self.line_with(line, name, s),
            },
            None => MonsoonError::new(
                line,
                format!("`{name}` isn't a Monsoon word or a name you've made yet."),
            ),
        }
    }

    /// The student's line with one word swapped, for a `Try:` suggestion.
    fn line_with(&self, line: usize, from: &str, to: &str) -> Option<String> {
        let text = self.lines.get(line.checked_sub(1)?)?.trim();
        let lower = text.to_ascii_lowercase();
        let needle = from.to_ascii_lowercase();
        let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
        let mut from_at = 0;
        while let Some(found) = lower[from_at..].find(&needle) {
            let start = from_at + found;
            let end = start + needle.len();
            let before_ok = !text[..start].chars().next_back().is_some_and(is_word_char);
            let after_ok = !text[end..].chars().next().is_some_and(is_word_char);
            if before_ok && after_ok {
                return Some(format!("{}{}{}", &text[..start], to, &text[end..]));
            }
            from_at = start + text[start..].chars().next().map_or(1, char::len_utf8);
        }
        Some(text.to_string())
    }

    fn expr(&self, e: &mut Expr, scope: &Scope) -> Result<(), MonsoonError> {
        let line = e.line;
        match &mut e.kind {
            ExprKind::Num(_) | ExprKind::Text(_) | ExprKind::Bool(_) => {}
            ExprKind::Name(name) => {
                if let Some(word) = self.word(name) {
                    let name = name.clone();
                    if !word.params.is_empty() {
                        self.call(&name, &mut [], line, scope, false, Place::Value)?;
                    }
                    e.kind = ExprKind::CallExpr { name, args: vec![] };
                } else if !scope.known.contains(name) {
                    return Err(self.unknown(name, line, scope, Place::Value));
                }
            }
            ExprKind::Binary { left, right, .. }
            | ExprKind::Compare { left, right, .. }
            | ExprKind::Logic { left, right, .. } => {
                self.expr(left, scope)?;
                self.expr(right, scope)?;
            }
            ExprKind::Neg(v)
            | ExprKind::Not(v)
            | ExprKind::Round(v)
            | ExprKind::Length(v)
            | ExprKind::Ask(v)
            | ExprKind::RandomItem(v) => self.expr(v, scope)?,
            ExprKind::Random { from, to } => {
                self.expr(from, scope)?;
                self.expr(to, scope)?;
            }
            ExprKind::Item { index, list } => {
                self.expr(index, scope)?;
                self.expr(list, scope)?;
            }
            ExprKind::ListLit(items) => {
                for i in items.iter_mut() {
                    self.expr(i, scope)?;
                }
            }
            ExprKind::CallExpr { name, args } => {
                self.call(name, args, line, scope, false, Place::Value)?;
            }
            // Task 5 checks the game values.
            ExprKind::Shape { .. } | ExprKind::Prop { .. } => {
                return Err(MonsoonError::new(line, OUR_BUG));
            }
        }
        Ok(())
    }
}
