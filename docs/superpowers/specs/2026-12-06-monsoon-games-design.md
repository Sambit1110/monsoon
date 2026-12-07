# Monsoon games: design

Status: approved by Sambit on 2026-12-06.

Builds on:
- `2026-12-05-monsoon-language-design.md` (the language; its section 5.9 sketched games),
- `2026-12-05-monsoon-vm-design.md` (the Rust compiler and VM shipped as 0.1.0).

Where this document and section 5.9 of the language design disagree, this document wins.

Legend: **(owner)** Sambit said it. **(agreed)** proposed during the design talk and
accepted by Sambit. **(call)** decided while writing this document; Sambit can overturn it.

## 1. Intent and why

Monsoon keeps everything it already does (numbers and maths, text, lists, decisions,
loops, `to` blocks), but its main purpose becomes **making games**. **(owner)**

Why: there is no game-making language with truly simple syntax. **(owner)** Scratch is
simple but uses dragged blocks, not typed code. Pygame Zero, PICO-8 (Lua), GameMaker and
Godot are typed, but borrow real programming syntax full of symbols to memorise. Monsoon's
place is **typed code that reads like plain English, with friendly errors and nothing to
set up**.

The long-term dream is open-world games, one day. **(owner)** For now: 2D games. **(owner)**

The first target is a **small 2D open world seen from above** (like early Zelda or
Pokémon): walk a character around a world bigger than the screen, the view follows you,
bump into walls, pick things up, talk to characters, travel between areas. **(agreed)**
Everything built for it (worlds, camera, collisions, pictures) carries forward to bigger
games instead of being thrown away. Simpler games (catch the star, bouncing ball) must
still be easy.

### What success looks like

- A first-timer gets a knight walking around a drawn world with the arrow keys in under
  10 lines, using only built-in art, with nothing to download.
- A student can build a tiny RPG: a village and a cave joined by a door, an old man who
  talks and offers a choice, coins to collect, a slime that chases you. The example in
  section 6.12 is about 40 lines.
- Every line still reads out loud. Error messages still teach.

## 2. Goals, non-goals, anti-goals

**Goals (games version 1)**
- A game window opened by `monsoon run game.mon`. **(owner: "the game appears on own window")**
- Built-in art and sounds, plus the student's own picture and sound files. **(owner)**
- Worlds drawn as text maps, plus placing things in code. **(owner)**
- Solid things, one-line behaviours, a camera that follows, groups (`a coin` / `that coin`).
  **(agreed)**
- Talking to characters (`say`, `choose`) and several areas joined by doors. **(owner)**
- The simple-screen game words from section 5.9 (shapes, keys, `every`, `forever`).
  **(call)**

**Non-goals (games version 1)**
- The browser. The engine is built so that the browser version (playground, share links
  that play on phones) is mostly a recompile, but it is a later project. **(agreed: way 1)**
- 3D, side-view platformers with gravity and jumping, multiplayer, saving progress to disk,
  a map editor, gamepads, touch controls. **(call; jumping and side view were offered and
  not chosen)**

**Anti-goals (failure even if it works)**
- A student needing to understand frames, game loops, delta time, sprite sheets or
  collision maths to make a game move.
- A game that needs extra downloads or setup beyond the one-line install.
- Syntax that only reads well to programmers.

## 3. Constraints

Carried over from the VM work (all still binding):
- English only: words, examples, docs and messages. Names use English letters, digits
  and `_`. Text inside quotes is never restricted.
- A student never sees a Rust panic, a backtrace or a raw operating-system error,
  including from the window, graphics, sound or image libraries.
- The compiler and VM core never touch files, the terminal, the clock, the window or the
  speakers; only host code does (`terminal.rs`, `cli.rs`, `main.rs`, and the new window
  host).
- One file installed by the one-line installer, on Windows (x64), macOS (Apple silicon and
  Intel) and Linux (x64). The built-in art and sounds live inside the `monsoon` binary.
- Tests run on all three systems on every push.
- Commits are authored by Sambit1110 only, with no co-author lines or Claude attribution.
- Anything on `main`, and every release or tag, needs Sambit's go-ahead.

Changed by this design:
- **Dependencies.** Until now Monsoon depended on one crate (`unicode-segmentation`).
  Games need a window, drawing, sound and picture decoding. Allowed: one engine library
  that runs on Windows, macOS, Linux **and** WebAssembly (macroquad is the example in mind),
  plus whatever small crates are needed for picture and sound decoding. Each added crate
  is named and justified in the plan. **(call)**
- **Binary size.** The download grows from about 1 MB. Budget: at most 15 MB per platform
  including the art pack. **(call)**
- **Art licence.** Built-in art and sounds must be CC0 (public domain) so students may use
  them in anything. Kenney's packs are the example in mind. A credits file ships in the
  repo. **(call)**

## 4. Approaches considered

| Way | What it is | Decision |
|---|---|---|
| 1. Own window first, browser second, one engine | `monsoon run` opens a window. The engine sits on a library that also builds for browsers, so the playground later is mostly a recompile. | **Chosen (owner).** Feels like a real game now, keeps the one-line install, grows toward the GPU and 3D. Costs: first big dependency, a few MB more, phone links wait. |
| 2. Browser only (the original plan) | `monsoon run` starts a local web server and opens a browser tab. | Rejected: a game stuck in a browser tab feels less real, needs a server and browser to run one game, and brings back JavaScript. |
| 3. Window only, browser rebuilt separately later | | Rejected: breaks the "friend opens a link on their phone" decision and means building the engine twice. |

## 5. Running a game

- `monsoon run file.mon` opens a window if the program has a `world` or `area`, makes a
  shape or picture, sets a `background`, or has a `when`, `every` or `forever` block.
  Otherwise it runs in the terminal as today. **(call)**
- `say`, `choose`, `play` and the behaviour words in a program that doesn't open a window
  are a teaching error, e.g. ``"`say` works in games. In a text program, use `print`."``
  This keeps today's friendly hint for people who type `say` meaning `print`. **(call)**
- The window title is the file name. The view is 20 × 15 tiles of 32 × 32 pixels
  (640 × 480), scaled up by whole numbers to fit the screen, with pixels kept crisp. The
  window can be resized; the picture keeps its shape with bars at the sides. **(call)**
- Esc or closing the window ends the program at once. **(call)**
- `monsoon check` and `monsoon bytecode` work on game programs exactly as on text programs.
- Compile errors appear in the terminal as today, and no window opens.
- A runtime error in a game freezes the game and shows the same message (and `Try:` line)
  in a box on the screen, and also in the terminal. **(call)**
- `print` in a game shows the text at the bottom of the screen for 3 seconds (latest 3
  lines), and also in the terminal. **(call)**
- `ask` cannot be used in a game (a teaching error says to use `choose`). **(call)**
- `stop` freezes the game and shows "The game has ended. Press Esc to close." **(call)**

## 6. The language additions

All syntax below is **(agreed)** in shape. Exact spellings marked **(call)** are open to
change.

### 6.1 Positions and sizes **(call)**

- Positions are written `column, row` in tiles, counted from the top-left of the world,
  starting at 1, the same way you read the text map. `chest at 12, 4` is column 12, row 4.
  Fractions are allowed (`at 3.5, 2`).
- Sizes are in tiles; the default size is 1.
- In a game with no world, the screen itself is a 20 × 15 world.
- This replaces section 5.9's 400 × 400 screen with `y` going up. One system everywhere is
  simpler than two.

### 6.2 The world as a text map

```text
world
    TTTTTTTTTTTTTTTT
    T......c.......T
    T..@.....~~~~..T
    TTTTTTTTTTTTTTTT

T is tree, solid
~ is water, solid
c is coin
@ is hero
```

- `world` starts a map. Each following indented line is one row; each character is one
  tile. `.` and space are empty ground. **(call)**
- A **legend line** `X is NAME` (any single non-letter-digit character or letter) says what
  the character means. `, solid` makes it block movement. More options can follow:
  `@ is hero, picture knight`. **(call)**
- If `NAME` is a built-in picture name, that picture is used; otherwise the legend must
  give `picture …`. **(call)**
- Every character used in a map needs a legend line, except `.`, space and digits (doors).
  A missing one is a compile error that names the character and its row. **(call)**
- Rows may have different lengths; the world is as wide as the longest row. **(call)**
- The ground under everything is plain grass by default; `ground sand` (or another
  built-in ground) changes it. **(call)**

### 6.3 Things and groups

- Every thing made from a legend line belongs to the group named by `NAME`. `hero` is the
  only `@`; `coin` is every `c`.
- Placing in code: `chest = picture chest at 12, 4`, `key = picture "key.png" at 3, 3`,
  `ball = circle red at 5, 5` (section 5.9's shapes still work). Adding things to an
  existing group: `add coin at 7, 2`. **(call)**
- A group name in a command means every thing in it (`coin wanders` makes all coins
  wander). In an event, `a coin` means any one of them, and `that coin` inside the block
  means the one that took part. **(agreed)**
- `remove that coin` removes one thing from the world; `remove x from scores` still removes
  from a list (the `from` tells them apart). **(call)**
- Properties, as in 5.9: `x of hero`, `y of hero`, `size of hero`, `picture of hero`,
  `text of label` can be read and set. **(call)**

**What things and groups are, as values. (call)**
- A **thing** is a new kind of value, like a list: it can be put in a name, a list or a
  `to` block's input, compared with `is` (same thing or not) and printed (it shows as
  `a coin`, `the hero`). Removing a thing doesn't delete the value; using a removed thing
  is a teaching error ("That coin has been removed from the game.").
- A **group** is also a value. Each legend name (`coin`, `hero`) is a program-wide name
  holding its group, made before the first line runs. Legend names can't be set to
  something else (a teaching error says so).
- `chest = picture chest at 12, 4` makes one thing and puts it in an ordinary name, which
  can later hold anything. `add … at …` only works on legend groups.
- On a group, a property means its one member when it has exactly one (`x of hero`), and
  is a teaching error otherwise ("coin has 5 things in it. Inside a `when` block, use
  `that coin`.").
- Event subjects (`when hero touches a coin`) must be legend groups or names that hold a
  thing; they are looked up each frame, so `when ball touches player` follows whatever
  `ball` holds now.

### 6.4 Pictures **(owner: built-in pack plus own files)**

- Built-in pictures are used by name: `picture knight`, `T is tree`. The pack covers what a
  small top-down RPG needs: a few heroes, villagers, monsters, trees, rocks, water, walls,
  floors, doors, chests, coins, keys, hearts, potions, signs. The exact list is the
  builder's, published in the docs with a picture of each. **(call)**
- Own files: `picture "hero.png"`, a path relative to the `.mon` file. PNG only in
  version 1. Any size; it is scaled to the thing's size. **(call)**
- Built-in characters animate by themselves: walking when they move, standing when they
  stop, facing the way they move. Own pictures don't animate in version 1. **(agreed /
  call for own files)**
- Most CC0 top-down packs have one still picture per character, not walking frames. So
  in version 1 the walk is done by the engine: a small bob while moving, and the picture
  flipped to face left or right. Real walking frames come later, when CC0 art with them
  is found or drawn, without any change to programs. **(call)**
- A missing, unreadable or broken picture file is an error before the window opens:
  "Can't find the picture hero.png next to game.mon." **(call)**

### 6.5 Sound **(call, same pattern as pictures)**

- `play sound coin` (built-in) or `play sound "jump.wav"` (own file, WAV or OGG).
- `play music forest` loops music; `stop music` ends it.

### 6.6 Solid things and movement

- Solid things block movement: nothing moves into them, and things slide along them
  rather than sticking. **(agreed)**
- The edges of the world are solid. **(call)**
- `move hero left 1` moves one tile's distance at once (5.9's `move`); `move hero to 3, 4`
  jumps there. A move into something solid stops at its edge. **(call)**

### 6.7 Behaviours (one line each) **(agreed)**

```text
hero moves with arrow keys     # also: moves with wasd keys
camera follows hero
slime chases hero
old_man wanders
bat follows hero
speed of slime = 2             # tiles per second; default 3 for moving things
```

- A behaviour keeps going until changed (`slime stops`) or the thing is removed. **(call)**
- `chases` goes after the target, moving around solid things in a simple way (no perfect
  path finding needed). `follows` stays a tile behind. `wanders` walks in random
  directions, pausing now and then. **(call)**
- Behaviours run inside the engine, not as Monsoon instructions, so dozens of moving
  things stay smooth. **(call)**

### 6.8 The camera **(agreed)**

- `camera follows hero` keeps the hero in the middle, stopping at the world's edges so the
  view never shows outside the world. Without it, the camera shows the top-left of the
  world. **(call)**

### 6.9 Events

```text
when hero touches a coin         # once each time they start touching
when slime touches hero
when hero talks to old_man       # see 6.10
when space key                   # left, right, up, down, space, or a letter
when ball is clicked
every 2 seconds
forever                          # every frame
```

- `when … key`, `when … is clicked`, `every` and `forever` are kept from 5.9. **(call)**
- `touches edge` from 5.9 means touching the edge of the world. **(call)**
- `wait 1 second` inside an event pauses that event only; the rest of the game keeps
  going. **(call)**

**When events overlap. (call)**
- Each event block runs at most once at a time for each pair of things it is about. If
  it fires again while that run is still going (paused on `wait`, `say` or `choose`), the
  new firing is skipped, not queued.
- `when left key` fires when the key goes down, then about 8 times a second while it is
  held, so holding an arrow keeps a shape moving.
- `forever` starts once per frame; if last frame's run hasn't finished, no new one starts.
- While a speech box or choice is up, the whole game freezes: moving things, `every`
  timers and every other block, except the block that is speaking.

**Names in event blocks. (call)** Names in `when`, `every` and `forever` blocks are
shared with the whole program, unlike in `to` blocks. A beginner who writes
`has_key = yes` in one event expects every other event to see it. Two blocks running at
once share names too; that is accepted.

### 6.10 Talking **(owner)**

```text
when hero talks to old_man
    say "The cave to the east is dangerous."
    answer = choose "Give me a sword", "Bye"
    if answer is "Give me a sword"
        say "Take it. Be careful!"
        has_sword = yes
```

- `talks to` fires when the player stands next to the character, facing it, and presses
  space. **(agreed)**
- `say "…"` shows a speech box at the bottom of the screen with the speaker's name
  (`old man`, from the group name with `_` shown as a space). The game world freezes until
  the player presses space. **(agreed / call for the name)**
- `choose "A", "B", …` shows the choices as buttons (arrow keys and space, or the mouse)
  and gives back the chosen text. The world is frozen meanwhile. **(agreed)**

### 6.11 Areas **(owner)**

```text
area village
    TTTTTTTTTTTT
    T..@....o..1
    TTTTTTTTTTTT

area cave
    RRRRRRRRRRRR
    1....s....cR
    RRRRRRRRRRRR

R is rock, solid
o is old_man
```

- `area NAME` starts a named map; `world` is a program with one unnamed area. A program
  uses one or the other. **(call)**
- Legend lines are shared by all areas. **(call)**
- **Doors are digits:** walking onto a `1` takes the hero to the `1` in the other area,
  arriving on the tile beside it. Each digit must appear in exactly two areas; anything
  else is a compile error. **(agreed / call for the rule)**
- `go to cave` travels from code; the hero arrives where the `@` is in that area, or at
  its first door if it has no `@`. **(call)**
- The game starts in the first area written. **(call)**
- **Areas remember:** things removed or moved stay that way when you come back. Names
  (`score`, `has_sword`) keep their values everywhere. **(agreed)**
- Which thing is "the hero" that doors carry: the thing with `moves with … keys`.
  **(call)**
- `when hero enters cave` runs on arriving in an area. **(call)**

### 6.12 Example: a tiny RPG (ships in `examples/`)

```text
area village
    TTTTTTTTTTTTTTTTTTTT
    T....c.............T
    T.@......o.........1
    T.........c........T
    TTTTTTTTTTTTTTTTTTTT

area cave
    RRRRRRRRRRRRRRRRRRRR
    1.......s.........cR
    R....c.......s.....R
    RRRRRRRRRRRRRRRRRRRR

T is tree, solid
R is rock, solid
c is coin
s is slime
o is old_man
@ is hero, picture knight

score = 0
has_sword = no
hero moves with arrow keys
camera follows hero
slime chases hero
label = text "Coins: 0" on screen at 1, 1

when hero touches a coin
    remove that coin
    score = score + 1
    text of label = "Coins: " + score
    play sound coin

when hero talks to old_man
    say "The cave to the east is full of slimes."
    answer = choose "Give me a sword", "Bye"
    if answer is "Give me a sword"
        say "Take it. Be careful!"
        has_sword = yes

when hero touches a slime
    if has_sword
        remove that slime
        play sound hit
    else
        say "Ouch! The slime got you."
        print "You collected " + score + " coins"
        stop
```

`text "…" on screen at X, Y` fixes text to the screen instead of the world (a score that
doesn't scroll away). **(call)**

Other examples to ship: walk-around (the 5-line knight), catch the star (redone with this
system), bouncing ball, maze, and the text programs that exist today.

### 6.13 Words

New Monsoon words (reserved, with the existing friendly "this is a Monsoon word" error):
`world` `area` `solid` `picture` `ground` `sound` `music` `play` `camera` `moves`
`follows` `chases` `wanders` `stops` `speed` `say` `choose` `talks` `go` `enters` `that`
`on` `screen`. **(call)**

Not reserved: `a` and `an`. They only mean something right after `touches` or `talks to`,
so `a = 5` keeps working in maths programs. **(call)**

Not reserved either: `arrow`, `wasd` and `keys`. They only mean something right after
`moves with`, because `arrow` is a built-in picture and `keys` is a likely name for a
counter, so `arrow = 3` and `keys = 2` keep working. (Changed 2026-12-07 to match the
step 3 plan.)

Built-in picture, ground and sound names are **not** reserved; they are only looked up
where a picture or sound is expected. **(call)**

## 7. How it works inside

### 7.1 Pipeline

Same as today: tokenizer → parser → checker → bytecode compiler → VM. The parser reads a
`world`/`area` block's rows as raw text, not tokens. The checker validates maps, legends,
doors and built-in names, so a typo like `T is tre` is a compile error with a suggestion
("Did you mean `tree`?"). **(call)**

### 7.2 The engine **(call)**

A new engine module, pure Rust with no window, holds the game state: areas, things,
groups, positions, behaviours, collisions, the camera, the speech box, choices. It moves
time forward one frame at a time, given the keys pressed and the time passed. It never
reads the clock, keys or files itself, so tests can drive it with fake keys and a fake
clock and check positions and events exactly.

### 7.3 The VM

- Event blocks compile to their own chunks, like `to` blocks.
- The VM gains **tasks**: each running event block (and the top-level program) has its own
  stack and frames, so `wait` or `say` pausing one block doesn't pause the others. The
  10,000-frame limit applies per task. **(call)**
- Each frame the driver: gives the engine the time and keys → the engine reports events →
  the VM starts or resumes the matching tasks with an instruction budget → the engine
  draws. A block that never pauses (an endless `repeat`) uses up its budget and continues
  next frame, so the window never freezes. **(call)**
- The VM keeps talking to the outside only through host interfaces; the game host extends
  today's `Host` with the engine's commands. **(call)**

### 7.4 The window host

- One new host file (or small module) owns the window, drawing, sound, keyboard and mouse,
  using the engine library. It is the only game code that touches the outside world.
- Built-in art and sounds are embedded in the binary (`include_bytes!` or the library's
  equivalent).
- Every failure the libraries can raise (no display, no sound device, a broken file) is
  turned into a plain sentence. No sound device means the game runs silently. No display
  (for example over SSH) gives: "Monsoon couldn't open a game window on this computer."
  **(call)**

### 7.5 Testing

- Engine tests with fake keys and clock: movement, solid sliding, behaviours, camera
  limits, touching events firing once, doors, areas remembering, `say`/`choose` freezing.
- Compiler tests for every new error message, in the same style as today.
- Every shipped game example runs headless for a few seconds of fake time with scripted
  keys, with its event log pinned as a golden file.
- The no-panic test is extended with random game programs and random key presses.
- The CI on Windows, macOS and Linux builds the window host; Linux CI installs the system
  libraries it needs. A real window is opened only if the CI machine allows it.

## 8. Order of work **(call)**

1. Engine core and window host: a window, shapes, `move`, keys, `every`, `forever`,
   `touches`, the 5.9 words on the new coordinates. Tasks in the VM.
2. Pictures and sound: the built-in pack, own files, animations.
3. Worlds: text maps, legends, solid, groups, `a`/`that`, behaviours, the camera.
4. Talking and areas: `say`, `choose`, `area`, doors, `go to`, `enters`, remembering.
5. Examples, README and docs (with a picture of every built-in), then release 0.2.0
   (with Sambit's go-ahead).

Each step ends usable and tested. The browser version is a separate later project.

## 9. Settled with Sambit

- Game making is Monsoon's main focus; the maths and text basics stay. Long-term dream:
  open-world games. Now: 2D. **(owner)**
- First target: a small 2D open world seen from above. **(agreed)**
- Built-in art pack plus own files. **(owner)**
- Worlds drawn as text maps, plus placing in code. **(owner)**
- Solid things, one-line behaviours, camera follows, groups. **(agreed)**
- Talking to characters and several areas. **(owner)**
- Games open in their own window; the browser comes later from the same engine.
  **(owner + agreed)**

## 10. Left to the builder

- The engine library (macroquad is the example in mind) and any decoding crates, within
  section 3's rules.
- The exact art and sound list, picked from CC0 packs, and the names they are used by.
- Frame rate (60 per second suggested), animation speed, the speech box and choice button
  look, fonts (a free, embedded font).
- How `chases` gets around walls, within "simple, not perfect".
- Internal names, file layout and bytecode instructions for the new features.

## 11. Known risks

- **VM speed.** Many event blocks running every frame could be slow. Behaviours run in the
  engine to keep the common case fast; the plan should measure a stress example (200
  moving things) early.
- **Library fit.** The chosen engine library may not cover everything (sound formats,
  fonts, WebAssembly later). Check this in step 1, before building on it.
- **Linux.** A window needs the desktop's graphics and sound libraries. Nearly every Linux
  desktop has them, but some setups won't; the error must be a plain sentence.
- **Binary size.** The art pack must stay inside the 15 MB budget.
- **Word clashes.** Reserving common words (`speed`, `sound`, `area`) breaks programs that
  used them as names. Monsoon is young, so this is the cheapest moment.
