//! Finds mistakes a student can fix before running the program.

use crate::assets::{BUILTIN_PICTURES, BUILTIN_SOUNDS};
use crate::ast::{
    AssetSource, BehaviourSyntax, EventOther, EventTrigger, Expr, ExprKind, Legend, Program, Prop, Stmt, StmtKind,
    WorldMap,
};
use crate::bytecode::{FileKind, FileUse};
use crate::errors::{
    ADD_GROUP_ONLY, AREA_AND_WORLD, AREA_TWICE, AREA_UNKNOWN, AREA_UNKNOWN_HINT, AREAS_NONE, ASK_IN_GAME, DOOR_ALONE, DOOR_MANY, EVENT_NESTED, EVENT_SUBJECT, GAMES_ONLY, GROUP_SET, LEGEND_CHAR, LEGEND_MISSING,
    LEGEND_NEEDS_PICTURE, LEGEND_NO_MAP, LEGEND_TWICE, MUSIC_NONE, MonsoonError, THAT_NOT_GROUP, THAT_OUTSIDE, PICTURE_TYPE, PICTURE_QUOTED, PICTURE_NEEDS_QUOTES, SOUND_QUOTED,
    CHOOSE_IN_TEXT, PICTURE_UNKNOWN, PICTURE_UNKNOWN_HINT, SAY_IN_TEXT, SOUND_TYPE, SOUND_UNKNOWN, SOUND_UNKNOWN_HINT,
};
use crate::suggest::{closest_word, edit_distance};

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
    /// Names assigned at the top level in first-assignment order, then names assigned in event blocks.
    pub globals: Vec<String>,
    /// True if the program has any shape, `move`, property, `background` or event block.
    pub is_game: bool,
    /// Every picture and sound file named in quotes, first use only, in source order.
    pub files: Vec<FileUse>,
    /// The `world` map (one) or the `area` maps, in written order; empty if there are none
    /// (already checked).
    pub maps: Vec<WorldMap>,
    /// The legend lines, in source order (already checked).
    pub legend: Vec<Legend>,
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
const PRINT_FAMILY: &[&str] = &["show", "echo", "puts", "display"];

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
    /// The groups the enclosing `when` block is about (what `that` may name).
    that: Vec<String>,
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
    let mut top_names = assigned_names(&program.body);
    // Legend names are set before line 1.
    let mut globals: Vec<String> = Vec::new();
    for l in &program.legend {
        push_unique(&mut globals, &l.name);
    }
    for n in &top_names {
        push_unique(&mut globals, n);
    }
    for l in &program.legend {
        push_unique(&mut top_names, &l.name);
    }
    for s in &program.body {
        if let StmtKind::Event { body, .. } = &s.kind {
            collect(body, &mut globals);
        }
    }
    let mut c = Checker {
        words: Vec::new(),
        globals,
        top_names,
        legend_names: program.legend.iter().map(|l| l.name.clone()).collect(),
        areas: program.maps.iter().filter_map(|m| m.name.clone()).collect(),
        lines,
    };
    c.legend(&program.legend, &program.maps)?;
    // `that` and `add … at` need groups, so without any game they only get the games message.
    let mut early = Scan::default();
    scan_stmts(&program.body, &mut early);
    if !early.game
        && program.maps.is_empty()
        && let Some((line, word)) = early.group_word
    {
        return Err(MonsoonError::new(line, GAMES_ONLY.replace("{word}", word)));
    }
    let mut body = program.body;
    c.run(&mut body)?;
    let mut found = Scan::default();
    scan_stmts(&body, &mut found);
    if !program.maps.is_empty() {
        found.game = true;
    }
    for l in &program.legend {
        if let Some(AssetSource::File(file)) = &l.picture {
            found.files.push(FileUse {
                kind: FileKind::Picture,
                file: file.clone(),
                line: l.line,
            });
        }
    }
    // Files are listed in source order, whether a legend line or a statement named them first.
    found.files.sort_by_key(|u| u.line);
    let mut seen: Vec<(FileKind, String)> = Vec::new();
    found.files.retain(|u| {
        let key = (u.kind, u.file.clone());
        !seen.contains(&key) && {
            seen.push(key);
            true
        }
    });
    if found.game
        && let Some(line) = found.ask
    {
        return Err(MonsoonError::new(line, ASK_IN_GAME));
    }
    if !found.game
        && let Some((line, word)) = found.play
    {
        return Err(MonsoonError::new(line, GAMES_ONLY.replace("{word}", word)));
    }
    if !found.game
        && let Some(line) = found.say
    {
        return Err(MonsoonError::new(line, SAY_IN_TEXT));
    }
    if !found.game
        && let Some(line) = found.choose
    {
        return Err(MonsoonError::new(line, CHOOSE_IN_TEXT));
    }
    Ok(CheckedProgram {
        body,
        words: c.words,
        globals: c.globals,
        is_game: found.game,
        files: found.files,
        maps: program.maps,
        legend: program.legend,
    })
}

/// What a walk over the whole program found: game features, and the first `ask`.
#[derive(Default)]
struct Scan {
    game: bool,
    ask: Option<usize>,
    /// The first `play` or `stop music`: its line, and the word to name in the message.
    play: Option<(usize, &'static str)>,
    /// The first `that` or `add … at`: its line, and the word to name in the message.
    group_word: Option<(usize, &'static str)>,
    /// The line of the first `say`.
    say: Option<usize>,
    /// The line of the first `choose`.
    choose: Option<usize>,
    files: Vec<FileUse>,
}

impl Scan {
    fn file(&mut self, kind: FileKind, file: &str, line: usize) {
        if !self.files.iter().any(|u| u.kind == kind && u.file == file) {
            self.files.push(FileUse {
                kind,
                file: file.to_string(),
                line,
            });
        }
    }

    fn source(&mut self, kind: FileKind, source: &AssetSource, line: usize) {
        if let AssetSource::File(file) = source {
            self.file(kind, file, line);
        }
    }
}

/// True for a text ending in a picture file extension (any case).
fn looks_like_picture_file(text: &str) -> bool {
    let lower = text.to_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".bmp", ".webp"]
        .iter()
        .any(|e| lower.ends_with(e))
}

fn scan_stmts(body: &[Stmt], f: &mut Scan) {
    for s in body {
        scan_stmt(s, f);
    }
}

fn scan_stmt(s: &Stmt, f: &mut Scan) {
    match &s.kind {
        StmtKind::Assign { value, .. } => scan_expr(value, f),
        StmtKind::Print(v) | StmtKind::Wait(v) | StmtKind::GiveBack(v) | StmtKind::PictureLine(v) => {
            scan_expr(v, f)
        }
        StmtKind::AskStmt(v) => {
            f.ask.get_or_insert(s.line);
            scan_expr(v, f);
        }
        StmtKind::Say(v) => {
            f.say.get_or_insert(s.line);
            scan_expr(v, f);
        }
        StmtKind::If {
            branches,
            else_body,
        } => {
            for b in branches {
                scan_expr(&b.cond, f);
                scan_stmts(&b.body, f);
            }
            if let Some(eb) = else_body {
                scan_stmts(eb, f);
            }
        }
        StmtKind::RepeatTimes { count: e, body } | StmtKind::RepeatUntil { cond: e, body } => {
            scan_expr(e, f);
            scan_stmts(body, f);
        }
        StmtKind::ForRange { from, to, body, .. } => {
            scan_expr(from, f);
            scan_expr(to, f);
            scan_stmts(body, f);
        }
        StmtKind::ForList { list, body, .. } => {
            scan_expr(list, f);
            scan_stmts(body, f);
        }
        StmtKind::ListAdd { value, list } | StmtKind::ListRemove { value, list } => {
            scan_expr(value, f);
            scan_expr(list, f);
        }
        StmtKind::Define { body, .. } => scan_stmts(body, f),
        StmtKind::CallStmt { args, .. } => args.iter().for_each(|a| scan_expr(a, f)),
        StmtKind::Stop => {}
        StmtKind::Move { thing, amount, .. } => {
            f.game = true;
            scan_expr(thing, f);
            scan_expr(amount, f);
        }
        StmtKind::MoveTo { thing, x, y } => {
            f.game = true;
            scan_expr(thing, f);
            scan_expr(x, f);
            scan_expr(y, f);
        }
        StmtKind::Behave { thing, behaviour } => {
            let word = match behaviour {
                BehaviourSyntax::MovesWith(_) => "moves",
                BehaviourSyntax::Chases(_) => "chases",
                BehaviourSyntax::Follows(_) => "follows",
                BehaviourSyntax::Wanders => "wanders",
                BehaviourSyntax::Stops => "stops",
            };
            f.group_word.get_or_insert((s.line, word));
            scan_expr(thing, f);
            if let BehaviourSyntax::Chases(t) | BehaviourSyntax::Follows(t) = behaviour {
                scan_expr(t, f);
            }
        }
        StmtKind::SetProp { prop, thing, value } => {
            f.game = true;
            if *prop == Prop::Picture
                && let ExprKind::Text(t) = &value.kind
                && looks_like_picture_file(t)
            {
                f.file(FileKind::Picture, t, s.line);
            }
            scan_expr(thing, f);
            scan_expr(value, f);
        }
        StmtKind::Background(v) | StmtKind::RemoveThing(v) => {
            f.game = true;
            scan_expr(v, f);
        }
        StmtKind::AddToGroup { x, y, .. } => {
            f.group_word.get_or_insert((s.line, "add … at"));
            scan_expr(x, f);
            scan_expr(y, f);
        }
        StmtKind::CameraFollows(target) => {
            f.group_word.get_or_insert((s.line, "camera"));
            scan_expr(target, f);
        }
        StmtKind::GoTo(_) => f.game = true,
        StmtKind::Ground(source) => {
            f.game = true;
            f.source(FileKind::Picture, source, s.line);
        }
        StmtKind::PlaySound(source) => {
            f.play.get_or_insert((s.line, "play"));
            f.source(FileKind::Sound, source, s.line);
        }
        StmtKind::PlayMusic(source) => {
            f.play.get_or_insert((s.line, "play"));
            f.source(FileKind::Sound, source, s.line);
        }
        StmtKind::StopMusic => {
            f.play.get_or_insert((s.line, "stop music"));
        }
        StmtKind::Event { body, .. } => {
            f.game = true;
            scan_stmts(body, f);
        }
    }
}

fn scan_expr(e: &Expr, f: &mut Scan) {
    match &e.kind {
        ExprKind::Num(_) | ExprKind::Text(_) | ExprKind::Bool(_) | ExprKind::Name(_) => {}
        ExprKind::Binary { left, right, .. }
        | ExprKind::Compare { left, right, .. }
        | ExprKind::Logic { left, right, .. } => {
            scan_expr(left, f);
            scan_expr(right, f);
        }
        ExprKind::Neg(v) | ExprKind::Not(v) | ExprKind::Round(v) | ExprKind::Length(v) => {
            scan_expr(v, f)
        }
        ExprKind::RandomItem(v) => scan_expr(v, f),
        ExprKind::Ask(v) => {
            f.ask.get_or_insert(e.line);
            scan_expr(v, f);
        }
        ExprKind::Choose(items) => {
            f.choose.get_or_insert(e.line);
            for i in items {
                scan_expr(i, f);
            }
        }
        ExprKind::Random { from, to } => {
            scan_expr(from, f);
            scan_expr(to, f);
        }
        ExprKind::Item { index, list } => {
            scan_expr(index, f);
            scan_expr(list, f);
        }
        ExprKind::ListLit(items) => items.iter().for_each(|i| scan_expr(i, f)),
        ExprKind::CallExpr { args, .. } => args.iter().for_each(|a| scan_expr(a, f)),
        ExprKind::Shape { size, at, text, .. } => {
            f.game = true;
            if let Some(s) = size {
                scan_expr(s, f);
            }
            if let Some((x, y)) = at {
                scan_expr(x, f);
                scan_expr(y, f);
            }
            if let Some(t) = text {
                scan_expr(t, f);
            }
        }
        ExprKind::Picture { source, size, at, .. } => {
            f.game = true;
            f.source(FileKind::Picture, source, e.line);
            if let Some(s) = size {
                scan_expr(s, f);
            }
            if let Some((x, y)) = at {
                scan_expr(x, f);
                scan_expr(y, f);
            }
        }
        ExprKind::Prop { thing, .. } => {
            f.game = true;
            scan_expr(thing, f);
        }
        ExprKind::That(_) => {
            f.group_word.get_or_insert((e.line, "that"));
        }
    }
}

struct Checker {
    words: Vec<(String, WordInfo)>,
    globals: Vec<String>,
    /// Names assigned at the top level (the only names an event may be about).
    top_names: Vec<String>,
    /// Names the legend makes into groups.
    legend_names: Vec<String>,
    /// The `area` names, in written order (empty for a `world` or no map).
    areas: Vec<String>,
    lines: Vec<String>,
}

impl Checker {
    /// Check the legend against the map. The first mistake in source order wins.
    fn legend(&self, legend: &[Legend], maps: &[WorldMap]) -> Result<(), MonsoonError> {
        let mut first: Option<MonsoonError> = None;
        let mut note = |e: MonsoonError| {
            if first.as_ref().is_none_or(|f| e.line < f.line) {
                first = Some(e);
            }
        };
        for (i, l) in legend.iter().enumerate() {
            let c = l.ch.to_string();
            if maps.is_empty() {
                note(MonsoonError::new(
                    l.line,
                    LEGEND_NO_MAP.replace("{c}", &c).replace("{name}", &l.name),
                ));
            } else if l.ch == '.' || l.ch == ' ' || l.ch == '#' || l.ch.is_ascii_digit() {
                note(MonsoonError::new(l.line, LEGEND_CHAR.replace("{c}", &c)));
            } else if let Some(earlier) = legend[..i].iter().find(|e| e.ch == l.ch) {
                note(MonsoonError::new(
                    l.line,
                    LEGEND_TWICE
                        .replace("{c}", &c)
                        .replace("{line}", &earlier.line.to_string()),
                ));
            } else if let Some(source) = &l.picture {
                if let Err(e) = self.picture(source, l.line) {
                    note(e);
                }
            } else if !BUILTIN_PICTURES.contains(&l.name.as_str()) {
                let close = closest_word(&l.name, BUILTIN_PICTURES)
                    .filter(|s| edit_distance(&l.name, s) == 1);
                let message = match close {
                    Some(s) => PICTURE_UNKNOWN_HINT
                        .replace("{suggestion}", s)
                        .replace("{word}", &l.name),
                    None => LEGEND_NEEDS_PICTURE
                        .replace("{name}", &l.name)
                        .replace("{c}", &c),
                };
                note(MonsoonError::new(l.line, message));
            }
        }
        // A program has a `world` or `area` maps, never both; area names are all different.
        for (i, m) in maps.iter().enumerate() {
            if m.name.is_some() != maps[0].name.is_some() {
                note(MonsoonError::new(m.line, AREA_AND_WORLD));
                break;
            }
            if let Some(name) = &m.name
                && let Some(earlier) = maps[..i].iter().find(|e| e.name.as_ref() == Some(name))
            {
                note(MonsoonError::new(
                    m.line,
                    AREA_TWICE.replace("{name}", name).replace("{line}", &earlier.line.to_string()),
                ));
                break;
            }
        }
        for map in maps {
            'rows: for (n, (line, row)) in map.rows.iter().enumerate() {
                for ch in row.chars() {
                    let door = map.name.is_some() && ch.is_ascii_digit();
                    if ch != ' ' && ch != '.' && !door && !legend.iter().any(|l| l.ch == ch) {
                        let c = ch.to_string();
                        note(MonsoonError::new(
                            *line,
                            LEGEND_MISSING
                                .replace("{row}", &(n + 1).to_string())
                                .replace("{c}", &c),
                        ));
                        break 'rows;
                    }
                }
            }
        }
        first.or_else(|| door_error(maps)).map_or(Ok(()), Err)
    }

    /// An area name after `go to` or `enters`: the program must have areas, and know this one.
    fn area(&self, name: &str, word: &str, line: usize) -> Result<(), MonsoonError> {
        if self.areas.is_empty() {
            return Err(MonsoonError::new(line, AREAS_NONE.replace("{word}", word)));
        }
        if self.areas.iter().any(|a| a == name) {
            return Ok(());
        }
        let names: Vec<&str> = self.areas.iter().map(String::as_str).collect();
        let message = AREA_UNKNOWN.replace("{name}", name);
        Err(match closest_word(name, &names) {
            Some(s) => {
                let hint = AREA_UNKNOWN_HINT.replace("{name}", name).replace("{suggestion}", s);
                match self.line_with(line, name, s) {
                    Some(t) => MonsoonError::with_try(line, hint, t),
                    None => MonsoonError::new(line, hint),
                }
            }
            None => MonsoonError::new(line, message),
        })
    }

    /// A name from the legend is a group, so nothing else can be stored in it.
    fn not_group(&self, name: &str, line: usize) -> Result<(), MonsoonError> {
        if self.legend_names.iter().any(|n| n == name) {
            return Err(MonsoonError::new(line, GROUP_SET.replace("{name}", name)));
        }
        Ok(())
    }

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
            known: self.legend_names.clone(),
            assigned: self.globals.clone(),
            in_word: false,
            that: Vec::new(),
        };
        for s in body.iter_mut() {
            if let StmtKind::Event { trigger, body } = &mut s.kind {
                self.event(s.line, trigger, body)?;
            } else {
                self.statement(s, &mut top)?;
            }
        }
        Ok(())
    }

    /// A top-level event block: its subjects must be set at the top level.
    fn event(
        &self,
        line: usize,
        trigger: &EventTrigger,
        body: &mut [Stmt],
    ) -> Result<(), MonsoonError> {
        let mut subjects: Vec<&String> = Vec::new();
        match trigger {
            EventTrigger::Touches { thing, other } => {
                subjects.push(thing);
                if let EventOther::Thing(o) = other {
                    subjects.push(o);
                }
            }
            EventTrigger::Clicked(thing) => subjects.push(thing),
            EventTrigger::Enters { thing, area } => {
                self.area(area, "enters", line)?;
                subjects.push(thing);
            }
            EventTrigger::TalksTo { thing, other } => {
                subjects.push(thing);
                subjects.push(other);
            }
            EventTrigger::Key(_) | EventTrigger::Every(_) | EventTrigger::Forever => {}
        }
        for name in subjects.iter() {
            if !self.top_names.contains(name) {
                return Err(MonsoonError::new(
                    line,
                    EVENT_SUBJECT.replace("{name}", name.as_str()),
                ));
            }
        }
        let mut scope = Scope {
            known: self.globals.clone(),
            assigned: self.globals.clone(),
            in_word: false,
            that: subjects.iter().map(|n| n.to_string()).collect(),
        };
        self.statements(body, &mut scope)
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
                self.not_group(name, line)?;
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
            StmtKind::Print(v)
            | StmtKind::AskStmt(v)
            | StmtKind::Wait(v)
            | StmtKind::PictureLine(v)
            | StmtKind::Say(v) => self.expr(v, scope)?,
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
                self.not_group(name, line)?;
                self.expr(from, scope)?;
                self.expr(to, scope)?;
                push_unique(&mut scope.known, name);
                self.statements(body, scope)?;
            }
            StmtKind::ForList { name, list, body } => {
                self.not_group(name, line)?;
                self.expr(list, scope)?;
                push_unique(&mut scope.known, name);
                self.statements(body, scope)?;
            }
            StmtKind::ListAdd { value, list } | StmtKind::ListRemove { value, list } => {
                self.expr(value, scope)?;
                self.expr(list, scope)?;
            }
            StmtKind::Define { params, body, .. } => {
                for p in params.iter() {
                    self.not_group(p, line)?;
                }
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
                    that: Vec::new(),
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
            StmtKind::Move { thing, amount, .. } => {
                self.expr(thing, scope)?;
                self.expr(amount, scope)?;
            }
            StmtKind::MoveTo { thing, x, y } => {
                self.expr(thing, scope)?;
                self.expr(x, scope)?;
                self.expr(y, scope)?;
            }
            StmtKind::PlaySound(source) => self.sound(source, false, line)?,
            StmtKind::PlayMusic(source) => self.sound(source, true, line)?,
            StmtKind::StopMusic => {}
            StmtKind::Behave { thing, behaviour } => {
                self.expr(thing, scope)?;
                if let BehaviourSyntax::Chases(t) | BehaviourSyntax::Follows(t) = behaviour {
                    self.expr(t, scope)?;
                }
            }
            StmtKind::SetProp { prop, thing, value } => {
                if *prop == Prop::Picture
                    && let ExprKind::Text(t) = &value.kind
                    && looks_like_picture_file(t)
                {
                    self.file_type(&AssetSource::File(t.clone()), false, line)?;
                }
                if *prop == Prop::Picture
                    && let ExprKind::Name(word) = &value.kind
                    && self.word(word).is_none()
                    && !scope.known.contains(word)
                    && BUILTIN_PICTURES.contains(&word.as_str())
                {
                    let shape = match &thing.kind {
                        ExprKind::Name(n) => n.as_str(),
                        _ => "shape",
                    };
                    let message = PICTURE_NEEDS_QUOTES.replace("{shape}", shape).replace("{word}", word);
                    return Err(MonsoonError::new(line, message));
                }
                self.expr(thing, scope)?;
                self.expr(value, scope)?;
            }
            StmtKind::Background(v) | StmtKind::RemoveThing(v) => self.expr(v, scope)?,
            StmtKind::AddToGroup { group, x, y } => {
                if !self.legend_names.contains(group) {
                    return Err(MonsoonError::new(line, ADD_GROUP_ONLY));
                }
                self.expr(x, scope)?;
                self.expr(y, scope)?;
            }
            StmtKind::CameraFollows(target) => self.expr(target, scope)?,
            StmtKind::Ground(source) => self.picture(source, line)?,
            StmtKind::GoTo(name) => self.area(name, "go to", line)?,
            // Top-level events are handled in `run`; one reaching here is inside a block.
            StmtKind::Event { .. } => return Err(MonsoonError::new(line, EVENT_NESTED)),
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
            ExprKind::Choose(items) | ExprKind::ListLit(items) => {
                for i in items.iter_mut() {
                    self.expr(i, scope)?;
                }
            }
            ExprKind::CallExpr { name, args } => {
                self.call(name, args, line, scope, false, Place::Value)?;
            }
            ExprKind::Shape { size, at, text, .. } => {
                if let Some(s) = size {
                    self.expr(s, scope)?;
                }
                if let Some((x, y)) = at {
                    self.expr(x, scope)?;
                    self.expr(y, scope)?;
                }
                if let Some(t) = text {
                    self.expr(t, scope)?;
                }
            }
            ExprKind::Picture { source, size, at, .. } => {
                self.picture(source, line)?;
                if let Some(s) = size {
                    self.expr(s, scope)?;
                }
                if let Some((x, y)) = at {
                    self.expr(x, scope)?;
                    self.expr(y, scope)?;
                }
            }
            ExprKind::Prop { thing, .. } => self.expr(thing, scope)?,
            ExprKind::That(name) => {
                if !self.legend_names.contains(name) {
                    return Err(MonsoonError::new(line, THAT_NOT_GROUP));
                }
                if !scope.that.contains(name) {
                    let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
                    return Err(MonsoonError::new(
                        line,
                        THAT_OUTSIDE.replace("{name}", name).replace("{article}", article),
                    ));
                }
            }
        }
        Ok(())
    }

    /// A file must have the right extension; a built-in name must be in the table.
    fn file_type(&self, source: &AssetSource, sound: bool, line: usize) -> Result<(), MonsoonError> {
        if let AssetSource::File(file) = source {
            // A built-in name written in quotes has no extension to check.
            if !sound && !file.contains('.') && BUILTIN_PICTURES.contains(&file.as_str()) {
                return Err(MonsoonError::new(line, PICTURE_QUOTED.replace("{word}", file)));
            }
            let lower = file.to_lowercase();
            if sound && !(lower.ends_with(".wav") || lower.ends_with(".ogg")) {
                return Err(MonsoonError::new(line, SOUND_TYPE.replace("{file}", file)));
            }
            if !sound && !lower.ends_with(".png") {
                return Err(MonsoonError::new(line, PICTURE_TYPE.replace("{file}", file)));
            }
        }
        Ok(())
    }

    fn picture(&self, source: &AssetSource, line: usize) -> Result<(), MonsoonError> {
        if let AssetSource::BuiltIn(word) = source
            && !BUILTIN_PICTURES.contains(&word.as_str())
        {
            let message = match closest_word(word, BUILTIN_PICTURES) {
                Some(s) => PICTURE_UNKNOWN_HINT.replace("{suggestion}", s),
                None => PICTURE_UNKNOWN.to_string(),
            };
            return Err(MonsoonError::new(line, message.replace("{word}", word)));
        }
        self.file_type(source, false, line)
    }

    fn sound(&self, source: &AssetSource, music: bool, line: usize) -> Result<(), MonsoonError> {
        if let AssetSource::BuiltIn(word) = source {
            if music {
                return Err(MonsoonError::new(line, MUSIC_NONE));
            }
            if !BUILTIN_SOUNDS.contains(&word.as_str()) {
                let message = match closest_word(word, BUILTIN_SOUNDS) {
                    Some(s) => SOUND_UNKNOWN_HINT.replace("{suggestion}", s),
                    None => SOUND_UNKNOWN.to_string(),
                };
                return Err(MonsoonError::new(line, message.replace("{word}", word)));
            }
        }
        // Music has no built-in names, so only a sound can be a built-in one in quotes.
        if !music
            && let AssetSource::File(file) = source
            && !file.contains('.')
            && BUILTIN_SOUNDS.contains(&file.as_str())
        {
            return Err(MonsoonError::new(line, SOUND_QUOTED.replace("{word}", file)));
        }
        self.file_type(source, true, line)
    }
}

/// Every door digit goes in exactly two areas, once in each. Gives the first mistake in
/// source order.
fn door_error(maps: &[WorldMap]) -> Option<MonsoonError> {
    let mut first: Option<MonsoonError> = None;
    for digit in '0'..='9' {
        // Where the digit is, in reading order: the area index and the row's line.
        let mut at: Vec<(usize, usize)> = Vec::new();
        for (a, map) in maps.iter().enumerate() {
            for (line, row) in &map.rows {
                at.extend(row.chars().filter(|&c| c == digit).map(|_| (a, *line)));
            }
        }
        let d = digit.to_string();
        let error = if at.len() == 1 {
            let area = maps[at[0].0].name.clone().unwrap_or_default();
            Some(MonsoonError::new(at[0].1, DOOR_ALONE.replace("{d}", &d).replace("{area}", &area)))
        } else {
            at.iter()
                .enumerate()
                .find(|(i, (a, _))| *i >= 2 || at[..*i].iter().any(|(b, _)| b == a))
                .map(|(_, (_, line))| MonsoonError::new(*line, DOOR_MANY.replace("{d}", &d)))
        };
        if let Some(e) = error
            && first.as_ref().is_none_or(|f| e.line < f.line)
        {
            first = Some(e);
        }
    }
    first
}
