//! The instructions the VM runs, the compiler that makes them, and the listing that shows them.

use crate::ast::{
    AssetSource, BinOp, CompareOp, Dir, EventOther, EventTrigger, Expr, ExprKind, Key, KeySet, LogicOp, Prop,
    Stmt, StmtKind, BehaviourSyntax,
};
use crate::checker::{CheckedProgram, assigned_names};
use crate::engine::ShapeKind;
use crate::errors::{MonsoonError, OUR_BUG};
use crate::value::{Value, format_value};

/// Where a name lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Global(u32),
    Local(u32),
}

/// Which `need yes/no` check an instruction is making.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    If,
    RepeatUntil,
    And,
    Or,
    Not,
}

impl Check {
    pub fn text(self) -> &'static str {
        match self {
            Check::If => "if",
            Check::RepeatUntil => "repeat until",
            Check::And => "and",
            Check::Or => "or",
            Check::Not => "not",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Constant(u32),
    Bool(bool),
    MakeList(u32),
    Get(Slot),
    Set(Slot),
    Drop,
    Plus,
    Minus,
    Times,
    Divide,
    Negate,
    Is,
    IsNot,
    More,
    Less,
    AtLeast,
    AtMost,
    Contains,
    NeedYesNo(Check),
    Not,
    Jump(u32),
    JumpIfNo(u32),
    Ask,
    Print,
    Random,
    RandomItem(Option<u32>),
    Round,
    Item(Option<u32>),
    Length,
    ListAdd(Option<u32>),
    ListRemove(Option<u32>),
    RepeatStart,
    RepeatNext(u32),
    CountStart,
    CountNext(Slot, u32),
    ListStart(Option<u32>),
    ListNext(Slot, u32),
    Call(u32, u32),
    CallForValue(u32, u32),
    GiveBack,
    EndWord,
    Stop,
    Wait,
    End,
    /// The end of an event block's chunk.
    EndEvent,
    /// Pops text, y, x, size, colour; pushes the shape.
    MakeShape(ShapeKind, bool),
    /// Pops the amount, then the shape.
    Move(Dir),
    /// Pops y, x, then the shape.
    MoveTo,
    /// Pops a shape, pushes the property.
    GetProp(Prop),
    /// Pops the value, then the shape.
    SetProp(Prop),
    /// Pops a shape.
    RemoveThing,
    /// Gives a thing or group a behaviour. 0 arrow keys, 1 wasd keys, 2 chases, 3 follows,
    /// 4 wanders, 5 stops. Pops the target first for 2 and 3, then the thing.
    Behave(u8),
    /// `that coin`: pushes the thing the event is about. 0 is the trigger's first side, 1 the second.
    That(u8),
    /// `add coin at 7, 2`: pops y, x, then the group.
    AddToGroup,
    /// `camera follows hero`: pops a shape or group.
    CameraFollows,
    /// Pops a colour.
    Background,
    /// `ground`: the constant is the picture's name or file.
    Ground(u32),
    /// `go to cave`: the area's index.
    GoTo(u32),
    /// `say`: pops the value and shows it in the speech box, pausing the task until it closes.
    Say,
    /// `choose`: pops this many values (one list, or 2 to 6 choices), shows them in a choice box,
    /// pausing the task until one is picked; pushes the picked value.
    Choose(u8),
    /// Pops y, x, size; the constant is the picture's name or file; pushes the picture.
    MakePicture(u32, bool),
    /// `play sound`: the constant is the sound's name or file.
    PlaySound(u32),
    /// `play music`: the constant is the music's file.
    PlayMusic(u32),
    /// `stop music`.
    StopMusic,
}

#[derive(Debug, Clone)]
pub struct Chunk {
    pub name: String,
    pub params: Vec<String>,
    pub code: Vec<Op>,
    /// The source line of each instruction; same length as `code`.
    pub lines: Vec<usize>,
    pub constants: Vec<Value>,
    /// Parameters first, then the other names assigned in the word.
    pub local_names: Vec<String>,
}

/// What the other side of a `touches` is.
#[derive(Debug, Clone, PartialEq)]
pub enum Other {
    /// A shape, by its global slot.
    Thing(u32),
    Edge,
}

/// What starts an event block. The `u32`s are global slots.
#[derive(Debug, Clone, PartialEq)]
pub enum Trigger {
    Key(crate::ast::Key),
    Touches { thing: u32, other: Other },
    Clicked(u32),
    /// `when hero enters cave`: the subject's global slot and the area's index.
    Enters { thing: u32, area: u32 },
    /// `when hero talks to old_man`: both global slots, and the name the speech box shows (the
    /// second subject as written, with `_` shown as a space).
    TalksTo { thing: u32, other: u32, speaker: String },
    Every(f64),
    Forever,
}

/// An event block: when it runs, and what it does.
#[derive(Debug, Clone)]
pub struct EventChunk {
    pub trigger: Trigger,
    pub chunk: Chunk,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub main: Chunk,
    pub words: Vec<Chunk>,
    pub global_names: Vec<String>,
    pub events: Vec<EventChunk>,
    pub is_game: bool,
    /// Every picture and sound file the program names, first use only, in source order.
    pub files: Vec<FileUse>,
    /// The maps of a game with a `world` block or `area` blocks, if the program has any.
    pub world: Option<World>,
}

/// The maps read from a `world` block (one unnamed area) or `area` blocks, in written order,
/// and the groups the legend makes. The area index is the written order.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    pub areas: Vec<AreaMap>,
    pub groups: Vec<GroupInfo>,
}

/// One map. The tile in column `c` of row `r` has `x = c`, `y = r` (both counted from 1).
#[derive(Debug, Clone, PartialEq)]
pub struct AreaMap {
    /// The area's name, or `""` for a `world`.
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
    pub doors: Vec<Door>,
    /// The start tile of an `area`: its first `@` in reading order, if it has one. Always
    /// `None` for a `world`.
    pub start: Option<(u32, u32)>,
}

/// A door digit in an area's map, at the tile `x, y` (counted from 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Door {
    pub digit: u8,
    pub x: u32,
    pub y: u32,
}

/// One map character that is not empty ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile {
    pub x: u32,
    pub y: u32,
    /// An index into `World::groups`.
    pub group: u32,
}

/// One legend line, as a group.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupInfo {
    pub name: String,
    /// The global slot that holds the group.
    pub slot: u32,
    /// A built-in picture name, or a file name as written.
    pub picture: String,
    pub solid: bool,
    /// True if the legend character makes exactly one tile, counting every area.
    pub single: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Picture,
    Sound,
}

/// A file a program names in quotes.
#[derive(Debug, Clone, PartialEq)]
pub struct FileUse {
    pub kind: FileKind,
    pub file: String,
    pub line: usize,
}

// ---- compiler ----

/// Turn a checked program into bytecode.
pub fn compile_checked(checked: &CheckedProgram) -> Result<Program, MonsoonError> {
    let mut failed = false;
    let mut words = Vec::new();
    for (name, info) in &checked.words {
        let body = checked
            .body
            .iter()
            .find_map(|s| find_define(s, name))
            .unwrap_or(&[]);
        let mut local_names: Vec<String> = info.params.clone();
        for n in assigned_names(body) {
            if !checked.globals.contains(&n) && !info.params.contains(&n) {
                local_names.push(n);
            }
        }
        let mut c = Compiler::new(checked, name, info.params.clone(), local_names, true);
        c.statements(body);
        let line = last_line(body);
        c.emit(Op::EndWord, line);
        failed |= c.failed;
        words.push(c.chunk);
    }
    let mut c = Compiler::new(checked, "main", Vec::new(), Vec::new(), false);
    c.statements(&checked.body);
    let main_stmts: Vec<&Stmt> = checked
        .body
        .iter()
        .filter(|s| !matches!(s.kind, StmtKind::Define { .. } | StmtKind::Event { .. }))
        .collect();
    let line = main_stmts.last().map_or(1, |s| s.line);
    c.emit(Op::End, line);
    failed |= c.failed;
    let mut events = Vec::new();
    for s in &checked.body {
        if let StmtKind::Event { trigger, body } = &s.kind {
            let slot = |name: &str| checked.globals.iter().position(|n| n == name);
            let trigger_ops = match trigger {
                EventTrigger::Key(k) => Some(Trigger::Key(*k)),
                EventTrigger::Touches { thing, other } => slot(thing).and_then(|t| {
                    let other = match other {
                        EventOther::Edge => Some(Other::Edge),
                        EventOther::Thing(o) => slot(o).map(|o| Other::Thing(o as u32)),
                    }?;
                    Some(Trigger::Touches {
                        thing: t as u32,
                        other,
                    })
                }),
                EventTrigger::Clicked(thing) => slot(thing).map(|t| Trigger::Clicked(t as u32)),
                EventTrigger::Enters { thing, area } => slot(thing).zip(area_index(checked, area)).map(
                    |(t, a)| Trigger::Enters { thing: t as u32, area: a },
                ),
                EventTrigger::TalksTo { thing, other } => slot(thing).zip(slot(other)).map(|(t, o)| {
                    Trigger::TalksTo { thing: t as u32, other: o as u32, speaker: other.replace('_', " ") }
                }),
                EventTrigger::Every(n) => Some(Trigger::Every(*n)),
                EventTrigger::Forever => Some(Trigger::Forever),
            };
            let Some(trigger_ops) = trigger_ops else {
                failed = true;
                continue;
            };
            let mut c = Compiler::new(
                checked,
                &event_header(trigger),
                Vec::new(),
                Vec::new(),
                false,
            );
            c.sides = match trigger {
                EventTrigger::Touches { thing, other } => {
                    let mut v = vec![thing.clone()];
                    if let EventOther::Thing(o) = other {
                        v.push(o.clone());
                    }
                    v
                }
                EventTrigger::Clicked(thing) | EventTrigger::Enters { thing, .. } => vec![thing.clone()],
                EventTrigger::TalksTo { thing, other } => vec![thing.clone(), other.clone()],
                _ => Vec::new(),
            };
            c.statements(body);
            c.emit(Op::EndEvent, last_line(body));
            failed |= c.failed;
            events.push(EventChunk {
                trigger: trigger_ops,
                chunk: c.chunk,
            });
        }
    }
    if failed {
        return Err(MonsoonError::new(1, OUR_BUG));
    }
    let world = build_world(checked, &mut failed);
    if failed {
        return Err(MonsoonError::new(1, OUR_BUG));
    }
    Ok(Program {
        main: c.chunk,
        words,
        global_names: checked.globals.clone(),
        events,
        is_game: checked.is_game,
        files: checked.files.clone(),
        world,
    })
}

/// The areas and groups of the maps. One group per legend line, in legend order.
fn build_world(checked: &CheckedProgram, failed: &mut bool) -> Option<World> {
    if checked.maps.is_empty() {
        return None;
    }
    // In an `area` program, an `@` makes things only in the first area that has one.
    let is_area = checked.maps[0].name.is_some();
    let makes_at = checked
        .maps
        .iter()
        .position(|m| m.rows.iter().any(|(_, r)| r.contains('@')));
    let mut areas = Vec::new();
    for (index, map) in checked.maps.iter().enumerate() {
        let mut tiles = Vec::new();
        let mut doors = Vec::new();
        let mut start = None;
        let mut width = 0;
        for (r, (_, row)) in map.rows.iter().enumerate() {
            let columns = row.trim_end_matches(' ').chars().count();
            for (c, ch) in row.chars().enumerate() {
                let (x, y) = (c as u32 + 1, r as u32 + 1);
                if ch == ' ' || ch == '.' {
                    continue;
                }
                if is_area && ch.is_ascii_digit() {
                    doors.push(Door { digit: ch as u8 - b'0', x, y });
                    continue;
                }
                if is_area && ch == '@' {
                    start.get_or_insert((x, y));
                    if makes_at != Some(index) {
                        continue;
                    }
                }
                match checked.legend.iter().position(|l| l.ch == ch) {
                    Some(group) => tiles.push(Tile { x, y, group: group as u32 }),
                    None => *failed = true,
                }
            }
            width = width.max(columns);
        }
        areas.push(AreaMap {
            name: map.name.clone().unwrap_or_default(),
            width: width as u32,
            height: map.rows.len() as u32,
            tiles,
            doors,
            start,
        });
    }
    let mut groups = Vec::new();
    for (i, l) in checked.legend.iter().enumerate() {
        let Some(slot) = checked.globals.iter().position(|n| *n == l.name) else {
            *failed = true;
            continue;
        };
        let picture = match &l.picture {
            Some(AssetSource::BuiltIn(p) | AssetSource::File(p)) => p.clone(),
            None => l.name.clone(),
        };
        let made = areas.iter().flat_map(|a| &a.tiles).filter(|t| t.group as usize == i).count();
        groups.push(GroupInfo {
            name: l.name.clone(),
            slot: slot as u32,
            picture,
            solid: l.solid,
            single: made == 1,
        });
    }
    Some(World { areas, groups })
}

/// The index of the `area` with this name (the order the areas are written in).
fn area_index(checked: &CheckedProgram, name: &str) -> Option<u32> {
    checked.maps.iter().position(|m| m.name.as_deref() == Some(name)).map(|i| i as u32)
}

/// The listing's header line for an event block.
fn event_header(trigger: &EventTrigger) -> String {
    match trigger {
        EventTrigger::Key(k) => {
            let key = match k {
                Key::Left => "left".to_string(),
                Key::Right => "right".to_string(),
                Key::Up => "up".to_string(),
                Key::Down => "down".to_string(),
                Key::Space => "space".to_string(),
                Key::Letter(c) => c.to_string(),
            };
            format!("when {key} key")
        }
        EventTrigger::Touches { thing, other } => match other {
            EventOther::Edge => format!("when {thing} touches edge"),
            EventOther::Thing(o) => format!("when {thing} touches {o}"),
        },
        EventTrigger::Clicked(thing) => format!("when {thing} is clicked"),
        EventTrigger::Enters { thing, area } => format!("when {thing} enters {area}"),
        EventTrigger::TalksTo { thing, other } => format!("when {thing} talks to {other}"),
        EventTrigger::Every(n) => {
            let shown = format_value(&Value::Number(*n));
            let unit = if *n == 1.0 { "second" } else { "seconds" };
            format!("every {shown} {unit}")
        }
        EventTrigger::Forever => "forever".to_string(),
    }
}

fn prop_word(p: Prop) -> &'static str {
    match p {
        Prop::X => "x",
        Prop::Y => "y",
        Prop::Size => "size",
        Prop::Colour => "colour",
        Prop::Text => "text",
        Prop::Picture => "picture",
        Prop::Speed => "speed",
    }
}

fn dir_word(d: Dir) -> &'static str {
    match d {
        Dir::Left => "left",
        Dir::Right => "right",
        Dir::Up => "up",
        Dir::Down => "down",
    }
}

fn find_define<'a>(s: &'a Stmt, word: &str) -> Option<&'a [Stmt]> {
    match &s.kind {
        StmtKind::Define { name, body, .. } if name == word => Some(body),
        _ => None,
    }
}

fn last_line(body: &[Stmt]) -> usize {
    body.last().map_or(1, |s| s.line)
}

struct Compiler<'a> {
    checked: &'a CheckedProgram,
    chunk: Chunk,
    in_word: bool,
    failed: bool,
    /// The names in an event's trigger, first side first: where `that NAME` looks.
    sides: Vec<String>,
}

impl<'a> Compiler<'a> {
    fn new(
        checked: &'a CheckedProgram,
        name: &str,
        params: Vec<String>,
        local_names: Vec<String>,
        in_word: bool,
    ) -> Self {
        Compiler {
            checked,
            chunk: Chunk {
                name: name.to_string(),
                params,
                code: Vec::new(),
                lines: Vec::new(),
                constants: Vec::new(),
                local_names,
            },
            in_word,
            failed: false,
            sides: Vec::new(),
        }
    }

    fn emit(&mut self, op: Op, line: usize) -> usize {
        self.chunk.code.push(op);
        self.chunk.lines.push(line);
        self.chunk.code.len() - 1
    }

    fn here(&self) -> u32 {
        self.chunk.code.len() as u32
    }

    fn patch(&mut self, at: usize, target: u32) {
        match &mut self.chunk.code[at] {
            Op::Jump(t)
            | Op::JumpIfNo(t)
            | Op::RepeatNext(t)
            | Op::CountNext(_, t)
            | Op::ListNext(_, t) => *t = target,
            _ => self.failed = true,
        }
    }

    fn constant(&mut self, v: Value) -> u32 {
        self.chunk.constants.push(v);
        (self.chunk.constants.len() - 1) as u32
    }

    fn label(&mut self, e: &Expr) -> Option<u32> {
        match &e.kind {
            ExprKind::Name(n) => Some(self.constant(Value::Text(n.as_str().into()))),
            _ => None,
        }
    }

    fn slot(&mut self, name: &str) -> Slot {
        if self.in_word
            && let Some(i) = self.chunk.local_names.iter().position(|n| n == name)
        {
            return Slot::Local(i as u32);
        }
        match self.checked.globals.iter().position(|n| n == name) {
            Some(i) => Slot::Global(i as u32),
            None => {
                self.failed = true;
                Slot::Global(0)
            }
        }
    }

    fn word_index(&mut self, name: &str) -> u32 {
        match self.checked.words.iter().position(|(n, _)| n == name) {
            Some(i) => i as u32,
            None => {
                self.failed = true;
                0
            }
        }
    }

    fn statements(&mut self, body: &[Stmt]) {
        for s in body {
            self.statement(s);
        }
    }

    fn statement(&mut self, s: &Stmt) {
        let line = s.line;
        match &s.kind {
            StmtKind::Assign { name, value } => {
                self.expr(value);
                let slot = self.slot(name);
                self.emit(Op::Set(slot), line);
            }
            StmtKind::Say(e) => {
                self.expr(e);
                self.emit(Op::Say, line);
            }
            StmtKind::Print(e) => {
                self.expr(e);
                self.emit(Op::Print, line);
            }
            StmtKind::PictureLine(e) => {
                self.expr(e);
                self.emit(Op::Drop, line);
            }
            StmtKind::AskStmt(e) => {
                self.expr(e);
                self.emit(Op::Ask, line);
                self.emit(Op::Drop, line);
            }
            StmtKind::If {
                branches,
                else_body,
            } => {
                let mut to_end = Vec::new();
                for b in branches {
                    let cl = b.cond.line;
                    self.expr(&b.cond);
                    self.emit(Op::NeedYesNo(Check::If), cl);
                    let skip = self.emit(Op::JumpIfNo(0), cl);
                    self.statements(&b.body);
                    to_end.push(self.emit(Op::Jump(0), line));
                    let next = self.here();
                    self.patch(skip, next);
                }
                if let Some(eb) = else_body {
                    self.statements(eb);
                }
                let end = self.here();
                for j in to_end {
                    self.patch(j, end);
                }
            }
            StmtKind::RepeatTimes { count, body } => {
                self.expr(count);
                self.emit(Op::RepeatStart, line);
                let head = self.here();
                let next = self.emit(Op::RepeatNext(0), line);
                self.statements(body);
                self.emit(Op::Jump(head), line);
                let done = self.here();
                self.patch(next, done);
            }
            StmtKind::RepeatUntil { cond, body } => {
                let head = self.here();
                self.expr(cond);
                self.emit(Op::NeedYesNo(Check::RepeatUntil), line);
                self.emit(Op::Not, line);
                let exit = self.emit(Op::JumpIfNo(0), line);
                self.statements(body);
                self.emit(Op::Jump(head), line);
                let done = self.here();
                self.patch(exit, done);
            }
            StmtKind::ForRange {
                name,
                from,
                to,
                body,
            } => {
                self.expr(from);
                self.expr(to);
                self.emit(Op::CountStart, line);
                let slot = self.slot(name);
                let head = self.here();
                let next = self.emit(Op::CountNext(slot, 0), line);
                self.statements(body);
                self.emit(Op::Jump(head), line);
                let done = self.here();
                self.patch(next, done);
            }
            StmtKind::ForList { name, list, body } => {
                self.expr(list);
                let label = self.label(list);
                self.emit(Op::ListStart(label), line);
                let slot = self.slot(name);
                let head = self.here();
                let next = self.emit(Op::ListNext(slot, 0), line);
                self.statements(body);
                self.emit(Op::Jump(head), line);
                let done = self.here();
                self.patch(next, done);
            }
            StmtKind::ListAdd { value, list } => {
                self.expr(value);
                self.expr(list);
                let label = self.label(list);
                self.emit(Op::ListAdd(label), line);
            }
            StmtKind::ListRemove { value, list } => {
                self.expr(value);
                self.expr(list);
                let label = self.label(list);
                self.emit(Op::ListRemove(label), line);
            }
            StmtKind::Define { .. } => {}
            StmtKind::CallStmt { name, args, .. } => {
                for a in args {
                    self.expr(a);
                }
                let w = self.word_index(name);
                self.emit(Op::Call(w, args.len() as u32), line);
            }
            StmtKind::GiveBack(e) => {
                self.expr(e);
                self.emit(Op::GiveBack, line);
            }
            StmtKind::Stop => {
                self.emit(Op::Stop, line);
            }
            StmtKind::Wait(e) => {
                self.expr(e);
                self.emit(Op::Wait, line);
            }
            StmtKind::Move { thing, dir, amount } => {
                self.expr(thing);
                self.expr(amount);
                self.emit(Op::Move(*dir), line);
            }
            StmtKind::MoveTo { thing, x, y } => {
                self.expr(thing);
                self.expr(x);
                self.expr(y);
                self.emit(Op::MoveTo, line);
            }
            StmtKind::SetProp { prop, thing, value } => {
                self.expr(thing);
                self.expr(value);
                self.emit(Op::SetProp(*prop), line);
            }
            StmtKind::Background(e) => {
                self.expr(e);
                self.emit(Op::Background, line);
            }
            StmtKind::Ground(source) => {
                let c = self.source_constant(source);
                self.emit(Op::Ground(c), line);
            }
            StmtKind::GoTo(name) => match area_index(self.checked, name) {
                Some(a) => {
                    self.emit(Op::GoTo(a), line);
                }
                None => self.failed = true,
            },
            StmtKind::PlaySound(source) => {
                let c = self.source_constant(source);
                self.emit(Op::PlaySound(c), line);
            }
            StmtKind::PlayMusic(source) => {
                let c = self.source_constant(source);
                self.emit(Op::PlayMusic(c), line);
            }
            StmtKind::StopMusic => {
                self.emit(Op::StopMusic, line);
            }
            StmtKind::Behave { thing, behaviour } => {
                self.expr(thing);
                let code = match behaviour {
                    BehaviourSyntax::MovesWith(KeySet::Arrows) => 0,
                    BehaviourSyntax::MovesWith(KeySet::Wasd) => 1,
                    BehaviourSyntax::Chases(t) => {
                        self.expr(t);
                        2
                    }
                    BehaviourSyntax::Follows(t) => {
                        self.expr(t);
                        3
                    }
                    BehaviourSyntax::Wanders => 4,
                    BehaviourSyntax::Stops => 5,
                };
                self.emit(Op::Behave(code), line);
            }
            StmtKind::CameraFollows(e) => {
                self.expr(e);
                self.emit(Op::CameraFollows, line);
            }
            StmtKind::RemoveThing(e) => {
                self.expr(e);
                self.emit(Op::RemoveThing, line);
            }
            StmtKind::AddToGroup { group, x, y } => {
                self.expr(&Expr { line, kind: ExprKind::Name(group.clone()) });
                self.expr(x);
                self.expr(y);
                self.emit(Op::AddToGroup, line);
            }
            // Event blocks are compiled into their own chunks; the checker keeps them top-level.
            StmtKind::Event { .. } => {}
        }
    }

    /// The constant holding a picture's or sound's name or file text.
    fn source_constant(&mut self, source: &AssetSource) -> u32 {
        let (AssetSource::BuiltIn(n) | AssetSource::File(n)) = source;
        self.constant(Value::Text(n.as_str().into()))
    }

    fn default_number(&mut self, n: f64, line: usize) {
        let c = self.constant(Value::Number(n));
        self.emit(Op::Constant(c), line);
    }

    fn expr(&mut self, e: &Expr) {
        let line = e.line;
        match &e.kind {
            ExprKind::That(name) => match self.sides.iter().position(|n| n == name) {
                Some(side) => {
                    self.emit(Op::That(side as u8), line);
                }
                None => self.failed = true,
            },
            ExprKind::Num(n) => {
                let c = self.constant(Value::Number(*n));
                self.emit(Op::Constant(c), line);
            }
            ExprKind::Text(t) => {
                let c = self.constant(Value::Text(t.as_str().into()));
                self.emit(Op::Constant(c), line);
            }
            ExprKind::Bool(b) => {
                self.emit(Op::Bool(*b), line);
            }
            ExprKind::Name(n) => {
                let slot = self.slot(n);
                self.emit(Op::Get(slot), line);
            }
            ExprKind::Binary { op, left, right } => {
                self.expr(left);
                self.expr(right);
                let op = match op {
                    BinOp::Add => Op::Plus,
                    BinOp::Sub => Op::Minus,
                    BinOp::Mul => Op::Times,
                    BinOp::Div => Op::Divide,
                };
                self.emit(op, line);
            }
            ExprKind::Neg(v) => {
                self.expr(v);
                self.emit(Op::Negate, line);
            }
            ExprKind::Compare { op, left, right } => {
                self.expr(left);
                self.expr(right);
                let op = match op {
                    CompareOp::Is => Op::Is,
                    CompareOp::IsNot => Op::IsNot,
                    CompareOp::More => Op::More,
                    CompareOp::Less => Op::Less,
                    CompareOp::AtLeast => Op::AtLeast,
                    CompareOp::AtMost => Op::AtMost,
                    CompareOp::Contains => Op::Contains,
                };
                self.emit(op, line);
            }
            ExprKind::Logic { op, left, right } => {
                let check = match op {
                    LogicOp::And => Check::And,
                    LogicOp::Or => Check::Or,
                };
                self.expr(left);
                self.emit(Op::NeedYesNo(check), line);
                if *op == LogicOp::Or {
                    self.emit(Op::Not, line);
                }
                let short = self.emit(Op::JumpIfNo(0), line);
                self.expr(right);
                self.emit(Op::NeedYesNo(check), line);
                let over = self.emit(Op::Jump(0), line);
                let short_at = self.here();
                self.patch(short, short_at);
                self.emit(Op::Bool(*op == LogicOp::Or), line);
                let end = self.here();
                self.patch(over, end);
            }
            ExprKind::Not(v) => {
                self.expr(v);
                self.emit(Op::NeedYesNo(Check::Not), line);
                self.emit(Op::Not, line);
            }
            ExprKind::Ask(p) => {
                self.expr(p);
                self.emit(Op::Ask, line);
            }
            ExprKind::Random { from, to } => {
                self.expr(from);
                self.expr(to);
                self.emit(Op::Random, line);
            }
            ExprKind::RandomItem(l) => {
                self.expr(l);
                let label = self.label(l);
                self.emit(Op::RandomItem(label), line);
            }
            ExprKind::Round(v) => {
                self.expr(v);
                self.emit(Op::Round, line);
            }
            ExprKind::Item { index, list } => {
                self.expr(list);
                self.expr(index);
                let label = self.label(list);
                self.emit(Op::Item(label), line);
            }
            ExprKind::Length(v) => {
                self.expr(v);
                self.emit(Op::Length, line);
            }
            ExprKind::Choose(items) => {
                for i in items {
                    self.expr(i);
                }
                self.emit(Op::Choose(items.len() as u8), line);
            }
            ExprKind::ListLit(items) => {
                for i in items {
                    self.expr(i);
                }
                self.emit(Op::MakeList(items.len() as u32), line);
            }
            ExprKind::CallExpr { name, args } => {
                for a in args {
                    self.expr(a);
                }
                let w = self.word_index(name);
                self.emit(Op::CallForValue(w, args.len() as u32), line);
            }
            ExprKind::Shape {
                shape,
                colour,
                size,
                at,
                text,
                on_screen,
            } => {
                let colour = colour.as_deref().unwrap_or("white");
                let c = self.constant(Value::Text(colour.into()));
                self.emit(Op::Constant(c), line);
                match size {
                    Some(s) => self.expr(s),
                    None => self.default_number(1.0, line),
                }
                match at {
                    Some((x, y)) => {
                        self.expr(x);
                        self.expr(y);
                    }
                    None => {
                        self.default_number(10.5, line);
                        self.default_number(8.0, line);
                    }
                }
                match text {
                    Some(t) => self.expr(t),
                    None => {
                        let c = self.constant(Value::Text("".into()));
                        self.emit(Op::Constant(c), line);
                    }
                }
                self.emit(Op::MakeShape(*shape, *on_screen), line);
            }
            ExprKind::Picture { source, size, at, on_screen } => {
                match size {
                    Some(s) => self.expr(s),
                    None => self.default_number(1.0, line),
                }
                match at {
                    Some((x, y)) => {
                        self.expr(x);
                        self.expr(y);
                    }
                    None => {
                        self.default_number(10.5, line);
                        self.default_number(8.0, line);
                    }
                }
                let c = self.source_constant(source);
                self.emit(Op::MakePicture(c, *on_screen), line);
            }
            ExprKind::Prop { prop, thing } => {
                self.expr(thing);
                self.emit(Op::GetProp(*prop), line);
            }
        }
    }
}

// ---- listing ----

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn slot_name(program: &Program, chunk: &Chunk, slot: Slot) -> String {
    let (names, i) = match slot {
        Slot::Global(i) => (&program.global_names, i),
        Slot::Local(i) => (&chunk.local_names, i),
    };
    names.get(i as usize).cloned().unwrap_or_else(|| "?".into())
}

fn with_label(chunk: &Chunk, head: &str, label: Option<u32>) -> String {
    match label.and_then(|i| chunk.constants.get(i as usize)) {
        Some(v) => format!("{head} {}", format_value(v)),
        None => head.to_string(),
    }
}

fn constant_text(chunk: &Chunk, i: u32) -> String {
    match chunk.constants.get(i as usize) {
        Some(v) => quote(&format_value(v)),
        None => "?".into(),
    }
}

fn op_text(program: &Program, chunk: &Chunk, op: &Op) -> String {
    let to = |t: &u32| t + 1;
    let word = |i: &u32| {
        program
            .words
            .get(*i as usize)
            .map_or("?".to_string(), |w| w.name.clone())
    };
    match op {
        Op::Constant(i) => match chunk.constants.get(*i as usize) {
            Some(Value::Text(t)) => format!("text {}", quote(t)),
            Some(v) => format!("number {}", format_value(v)),
            None => "number ?".to_string(),
        },
        Op::Bool(true) => "yes".into(),
        Op::Bool(false) => "no".into(),
        Op::MakeList(n) => format!("make list {n}"),
        Op::Get(s) => format!("get {}", slot_name(program, chunk, *s)),
        Op::Set(s) => format!("set {}", slot_name(program, chunk, *s)),
        Op::Drop => "drop".into(),
        Op::Plus => "plus".into(),
        Op::Minus => "minus".into(),
        Op::Times => "times".into(),
        Op::Divide => "divide".into(),
        Op::Negate => "negate".into(),
        Op::Is => "is".into(),
        Op::IsNot => "is not".into(),
        Op::More => "is more than".into(),
        Op::Less => "is less than".into(),
        Op::AtLeast => "is at least".into(),
        Op::AtMost => "is at most".into(),
        Op::Contains => "contains".into(),
        Op::NeedYesNo(c) => format!("need yes/no for \"{}\"", c.text()),
        Op::Not => "not".into(),
        Op::Jump(t) => format!("jump to {}", to(t)),
        Op::JumpIfNo(t) => format!("if no, jump to {}", to(t)),
        Op::Ask => "ask".into(),
        Op::Print => "print".into(),
        Op::Random => "random".into(),
        Op::RandomItem(l) => with_label(chunk, "random item of", *l),
        Op::Round => "round".into(),
        Op::Item(l) => with_label(chunk, "item of", *l),
        Op::Length => "length of".into(),
        Op::ListAdd(l) => with_label(chunk, "add to", *l),
        Op::ListRemove(l) => with_label(chunk, "remove from", *l),
        Op::RepeatStart => "repeat-start".into(),
        Op::RepeatNext(t) => format!("repeat-next, done: jump to {}", to(t)),
        Op::CountStart => "count-start".into(),
        Op::CountNext(s, t) => format!(
            "count-next {}, done: jump to {}",
            slot_name(program, chunk, *s),
            to(t)
        ),
        Op::ListStart(l) => with_label(chunk, "list-start", *l),
        Op::ListNext(s, t) => format!(
            "list-next {}, done: jump to {}",
            slot_name(program, chunk, *s),
            to(t)
        ),
        Op::Call(w, _) => format!("call {}", word(w)),
        Op::CallForValue(w, _) => format!("call {} for a value", word(w)),
        Op::GiveBack => "give back".into(),
        Op::EndWord => "end of word".into(),
        Op::Stop => "stop".into(),
        Op::Wait => "wait".into(),
        Op::End => "end".into(),
        Op::EndEvent => "end of event".into(),
        Op::MakeShape(k, on) => format!("make {}{}", k.name(), if *on { " on screen" } else { "" }),
        Op::Move(d) => format!("move {}", dir_word(*d)),
        Op::MoveTo => "move to".into(),
        Op::GetProp(p) => format!("get {} of", prop_word(*p)),
        Op::SetProp(p) => format!("set {} of", prop_word(*p)),
        Op::RemoveThing => "remove shape".into(),
        Op::Behave(c) => format!(
            "behave {}",
            ["arrow keys", "wasd keys", "chases", "follows", "wanders", "stops"].get(*c as usize).unwrap_or(&"?")
        ),
        Op::That(side) => format!("that (side {side})"),
        Op::AddToGroup => "add to group".into(),
        Op::CameraFollows => "camera follows".into(),
        Op::Background => "background".into(),
        Op::Ground(c) => format!("ground {}", constant_text(chunk, *c)),
        Op::GoTo(a) => format!("go to area {a}"),
        Op::Say => "say".into(),
        Op::Choose(n) => format!("choose {n}"),
        Op::MakePicture(c, on) => format!("make picture {}{}", constant_text(chunk, *c), if *on { " on screen" } else { "" }),
        Op::PlaySound(c) => format!("play sound {}", constant_text(chunk, *c)),
        Op::PlayMusic(c) => format!("play music {}", constant_text(chunk, *c)),
        Op::StopMusic => "stop music".into(),
    }
}

/// A readable list of every instruction: main, then each word, then each event block.
pub fn listing(program: &Program) -> String {
    let mut parts = Vec::new();
    let events = program.events.iter().map(|e| &e.chunk);
    let chunks = std::iter::once(&program.main)
        .chain(program.words.iter())
        .chain(events);
    for chunk in chunks {
        let is_event = program.events.iter().any(|e| std::ptr::eq(&e.chunk, chunk));
        let mut text = if chunk.name == "main" && std::ptr::eq(chunk, &program.main) {
            "main\n".to_string()
        } else if is_event {
            format!("{}\n", chunk.name)
        } else if chunk.params.is_empty() {
            format!("to {}\n", chunk.name)
        } else {
            format!("to {} with {}\n", chunk.name, chunk.params.join(", "))
        };
        for (i, op) in chunk.code.iter().enumerate() {
            let line = chunk.lines.get(i).copied().unwrap_or(1);
            text.push_str(&format!(
                "{:>6}  line {:<4} {}\n",
                i + 1,
                line,
                op_text(program, chunk, op)
            ));
        }
        parts.push(text);
    }
    parts.join("\n")
}
