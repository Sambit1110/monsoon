# Monsoon games step 5: docs, examples and release 0.2.0 — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Students can learn every game word from a guide, see every built-in picture and sound, and install Monsoon 0.2.0 with the one-line installer.

**Architecture:** This step adds documents, not language features. The docs live in `docs/` as Markdown that GitHub shows. They are kept honest by tests:
- every Monsoon code block in the docs and the README must pass `check_source`
- the guide must name every game word
- the built-ins page must show every built-in picture and sound
- each picture image must match the embedded picture pixel for pixel

The images are made by a developer-only cargo example from `Assets::builtin()`. The release keeps the existing tag-driven workflow. It gains a notes file and a game check in its install test.

**Tech Stack:** Rust (crate `crates/monsoon`), the `image` 0.24 crate already in the tree (PNG encode and decode), GitHub Actions, Markdown.

**Spec:** `docs/superpowers/specs/2026-12-06-monsoon-games-design.md`. Section 8 item 5 is "Examples, README and docs (with a picture of every built-in), then release 0.2.0 (with Sambit's go-ahead)". Section 6.4 says the exact picture list is "published in the docs with a picture of each".

## Global Constraints

- English only: words, examples, docs and messages. Text inside quotes is never restricted.
- No new crate dependencies. Use `image` (feature `png`), which is already a dependency.
- The release binary stays at most 15 MB per platform. CI already checks this.
- Tests run on Windows, macOS and Linux on every push. `cargo test --workspace` gives 0 failures and 0 warnings.
- Commits are authored by Sambit1110 only, with no co-author lines and no Claude or AI attribution anywhere.
- Anything on `main`, and every release or tag, needs Sambit's go-ahead. No pre-releases or test tags.
- Built-in art is CC0. The docs images are made from it, so they are CC0 too and `CREDITS.md` says so.
- Docs code blocks that hold Monsoon code use the fence ```` ```monsoon ````. Blocks of shell commands keep ```` ```bash ```` / ```` ```powershell ````. Expected output uses ```` ```text ````.

## Review Focus

1. **The docs drift from the language.** A later change renames a word or a message, and a docs example stops working. Expected: a test fails. Pinned by `every_monsoon_block_in_the_docs_checks` (Task 3).
2. **A built-in added later has no picture in the docs.** Expected: a test names the missing picture. Pinned by `every_built_in_picture_has_a_docs_image` (Task 1) and `the_built_ins_page_shows_every_picture_and_sound` (Task 2).
3. **A docs image is blurry or the wrong colours.** Smooth scaling, a premultiplied alpha mix-up or a wrong channel order would do this. Expected: each image is exactly the embedded picture with every pixel repeated 4 × 4. Pinned by `docs_images_match_the_embedded_pictures` (Task 1).
4. **The release workflow can't find its notes, or the notes name the wrong version.** Expected: the release uses `docs/releases/$TAG.md`, and falls back to the old one-line notes if that file is missing. Pinned by `there_are_release_notes_for_this_version` (Task 4). The workflow fallback is checked by reading the diff.
5. **The README still says games aren't released, or a README snippet no longer checks.** Expected: no README sentence says 0.2.0 is unreleased, and every ```` ```monsoon ```` block in the README checks. Pinned by `every_monsoon_block_in_the_docs_checks` (it covers README.md) and `the_readme_does_not_call_games_unreleased` (Task 3).

---

### Task 1: Picture images for the docs

**Files:**
- Modify: `crates/monsoon/src/assets.rs` (add `scaled`)
- Create: `crates/monsoon/examples/docs_pictures.rs`
- Create: `docs/pictures/<name>.png`, one per built-in picture (48 files), made by the example
- Create: `crates/monsoon/tests/docs.rs`
- Modify: `CREDITS.md` (one line: the images in `docs/pictures/` are made from the built-in pack and are CC0)

**Interfaces:**
- Consumes: `assets::{Assets, Rgba, BUILTIN_PICTURES, decode_picture}`.
- Produces: `pub fn scaled(picture: &Rgba, times: u32) -> Rgba` in `assets.rs`. It is pure: each source pixel becomes a `times × times` block with exactly the same RGBA bytes. The constant `pub const DOCS_PICTURE_SCALE: u32 = 4;` is also in `assets.rs`. Task 2 links to the files as `pictures/<name>.png`, relative to `docs/`.

- [ ] **Step 1: Write the failing tests** in `crates/monsoon/tests/docs.rs`:

```rust
#[test]
fn scaled_repeats_each_pixel() {
    // 2×1 picture: red, then half-transparent blue
    let p = Rgba { width: 2, height: 1, pixels: vec![255,0,0,255, 0,0,255,128] };
    let s = scaled(&p, 2);
    assert_eq!((s.width, s.height), (4, 2));
    assert_eq!(s.pixels, vec![
        255,0,0,255, 255,0,0,255, 0,0,255,128, 0,0,255,128,
        255,0,0,255, 255,0,0,255, 0,0,255,128, 0,0,255,128,
    ]);
}

#[test]
fn every_built_in_picture_has_a_docs_image() // each BUILTIN_PICTURES name has docs/pictures/<name>.png; the message names the missing ones

#[test]
fn there_are_no_stray_docs_images() // every .png in docs/pictures is a built-in name

#[test]
fn docs_images_match_the_embedded_pictures() // decode_picture(file) == scaled(&Assets::builtin().pictures[i], DOCS_PICTURE_SCALE) for every i
```

The last three find `docs/` with `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")`. Each failure message ends with "Run `cargo run -p monsoon --example docs_pictures` to remake them."

- [ ] **Step 2: Run them and see them fail.** Run `cargo test -p monsoon --test docs`. Expected: compile error, because `scaled` is not defined.

- [ ] **Step 3: Implement `scaled` and `DOCS_PICTURE_SCALE`** in `assets.rs`.

- [ ] **Step 4: Write `examples/docs_pictures.rs`.** It is developer-only (its doc comment says so). For every built-in picture it writes `docs/pictures/<name>.png` with `image::codecs::png::PngEncoder` (RGBA8). It removes no other files and prints one line per file. It finds the repo root the same way the tests do. Run `cargo run -p monsoon --example docs_pictures`. Expected: 48 lines, and 48 files in `docs/pictures/`, each 64 × 64.

- [ ] **Step 5: Run the tests.** Run `cargo test -p monsoon --test docs`. Expected: 4 pass. Then run `cargo test --workspace`. Expected: all pass, 0 warnings.

- [ ] **Step 6: Commit**

```bash
git add crates/monsoon/src/assets.rs crates/monsoon/examples/docs_pictures.rs crates/monsoon/tests/docs.rs docs/pictures CREDITS.md
git commit -m "docs: a picture of every built-in, made from the embedded pack"
```

---

### Task 2: The built-ins page

**Files:**
- Create: `docs/built-ins.md`
- Modify: `crates/monsoon/tests/docs.rs`

**Interfaces:**
- Consumes: `docs/pictures/<name>.png` (Task 1), `assets::{BUILTIN_PICTURES, BUILTIN_SOUNDS}`, `tokens::COLOURS`.
- Produces: `docs/built-ins.md`, which Task 3's guide and README link to.

What the page holds, in this order:
1. One line on how to use a built-in: `picture knight`, and `T is tree` in a legend.
2. **Characters.** These are the first 15 of `BUILTIN_PICTURES`, the ones that bob and face the way they move. Show them in an HTML `<table>`, 5 to a row. Each cell holds `<img src="pictures/NAME.png" width="64" height="64" alt="NAME">` and, under it, `<code>NAME</code>`.
3. **Things and ground.** The other 33, in the same table style, 6 to a row.
4. **Sounds.** A list of every `BUILTIN_SOUNDS` name, each in backticks with a few words on what it sounds like. Add `play sound coin` as a ```` ```monsoon ```` example.
5. **Music.** One sentence: there is no built-in music yet, so use your own file with `play music "song.ogg"`. This matches `MUSIC_NONE`.
6. **Colours.** Every `COLOURS` name, in backticks.
7. **Your own pictures and sounds.** `picture "hero.png"` (PNG, next to the `.mon` file), and `play sound "jump.wav"` (WAV or OGG).
8. One line of credit with a link to `../CREDITS.md`.

- [ ] **Step 1: Write the failing test** in `tests/docs.rs`:

```rust
#[test]
fn the_built_ins_page_shows_every_picture_and_sound() {
    let page = read_doc("built-ins.md");
    for name in BUILTIN_PICTURES {
        assert!(page.contains(&format!("src=\"pictures/{name}.png\"")), "built-ins.md has no picture of `{name}`");
        assert!(page.contains(&format!("<code>{name}</code>")), "built-ins.md doesn't name `{name}`");
    }
    for name in BUILTIN_SOUNDS {
        assert!(page.contains(&format!("`{name}`")), "built-ins.md doesn't list the sound `{name}`");
    }
    for name in COLOURS {
        assert!(page.contains(&format!("`{name}`")), "built-ins.md doesn't list the colour `{name}`");
    }
}
```

- [ ] **Step 2: Run it and see it fail.** Run `cargo test -p monsoon --test docs the_built_ins_page`. Expected: FAIL. The file is missing.
- [ ] **Step 3: Write `docs/built-ins.md`** as described above.
- [ ] **Step 4: Run it and see it pass.** Run `cargo test -p monsoon --test docs`. Expected: PASS.
- [ ] **Step 5: Commit**

```bash
git add docs/built-ins.md crates/monsoon/tests/docs.rs
git commit -m "docs: the built-ins page, with every picture, sound and colour"
```

---

### Task 3: The games guide and the README

**Files:**
- Create: `docs/games.md`
- Modify: `README.md`
- Modify: `crates/monsoon/tests/docs.rs`

**Interfaces:**
- Consumes: `compile::check_source(&str) -> Result<CheckedProgram, MonsoonError>`, `tokens::GAME_WORDS`, `docs/built-ins.md`.
- Produces: `docs/games.md`, which README links to.

**The guide** (`docs/games.md`) teaches every game word in a beginner's voice, like the README: short sentences, one small example per idea, and what you see when you run it. Sections, in this order:
1. Running a game: when a window opens, Esc, `print` in a game, `stop`.
2. Positions and sizes: tiles, the 20 × 15 view.
3. Shapes and text: `circle`, `square`, `text`, `size`, `background`, `hide`.
4. Moving: `move`, `move … to`, `x of` / `y of`.
5. Events: `when … key`, `when … clicked`, `touches`, `edge`, `every`, `forever`, `wait`.
6. Pictures and sounds: `picture`, `play sound`, `play music`, `stop music`, with a link to `built-ins.md`.
7. Worlds: `world`, the map, legend lines, `ground`, `solid`.
8. Groups: `a coin`, `that coin`, `add coin at`, `remove that coin`.
9. Behaviours: `moves with arrow keys` / `wasd keys`, `chases`, `follows`, `wanders`, `stops`, `speed of`.
10. The camera: `camera follows`, `on screen`.
11. Talking: `say`, `choose`, `when … talks to`.
12. Areas and doors: `area`, digit doors, `go to`, `when … enters`.
13. Words you can't use as names: every word in `GAME_WORDS` that is reserved, listed in full in the guide. Not the spec: students don't read the spec. Also say that `arrow`, `wasd` and `keys` stay usable as names.
14. A closing pointer to `examples/games/`. Give each example a one-line description and a link, relative (`../examples/games/NAME.mon`).

Every example is a ```` ```monsoon ```` block that passes `check_source` on its own. Take the exact behaviour from the code and existing tests, not from memory. Where a block is only a fragment, make it a whole small program that checks.

**README changes:**
- Remove the sentence saying games arrive in 0.2.0, which isn't released yet, and the sentence after it.
- Change every Monsoon code fence in the README to ```` ```monsoon ````. That includes the opening guess-the-number block, which is ```` ```text ```` today, and the bare ```` ``` ```` blocks.
- After the "Make a game" examples, add two links: "Learn every game word: [the games guide](docs/games.md)" and "See every built-in picture and sound: [built-ins](docs/built-ins.md)". Use relative links so they work on any branch.
- Add a short note under "Try it": on Linux, games need a desktop (a window), and text programs work anywhere.
- Change the tiny RPG and `examples/` links to relative links.
- Leave the first line, Sambit's own wording, exactly as it is.

- [ ] **Step 1: Write the failing tests** in `tests/docs.rs`:

```rust
/// Every ```monsoon fenced block in a Markdown file, with its 1-based start line.
fn monsoon_blocks(markdown: &str) -> Vec<(usize, String)>

#[test]
fn monsoon_blocks_finds_fenced_code() // a small inline string with one ```monsoon block, one ```bash block and one ```text block → exactly the monsoon block, with its start line

#[test]
fn every_monsoon_block_in_the_docs_checks() // README.md, docs/games.md, docs/built-ins.md: check_source(block) is Ok for every block; the failure names the file, the line and the error message

#[test]
fn the_guide_teaches_every_game_word() // for each word in GAME_WORDS, docs/games.md contains it inside a ```monsoon block or in backticks; the failure lists the missing words

#[test]
fn the_readme_does_not_call_games_unreleased() // README.md contains neither "isn't released yet" nor "can't run them"

#[test]
fn the_readme_links_the_guide_and_built_ins() // README.md contains "](docs/games.md)" and "](docs/built-ins.md)"
```

- [ ] **Step 2: Run them and see them fail.** Run `cargo test -p monsoon --test docs`. Expected: the new tests FAIL, because `docs/games.md` is missing and the README has no ```` ```monsoon ```` blocks and still says unreleased. `monsoon_blocks_finds_fenced_code` fails until the helper exists.
- [ ] **Step 3: Write `monsoon_blocks`**, then `docs/games.md`, then the README changes.
- [ ] **Step 4: Run the tests.** Run `cargo test -p monsoon --test docs`, then `cargo test --workspace`. Expected: all pass, 0 warnings.
- [ ] **Step 5: Commit**

```bash
git add docs/games.md README.md crates/monsoon/tests/docs.rs
git commit -m "docs: a guide to every game word; README points to it"
```

---

### Task 4: Version 0.2.0 and release notes

**Files:**
- Modify: `crates/monsoon/Cargo.toml` (`version = "0.2.0"`) and `Cargo.lock` (by building)
- Modify: `crates/monsoon/tests/cli_process.rs:115` (expect `"0.2.0\n"`)
- Create: `docs/releases/0.2.0.md`
- Modify: `.github/workflows/release.yml`
- Modify: `crates/monsoon/tests/docs.rs`

**Interfaces:**
- Consumes: the `[package]` version in `crates/monsoon/Cargo.toml`, which the release workflow already checks against the tag.
- Produces: the release notes the workflow reads for tag `0.2.0`.

**Release notes** (`docs/releases/0.2.0.md`): a short opening line ("Monsoon 0.2.0 makes games."), then:
- What you can make, one line each: windows and shapes, pictures and sounds, worlds, behaviours and the camera, talking, areas and doors.
- How to install or update: the same two one-line commands as the README.
- Links to the guide, the built-ins and the examples. These are absolute `https://github.com/Sambit1110/monsoon/blob/0.2.0/...` links, because release notes aren't read inside the repo.
- Words that are now reserved: point to the guide's section.
- Known limits: own pictures don't animate yet, there is no built-in music, and Linux games need a desktop.

**Workflow changes** (`release.yml`):
- In the `release` job, add `actions/checkout@v4` before creating the release.
- Use `--notes-file "docs/releases/$TAG.md"` when that file exists. Otherwise keep today's `--notes` line.
- In `install-test`, after the existing `run examples/hello.mon` lines, add `monsoon check examples/games/tiny-rpg.mon` for each of the three systems. It is headless and opens no window.
- Change nothing else.

- [ ] **Step 1: Write the failing tests.** In `tests/docs.rs`:

```rust
#[test]
fn there_are_release_notes_for_this_version() {
    let version = env!("CARGO_PKG_VERSION");
    let notes = read_doc(&format!("releases/{version}.md"));
    assert!(notes.contains(&format!("Monsoon {version}")), "the release notes don't name version {version}");
}
```

Then change the `--version` expectation in `cli_process.rs` to `"0.2.0\n"`.

- [ ] **Step 2: Run them and see them fail.** Run `cargo test -p monsoon --test docs there_are_release_notes` and `cargo test -p monsoon --test cli_process`. Expected: both FAIL, because the version is still 0.1.0.
- [ ] **Step 3: Bump the version**, write the notes and change `release.yml`.
- [ ] **Step 4: Run the tests.** Run `cargo test --workspace`. Expected: all pass, 0 warnings. Then run `cargo build --release -p monsoon && ./target/release/monsoon --version`. Expected: `0.2.0`.
- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/Cargo.toml Cargo.lock crates/monsoon/tests/cli_process.rs crates/monsoon/tests/docs.rs docs/releases/0.2.0.md .github/workflows/release.yml
git commit -m "release: version 0.2.0, with release notes the workflow uses"
```

---

### Task 5: Ship (controller and Sambit; no implementer)

- [ ] **Step 1:** With Sambit's go-ahead, push `games-5`, open a PR and see CI green on all three systems.
- [ ] **Step 2:** Sambit reads `docs/games.md` and `docs/built-ins.md` on GitHub (the PR's branch view), checks that the pictures look crisp, and says merge.
- [ ] **Step 3:** Merge into main.
- [ ] **Step 4:** With Sambit's separate go-ahead for the release, tag `0.2.0` on main's merge commit and push the tag. The workflow then builds, releases (as latest) and runs the install test.
- [ ] **Step 5:** Check the release page (4 files, the notes from `docs/releases/0.2.0.md`), and check that the install-test job is green on all three systems. Then reinstall on this Mac with the one-line command, run `monsoon --version` (expect `0.2.0`) and open `examples/games/tiny-rpg.mon` for Sambit to look at.
