# Monsoon games, step 2: pictures and sound — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A game can show built-in pictures (`hero = picture knight at 3, 4`) and the student's own PNG files, built-in characters bob and turn as they move, and `play sound coin`, `play music "song.ogg"` and `stop music` make sound — with every file problem explained in a plain sentence before the window opens.

**Architecture:** A new pure module `assets.rs` holds the built-in pack (embedded in the binary), decodes and checks picture and sound bytes, and gives every picture and sound a number. The engine draws pictures by number and animates built-in characters; the game driver passes sound commands out in each frame, as it already passes the draw list. `main.rs` reads the student's files (relative to the `.mon` file) before the window opens; `window.rs` turns pictures into textures and plays sounds through a small sound crate vendored from quad-snd, changed so Linux loads its sound library at runtime and a missing sound device means silence.

**Tech Stack:** Rust 2024, the `monsoon` crate, macroquad 0.4 (default features still off), `image` 0.24 (PNG only), `audrey` 0.3 (WAV and OGG), and a new workspace crate `crates/monsoon-sound` vendored from quad-snd 0.2.8.

**Spec:** `docs/superpowers/specs/2026-12-06-monsoon-games-design.md` (approved 2026-12-06), section 8 step 2, sections 6.4, 6.5, 5 and 7.4. Step 1 (`docs/superpowers/plans/2026-12-06-monsoon-games-1-window-shapes-events.md`) is merged into `main`; this plan builds on what it made.

## Global Constraints

- Work on branch `games-2` (made from `main` at `f9de033`). Commits are authored by Sambit1110 only: no `Co-Authored-By` lines and no Claude attribution anywhere.
- Pushing `games-2` is not granted yet. Ask Sambit before the first push (the CI checks in Tasks 1 and 6 need one). `main`, tags and releases need Sambit's go-ahead every time. No `0.2.0-test.N` pre-releases without a grant.
- Rust stable, edition 2024. `monsoon` dependencies: `unicode-segmentation` and `macroquad = { version = "0.4", default-features = false }` (existing), plus exactly: `image = { version = "0.24", default-features = false, features = ["png"] }` (already in the tree through macroquad), `audrey = { version = "0.3", default-features = false, features = ["wav", "ogg_vorbis"] }` (decodes WAV and OGG; brings `hound`, `lewton`, `ogg` and `dasp` crates, the same ones quad-snd uses), and `monsoon-sound = { path = "../monsoon-sound" }`. `monsoon-sound` may use only `audrey` (same version), `libc` (Linux) and `winapi` (Windows), all already in the tree. No `[dev-dependencies]`. Every crate added is named in that task's commit message.
- macroquad's own `audio` feature stays off.
- English only: words, examples, docs, messages. No Hindi anywhere. Text inside quotes is never restricted.
- A student never sees a Rust panic, a backtrace or a raw operating-system error, including from `image`, `audrey` or the sound crate. (`main` already installs a silent panic hook; that is a last resort, not the plan.)
- The compiler, VM, `engine.rs`, `game.rs` and `assets.rs` never touch files, the terminal, the clock, the window, the speakers or input devices. Only `terminal.rs`, `cli.rs`, `main.rs`, `window.rs` and `monsoon-sound` do.
- The Linux binary must still start and run text programs on a machine with no X11, GL or **sound** libraries installed: the CI `ldd` allow-list (`linux-vdso|libc|libm|libgcc_s|libpthread|libdl|ld-linux`) stays exactly as it is.
- Text programs and step 1 games behave exactly as before: every existing test and golden still passes unchanged, except where a task says which test changes and why.
- Release binary at most 15 MB on every platform.
- Built-in art and sound are CC0 only, from the five Kenney packs in `.superpowers/kenney/` (git-ignored; Sambit approved downloading them on 2026-12-06), plus pictures drawn in code for this project. `CREDITS.md` credits Kenney.

### Pinned values

| What | Value |
|---|---|
| Built-in picture art | 16 × 16 pixels, drawn into its tile box with nearest-neighbour scaling (crisp pixels) |
| Picture size and place | default size 1 (tiles), default place 10.5, 8; drawn to fit inside a `size × size` box centred on `x, y`, keeping its shape |
| Picture for touching and clicks | the full `size × size` box, like a square |
| Own picture files | PNG only (`.png`, any letter case), at most 2048 × 2048 pixels, at most 20 MB |
| Own sound files | WAV or OGG (`.wav`, `.ogg`, any letter case), at most 20 MB |
| File paths | relative to the folder of the `.mon` file; `/` works on every system |
| Moving (for animation) | the thing's `x` or `y` changed in the last 0.2 seconds of game time; being made is not moving |
| Bob | built-in characters only (the Animated column); while moving, drawn 2 view pixels higher whenever `floor(clock / 0.15)` is odd |
| Facing | built-in characters only; other pictures never bob or flip. Starts facing the way its art faces; after a move with `x` going down it faces left, after `x` going up it faces right; moves that only change `y` keep the facing |
| Sounds per frame | at most 8 `play sound` commands go out per frame; the same sound at most once per frame; extra ones are dropped. Of `play music` / `stop music` in one frame, only the last one counts. |
| Music | loops until `stop music`, another `play music`, `stop`, a runtime error, or the window closing |
| A picture as text | `a picture` |

### Built-in pictures

`K-D` = `Tiny Dungeon/Tiles/tile_NNNN.png`, `K-T` = `Tiny Town/Tiles/tile_NNNN.png`, `code` = drawn in `assets.rs` as a 16-row text grid. Tile numbers are what the planner read off the tile sheets; Task 2 checks each one by looking at it.

| Name | Art | Animated |
|---|---|---|
| knight | K-D 0096 (knight in a helmet) | yes |
| soldier | K-D 0097 (knight with a visor) | yes |
| wizard | K-D 0084 (purple wizard) | yes |
| villager | K-D 0085 (brown-haired man) | yes |
| old_man | K-D 0086 (bald man with a beard) | yes |
| dwarf | K-D 0087 (horned helmet) | yes |
| princess | K-D 0099 (long-haired woman) | yes |
| old_woman | K-D 0100 (grey-haired woman) | yes |
| slime | K-D 0108 (green blob) | yes |
| cyclops | K-D 0109 | yes |
| crab | K-D 0110 (red crab) | yes |
| bat | K-D 0120 | yes |
| ghost | K-D 0121 | yes |
| spider | K-D 0122 | yes |
| rat | K-D 0123 | yes |
| chest | K-D 0089 (closed chest) | no |
| open_chest | K-D 0091 | no |
| potion | K-D 0115 (red) | no |
| blue_potion | K-D 0116 | no |
| green_potion | K-D 0114 | no |
| sword | K-D 0104 | no |
| axe | K-D 0118 | no |
| hammer | K-D 0117 | no |
| shield | K-D 0102 | no |
| wall | a grey stone-brick wall tile from K-D | no |
| floor | a plain dungeon floor tile from K-D | no |
| door | a closed wooden door tile from K-D | no |
| grave | K-D 0065 (tombstone) | no |
| grass | K-T 0000 | no |
| flowers | K-T 0002 (grass with a flower) | no |
| tree | K-T 0004 (round green tree) | no |
| pine | K-T 0016 | no |
| autumn_tree | K-T 0003 (orange tree) | no |
| bush | K-T 0005 | no |
| mushroom | K-T 0029 | no |
| dirt | a plain dirt tile from K-T | no |
| path | K-T 0043 (stone path on grass) | no |
| sign | K-T 0083 | no |
| coin | K-T 0093 | no |
| key | K-T 0117 | no |
| bow | K-T 0118 | no |
| arrow | K-T 0119 | no |
| bomb | K-T 0105 | no |
| bucket | K-T 0130 | no |
| beehive | K-T 0094 | no |
| water | code (blue with lighter wave lines, matching the packs' outline style) | no |
| heart | code (red heart with a dark outline) | no |
| rock | a single grey boulder tile from K-D or K-T if one exists; otherwise code | no |

### Built-in sounds

| Name | File |
|---|---|
| coin | RPG Audio `handleCoins.ogg` |
| hit | Impact Sounds `impactPunch_medium_000.ogg` |
| door | RPG Audio `doorOpen_1.ogg` |
| step | Impact Sounds `footstep_grass_000.ogg` |
| chop | RPG Audio `chop.ogg` |
| slash | RPG Audio `knifeSlice.ogg` |
| bell | Impact Sounds `impactBell_heavy_000.ogg` |
| glass | Impact Sounds `impactGlass_medium_000.ogg` |
| metal | Impact Sounds `impactMetal_medium_000.ogg` |
| click | Interface Sounds `click_001.ogg` |
| select | Interface Sounds `select_001.ogg` |
| confirm | Interface Sounds `confirmation_001.ogg` |
| error | Interface Sounds `error_001.ogg` |
| drop | Interface Sounds `drop_001.ogg` |

There is no built-in music in this step (Kenney has no looping music; Sambit will approve a source later).

### Pinned messages

Compile errors (no `Try:` line):

| Name | Text |
|---|---|
| `PICTURE_UNKNOWN` | ``"Monsoon has no built-in picture called `{word}`. Did you mean `{suggestion}`?"`` when `suggest::closest_word` finds one, else ``"Monsoon has no built-in picture called `{word}`. To use your own picture, write its file name in quotes, like `picture \"{word}.png\"`."`` |
| `SOUND_UNKNOWN` | ``"Monsoon has no built-in sound called `{word}`. Did you mean `{suggestion}`?"`` / ``"Monsoon has no built-in sound called `{word}`. To use your own sound, write its file name in quotes, like `play sound \"{word}.wav\"`."`` |
| `MUSIC_NONE` | ``"Monsoon doesn't have built-in music yet. Use your own music file, like `play music \"song.ogg\"`."`` |
| `PICTURE_TYPE` | ``"Monsoon can only use PNG pictures. Save {file} as a .png file and use that."`` |
| `SOUND_TYPE` | ``"Monsoon can only play WAV and OGG sounds. Save {file} as a .wav or .ogg file and use that."`` |
| `PICTURE_WHAT` | ``"`picture` needs a picture name or a file name in quotes, like `picture knight` or `picture \"hero.png\"`."`` |
| `PICTURE_COLOUR` | ``"A picture keeps its own colours, so it can't be `{word}`. For a coloured shape, use `circle {word}` or `square {word}`."`` |
| `PLAY_WHAT` | ``"A `play` line looks like `play sound coin` or `play music \"song.ogg\"`."`` |
| `GAMES_ONLY` | ``"`{word}` works in games. To make a game, add a picture or a shape, like `hero = picture knight`."`` — `{word}` is `play` or `stop music` |

Before the window opens (shown like a compile error, with the line that names the file; exit 1, no window):

| Name | Text |
|---|---|
| `FILE_MISSING` | ``"Can't find the {kind} {file} next to {mon}."`` — `{kind}` is `picture` or `sound`; `{file}` as written in the quotes; `{mon}` is the `.mon` file's name |
| `FILE_BROKEN` | ``"Monsoon couldn't read {file}. Check that it really is a {format} file."`` — `{format}` is `PNG` or `WAV or OGG` |
| `PICTURE_TOO_BIG` | ``"{file} is {w} × {h} pixels. Pictures can be at most 2048 × 2048."`` |
| `FILE_TOO_BIG` | ``"{file} is too big. Picture and sound files can be at most 20 MB."`` |

Runtime errors:

| Name | Text |
|---|---|
| `PICTURE_ONLY` | ``"Only a picture has `picture of`, like `chest = picture chest`."`` |
| `NO_COLOUR` | ``"A picture keeps its own colours, so it has no `colour of`."`` |
| `PICTURE_RUNTIME` | ``"Monsoon doesn't know the picture \"{shown}\". Use a built-in picture like \"knight\", or a picture file your program names in quotes, like `picture \"hero.png\"`."`` |
| `NOT_A_SHAPE` (existing) | gains `picture of` in its `{word}` list |
| `NEEDS_TEXT` | ``"`picture of` needs a picture name in quotes, like `picture of hero = \"slime\"`."`` |
| `REMOVED` (existing) | `{shape}` can now be `picture` |

## Review Focus

1. **A Linux computer with no sound library or no sound device** (a server, a minimal install, CI): `monsoon` still starts, text programs run, and games run silently. Pinned by the unchanged CI `ldd` check and `a_missing_sound_library_means_silence` (Task 1).
2. **Own files that are broken, empty, renamed or huge** (a `.txt` renamed `.png`, a 0-byte file, a 10000 × 10000 PNG, an `.mp3`): a plain sentence before the window opens, never a panic or a frozen window. Pinned by `bad_picture_bytes_are_refused`, `bad_sound_bytes_are_refused` (Task 2) and `file_problems_stop_before_the_window` (Task 5).
3. **Paths written the way students write them** (`"art/Hero.PNG"`, `"../hero.png"`, a folder with spaces, running `monsoon run games/x.mon` from another folder): found relative to the `.mon` file, extension case ignored. Pinned by `files_are_found_next_to_the_mon_file` (Task 5).
4. **A sound played every frame** (`forever` with `play sound coin`): the frame output never holds more than 8 sounds and never the same sound twice, so nothing piles up. Pinned by `sounds_are_capped_per_frame` (Task 4).
5. **`picture of` and `colour of` used on the wrong thing** (`picture of ball` on a circle, `colour of hero` on a picture, `picture of hero = 5`, `picture of hero = "nope.png"`): a teaching error, never a crash. Pinned by `picture_properties_on_the_wrong_thing_teach` (Task 4).

## Files

| File | Responsibility |
|---|---|
| `crates/monsoon-sound/` (new) | Vendored quad-snd 0.2.8: mixer plus CoreAudio, WASAPI and ALSA output; ALSA loaded at runtime; no device means silence. Keeps quad-snd's licence files and a `NOTICE.md` saying what changed. |
| `crates/monsoon/assets/pictures/*.png`, `crates/monsoon/assets/sounds/*.ogg` (new) | The built-in pack, one file per built-in name. |
| `crates/monsoon/src/assets.rs` (new) | Built-in tables, embedding, decoding and checking bytes, numbering pictures and sounds. Pure. |
| `CREDITS.md` (new) | Credits Kenney and lists which pack each built-in came from. |
| `crates/monsoon/src/{tokens,ast,parser,checker,bytecode,compile,ops,engine,game,errors,main,window,lib}.rs` | Extended as each task says. |
| `crates/monsoon/tests/{assets,pictures}.rs` (new) | Tests for the new parts. |
| `editors/vscode/syntaxes/monsoon.tmLanguage.json` | The four new words (kept in step by `tests/editor_words.rs`). |
| `examples/games/coin-collector.mon` (new) | A game using pictures and sound. |
| `Cargo.toml` (workspace) | Adds `crates/monsoon-sound` to `members`. |

---

### Task 1: The sound crate

**Files:**
- Create: `crates/monsoon-sound/` (from `~/.cargo/registry/src/*/quad-snd-0.2.8`: `Cargo.toml`, `LICENSE*`, `src/{lib,mixer,error,alsa_snd,coreaudio_snd,wasapi_snd,dummy_snd}.rs`, `src/coreaudio/`), `crates/monsoon-sound/NOTICE.md`
- Modify: `Cargo.toml` (workspace members), `crates/monsoon/Cargo.toml`

**Interfaces:**
- Produces: `monsoon_sound::AudioContext` with `pub fn new() -> AudioContext` (never panics; silent when there is no output), `pub fn is_silent(&self) -> bool`, and on Linux `pub fn with_library(name: &str) -> AudioContext` (the library file to load; `new()` uses `"libasound.so.2"`). `monsoon_sound::Sound` with `pub fn load(ctx: &AudioContext, bytes: &[u8]) -> Sound` (bytes already checked by `assets.rs`; a decoding failure gives a silent sound, never a panic), `pub fn play(&self, ctx: &AudioContext, params: PlaySoundParams)`, `pub fn stop(&self, ctx: &AudioContext)`. `PlaySoundParams { pub looped: bool, pub volume: f32 }`. On a silent context every call does nothing.

- [ ] **Step 1: Copy quad-snd 0.2.8 into `crates/monsoon-sound`**, rename the package `monsoon-sound` (`publish = false`), drop the Android, web and OpenSL backends, and add it to the workspace and as a `monsoon` dependency. `cargo build` succeeds on macOS.

- [ ] **Step 2: Write the failing test** (`crates/monsoon-sound/src/lib.rs`, `#[cfg(test)]`, Linux only)

```rust
#[cfg(target_os = "linux")]
#[test]
fn a_missing_sound_library_means_silence() {
    let ctx = AudioContext::with_library("libmonsoon-no-such-library.so.9");
    assert!(ctx.is_silent());
    let sound = Sound::load(&ctx, &[]);
    sound.play(&ctx, PlaySoundParams { looped: true, volume: 1.0 });
    sound.stop(&ctx);
}
```

And on every system:

```rust
#[test]
fn broken_bytes_give_a_silent_sound() {
    let ctx = AudioContext::new();
    let sound = Sound::load(&ctx, b"not a sound at all");
    sound.play(&ctx, PlaySoundParams { looped: false, volume: 1.0 });
}
```

- [ ] **Step 3: Run them** — `cargo test -p monsoon-sound`. Expected: the second fails (quad-snd's `audrey::Reader::new(..).unwrap()` panics). The first can only run on Linux; it runs in CI.

- [ ] **Step 4: Make them pass.** Linux: replace `quad-alsa-sys` with a module that `dlopen`s the library (via `libc::dlopen` / `dlsym`) and fills a struct of function pointers for exactly the 22 `snd_pcm_*` functions `alsa_snd.rs` uses; if the library or any symbol is missing, or no PCM device opens (quad-snd's `panic!("Can't open PCM device.")`), the context is silent. Everywhere: every `panic!`, `unwrap()` and `expect()` in device setup and decoding becomes "silent" instead; the audio thread never panics. No `cargo:rustc-link-lib=asound` anywhere.

- [ ] **Step 5: Run** `cargo test --workspace` (expected: all pass) and `cargo build --release`. On macOS, `otool -L target/release/monsoon` shows only system frameworks and libraries.

- [ ] **Step 6: Commit** — `feat(sound): vendor quad-snd as monsoon-sound; ALSA loads at runtime, no device means silence` (message names the crates added: audrey, hound, lewton, ogg, dasp).

---

### Task 2: The built-in pack and `assets.rs`

**Files:**
- Create: `crates/monsoon/assets/pictures/*.png`, `crates/monsoon/assets/sounds/*.ogg`, `crates/monsoon/src/assets.rs`, `crates/monsoon/tests/assets.rs`, `CREDITS.md`
- Modify: `crates/monsoon/src/lib.rs`, `crates/monsoon/Cargo.toml` (`image`, `audrey`)

**Interfaces:**
- Produces (all in `monsoon::assets`):
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct PictureId(pub u16);` and `pub struct SoundId(pub u16);` (same derives).
  - `pub const BUILTIN_PICTURES: &[&str]` and `pub const BUILTIN_SOUNDS: &[&str]` — the names in the tables above, in that order.
  - `#[derive(Debug, Clone, PartialEq)] pub struct Rgba { pub width: u32, pub height: u32, pub pixels: Vec<u8> }` (row-major RGBA8).
  - `#[derive(Debug, Clone, PartialEq)] pub enum AssetError { Broken, TooBig { width: u32, height: u32 } }`.
  - `pub fn decode_picture(bytes: &[u8]) -> Result<Rgba, AssetError>` — PNG only; rejects more than 2048 pixels either way before decoding pixels; never panics (`std::panic::catch_unwind` around the decoder).
  - `pub fn check_sound(bytes: &[u8]) -> Result<(), AssetError>` — decodes every frame with `audrey`; never panics (same).
  - `#[derive(Debug, Clone, PartialEq)] pub struct AssetNames { pub pictures: Vec<(String, bool)>, pub sounds: Vec<String> }` — index = id; the `bool` is "animated". `impl AssetNames { pub fn builtin() -> AssetNames; pub fn picture(&self, name: &str) -> Option<PictureId>; pub fn sound(&self, name: &str) -> Option<SoundId>; pub fn picture_name(&self, id: PictureId) -> &str; }` — built-ins come first, in table order.
  - `pub struct Assets { pub names: AssetNames, pub pictures: Vec<Rgba>, pub sounds: Vec<Vec<u8>> }` with `pub fn builtin() -> Assets` (decodes the embedded pack), `pub fn add_picture_file(&mut self, file: &str, bytes: &[u8]) -> Result<PictureId, AssetError>` and `pub fn add_sound_file(&mut self, file: &str, bytes: &[u8]) -> Result<SoundId, AssetError>` (the name is `file` exactly as written; adding the same name twice returns the first id).

- [ ] **Step 1: Pick and check the art.** Unzip the packs from `.superpowers/kenney/` into a scratch folder (not the repo). Look at every tile named in the Built-in pictures table (Read shows PNGs) and confirm it is what the table says. Where a tile number is wrong, or the table says "a … tile from", choose the right tile and ledger it as a ruling. Note which way the character art faces (the Facing rule depends on it). Copy each to `assets/pictures/{name}.png`. Copy each sound to `assets/sounds/{name}.ogg`. Write `CREDITS.md` (Kenney, kenney.nl, CC0, the pack each file came from, and that `water`, `heart` and any drawn-in-code picture were made for Monsoon and are CC0 too).

- [ ] **Step 2: Write the failing tests** (`tests/assets.rs`)

```rust
use monsoon::assets::*;

#[test]
fn every_builtin_picture_is_sixteen_pixels_square() {
    let a = Assets::builtin();
    assert_eq!(a.pictures.len(), BUILTIN_PICTURES.len());
    for (i, p) in a.pictures.iter().enumerate() {
        assert_eq!((p.width, p.height), (16, 16), "{}", BUILTIN_PICTURES[i]);
    }
}
#[test]
fn the_names_the_design_needs_are_built_in() {
    let n = AssetNames::builtin();
    for name in ["knight", "old_man", "slime", "coin", "tree", "rock", "water", "chest", "key", "heart", "potion", "sign", "door", "wall", "bat", "ghost", "villager", "wizard", "princess", "sword", "grass"] {
        assert!(n.picture(name).is_some(), "{name}");
    }
    for name in ["coin", "hit"] {
        assert!(n.sound(name).is_some(), "{name}");
    }
}
#[test]
fn characters_animate_and_things_do_not() {
    let n = AssetNames::builtin();
    let animated = |name: &str| n.pictures[n.picture(name).unwrap().0 as usize].1;
    assert!(animated("knight") && animated("slime") && animated("bat"));
    assert!(!animated("coin") && !animated("tree") && !animated("chest"));
}
#[test]
fn every_builtin_sound_decodes() {
    let a = Assets::builtin();
    assert_eq!(a.sounds.len(), BUILTIN_SOUNDS.len());
    for (i, bytes) in a.sounds.iter().enumerate() {
        assert_eq!(check_sound(bytes), Ok(()), "{}", BUILTIN_SOUNDS[i]);
    }
}
#[test]
fn the_pack_files_match_the_tables() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut pictures: Vec<String> = std::fs::read_dir(dir.join("pictures")).unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    pictures.sort();
    let drawn = ["heart", "water"]; // add "rock" here if Task 2 drew it in code
    let mut want: Vec<String> = BUILTIN_PICTURES.iter().filter(|n| !drawn.contains(n)).map(|n| format!("{n}.png")).collect();
    want.sort();
    assert_eq!(pictures, want);
}
#[test]
fn bad_picture_bytes_are_refused() {
    assert_eq!(decode_picture(b""), Err(AssetError::Broken));
    assert_eq!(decode_picture(b"hello, I am a text file"), Err(AssetError::Broken));
    let mut png = Vec::new(); // a valid 10000 x 1 PNG header is enough to refuse by size
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x27\x10\x00\x00\x00\x01\x08\x06\x00\x00\x00");
    png.extend_from_slice(&[0, 0, 0, 0]);
    assert_eq!(decode_picture(&png), Err(AssetError::TooBig { width: 10000, height: 1 }));
}
#[test]
fn bad_sound_bytes_are_refused() {
    assert_eq!(check_sound(b""), Err(AssetError::Broken));
    assert_eq!(check_sound(b"ID3\x03\x00 this is an mp3, not a wav"), Err(AssetError::Broken));
}
#[test]
fn own_files_get_numbers_after_the_builtins() {
    let mut a = Assets::builtin();
    let png = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/pictures/coin.png")).unwrap();
    let id = a.add_picture_file("art/hero.png", &png).unwrap();
    assert_eq!(id.0 as usize, BUILTIN_PICTURES.len());
    assert_eq!(a.add_picture_file("art/hero.png", &png).unwrap(), id);
    assert_eq!(a.names.picture("art/hero.png"), Some(id));
    assert_eq!(a.names.pictures[id.0 as usize].1, false);
}
```

(The size-refusal PNG may need its CRC filled in if the decoder checks it before the size; adjust the bytes, not the assertion.)

- [ ] **Step 3: Run** — `cargo test -p monsoon --test assets`. Expected: FAIL (no `assets` module).

- [ ] **Step 4: Write `assets.rs`.** Embed with `include_bytes!` in one table per kind, in table order; `water`, `heart` (and `rock` if drawn) are 16-row text grids turned into `Rgba` at start-up. Read PNG dimensions from the decoder's header before reading pixels.

- [ ] **Step 5: Run** `cargo test --workspace`. Expected: all pass. `cargo build --release` stays under 15 MB.

- [ ] **Step 6: Commit** — `feat(games): built-in pictures and sounds from Kenney's CC0 packs, and assets.rs` (names `image` and `audrey`).

---

### Task 3: The words, parsing and checking

**Files:**
- Modify: `tokens.rs` (`GAME_WORDS` gains `picture`, `play`, `sound`, `music`), `editors/vscode/syntaxes/monsoon.tmLanguage.json` (same four words, same order), `ast.rs`, `parser.rs`, `checker.rs`, `errors.rs`
- Test: `crates/monsoon/tests/pictures.rs` (new), `crates/monsoon/tests/parser.rs`, `crates/monsoon/tests/messages.rs`

**Interfaces:**
- Consumes: `assets::{BUILTIN_PICTURES, BUILTIN_SOUNDS}`, `suggest::closest_word`.
- Produces:
  - `ast::AssetSource { BuiltIn(String), File(String) }` (derive `Debug, Clone, PartialEq`).
  - `ExprKind::Picture { source: AssetSource, size: Option<Box<Expr>>, at: Option<(Box<Expr>, Box<Expr>)> }`.
  - Statements: `StmtKind::PlaySound(AssetSource)` (same enum reused for sound sources), `StmtKind::PlayMusic(AssetSource)`, `StmtKind::StopMusic`.
  - `ast::Prop::Picture`.
  - `bytecode::Program` gains `pub files: Vec<FileUse>` with `#[derive(Debug, Clone, PartialEq)] pub struct FileUse { pub kind: FileKind, pub file: String, pub line: usize }` and `pub enum FileKind { Picture, Sound }` — every quoted file in `picture "…"`, `play sound "…"`, `play music "…"` and `picture of … = "…"` (a text literal ending in a picture extension), first use only, in source order. (Set by the checker, carried by the compiler.)

Syntax:
- `picture NAME` or `picture "FILE"`, then options in any order: `size N`, `at X, Y`. `NAME` is any single Name or Word token (so `picture key` works although `key` is a game word). A colour word as an option gives `PICTURE_COLOUR`; anything else after `picture` gives `PICTURE_WHAT`.
- `play sound NAME|"FILE"`, `play music NAME|"FILE"`, `stop music` (a statement; plain `stop` is unchanged). Any other `play` line gives `PLAY_WHAT`.
- `picture of THING` reads and sets, like `x of`.
- Checking: a built-in `NAME` not in the table gives `PICTURE_UNKNOWN` / `SOUND_UNKNOWN` (with `closest_word` against the table); any `play music NAME` gives `MUSIC_NONE`; a file whose extension (any case) isn't `.png` gives `PICTURE_TYPE`, isn't `.wav`/`.ogg` gives `SOUND_TYPE`. A `picture` makes the program a game; `play …` or `stop music` in a program that is not a game gives `GAMES_ONLY`.

- [ ] **Step 1: Write the failing tests** (`tests/pictures.rs`; plus each pinned message in `tests/messages.rs` in its existing style)

```rust
use monsoon::compile::compile;
use monsoon::bytecode::{FileKind, FileUse};

fn err(src: &str) -> String { compile(src).err().expect("should not compile").message }

#[test]
fn a_picture_makes_a_game() {
    assert!(compile("hero = picture knight at 3, 4").unwrap().is_game);
    assert!(compile("picture key at 3, 3").unwrap().is_game);
    assert!(compile("p = picture \"art/Hero.PNG\" size 2").unwrap().is_game);
}
#[test]
fn files_are_listed_once_in_order() {
    let p = compile("a = picture \"a.png\"\nplay sound \"b.ogg\"\nc = picture \"a.png\"\npicture of a = \"d.png\"").unwrap();
    assert_eq!(p.files, vec![
        FileUse { kind: FileKind::Picture, file: "a.png".into(), line: 1 },
        FileUse { kind: FileKind::Sound, file: "b.ogg".into(), line: 2 },
        FileUse { kind: FileKind::Picture, file: "d.png".into(), line: 4 },
    ]);
}
#[test]
fn unknown_builtins_suggest_a_name() {
    assert_eq!(err("hero = picture knigt"), "Monsoon has no built-in picture called `knigt`. Did you mean `knight`?");
    assert_eq!(err("b = circle red\nplay sound con"), "Monsoon has no built-in sound called `con`. Did you mean `coin`?");
    assert_eq!(err("hero = picture zebra"), "Monsoon has no built-in picture called `zebra`. To use your own picture, write its file name in quotes, like `picture \"zebra.png\"`.");
}
#[test]
fn wrong_file_types_are_caught_early() {
    assert_eq!(err("hero = picture \"hero.jpg\""), "Monsoon can only use PNG pictures. Save hero.jpg as a .png file and use that.");
    assert_eq!(err("b = circle red\nplay sound \"jump.mp3\""), "Monsoon can only play WAV and OGG sounds. Save jump.mp3 as a .wav or .ogg file and use that.");
}
#[test]
fn music_needs_a_file_for_now() {
    assert_eq!(err("b = circle red\nplay music forest"), "Monsoon doesn't have built-in music yet. Use your own music file, like `play music \"song.ogg\"`.");
}
#[test]
fn play_needs_a_game() {
    assert_eq!(err("print 1\nplay sound coin"), "`play` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.");
    assert_eq!(err("print 1\nstop music"), "`stop music` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.");
}
#[test]
fn pictures_have_no_colour_option() {
    assert_eq!(err("hero = picture knight red"), "A picture keeps its own colours, so it can't be `red`. For a coloured shape, use `circle red` or `square red`.");
}
#[test]
fn the_four_new_words_cannot_be_names() {
    for w in ["picture", "play", "sound", "music"] {
        assert!(compile(&format!("{w} = 5")).is_err(), "{w}");
    }
}
```

- [ ] **Step 2: Run** — `cargo test -p monsoon --test pictures`. Expected: FAIL.

- [ ] **Step 3: Implement** the words, AST, parser and checker as specified. Existing programs that used `picture`, `play`, `sound` or `music` as names now get the existing "this is a Monsoon word" error; check `examples/*.mon` and the tests for any that do and say so in the report.

- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass (including `editor_words`).

- [ ] **Step 5: Commit** — `feat(games): picture, play sound, play music and stop music: words, parsing and checking`.

---

### Task 4: Compiling, the VM, the engine and the game driver

**Files:**
- Modify: `bytecode.rs`, `compile.rs`, `ops.rs`, `vm.rs`, `engine.rs`, `game.rs`, `errors.rs`
- Test: `crates/monsoon/tests/pictures.rs`, `crates/monsoon/tests/engine.rs`

**Interfaces:**
- Consumes: Task 2's `AssetNames`, `PictureId`, `SoundId`; Task 3's AST and `Program.files`.
- Produces:
  - Ops: `MakePicture(u32)` (constant index of the name or file text; pops size, x, y like `MakeShape`), `PlaySound(u32)`, `PlayMusic(u32)`, `StopMusic`; `Prop::Picture` in `GetProp` / `SetProp`.
  - `engine::ShapeKind::Picture`; `Thing` gains `pub picture: Option<PictureId>`; `DrawItem::Picture { x: f64, y: f64, side: f64, picture: PictureId, flip: bool }` (view pixels; `y` already includes the bob; `side` is the box).
  - In `engine.rs`: `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SoundCmd { Play(SoundId), Music(SoundId), StopMusic }`.
  - `Engine::with_names(names: AssetNames) -> Engine` (`Engine::new()` = `with_names(AssetNames::builtin())`); `pub fn make_picture(&mut self, picture: PictureId, size: f64, x: f64, y: f64) -> ThingId`; `pub fn names(&self) -> &AssetNames`; `pub fn queue_sound(&mut self, cmd: SoundCmd)`; `pub fn take_sounds(&mut self) -> Vec<SoundCmd>` (applies the per-frame limits); `pub fn tick(&mut self, dt: f64)` (advances the animation clock and the "moving" timers).
  - `FrameOutput` gains `pub sounds: Vec<SoundCmd>`; `Game::with_names(program, names: AssetNames, random) -> Game` (`Game::new` = built-in names). The driver calls `engine.tick(step)` once per fixed step and puts `take_sounds()` in each frame's output. `stop` and a runtime error add `SoundCmd::StopMusic` to that frame.

- [ ] **Step 1: Write the failing tests** (in `tests/pictures.rs`)

```rust
use monsoon::{assets::*, ast::Key, bytecode::{FileKind, Program}, compile::compile, engine::*, game::*};

/// The built-in names plus the program's own files, as `main.rs` will build them.
fn names_for(p: &Program) -> AssetNames {
    let mut n = AssetNames::builtin();
    for f in &p.files {
        match f.kind {
            FileKind::Picture => n.pictures.push((f.file.clone(), false)),
            FileKind::Sound => n.sounds.push(f.file.clone()),
        }
    }
    n
}
/// Every frame's output for `frames` frames of 1/60 s, holding `keys` for the first `held` frames.
fn frames(src: &str, frames: usize, keys: &[Key], held: usize) -> Vec<FrameOutput> {
    let p = compile(src).unwrap();
    let mut g = Game::with_names(&p, names_for(&p), Box::new(|| 0.0));
    (0..frames).map(|i| {
        let keys_down = if i < held { keys.to_vec() } else { vec![] };
        g.frame(&FrameInput { dt: 1.0 / 60.0, keys_down, clicks: vec![] })
    }).collect()
}
fn picture_items(out: &FrameOutput) -> Vec<(f64, f64, bool)> {
    out.draw.iter().filter_map(|d| match d { DrawItem::Picture { x, y, flip, .. } => Some((*x, *y, *flip)), _ => None }).collect()
}

#[test]
fn a_picture_is_drawn_in_its_box() {
    // centre (80, 48), box 64; just made, so not moving: no bob, no flip
    let out = frames("hero = picture knight at 3, 2 size 2", 1, &[], 0).pop().unwrap();
    let knight = AssetNames::builtin().picture("knight").unwrap();
    assert!(out.draw.contains(&DrawItem::Picture { x: 80.0, y: 48.0, side: 64.0, picture: knight, flip: false }));
}
#[test]
fn a_moving_character_bobs_and_faces_left() {
    let src = "hero = picture knight at 10, 8\nwhen left key\n    move hero left 1";
    let outs = frames(src, 30, &[Key::Left], 30); // half a second holding left
    let ys: Vec<f64> = outs.iter().map(|o| picture_items(o)[0].1).collect();
    assert!(ys.contains(&238.0) && ys.contains(&240.0), "{ys:?}"); // row 8 is y 240; bob is 2 px up
    assert!(ys.iter().all(|y| *y == 238.0 || *y == 240.0));
    assert!(outs.iter().all(|o| picture_items(o)[0].2), "facing left after the first move");
}
#[test]
fn a_still_character_stops_bobbing_after_a_fifth_of_a_second() {
    let src = "hero = picture knight at 10, 8\nwhen left key\n    move hero left 1";
    let outs = frames(src, 60, &[Key::Left], 1); // one press, then nothing
    for o in &outs[14..] { // from 0.25 s on, more than 0.2 s after the only move
        assert_eq!(picture_items(o)[0].1, 240.0);
        assert!(picture_items(o)[0].2, "still facing left");
    }
}
#[test]
fn a_coin_never_bobs() {
    let outs = frames("c = picture coin at 10, 8\nforever\n    move c left 0.01", 40, &[], 0);
    assert!(outs.iter().all(|o| picture_items(o)[0].1 == 240.0 && !picture_items(o)[0].2));
}
#[test]
fn sounds_go_out_with_the_frame() {
    let src = "b = circle red\nplay sound coin\nplay music \"song.ogg\"";
    let p = compile(src).unwrap();
    let n = names_for(&p);
    let out = frames(src, 1, &[], 0).pop().unwrap();
    assert_eq!(out.sounds, vec![SoundCmd::Play(n.sound("coin").unwrap()), SoundCmd::Music(n.sound("song.ogg").unwrap())]);
}
#[test]
fn sounds_are_capped_per_frame() {
    // forever: play sound coin, play sound hit, … 12 different plays a frame, coin twice
    // -> each frame: at most 8, coin once
}
#[test]
fn stop_also_stops_the_music() { /* the frame where `stop` runs ends with SoundCmd::StopMusic */ }
#[test]
fn picture_of_reads_and_sets_the_picture() {
    // hero = picture knight; print picture of hero -> "knight"; picture of hero = "slime" -> draw uses slime
}
#[test]
fn picture_properties_on_the_wrong_thing_teach() {
    // picture of ball (a circle)            -> PICTURE_ONLY
    // colour of hero (a picture)            -> NO_COLOUR
    // picture of hero = 5                   -> NEEDS_TEXT
    // picture of hero = "nope" + ".png"     -> PICTURE_RUNTIME with shown "nope.png"
    // picture of 7                          -> NOT_A_SHAPE with word `picture of`, kind `a number`
}
#[test]
fn a_removed_picture_says_so() { /* remove hero; move hero left 1 -> "That picture has been removed from the game." */ }
#[test]
fn a_picture_prints_as_a_picture() { /* print picture knight -> "a picture" */ }
```

Fill each sketched test in with exact frames and assertions from the Pinned values (bob: 2 px when `floor(clock / 0.15)` is odd; moving window 0.2 s; caps 8 and once per sound). Add engine-level tests in `tests/engine.rs` for `make_picture`, `tick` and `take_sounds` with the same values.

- [ ] **Step 2: Run** — `cargo test -p monsoon --test pictures --test engine`. Expected: FAIL.

- [ ] **Step 3: Implement.** A picture's touching and clicking use its `size × size` box. Resolving a name at runtime: built-in name or a file in the names table, else `PICTURE_RUNTIME`. If Task 2 found the character art faces left, invert the facing rule and say so in the report.

- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass; step 1 tests unchanged except for adding `sounds: vec![]` where a test builds a `FrameOutput` by hand.

- [ ] **Step 5: Commit** — `feat(games): pictures in the engine, character animation, and sound commands in each frame`.

---

### Task 5: Loading files and the window

**Files:**
- Modify: `main.rs`, `window.rs`, `errors.rs`
- Test: `crates/monsoon/tests/cli.rs`, `crates/monsoon/tests/cli_process.rs`

**Interfaces:**
- Consumes: `Program.files`, `Assets`, `decode_picture`, `check_sound`, `Game::with_names`, `FrameOutput.sounds`, `monsoon_sound`.
- Produces: `ToWindow::Open { title: String, pictures: Vec<Rgba>, sounds: Vec<Vec<u8>> }` (index = id).

- [ ] **Step 1: Write the failing tests.** In `tests/cli.rs` (the in-process `main_with` style), with files written to a temp folder made under `std::env::temp_dir()`:

```rust
#[test]
fn file_problems_stop_before_the_window() {
    // game.mon: `hero = picture "hero.png"` with no hero.png -> stderr has
    // "Can't find the picture hero.png next to game.mon." with line 1, exit 1, no ToWindow::Open sent.
    // hero.png containing "not a png" -> "Monsoon couldn't read hero.png. Check that it really is a PNG file."
    // a 0-byte jump.wav with `play sound "jump.wav"` -> "... really is a WAV or OGG file."
    // a 21 MB file -> FILE_TOO_BIG.
}
#[test]
fn files_are_found_next_to_the_mon_file() {
    // folder "my games/art/Hero.PNG" (copy of assets/pictures/coin.png) and "my games/x.mon" with
    // `hero = picture "art/Hero.PNG"`; running `run <tmp>/my games/x.mon` from another current folder
    // sends ToWindow::Open with one more picture than the built-ins.
    // "../shared.png" next to the folder also works.
}
```

- [ ] **Step 2: Run** — `cargo test -p monsoon --test cli`. Expected: FAIL.

- [ ] **Step 3: Implement.** `main.rs`: after compiling a game, for each `FileUse` join the path to the `.mon` file's folder, check the size with `metadata` before reading, read, and add it to `Assets` (errors as pinned, formatted like compile errors with the line). Then send `Open` with the pictures and sounds, and run `Game::with_names`. `window.rs`: make one `Texture2D` per picture with `FilterMode::Nearest`; draw `DrawItem::Picture` fitted inside its box keeping the picture's shape, flipped when `flip`; create `monsoon_sound::AudioContext::new()` once, load each sound once, and act on each frame's `SoundCmd`s (music loops; a new `Music` stops the old one). Closing the window stops everything. `monsoon check` and `monsoon bytecode` do not read the files (design section 5: they work on games exactly as on text programs).

- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass. Then run `cargo run --release -- run examples/games/catch-the-star.mon` and a scratch game with `picture knight` and `play sound coin` on this Mac, and look at the window yourself (screenshots if the tools allow; otherwise ledger that the visual check is left for Sambit).

- [ ] **Step 5: Commit** — `feat(games): load picture and sound files next to the .mon file; draw pictures and play sound in the window`.

---

### Task 6: An example, the no-panic test, CI and README

**Files:**
- Create: `examples/games/coin-collector.mon`
- Modify: `crates/monsoon/tests/game_examples.rs`, `crates/monsoon/tests/no_panic.rs`, `.github/workflows/test.yml`, `README.md`

**Interfaces:**
- Consumes: everything above.

- [ ] **Step 1: Write the example** (about 20 lines; built-in art and sound only). The knight can walk off the screen: solid world edges are design section 6.6, which step 3 builds; this example stays short rather than adding edge guards that step 3 makes unnecessary.

```text
score = 0
background green
hero = picture knight at 10.5, 8
coin = picture coin at random 2 to 19, random 2 to 14
label = text "Coins: 0" at 3, 1

when left key
    move hero left 1
when right key
    move hero right 1
when up key
    move hero up 1
when down key
    move hero down 1

when hero touches coin
    play sound coin
    score = score + 1
    text of label = "Coins: " + score
    move coin to random 2 to 19, random 2 to 14
```

- [ ] **Step 2: Write the failing tests.** In `game_examples.rs`: `coin_collector_scores_and_plays_a_sound` — with random 0 the coin sits at 2, 2; hold left and up until the hero reaches it; assert the label text becomes `Coins: 1` and that frame's `sounds` contains `Play(coin)`. In `no_panic.rs`: random game programs now also draw from `picture <random built-in or random word>`, `play sound <random word>`, `picture of x = <random text>`, and run for 120 frames with random keys; nothing may panic (compile errors are fine).

- [ ] **Step 3: Run** — `cargo test -p monsoon --test game_examples --test no_panic`. Expected: the example test FAILS until the file exists, then passes.

- [ ] **Step 4: CI.** In `test.yml`, run `cargo test --workspace` (so `monsoon-sound`'s Linux test runs) and keep the `ldd` allow-list unchanged. README: add three lines under "Make a game" showing `picture knight` and `play sound coin`, still saying games arrive in 0.2.0.

- [ ] **Step 5: Run** `cargo test --workspace` and `cargo build --release`. Expected: all pass; size under 15 MB.

- [ ] **Step 6: Commit** — `feat(games): coin-collector example, picture and sound fuzzing, CI runs the sound crate's tests`.

- [ ] **Step 7: Push** — only after Sambit grants pushing `games-2`. Then check that CI is green on all three systems, including the unchanged `ldd` check.
