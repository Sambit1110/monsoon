# Monsoon games, step 3: worlds — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A game can be drawn as a text map with a legend (`T is tree, solid`). Solid things and the world's edges block movement. Legend names are groups that events can use with `a` and `that`. One-line behaviours (`hero moves with arrow keys`, `slime chases hero`) move things inside the engine, and `camera follows hero` scrolls a world bigger than the screen.

**Architecture:**
- **Reading the program.** The tokenizer reads a `world` block's rows as raw text and recognises legend lines. The checker validates the map and legend and turns each legend name into a program-wide name holding a group. The compiler puts the map into the bytecode `Program`.
- **Engine.** `engine.rs` gains a world: groups, solid things, a size, a ground picture, a camera, and things fixed `on screen`.
- **Movement.** A new pure module `moving.rs` holds the movement rules: blocking with a sweep, edges, corner help, and the four behaviours.
- **Driver.** `game.rs` builds the world before the first line runs, runs behaviours once per step, and runs event blocks once per pair of things.

**Tech Stack:** Rust 2024 and the `monsoon` crate. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-06-monsoon-games-design.md` (approved 2026-12-06). It covers section 8 step 3, sections 6.1–6.3, 6.6–6.9 and 6.13, and the parts of 5, 7.1, 7.2 and 7.5 that touch worlds. Steps 1 and 2 are merged into `main` (`e9656f2`); this plan builds on them. Talking, areas, doors, `go to` and `enters` are step 4 and stay out.

## Global Constraints

**Git and releases**
- Work on branch `games-3`, made from `main` at `e9656f2`.
- Commits are authored by Sambit1110 only: no `Co-Authored-By` lines and no Claude attribution anywhere.
- Pushing `games-3` is not granted yet. Ask Sambit before the first push (the CI checks in Task 6 need one).
- `main`, tags and releases need Sambit's go-ahead every time. No pre-releases.

**Code**
- Rust stable, edition 2024. No new crates.
- The compiler, VM, `engine.rs`, `moving.rs`, `game.rs` and `assets.rs` never touch files, the terminal, the clock, the window, the speakers or input devices. All randomness comes through the game's `random` source, so tests are exact.

**Behaviour**
- English only: words, examples, docs and messages. No Hindi anywhere. Text inside quotes is never restricted.
- A student never sees a Rust panic, a backtrace or a raw operating-system error.
- Text programs, step 1 games and step 2 games behave exactly as before, with one exception: things now stop at the world's edges (spec 6.6). Every existing test and golden passes unchanged, except where a task names the test that changes and why.

**Release and CI**
- The release binary stays at most 15 MB, and the CI `ldd` allow-list stays exactly as it is.
- Every Monsoon word added to `GAME_WORDS` is mirrored in the VS Code grammar (`tests/editor_words.rs` checks this).

### Pinned values

**The map**

| What | Value |
|---|---|
| Map block | `world` alone on a line at the left edge, then the indented rows under it. The first row's indent is the map's left edge; spaces after it are empty tiles. Blank lines inside are skipped. The block ends at the first non-blank line indented no further than `world`. |
| Map characters | Printable ASCII only. `.` and space are empty ground. `#` is never allowed (it starts a note). Digits are not allowed in a `world` (they will be doors between areas in step 4). |
| World size | Width = the longest row in characters; height = the number of rows. A program with no `world` is a 20 × 15 world, the screen. |
| Tile place | The character in column `c` (1 = the map's left edge) of row `r` makes a thing of size 1 centred at `x = c`, `y = r`. |
| Legend line | `C is NAME`, then optionally `, solid` and `, picture P` (built-in name or `"file.png"`), in either order, at most once each. It must be at the left edge, outside any block. `C` is one printable ASCII character other than space, `.`, `#` or a digit. |
| Legend picture | `picture P` if given. Otherwise `NAME` must be a built-in picture name. |
| Group options | If two legend lines share a `NAME`, `add NAME at` uses the first line's picture and `solid`. |

**Drawing**

| What | Value |
|---|---|
| Ground | A program with a `world` starts with ground `grass`. A program with no `world` has no ground until a `ground` line runs. `ground P` takes a built-in picture name or `"file.png"`, drawn tiled under the whole world. |
| Outside the world | The background colour (black by default, set by `background` as in step 1). |
| Draw order | Clear, then ground, then solid things, then other world things in the order made, then `on screen` things in the order made, then messages and banner. |
| Culling | Only things whose box overlaps the view (widened by 1 tile on every side) are in the draw list. |

**Movement**

| What | Value |
|---|---|
| Edges | Solid for every move of a world thing: its box stays inside `x ∈ [0.5, W + 0.5]`, `y ∈ [0.5, H + 0.5]`. |
| Box for blocking | The thing's half-extent box (as touching uses for squares and pictures; a circle uses its square box). Meeting edge to edge is not overlapping. |
| Who blocks | Only solid things, and never the mover itself. Removed and `on screen` things never block. Moving things pass through each other unless the other is solid. A solid thing being moved is blocked by other solid things. |
| A move | Along `x` first, then along `y`. On each axis it stops flush against the first solid thing in its path, however far the move. Solid things the mover already overlaps when the move starts are ignored for that move, so it can walk out. |
| Jumps | `move … to`, `x of … =`, `y of … =`, and `at` when making place the thing exactly there, then keep it inside the edges. A jump may land on a solid thing. |
| Speed | In tiles per second, used only by behaviours. Default 3. Set with `speed of X = N`, on a thing or a group. Less than 0 is a runtime error. |
| Corner help | Behaviours only, not `move`. When a step is blocked on one axis, and sliding up to 0.4 tiles across that axis would let it pass the blocker, it slides that way by up to `speed × dt`. |

**Behaviours**

| What | Value |
|---|---|
| `moves with arrow keys` / `wasd keys` | Each held key moves at the thing's speed. Two keys at right angles move diagonally, each axis at `speed / √2`. Opposite keys cancel. |
| `chases T` | Each step it moves toward T's centre along the axis with the larger distance. If that makes no progress, it moves along the other axis for 0.5 s (toward T, or down/right if level). It stops while the centre distance is less than 0.05. |
| `follows T` | Like `chases`, but stops while the centre distance is at most 1. |
| Target with several things | A group target means its nearest member (straight-line distance; on a tie, the first made). A target with no things left, or a removed thing, means stand still. |
| `wanders` | Walks one of 4 directions for `1 + r` seconds, then pauses for `0.5 + r` seconds, and repeats. A blocked step picks a new direction at once. Direction = `[left, right, up, down][floor(r × 4)]`, clamped to 3. Each `r` is a fresh draw from the game's random source. |
| On a group | Applies to every member now and to members added later. On a thing, it applies to that thing only. The latest command for a thing wins. |
| `stops` | Clears the behaviour, on a thing or a group (including the group's default for later members). |

**Camera, screen and events**

| What | Value |
|---|---|
| Camera | Shows 20 × 15 tiles. With no `camera follows`, it shows the top-left of the world. `camera follows X`: the view's centre is X's centre, clamped so the view stays inside the world. On an axis where the world is smaller than the view, that axis stays at the left or top. |
| `on screen` | An option on `circle`, `square`, `text` and `picture`. Its `x, y` are screen tiles (the view's top-left tile is 1, 1). The camera doesn't move it. It is never blocked and never touches world things or edges. Clicks check it before world things. |
| Per-pair events | A `when` block with a group in its trigger runs at most once at a time for each pair of things. `touches` fires once each time a pair begins touching. |
| Frame order | Clock → fire key/click/every/forever events → run tasks → behaviours move (one engine step of `dt`) → check touches → draw. |

**How things and groups show as text**

| What | Value |
|---|---|
| A thing from a group | `the NAME` if its legend character appears exactly once in the map, else `a NAME` (`an NAME` when NAME starts with a, e, i, o or u). `_` shows as a space. Things made in code show as before (`a circle`, `a picture`). |
| A group | `the NAME group`, with `_` shown as a space. |

### Pinned messages

**Compile errors** (no `Try:` line unless shown):

| Name | Text |
|---|---|
| `MAP_TWO` | ``"A program can have only one `world`."`` |
| `MAP_EMPTY` | ``"A `world` needs rows of map under it, indented, like `    TTTT`."`` |
| `MAP_HASH` | ``"`#` starts a note in Monsoon, so row {row} of the map can't use it. Use another character, like `W` for a wall."`` |
| `MAP_DIGIT` | ``"Row {row} of the map has `{c}`. Digits are for doors between areas, so use another character."`` |
| `MAP_CHAR` | ``"Row {row} of the map has `{c}`, which isn't on an ordinary keyboard. Use a letter or a symbol like `~` or `*`."`` (a tab shows as `tab`) |
| `MAP_ROW_INDENT` | ``"Row {row} of the map starts further left than the first row. Every row must start in the same column as the first."`` |
| `LEGEND_MISSING` | ``"Row {row} of the map uses `{c}`, but no line says what it is. Add a line like `{c} is tree, solid`."`` (the first row where `{c}` appears) |
| `LEGEND_NO_MAP` | ``"`{c} is {name}` says what `{c}` means in a map, but this program has no `world`."`` |
| `LEGEND_TWICE` | ``"`{c}` already has a line saying what it is, on line {line}."`` |
| `LEGEND_SHAPE` | ``"A legend line looks like `T is tree, solid` or `@ is hero, picture knight`."`` |
| `LEGEND_CHAR` | ``"`{c}` can't be used in a map: `.` and spaces are empty ground, `#` starts a note, and digits are for doors."`` |
| `LEGEND_NEEDS_PICTURE` | ``"`{name}` isn't a built-in picture, so say which picture to use, like `{c} is {name}, picture knight`."`` When `suggest::closest_word` finds a close built-in picture, give step 2's `PICTURE_UNKNOWN` did-you-mean form instead. |
| `GROUP_SET` | ``"`{name}` is a group from the map's legend, so it can't be set to something else. Use another name."`` |
| `THAT_OUTSIDE` | ``"`that {name}` only works inside a `when` block about {article} {name}, like `when hero touches {article} {name}`."`` (`{article}` is `a` or `an` by the rule above) |
| `THAT_NOT_GROUP` | ``"`that` goes before a group from the map's legend, like `that coin`."`` |
| `ADD_GROUP_ONLY` | ``"`add … at` only works with a group from the map's legend, like `add coin at 7, 2`."`` |
| `MOVES_WITH` | ``"A `moves with` line looks like `hero moves with arrow keys` or `hero moves with wasd keys`."`` |
| `CAMERA_SHAPE` | ``"A `camera` line looks like `camera follows hero`."`` |
| `GROUND_WHAT` | ``"`ground` needs a picture name or a PNG file in quotes, like `ground dirt` or `ground \"sand.png\"`."`` |
| `ON_SCREEN` | ``"`on` is used as `on screen`, like `label = text \"Coins: 0\" on screen at 1, 1`."`` |
| `GAMES_ONLY` (existing) | `{word}` can now also be `camera`, `add … at`, `that`, or a behaviour word, each added by the task that parses it (3, 4, 5). `world` and `ground` always open a window, so they never get this message. |
| `EVENT_SUBJECT` (existing) | legend groups count as set |

**Runtime errors:**

| Name | Text |
|---|---|
| `GROUP_MANY` | ``"{name} has {n} things in it. Inside a `when` block, use `that {name}`."`` |
| `GROUP_EMPTY` | ``"There are no {name} things left in the game."`` |
| `REMOVED` (existing) | Uses the group name for a thing from a group: ``"That coin has been removed from the game."`` |
| `SPEED_NEGATIVE` | ``"A speed can't be less than 0. Use 0 to keep it still."`` |

`{name}` in all of these is the name as written (with `_`). Only "as text" output shows `_` as a space.

## Review Focus

Each line names an input class or failure mode that no task's own tests would otherwise exercise, and the behaviour a person would expect. Each has a test in the task named.

1. **Old programs that move things off the screen** (step 1's bouncing ball checks `x of ball is more than 20`). Things now stop at the edge, and the shipped examples still work. Tests: `coin_collector_hero_stops_at_the_left_edge` (Task 2) and the updated bouncing-ball golden (Task 6).
2. **A hero walking with keys toward a one-tile gap, slightly out of line.** It slides into the gap instead of sticking on the corner. Test: `corner_help_slides_into_a_one_tile_gap` (Task 4).
3. **A long or fast move at a wall** (`move hero right 10`, speed 50). It stops at the wall and never passes through. Tests: `long_move_stops_at_the_first_wall` (Task 2) and `fast_chaser_never_passes_through_a_wall` (Task 4).
4. **A thing that ends up inside a solid thing** (`move hero to` onto a tree). It can walk out and does not get stuck. Test: `thing_inside_a_wall_can_walk_out` (Task 2).
5. **A big world** (200 × 200 tiles, 200 moving things). It stays smooth. Tests: `draw_list_has_only_visible_things` (Task 5) and the release stress test `two_hundred_chasers_in_a_big_world` (Task 6).

---

### Task 1: Maps and legends: reading and checking

**Files:**
- Modify: `src/tokens.rs` (`GAME_WORDS` += `world`, `solid`, `ground`, `camera`, `moves`, `follows`, `chases`, `wanders`, `stops`, `speed`, `that`, `on`, `screen`)
- Modify: `src/tokenizer.rs`, `src/ast.rs`, `src/parser.rs`, `src/checker.rs`, `src/bytecode.rs`, `src/errors.rs`, and the VS Code grammar under `editors/vscode/`
- Test: `tests/worlds.rs` (new)

`arrow`, `wasd` and `keys` are **not** reserved. They only mean something after `moves with`, like `a`/`an` after `touches`, because `arrow` is a built-in picture and `keys` is a likely name for a counter.

**Interfaces:**
- Produces (tokens): `Token::MapRow { line: usize, text: String }` for each row, with the text after the map's left edge and trailing spaces kept. `Token::LegendChar(char)` starts a line whose first character is a symbol followed by ` is ` (letters stay ordinary names).
- Produces (AST):
  - `Program.world: Option<WorldMap>` with `WorldMap { line: usize, rows: Vec<(usize, String)> }`.
  - `Program.legend: Vec<Legend>` with `Legend { line: usize, ch: char, name: String, solid: bool, picture: Option<AssetSource> }`.
  - `StmtKind::Ground(AssetSource)`.
- Produces (bytecode):
  - `Program.world: Option<World>`.
  - `World { width: u32, height: u32, tiles: Vec<Tile>, groups: Vec<GroupInfo> }`.
  - `Tile { x: u32, y: u32, group: u32 }`, where `group` indexes `groups`.
  - `GroupInfo { name: String, slot: u32, picture: String, solid: bool, single: bool }`. `slot` is the global slot holding the group. `picture` is a built-in name or the file name as written. `single` means the legend character appears exactly once.
  - `Op::Ground(u32)`: a constant holding the picture name or file.
  - Legend and ground files are added to `Program.files` as `FileKind::Picture`, first use only, in source order.
- Produces (checker): legend names are globals known before line 1. `program.is_game` is true when there is a `world` or a `ground` line.

- [ ] **Step 1: Write the failing tests** in `tests/worlds.rs`, using the existing compile-error test helpers (see `tests/pictures.rs`):
  - `map_and_legend_compile`: the spec 6.2 map, with legend `T is tree, solid`, `~ is water, solid`, `c is coin` and `@ is hero, picture knight`, compiles. Assert `world.width == 16`, `height == 4`, 4 groups, and the tile at column 4 row 3 is in group `hero` with `single == true`.
  - `rows_of_different_lengths_and_leading_spaces`: `"  T"` under a first row `"TTTT"` puts `T` at column 3 and gives width 4.
  - One test per compile message above. Each asserts the exact text and line. Cover `#` in a row, `5` in a row, `é` in a row, a tab in a row, a row indented less than the first, a missing legend (naming the first row where the character appears), a legend with no map, `T` defined twice, `. is grass`, `@ is hero` (no picture), `T is tre` (did-you-mean `tree`), `coin = 5` with a `c is coin` legend, and `ground 5`. (`ON_SCREEN` is tested in Task 5, where `on` is parsed.)
  - `legend_file_is_a_file_use`: `@ is hero, picture "hero.png"` and `ground "sand.png"` appear in `program.files`.
  - `old_names_still_work`: `arrow = 3`, `keys = 2` and `a = 5` in a text program still run and print as before. `speed = 1` now gives the existing "this is a Monsoon word" error, and that test is updated.
- [ ] **Step 2: Run** `cargo test -p monsoon --test worlds`. Expected: FAIL (the tokens and fields don't exist yet).
- [ ] **Step 3: Implement** the tokens, parser, checker and compiler parts above. Notes:
  - The tokenizer starts a map when a logical line is exactly `world`.
  - The checker gives `MAP_*` before `LEGEND_*`, and the first error in source order wins.
  - `ground` compiles like `background` and opens a window.
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: every test passes, including all earlier ones (no ignored ones).
- [ ] **Step 5: Commit**: `feat(games): world maps and legend lines are read and checked`

### Task 2: The engine's world: groups, solid things, edges and ground

**Files:**
- Create: `src/moving.rs`, holding pure movement rules over plain boxes, with no engine state
- Modify: `src/engine.rs`, `src/game.rs`, `src/vm.rs`, `src/ops.rs`, `src/window.rs` (draw `DrawItem::Ground`), `src/lib.rs`
- Test: `tests/engine_world.rs` (new); `tests/game_examples.rs` (one new test)

**Interfaces:**
- Consumes: `bytecode::World`, `GroupInfo`, `Tile`, `Op::Ground` (Task 1).
- Produces (engine):
  - `GroupId(pub u32)`.
  - `Thing` gains `group: Option<GroupId>`, `solid: bool`, `on_screen: bool`, `speed: f64` (3.0) and `behaviour: Option<Behaviour>`. `Behaviour` is defined in Task 4; here it is an empty enum placeholder that Task 4 fills.
  - `Engine::set_world(width: u32, height: u32)`.
  - `Engine::add_group(name: &str, picture: Option<PictureId>, solid: bool, single: bool) -> GroupId`.
  - `Engine::add_member(group: GroupId, x: f64, y: f64) -> ThingId`.
  - `Engine::members(group: GroupId) -> Vec<ThingId>` (not removed, in the order made).
  - `Engine::group_name(group) -> &str`.
  - `Engine::set_ground(picture: Option<PictureId>)`.
  - `Engine::move_by(id: ThingId, dx: f64, dy: f64)` (blocking, as pinned).
  - `Engine::jump(id, x, y)` (place, then keep inside the edges).
  - `Engine::world_size() -> (f64, f64)`.
  - `touching_edge` uses the world's edges instead of the screen's (the same for a no-world program).
- Produces (moving.rs):
  - `pub struct Box2 { pub x: f64, pub y: f64, pub hw: f64, pub hh: f64 }`.
  - `pub fn sweep_axis(mover: Box2, delta: f64, axis: Axis, solids: &[Box2], world: (f64, f64)) -> f64`: the allowed delta. `pub enum Axis { X, Y }`.
- Produces (draw): `DrawItem::Ground { picture: PictureId, x: f64, y: f64, columns: u32, rows: u32 }`, where `(x, y)` is the view-pixel top-left corner of world tile 1, 1.
- Produces (vm): `Vm::set_global(slot: u32, v: Value)`.
- `Game::with_names` builds the world before the main task runs:
  - It calls `set_world`, makes one group per `GroupInfo`, adds each tile as a member, and sets the ground to `grass`.
  - It puts each group's value in its global. Until Task 3 that value is `Value::Text(name)`, and Task 3 replaces it.
  - A legend picture the game has no picture for (possible only in tests) is drawn as a white square.
- Solid look-up must not scan every thing on every move. Keep the solid things in a grid of tile cells, updated when a solid thing is made, moved or removed, and check only the cells the move passes through.

- [ ] **Step 1: Write the failing tests** in `tests/engine_world.rs`:
  - `map_tiles_become_things`: a 3 × 3 map has its things at their tile centres, in their groups, with `solid` from the legend.
  - `move_into_a_wall_stops_flush`: hero at 2, 2 with a solid at 4, 2; `move_by(+5, 0)` leaves x == 3.0.
  - `slides_along_a_wall`: `move_by(+1, +1)` next to a wall on the right moves only in y.
  - `long_move_stops_at_the_first_wall`: walls at x 5 and 9; `move hero right 10` from 2 ends at 4.0 (Review Focus 3).
  - `thing_inside_a_wall_can_walk_out`: `move hero to` onto a solid tree, then `move hero right 1` changes x by 1 (Review Focus 4).
  - `edges_are_solid`: in a 20 × 15 world, `move hero left 50` from 3 gives x == 1.0 for size 1, and x == 1.5 for size 2.
  - `jumps_land_exactly_inside_the_edges`: `x of hero = 30` gives 20.0, and `move hero to 3, 4` onto a solid gives exactly 3, 4.
  - `non_solid_things_pass_through`: hero moves over a coin.
  - `ground_is_drawn_first`: `Clear`, then `Ground { picture: grass, x: 0, y: 0, columns: W, rows: H }`, then solid things, then the rest.
  - `ground_line_changes_the_ground`: `ground dirt` gives `Ground { picture: dirt, .. }`. A no-world program has no `Ground` until `ground` runs.
- [ ] **Step 2: Write the failing test** `coin_collector_hero_stops_at_the_left_edge` in `tests/game_examples.rs`: hold left for 10 s of game time; the hero's x is 1.0 (Review Focus 1).
- [ ] **Step 3: Run** `cargo test -p monsoon --test engine_world --test game_examples`. Expected: FAIL.
- [ ] **Step 4: Implement**:
  - `move` uses `move_by`.
  - `move … to`, `x of =`, `y of =` and `at` use `jump`.
  - The VM runs `Op::Ground` through `ops`, using the step 2 picture lookup.
- [ ] **Step 5: Run** `cargo test -p monsoon`. Expected: all pass. The only existing goldens allowed to change are ones where a thing moved past an edge; list each one in the report with the reason.
- [ ] **Step 6: Commit**: `feat(games): worlds are built from the map; solid things and edges block movement; ground`

### Task 3: Groups in the language: `a`, `that`, `add … at` and pairs

**Files:**
- Modify: `src/value.rs`, `src/parser.rs`, `src/checker.rs`, `src/bytecode.rs`, `src/vm.rs`, `src/ops.rs`, `src/game.rs`, `src/errors.rs`
- Test: `tests/groups.rs` (new)

**Interfaces:**
- Consumes: Task 2's group API.
- Produces (values):
  - `Value::Group(Group)` with `Group { id: GroupId, name: Rc<str> }`.
  - `value::Thing` gains `label: Option<Rc<str>>`, the "as text" form for things from a group, set when made.
  - Group equals group by id.
- Produces (AST):
  - `ExprKind::That(String)`.
  - `StmtKind::AddToGroup { group: String, x: Expr, y: Expr }`.
  - Event subjects accept an optional `a`/`an` before a name: `when a slime touches hero`, `when hero touches a coin`, `when a coin is clicked`. `when a key` stays the letter A.
- Produces (bytecode):
  - `Op::That(u8)`: 0 is the trigger's first side, 1 the second. When both sides are the same group, `that` means side 0.
  - `Op::AddToGroup`.
  - `Trigger` slots may hold a group or a thing; this is resolved each frame.
- Produces (vm): `Vm::start_event(event: usize, that: [Option<ThingId>; 2]) -> TaskId`.
- Produces (ops), one rule for every shape command and property:
  - A group as the target of a command (`move`, `remove`, setting a property, `move … to`) means every member.
  - Reading a property of a group means its one member. Several members give `GROUP_MANY`, none give `GROUP_EMPTY`.

- [ ] **Step 1: Write the failing tests** in `tests/groups.rs`:
  - `touching_a_coin_removes_that_coin`: a map with the hero next to two coins. With `when hero touches a coin` / `remove that coin`, moving right removes only the first coin; moving right again removes the second.
  - `two_coins_touched_in_one_step_run_twice`: a hero overlapping two coins at once gives two runs, logged by printing `that coin`'s x.
  - `one_run_at_a_time_per_pair`: a block with `wait 1 second` touched twice by the same pair within 1 s runs once; another pair runs at the same time.
  - `group_commands_reach_every_member`: `move coin down 1` moves all 3 coins.
  - `group_property_rules`: `print x of hero` works; `print x of coin` with 3 coins gives `GROUP_MANY` with `n = 3`; after removing all coins, `GROUP_EMPTY`.
  - `add_puts_a_new_member_on_the_map`: `add coin at 7, 2` makes a coin at 7, 2 with the legend's picture, and it fires `touches` events.
  - `things_and_groups_as_text`: `print that coin` gives `a coin`; the single `@` hero prints `the hero`; `old_man` prints `the old man`; an `apple` prints `an apple`; `print coin` gives `the coin group`.
  - `that_outside_and_not_group_errors`, `add_group_only_error`, `group_set_error`: the exact compile messages.
  - `removed_member_message`: using `that coin` after `remove that coin` gives `"That coin has been removed from the game."`
  - `clicked_group_member`: `when a coin is clicked` with `print that coin` fires for the clicked one.
- [ ] **Step 2: Run** `cargo test -p monsoon --test groups`. Expected: FAIL.
- [ ] **Step 3: Implement**:
  - The driver keeps touch state and running runs per pair of `ThingId`s instead of per event.
  - The world-building code from Task 2 now stores `Value::Group` in each group's global.
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass.
- [ ] **Step 5: Commit**: `feat(games): legend groups as values, a and that in events, add … at, one run per pair`

### Task 4: Behaviours and speed

**Files:**
- Modify: `src/parser.rs`, `src/ast.rs`, `src/checker.rs`, `src/bytecode.rs`, `src/vm.rs`, `src/ops.rs`, `src/engine.rs`, `src/moving.rs`, `src/game.rs`, `src/errors.rs`
- Test: `tests/behaviours.rs` (new)

**Interfaces:**
- Consumes: `Engine::move_by`, groups, and `Game`'s held keys.
- Produces:
  - `StmtKind::Behave { thing: Expr, behaviour: BehaviourSyntax }`, with `BehaviourSyntax::{MovesWith(KeySet), Chases(Expr), Follows(Expr), Wanders, Stops}` and `KeySet::{Arrows, Wasd}`.
  - `Prop::Speed`.
  - `Op::Behave(u8)`, where the operand picks the behaviour and the stack holds the thing and target.
  - `engine::Behaviour::{MovesWith(KeySet), Chases(Target), Follows(Target), Wanders(WanderState)}` with `Target::{Thing(ThingId), Group(GroupId)}`. The engine reuses `ast::KeySet`, as it already reuses `ast::Key`.
  - Group defaults: `Engine::set_group_behaviour` and `set_group_speed`, applied by `add_member`.
  - `Engine::update(dt: f64, keys_down: &[Key], random: &mut dyn FnMut() -> f64)` runs every behaviour once, in the order things were made. `Game::frame` calls it once per frame at the pinned point.
  - `speed of X` can be read; on a group it follows the property rule.

- [ ] **Step 1: Write the failing tests** in `tests/behaviours.rs`. Each drives `Game` with `FrameInput { dt: 1.0/60.0, .. }` and asserts positions to within 1e-9.
  - `moves_with_arrow_keys_at_speed`: holding right for 60 frames moves 3.0 tiles; with `speed of hero = 2`, it moves 2.0.
  - `moves_with_wasd_keys`: `d` moves right and `w` moves up.
  - `diagonal_keeps_the_speed`: right+down for 60 frames moves `3/√2` on each axis.
  - `opposite_keys_cancel`.
  - `chases_goes_around_a_wall`: a slime with a wall between it and the hero reaches the hero within 10 s.
  - `fast_chaser_never_passes_through_a_wall`: speed 50 into a solid line; at no frame does the slime overlap a solid (Review Focus 3).
  - `follows_stays_a_tile_away`: after 5 s, the centre distance is ≤ 1.0 + 1e-9 and ≥ 0.9.
  - `wanders_with_fixed_random`: with random always 0.5, the walk/pause timings and direction match the pinned rule (direction `up`, walking 1.5 s, pausing 1.0 s).
  - `group_behaviour_reaches_later_members`: `slime chases hero`, then `add slime at …`; the new slime chases.
  - `stops_clears_it`, `nearest_member_is_the_target`, `removed_target_stands_still`.
  - `negative_speed_error`: `SPEED_NEGATIVE`. Also `moves_with_error`: `hero moves with mouse` gives `MOVES_WITH`.
  - `corner_help_slides_into_a_one_tile_gap`: a corridor opening one tile wide at row 5; the hero is at y = 5.3, holding right toward the opening's edge. Within 1 s the hero is inside the corridor with y == 5.0 (Review Focus 2).
- [ ] **Step 2: Run** `cargo test -p monsoon --test behaviours`. Expected: FAIL.
- [ ] **Step 3: Implement** behaviours in `moving.rs` as pure step functions. The engine owns the state and calls them. Animation (bob and facing) comes from `set_position` as before.
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass.
- [ ] **Step 5: Commit**: `feat(games): behaviours (moves with keys, chases, follows, wanders, stops) and speed`

### Task 5: The camera and things on the screen

**Files:**
- Modify: `src/parser.rs`, `src/ast.rs`, `src/checker.rs`, `src/bytecode.rs`, `src/vm.rs`, `src/ops.rs`, `src/engine.rs`, `src/errors.rs`
- Test: `tests/camera.rs` (new)

**Interfaces:**
- Produces:
  - `StmtKind::CameraFollows(Expr)` and `Op::CameraFollows`.
  - `on_screen: bool` on `ExprKind::Shape` and `ExprKind::Picture`.
  - `Engine::set_camera(target: Option<Target>)`.
  - `Engine::camera() -> (f64, f64)`: the camera offset in tiles, `(0, 0)` when showing the top-left. A world thing's draw position is `((x − 0.5 − cx) × 32, (y − 0.5 − cy) × 32)`, which is step 1's formula when the offset is 0.
  - `draw_list` and `hit` use the camera. `touching_edge` uses the world's edges.
  - A camera target group with several members gives `GROUP_MANY` when `camera follows` runs.

- [ ] **Step 1: Write the failing tests** in `tests/camera.rs`:
  - `camera_shows_top_left_by_default`.
  - `camera_follows_and_stops_at_edges`: in a 60 × 40 world, a hero at 30, 20 is drawn with its centre at view pixel 320, 240 (camera 19.5, 12). A hero at 2, 2 gives camera 0, 0. A hero at 59, 39 gives camera 40, 25, so the view's right and bottom edges are the world's.
  - `small_world_does_not_scroll`: a 10 × 5 world with camera follow never scrolls.
  - `on_screen_text_stays_put`: as the camera scrolls, its draw position doesn't change, and it is drawn after the world things.
  - `on_screen_things_never_touch_world_things`.
  - `clicks_use_the_camera`: a click at a view pixel hits the world thing under it after scrolling, and an on-screen thing first.
  - `draw_list_has_only_visible_things`: a 200 × 200 world of trees gives at most `(20 + 2 + 1) × (15 + 2 + 1)` picture items (Review Focus 5).
  - `camera_shape_error` and `on_screen_error`: the exact messages.
- [ ] **Step 2: Run** `cargo test -p monsoon --test camera`. Expected: FAIL.
- [ ] **Step 3: Implement.** The ground's `x, y` in the draw list move with the camera.
- [ ] **Step 4: Run** `cargo test -p monsoon`. Expected: all pass.
- [ ] **Step 5: Commit**: `feat(games): camera follows, things on screen, drawing only what the view shows`

### Task 6: Examples, stress test, fuzzing, CI and README

**Files:**
- Create: `examples/games/walk-around.mon`, `examples/games/maze.mon`, `examples/games/slime-forest.mon`, `crates/monsoon/tests/stress.rs`
- Modify: `examples/games/bouncing-ball.mon`, `tests/game_examples.rs`, `tests/no_panic.rs`, `.github/workflows/test.yml`, `README.md`

- [ ] **Step 1: Write the examples:**
  - **`walk-around.mon`** (the spec's short knight): a comment line, `ground grass`, `hero = picture knight`, `hero moves with arrow keys`. There is no world, so the screen is the world and its edges stop the knight.
  - **`maze.mon`** (about 25 lines): a 20 × 15 wall map with one path. `@ is hero, picture knight`, `g is chest`, `hero moves with arrow keys`, and `when hero touches a chest` → `print "You found the treasure!"` / `stop`.
  - **`slime-forest.mon`**: the spec 6.12 example cut to step 3. It keeps one `world` (the village map made 40 columns wide, so the camera scrolls), trees, coins, slimes chasing, `camera follows hero` and the score label `on screen`. `when hero touches a slime` → `print "The slime got you! You collected " + score + " coins"` / `stop`. There are no areas, `say` or `choose`.
  - **`bouncing-ball.mon`**: change `is more than 20` / `is less than 1` / `more than 15` to `is at least 20` / `is at most 1` / `is at least 15`, because the ball now stops at the edge. Keep everything else.
- [ ] **Step 2: Write the failing tests:**
  - In `game_examples.rs`, one golden per new example, driven headless for a few seconds with scripted keys, with the event log pinned in the existing style. Maze: a scripted key path reaches the chest. Slime forest: collects a coin, then is caught.
  - Update the bouncing-ball golden; it must still bounce off all four sides within 20 s.
  - In `no_panic.rs`, random game programs also draw from small maps (random rows from `"T.c@~ "`, with legend lines including some broken ones), `a`/`that`, `add coin at`, the five behaviours, `speed of`, `camera follows` and `on screen`. Run 120 frames with random keys; nothing may panic (compile errors are fine).
- [ ] **Step 3: Write `tests/stress.rs`**: `#[ignore] two_hundred_chasers_in_a_big_world`. It builds a 200 × 200 world with a border wall and 400 interior wall tiles, 200 slimes chasing the hero who `moves with arrow keys`, and the camera following. It runs 600 frames of 1/60 s with right held, building the draw list each frame. Assert wall time under 3.0 s. Run it as `cargo test --release -p monsoon --test stress -- --ignored`.
- [ ] **Step 4: Run** `cargo test --workspace`, the stress command, and `cargo build --release -p monsoon`. Expected: all pass; size under 15 MB; zero warnings.
- [ ] **Step 5: CI and README.**
  - In `test.yml`, add a step after the tests on all three systems: `cargo test --release --locked -p monsoon --test stress -- --ignored`. Keep the `ldd` allow-list unchanged.
  - In the README under "Make a game", add a short map example (5 rows, 2 legend lines, `hero moves with arrow keys`, `camera follows hero`), still saying games arrive in 0.2.0.
- [ ] **Step 6: Commit**: `feat(games): maze, walk-around and slime forest examples; world fuzzing; stress test in CI`
- [ ] **Step 7: Push** (only after Sambit grants pushing `games-3`) and check that CI passes on all three systems, including the stress step and the unchanged `ldd` check.
