# Monsoon launch polish: design

Status: approved by Sambit on 2026-12-14 ("yea good").

Builds on Monsoon 0.2.0 (released 2026-12-08) and the VS Code extension 0.2.0 (on the
Marketplace since 2026-12-14). The language design's section 12, step 5 ("Launch") asked
for a README with a 6-line game, a GIF and a Python comparison.

Legend: **(owner)** Sambit said it. **(agreed)** proposed and accepted by Sambit.
**(call)** decided while writing this; Sambit can overturn it.

## 1. Intent

Make the places a stranger first meets Monsoon (the GitHub page and the VS Code listing)
show within a few seconds that it makes games, and make them want to try it. This comes
before the browser playground. **(owner: "Launch polish first")** The aim is to get Monsoon
noticed: stars, people trying it, people sharing it. **(agreed)**

## 2. Goals

1. **README opens with a GIF** of a real game playing, then the short Monsoon game that
   makes it, then the install lines. The guessing-game text program moves further down.
   **(agreed)**
2. **"Same game in Python"**: the same small game in Monsoon and in Python with pygame,
   side by side. **(agreed)**
3. **VS Code listing**: a real screenshot of a game file with its colours and the ▶
   button, replacing "Screenshot coming soon"; the description mentions games; version
   0.2.1, which Sambit uploads. **(agreed)**
4. **GitHub repo page**: a one-line description that says games, and topics such as
   `programming-language`, `game-development`, `beginners`. Changed only with Sambit's
   go-ahead at that moment. **(agreed)**

## 3. Non-goals

- A separate website. GitHub first; the playground becomes the website later. **(agreed)**
- Open VSX. It needs Sambit's own Eclipse account; later. **(agreed)**
- Any change to the language, the compiler or the game engine.

## 4. Anti-goals

- A GIF that shows something the code under it doesn't do, or a Python version that
  doesn't run. Every claim on the page must be true when someone tries it.
- A Python version written to look bad. It is short, idiomatic pygame that a Python
  teacher would accept.
- Tests or docs that break: every ```` ```monsoon ```` block in the README still checks
  (`tests/docs.rs`), and all README tests still pass.

## 5. Constraints

- The first line of the README ("for you my pookies ...") is Sambit's own wording and
  stays as it is. **(owner, earlier)**
- English only. No Claude attribution anywhere. Pushes, merges, uploads and repo-setting
  changes need Sambit's go-ahead each time.
- Downloads need Sambit's permission first: pygame (to run the Python version) is one.
- The GIF must stay small enough for a README (aim: under about 3 MB) and loop.

## 6. Approaches

| Way | Trade-off | Verdict |
|---|---|---|
| A. Polish GitHub and the VS Code listing now; website later with the playground | Fast; uses what exists; no second site to keep in step | **Chosen (agreed)** |
| B. Build a landing website now | A nice first impression, but without the playground it only repeats the README, and it would be rebuilt later | Rejected |
| C. Skip polish, build the playground first | Biggest feature, but strangers meanwhile see a page with no picture | Rejected (owner chose polish first) |

## 7. How (calls)

- **The game in the GIF** is a short real game (about 6 to 10 lines) chosen so it looks
  alive in a few seconds: a world with the knight, things to collect, ideally something
  that moves on its own. Its code appears under the GIF exactly as run, and also lives in
  `examples/games/` so the README test checks it. **(call)**
- **Recording**: run the game from the release build, record its window with macOS
  `screencapture -v`, and turn the recording into a looping GIF with the ffmpeg already on
  this Mac (palette pass for clean colours). The keys are pressed by Claude through the
  window, or by Sambit if that isn't possible. If the shell isn't allowed to record the
  screen, Sambit records it with Cmd+Shift+5 instead. **(call)**
- **The GIF and screenshot live in** `docs/media/` in the repo, linked relatively from
  the README. The VS Code listing links its screenshot by full GitHub raw URL, because the
  Marketplace needs an absolute image link. **(call)**
- **Python version**: pygame, run for real in a throwaway virtual environment in the
  scratchpad before it goes in the README. Line counts shown honestly (no blank lines
  or comments counted for either). **(call)**
- **VS Code screenshot**: `code` opens the README's game in VS Code; the window is
  captured with `screencapture`. Sambit's own theme is used. **(call)**
- **Repo description and topics** are set with `gh repo edit` only after Sambit approves
  the exact words. **(call)**

## 8. Left to the builder

The exact game, the GIF's length and size, the comparison's layout, the wording of the
new README sections and of the VS Code description, the changelog line for 0.2.1.
