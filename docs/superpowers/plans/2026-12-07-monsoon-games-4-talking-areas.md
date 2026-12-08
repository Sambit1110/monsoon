# Monsoon games, step 4: talking and areas — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A game can have several named areas joined by doors (digits in the maps). The hero walks through a door, or `go to cave` sends them there, and areas remember what changed. Characters talk with `say`, and offer choices with `choose`, in a box that freezes the game. `when hero talks to old_man` and `when hero enters cave` start blocks. The tiny RPG from spec 6.12 runs as written.

**Architecture:**
- **Reading the program.** The tokenizer reads `area NAME` blocks the way it reads `world`. The checker validates areas and doors. The compiler turns every map into an area of the bytecode `World`.
- **Areas in the engine.** Every thing belongs to one area. Only the current area is live: drawn, clicked, touched, moved by behaviours and reached by group commands. Door pairing and the "tile beside a door" rule live in a new pure module, `areas.rs`.
- **Talking.** The speech and choice box is a new pure module, `talk.rs`: its state, its keys and clicks, and the button layout. The driver (`game.rs`) freezes the game clock while a box is up. The VM pauses a task on `say` and `choose` the way it pauses the main task on `ask`.

**Tech Stack:** Rust 2024 and the `monsoon` crate. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-06-monsoon-games-design.md` (approved 2026-12-06).
- It covers section 8 step 4, sections 6.10–6.12, the step 4 words of 6.13, and the parts of 5, 6.9, 7.3 and 7.5 that touch talking and areas.
- Steps 1–3 are merged into `main` (`db51513`), and this plan builds on them.
- The README pictures of every built-in, the docs and the 0.2.0 release are step 5 and stay out.

## Global Constraints

**Git and releases**
- Work on branch `games-4`, made from `main` at `db51513`.
- Commits are authored by Sambit1110 only: no `Co-Authored-By` lines and no Claude attribution anywhere.
- Pushing `games-4` is not granted yet. Ask Sambit before the first push (the CI checks in Task 6 need one).
- `main`, tags and releases need Sambit's go-ahead every time. No pre-releases.

**Code**
- Rust stable, edition 2024. No new crates.
- The compiler, VM, `engine.rs`, `moving.rs`, `areas.rs`, `talk.rs`, `game.rs` and `assets.rs` never touch files, the terminal, the clock, the window, the speakers or input devices. All randomness comes through the game's `random` source, so tests are exact.

**Behaviour**
- English only: words, examples, docs and messages. No Hindi anywhere. Text inside quotes is never restricted.
- A student never sees a Rust panic, a backtrace or a raw operating-system error.
- Text programs and step 1–3 games behave exactly as before. Every existing test and golden passes unchanged, except where a task names the test that changes and why.

**Release and CI**
- The release binary stays at most 15 MB, and the CI `ldd` allow-list and stress step stay exactly as they are.
- Every Monsoon word added to `GAME_WORDS` is mirrored in the VS Code grammar (`tests/editor_words.rs` checks this).

### Pinned values

**Areas and doors**

| What | Value |
|---|---|
| Area block | `area NAME` alone on a line at the left edge, then indented rows, read exactly like a `world` block (same indent, blank-line and end rules, same `MAP_*` checks except digits). `NAME` is an ordinary name (English letters, digits, `_`, not a Monsoon word). |
| `area` and `world` | A program has one `world`, or one or more `area` blocks, never both. A `world` program is one unnamed area. |
| Names | Area names are only looked up after `go to` and `enters`. They don't clash with ordinary names or legend groups: `area cave` and `cave = 5` can both exist. |
| Legend | Shared by every area. Every character in any area needs a legend line, except `.`, space and digits. |
| Doors | A digit in an area map is a door. Each digit appears exactly once in each of exactly two areas. Digits in a `world` stay a `MAP_DIGIT` error. |
| Door tiles | Each door is a non-solid thing in its area, drawn with the built-in picture `door`. It belongs to no group and shows as text as `a door`. |
| Start tile | Each area's start tile is its first `@` in reading order (row, then column), if it has one. In the first area written that contains an `@`, every `@` also makes things as its legend line says. In every other area, an `@` only marks the start tile and makes nothing. |
| First area | The game starts in the first area written. Things are built in every area before the first line runs. |
| Ground | Each area has its own ground and starts with `grass`. `ground P` changes the current area's ground. |
| Size | `world_size()`, the edges, the camera clamp and the ground use the current area's size. A thing in another area is kept inside its own area's edges. |
| The hero | The first thing in the current area, in the order made, whose behaviour is `moves with … keys`. If there is none, doors do nothing and `go to` only changes the area. |

**What "only the current area is live" means**

| What | Rule |
|---|---|
| Drawing, clicks | Things in the current area, plus every `on screen` thing (which belongs to no area). |
| Touching | Two things touch only if both are in the current area. `touches edge` uses the current area's edges. |
| Behaviours | Only things in the current area move. Things in other areas wait where they are, and their wander timers don't run. |
| Groups | `members(group)` gives the group's members in the current area only. So group commands, group properties, `GROUP_MANY` and `GROUP_EMPTY`, events and the camera only see the current area. Exceptions: behaviour and speed (R5), and setting size, colour, text or picture on a group, reach its members in every area; `move`, `move … to`, setting `x of` / `y of`, and `remove` stay in the current area. Reading a group property with none here but some in another area gives `GROUP_NOT_HERE`. (Amended by the final review, ruling R15.) |
| Things in names | A thing held in a name can still be moved, changed or removed from any area. It moves against its own area's solid things and edges. |
| Made in code | `circle`, `square`, `text`, `picture` and `add … at` make the thing in the current area, unless it is `on screen`. |
| Solid look-up | The solid grid is keyed by `(area, column, row)`. |
| Camera | A camera target that isn't in the current area counts as gone, so the last offset is kept. |
| Remembering | Removed and moved things stay that way. Names keep their values everywhere. |

**Travel**

| What | Value |
|---|---|
| Through a door | After behaviours move, the hero travels when their centre has just entered a door's tile cell, that is `|hx − dx| < 0.5` and `|hy − dy| < 0.5` now, but not at the last check or arrival. The hero is carried to the same digit in the other area, onto the tile beside it. The built-in sound `door` plays. |
| Beside a door | The first free tile of the side the hero faces, then right, left, down, up (the facing side is not tried twice). (Amended by the final review, ruling R13: the plan first said right, left, down, up.) A tile is free if it is inside the area, no solid thing's box overlaps it, and it isn't a door. If none is free, the hero arrives on the door itself, and the "just entered" rule stops it bouncing back. |
| `go to NAME` | The hero arrives on the area's start tile. Without one, they arrive beside its first door in reading order. Without either, they keep their `x, y`, kept inside the new area. `go to` the current area also travels. |
| Arriving | The area becomes current, then the hero is placed exactly (a jump, which keeps their facing), and `when … enters NAME` blocks start. |
| `when X enters NAME` | Starts on each arrival in area `NAME` when `X` stands for the hero carried (the thing itself, or a group it belongs to). `that X` is the hero. It doesn't start at the beginning of the game. A run started during the task step runs in that same step, after the runs already in the list, unless an `enters` run has already finished in that step: then it first runs in the next frame, so two areas whose `enters` blocks `go to` each other hop once a frame. Otherwise it first runs in the next frame. (Amended by the final review, rulings R11 and R16.) |
| Per-pair rule | `enters` and `talks to` runs follow step 3's rule: at most one run at a time per pair. |

**Talking**

| What | Value |
|---|---|
| `say X` | Shows `X` as text (exactly as `print` would show it) in the speech box, freezes the game, and pauses the run until the box closes. `say` is a statement. |
| Speaker name | In a `talks to` block, the box shows the second subject's name as written in the `when` line, with `_` shown as a space (`old man`). Elsewhere it shows no name. |
| Closing a speech box | A press of space that begins after the box appeared, or a click anywhere in the view. |
| `choose` | Only as the whole right side of a `=` line (`answer = choose "A", "B"`). It takes 2 to 6 values separated by commas, or one value that must be a list of 2 to 6 items at run time. It shows each one as text and gives back the chosen item exactly as given (a number stays a number). |
| Choice box | It shows the speaker's name and the text of that run's last `say` (if any), with one button per choice. The first button starts selected. Up and down move the selection without wrapping, one move per press. Space (a press that begins after the box appeared) picks the selected button, and a click on a button picks that button. |
| Button layout | In view pixels (640 × 480): button `i` of `n` (0 = top) is at `x = 368`, `y = 328 − (n − i) × 36`, width 240, height 28. The speech box is at `x = 16`, `y = 336`, width 608, height 128. |
| `talks to` | `when A talks to B` fires when space is newly pressed (no key repeat), `A` is next to `B` and `A` faces `B`. Next to and facing, for facing right: `b.x > a.x`, `(b.x − bw) − (a.x + aw) ≤ 0.5`, and `|b.y − a.y| < ah + bh`, using half-extents. The same holds for the other three directions. At most one pair per event per press: the nearest `B` by centre distance, the first made on a tie. |
| Facing | `Thing.facing` starts `Down`. A thing that moves with keys faces the way its held keys point after each step, even when blocked; if both axes are held, the horizontal one wins. Other moves (`move`, chase, follow, wander) face the way `x` changed, or the way `y` changed if `x` didn't. Jumps (`move … to`, setting `x of` / `y of`, travel) keep the facing. |

**Freezing and frame order**

| What | Value |
|---|---|
| While a box is up | The game clock doesn't advance. No events fire, nothing moves, timers and `wait`s don't count down, printed lines don't fade, and the animation clock stops. Only the box reads keys and clicks. |
| One box at a time | When a run pauses on `say` or `choose`, no other run runs for the rest of that task step. The others continue after the box closes. |
| Keys after a box | Keys held at the moment a box closes don't fire `when … key` or `talks to` until they are released and pressed again. `moves with` keys still move as soon as the box is gone. |
| Frame order | (1) Clock, only when no box is up. (2) If a box is up, it gets this frame's keys and clicks. If it is still up, skip to (8). If it closed, the frame continues from (4) with no time passing: a `choose` gets its value, and keys and clicks this frame don't fire events. (3) Fire key, click, every, forever and `talks to` events. (4) Run tasks; a run that pauses on `say` or `choose` puts the box up. (5) Behaviours move, unless a box is up. (6) Doors, unless a box is up. (7) Touches, unless a box is up. (8) Draw. |
| Draw order | The world and things as in step 3, then printed lines, then the speech or choice box, then the banner or error box. |

### Pinned messages

**Compile errors** (no `Try:` line unless shown):

| Name | Text |
|---|---|
| `AREA_AND_WORLD` | ``"A program uses one `world` or several `area` maps, not both."`` (on the line of whichever comes second) |
| `AREA_NAME` | ``"`area` needs a name, like `area village`."`` (any left-edge line whose first word is exactly `area` but that isn't `area NAME`, bare `area` and `area 5` included; `area` followed by an operator, `=`, `[`, `(` or `.` isn't an area line and gets the usual Monsoon-word error; `area² = 4` keeps its current message, and `areas = 2` still runs) (Amended by the final review, rulings R14 and R17.) |
| `AREA_TWICE` | ``"There is already an area called `{name}`, on line {line}."`` |
| `AREA_EMPTY` | ``"An `area` needs rows of map under it, indented, like `    TTTT`."`` |
| `DOOR_ALONE` | ``"Door `{d}` is only in area `{area}`. Put a `{d}` in one other area too, so the door leads somewhere."`` (on the digit's row line) |
| `DOOR_MANY` | ``"Door `{d}` is in the maps too many times. Each door digit goes in exactly two areas, once in each."`` (on the row line of the first extra one) |
| `AREA_UNKNOWN` | ``"There is no area called `{name}`."`` When `suggest::closest_word` finds a close area name, add ``" Did you mean `{suggestion}`?"`` and a `Try:` line with the word swapped. |
| `AREAS_NONE` | ``"`{word}` works with `area` maps, like `area village`, but this program has none."`` (`{word}` is `go to` or `enters`) |
| `GO_SHAPE` | ``"A `go` line looks like `go to cave`."`` |
| `ENTERS_SHAPE` | ``"An `enters` line looks like `when hero enters cave`."`` |
| `TALKS_SHAPE` | ``"A `talks to` line looks like `when hero talks to old_man`."`` |
| `SAY_WHAT` | ``"`say` needs something to say, like `say \"Hello!\"`."`` |
| `SAY_IN_TEXT` | ``"`say` works in games. In a text program, use `print`."`` (a program with `say` that doesn't open a window) |
| `CHOOSE_IN_TEXT` | ``"`choose` works in games. In a text program, use `ask`."`` |
| `CHOOSE_WHERE` | ``"`choose` goes on the right of `=`, like `answer = choose \"Yes\", \"No\"`."`` |
| `CHOOSE_FEW` | ``"`choose` needs at least 2 choices, like `choose \"Yes\", \"No\"`, or a list of them."`` (also a runtime error, when the one value isn't a list) |
| `CHOOSE_MANY` | ``"`choose` can show at most 6 choices."`` |
| `EVENT_SUBJECT` (existing) | Also used for `talks to` and `enters` subjects. |
| `THAT_OUTSIDE` (existing) | `that` now also works in `talks to` and `enters` blocks about that group. |

**Runtime errors:**

| Name | Text |
|---|---|
| `CHOOSE_LIST_SIZE` | ``"`choose` needs 2 to 6 choices, but the list has {n}."`` |
| `GROUP_NOT_HERE` | ``"There are no {name} things in this area."`` (reading a group with none in the current area but some in another; `GROUP_EMPTY` stays for a group gone everywhere) (Added by the final review, ruling R15.) |

## Review Focus

Each line names an input class or failure mode that no task's own tests would otherwise exercise, with the behaviour a person would expect. Each has a test in the task named.

1. **The space press that starts a conversation, and the one that ends it.** Talking to the old man doesn't skip his first line, and closing his last line doesn't start the talk again. Test: `space_neither_skips_nor_restarts_a_talk` (Task 4).
2. **Walking back through a door.** The hero arrives beside the door and stays put. Stepping onto it takes them back, and a door with no free tile beside it doesn't bounce them. Tests: `door_arrival_does_not_bounce` and `door_with_no_free_side_does_not_bounce` (Task 2).
3. **Areas remember and wait.** A coin taken in the village is still gone after a trip to the cave. A cave slime doesn't move while the hero is in the village. A `touches` event about cave things doesn't fire from the village. Tests: `areas_remember_what_changed` and `other_areas_wait` (Task 2).
4. **Two blocks talking at once** (touching a slime and talking to the old man in the same frame). One box shows at a time, the second shows after the first closes, and nothing moves in between. Test: `one_box_at_a_time` (Task 4).
5. **Keys held through a box.** Holding left while a box is up doesn't move the hero. When the box closes, `when left key` doesn't fire until left is pressed again, but `moves with` walking resumes at once. Test: `keys_held_through_a_box_are_swallowed` (Task 4).

---

### Task 1: Areas and doors: reading and checking

**Files:**
- Modify: `src/tokens.rs` (`GAME_WORDS` += `area`)
- Modify: `src/tokenizer.rs`, `src/ast.rs`, `src/parser.rs`, `src/checker.rs`, `src/bytecode.rs`, `src/errors.rs`, `src/game.rs` (`build_world` reads the new `World`), and the VS Code grammar under `editors/vscode/`
- Test: `tests/areas.rs` (new); `tests/worlds.rs` (field paths only)

**Interfaces:**
- Produces (tokens): `Token::AreaStart` with the area name as its value, emitted before an area's `MapRow`s. `world` keeps its current tokens.
- Produces (AST): `Program.world: Option<WorldMap>` becomes `Program.maps: Vec<WorldMap>`, and `WorldMap` gains `name: Option<String>` (`None` for `world`). `CheckedProgram` follows.
- Produces (bytecode):
  - `World { areas: Vec<AreaMap>, groups: Vec<GroupInfo> }`.
  - `AreaMap { name: String, width: u32, height: u32, tiles: Vec<Tile>, doors: Vec<Door>, start: Option<(u32, u32)> }`. The name is `""` for a `world`.
  - `Door { digit: u8, x: u32, y: u32 }`.
  - `GroupInfo.single` counts tiles across all areas.
  - Area index = written order.
- Produces (checker): `program.is_game` is true when there is any `area`, as for `world`. `say` alone does not open a window (Task 4).
- `build_world` keeps building area 0 exactly as before. Areas 1 and up are ignored until Task 2.

- [ ] **Step 1: Write the failing tests** in `tests/areas.rs`:
  - `two_areas_compile`: the spec 6.11 program (village, cave, `R is rock, solid`, `o is old_man`, plus `T is tree, solid`, `@ is hero, picture knight` and `s is slime`) compiles. Assert 2 areas named `village` and `cave`, the village is 12 × 3, door `1` at village 12, 2 and cave 1, 2, and the village start is 4, 2.
  - `at_sign_in_a_later_area_is_only_a_start`: an `@` in both areas gives `hero` tiles only in the first area, a start in both, and `single == true`.
  - One test per compile message: `AREA_AND_WORLD` both ways, `area` alone, `area my cave`, `area world`, `AREA_TWICE`, `AREA_EMPTY`, `DOOR_ALONE`, `DOOR_MANY` (a digit in three areas, and twice in one area), a missing legend in the second area, and `#` in an area row. Each asserts the exact text and line.
  - `world_digits_still_error`: `MAP_DIGIT` is unchanged for a `world`.
  - `area_name_is_not_a_variable`: `area cave` and `cave = 5`, then `print cave`, runs and prints `5`.
  - In `tests/worlds.rs`, change `world.width` to `world.areas[0].width` (and likewise for height and tiles). No assertion changes.
- [ ] **Step 2: Run** `cargo test -p monsoon --test areas`. Expected: FAIL (`AreaStart` and `areas` don't exist).
- [ ] **Step 3: Implement** the tokens, parser, checker and compiler parts. Order of checks: the tokenizer gives `AREA_*` and `MAP_*` as it reads. The checker gives `AREA_AND_WORLD`, `AREA_TWICE` and `LEGEND_*`, then `DOOR_*`; the first error in source order wins.
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass, including every earlier test.
- [ ] **Step 5: Commit**: `feat(games): area maps and door digits are read and checked`

### Task 2: Areas in the engine: building, current-area rules and doors

**Files:**
- Create: `src/areas.rs`, holding the pure rules for door pairs, the tile beside a door, and start tiles
- Modify: `src/engine.rs`, `src/game.rs`, `src/ops.rs`, `src/lib.rs`
- Test: `tests/engine_areas.rs` (new)

**Interfaces:**
- Consumes: Task 1's `World`, `AreaMap` and `Door`.
- Produces (engine):
  - `AreaId(pub u32)`.
  - `Thing` gains `area: AreaId` and `facing: Facing`, with `pub enum Facing { Left, Right, Up, Down }`. `facing` is kept here; Task 4 sets it.
  - `Engine::new` makes area 0, the 20 × 15 screen with no name and no ground.
  - `Engine::add_area(name: &str, width: u32, height: u32) -> AreaId`: the first call names and sizes area 0; each later call makes a new area with ground `grass`. `set_world` still sizes the current area.
  - `Engine::set_area(area: AreaId)`: switches the current area without carrying anyone (used while building).
  - `Engine::area() -> AreaId`, `Engine::area_name(area: AreaId) -> &str` and `Engine::area_count() -> usize`.
  - `Engine::add_door(digit: u8, x: u32, y: u32) -> ThingId`: a door in the current area.
  - `Engine::set_start(x: u32, y: u32)`: the current area's start tile.
  - `Engine::hero() -> Option<ThingId>`.
  - `Engine::go_to(area: AreaId)`: travel as pinned.
  - `Engine::check_doors()`: door travel as pinned; queues `SoundCmd::Play(door)`.
  - `Engine::take_arrivals() -> Vec<(AreaId, ThingId)>`: each arrival that carried a hero since the last call, in order.
  - `set_ground` sets the current area's ground.
- Produces (areas.rs):
  - `pub fn beside(door: (u32, u32), size: (u32, u32), facing: Facing, blocked: &dyn Fn(u32, u32) -> bool) -> (u32, u32)`, where `blocked` is true for a tile with a solid thing or a door. (`facing` added by the final review, ruling R13.)
  - `pub fn partner(doors: &[(AreaId, Door)], from: AreaId, digit: u8) -> Option<(AreaId, Door)>`.
- `build_world` builds every area in written order. For each area it calls `add_area` and `set_area`, adds the tiles, doors and start, then `set_area(AreaId(0))`. Things made by the program then go into the current area as pinned.
- `Game::frame` calls `engine.check_doors()` after behaviours (frame order 6). It keeps the arrivals for Task 3 to use; until then it drops them.

- [ ] **Step 1: Write the failing tests** in `tests/engine_areas.rs`, building games from small `area` programs with `hero moves with arrow keys`:
  - `game_starts_in_the_first_area`: only village things are in `draw_list`, and `world_size()` is the village's.
  - `walking_onto_a_door_travels_beside_its_partner`: hold right from beside village door `1` until `area()` is the cave; the hero is exactly at the cave tile right of cave `1`, and one `Play(door)` sound went out.
  - `door_arrival_does_not_bounce`: after arriving, 60 idle frames keep the area. Then hold left until back in the village, beside the village door on its free side (Review Focus 2).
  - `door_with_no_free_side_does_not_bounce`: a cave door boxed in by rocks. The hero arrives on the door, and 60 idle frames keep them in the cave (Review Focus 2).
  - `areas_remember_what_changed`: with `when hero touches a coin` / `remove that coin`, take a village coin, go to the cave and back. The coin is still removed, and a coin moved with `move` before leaving is still where it was (Review Focus 3).
  - `other_areas_wait`: a cave slime with `slime chases hero` keeps its exact position for 120 frames while the hero is in the village. A `when slime touches hero` block never fires from the village (Review Focus 3).
  - `group_commands_reach_this_area_only`: `move coin down 1` moves only the current area's coins. `print x of slime`, with one slime in each area, prints the current one's x.
  - `things_made_in_code_join_this_area`: a circle made in the cave isn't drawn after returning to the village. An `on screen` label is drawn in both areas.
  - `each_area_has_its_own_ground`: `ground dirt` run in the cave, then return. The village draws `grass` and the cave draws `dirt`.
  - `beside_prefers_right_left_down_up` and `partner_finds_the_other_area`: unit tests of `areas.rs`.
- [ ] **Step 2: Run** `cargo test -p monsoon --test engine_areas`. Expected: FAIL.
- [ ] **Step 3: Implement.** Areas don't change the engine's per-thing loops: each loop skips things whose `area` isn't current (and isn't `on screen`), and the solid grid key gains the area.
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass. Step 3's goldens and `stress` are unchanged.
- [ ] **Step 5: Commit**: `feat(games): areas in the engine; only the current area is live; doors carry the hero`

### Task 3: `go to` and `when … enters`

**Files:**
- Modify: `src/tokens.rs` (`GAME_WORDS` += `go`, `enters`), `src/parser.rs`, `src/ast.rs`, `src/checker.rs`, `src/bytecode.rs`, `src/vm.rs`, `src/ops.rs`, `src/game.rs`, `src/errors.rs`, VS Code grammar
- Test: `tests/areas.rs` (more tests)

**Interfaces:**
- Consumes: `Engine::go_to`, `take_arrivals`, `area_count`.
- Produces:
  - `StmtKind::GoTo(String)` and `Op::GoTo(u32)` (the area index).
  - `EventTrigger::Enters { thing: String, area: String }` and `Trigger::Enters { thing: u32, area: u32 }`, where `thing` is the subject's global slot.
  - `when a slime enters cave` accepts the article, as `touches` does. `that X` in an `enters` block is side 0.
  - After the task step and after doors, the driver takes the arrivals and starts each matching `enters` event with `start_pair(i, (hero, None))`, as pinned.

- [ ] **Step 1: Write the failing tests** in `tests/areas.rs`:
  - `go_to_arrives_on_the_start_tile`: `go to cave` in an `every 1 second` block puts the hero on the cave's `@` tile.
  - `go_to_without_a_start_uses_the_first_door`: the hero ends beside the cave's first door.
  - `go_to_with_neither_keeps_the_place`: a third area with no `@` and no door; the hero's `x, y` are kept inside it.
  - `go_to_without_a_hero_only_changes_the_area`.
  - `enters_runs_on_each_arrival`: `when hero enters cave` / `print "cave"` prints once per arrival, by door and by `go to`, and not at the start. `print that hero` prints `the hero`.
  - `enters_from_go_to_runs_in_the_same_step`: `go to cave` followed by `print "after"`, with an `enters` block printing `"entered"`. Both print in the same frame, `"after"` first.
  - `enters_for_another_subject_never_runs`: `when slime enters cave` doesn't run when the hero arrives.
  - Compile messages: `go cave` gives `GO_SHAPE`. `go to cvae` gives `AREA_UNKNOWN` with did-you-mean `cave` and a `Try:` line. `go to cave` in a `world` program gives `AREAS_NONE` with `go to`. `when hero enters` gives `ENTERS_SHAPE`, and `when hero enters mine` gives `AREA_UNKNOWN`.
- [ ] **Step 2: Run** `cargo test -p monsoon --test areas`. Expected: the new tests FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass.
- [ ] **Step 5: Commit**: `feat(games): go to an area, and when … enters`

### Task 4: Talking: `say`, `talks to`, facing and the frozen game

**Files:**
- Create: `src/talk.rs`, holding the box state, its input handling and the layout constants
- Modify: `src/tokens.rs` (`GAME_WORDS` += `say`, `talks`), `src/parser.rs`, `src/ast.rs`, `src/checker.rs` (drop `"say"` from `PRINT_FAMILY`), `src/bytecode.rs`, `src/vm.rs`, `src/engine.rs` (facing), `src/game.rs`, `src/window.rs`, `src/errors.rs`, `src/lib.rs`, VS Code grammar
- Test: `tests/talking.rs` (new); `tests/checker.rs` (the `say` hint)

**Interfaces:**
- Produces (language):
  - `StmtKind::Say(Expr)` and `Op::Say`.
  - `EventTrigger::TalksTo { thing: String, other: String }` and `Trigger::TalksTo { thing: u32, other: u32, speaker: String }`, where `speaker` is `other` as written with `_` shown as a space. `that` uses side 0 for `thing` and side 1 for `other`.
  - `when a villager talks to ...` and `when hero talks to a villager` accept articles.
- Produces (vm): `Step::Say(String)`. A task paused on `say` resumes on its next `run_task`. The terminal runner treats `Step::Say` as `OUR_BUG` (a text program can't reach it).
- Produces (talk.rs):
  - `pub struct Talk`, with `Talk::say(name: Option<String>, text: String, keys_down: &[Key])`.
  - `Talk::input(&mut self, keys_down: &[Key], clicks: &[(f64, f64)]) -> Option<TalkDone>`, with `pub enum TalkDone { Said, Chose(usize) }`.
  - `Talk::is_up() -> bool` and `Talk::draw() -> Option<DrawItem>`.
  - The constants `SPEECH_BOX: (f64, f64, f64, f64)` and `pub fn choice_button(i: usize, n: usize) -> (f64, f64, f64, f64)`, as `(x, y, width, height)` from the pinned layout.
  - `Talk` remembers which keys were down when the box went up, so only a fresh press counts.
- Produces (draw): `DrawItem::Speech { name: Option<String>, text: String }`. The window draws it in `SPEECH_BOX`: the name at the top left, then the text wrapped with the existing `wrap`, at most 4 lines, with `...` (three ASCII dots) ending a cut line, as on a cut choice button. (Amended by the final review: the plan first said `…`, which the default font may lack.)
- Produces (engine): `facing` is kept as pinned.
- The driver follows the pinned freezing and frame order, and swallows held keys when the box closes. A `talks to` firing starts with `start_pair(i, (a, Some(b)))`. `Talk::say` gets the keys held in the frame the box goes up, so the press that started the talk can't close it.

- [ ] **Step 1: Write the failing tests** in `tests/talking.rs`, driving `Game` with scripted keys:
  - `talking_to_the_old_man_shows_his_line`: the hero stands left of the old man facing right, and space is pressed. The next frame's draw list ends with `Speech { name: Some("old man"), text: "Hello" }`.
  - `space_neither_skips_nor_restarts_a_talk`: holding space for 10 frames keeps the first line up. Release and press again: the second line shows. Release and press again: the box closes, and holding space for 10 more frames doesn't start the talk again (Review Focus 1).
  - `talks_to_needs_next_to_and_facing`: no talk when facing away, when 2 tiles away, or when level but offset by a whole tile across.
  - `nearest_one_talks`: two villagers both in front gives one run, about the nearer one.
  - `the_game_freezes_while_a_box_is_up`: during the box, a chasing slime, an `every 0.5 seconds` counter, a `wait 1 second` in another block, and the fading of printed lines all stay exactly as they were. After the box closes, they continue from there.
  - `one_box_at_a_time`: a hero who touches a slime (with a `say` block) and talks to the old man in the same frame. Only one box is up; the second shows only after the first closes, and nothing moves in between (Review Focus 4).
  - `keys_held_through_a_box_are_swallowed`: hold left while the box is up; the hero's x doesn't change. Close the box with left still held: `when left key` doesn't fire until left is released and pressed again, but `moves with arrow keys` moves the hero on the next frame (Review Focus 5).
  - `a_click_closes_a_speech_box`.
  - `say_outside_talks_has_no_name`: `say` in a `touches` block gives `name: None`.
  - `facing_follows_movement`: holding up then right gives `Right`; walking into a wall while holding down gives `Down`; `move hero to` keeps the facing.
  - Compile messages: `say` alone gives `SAY_WHAT`. `say "hi"` in a text program gives `SAY_IN_TEXT`. `when hero talks old_man` gives `TALKS_SHAPE`. `that old_man` works in a `talks to` block about `old_man`.
  - In `tests/checker.rs`, the loop over the print family drops `say` and gets one new assertion that `say "hi"` alone gives `SAY_IN_TEXT`.
- [ ] **Step 2: Run** `cargo test -p monsoon --test talking --test checker`. Expected: FAIL.
- [ ] **Step 3: Implement.** The window draws `Speech` in `window.rs`; keep its look simple: a dark box with a light border, the name in yellow.
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass.
- [ ] **Step 5: Commit**: `feat(games): say, when … talks to, and a game that freezes while someone talks`

### Task 5: `choose`

**Files:**
- Modify: `src/tokens.rs` (`GAME_WORDS` += `choose`), `src/parser.rs`, `src/ast.rs`, `src/checker.rs`, `src/bytecode.rs`, `src/vm.rs`, `src/talk.rs`, `src/game.rs`, `src/window.rs`, `src/errors.rs`, VS Code grammar
- Test: `tests/talking.rs` (more tests)

**Interfaces:**
- Consumes: `Talk`, `TalkDone::Chose`, `choice_button`.
- Produces:
  - `ExprKind::Choose(Vec<Expr>)`, allowed by the parser only as the whole right side of a `=` line.
  - `Op::Choose(u8)`, with that many values on the stack.
  - `Step::Choose(Vec<Value>)`. `Vm::give_choice(id: TaskId, v: Value)` pushes the result; until then, `run_task` gives back the same `Step::Choose`, as `ask` does.
  - `Talk::choose(name: Option<String>, text: Option<String>, options: Vec<String>, keys_down: &[Key])`.
  - `DrawItem::Choices { name: Option<String>, text: Option<String>, options: Vec<String>, selected: usize }`, drawn in the speech box, with the buttons at `choice_button` and the selected one highlighted.
  - The driver remembers each run's last `say` text for its `choose`.

- [ ] **Step 1: Write the failing tests** in `tests/talking.rs`:
  - `choose_gives_back_the_picked_text`: `answer = choose "Give me a sword", "Bye"`, then `print answer`. Down, then space, prints `Bye`.
  - `choose_keeps_the_last_said_text`: after `say "The cave is dangerous."`, the `Choices` item has that `text` and the speaker's name.
  - `selection_does_not_wrap`: up on the first and down on the last stay put. Holding down for 30 frames moves only once.
  - `clicking_a_button_picks_it`: a click at the centre of `choice_button(1, 3)` picks the second choice.
  - `choose_from_a_list` gives back a number: `choose [1, 2, 3]` picking the third prints `3`.
  - `the_game_freezes_while_choosing`.
  - Errors: `choose "Yes"` gives `CHOOSE_FEW`, seven values give `CHOOSE_MANY`, `print choose "a", "b"` gives `CHOOSE_WHERE`, and `answer = choose "a", "b"` in a text program gives `CHOOSE_IN_TEXT`. At run time, `choose [1]` gives `CHOOSE_LIST_SIZE` with `n = 1`, and `x = 5` then `choose x` gives `CHOOSE_FEW`.
- [ ] **Step 2: Run** `cargo test -p monsoon --test talking`. Expected: the new tests FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass.
- [ ] **Step 5: Commit**: `feat(games): choose shows buttons and gives back the choice`

### Task 6: The tiny RPG, fuzzing, README

**Files:**
- Create: `examples/games/tiny-rpg.mon`
- Modify: `tests/game_examples.rs`, `tests/no_panic.rs`, `README.md`

- [ ] **Step 1: Write the example.** `examples/games/tiny-rpg.mon` is the spec 6.12 program exactly as written there, with one comment line at the top. If anything in it doesn't compile or run as the spec describes, that is a bug in Tasks 1–5: fix the code, not the example.
- [ ] **Step 2: Write the failing tests:**
  - In `game_examples.rs`, add `tiny_rpg_plays_through`, driven headless with scripted keys. The test logs each new speech or choice box (its name, text and options), each sound, each printed line and each change of `engine().area()`, and pins that log in the existing golden style. The script:
    1. Collect the village coin at 6, 2.
    2. Talk to the old man, and pick `Give me a sword`.
    3. Walk through door `1` into the cave.
    4. Let both slimes reach the hero. Each one is removed and plays `hit`.
    5. Collect a cave coin.
    6. Walk back through the door to the village.

    The log must show both of the old man's lines, the choice, both area changes, and the label text `Coins: 2`.
  - Add `tiny_rpg_without_the_sword_ends`: pick `Bye`, go to the cave, and let a slime reach the hero. The box shows `Ouch! The slime got you.` with no name. After it closes, the game prints `You collected {n} coins` (with the scripted count), and the state is `Stopped`.
  - In `no_panic.rs`, random game programs also draw from 1–3 small area maps (random rows from `"T.c@~ 12"`, with legend lines and some broken door counts), `go to` a random area name (sometimes a wrong one), `when hero enters`, `say`, `choose` with 1–7 choices, and `when hero talks to`. They run 180 frames with random keys including space and random clicks. Nothing may panic (compile errors are fine).
- [ ] **Step 3: Run** `cargo test --workspace`, the stress command (`cargo test --release -p monsoon --test stress -- --ignored`) and `cargo build --release -p monsoon`. Expected: all pass, the size is under 15 MB, and there are zero warnings.
- [ ] **Step 4: README.** Under "Make a game", add a short talking example (`when hero talks to old_man` with one `say` and one `choose`) and a two-area map with a door, still saying games arrive in 0.2.0.
- [ ] **Step 5: Commit**: `feat(games): the tiny RPG example; area and talking fuzzing; README`
- [ ] **Step 6: Push** (only after Sambit grants pushing `games-4`) and check that CI passes on all three systems, with the stress and `ldd` steps unchanged.
- [ ] **Step 7: Window check by Sambit**, not automated: `cargo run --release -p monsoon -- run examples/games/tiny-rpg.mon`. Talk to the old man, take the sword, go through the door and back.
