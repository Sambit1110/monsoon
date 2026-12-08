//! The stack machine that runs bytecode, a slice of instructions at a time.

use crate::bytecode::{Chunk, Op, Program, Slot};
use crate::engine::{SoundCmd, ThingId};
use crate::errors::{CHOOSE_FEW, CHOOSE_LIST_SIZE, MonsoonError, OUR_BUG, RUNAWAY};
use crate::host::Host;
use crate::ops;
use crate::value::{List, Value, to_answer};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The most frames (main counts as one) before a program is runaway recursion.
pub const MAX_FRAMES: usize = 10_000;

/// Which task: 0 is main, the rest are event runs.
pub type TaskId = usize;

/// How many instructions `run_program` lets the VM run before it gets control back.
const SLICE: usize = 10_000;

/// Why `Vm::run` handed control back.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// The program ended (at its end, or with `stop`).
    Finished,
    /// The program asks this; call `Vm::answer` with what was typed, then `run` again.
    Ask(String),
    /// The program waits this many seconds; sleep, then `run` again.
    Wait(f64),
    /// A runtime mistake. The VM keeps giving back this same error.
    Error(MonsoonError),
    /// The instruction budget is used up; `run` again to carry on.
    SliceUsed,
    /// An event task reached the end of its block.
    EventDone,
    /// The task says this in the speech box; it carries on at its next `run_task`.
    Say(String),
    /// The task waits for one of these (2 to 6) to be picked: call `Vm::give_choice`.
    Choose(Vec<Value>),
}

/// How a whole run ended.
#[derive(Debug, PartialEq)]
pub enum RunResult {
    Finished,
    /// Input ended while the program was asking.
    Stopped,
    Error(MonsoonError),
}

/// Where a word's frame goes back to.
struct Return {
    /// The word's index in `Program.words`, for its name in messages.
    word: usize,
    /// True for `CallForValue`: the caller needs a value given back.
    for_value: bool,
    /// The line of the call instruction.
    line: usize,
}

struct Frame<'p> {
    chunk: &'p Chunk,
    pc: usize,
    /// One slot per local name; empty until set.
    locals: Vec<Option<Value>>,
    /// The value stack's length when the frame started (its arguments already taken off).
    base: usize,
    /// `None` for main.
    back: Option<Return>,
}

/// One line of running code: its own frames, value stack, current line and wait state.
struct Task<'p> {
    frames: Vec<Frame<'p>>,
    stack: Vec<Value>,
    /// The line of the instruction running now.
    line: usize,
    /// The prompt of an `ask` still waiting for `answer`.
    asking: Option<String>,
    /// The choices of a `choose` still waiting for `give_choice`.
    choosing: Option<Vec<Value>>,
    /// Set once the task has finished; asking again gives it back every time.
    done: Option<Step>,
    /// True for an event run, which ends at `EndEvent`.
    event: bool,
    /// The things an event run is about: what `that` means (first side, second side).
    that: [Option<ThingId>; 2],
}

impl<'p> Task<'p> {
    fn new(chunk: &'p Chunk, event: bool, that: [Option<ThingId>; 2]) -> Task<'p> {
        Task {
            frames: vec![Frame {
                chunk,
                pc: 0,
                locals: Vec::new(),
                base: 0,
                back: None,
            }],
            stack: Vec::new(),
            line: chunk.lines.first().copied().unwrap_or(1),
            asking: None,
            choosing: None,
            done: None,
            event,
            that,
        }
    }
}

/// A running program. Frames live on a `Vec`, never on Rust's stack.
pub struct Vm<'p> {
    program: &'p Program,
    /// Every live task, by id (an event run that finished is dropped). The running one is
    /// swapped out into `task` while it runs.
    tasks: HashMap<TaskId, Task<'p>>,
    /// The id the next started task gets; ids are never reused.
    next_id: TaskId,
    task: Task<'p>,
    globals: Vec<Option<Value>>,
    /// Set once a `stop` has run in any task.
    stopped: bool,
    /// The first error in any task; every task then gives it back.
    failed: Option<Step>,
}

type Res<T> = Result<T, MonsoonError>;

/// What one instruction did: carry on, or hand control back.
enum Flow {
    Next,
    Pause(Step),
}

impl<'p> Vm<'p> {
    pub fn new(program: &'p Program) -> Vm<'p> {
        Vm {
            program,
            tasks: HashMap::from([(0, Task::new(&program.main, false, [None, None]))]),
            next_id: 1,
            task: Task::new(&program.main, false, [None, None]),
            globals: vec![None; program.global_names.len()],
            stopped: false,
            failed: None,
        }
    }

    /// Start a new run of event block `event`; its id is never reused.
    pub fn start_event(&mut self, event: usize, that: [Option<ThingId>; 2]) -> TaskId {
        let chunk = &self.program.events[event].chunk;
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.insert(id, Task::new(chunk, true, that));
        id
    }

    /// How many tasks are still held: main, plus event runs that have not finished.
    pub fn live_tasks(&self) -> usize {
        self.tasks.len()
    }

    /// What a global holds, if it has a value.
    pub fn global(&self, slot: u32) -> Option<&Value> {
        self.globals.get(slot as usize).and_then(|v| v.as_ref())
    }

    /// Puts a value in a global (the engine's groups go in this way).
    pub fn set_global(&mut self, slot: u32, v: Value) {
        if let Some(g) = self.globals.get_mut(slot as usize) {
            *g = Some(v);
        }
    }

    /// True once a `stop` has run in any task.
    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// Run the main task for at most `budget` instructions.
    pub fn run(&mut self, host: &mut dyn Host, budget: usize) -> Step {
        self.run_task(0, host, budget)
    }

    /// Run `task` for at most `budget` instructions. Uses only `host.show` and `host.random`.
    pub fn run_task(&mut self, id: TaskId, host: &mut dyn Host, budget: usize) -> Step {
        if let Some(step) = &self.failed {
            return step.clone();
        }
        if self.stopped {
            return Step::Finished;
        }
        // A finished or unknown event run is gone from the map.
        let Some(held) = self.tasks.get_mut(&id) else {
            return Step::EventDone;
        };
        if let Some(step) = &held.done {
            return step.clone();
        }
        if let Some(prompt) = &held.asking {
            return Step::Ask(prompt.clone());
        }
        if let Some(values) = &held.choosing {
            return Step::Choose(values.clone());
        }
        std::mem::swap(&mut self.task, held);
        let step = self.guarded_slice(host, budget);
        let Some(task) = self.tasks.get_mut(&id) else {
            return step;
        };
        std::mem::swap(&mut self.task, task);
        match &step {
            Step::EventDone => {
                self.tasks.remove(&id);
            }
            Step::Finished => task.done = Some(step.clone()),
            Step::Error(_) => self.failed = Some(step.clone()),
            Step::Ask(prompt) => task.asking = Some(prompt.clone()),
            Step::Choose(values) => task.choosing = Some(values.clone()),
            Step::Wait(_) | Step::SliceUsed | Step::Say(_) => {}
        }
        step
    }

    fn guarded_slice(&mut self, host: &mut dyn Host, budget: usize) -> Step {
        // The last line of defence: a bug in the VM becomes R9, never a panic the student sees.
        let result = catch_unwind(AssertUnwindSafe(|| self.slice(host, budget)));
        match result {
            Ok(Ok(step)) => step,
            Ok(Err(e)) => Step::Error(e),
            Err(_) => Step::Error(MonsoonError::new(self.task.line, OUR_BUG)),
        }
    }
    /// Give the waiting `ask` its answer: a number when it looks like one, otherwise the text.
    pub fn answer(&mut self, typed: &str) {
        let Some(main) = self.tasks.get_mut(&0) else {
            return;
        };
        if main.asking.take().is_some() {
            main.stack.push(to_answer(typed));
        }
    }

    /// Give the waiting `choose` of this task the value that was picked.
    pub fn give_choice(&mut self, id: TaskId, v: Value) {
        if let Some(task) = self.tasks.get_mut(&id)
            && task.choosing.take().is_some()
        {
            task.stack.push(v);
        }
    }

    fn slice(&mut self, host: &mut dyn Host, budget: usize) -> Res<Step> {
        for _ in 0..budget {
            if let Flow::Pause(step) = self.step(host)? {
                return Ok(step);
            }
        }
        Ok(Step::SliceUsed)
    }

    fn bug(&self) -> MonsoonError {
        MonsoonError::new(self.task.line, OUR_BUG)
    }

    fn top(&mut self) -> &mut Frame<'p> {
        let i = self.task.frames.len() - 1;
        &mut self.task.frames[i]
    }

    fn pop(&mut self) -> Res<Value> {
        self.task.stack.pop().ok_or_else(|| self.bug())
    }

    fn push(&mut self, v: Value) {
        self.task.stack.push(v);
    }

    /// The value stack's top `n` values, oldest first, taken off the stack.
    fn take(&mut self, n: usize) -> Res<Vec<Value>> {
        let at = self
            .task
            .stack
            .len()
            .checked_sub(n)
            .ok_or_else(|| self.bug())?;
        Ok(self.task.stack.split_off(at))
    }

    fn slot(&mut self, slot: Slot) -> &mut Option<Value> {
        // Slot numbers come from the compiler; a bad one panics and becomes R9.
        match slot {
            Slot::Global(i) => &mut self.globals[i as usize],
            Slot::Local(i) => &mut self.top().locals[i as usize],
        }
    }

    fn slot_name(&mut self, slot: Slot) -> &'p str {
        match slot {
            Slot::Global(i) => &self.program.global_names[i as usize],
            Slot::Local(i) => &self.top().chunk.local_names[i as usize],
        }
    }

    fn jump(&mut self, target: u32) {
        self.top().pc = target as usize;
    }

    fn label(chunk: &Chunk, label: Option<u32>) -> Option<&str> {
        match label.map(|i| &chunk.constants[i as usize]) {
            Some(Value::Text(t)) => Some(t),
            _ => None,
        }
    }

    fn yes_no_top(&self) -> Res<bool> {
        match self.task.stack.last() {
            Some(Value::Bool(b)) => Ok(*b),
            _ => Err(self.bug()),
        }
    }

    fn number_at(&self, from_top: usize) -> Res<f64> {
        let i = self.task.stack.len().checked_sub(from_top + 1);
        match i.and_then(|i| self.task.stack.get(i)) {
            Some(Value::Number(n)) => Ok(*n),
            _ => Err(self.bug()),
        }
    }

    fn set_at(&mut self, from_top: usize, v: Value) -> Res<()> {
        let i = self.task.stack.len().checked_sub(from_top + 1);
        match i.and_then(|i| self.task.stack.get_mut(i)) {
            Some(slot) => {
                *slot = v;
                Ok(())
            }
            None => Err(self.bug()),
        }
    }

    /// Pop right, then left; push `f(left, right)`.
    fn binary(&mut self, f: fn(&Value, &Value, usize) -> Res<Value>, line: usize) -> Res<()> {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(f(&a, &b, line)?);
        Ok(())
    }

    /// Pop right, then left; push yes or no.
    fn compare(&mut self, f: fn(&Value, &Value, usize) -> Res<bool>, line: usize) -> Res<()> {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(Value::Bool(f(&a, &b, line)?));
        Ok(())
    }

    fn step(&mut self, host: &mut dyn Host) -> Res<Flow> {
        let frame = self.top();
        let chunk: &'p Chunk = frame.chunk;
        let pc = frame.pc;
        frame.pc += 1;
        // Instructions come from the compiler; running off the end panics and becomes R9.
        let op = &chunk.code[pc];
        self.task.line = chunk.lines[pc];
        let line = self.task.line;
        match op {
            Op::Constant(i) => self.push(chunk.constants[*i as usize].clone()),
            Op::Bool(b) => self.push(Value::Bool(*b)),
            Op::MakeList(n) => {
                let items = self.take(*n as usize)?;
                self.push(Value::List(List::new(items)));
            }
            Op::Get(slot) => match self.slot(*slot).clone() {
                Some(v) => self.push(v),
                None => {
                    let name = self.slot_name(*slot);
                    return Err(MonsoonError::with_try(
                        line,
                        format!(
                            "`{name}` doesn't have a value yet. Give it one first, like `{name} = 0`."
                        ),
                        format!("{name} = 0"),
                    ));
                }
            },
            Op::Set(slot) => {
                let v = self.pop()?;
                *self.slot(*slot) = Some(v);
            }
            Op::Drop => {
                self.pop()?;
            }
            Op::Plus => self.binary(ops::add, line)?,
            Op::Minus => self.binary(ops::sub, line)?,
            Op::Times => self.binary(ops::mul, line)?,
            Op::Divide => self.binary(ops::div, line)?,
            Op::Negate => {
                let a = self.pop()?;
                self.push(ops::neg(&a, line)?);
            }
            Op::Is => self.compare(|a, b, _| Ok(ops::is(a, b)), line)?,
            Op::IsNot => self.compare(|a, b, _| Ok(ops::is_not(a, b)), line)?,
            Op::More => self.compare(ops::more, line)?,
            Op::Less => self.compare(ops::less, line)?,
            Op::AtLeast => self.compare(ops::at_least, line)?,
            Op::AtMost => self.compare(ops::at_most, line)?,
            Op::Contains => self.compare(ops::contains, line)?,
            Op::NeedYesNo(check) => {
                let top = self.task.stack.last().ok_or_else(|| self.bug())?;
                ops::yes_no(top, check.text(), line)?;
            }
            Op::Not => {
                let yes = self.yes_no_top()?;
                self.set_at(0, Value::Bool(!yes))?;
            }
            Op::Jump(target) => self.jump(*target),
            Op::JumpIfNo(target) => {
                let yes = self.yes_no_top()?;
                self.pop()?;
                if !yes {
                    self.jump(*target);
                }
            }
            Op::Ask => {
                let prompt = self.pop()?;
                return Ok(Flow::Pause(Step::Ask(ops::show(&prompt, line)?)));
            }
            Op::Print => {
                let v = self.pop()?;
                host.show(&ops::show(&v, line)?);
            }
            Op::Choose(n) => {
                let mut values = Vec::new();
                for _ in 0..*n {
                    values.push(self.pop()?);
                }
                values.reverse();
                if values.len() == 1 {
                    let Value::List(list) = values.remove(0) else {
                        return Err(MonsoonError::new(line, CHOOSE_FEW));
                    };
                    values = list.items().clone();
                    if !(2..=6).contains(&values.len()) {
                        return Err(MonsoonError::new(line, CHOOSE_LIST_SIZE.replace("{n}", &values.len().to_string())));
                    }
                }
                for v in &values {
                    ops::show(v, line)?;
                }
                return Ok(Flow::Pause(Step::Choose(values)));
            }
            Op::Say => {
                let v = self.pop()?;
                return Ok(Flow::Pause(Step::Say(ops::show(&v, line)?)));
            }
            Op::Random => {
                let to = self.pop()?;
                let from = self.pop()?;
                let n = ops::random(&from, &to, line, host.random())?;
                self.push(Value::Number(n));
            }
            Op::RandomItem(label) => {
                let list = self.pop()?;
                let v = ops::random_item(&list, line, Self::label(chunk, *label), host.random())?;
                self.push(v);
            }
            Op::Round => {
                let v = self.pop()?;
                self.push(Value::Number(ops::round(&v, line)?));
            }
            Op::Item(label) => {
                let index = self.pop()?;
                let list = self.pop()?;
                let v = ops::item(&list, &index, line, Self::label(chunk, *label))?;
                self.push(v);
            }
            Op::Length => {
                let v = self.pop()?;
                self.push(Value::Number(ops::length(&v, line)?));
            }
            Op::ListAdd(label) => {
                let list = self.pop()?;
                let v = self.pop()?;
                ops::list_add(&v, &list, line, Self::label(chunk, *label))?;
            }
            Op::ListRemove(label) => {
                let list = self.pop()?;
                let v = self.pop()?;
                ops::list_remove(&v, &list, line, Self::label(chunk, *label))?;
            }
            Op::RepeatStart => {
                let count = self.pop()?;
                self.push(Value::Number(ops::times(&count, line)?));
            }
            Op::RepeatNext(done) => {
                // As TypeScript's `for (i = count; i > 0; i--)`.
                let count = self.number_at(0)?;
                if count > 0.0 {
                    self.set_at(0, Value::Number(count - 1.0))?;
                } else {
                    self.pop()?;
                    self.jump(*done);
                }
            }
            Op::CountStart => {
                let to = self.pop()?;
                let from = self.pop()?;
                let (a, b) = ops::range_bounds(&from, &to, line)?;
                self.push(Value::Number(a));
                self.push(Value::Number(b));
            }
            Op::CountNext(slot, done) => self.count_next(*slot, *done)?,
            Op::ListStart(label) => {
                let list = self.pop()?;
                let items = ops::iter_snapshot(&list, line, Self::label(chunk, *label))?;
                self.push(Value::List(List::new(items)));
                self.push(Value::Number(0.0));
            }
            Op::ListNext(slot, done) => {
                let i = self.number_at(0)? as usize;
                let snapshot = match self
                    .task
                    .stack
                    .len()
                    .checked_sub(2)
                    .map(|at| &self.task.stack[at])
                {
                    Some(Value::List(l)) => l.clone(),
                    _ => return Err(self.bug()),
                };
                // The borrow of the snapshot's items ends with this statement.
                let item = snapshot.items().get(i).cloned();
                match item {
                    Some(v) => {
                        *self.slot(*slot) = Some(v);
                        self.set_at(0, Value::Number((i + 1) as f64))?;
                    }
                    None => {
                        self.take(2)?;
                        self.jump(*done);
                    }
                }
            }
            Op::Call(word, argc) => self.call(*word, *argc, false, line)?,
            Op::CallForValue(word, argc) => self.call(*word, *argc, true, line)?,
            Op::GiveBack => {
                let v = self.pop()?;
                return self.leave(Some(v));
            }
            Op::EndWord => return self.leave(None),
            Op::Stop => {
                self.stopped = true;
                return Ok(Flow::Pause(Step::Finished));
            }
            Op::End => return Ok(Flow::Pause(Step::Finished)),
            Op::EndEvent => return Ok(Flow::Pause(Step::EventDone)),
            Op::MakeShape(kind, on_screen) => {
                let text = self.pop()?;
                let y = self.pop()?;
                let x = self.pop()?;
                let size = self.pop()?;
                let colour = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                let v = ops::make_shape(stage, *kind, &colour, &size, &x, &y, &text, *on_screen, line)?;
                self.push(v);
            }
            Op::Move(dir) => {
                let amount = self.pop()?;
                let thing = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::move_shape(stage, &thing, *dir, &amount, line)?;
            }
            Op::MoveTo => {
                let y = self.pop()?;
                let x = self.pop()?;
                let thing = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::move_to(stage, &thing, &x, &y, line)?;
            }
            Op::GetProp(prop) => {
                let thing = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                let v = ops::get_prop(stage, *prop, &thing, line)?;
                self.push(v);
            }
            Op::SetProp(prop) => {
                let value = self.pop()?;
                let thing = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::set_prop(stage, *prop, &thing, &value, line)?;
            }
            Op::RemoveThing => {
                let thing = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::remove_shape(stage, &thing, line)?;
            }
            Op::Behave(code) => {
                let target = if matches!(*code, 2 | 3) { Some(self.pop()?) } else { None };
                let thing = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::behave(stage, *code, &thing, target.as_ref(), line)?;
            }
            Op::That(side) => {
                let id = self.task.that.get(*side as usize).copied().flatten().ok_or_else(|| self.bug())?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                let v = ops::thing_value(stage, id);
                self.push(v);
            }
            Op::AddToGroup => {
                let y = self.pop()?;
                let x = self.pop()?;
                let group = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::add_to_group(stage, &group, &x, &y, line)?;
            }
            Op::CameraFollows => {
                let target = self.pop()?;
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::camera_follows(stage, &target, line)?;
            }
            Op::Background => {
                let v = self.pop()?;
                let colour = ops::colour_for(&v, line)?;
                host.stage().ok_or_else(|| self.bug())?.set_background(colour);
            }
            Op::Ground(c) => {
                let name = match chunk.constants.get(*c as usize) {
                    Some(Value::Text(t)) => t.to_string(),
                    _ => return Err(self.bug()),
                };
                let stage = host.stage().ok_or_else(|| self.bug())?;
                ops::set_ground(stage, &name, line)?;
            }
            Op::GoTo(a) => {
                let stage = host.stage().ok_or_else(|| self.bug())?;
                stage.go_to(crate::engine::AreaId(*a));
            }
            Op::MakePicture(c, on_screen) => {
                let y = self.pop()?;
                let x = self.pop()?;
                let size = self.pop()?;
                let name = match chunk.constants.get(*c as usize) {
                    Some(Value::Text(t)) => t.to_string(),
                    _ => return Err(self.bug()),
                };
                let stage = host.stage().ok_or_else(|| self.bug())?;
                let v = ops::make_picture(stage, &name, &size, &x, &y, *on_screen, line)?;
                self.push(v);
            }
            Op::PlaySound(c) | Op::PlayMusic(c) => {
                let name = match chunk.constants.get(*c as usize) {
                    Some(Value::Text(t)) => t.to_string(),
                    _ => return Err(self.bug()),
                };
                let stage = host.stage().ok_or_else(|| self.bug())?;
                // A name the game has no sound for plays nothing.
                if let Some(sound) = stage.names().sound(&name) {
                    stage.queue_sound(if matches!(op, Op::PlayMusic(_)) {
                        SoundCmd::Music(sound)
                    } else {
                        SoundCmd::Play(sound)
                    });
                }
            }
            Op::StopMusic => {
                host.stage().ok_or_else(|| self.bug())?.queue_sound(SoundCmd::StopMusic);
            }
            Op::Wait => {
                let v = self.pop()?;
                let seconds = ops::wait_seconds(&v, line)?;
                return Ok(Flow::Pause(Step::Wait(seconds)));
            }
        }
        Ok(Flow::Next)
    }

    /// The stack holds the next number (or `no` once the count is over) and the last number.
    fn count_next(&mut self, slot: Slot, done: u32) -> Res<()> {
        let to = self.number_at(0)?;
        let next = match self
            .task
            .stack
            .len()
            .checked_sub(2)
            .map(|at| &self.task.stack[at])
        {
            Some(Value::Number(n)) => *n,
            Some(Value::Bool(false)) => {
                self.take(2)?;
                self.jump(done);
                return Ok(());
            }
            _ => return Err(self.bug()),
        };
        *self.slot(slot) = Some(Value::Number(next));
        // As TypeScript's `for (n = from; step > 0 ? n <= to : n >= to; n += step)`. While
        // counting, `next` is on the start side of `to`, so the step is toward `to`. At `to`
        // the count is over, unless adding 1 no longer changes the number (from about 2^53),
        // where TypeScript's loop never ends.
        let after = if next == to {
            if next + 1.0 == next {
                Value::Number(next)
            } else {
                Value::Bool(false)
            }
        } else if to > next {
            Value::Number(next + 1.0)
        } else {
            Value::Number(next - 1.0)
        };
        self.set_at(1, after)
    }

    fn call(&mut self, word: u32, argc: u32, for_value: bool, line: usize) -> Res<()> {
        if self.task.frames.len() >= MAX_FRAMES {
            return Err(MonsoonError::new(line, RUNAWAY));
        }
        let chunk = &self.program.words[word as usize];
        let args = self.take(argc as usize)?;
        // A word's own names start empty on every call.
        let mut locals = vec![None; chunk.local_names.len().max(args.len())];
        for (slot, arg) in locals.iter_mut().zip(args) {
            *slot = Some(arg);
        }
        self.task.frames.push(Frame {
            chunk,
            pc: 0,
            locals,
            base: self.task.stack.len(),
            back: Some(Return {
                word: word as usize,
                for_value,
                line,
            }),
        });
        Ok(())
    }

    /// Leave the running word, giving back `value` if it has one.
    fn leave(&mut self, value: Option<Value>) -> Res<Flow> {
        if self.task.frames.len() == 1 {
            // Only words give back, so this is main (or an event) ending, as a top-level
            // `return` would.
            return Ok(Flow::Pause(if self.task.event {
                Step::EventDone
            } else {
                Step::Finished
            }));
        }
        let frame = self.task.frames.pop().ok_or_else(|| self.bug())?;
        self.task.stack.truncate(frame.base);
        let back = frame.back.ok_or_else(|| self.bug())?;
        if back.for_value {
            match value {
                Some(v) => self.push(v),
                None => {
                    let name = &self.program.words[back.word].name;
                    return Err(MonsoonError::new(
                        back.line,
                        format!("`{name}` doesn't give back a value, so it can't be used here."),
                    ));
                }
            }
        }
        Ok(Flow::Next)
    }
}

/// Run a whole program, giving the host each `ask` and `wait`.
pub fn run_program(program: &Program, host: &mut dyn Host) -> RunResult {
    let mut vm = Vm::new(program);
    loop {
        match vm.run(host, SLICE) {
            Step::Finished => return RunResult::Finished,
            Step::Error(e) => return RunResult::Error(e),
            Step::SliceUsed => {}
            // Only event tasks give this, and `run_program` runs only main.
            Step::EventDone => return RunResult::Finished,
            Step::Ask(prompt) => match host.ask(&prompt) {
                Some(typed) => vm.answer(&typed),
                None => return RunResult::Stopped,
            },
            Step::Wait(seconds) => host.sleep(seconds),
            // `say` is a compile error in a text program, so this is never reached.
            Step::Say(_) | Step::Choose(_) => {
                let line = vm.tasks.get(&0).map_or(1, |t| t.line);
                return RunResult::Error(MonsoonError::new(line, OUR_BUG));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::{Chunk, Op, Program, Slot};
    use crate::errors::{MonsoonError, OUR_BUG};
    use crate::host::ScriptedHost;

    #[test]
    fn a_vm_bug_shows_r9_not_a_panic() {
        // Reading a global slot that doesn't exist makes the VM index out of bounds.
        let main = Chunk {
            name: "main".into(),
            params: vec![],
            code: vec![Op::Get(Slot::Global(5)), Op::End],
            lines: vec![7, 7],
            constants: vec![],
            local_names: vec![],
        };
        let program = Program {
            main,
            words: vec![],
            global_names: vec![],
            events: vec![],
            is_game: false,
            files: vec![],
            world: None,
        };
        let mut vm = Vm::new(&program);
        let mut host = ScriptedHost::new(&[]);
        let want = MonsoonError::new(7, OUR_BUG);
        assert!(matches!(vm.run(&mut host, 100), Step::Error(e) if e == want));
        assert!(matches!(vm.run(&mut host, 100), Step::Error(e) if e == want));
    }
}
