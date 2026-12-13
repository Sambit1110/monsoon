# Monsoon Launch Polish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the GitHub README and the VS Code listing show, within seconds, that Monsoon makes games: a GIF on top, the game's code, a Python comparison, a real screenshot, and a repo description with topics.

**Architecture:** Docs and media only, no engine change. One new example game is the GIF's source; `tests/docs.rs` gains tests that pin the README's new top, the media files and the VS Code listing. The GIF and screenshot are recorded from the real release build with macOS `screencapture` and ffmpeg.

**Tech Stack:** Markdown, Rust integration tests (`crates/monsoon/tests/docs.rs`), macOS `screencapture`, ffmpeg (already at /opt/homebrew/bin), Python + pygame in a scratchpad venv, `@vscode/vsce` (already installed in editors/vscode), `gh`.

**Spec:** `docs/superpowers/specs/2026-12-14-monsoon-launch-polish-design.md`

## Global Constraints

- README line 1 and line 3 (`# Monsoon` / "Monsoon is a simple programming language for you my pookies (oh and you can make games with it too)") stay exactly as they are.
- English only. No Co-Authored-By, no Claude/AI attribution, no "Generated with" footer, in commits or PRs.
- Every ```` ```monsoon ```` block in README.md still passes `monsoon check` (existing test `every_monsoon_block_in_the_docs_checks`).
- GIF: loops, under 3 MB (3_145_728 bytes). Media lives in `docs/media/`.
- The code shown under the GIF is byte-for-byte the file `examples/games/knight-and-slime.mon`.
- The Python version is run for real (pygame) before it goes in the README. pygame is a download: ask Sambit first.
- Pushes, merges, the 0.2.1 upload and `gh repo edit` each need Sambit's go-ahead at that moment.

## Review Focus

1. A reader on GitHub's dark theme: the GIF and screenshot must read well on both light and dark backgrounds (no transparent edges).
2. A reader on a phone: the GIF is the first thing under the title and isn't so wide it's unreadable; the comparison doesn't depend on side-by-side columns (GitHub has no columns in Markdown, so it's two blocks one after the other).
3. Someone copying the README game: the file name the README tells them to save matches what `monsoon run` needs, and the game behaves as the GIF shows (slime chases, coin moves and plays a sound).
4. The VS Code listing renders the screenshot: the Marketplace needs an absolute `https://raw.githubusercontent.com/...` link, which only works once the image is on main. Upload 0.2.1 only after the merge.
5. Honest counting: the "lines" number given for each language counts the same way (non-blank, non-comment lines), and the Python is idiomatic pygame (a clock, an event loop, quit handling), not padded.

---

### Task 1: The GIF game and the README's new top

**Files:**
- Create: `examples/games/knight-and-slime.mon`
- Modify: `README.md` (new section between line 3 and the guessing game; the guessing game moves under a "### A program without a window" heading after "Your first program" or stays as the first text example; builder's call on exact placement, but it is no longer the first code block)
- Modify: `crates/monsoon/tests/docs.rs`, `crates/monsoon/tests/game_examples.rs`

**Interfaces:**
- Produces: `examples/games/knight-and-slime.mon` (Task 2 records it); `docs/media/knight-and-slime.gif` path referenced from README (file arrives in Task 2).

- [ ] **Step 1: Write the failing tests** in `tests/docs.rs`

```rust
#[test]
fn the_readme_opens_with_the_game_gif_and_its_code() {
    let readme = read_repo("README.md");
    let game = read_repo("examples/games/knight-and-slime.mon");
    let gif = readme.find("docs/media/knight-and-slime.gif").expect("README shows the GIF");
    let first_block = monsoon_blocks(&readme).into_iter().next().expect("a monsoon block");
    assert_eq!(first_block.1.trim_end(), game.trim_end(), "first monsoon block is the GIF game");
    assert!(gif < readme.find(&game.lines().next().unwrap().to_string()).unwrap());
    assert!(readme.starts_with("# Monsoon\n\nMonsoon is a simple programming language for you my pookies (oh and you can make games with it too)\n"));
}
```

And in `tests/game_examples.rs` (same style as its other tests): `knight_and_slime_runs` loads `knight-and-slime`, runs 120 frames holding no keys, asserts the game is still running and the slime's position changed (it chases).

- [ ] **Step 2: Run them, watch them fail**

Run: `cargo test -p monsoon --test docs the_readme_opens && cargo test -p monsoon --test game_examples knight_and_slime`
Expected: FAIL (file missing).

- [ ] **Step 3: Write the game** — start from the draft below; it already passes `monsoon check`. Add a first-line `#` note like the other examples (the note is part of the file and so of the README block). Keep it at most 10 code lines.

```monsoon
ground grass
hero = picture knight
hero moves with arrow keys
slime = picture slime at 3, 3
slime chases hero
coin = picture coin at 16, 4

when hero touches coin
    play sound coin
    move coin to random 2 to 19, random 2 to 14
```

- [ ] **Step 4: Write the README top**: after line 3, the GIF (`<img src="docs/media/knight-and-slime.gif" alt="..." width="...">` or Markdown image), one sentence saying what it is, the game block, "Save it as `knight-and-slime.mon` and run `monsoon run knight-and-slime.mon`", then the install section as now.

- [ ] **Step 5: Run the docs and game tests**

Run: `cargo test -p monsoon --test docs --test game_examples`
Expected: the two new tests PASS; `there_are_no_stray_docs_images` and every other test still PASS (the GIF file itself is checked in Task 2).

- [ ] **Step 6: Commit** — `git commit -m "README: open with a game, the knight and the slime"`

### Task 2: Record the GIF

**Files:**
- Create: `docs/media/knight-and-slime.gif`
- Modify: `crates/monsoon/tests/docs.rs`

- [ ] **Step 1: Failing test**

```rust
#[test]
fn the_readme_gif_exists_and_is_small() {
    let path = docs_dir().join("media/knight-and-slime.gif");
    let bytes = std::fs::read(&path).expect("docs/media/knight-and-slime.gif");
    assert!(bytes.starts_with(b"GIF89a"));
    assert!(bytes.len() < 3_145_728, "GIF is {} bytes", bytes.len());
}
```

Run: `cargo test -p monsoon --test docs the_readme_gif` → FAIL (missing).

- [ ] **Step 2: Record.** `./target/release/monsoon run examples/games/knight-and-slime.mon`; find the window's bounds; `screencapture -v -V 10 -R x,y,w,h /scratchpad/raw.mov` while the knight walks to the coin twice and the slime follows (keys pressed through the window with computer-use; if not possible, Sambit plays). If `screencapture` is refused (no Screen Recording permission), ask Sambit to record the window with Cmd+Shift+5 and save it to the scratchpad.

- [ ] **Step 3: Convert** with a two-pass palette, 15 fps, width about 640:

```bash
ffmpeg -i raw.mov -vf "fps=15,scale=640:-1:flags=neighbor,palettegen" pal.png
ffmpeg -i raw.mov -i pal.png -lavfi "fps=15,scale=640:-1:flags=neighbor[x];[x][1:v]paletteuse" -loop 0 docs/media/knight-and-slime.gif
```

Trim the start/end so it loops cleanly. Look at the frames yourself before keeping it.

- [ ] **Step 4:** `cargo test -p monsoon --test docs` → all PASS.
- [ ] **Step 5: Commit** — `git commit -m "docs: GIF of the knight and the slime"`

### Task 3: Same game in Python

**Files:**
- Modify: `README.md` (a "### The same game in Python" section after the install lines)
- Modify: `crates/monsoon/tests/docs.rs`

- [ ] **Step 1: Failing test** `the_readme_compares_with_python`: README contains `"```python"` and the heading `The same game in Python`, and the Python block contains `import pygame`, `pygame.event.get()` and `clock.tick(`. Run → FAIL.
- [ ] **Step 2:** Ask Sambit before installing pygame. Then `python3 -m venv <scratchpad>/venv && <scratchpad>/venv/bin/pip install pygame`.
- [ ] **Step 3:** Write the pygame version of the same game in the scratchpad: grass, knight, slime that chases, coin that moves and plays a sound when touched, arrow keys, quit on close. Shapes and colours stand in for the pictures (say so in one line under it: Python has no built-in knight; you'd find and load your own picture files). Run it for 10 seconds with the venv's python and confirm it opens and closes without errors.
- [ ] **Step 4:** Put it in the README with the honest counts (non-blank, non-comment lines for both) in one sentence.
- [ ] **Step 5:** `cargo test -p monsoon --test docs` → PASS. Commit — `git commit -m "README: the same game in Python"`

### Task 4: VS Code listing 0.2.1

**Files:**
- Create: `docs/media/vscode.png`
- Modify: `editors/vscode/README.md`, `editors/vscode/package.json` (version `0.2.1`, description mentions games, keywords), `editors/vscode/package-lock.json` (root version fields only), `editors/vscode/CHANGELOG.md`
- Modify: `crates/monsoon/tests/docs.rs`

- [ ] **Step 1: Failing test** `the_vscode_listing_has_a_real_screenshot`: `editors/vscode/README.md` does not contain `Screenshot coming soon`, does contain `https://raw.githubusercontent.com/Sambit1110/monsoon/main/docs/media/vscode.png`, and `docs/media/vscode.png` exists and starts with the PNG signature. Run → FAIL.
- [ ] **Step 2: Screenshot.** `code examples/games/knight-and-slime.mon`; capture the VS Code window with `screencapture -l <window id>` (or `-R`) to `docs/media/vscode.png`, showing the colours and the ▶ button. Look at it; crop with ffmpeg if needed. If capturing is refused, ask Sambit for a Cmd+Shift+4 window screenshot.
- [ ] **Step 3:** Update the extension README (image line replaces the "coming soon" line), description (`"Colours and a Run button for Monsoon (.mon) programs and games."`), `keywords` (`monsoon`, `games`, `beginners`, `education`), version 0.2.1, CHANGELOG 0.2.1 entry ("A screenshot on the listing, and the description says games.").
- [ ] **Step 4:** `cargo test -p monsoon --test docs --test editor_words` → PASS; `cd editors/vscode && npm run package` → `monsoon-0.2.1.vsix`; unzip -p its package.json shows `"version": "0.2.1"`.
- [ ] **Step 5: Commit** — `git commit -m "vscode: 0.2.1 with a real screenshot"`

### Task 5: Finish

- [ ] Full suite: `cargo test --workspace` → all pass, 0 warnings in `cargo build --workspace`.
- [ ] Final review of the branch (fresh reviewer, most capable model), one fix pass.
- [ ] Ask Sambit: push and open the PR. After it is merged (their go-ahead): they upload `monsoon-0.2.1.vsix`; then propose the repo description and topics and run `gh repo edit Sambit1110/monsoon --description "..." --add-topic ...` only on their yes.
