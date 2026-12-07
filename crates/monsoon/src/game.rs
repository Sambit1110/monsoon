//! The game driver: runs a game one screen frame at a time, between the VM and the window.
//!
//! It never reads the clock, files or the terminal. Time comes only from each frame's
//! `dt`, and randomness only from the boxed `random`.

use crate::assets::{AssetNames, PictureId};
use crate::ast::Key;
use crate::bytecode::{Other, Program, Trigger, World};
use crate::engine::{AreaId, DrawItem, Engine, GroupId, SoundCmd, ThingId};
use crate::errors::{MonsoonError, format_error};
use crate::host::Host;
use crate::talk::{Talk, TalkDone, can_talk};
use crate::value::{Group, Value, format_value};
use std::collections::HashSet;
use crate::vm::{TaskId, Step, Vm};

/// Instructions one task may run in one frame.
const BUDGET: usize = 20_000;
/// The longest a frame counts for, in seconds.
const MAX_DT: f64 = 0.1;
/// How often a held key fires again, in seconds.
const KEY_REPEAT: f64 = 0.125;
/// How long a printed line stays on screen, in seconds.
const MESSAGE_SECONDS: f64 = 3.0;
/// How many printed lines show on screen at once.
const MESSAGE_LINES: usize = 3;
const BANNER: &str = "The game has ended. Press Esc to close.";

/// Game logic runs at this many steps a second, whatever the screen's refresh rate.
pub const STEPS_PER_SECOND: f64 = 60.0;
/// The most steps one rendered frame may run; a longer pause drops the rest.
const MAX_STEPS: usize = 6;
/// One step, counted in millionths of a step so the sums stay exact.
const STEP_UNITS: u64 = 1_000_000;

/// Turns real time into whole game steps of 1/60 s. It never reads the clock;
/// the window tells it how much real time has passed.
#[derive(Debug, Clone, Default)]
pub struct FixedStep {
    /// Real time not yet used, in millionths of a step.
    spare: u64,
}

impl FixedStep {
    pub fn new() -> FixedStep {
        FixedStep { spare: 0 }
    }

    /// How many steps are due after `real_dt` more seconds (at most 6).
    /// Negative and NaN times count as 0.
    pub fn steps(&mut self, real_dt: f64) -> usize {
        if real_dt.is_finite() && real_dt > 0.0 {
            let units = (real_dt.min(1000.0) * STEPS_PER_SECOND * STEP_UNITS as f64).round() as u64;
            self.spare += units;
        } else if real_dt == f64::INFINITY {
            self.spare += 1000 * 60 * STEP_UNITS;
        }
        let due = (self.spare / STEP_UNITS) as usize;
        self.spare %= STEP_UNITS;
        due.min(MAX_STEPS)
    }
}

/// What the window tells the game about one frame.
#[derive(Debug, Clone, Default)]
pub struct FrameInput {
    /// Seconds since the last frame.
    pub dt: f64,
    /// The keys held down now.
    pub keys_down: Vec<Key>,
    /// Mouse clicks this frame, in view pixels.
    pub clicks: Vec<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameState {
    Running,
    /// The top-level lines finished and there are no event blocks: nothing runs any more.
    Done,
    Stopped,
    Failed(MonsoonError),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameOutput {
    pub draw: Vec<DrawItem>,
    /// Only the lines printed in this frame.
    pub printed: Vec<String>,
    /// The sound commands for this frame, already limited (see `Engine::take_sounds`).
    pub sounds: Vec<SoundCmd>,
    pub state: GameState,
}

/// One run of the top-level lines (`event: None`) or of an event block.
struct Run {
    id: TaskId,
    event: Option<usize>,
    /// The game time at which it may run again.
    wake: f64,
    /// The task step it last ran in, so a step taken up again after a box closes skips it.
    ran: u64,
    /// The text of its last `say`, which its next `choose` shows.
    said: Option<String>,
}

/// What the driver remembers about one event block.
struct EventState {
    /// The run that has not finished yet.
    running: Option<TaskId>,
    /// `every`: the game time of the next firing.
    next_due: f64,
    /// `touches`: the pairs that were touching at the last check.
    touching: HashSet<Pair>,
    /// `touches` and `clicked`: the run that has not finished yet, for each pair.
    pair_runs: Vec<(Pair, TaskId)>,
}

/// The two sides of one `touches` (the second is `None` for `clicked` and for an edge).
type Pair = (ThingId, Option<ThingId>);

/// The VM's host in a game: shapes, printed lines and randomness.
struct DriverHost<'a> {
    engine: &'a mut Engine,
    printed: &'a mut Vec<String>,
    random: &'a mut dyn FnMut() -> f64,
}

impl Host for DriverHost<'_> {
    fn show(&mut self, text: &str) {
        self.printed.push(text.to_string());
    }
    /// `ask` is a compile error in a game, so this is never reached.
    fn ask(&mut self, _prompt: &str) -> Option<String> {
        None
    }
    /// The driver handles `wait` itself.
    fn sleep(&mut self, _seconds: f64) {}
    fn random(&mut self) -> f64 {
        (self.random)()
    }
    fn stage(&mut self) -> Option<&mut Engine> {
        Some(self.engine)
    }
}

pub struct Game<'p> {
    program: &'p Program,
    vm: Vm<'p>,
    engine: Engine,
    random: Box<dyn FnMut() -> f64>,
    clock: f64,
    runs: Vec<Run>,
    events_started: bool,
    events: Vec<EventState>,
    /// Held keys and the game time each fires next.
    held: Vec<(Key, f64)>,
    /// Every line printed, with the game time it was printed.
    log: Vec<(f64, String)>,
    /// Set once the game is over; every later frame gives this back.
    frozen: Option<(Vec<DrawItem>, GameState)>,
    /// The speech box.
    talk: Talk,
    /// The run whose `choose` is up, and the values its buttons stand for.
    choice: Option<(TaskId, Vec<Value>)>,
    /// Counts the task steps that game time moved on for (a step finished after a box closes
    /// keeps its number).
    step: u64,
    /// Keys held when a box closed: they fire no `when … key` or `talks to` until released.
    swallowed: Vec<Key>,
    /// Was space down (and not swallowed) last frame? `talks to` fires only on a new press.
    space_before: bool,
    /// The task step an `enters` run last finished in. An `enters` run started later in that
    /// step waits for the next frame, so two areas that send the hero to each other hop once a
    /// frame instead of looping forever inside one.
    enters_done: u64,
}

impl<'p> Game<'p> {
    pub fn new(program: &'p Program, random: Box<dyn FnMut() -> f64>) -> Game<'p> {
        Game::with_names(program, AssetNames::builtin(), random)
    }

    /// A game that knows these picture and sound names (the built-ins plus the program's own files).
    pub fn with_names(program: &'p Program, names: AssetNames, random: Box<dyn FnMut() -> f64>) -> Game<'p> {
        let mut vm = Vm::new(program);
        let mut engine = Engine::with_names(names);
        if let Some(world) = &program.world {
            build_world(world, &mut engine, &mut vm);
        }
        Game {
            program,
            vm,
            engine,
            random,
            clock: 0.0,
            runs: vec![Run { id: 0, event: None, wake: 0.0, ran: 0, said: None }],
            events_started: false,
            events: program
                .events
                .iter()
                .map(|_| EventState { running: None, next_due: 0.0, touching: HashSet::new(), pair_runs: Vec::new() })
                .collect(),
            held: Vec::new(),
            log: Vec::new(),
            frozen: None,
            talk: Talk::new(),
            step: 0,
            choice: None,
            swallowed: Vec::new(),
            space_before: false,
            enters_done: 0,
        }
    }

    /// The engine, to look at the things in the game.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// How many printed lines are still remembered for the screen (at most 3).
    pub fn log_len(&self) -> usize {
        self.log.len()
    }

    /// Runs one screen frame.
    pub fn frame(&mut self, input: &FrameInput) -> FrameOutput {
        if let Some((draw, state)) = &self.frozen {
            return FrameOutput { draw: draw.clone(), printed: Vec::new(), sounds: Vec::new(), state: state.clone() };
        }
        let mut printed = Vec::new();
        // A key let go forgets its repeat time, even in a frame that fires no events (a box is
        // up, or just closed), so its next press fires at once.
        self.held.retain(|(k, _)| input.keys_down.contains(k));
        self.swallowed.retain(|k| input.keys_down.contains(k));
        let space_now = input.keys_down.contains(&Key::Space) && !self.swallowed.contains(&Key::Space);
        let space_pressed = space_now && !self.space_before;
        self.space_before = space_now;

        // (1) The clock, only when no box is up. (2) A box that is up gets the keys and clicks:
        // while it stays up the frame skips to drawing; once it closes the frame carries on from
        // the task step with no time passing, and this frame's keys and clicks fire nothing.
        let mut dt = 0.0;
        let mut ended = None;
        if self.talk.is_up() {
            if let Some(done) = self.talk.input(&input.keys_down, &input.clicks) {
                if let (TalkDone::Chose(i), Some((id, values))) = (done, self.choice.take())
                    && let Some(v) = values.get(i)
                {
                    self.vm.give_choice(id, v.clone());
                }
                self.swallowed = input.keys_down.clone();
                ended = self.run_all(&mut printed, &input.keys_down);
            }
        } else {
            dt = if input.dt.is_nan() { 0.0 } else { input.dt.clamp(0.0, MAX_DT) };
            self.clock += dt;
            self.engine.tick(dt);
            self.step += 1;
            if self.events_started {
                self.fire_events(input, space_pressed);
            }
            ended = self.run_all(&mut printed, &input.keys_down);
        }
        // (5) to (7) wait while a box is up, including one put up again after a box closed.
        if !self.talk.is_up() {
            if !matches!(ended, Some(GameState::Stopped | GameState::Failed(_))) {
                self.engine.update(dt, &input.keys_down, &mut *self.random);
                self.engine.check_doors();
                self.start_enters(false);
            }
            if ended.is_none() && self.events_started {
                self.check_touches();
            }
        }

        let state = ended.unwrap_or(if self.runs.is_empty() && !self.events_started {
            GameState::Done
        } else {
            GameState::Running
        });
        for line in &printed {
            self.log.push((self.clock, line.clone()));
        }
        // Keep only what the screen can show: lines under 3 s old, the latest 3.
        let clock = self.clock;
        self.log.retain(|(at, _)| clock - at < MESSAGE_SECONDS);
        let extra = self.log.len().saturating_sub(MESSAGE_LINES);
        self.log.drain(..extra);
        // A game that stops or fails goes quiet.
        if matches!(state, GameState::Stopped | GameState::Failed(_)) {
            self.engine.queue_sound(SoundCmd::StopMusic);
        }
        let sounds = self.engine.take_sounds();
        let draw = self.build_draw(&state);
        // Only a stopped or failed game freezes; a finished one keeps fading its lines.
        if matches!(state, GameState::Stopped | GameState::Failed(_)) {
            self.frozen = Some((draw.clone(), state.clone()));
        }
        FrameOutput { draw, printed, sounds, state }
    }

    /// Step 3: start the event blocks whose trigger has happened. Keys swallowed after a box
    /// closed don't count; `space_pressed` is a new press of space that wasn't swallowed.
    fn fire_events(&mut self, input: &FrameInput, space_pressed: bool) {
        let down: Vec<Key> = input.keys_down.iter().copied().filter(|k| !self.swallowed.contains(k)).collect();
        let fired_keys = self.keys_fired(&down);
        let clicked: Vec<_> = input.clicks.iter().filter_map(|&(x, y)| self.engine.hit(x, y)).collect();
        let program = self.program;
        for i in 0..program.events.len() {
            let fire = match &program.events[i].trigger {
                Trigger::Key(k) => fired_keys.contains(k),
                Trigger::Clicked(slot) => {
                    let sides = self.sides(*slot);
                    for c in &clicked {
                        if sides.contains(c) {
                            self.start_pair(i, (*c, None));
                        }
                    }
                    false
                }
                Trigger::Every(seconds) => {
                    let state = &mut self.events[i];
                    let due = self.clock >= state.next_due;
                    if due {
                        state.next_due += seconds;
                        if state.next_due <= self.clock {
                            state.next_due = self.clock + seconds;
                        }
                    }
                    due
                }
                Trigger::Forever => true,
                Trigger::TalksTo { thing, other, .. } => {
                    if space_pressed && let Some(pair) = self.talker(*thing, *other) {
                        self.start_pair(i, pair);
                    }
                    false
                }
                Trigger::Touches { .. } | Trigger::Enters { .. } => false,
            };
            if fire {
                self.start(i);
            }
        }
    }

    /// The pair a `talks to` starts for: an `a` and the nearest `b` it can talk to (by centre
    /// distance, the first made on a tie), both in the current area.
    fn talker(&self, thing: u32, other: u32) -> Option<Pair> {
        let firsts: Vec<ThingId> = self.sides(thing).into_iter().filter(|&a| self.engine.is_here(a)).collect();
        let seconds: Vec<ThingId> = self.sides(other).into_iter().filter(|&b| self.engine.is_here(b)).collect();
        let mut best: Option<(f64, ThingId, ThingId)> = None;
        for &a in &firsts {
            let ta = self.engine.thing(a);
            for &b in &seconds {
                let tb = self.engine.thing(b);
                if a == b || !can_talk(ta, tb) {
                    continue;
                }
                let d = (tb.x - ta.x).hypot(tb.y - ta.y);
                let better = match best {
                    None => true,
                    Some((bd, bb, ba)) => d < bd || (d == bd && (b.0, a.0) < (bb.0, ba.0)),
                };
                if better {
                    best = Some((d, b, a));
                }
            }
        }
        best.map(|(_, b, a)| (a, Some(b)))
    }

    /// The keys that fire this frame: newly pressed, or held until a repeat is due.
    fn keys_fired(&mut self, down: &[Key]) -> Vec<Key> {
        self.held.retain(|(k, _)| down.contains(k));
        let mut fired = Vec::new();
        for &key in down {
            match self.held.iter_mut().find(|(k, _)| *k == key) {
                None => {
                    self.held.push((key, self.clock + KEY_REPEAT));
                    fired.push(key);
                }
                Some((_, next)) if self.clock >= *next => {
                    *next += KEY_REPEAT;
                    if *next <= self.clock {
                        *next = self.clock + KEY_REPEAT;
                    }
                    fired.push(key);
                }
                Some(_) => {}
            }
        }
        fired
    }

    /// Starts a new run of event `i`, unless its last run is still going.
    fn start(&mut self, i: usize) {
        if self.events[i].running.is_some() {
            return;
        }
        let id = self.vm.start_event(i, [None, None]);
        self.events[i].running = Some(id);
        self.runs.push(Run { id, event: Some(i), wake: self.clock, ran: 0, said: None });
    }

    /// Starts a run of event `i` about this pair, unless that pair's last run is still going.
    fn start_pair(&mut self, i: usize, pair: Pair) {
        if self.events[i].pair_runs.iter().any(|(p, _)| *p == pair) {
            return;
        }
        let id = self.vm.start_event(i, [Some(pair.0), pair.1]);
        self.events[i].pair_runs.push((pair, id));
        self.runs.push(Run { id, event: Some(i), wake: self.clock, ran: 0, said: None });
    }

    /// The things a global stands for: the shape it holds, or every member of the group it holds.
    fn sides(&self, slot: u32) -> Vec<ThingId> {
        match self.vm.global(slot) {
            Some(Value::Thing(t)) => vec![t.id],
            Some(Value::Group(g)) => self.engine.members(g.id),
            _ => Vec::new(),
        }
    }

    /// Step 4: run every runnable task, in the order they started, skipping those that already
    /// ran in this step (before a box went up). A run that says something puts up the box with
    /// `keys_down` already held, and nothing else runs until it closes.
    /// Gives back the state if the game ended.
    fn run_all(&mut self, printed: &mut Vec<String>, keys_down: &[Key]) -> Option<GameState> {
        let mut i = 0;
        while i < self.runs.len() {
            if self.runs[i].wake > self.clock || self.runs[i].ran == self.step {
                i += 1;
                continue;
            }
            let (id, event) = (self.runs[i].id, self.runs[i].event);
            let mut host = DriverHost {
                engine: &mut self.engine,
                printed,
                random: &mut *self.random,
            };
            let step = self.vm.run_task(id, &mut host, BUDGET);
            if matches!(step, Step::EventDone | Step::Finished)
                && event.is_some_and(|e| matches!(self.program.events[e].trigger, Trigger::Enters { .. }))
            {
                self.enters_done = self.step;
            }
            // A `go to` in this step starts its `enters` runs now, after the runs already here,
            // unless an `enters` run already finished in this step: then they wait a frame.
            self.start_enters(self.enters_done == self.step);
            if let Step::Error(e) = step {
                return Some(GameState::Failed(e));
            }
            if self.vm.stopped() {
                return Some(GameState::Stopped);
            }
            match step {
                Step::Say(text) => {
                    let name = self.speaker(event);
                    self.runs[i].said = Some(text.clone());
                    self.talk.say(name, text, keys_down);
                    return None;
                }
                Step::Choose(values) => {
                    let name = self.speaker(event);
                    let options = values.iter().map(format_value).collect();
                    self.talk.choose(name, self.runs[i].said.clone(), options, keys_down);
                    self.choice = Some((id, values));
                    return None;
                }
                Step::Wait(seconds) => self.runs[i].wake = self.clock + seconds,
                Step::EventDone | Step::Finished => {
                    self.runs.remove(i);
                    match event {
                        Some(e) => {
                            self.events[e].running = None;
                            self.events[e].pair_runs.retain(|(_, t)| *t != id);
                        }
                        None => {
                            if self.program.events.is_empty() {
                                return Some(GameState::Done);
                            }
                            self.events_started = true;
                            for (state, ev) in self.events.iter_mut().zip(&self.program.events) {
                                if let Trigger::Every(seconds) = ev.trigger {
                                    state.next_due = self.clock + seconds;
                                }
                            }
                        }
                    }
                    continue;
                }
                _ => {}
            }
            self.runs[i].ran = self.step;
            i += 1;
        }
        None
    }

    /// The name a box shows for a run of this event: the one a `talks to` block talks to.
    fn speaker(&self, event: Option<usize>) -> Option<String> {
        event.and_then(|e| match &self.program.events[e].trigger {
            Trigger::TalksTo { speaker, .. } => Some(speaker.clone()),
            _ => None,
        })
    }

    /// Starts each `enters` event for the arrivals since the last call: when its subject stands
    /// for the hero carried into its area. Before events begin there is nothing to start.
    /// With `wait`, the new runs first run in the next frame.
    fn start_enters(&mut self, wait: bool) {
        let arrivals = self.engine.take_arrivals();
        if !self.events_started {
            return;
        }
        let program = self.program;
        for (area, hero) in arrivals {
            for i in 0..program.events.len() {
                let Trigger::Enters { thing, area: want } = &program.events[i].trigger else {
                    continue;
                };
                if *want == area.0 && self.sides(*thing).contains(&hero) {
                    let before = self.runs.len();
                    self.start_pair(i, (hero, None));
                    if wait && let Some(run) = self.runs.get_mut(before) {
                        run.ran = self.step;
                    }
                }
            }
        }
    }

    /// Step 7: start each `touches` event for every pair that has just begun to touch.
    fn check_touches(&mut self) {
        let program = self.program;
        for i in 0..program.events.len() {
            let Trigger::Touches { thing, other } = &program.events[i].trigger else {
                continue;
            };
            let mut now: Vec<Pair> = Vec::new();
            let first = self.sides(*thing);
            match other {
                Other::Edge => {
                    now.extend(first.iter().filter(|&&a| self.engine.touching_edge(a)).map(|&a| (a, None)));
                }
                Other::Thing(slot) => {
                    let second = self.sides(*slot);
                    let group_of = |s: u32| match self.vm.global(s) {
                        Some(Value::Group(g)) => Some(g.id),
                        _ => None,
                    };
                    let (g1, g2) = (group_of(*thing), group_of(*slot));
                    for &a in &first {
                        for &b in &second {
                            // A thing never touches itself through a group, and two sides of one
                            // group count each pair once.
                            if a == b && (g1.is_some() || g2.is_some()) {
                                continue;
                            }
                            if g1.is_some() && g1 == g2 && a.0 > b.0 {
                                continue;
                            }
                            if self.engine.touching(a, b) {
                                now.push((a, Some(b)));
                            }
                        }
                    }
                }
            }
            // `now` keeps its order, so events start in a steady order; the set makes each lookup quick.
            let began: Vec<Pair> = now.iter().copied().filter(|p| !self.events[i].touching.contains(p)).collect();
            self.events[i].touching = now.into_iter().collect();
            for pair in began {
                self.start_pair(i, pair);
            }
        }
    }

    /// Step 8: the shapes, then the printed lines, then the speech box, then the banner or error box.
    fn build_draw(&self, state: &GameState) -> Vec<DrawItem> {
        let mut draw = self.engine.draw_list();
        let recent: Vec<String> = self
            .log
            .iter()
            .filter(|(at, _)| self.clock - at < MESSAGE_SECONDS)
            .map(|(_, line)| line.clone())
            .collect();
        if !recent.is_empty() {
            let from = recent.len().saturating_sub(MESSAGE_LINES);
            draw.push(DrawItem::Messages(recent[from..].to_vec()));
        }
        draw.extend(self.talk.draw());
        match state {
            GameState::Stopped => draw.push(DrawItem::Banner(BANNER.to_string())),
            GameState::Failed(e) => draw.push(DrawItem::ErrorBox(format_error(e))),
            _ => {}
        }
        draw
    }
}

/// Builds every area in the engine, in written order: one group for each distinct slot, then
/// for each area one thing for each tile (with its own legend line's picture and solidity), its
/// doors, its start tile and grass as its ground. The game starts in the first area.
fn build_world(world: &World, engine: &mut Engine, vm: &mut Vm) {
    // The engine group of each legend line.
    let mut ids: Vec<GroupId> = Vec::new();
    let mut slots: Vec<(u32, GroupId)> = Vec::new();
    for info in &world.groups {
        if let Some((_, id)) = slots.iter().find(|(s, _)| *s == info.slot) {
            ids.push(*id);
            continue;
        }
        // Two legend lines with one name make one group: count its tiles in every area.
        let lines: Vec<usize> = (0..world.groups.len()).filter(|&i| world.groups[i].slot == info.slot).collect();
        let single = if lines.len() == 1 {
            info.single
        } else {
            let tiles = world.areas.iter().flat_map(|a| &a.tiles).filter(|t| lines.contains(&(t.group as usize)));
            tiles.count() == 1
        };
        let id = engine.add_group(&info.name, picture_of(engine, &info.picture), info.solid, single);
        vm.set_global(info.slot, Value::Group(Group { id, name: info.name.as_str().into() }));
        slots.push((info.slot, id));
        ids.push(id);
    }
    let grass = engine.names().picture("grass");
    for area in &world.areas {
        let here = engine.add_area(&area.name, area.width, area.height);
        engine.set_area(here);
        for tile in &area.tiles {
            let (Some(info), Some(&group)) = (world.groups.get(tile.group as usize), ids.get(tile.group as usize)) else {
                continue;
            };
            let picture = picture_of(engine, &info.picture);
            engine.add_tile(group, picture, info.solid, tile.x as f64, tile.y as f64);
        }
        for door in &area.doors {
            engine.add_door(door.digit, door.x, door.y);
        }
        if let Some((x, y)) = area.start {
            engine.set_start(x, y);
        }
        engine.set_ground(grass);
    }
    engine.set_area(AreaId(0));
}

fn picture_of(engine: &Engine, name: &str) -> Option<PictureId> {
    engine.names().picture(name)
}
