# Monsoon games, step 1: the game window, shapes and events — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `monsoon run game.mon` opens a game window where shapes appear, move, react to keys, clicks, timers and touching, with event blocks that can each pause on `wait`, using the tile coordinates of the games design.

**Architecture:** A pure-Rust engine (`engine.rs`) holds the shapes and answers geometry questions; a game driver (`game.rs`) runs the VM's new tasks frame by frame and turns input into events; the VM reaches the engine only through `Host::stage()`. The window (`window.rs`, the only file that uses macroquad) runs on the main thread and trades plain-data frame inputs and draw lists with the worker thread, which keeps compiling and running everything as today.

**Tech Stack:** Rust 2024, the existing `monsoon` crate, macroquad 0.4 with default features off (no audio in this step).

**Spec:** `docs/superpowers/specs/2026-12-06-monsoon-games-design.md` (approved 2026-12-06), section 8 step 1. It builds on `docs/superpowers/specs/2026-12-05-monsoon-language-design.md` (section 5.9) and `docs/superpowers/specs/2026-12-05-monsoon-vm-design.md`. Steps 2–5 of the design (pictures and sound, worlds, talking and areas, examples and release) get their own plans later.

## Global Constraints

- Rust stable, edition 2024. Dependencies: `unicode-segmentation` (existing) and `macroquad = { version = "0.4", default-features = false }`. Nothing else, no `[dev-dependencies]`.
- English only: words, examples, docs, messages. No Hindi anywhere. Text inside quotes is never restricted.
- A student never sees a Rust panic, a backtrace or a raw operating-system error, including from macroquad.
- The compiler, VM, `engine.rs` and `game.rs` never touch files, the terminal, the clock, the window or input devices. Only `terminal.rs`, `cli.rs`, `main.rs` and `window.rs` do.
- Text programs behave exactly as in 0.1.0: every existing test and golden example still passes unchanged, except the two tests that pin the old "Games are coming in a later version of Monsoon." message (they change in Task 4).
- The Linux binary must still start and run text programs on a machine with no X11, GL or sound libraries installed (miniquad loads its libraries at runtime; this is checked in CI in Task 2).
- Release binary size at most 15 MB on every platform.
- Commits are authored by Sambit1110 only: no `Co-Authored-By` lines and no Claude attribution anywhere.
- Pushing: not yet granted for this work. Pushing a work branch (needed for the CI checks in Task 2 and later) and `0.2.0-test.N` pre-releases need Sambit's go-ahead first; `main` and real releases need it every time. Ask before the first push.

### Pinned values (from the design, plus calls made for this step)

| What | Value |
|---|---|
| Tile | 32 × 32 pixels |
| Screen (no world) | 20 columns × 15 rows; view 640 × 480 pixels |
| Coordinates | `x` = column, `y` = row, counted from the top-left, starting at 1; tile (c, r) has its centre at pixel ((c − 0.5)·32, (r − 0.5)·32). Screen edges: `x` 0.5 and 20.5, `y` 0.5 and 15.5. Fractions allowed. |
| Shape defaults | colour white, size 1, at 10.5, 8 (the middle of the screen), text "" |
| Sizes | circle: diameter; square: side; text: letters 0.6 × size tiles tall, box 0.3 × size × (letters, counted as `length of` counts) wide; all centred on `x, y` |
| Touching | circles: centre distance < sum of radii; boxes: overlap on both axes (strict `<`); circle–box: distance from centre to nearest box point < radius. Just meeting does not count. Removed shapes never touch. |
| Touching the edge | left ≤ 0.5 or right ≥ 20.5 or top ≤ 0.5 or bottom ≥ 15.5 |
| Frame time | `dt` clamped to 0 ≤ dt ≤ 0.1 seconds |
| Held keys | fire on press, then every 0.125 s while held (first repeat 0.125 s after the press) |
| `every N seconds` | first fires N seconds after events start, then every N; N must be a number written in the program, more than 0 |
| Instruction budget | 20,000 instructions per task per frame |
| `print` in a game | also to the terminal; on screen the latest 3 lines, each for 3 seconds |
| Colours (RGB) | red 230,41,55 · orange 255,161,0 · yellow 253,249,0 · green 0,228,48 · blue 0,121,241 · purple 200,122,255 · pink 255,109,194 · brown 127,106,79 · black 0,0,0 · white 255,255,255 · grey 130,130,130 |
| A shape as text | `a circle`, `a square`, `a text` |

### Pinned messages

Compile errors (no `Try:` line unless shown):

| Name | Text |
|---|---|
| `HIDE_NOT_YET` | ``"`hide` isn't part of Monsoon games yet. To take a shape off the screen, use `remove` with its name, like `remove ball`."`` |
| `EVENT_NESTED` | ``"A `when`, `every` or `forever` block must start at the left edge, not inside another block."`` |
| `EVENT_SUBJECT` | ``"`{name}` needs to be set outside any block before a `when` block can use it, like `{name} = circle red`."`` |
| `WHEN_SHAPE` | ``"A `when` line looks like `when left key`, `when ball touches edge`, `when ball touches player` or `when ball is clicked`."`` |
| `KEY_NAMES` | ``"Keys for `when` are left, right, up, down, space, or one letter, like `when a key`."`` |
| `EVERY_NUMBER` | ``"`every` needs a plain number of seconds, like `every 2 seconds`."`` |
| `EVERY_POSITIVE` | ``"`every` needs a number of seconds more than 0."`` |
| `ASK_IN_GAME` | ``"`ask` works in text programs, not in games."`` |
| `COLOUR_UNKNOWN` | ``"`{word}` isn't a colour Monsoon knows. Colours: red, orange, yellow, green, blue, purple, pink, brown, black, white, grey."`` |

Runtime errors:

| Name | Text |
|---|---|
| `NOT_A_SHAPE` | ``"`{word}` needs a shape, like `ball = circle red`, but this is {kind}."`` — `{word}` is `move`, `remove`, `x of`, `y of`, `size of`, `colour of` or `text of`; `{kind}` is `a number`, `text`, `yes/no` or `a list` |
| `REMOVED` | ``"That {shape} has been removed from the game."`` — `{shape}` is `circle`, `square` or `text` |
| `COLOUR_RUNTIME` | ``"Monsoon doesn't know the colour \"{shown}\". Colours: red, orange, yellow, green, blue, purple, pink, brown, black, white, grey."`` — `{shown}` is the value as `print` shows it |
| `NEEDS_NUMBER` | ``"`{word}` needs a number, like `{example}`."`` — `move` → `move ball left 1`; `move to` → `move ball to 3, 4`; `x of` → `x of ball = 5`; `y of` → `y of ball = 5`; `size of` → `size of ball = 2` |
| `SIZE_POSITIVE` | ``"A size must be more than 0."`` |
| `TEXT_ONLY` | ``"Only a text shape has `text of`, like `label = text \"Hi\"`."`` |

Window: `NO_WINDOW` = `"Monsoon couldn't open a game window on this computer."` (exit 1). The stop banner: `"The game has ended. Press Esc to close."`

## Review Focus

1. **A game whose top-level lines never finish** (`repeat until n is -1` with no `wait`): the window must keep drawing and Esc must still close it. Pinned by `an_endless_top_level_loop_keeps_frames_coming` (Task 7).
2. **A shape removed while events still name it** (`remove star`, then `when star touches player` and `move star left 1` elsewhere): removed shapes never touch, and using one gives `REMOVED`, never a crash. Pinned by `removed_shapes_never_touch_and_moving_one_is_an_error` (Task 7).
3. **Silly sizes and far-away positions** (`size of ball = 0`, `size of ball = -3`, `x of ball = 1000000`): size gives `SIZE_POSITIVE`; far positions are allowed and count as touching the edge. Pinned by `sizes_must_be_positive_and_far_shapes_touch_the_edge` (Task 6).
4. **Existing text programs never open a window**: every program in `examples/*.mon` compiles with `is_game == false`, and `move`, shapes or events anywhere make `is_game == true`. Pinned by `text_examples_are_not_games` (Task 5).
5. **Linux with no display** (SSH, a server): `monsoon run game.mon` prints `NO_WINDOW` and exits 1 instead of a raw library error. Pinned by `no_display_on_linux_gives_a_plain_sentence` (Task 8).

## Files

| File | Responsibility |
|---|---|
| `crates/monsoon/src/engine.rs` (new) | Shapes, colours, geometry, the draw list. Pure. |
| `crates/monsoon/src/game.rs` (new) | The frame loop: tasks, events, key repeat, timers, touches, clicks, prints, end states. Pure. |
| `crates/monsoon/src/window.rs` (new) | macroquad window: draws a draw list, reads keys and clicks, quits. |
| `crates/monsoon/examples/window_demo.rs` (new) | Developer check: opens a window showing a fixed draw list. Not shipped. |
| `crates/monsoon/src/{ast,tokens,parser,checker,bytecode,compile,value,ops,vm,host,cli,main}.rs` | Extended as each task says. |
| `crates/monsoon/tests/{engine,game,vm_game}.rs` (new) | Tests for the new parts. |
| `examples/games/*.mon` (new) | Game examples (kept out of `examples/*.mon`, which are text goldens). |
| `.github/workflows/test.yml` | Linux library check and size check. |

---

### Task 1: The engine

**Files:**
- Create: `crates/monsoon/src/engine.rs`, `crates/monsoon/tests/engine.rs`
- Modify: `crates/monsoon/src/lib.rs` (add `pub mod engine;`)

**Interfaces:**
- Produces:
  - `pub const TILE: f64 = 32.0; pub const COLUMNS: f64 = 20.0; pub const ROWS: f64 = 15.0;`
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct ThingId(pub u32);`
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ShapeKind { Circle, Square, Text }` with `pub fn name(self) -> &'static str` (`"circle"`, `"square"`, `"text"`).
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Colour { Red, Orange, Yellow, Green, Blue, Purple, Pink, Brown, Black, White, Grey }` with `pub fn from_name(s: &str) -> Option<Colour>` (exact lower-case names), `pub fn name(self) -> &'static str`, `pub fn rgb(self) -> (u8, u8, u8)` (values from Pinned values), and `pub const ALL: [Colour; 11]` in the order listed.
  - `#[derive(Debug, Clone, PartialEq)] pub struct Thing { pub kind: ShapeKind, pub colour: Colour, pub x: f64, pub y: f64, pub size: f64, pub text: String, pub removed: bool }`
  - `#[derive(Debug, Clone, PartialEq)] pub enum DrawItem { Clear(Colour), Circle { x: f64, y: f64, diameter: f64, colour: Colour }, Square { x: f64, y: f64, side: f64, colour: Colour }, Text { x: f64, y: f64, height: f64, colour: Colour, text: String }, Messages(Vec<String>), ErrorBox(String), Banner(String) }` — all positions and sizes in view pixels; `x, y` are centres.
  - `pub struct Engine` with: `pub fn new() -> Engine` (background black); `pub fn make(&mut self, kind: ShapeKind, colour: Colour, size: f64, x: f64, y: f64, text: String) -> ThingId`; `pub fn thing(&self, id: ThingId) -> &Thing`; `pub fn thing_mut(&mut self, id: ThingId) -> &mut Thing`; `pub fn remove(&mut self, id: ThingId)`; `pub fn set_background(&mut self, c: Colour)`; `pub fn touching(&self, a: ThingId, b: ThingId) -> bool`; `pub fn touching_edge(&self, a: ThingId) -> bool`; `pub fn hit(&self, px: f64, py: f64) -> Option<ThingId>` (view pixels; the last-made shape under the point that isn't removed); `pub fn draw_list(&self) -> Vec<DrawItem>` (`Clear` first, then shapes in the order made, removed ones left out).

- [ ] **Step 1: Write the failing tests** (`tests/engine.rs`)

```rust
use monsoon::engine::*;

fn e() -> Engine { Engine::new() }

#[test]
fn a_default_circle_sits_in_the_middle_of_the_view() {
    let mut g = e();
    g.make(ShapeKind::Circle, Colour::White, 1.0, 10.5, 8.0, String::new());
    assert_eq!(g.draw_list(), vec![
        DrawItem::Clear(Colour::Black),
        DrawItem::Circle { x: 320.0, y: 240.0, diameter: 32.0, colour: Colour::White },
    ]);
}
#[test]
fn tile_one_one_is_the_top_left_tile() {
    let mut g = e();
    g.make(ShapeKind::Square, Colour::Red, 2.0, 1.0, 1.0, String::new());
    assert_eq!(g.draw_list()[1], DrawItem::Square { x: 16.0, y: 16.0, side: 64.0, colour: Colour::Red });
}
#[test]
fn text_is_drawn_point_six_tiles_tall_per_size() {
    let mut g = e();
    g.make(ShapeKind::Text, Colour::Yellow, 2.0, 3.0, 2.0, "Hi".into());
    assert_eq!(g.draw_list()[1], DrawItem::Text { x: 80.0, y: 48.0, height: 38.4, colour: Colour::Yellow, text: "Hi".into() });
}
#[test]
fn circles_touch_only_when_they_overlap() {
    let mut g = e();
    let a = g.make(ShapeKind::Circle, Colour::Red, 1.0, 5.0, 5.0, String::new());
    let b = g.make(ShapeKind::Circle, Colour::Red, 1.0, 6.0, 5.0, String::new());
    assert!(!g.touching(a, b)); // just meeting
    g.thing_mut(b).x = 5.9;
    assert!(g.touching(a, b));
}
#[test]
fn a_circle_and_a_square_touch_by_the_nearest_point() {
    let mut g = e();
    let c = g.make(ShapeKind::Circle, Colour::Red, 1.0, 5.0, 5.0, String::new());
    let s = g.make(ShapeKind::Square, Colour::Red, 1.0, 5.9, 5.9, String::new());
    // nearest square corner (5.4, 5.4) is 0.566 from the centre, more than the radius 0.5
    assert!(!g.touching(c, s));
    g.thing_mut(s).x = 5.6; g.thing_mut(s).y = 5.0;
    assert!(g.touching(c, s));
}
#[test]
fn removed_shapes_never_touch_and_are_not_drawn() {
    let mut g = e();
    let a = g.make(ShapeKind::Square, Colour::Red, 1.0, 5.0, 5.0, String::new());
    let b = g.make(ShapeKind::Square, Colour::Red, 1.0, 5.0, 5.0, String::new());
    g.remove(b);
    assert!(!g.touching(a, b));
    assert_eq!(g.draw_list().len(), 2);
}
#[test]
fn touching_the_edge_counts_reaching_it() {
    let mut g = e();
    let a = g.make(ShapeKind::Circle, Colour::Red, 1.0, 1.0, 8.0, String::new());
    assert!(g.touching_edge(a)); // left side at 0.5
    g.thing_mut(a).x = 1.01;
    assert!(!g.touching_edge(a));
    g.thing_mut(a).y = 1_000_000.0;
    assert!(g.touching_edge(a));
}
#[test]
fn a_click_hits_the_last_made_shape_under_it() {
    let mut g = e();
    let a = g.make(ShapeKind::Square, Colour::Red, 2.0, 10.5, 8.0, String::new());
    let b = g.make(ShapeKind::Circle, Colour::Red, 1.0, 10.5, 8.0, String::new());
    assert_eq!(g.hit(320.0, 240.0), Some(b));
    assert_eq!(g.hit(300.0, 222.0), Some(a)); // inside the square, outside the circle
    assert_eq!(g.hit(5.0, 5.0), None);
}
#[test]
fn colours_know_their_names() {
    assert_eq!(Colour::from_name("grey"), Some(Colour::Grey));
    assert_eq!(Colour::from_name("gray"), None);
    assert_eq!(Colour::Red.rgb(), (230, 41, 55));
    assert_eq!(Colour::ALL.map(|c| c.name()).join(", "), "red, orange, yellow, green, blue, purple, pink, brown, black, white, grey");
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test engine`
Expected: FAIL to compile (`engine` not found).

- [ ] **Step 3: Implement `engine.rs`.** Text width counts letters with `unicode-segmentation` graphemes, like `length of`.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test engine`
Expected: PASS (9 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/engine.rs crates/monsoon/src/lib.rs crates/monsoon/tests/engine.rs
git commit -m "feat(games): engine with shapes, geometry and draw list"
```

---

### Task 2: The window renderer, and whether macroquad fits

This is the design's "check the library fits before building on it" step (spec section 11).

**Files:**
- Modify: `crates/monsoon/Cargo.toml` (add `macroquad = { version = "0.4", default-features = false }`), `Cargo.lock`, `crates/monsoon/src/lib.rs` (add `pub mod window;`), `.github/workflows/test.yml`
- Create: `crates/monsoon/src/window.rs`, `crates/monsoon/examples/window_demo.rs`

**Interfaces:**
- Consumes: `DrawItem`, `Colour`, view size 640 × 480 (Task 1).
- Produces (in `window.rs`):
  - `pub struct Letterbox { pub scale: f32, pub left: f32, pub top: f32 }` and `pub fn letterbox(window_w: f32, window_h: f32) -> Letterbox`: scale = the largest whole number s ≥ 1 with 640·s ≤ w and 480·s ≤ h; if even s = 1 doesn't fit, scale = min(w/640, h/480); the view is centred (`left`, `top` are the bars).
  - `pub fn to_view(lb: &Letterbox, sx: f32, sy: f32) -> (f64, f64)` (screen point → view pixels).
  - `pub fn render(items: &[DrawItem], lb: &Letterbox)`: draws with macroquad; outside the view is black. `Messages` draws the lines at the bottom-left; `ErrorBox` and `Banner` draw a dark box in the middle with the text wrapped to the view width. Uses macroquad's built-in font.

- [ ] **Step 1: Write the failing test** (in `window.rs`'s own `#[cfg(test)] mod tests`, since it needs no window)

```rust
#[test]
fn the_view_scales_by_whole_numbers_and_is_centred() {
    let lb = letterbox(1920.0, 1080.0);
    assert_eq!((lb.scale, lb.left, lb.top), (2.0, 320.0, 60.0));
    let small = letterbox(320.0, 480.0);
    assert_eq!((small.scale, small.left, small.top), (0.5, 0.0, 120.0));
    assert_eq!(to_view(&lb, 320.0 + 640.0, 60.0 + 480.0), (320.0, 240.0));
}
```

- [ ] **Step 2: Run it to make sure it fails**

Run: `cargo test -p monsoon --lib window`
Expected: FAIL to compile.

- [ ] **Step 3: Add the dependency and implement `letterbox`, `to_view`, `render`.** Then write `examples/window_demo.rs`: a `#[macroquad::main("Monsoon window demo")]` program that renders a fixed draw list (blue background, a red circle at the middle, a green square at tile 1, 1, a text "Hello" at 10.5, 2, and `Messages(vec!["printed line".into()])`) and exits on Esc.

- [ ] **Step 4: Run the test, then look at the window**

Run: `cargo test -p monsoon --lib window`
Expected: PASS.
Run: `cargo run -p monsoon --example window_demo`
Expected: a window titled "Monsoon window demo" shows the circle in the middle, the square in the top-left corner, crisp edges, bars when resized; Esc closes it. Take a screenshot for the report.

- [ ] **Step 5: Add the fit checks to `test.yml`**

On `ubuntu-latest`, after the build: build the release binary and fail if `ldd target/release/monsoon` lists anything other than `linux-vdso`, `libc`, `libm`, `libgcc_s`, `libpthread`, `libdl` and `ld-linux`; and fail if any release binary on any of the three systems is larger than 15,728,640 bytes. Also fail if `cargo tree -p monsoon -e normal` mentions `quad-snd` or `alsa`.

Run (locally, Mac): `cargo build --release -p monsoon && ls -l target/release/monsoon`
Expected: under 15 MB. If `ldd` can only be checked in CI, that needs a pushed branch: ask Sambit before pushing (Global Constraints). If the Linux check fails because miniquad links X11/GL at build time, stop and report: the window would break text programs on servers, and the design's library choice must be revisited.

- [ ] **Step 6: Commit**

```bash
git add crates/monsoon/Cargo.toml Cargo.lock crates/monsoon/src/lib.rs crates/monsoon/src/window.rs crates/monsoon/examples/window_demo.rs .github/workflows/test.yml
git commit -m "feat(games): window renderer on macroquad, with library fit checks"
```

---

### Task 3: Shapes as values, and VM tasks

**Files:**
- Modify: `crates/monsoon/src/value.rs`, `crates/monsoon/src/ops.rs`, `crates/monsoon/src/bytecode.rs`, `crates/monsoon/src/vm.rs` (and every `Program { … }` literal, e.g. the test at the bottom of `vm.rs`, which gets `events: vec![], is_game: false`)
- Test: `crates/monsoon/tests/values.rs`, `crates/monsoon/tests/vm.rs`

**Interfaces:**
- Consumes: `ThingId`, `ShapeKind` (Task 1).
- Produces:
  - `Value::Thing(Thing)` with `#[derive(Debug, Clone, Copy, PartialEq)] pub struct Thing { pub id: ThingId, pub kind: ShapeKind }` in `value.rs`. It shows as `a circle` / `a square` / `a text` (in `format_value`, in text `+`, and as a list item). `is` is true only for the same `id`; `more`/`less` on a shape give the same message they give for a list.
  - In `bytecode.rs`: `#[derive(Debug, Clone, PartialEq)] pub enum Trigger { Key(crate::ast::Key), Touches { thing: u32, other: Other }, Clicked(u32), Every(f64), Forever }`, `pub enum Other { Thing(u32), Edge }` (the `u32`s are global slots), `pub struct EventChunk { pub trigger: Trigger, pub chunk: Chunk }`, `Op::EndEvent` (listing text `end of event`), and `Program` gains `pub events: Vec<EventChunk>, pub is_game: bool`.
  - In `ast.rs` (moved here now because `Trigger` needs it): `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Key { Left, Right, Up, Down, Space, Letter(char) }` (letters lower-case).
  - In `vm.rs`: `pub type TaskId = usize;` Task 0 is main. `Vm::run(host, budget)` keeps its meaning (runs task 0). New: `pub fn start_event(&mut self, event: usize) -> TaskId`; `pub fn run_task(&mut self, task: TaskId, host: &mut dyn Host, budget: usize) -> Step`; `pub fn global(&self, slot: u32) -> Option<&Value>`; `pub fn stopped(&self) -> bool` (a `stop` ran in any task). `Step` gains `EventDone` (an event task reached `EndEvent`). Each task has its own frames, value stack, current line and wait state; globals are shared. After a `stop` in any task, every `run_task` gives `Step::Finished`; after an error in any task, every `run_task` gives that `Step::Error`. The 10,000-frame limit (R8) applies per task. Finished event tasks may be dropped or reused; ids are never reused.

- [ ] **Step 1: Write the failing tests**

In `tests/values.rs`:

```rust
#[test]
fn a_shape_shows_as_a_word_and_is_only_itself() {
    use monsoon::engine::{ShapeKind, ThingId};
    use monsoon::value::{Thing, Value, format_value};
    let a = Value::Thing(Thing { id: ThingId(1), kind: ShapeKind::Circle });
    let b = Value::Thing(Thing { id: ThingId(2), kind: ShapeKind::Circle });
    assert_eq!(format_value(&a), "a circle");
    assert!(monsoon::ops::is(&a, &a.clone()));
    assert!(!monsoon::ops::is(&a, &b));
    assert!(!monsoon::ops::is(&a, &Value::Text("a circle".into())));
}
```

In `tests/vm.rs` (build event chunks by hand; constants and ops as in `bytecode.rs`):

```rust
// helper: an event chunk that adds 1 to global 0, waits 1 second, then ends
// main: set global 0 to 0, end
#[test]
fn event_tasks_share_globals_and_pause_on_their_own() { /* start two tasks of the same event;
   run_task(t1) → Step::Wait(1.0); run_task(t2) → Step::Wait(1.0); global(0) == Some(Number(2.0));
   run_task(t1) → Step::EventDone */ }
#[test]
fn stop_in_an_event_finishes_every_task() { /* event: Stop. run_task(t) → Finished; vm.stopped();
   run_task(other) → Finished; vm.run(...) → Finished */ }
#[test]
fn an_error_in_an_event_is_the_error_for_every_task() { /* event: Get(Global(1)) never set →
   Step::Error with the existing "need" message; run_task(other) gives the same error */ }
#[test]
fn runaway_recursion_is_counted_per_task() { /* a word that calls itself, called from an event:
   run_task until it stops → Step::Error with errors::RUNAWAY */ }
```

The implementer writes the bodies exactly as the comments say.

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test values --test vm`
Expected: FAIL to compile.

- [ ] **Step 3: Implement.** Move today's per-run state (`frames`, `stack`, `line`, `asking`, `done`) into a `Task` struct; `Vm` keeps `program`, `globals` and `tasks`. An event task starts with one frame on its event chunk and no locals (event chunks have no local names; every name is global).

- [ ] **Step 4: Run the whole suite**

Run: `cargo test --locked --workspace`
Expected: all PASS (text programs unchanged).

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src crates/monsoon/tests
git commit -m "feat(games): shapes as values and VM tasks for event blocks"
```

---

### Task 4: Parsing the game lines

**Files:**
- Modify: `crates/monsoon/src/ast.rs`, `crates/monsoon/src/parser.rs`, `crates/monsoon/src/errors.rs` (the compile messages from Pinned messages), `crates/monsoon/src/checker.rs` (suggestion lists: add `move`, `background`, `when`, `every`, `forever` to statement words and `circle`, `square`, `text` to value words; remove the "left out until they can be used" comment)
- Test: `crates/monsoon/tests/parser.rs`, `crates/monsoon/tests/messages.rs` (update the two old "Games are coming" tests: `circle` now parses; `forever` now parses)

**Interfaces:**
- Consumes: `ShapeKind` (Task 1), `Key` (Task 3).
- Produces, in `ast.rs`:
  - `ExprKind::Shape { shape: ShapeKind, colour: Option<String>, size: Option<Box<Expr>>, at: Option<(Box<Expr>, Box<Expr>)>, text: Option<Box<Expr>> }`
  - `ExprKind::Prop { prop: Prop, thing: Box<Expr> }`, `pub enum Prop { X, Y, Size, Colour, Text }`
  - `StmtKind::Move { thing: Expr, dir: Dir, amount: Expr }`, `pub enum Dir { Left, Right, Up, Down }`
  - `StmtKind::MoveTo { thing: Expr, x: Expr, y: Expr }`
  - `StmtKind::SetProp { prop: Prop, thing: Expr, value: Expr }`
  - `StmtKind::Background(Expr)`, `StmtKind::RemoveThing(Expr)`
  - `StmtKind::Event { trigger: EventTrigger, body: Vec<Stmt> }`, `pub enum EventTrigger { Key(Key), Touches { thing: String, other: EventOther }, Clicked(String), Every(f64), Forever }`, `pub enum EventOther { Thing(String), Edge }`

Grammar (one reasonable reading each):
- `circle` / `square` then, in any order and each at most once: a colour word, `size <expr>`, `at <expr>, <expr>`. `text <expr>` then the same options. A non-keyword word where a colour could go is `COLOUR_UNKNOWN`.
- A colour word anywhere else is a value: the text of its name (`ExprKind::Text("red")`).
- `x of E`, `y of E`, `colour of E`, `size of E`, `text of E` are properties, with E parsed at the same level as `length of`'s argument. `x`, `y` and `colour` stay ordinary names when not followed by `of`.
- `<property> = <expr>` at the start of a line is `SetProp`.
- `move E left|right|up|down <expr>`; `move E to <expr>, <expr>`.
- `background <expr>`. `remove E` with no `from` is `RemoveThing`; `remove E from E` is unchanged.
- `when <key> key` (`left`, `right`, `up`, `down`, `space`, or a one-letter word; anything else before `key` is `KEY_NAMES`); `when NAME touches edge`; `when NAME touches NAME`; `when NAME is clicked`; any other `when` line is `WHEN_SHAPE`. `every <number literal> second|seconds` (not a plain number: `EVERY_NUMBER`; zero or less: `EVERY_POSITIVE`). `forever`. Each is followed by an indented block, like `repeat`.
- `hide` is `HIDE_NOT_YET`. The old `game_word` error ("Games are coming…") is removed.

- [ ] **Step 1: Write the failing tests** (`tests/parser.rs`; compare with `parse(...)` output, as the existing tests do)

```rust
#[test] fn a_shape_takes_its_options_in_any_order() {
    // "ball = square green at 3, -4 size 2" → Assign { value: Shape { Square, Some("green"), size 2, at (3, -4), text None } }
}
#[test] fn text_shapes_put_their_words_first() {
    // "label = text \"Score: \" + score at 1, 1" → Shape { Text, text: Binary(Add, …), at (1, 1) }
}
#[test] fn properties_read_and_set() {
    // "x of ball = x of ball + 1" → SetProp { X, Name(ball), Binary(Add, Prop { X, Name(ball) }, 1) }
    // "x = 5" is still Assign { name: "x" }
}
#[test] fn move_left_and_move_to() {
    // "move ball left 2" → Move { Name(ball), Left, 2 }; "move ball to 3, 4" → MoveTo
}
#[test] fn remove_without_from_removes_a_shape() {
    // "remove star" → RemoveThing(Name(star)); "remove 3 from scores" → ListRemove (unchanged)
}
#[test] fn event_blocks_parse() {
    // "when left key\n    move p left 1" → Event { Key(Left), [Move…] }
    // "when q key" → Key(Letter('q')); "when space key" → Key(Space)
    // "when star touches edge" → Touches { "star", Edge }; "when star touches player" → Touches { "star", Thing("player") }
    // "when ball is clicked" → Clicked("ball"); "every 2 seconds" → Every(2.0); "every 1 second" → Every(1.0); "forever" → Forever
}
#[test] fn colour_words_are_text_values() {
    // "background blue" → Background(Text("blue")); "c = red" → Assign { value: Text("red") }
}
```

In `tests/messages.rs`, one test per compile message, each asserting `(line, message, try)` with `err_of(check_source(src))`:

```rust
("ball = circle redd", 1, "`redd` isn't a colour Monsoon knows. Colours: red, orange, yellow, green, blue, purple, pink, brown, black, white, grey.")
("when jump key\n    print 1", 1, "Keys for `when` are left, right, up, down, space, or one letter, like `when a key`.")
("when ball does stuff\n    print 1", 1, "A `when` line looks like `when left key`, `when ball touches edge`, `when ball touches player` or `when ball is clicked`.")
("every n seconds\n    print 1", 1, "`every` needs a plain number of seconds, like `every 2 seconds`.")
("every 0 seconds\n    print 1", 1, "`every` needs a number of seconds more than 0.")
("ball = circle\nhide ball", 2, "`hide` isn't part of Monsoon games yet. To take a shape off the screen, use `remove` with its name, like `remove ball`.")
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test parser --test messages`
Expected: FAIL.

- [ ] **Step 3: Implement the AST and parser changes.** Until Task 5, the checker may reject the new statements with `OUR_BUG`; only parsing is tested here.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test parser --test messages`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src crates/monsoon/tests
git commit -m "feat(games): parse shapes, properties, move and event blocks"
```

---

### Task 5: Checking and compiling the game lines

**Files:**
- Modify: `crates/monsoon/src/checker.rs`, `crates/monsoon/src/bytecode.rs`, `crates/monsoon/src/errors.rs`
- Test: `crates/monsoon/tests/bytecode.rs`, `crates/monsoon/tests/messages.rs`, `crates/monsoon/tests/checker.rs`

**Interfaces:**
- Consumes: the AST of Task 4, `Trigger`/`EventChunk`/`Program` of Task 3.
- Produces: new `Op`s (exact operand order; listing text in quotes):
  - `MakeShape(ShapeKind)` "make circle" / "make square" / "make text": pops text, y, x, size, colour (pushed in the order colour, size, x, y, text; the compiler pushes the defaults `"white"`, `1`, `10.5`, `8`, `""` for missing options); pushes the shape.
  - `Move(Dir)` "move left" (etc.): pops amount, then shape (shape evaluated first). `MoveTo` "move to": pops y, x, shape.
  - `GetProp(Prop)` "get x of" (etc.): pops shape, pushes value. `SetProp(Prop)` "set x of": pops value, then shape (shape evaluated first).
  - `RemoveThing` "remove shape": pops shape. `Background` "background": pops colour.
  - Event chunks: one per event block, in program order, ending with `EndEvent`; their listing header lines are `when left key`, `when q key`, `when space key`, `when star touches edge`, `when star touches player`, `when ball is clicked`, `every 2 seconds` (`every 1 second` for 1), `forever`. They come after the words in the listing.
- Rules:
  - Event blocks only at the top level of the program (not inside `if`, loops, `to` blocks or other events): `EVENT_NESTED`.
  - Globals: names assigned at the top level first (as today), then names assigned inside event blocks, in order of appearance. Event chunks have no local names. `to` blocks keep today's rule (a name that is a global, including one first set in an event, refers to the global).
  - An event's subject names (`when NAME …`, `touches NAME`) must be assigned at the top level: otherwise `EVENT_SUBJECT` on the event's line.
  - `is_game` is true if there is any event block or any of the new ops anywhere. (The design names shapes, `background` and events; `move` and properties are added because they only mean something in a game, so `x = 1` then `move x left 1` opens the window and shows `NOT_A_SHAPE` there.)
  - If `is_game` and the program contains `ask` (as a statement or a value), the first one is `ASK_IN_GAME` on its line.
  - `give back` inside an event is the existing "only inside a `to` block" error.
  - Main's `end` takes the line of the last top-level statement that is not a `to` block or an event block (today's rule, with events added). An event chunk's `end of event` takes the line of its last statement.

- [ ] **Step 1: Write the failing tests**

`tests/bytecode.rs`:

```rust
#[test]
fn a_shape_listing_is_pinned() {
    let src = "ball = circle red at 2, 3\nmove ball left 1\nforever\n    x of ball = x of ball + 1\n";
    assert_eq!(listing(&compile(src).unwrap()), "\
main
     1  line 1    text \"red\"
     2  line 1    number 1
     3  line 1    number 2
     4  line 1    number 3
     5  line 1    text \"\"
     6  line 1    make circle
     7  line 1    set ball
     8  line 2    get ball
     9  line 2    number 1
    10  line 2    move left
    11  line 2    end

forever
     1  line 4    get ball
     2  line 4    get ball
     3  line 4    get x of
     4  line 4    number 1
     5  line 4    plus
     6  line 4    set x of
     7  line 4    end of event
");
}
#[test]
fn text_examples_are_not_games() {
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "mon") {
            let src = std::fs::read_to_string(&path).unwrap();
            assert!(!compile(&src).unwrap().is_game, "{}", path.display());
        }
    }
    for src in ["ball = circle", "background red", "forever\n    print 1", "x = 1\nmove x left 1"] {
        assert!(compile(src).unwrap().is_game, "{src}");
    }
}
#[test]
fn names_set_in_events_are_globals() {
    let p = compile("score = 0\nwhen space key\n    found = yes\n    score = score + 1\n").unwrap();
    assert_eq!(p.global_names, vec!["score".to_string(), "found".to_string()]);
    assert!(p.events[0].chunk.local_names.is_empty());
}
```

`tests/messages.rs`:

```rust
("if yes\n    forever\n        print 1", 2, "A `when`, `every` or `forever` block must start at the left edge, not inside another block.")
("when ball touches edge\n    print 1", 1, "`ball` needs to be set outside any block before a `when` block can use it, like `ball = circle red`.")
("ball = circle\nname = ask \"Name?\"", 2, "`ask` works in text programs, not in games.")
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test bytecode --test messages`
Expected: FAIL.

- [ ] **Step 3: Implement the checker and compiler changes.**

- [ ] **Step 4: Run the whole suite**

Run: `cargo test --locked --workspace`
Expected: all PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src crates/monsoon/tests
git commit -m "feat(games): check and compile shapes, moves and event blocks"
```

---

### Task 6: The VM runs the game instructions

**Files:**
- Modify: `crates/monsoon/src/host.rs`, `crates/monsoon/src/vm.rs`, `crates/monsoon/src/ops.rs` (shape helpers and runtime messages), `crates/monsoon/src/errors.rs`
- Create: `crates/monsoon/tests/vm_game.rs`

**Interfaces:**
- Consumes: `Engine` (Task 1), ops (Task 5), tasks (Task 3).
- Produces: `Host` gains `fn stage(&mut self) -> Option<&mut crate::engine::Engine> { None }` (default; `TerminalHost` and `ScriptedHost` keep it). A game op with no stage is `OUR_BUG` on its line (unreachable: `is_game` programs never reach a text host). Runtime messages exactly as in Pinned messages. Colours given as values are checked with `Colour::from_name` on the text as `print` shows it (so `"Red"` is not a colour). `text of` on a text shape sets the shown form of any value; reading `text of` gives text. `colour of` gives the colour's name as text.

- [ ] **Step 1: Write the failing tests** (`tests/vm_game.rs`)

```rust
use monsoon::{compile::compile, engine::*, host::Host, vm::{Step, Vm}};

struct StageHost { engine: Engine, shown: Vec<String> }
impl Host for StageHost {
    fn show(&mut self, t: &str) { self.shown.push(t.into()); }
    fn ask(&mut self, _: &str) -> Option<String> { None }
    fn sleep(&mut self, _: f64) {}
    fn random(&mut self) -> f64 { 0.0 }
    fn stage(&mut self) -> Option<&mut Engine> { Some(&mut self.engine) }
}
fn run(src: &str) -> (StageHost, Step) {
    let p = compile(src).unwrap();
    let mut h = StageHost { engine: Engine::new(), shown: vec![] };
    let step = Vm::new(&p).run(&mut h, 100_000);
    (h, step)
}
fn err(src: &str) -> (usize, String) {
    match run(src).1 { Step::Error(e) => (e.line, e.message), s => panic!("{s:?}") }
}

#[test]
fn shapes_are_made_moved_and_read() {
    let (h, step) = run("ball = circle red size 2 at 3, 4\nmove ball right 1.5\nmove ball up 1\nprint x of ball\nprint y of ball\nprint colour of ball\nprint ball");
    assert_eq!(step, Step::Finished);
    assert_eq!(h.shown, vec!["4.5", "3", "red", "a circle"]);
    assert_eq!(h.engine.thing(ThingId(0)).size, 2.0);
}
#[test]
fn background_and_colours_from_values() {
    let (h, _) = run("c = \"blue\"\nbackground c\nb = square\ncolour of b = green");
    assert_eq!(h.engine.draw_list()[0], DrawItem::Clear(Colour::Blue));
    assert_eq!(h.engine.thing(ThingId(0)).colour, Colour::Green);
}
#[test]
fn text_shapes_show_any_value() {
    let (h, _) = run("score = 3\nlabel = text \"x\"\ntext of label = \"Score: \" + score\nprint text of label");
    assert_eq!(h.shown, vec!["Score: 3"]);
}
#[test]
fn shape_mistakes_have_friendly_messages() {
    assert_eq!(err("x = 5\nmove x left 1"), (2, "`move` needs a shape, like `ball = circle red`, but this is a number.".into()));
    assert_eq!(err("b = circle\nmove b left \"far\""), (2, "`move` needs a number, like `move ball left 1`.".into()));
    assert_eq!(err("b = circle\ncolour of b = \"teal\""), (2, "Monsoon doesn't know the colour \"teal\". Colours: red, orange, yellow, green, blue, purple, pink, brown, black, white, grey.".into()));
    assert_eq!(err("b = circle\ntext of b = \"hi\""), (2, "Only a text shape has `text of`, like `label = text \"Hi\"`.".into()));
    assert_eq!(err("b = circle\nremove b\nmove b left 1"), (3, "That circle has been removed from the game.".into()));
}
#[test]
fn sizes_must_be_positive_and_far_shapes_touch_the_edge() {
    assert_eq!(err("b = circle\nsize of b = 0"), (2, "A size must be more than 0.".into()));
    assert_eq!(err("b = circle\nsize of b = -3"), (2, "A size must be more than 0.".into()));
    assert_eq!(err("b = circle size 0"), (1, "A size must be more than 0.".into()));
    let (h, _) = run("b = circle\nx of b = 1000000");
    assert!(h.engine.touching_edge(ThingId(0)));
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test vm_game`
Expected: FAIL.

- [ ] **Step 3: Implement the ops in `vm.rs` and the helpers in `ops.rs`.**

- [ ] **Step 4: Run the whole suite**

Run: `cargo test --locked --workspace`
Expected: all PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src crates/monsoon/tests/vm_game.rs
git commit -m "feat(games): the VM makes, moves and changes shapes"
```

---

### Task 7: The game driver

**Files:**
- Create: `crates/monsoon/src/game.rs`, `crates/monsoon/tests/game.rs`
- Modify: `crates/monsoon/src/lib.rs` (add `pub mod game;`)

**Interfaces:**
- Consumes: `Vm` tasks (Task 3), `Program.events`/`Trigger` (Task 3), `Host::stage` (Task 6), `Engine`/`DrawItem` (Task 1), `format_error`.
- Produces:
  - `#[derive(Debug, Clone, Default)] pub struct FrameInput { pub dt: f64, pub keys_down: Vec<Key>, pub clicks: Vec<(f64, f64)> }` (clicks in view pixels).
  - `#[derive(Debug, Clone, PartialEq)] pub enum GameState { Running, Done, Stopped, Failed(MonsoonError) }` — `Done`: the top-level lines finished and there are no event blocks (the window stays open, nothing runs).
  - `#[derive(Debug, Clone, PartialEq)] pub struct FrameOutput { pub draw: Vec<DrawItem>, pub printed: Vec<String>, pub state: GameState }` — `printed` holds only this frame's new lines. `FrameInput` and `FrameOutput` must be `Send` (plain data).
  - `pub struct Game<'p>` with `pub fn new(program: &'p Program, random: Box<dyn FnMut() -> f64>) -> Game<'p>` and `pub fn frame(&mut self, input: &FrameInput) -> FrameOutput`.
- Behaviour per frame, in this order:
  1. Clamp `dt` (0..0.1) and add it to the game clock.
  2. Tasks waiting on `wait` whose time has come become runnable.
  3. Only once events have started: fire key events (pressed this frame, or a repeat due), click events (`Engine::hit` on each click; fires for the event whose subject currently holds that shape), `every` events that are due (at most once a frame each), and `forever` events. Firing an event whose last run is still going does nothing.
  4. Run every runnable task in the order they started, each up to 20,000 instructions. `Step::Wait(s)` sets its wake time to clock + s; `EventDone` ends it; `SliceUsed` continues next frame. Before events start, only task 0 (the top-level lines) runs. When task 0 finishes: events start now (the `every` clocks start here) if there are any, otherwise the state becomes `Done`.
  5. Only once events have started: for each `touches` event, look up its subjects in the globals now (a subject not holding a shape, or a removed shape, counts as not touching); if they touch now and didn't at the last check, start it (it runs from the next frame).
  6. Build the output: `engine.draw_list()`, then `Messages` with the printed lines younger than 3 seconds (latest 3), then `Banner("The game has ended. Press Esc to close.")` if stopped, or `ErrorBox(format_error(&e))` if failed.
- `stop` anywhere → `Stopped`; an error anywhere → `Failed`. After either, no task runs again and the picture stays frozen.

- [ ] **Step 1: Write the failing tests** (`tests/game.rs`)

```rust
use monsoon::{compile::compile, engine::*, game::*, ast::Key};

fn with<F: FnOnce(&mut Game)>(src: &str, f: F) {
    let p = compile(src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    f(&mut g);
}
fn tick(g: &mut Game, dt: f64, keys: &[Key]) -> FrameOutput {
    g.frame(&FrameInput { dt, keys_down: keys.to_vec(), clicks: vec![] })
}
fn circle_x(out: &FrameOutput) -> f64 {
    out.draw.iter().find_map(|d| match d { DrawItem::Circle { x, .. } => Some(*x), _ => None }).unwrap()
}

#[test]
fn top_level_lines_run_in_the_first_frame() {
    with("ball = circle red\nmove ball right 2", |g| {
        let out = tick(g, 1.0 / 60.0, &[]);
        assert_eq!(circle_x(&out), 384.0);
        assert_eq!(out.state, GameState::Done);
    });
}
#[test]
fn forever_starts_after_the_top_level_lines() {
    with("ball = circle\nforever\n    move ball right 0.5", |g| {
        for _ in 0..3 { tick(g, 1.0 / 60.0, &[]); }
        assert_eq!(circle_x(&tick(g, 1.0 / 60.0, &[])), (12.0 - 0.5) * 32.0); // 10.5 + 3 × 0.5
    });
}
#[test]
fn a_held_key_fires_on_press_then_every_eighth_of_a_second() {
    with("n = 0\nwhen right key\n    n = n + 1\nforever\n    if n is 4\n        print \"four\"", |g| {
        tick(g, 0.0, &[]); // top level
        let mut printed = vec![];
        for _ in 0..4 { printed.extend(tick(g, 0.125, &[Key::Right]).printed); }
        tick(g, 0.0, &[]);
        printed.extend(tick(g, 0.0, &[]).printed);
        assert_eq!(printed.first().map(String::as_str), Some("four"));
    });
}
#[test]
fn every_fires_on_its_seconds() {
    with("n = 0\nevery 1 second\n    n = n + 1\n    print n", |g| {
        tick(g, 0.0, &[]);
        let mut printed = vec![];
        for _ in 0..8 { printed.extend(tick(g, 0.25, &[]).printed); }
        assert_eq!(printed, vec!["1", "2"]);
    });
}
#[test]
fn touching_fires_once_each_time_they_start_touching() {
    with("a = square at 5, 5\nb = square at 5, 5\nn = 0\nwhen a touches b\n    n = n + 1\n    print n", |g| {
        let mut printed = vec![];
        for _ in 0..4 { printed.extend(tick(g, 0.01, &[]).printed); }
        assert_eq!(printed, vec!["1"]);
    });
}
#[test]
fn a_click_on_a_shape_fires_its_event() {
    with("ball = circle\nwhen ball is clicked\n    print \"hit\"", |g| {
        tick(g, 0.0, &[]);
        let out = g.frame(&FrameInput { dt: 0.01, keys_down: vec![], clicks: vec![(320.0, 240.0)] });
        assert_eq!(out.printed, vec!["hit"]); // fired and ran in the click frame
        let miss = g.frame(&FrameInput { dt: 0.01, keys_down: vec![], clicks: vec![(5.0, 5.0)] });
        assert!(miss.printed.is_empty());
    });
}
#[test]
fn an_event_still_running_is_not_started_again() {
    with("n = 0\nwhen space key\n    wait 1 second\n    n = n + 1\n    print n", |g| {
        tick(g, 0.0, &[]);
        let mut printed = vec![];
        printed.extend(tick(g, 0.1, &[Key::Space]).printed);
        printed.extend(tick(g, 0.1, &[]).printed);
        printed.extend(tick(g, 0.1, &[Key::Space]).printed);
        for _ in 0..20 { printed.extend(tick(g, 0.1, &[]).printed); }
        assert_eq!(printed, vec!["1"]);
    });
}
#[test]
fn wait_pauses_only_its_own_block() {
    with("ball = circle\nwhen space key\n    wait 5 seconds\nforever\n    move ball right 0.1", |g| {
        tick(g, 0.0, &[]);
        tick(g, 0.1, &[Key::Space]);
        let x = circle_x(&tick(g, 0.1, &[]));
        assert!(x > 320.0); // forever kept moving the ball while the space block waits
    });
}
#[test]
fn names_set_in_one_event_are_seen_by_others() {
    with("when space key\n    found = yes\nwhen q key\n    print found", |g| {
        tick(g, 0.0, &[]);
        tick(g, 0.1, &[Key::Space]);
        tick(g, 0.1, &[]);
        assert_eq!(tick(g, 0.1, &[Key::Letter('q')]).printed, vec!["yes"]);
    });
}
#[test]
fn print_shows_on_screen_for_three_seconds() {
    with("print \"hello\"\nforever\n    wait 1 second", |g| {
        let out = tick(g, 0.0, &[]);
        assert_eq!(out.printed, vec!["hello"]);
        assert!(out.draw.contains(&DrawItem::Messages(vec!["hello".into()])));
        for _ in 0..31 { tick(g, 0.1, &[]); }
        assert!(!tick(g, 0.1, &[]).draw.iter().any(|d| matches!(d, DrawItem::Messages(_))));
    });
}
#[test]
fn stop_freezes_the_game_with_a_banner() {
    with("when space key\n    stop", |g| {
        tick(g, 0.0, &[]);
        let out = tick(g, 0.1, &[Key::Space]);
        assert_eq!(out.state, GameState::Stopped);
        assert_eq!(out.draw.last(), Some(&DrawItem::Banner("The game has ended. Press Esc to close.".into())));
    });
}
#[test]
fn removed_shapes_never_touch_and_moving_one_is_an_error() {
    with("star = circle at 5, 5\nplayer = circle at 5, 5\nremove star\nwhen star touches player\n    print \"touch\"\nwhen space key\n    move star left 1", |g| {
        let mut printed = vec![];
        for _ in 0..3 { printed.extend(tick(g, 0.1, &[]).printed); }
        assert!(printed.is_empty());
        let out = tick(g, 0.1, &[Key::Space]);
        match out.state { GameState::Failed(e) => assert_eq!((e.line, e.message.as_str()), (7, "That circle has been removed from the game.")), s => panic!("{s:?}") }
        assert!(matches!(out.draw.last(), Some(DrawItem::ErrorBox(t)) if t.starts_with("Line 7: That circle")));
    });
}
#[test]
fn an_endless_top_level_loop_keeps_frames_coming() {
    with("ball = circle\nn = 0\nrepeat until n is -1\n    n = n + 1", |g| {
        for _ in 0..3 {
            let out = tick(g, 0.1, &[]);
            assert_eq!(out.state, GameState::Running);
            assert!(out.draw.iter().any(|d| matches!(d, DrawItem::Circle { .. })));
        }
    });
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test game`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `game.rs`.** The driver's own `Host` holds `&mut Engine`, the printed lines and the random source; `stage()` gives the engine.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test game`
Expected: PASS (13 tests). Then `cargo test --locked --workspace`: all PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/game.rs crates/monsoon/src/lib.rs crates/monsoon/tests/game.rs
git commit -m "feat(games): game driver with events, timers, touches and clicks"
```

---

### Task 8: `monsoon run` opens the window

**Files:**
- Modify: `crates/monsoon/src/cli.rs`, `crates/monsoon/src/main.rs`, `crates/monsoon/src/window.rs`, `crates/monsoon/src/errors.rs` (`NO_WINDOW`)
- Test: `crates/monsoon/tests/cli.rs`, `crates/monsoon/tests/cli_process.rs`

**Interfaces:**
- Consumes: `Game`, `FrameInput`, `FrameOutput`, `GameState` (Task 7); `render`, `letterbox`, `to_view` (Task 2).
- Produces:
  - `CliIo` gains `fn play(&mut self, program: &Program, file: &str) -> i32;` `main_with` calls it (instead of `run_program`) when `program.is_game`, and returns its code.
  - In `window.rs`: `pub enum ToWindow { Open { title: String }, Frame(FrameOutput), Done(i32) }`, `pub enum FromWindow { Frame(FrameInput), Quit }`, and `pub fn open(title: String, to_worker: Sender<FromWindow>, from_worker: Receiver<ToWindow>, worker: JoinHandle<i32>) -> !`.
- Threads (design: the window must live on the main thread; the bytecode holds `Rc`s, so it stays on the worker):
  - `main` keeps spawning the 64 MiB worker, but first makes the two channels and gives the worker its ends. It then waits for the worker's first message: `Done(code)` → exit with `code`; `Open { title }` → `window::open(...)`. If the worker ends without a message (text programs return normally), exit with its code as today.
  - `RealIo::play` (worker): builds `Game` (random from the same source `TerminalHost` uses), sends `Open { title: file }`, then loops: receive `Frame(input)` → `game.frame` → write `printed` lines to stdout → on the first `Failed`, write `format_error` to stderr → send `Frame(output)`. On `Quit` or a closed channel, return 1 if the game failed, else 0.
  - `window::open` (main): on Linux, if neither `DISPLAY` nor `WAYLAND_DISPLAY` is set, write `NO_WINDOW` to stderr, send `Quit`, exit 1. Otherwise open a resizable 640 × 480 macroquad window titled `title`, call `prevent_quit()`, and each frame: build `FrameInput` (`get_frame_time`, held keys among arrows, space and A–Z, left-clicks mapped with `to_view`), send it, receive the output, `render` it. On Esc or `is_quit_requested()`: send `Quit`, join the worker, `std::process::exit` with its code. A panic inside macroquad is caught at `open`'s top with `catch_unwind` and becomes the existing "Something went wrong inside Monsoon…" line and exit 1.

- [ ] **Step 1: Write the failing tests**

`tests/cli.rs` (its fake `CliIo` gains `play`, recording the call and returning 0):

```rust
#[test]
fn a_game_program_is_played_not_run_in_the_terminal() {
    // files: game.mon = "ball = circle"; run ["run", "game.mon"] → code 0, fake.played == vec!["game.mon"], nothing printed
}
#[test]
fn a_text_program_never_reaches_play() {
    // hello.mon = "print \"Hi\"" → code 0, out == ["Hi"], fake.played is empty
}
#[test]
fn check_and_bytecode_do_not_open_a_window() {
    // "check game.mon" → "No problems found in game.mon.", played empty; "bytecode game.mon" → listing, played empty
}
```

`tests/cli_process.rs`:

```rust
#[cfg(target_os = "linux")]
#[test]
fn no_display_on_linux_gives_a_plain_sentence() {
    // write game.mon = "ball = circle" to a temp dir; run the monsoon binary with `run game.mon`,
    // env_remove("DISPLAY"), env_remove("WAYLAND_DISPLAY"); expect exit code 1,
    // stderr == "Monsoon couldn't open a game window on this computer.\n", stdout empty
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test cli --test cli_process`
Expected: FAIL.

- [ ] **Step 3: Implement.**

- [ ] **Step 4: Run the tests, then play for real**

Run: `cargo test --locked --workspace`
Expected: all PASS.
Run: `cargo run -p monsoon -- run examples/games/catch-the-star.mon` (the file comes in Task 9; until then use any small game file in the scratchpad).
Expected: a window opens, arrows move the player, the star falls, a runtime error shows in the window and the terminal, Esc closes it with exit 0 (or 1 after an error). Take a screenshot for the report.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src crates/monsoon/tests
git commit -m "feat(games): monsoon run opens a game window"
```

---

### Task 9: Game examples, their tests, and the README

**Files:**
- Create: `examples/games/move-a-ball.mon`, `examples/games/catch-the-star.mon`, `examples/games/bouncing-ball.mon`, `crates/monsoon/tests/game_examples.rs`
- Modify: `README.md` (a "Make a game" section after "Your first program"), `docs/superpowers/specs/2026-12-05-monsoon-language-design.md` (one line under 5.9 pointing to the games design, which supersedes it)

**Interfaces:**
- Consumes: everything above.

The three examples use the tile coordinates. `catch-the-star.mon` is section 5.11's game redone: black background, a blue square player at 10.5, 14, a yellow star at a random column in row 1, `when left key`/`when right key` move the player 1, `forever` moves the star down 0.1, `when star touches player` scores, sets a text label at 2, 1 to `"Score: " + score` and puts the star back at a random column, row 1, and `when star touches edge` (bottom) prints the score and stops. Its star must start fully inside the screen so it doesn't touch the edge on frame one (row 1.5, size 0.8). `bouncing-ball.mon` bounces a ball off the edges using `x of`/`y of` and a speed per axis. `move-a-ball.mon` is the shortest: a ball and four key blocks.

- [ ] **Step 1: Write the failing tests** (`tests/game_examples.rs`, headless with `Game`, random always 0)

```rust
#[test]
fn every_game_example_compiles_as_a_game() { /* each examples/games/*.mon: compile ok, is_game */ }
#[test]
fn every_game_example_runs_ten_seconds_without_failing() {
    /* each: 600 frames of dt 1/60 holding no keys; state is never Failed */
}
#[test]
fn catch_the_star_scores_when_the_star_lands_on_the_player() {
    /* random 0 puts the star in column 1 (`random 1 to 20`). Hold Left for 9 frames of dt 0.125
       (press + 8 repeats: the player goes from 10.5 to 1.5), then 200 frames of dt 1/60 with no keys.
       Some frame's draw list contains DrawItem::Text with text "Score: 1", and no frame is Failed. */
}
#[test]
fn move_a_ball_moves_one_tile_per_press() {
    /* press Right once (one frame held, then released): the circle's x is 32 px right of the start */
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test game_examples`
Expected: FAIL (no examples).

- [ ] **Step 3: Write the examples and the README section.** The README section shows `move-a-ball.mon` in full and the command `monsoon run move-a-ball.mon`, says a window opens and Esc closes it, and links `examples/games/`. English only.

- [ ] **Step 4: Run the tests, then play each example**

Run: `cargo test --locked --workspace`
Expected: all PASS.
Run: `cargo run -p monsoon -- run examples/games/<each>.mon`
Expected: each plays as described. Note anything that feels wrong in the report.

- [ ] **Step 5: Commit**

```bash
git add examples/games README.md docs/superpowers/specs/2026-12-05-monsoon-language-design.md crates/monsoon/tests/game_examples.rs
git commit -m "feat(games): game examples, their tests and a README section"
```
