# Monsoon's own compiler and VM (Rust) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the TypeScript→JavaScript pipeline with one native `monsoon` program, written in Rust, that compiles Monsoon to its own bytecode in memory and runs it on its own VM, installed with a one-line terminal installer.

**Architecture:** One crate `crates/monsoon` (library + `monsoon` binary). The front end (tokens, habits, tokenizer, parser, suggest, checker) is a module-by-module port of the TypeScript reference. A new bytecode compiler turns the checked tree into stack-machine chunks, and a resumable VM runs them in slices, returning to its driver for `ask`, `wait`, errors and the end. The core talks to the outside only through a `Host` trait, so it can later be built as WebAssembly.

**Tech Stack:** Rust stable 1.100, edition 2024; one external crate, `unicode-segmentation`; tests use only the standard library; GitHub Actions (official `actions/*` only, plus `gh`); POSIX `sh` and PowerShell installers.

**Spec:** `docs/superpowers/specs/2026-12-05-monsoon-vm-design.md` (approved). It amends `docs/superpowers/specs/2026-12-05-monsoon-language-design.md`. The reference behaviour is the TypeScript code under `packages/` **after Task 1–2** (spec section 7).

## Global Constraints

- Rust stable, edition 2024. The only crate dependency is `unicode-segmentation` (in `[dependencies]`); nothing in `[dev-dependencies]`.
- Same language as milestone 1: every output line and every error message (text and `Try:` line) is copied word for word from the TypeScript reference, except the differences D1–D11 listed below.
- Words: `print` replaces `show`; `else` / `else if` replace `otherwise` / `otherwise if`. `show` and `otherwise` are not Monsoon words.
- English only: names are an English letter followed by English letters, digits `0–9` and `_`. No Hindi anywhere in the project (examples, tests, docs, messages). Text inside quotes and notes is never restricted.
- Names error text, exactly: ``"`café` uses letters Monsoon doesn't allow in names. Names use English letters, digits and `_`, like `score` or `player_2`."`` with no `Try:` line.
- A student never sees a Rust panic, a backtrace, `thread 'main' panicked`, or a raw operating-system error.
- The compiler and VM core never touch files, the terminal or the clock; only `terminal.rs`, `cli.rs` and `main.rs` do.
- Commits are authored by Sambit1110 only: no `Co-Authored-By` lines and no Claude attribution anywhere.
- Allowed without asking: push to branch `rust-vm`; create test pre-releases named `0.1.0-test.N` (pre-release, never "latest"). Anything on `main`, and the tag/release `0.1.0`, need Sambit's go-ahead each time.
- Release files: `monsoon-<version>-<target>.tar.gz` (`.zip` on Windows) for `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`.
- Install folders: `~/.monsoon/bin` (Mac, Linux) and `%LOCALAPPDATA%\Monsoon\bin` (Windows). Optional version pin: `MONSOON_VERSION` (sh) and `-Version` / `$env:MONSOON_VERSION` (PowerShell).
- Every deliberate difference from the TypeScript version is a row in the spec's D-table; this plan adds D10 and D11 (below), which Task 17 writes into the spec and the final report.

**Differences from milestone 1 (spec section 7, plus two this plan adds):**

| # | Rust behaviour | Message |
|---|---|---|
| D1 | English-only names | the names error above |
| D2 | `add a to a` (also indirectly) | `A list can't be put inside itself.` (runtime) |
| D3 | Number literal too big for a 64-bit float | `This number got too big for Monsoon to work with.` (compile) |
| D4 | More than 100 brackets nested on one line | `This line has too many brackets inside each other. Split it into smaller steps.` |
| D5 | More than 100 blocks nested | ``This program has too many blocks inside each other. Move some of the inner lines into a `to` block.`` |
| D6 | Showing/comparing deeply nested lists | no recursion; same output wherever TypeScript worked |
| D7 | Huge `wait` | really waits (no panic) |
| D8 | Ctrl+C | OS default (exit 130 on Mac/Linux) |
| D9 | Runaway recursion | R8 at 10,000 frames |
| D10 (new) | A file that exists but can't be read (permissions) | `Can't open <file>. Check that it's a file you're allowed to read.` exit 1 |
| D11 (new) | An expression nested more than 200 levels for reasons other than brackets (e.g. 300 terms joined by `+`, or `not not not …`) | `This line is too long and complicated for Monsoon. Split it into smaller steps.` |

D11 exists because a long `+` chain builds a deep tree that the checker and bytecode compiler walk recursively; JavaScript's large stack hid this, Rust's would overflow.

## Review Focus

1. **Output to a closed pipe** (`monsoon run loop.mon | head -1`): the program must end quietly, never print `failed printing to stdout` or a panic. Test in Task 14 (`closed_stdout_ends_quietly`).
2. **Non-UTF-8 bytes** in a typed answer or in a `.mon` file: replaced with `�`, never a crash. Tests in Task 14 (`invalid_utf8_answer_is_text`, `invalid_utf8_source_reports_symbol`).
3. **Windows-style input**: an answer piped as `8\r\n` must be the number 8, and the `ask` prompt must appear before input is read (flushed). Test in Task 14 (`crlf_answer_is_a_number`, `prompt_is_flushed_before_reading`).
4. **Paths that aren't readable files**: a folder gives the "Can't find" message (as TypeScript did); a permission-denied file gives D10; neither shows an OS error. Tests in Task 14 (`a_folder_is_not_found`, `unreadable_file_is_d10`, the latter Unix-only).
5. **Huge `wait` values** (`wait 1e300 seconds` is impossible to write, but `wait 99999999999999999999 seconds` is not): converting seconds to a sleep must saturate, never panic. Test in Task 14 (`sleep_duration_saturates`).

---

## File Structure

```
Cargo.toml                         workspace: members = ["crates/monsoon"]
Cargo.lock                         committed
.cargo/config.toml                 [env] RUST_MIN_STACK = "16777216" (test threads)
.gitattributes                     * text=auto eol=lf
crates/monsoon/Cargo.toml          package monsoon 0.1.0, lib + [[bin]] monsoon
crates/monsoon/src/
  lib.rs          module list and re-exports
  errors.rs       MonsoonError, format_error, shared message constants
  tokens.rs       TokenKind, Token, KEYWORDS, GAME_WORDS, COLOURS
  habits.rs       find_habit (H2–H8) — hand-written matchers, no regex crate
  tokenizer.rs    tokenize (calls find_habit per line), names rule (D1)
  ast.rs          Expr/Stmt trees, every node has a line
  parser.rs       parse; limits D3, D4, D5, D11
  suggest.rs      closest_word
  checker.rs      check, CheckedProgram, assigned_names
  value.rs        Value, List (iterative Drop), tidy_number, format_value, same, to_answer
  ops.rs          runtime operations and their messages (port of runtime/src/ops.ts)
  bytecode.rs     Op, Slot, Chunk, Program, listing
  compile.rs      check_source, compile (front end + bytecode compiler)
  vm.rs           Vm, Step, run_program, RunResult, MAX_FRAMES
  host.rs         Host trait, ScriptedHost
  terminal.rs     TerminalHost, sleep_duration, a small xorshift random
  cli.rs          main_with, CliIo, FileRead, USAGE
  main.rs         quiet panic hook, big-stack thread, real IO, exit code
crates/monsoon/tests/
  common/mod.rs   err_of, run_src, read_expected (hand-written JSON reader)
  suggest.rs habits.rs tokenizer.rs parser.rs checker.rs values.rs ops.rs
  bytecode.rs vm.rs examples.rs no_panic.rs cli.rs cli_process.rs
.github/workflows/test.yml         cargo test on ubuntu, macos, windows
.github/workflows/release.yml      build 4 targets on a version tag, release, test installers
install.sh  install.ps1
```

Porting rule for every front-end and runtime task: open the TypeScript file named in the task beside the Rust file, keep the same function boundaries and order, and copy each message string exactly. TypeScript regular expressions become small hand-written matchers (no regex crate). JavaScript string indices are UTF-16; Rust code works on `char`s or byte offsets from `char_indices`, never mixes them.

Porting rule for tests: each ported test keeps the TypeScript test's inputs and expected values, with the test name in snake_case. Where a TypeScript test uses Hindi text, use English text and emoji instead (for example `"☔"`, `"👍🏽"`, `"Asha"`); where it tests a non-English name, it becomes a D1 test.

---

## Task 1: TypeScript reference uses `print` and `else`

**Files:**
- Modify: `packages/compiler/src/tokens.ts:29-31` (KEYWORDS: `'show'`→`'print'`, `'otherwise'`→`'else'`)
- Modify: `packages/compiler/src/parser.ts:109` (Try `'    print "Hello"'`), `:130` (`case 'print'`), `:140-141`, `:210-221` (`else`, `else if`; block labels `'else'`, `'else if'`; Try `'else if age is more than 18'`), and the start of `nameStatement` (other-language words, below)
- Modify: `packages/compiler/src/habits.ts:47-55` (delete H1), `:89` (H3 check lines), habit `Try:` lines (lead word, below)
- Modify: `packages/compiler/src/checker.ts:16` (STATEMENT_WORDS: `'print'`, `'else'` replace `'show'`, `'otherwise'`), `:145` (`use \`print\``, Try `print ${s.name}`), `:184-186` (delete the `prnt` special case; add the print-family map)
- Modify: every Monsoon source string in `packages/*/test/*.ts` (`show `→`print `, `otherwise`→`else`). Do not rename the JavaScript runtime API (`$rt.show`, `rt.show`, `ScriptedHost.show`); only Monsoon source text changes.
- Modify: `examples/*.mon`, `README.md:11-16`
- Test: `packages/compiler/test/habits.test.ts`, `parser.test.ts`, `checker.test.ts`

Internal TypeScript names (the AST field `otherwise`, the `Show` node type) stay as they are; TypeScript is removed in Task 16.

- [ ] **Step 1: Write the failing tests**

In `checker.test.ts` (use the file's existing error helper):

```ts
test('words from other languages point to print', () => {
  for (const w of ['show', 'say', 'echo', 'puts', 'display']) {
    expect(errorOf(`${w} "hi"`)).toEqual({ line: 1, message: `\`${w}\` isn't a Monsoon word. Did you mean \`print\`?`, tryInstead: 'print "hi"' })
  }
})
test('prnt is close to print', () => {
  expect(errorOf('prnt "hi"')).toEqual({ line: 1, message: "`prnt` isn't a Monsoon word. Did you mean `print`?", tryInstead: 'print "hi"' })
})
test('a bare name says to use print', () => {
  expect(errorOf('score = 1\nscore')).toEqual({ line: 2, message: "`score` is a name, not a word you can run. To see what's in it, use `print`.", tryInstead: 'print score' })
})
test('a word called show can still be made and used', () => {
  expect(compile('to show\n    print 1\nshow').ok).toBe(true)
})
```

In `parser.test.ts`:

```ts
const IF = 'x = 1\nif x is 1\n    print 1\n'
test('otherwise points to else', () => {
  expect(errorOf(IF + 'otherwise\n    print 2')).toEqual({ line: 4, message: "`otherwise` isn't a Monsoon word. Did you mean `else`?", tryInstead: 'else' })
  expect(errorOf(IF + 'otherwise if x is 2\n    print 2')).toEqual({ line: 4, message: "`otherwise` isn't a Monsoon word. Did you mean `else`?", tryInstead: 'else if x is 2' })
})
test('elif and elsif point to else if', () => {
  for (const w of ['elif', 'elsif']) {
    expect(errorOf(IF + `${w} x is 2\n    print 2`)).toEqual({ line: 4, message: `\`${w}\` isn't a Monsoon word. Did you mean \`else if\`?`, tryInstead: 'else if x is 2' })
  }
})
test('else without an if', () => {
  expect(errorOf('else\n    print 1')).toEqual({ line: 1, message: '`else` needs an `if` just above it, at the same indentation.' })
})
test('else if without a check', () => {
  expect(errorOf(IF + 'else if\n    print 2')).toEqual({ line: 4, message: "You started an `if` but didn't say what to check.", tryInstead: 'else if age is more than 18' })
})
test('if, else if, else run', () => {
  expect(compile(IF + 'else if x is 2\n    print 2\nelse\n    print 3').ok).toBe(true)
})
```

In `habits.test.ts`:

```ts
test('print with brackets is not a habit any more', () => {
  expect(findHabit('print("hi")', 1)).toBeNull()
  expect(findHabit('print "hi"', 1)).toBeNull()
})
test('habit Try lines turn elif and otherwise into else', () => {
  expect(findHabit('elif x > 1:', 3)).toEqual({ line: 3, message: 'Monsoon uses words instead of symbols.', tryInstead: 'else if x is more than 1' })
  expect(findHabit('elif x == 1', 3)).toEqual({ line: 3, message: 'To compare, use `is`.', tryInstead: 'else if x is 1' })
  expect(findHabit('else if x = 1', 3)).toEqual({ line: 3, message: 'To compare, use `is`.', tryInstead: 'else if x is 1' })
  expect(findHabit('else:', 3)).toEqual({ line: 3, message: "Monsoon doesn't need a colon at the end of a line.", tryInstead: 'else' })
  expect(findHabit('otherwise:', 3)).toEqual({ line: 3, message: "Monsoon doesn't need a colon at the end of a line.", tryInstead: 'else' })
})
```

Delete the existing H1 tests and update every other test's Monsoon source and expected messages to `print`/`else`.

- [ ] **Step 2: Run the tests to make sure the new ones fail**

Run: `npm test 2>&1 | tail -30`
Expected: the new tests FAIL (for example "`show` isn't…" assertions get the old `show` behaviour, `else` is a name).

- [ ] **Step 3: Implement the word change**

- Tokens, parser, checker and habit edits listed under **Files**.
- H3 check-line test becomes `/^\s*(if|else\s+if|elif|elsif|otherwise\s+if|repeat\s+until)\b/i`.
- Lead-word rule, `leadWord(rest)`: given a line's first word `w` in `{otherwise, elif, elsif}` and the rest of the line after it, the suggestion is `else if` when the rest is not empty and does not start with the word `if`; otherwise it is `else`. Apply it in three places:
  1. parser, at the start of a statement whose first token is a name in that set: fail with ``"`${w}` isn't a Monsoon word. Did you mean `${suggestion}`?"`` and Try = the trimmed source line with that first word replaced by the suggestion;
  2. habits: before returning any habit, if the habit's Try line starts with one of those words, replace that word using the same rule;
  3. nowhere else.
- Checker `unknown()` at `place === 'statement'`: if `name` is in `{show, say, echo, puts, display}`, the suggestion is `print`. This runs before `closestWord`, and only when the name is not a word the student made (the existing `this.words` check already happens earlier).

- [ ] **Step 4: Switch the examples and README to the new words**

Replace `show` with `print` and `otherwise` with `else` in every `examples/*.mon` and in `README.md`'s example. Golden `examples/expected/*.json` files do not change.

- [ ] **Step 5: Run all TypeScript tests**

Run: `npm test 2>&1 | tail -15`
Expected: all test files pass, 0 failures.

- [ ] **Step 6: Commit**

```bash
git add packages examples README.md
git commit -m "feat: print replaces show, else replaces otherwise"
```

---

## Task 2: English `weather.mon` replaces `namaste.mon`

**Files:**
- Delete: `examples/namaste.mon`, `examples/expected/namaste.json`
- Create: `examples/weather.mon`, `examples/expected/weather.json`
- Test: `test/examples.test.ts` (unchanged; it discovers examples)

- [ ] **Step 1: Write the new golden file first**

`examples/expected/weather.json`:

```json
{
  "answers": [
    "rainy"
  ],
  "transcript": [
    "? Is it rainy or sunny? → rainy",
    "Take an umbrella ☔",
    "An emoji counts as 1 letter"
  ]
}
```

- [ ] **Step 2: Run the example tests to make sure it fails**

Run: `npx vitest run test/examples.test.ts 2>&1 | tail -15`
Expected: FAIL, "there are examples, each with an expected file" (weather.json has no weather.mon).

- [ ] **Step 3: Create `examples/weather.mon` and delete the namaste files**

```
# Text can hold any letters and emoji
sky = ask "Is it rainy or sunny?"
if sky is "rainy"
    print "Take an umbrella ☔"
else
    print "Wear a cap 😎"
print "An emoji counts as " + length of "☔" + " letter"
```

- [ ] **Step 4: Run all TypeScript tests**

Run: `npm test 2>&1 | tail -15`
Expected: all pass; the examples suite lists `weather` and no `namaste`.

- [ ] **Step 5: Commit**

```bash
git add -A examples
git commit -m "feat: replace the namaste example with an English weather example"
```

---

## Task 3: Rust crate, errors, tokens and suggestions

**Files:**
- Create: `Cargo.toml`, `.cargo/config.toml`, `crates/monsoon/Cargo.toml`, `crates/monsoon/src/{lib.rs,errors.rs,tokens.rs,suggest.rs,main.rs}`, `crates/monsoon/tests/common/mod.rs`, `crates/monsoon/tests/suggest.rs`
- Modify: `.gitignore` (add `target/` and `.DS_Store`)
- Reference: `packages/runtime/src/errors.ts`, `packages/compiler/src/tokens.ts`, `packages/compiler/src/suggest.ts`, `packages/runtime/test/errors.test.ts`

**Interfaces:**
- Produces:
  - `pub struct MonsoonError { pub line: usize, pub message: String, pub try_instead: Option<String> }` with `MonsoonError::new(line: usize, message: impl Into<String>)` and `MonsoonError::with_try(line: usize, message: impl Into<String>, try_instead: impl Into<String>)`; derives `Debug, Clone, PartialEq`.
  - `pub fn format_error(e: &MonsoonError) -> String` → `"Line N: msg"` plus `"\nTry: x"` when present.
  - `pub const RUNAWAY: &str`, `pub const OUR_BUG: &str`, `pub const TOO_BIG: &str` (texts copied from `run.ts` / `ops.ts`).
  - `pub enum TokenKind { Word, Name, Number, Text, Symbol, Newline, Indent, Dedent, Eof }`, `pub struct Token { pub kind: TokenKind, pub value: String, pub line: usize }`.
  - `pub const KEYWORDS: &[&str]`, `pub const GAME_WORDS: &[&str]`, `pub const COLOURS: &[&str]`, `pub fn is_keyword(w: &str) -> bool` (KEYWORDS ∪ GAME_WORDS ∪ COLOURS, copied from `tokens.ts` after Task 1).
  - `pub fn closest_word<'a>(word: &str, candidates: &[&'a str]) -> Option<&'a str>`.
  - tests: `common::err_of<T>(r: Result<T, MonsoonError>) -> (usize, String, Option<String>)` (panics if `Ok`).

- [ ] **Step 1: Write the failing tests** (`tests/suggest.rs`)

```rust
use monsoon::errors::{format_error, MonsoonError};
use monsoon::suggest::closest_word;
use monsoon::tokens::is_keyword;

#[test]
fn format_error_without_try() {
    assert_eq!(format_error(&MonsoonError::new(3, "Oops.")), "Line 3: Oops.");
}
#[test]
fn format_error_with_try() {
    assert_eq!(format_error(&MonsoonError::with_try(2, "Oops.", "x = 0")), "Line 2: Oops.\nTry: x = 0");
}
#[test]
fn closest_word_allows_two_edits_for_long_words() {
    assert_eq!(closest_word("pirnt", &["print", "ask"]), Some("print"));
    assert_eq!(closest_word("repaet", &["repeat"]), Some("repeat"));
}
#[test]
fn closest_word_allows_one_edit_for_short_words() {
    assert_eq!(closest_word("yse", &["yes"]), None);
    assert_eq!(closest_word("ys", &["yes"]), Some("yes"));
}
#[test]
fn closest_word_keeps_the_first_best() {
    assert_eq!(closest_word("ad", &["add", "and"]), Some("add"));
}
#[test]
fn print_and_else_are_words_show_and_otherwise_are_not() {
    assert!(is_keyword("print") && is_keyword("else") && is_keyword("circle") && is_keyword("red"));
    assert!(!is_keyword("show") && !is_keyword("otherwise"));
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test suggest`
Expected: FAIL to compile (crate or modules missing).

- [ ] **Step 3: Create the workspace and implement the three modules**

- Root `Cargo.toml`: `[workspace] members = ["crates/monsoon"]`, `resolver = "3"`.
- `crates/monsoon/Cargo.toml`: `name = "monsoon"`, `version = "0.1.0"`, `edition = "2024"`, `license = "MIT"`, `[dependencies] unicode-segmentation = "1.12"`, `[[bin]] name = "monsoon" path = "src/main.rs"`.
- `.cargo/config.toml`: `[env] RUST_MIN_STACK = "16777216"`.
- `main.rs` for now: `fn main() {}` (Task 14 fills it).
- `closest_word`: Levenshtein over `char`s, limit 1 for words of ≤3 chars else 2, strictly-better replaces (first best wins), as `suggest.ts`.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test suggest`
Expected: PASS (6 tests).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock .cargo .gitignore crates
git commit -m "feat(rust): crate with errors, Monsoon words and suggestions"
```

---

## Task 4: Habits

**Files:**
- Create: `crates/monsoon/src/habits.rs`, `crates/monsoon/tests/habits.rs`
- Reference: `packages/compiler/src/habits.ts` and `packages/compiler/test/habits.test.ts` (after Task 1)

**Interfaces:**
- Consumes: `MonsoonError` (Task 3).
- Produces: `pub fn find_habit(line: &str, line_no: usize) -> Option<MonsoonError>`; checks run in the TypeScript order H5, H4, H2, H3, H8, H7, H6, including the lead-word rule for Try lines from Task 1.

A habit's `NAME` is a char with `char::is_alphabetic()` followed by chars that are `is_alphanumeric()`, `_`, or a combining mark (U+0300–036F, U+1AB0–1AFF, U+1DC0–1DFF, U+20D0–20FF, U+FE20–FE2F). Quotes are `"`, `“`, `”`. JavaScript `\s` becomes `char::is_whitespace`.

- [ ] **Step 1: Port every test in `habits.test.ts` to `tests/habits.rs`**, and add:

```rust
#[test]
fn habits_inside_text_are_ignored() {
    assert_eq!(find_habit(r#"print "a > b; {x} :""#, 1), None);
}
#[test]
fn index_habit_counts_from_one() {
    assert_eq!(find_habit("print scores[0]", 4), Some(MonsoonError::with_try(4, "Lists start at 1 in Monsoon.", "print item 1 of scores")));
}
#[test]
fn compound_assignment() {
    assert_eq!(find_habit("score += 5", 1), Some(MonsoonError::with_try(1, "Monsoon changes a value with `=` and `+`.", "score = score + 5")));
    assert_eq!(find_habit("lives--", 1), Some(MonsoonError::with_try(1, "Monsoon changes a value with `=` and `+`.", "lives = lives - 1")));
}
#[test]
fn elif_try_line_says_else_if() {
    assert_eq!(find_habit("elif x > 1:", 3), Some(MonsoonError::with_try(3, "Monsoon uses words instead of symbols.", "else if x is more than 1")));
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test habits`
Expected: FAIL to compile (`habits` module missing).

- [ ] **Step 3: Implement `find_habit`** as hand-written matchers, one private function per habit, each returning `Option<MonsoonError>`, keeping `pieces`, `outside_text`, `tidy` and `drop_colon` from the TypeScript file.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test habits`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/habits.rs crates/monsoon/src/lib.rs crates/monsoon/tests/habits.rs
git commit -m "feat(rust): habit checks"
```

---

## Task 5: Tokenizer and the English names rule

**Files:**
- Create: `crates/monsoon/src/tokenizer.rs`, `crates/monsoon/tests/tokenizer.rs`
- Reference: `packages/compiler/src/tokenizer.ts`, `packages/compiler/test/tokenizer.test.ts`

**Interfaces:**
- Consumes: `Token`, `TokenKind`, `is_keyword` (Task 3); `find_habit` (Task 4).
- Produces: `pub fn tokenize(source: &str) -> Result<Vec<Token>, MonsoonError>`.

Exact character classes (they replace the TypeScript `\p{…}` classes):
- Space separators normalised to `' '` before anything else (`\p{Zs}`): U+0020, U+00A0, U+1680, U+2000–200A, U+202F, U+205F, U+3000. A leading U+FEFF is removed first.
- Lines split on `\n`, with one trailing `\r` removed from each line.
- Hidden characters (`\p{Cf}\p{Cc}\p{Zl}\p{Zp}`): `char::is_control()`, U+00AD, U+0600–0605, U+061C, U+06DD, U+070F, U+08E2, U+180E, U+200B–200F, U+202A–202E, U+2060–2064, U+2066–206F, U+FEFF, U+FFF9–FFFB, U+110BD, U+110CD, U+13430–1343F, U+1BCA0–1BCA3, U+1D173–1D17A, U+E0001, U+E0020–E007F, U+2028, U+2029.
- A word run starts at any `char::is_alphabetic()` char and continues over `is_alphanumeric()`, `_` and the combining-mark ranges of Task 4. If every char of the run is ASCII, it becomes a `Word` (keyword) or `Name` token, lowercased with `to_ascii_lowercase`. Otherwise fail with the D1 names error naming the run exactly as typed.

- [ ] **Step 1: Port every test in `tokenizer.test.ts`**, and add:

```rust
const NAMES: &str = "uses letters Monsoon doesn't allow in names. Names use English letters, digits and `_`, like `score` or `player_2`.";

#[test]
fn names_use_english_letters_only() {
    for (src, run) in [("café = 5", "café"), ("π = 3", "π"), ("area² = 4", "area²"), ("cafe\u{301} = 1", "cafe\u{301}")] {
        assert_eq!(err_of(tokenize(src)), (1, format!("`{run}` {NAMES}"), None), "{src}");
    }
}
#[test]
fn english_names_digits_and_underscore_are_fine() {
    assert!(tokenize("player_2 = 1\nScore = 2").is_ok());
}
#[test]
fn text_and_notes_hold_anything() {
    assert!(tokenize("print \"café ☔ 👍🏽\" # π is fine here").is_ok());
}
#[test]
fn habits_run_before_the_names_rule() {
    assert_eq!(err_of(tokenize("café++")).1, "Monsoon changes a value with `=` and `+`.");
}
#[test]
fn bom_crlf_and_nbsp_read_like_plain_text() {
    assert!(tokenize("\u{feff}x\u{a0}= 1\r\nprint x\r\n").is_ok());
}
#[test]
fn a_lone_carriage_return_is_hidden() {
    assert!(err_of(tokenize("x = 1\rprint x")).1.starts_with("This line has a hidden character"));
}
#[test]
fn eof_line_is_the_last_line_number() {
    let toks = tokenize("print 1\n").unwrap();
    assert_eq!((toks.last().unwrap().kind, toks.last().unwrap().line), (TokenKind::Eof, 2));
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test tokenizer`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `tokenize`** (with `without_note`, `check_indent`, `tokenize_line` as in the TypeScript file).

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test tokenizer --test habits --test suggest`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/tokenizer.rs crates/monsoon/src/lib.rs crates/monsoon/tests/tokenizer.rs
git commit -m "feat(rust): tokenizer with English-only names"
```

---

## Task 6: Syntax tree and parser, with depth limits

**Files:**
- Create: `crates/monsoon/src/ast.rs`, `crates/monsoon/src/parser.rs`, `crates/monsoon/tests/parser.rs`
- Reference: `packages/compiler/src/ast.ts`, `packages/compiler/src/parser.ts`, `packages/compiler/test/parser.test.ts`

**Interfaces:**
- Consumes: `tokenize` (Task 5), `MonsoonError`, `TOO_BIG` (Task 3).
- Produces (`ast.rs`):
  - `pub struct Expr { pub line: usize, pub kind: ExprKind }` and `pub enum ExprKind { Num(f64), Text(String), Bool(bool), Name(String), Binary { op: BinOp, left: Box<Expr>, right: Box<Expr> }, Neg(Box<Expr>), Compare { op: CompareOp, left: Box<Expr>, right: Box<Expr> }, Logic { op: LogicOp, left: Box<Expr>, right: Box<Expr> }, Not(Box<Expr>), Ask(Box<Expr>), Random { from: Box<Expr>, to: Box<Expr> }, RandomItem(Box<Expr>), Round(Box<Expr>), Item { index: Box<Expr>, list: Box<Expr> }, Length(Box<Expr>), ListLit(Vec<Expr>), CallExpr { name: String, args: Vec<Expr> } }`
  - `pub enum BinOp { Add, Sub, Mul, Div }`, `pub enum CompareOp { Is, IsNot, More, Less, AtLeast, AtMost, Contains }`, `pub enum LogicOp { And, Or }`
  - `pub struct Stmt { pub line: usize, pub kind: StmtKind }` and `pub enum StmtKind { Assign { name: String, value: Expr }, Print(Expr), AskStmt(Expr), If { branches: Vec<Branch>, else_body: Option<Vec<Stmt>> }, RepeatTimes { count: Expr, body: Vec<Stmt> }, RepeatUntil { cond: Expr, body: Vec<Stmt> }, ForRange { name: String, from: Expr, to: Expr, body: Vec<Stmt> }, ForList { name: String, list: Expr, body: Vec<Stmt> }, ListAdd { value: Expr, list: Expr }, ListRemove { value: Expr, list: Expr }, Define { name: String, params: Vec<String>, body: Vec<Stmt> }, CallStmt { name: String, args: Vec<Expr>, missing_with: bool }, GiveBack(Expr), Stop, Wait(Expr) }`
  - `pub struct Branch { pub cond: Expr, pub body: Vec<Stmt> }`, `pub struct Program { pub body: Vec<Stmt> }`; all derive `Debug, Clone, PartialEq`.
- Produces (`parser.rs`): `pub fn parse(source: &str) -> Result<ast::Program, MonsoonError>`.

Limits, each checked where the parser recurses:
- D3: a number token whose `f64` parse is not finite fails on its line with `TOO_BIG`.
- D4: a `(` opening while 100 brackets are already open on the line fails with the D4 message.
- D5: a block opening when 100 blocks are already open fails with the D5 message on the block's line.
- D11: a second counter, the expression depth, goes up by one for every tree level the parser builds (each operator in a chain, each unary word such as `not` or `-`, each bracket, each nested argument or `of`). Above 200 it fails with the D11 message. Left-associative chains are parsed in a loop but still count one level per operator, because each one adds a tree level. Brackets count toward both counters; D4 is checked first, at the `(`.

- [ ] **Step 1: Port every test in `parser.test.ts`** (including the Task 1 tests), and add:

```rust
#[test]
fn a_number_too_big_to_hold() {
    let src = format!("x = 1{}", "0".repeat(400));
    assert_eq!(err_of(parse(&src)), (1, "This number got too big for Monsoon to work with.".into(), None));
}
#[test]
fn a_hundred_brackets_are_fine_but_not_more() {
    assert!(parse(&format!("print {}1{}", "(".repeat(100), ")".repeat(100))).is_ok());
    assert_eq!(err_of(parse(&format!("print {}1{}", "(".repeat(101), ")".repeat(101)))).1,
        "This line has too many brackets inside each other. Split it into smaller steps.");
}
#[test]
fn a_hundred_blocks_are_fine_but_not_more() {
    let nest = |n: usize| (0..n).map(|i| format!("{}if yes\n", "  ".repeat(i))).collect::<String>() + &format!("{}print 1", "  ".repeat(n));
    assert!(parse(&nest(100)).is_ok());
    assert_eq!(err_of(parse(&nest(101))), (101,
        "This program has too many blocks inside each other. Move some of the inner lines into a `to` block.".into(), None));
}
#[test]
fn long_chains_are_fine_up_to_the_limit() {
    assert!(parse(&format!("print 1{}", " + 1".repeat(150))).is_ok());
    let msg = "This line is too long and complicated for Monsoon. Split it into smaller steps.";
    assert_eq!(err_of(parse(&format!("print 1{}", " + 1".repeat(5000)))).1, msg);
    assert_eq!(err_of(parse(&format!("print {}yes", "not ".repeat(5000)))).1, msg);
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test parser`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `ast.rs` and `parser.rs`** by porting `parser.ts`, adding the four limits.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test parser`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/ast.rs crates/monsoon/src/parser.rs crates/monsoon/src/lib.rs crates/monsoon/tests/parser.rs
git commit -m "feat(rust): parser with nesting limits"
```

---

## Task 7: Checker

**Files:**
- Create: `crates/monsoon/src/checker.rs`, `crates/monsoon/src/compile.rs` (front-end half), `crates/monsoon/tests/checker.rs`
- Reference: `packages/compiler/src/checker.ts`, `packages/compiler/test/checker.test.ts`

**Interfaces:**
- Consumes: `ast::*`, `parse` (Task 6), `closest_word` (Task 3).
- Produces:
  - `pub struct WordInfo { pub params: Vec<String>, pub line: usize }`
  - `pub struct CheckedProgram { pub body: Vec<Stmt>, pub words: Vec<(String, WordInfo)>, pub globals: Vec<String> }` (`words` in definition order, `globals` in first-assignment order).
  - `pub fn check(program: ast::Program, source: &str) -> Result<CheckedProgram, MonsoonError>`; like the TypeScript, it rewrites a `Name` that refers to a word into `CallExpr { args: [] }`.
  - `pub fn assigned_names(body: &[Stmt]) -> Vec<String>` (unique, first-seen order; same cases as TypeScript).
  - `compile.rs`: `pub fn check_source(source: &str) -> Result<CheckedProgram, MonsoonError>` = parse then check.

`line_with` (the Try line with one word swapped) matches a whole word: the char before and after the match must not be alphanumeric or `_`; matching is ASCII case-insensitive.

- [ ] **Step 1: Port every test in `checker.test.ts`** (including the Task 1 tests, now through `check_source`), and add:

```rust
#[test]
fn names_inside_words_stay_inside() {
    let e = err_of(check_source("to setup\n    secret = 1\nsetup\nprint secret"));
    assert_eq!(e.0, 4);
}
#[test]
fn words_and_globals_are_listed_in_order() {
    let c = check_source("b = 1\na = 2\nto hi with name\n    print name\nto bye\n    print 1").unwrap();
    assert_eq!(c.globals, vec!["b", "a"]);
    assert_eq!(c.words.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), vec!["hi", "bye"]);
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test checker`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `checker.rs` and `check_source`.**

- [ ] **Step 4: Run all front-end tests**

Run: `cargo test -p monsoon --test suggest --test habits --test tokenizer --test parser --test checker`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/checker.rs crates/monsoon/src/compile.rs crates/monsoon/src/lib.rs crates/monsoon/tests/checker.rs
git commit -m "feat(rust): checker"
```

---

## Task 8: Values and number display

**Files:**
- Create: `crates/monsoon/src/value.rs`, `crates/monsoon/tests/values.rs`
- Reference: `packages/runtime/src/values.ts`, `packages/runtime/test/values.test.ts`, `same()` in `packages/runtime/src/ops.ts`

**Interfaces:**
- Produces:
  - `pub enum Value { Number(f64), Text(Rc<str>), Bool(bool), List(List) }` (`Clone, Debug`); `pub struct List(Rc<RefCell<Vec<Value>>>)` with `List::new(items: Vec<Value>) -> List`, `List::ptr_eq(&self, other: &List) -> bool`, `List::items(&self) -> std::cell::Ref<Vec<Value>>`, `List::push`, `List::remove_at`.
  - `pub fn tidy_number(n: f64) -> f64`, `pub fn format_value(v: &Value) -> String`, `pub fn same(a: &Value, b: &Value) -> bool`, `pub fn to_answer(typed: &str) -> Value`.

Number rules (they reproduce JavaScript exactly; both round **half away from zero**):
- `tidy_number(n)` (JavaScript `Number(n.toPrecision(10))`): non-finite → `n`. Otherwise take the **exact** decimal digits of `|n|` (`format!("{:.767e}", n.abs())`), round to 10 significant digits half away from zero, parse back, restore the sign.
- `format_value(Number(n))` (JavaScript `toLocaleString`): `-0` → `"0"`; a whole number with `|n| ≤ 9007199254740991` → its exact digits; otherwise take the **shortest round-trip** digits (`format!("{:e}", n.abs())`), round those to 10 significant digits half away from zero, write them positionally (never `e`), drop trailing fraction zeros, restore the sign. `∞`/`NaN` (unreachable) render as `"∞"` / `"NaN"`.
- Text compares with `trim()` + `to_lowercase()`; lists compare item by item.
- `to_answer`: trim (Unicode whitespace and U+FEFF); if the rest matches `-?[0-9]+(\.[0-9]+)?` and parses finite → `Number`, else `Text` of the **untrimmed** input.

Without recursion (D6): `format_value` and `same` walk nested lists with an explicit stack. `List`'s `Drop` also avoids recursion: when the `Rc` is unique, move the items onto a work stack and keep draining, so a list nested a million deep drops without overflowing the stack.

- [ ] **Step 1: Port every test in `values.test.ts`**, and add:

```rust
fn n(x: f64) -> String { format_value(&Value::Number(x)) }

#[test]
fn number_display_matches_milestone_one() {
    let cases: &[(f64, &str)] = &[
        (0.1 + 0.2, "0.3"), (1.0 / 3.0, "0.3333333333"), (2.0 / 3.0, "0.6666666667"), (-2.0 / 3.0, "-0.6666666667"),
        (1234567890.5, "1234567891"), (1234567889.5, "1234567890"), (-1234567890.5, "-1234567891"),
        (9007199254740991.0, "9007199254740991"), (9007199254740992.0, "9007199255000000"),
        (9223372036854775808.0, "9223372037000000000"), (1e21, "1000000000000000000000"), (1e-7, "0.0000001"),
        (123456789.123456, "123456789.1"), (0.000001234567891, "0.000001234567891"), (-0.5, "-0.5"),
        (100.0, "100"), (-0.0, "0"), (1.5511210043330986e25, "15511210040000000000000000"),
        (99999999995.0, "99999999995"), (0.99999999995, "1"), (9999999999.5, "10000000000"),
    ];
    for (x, want) in cases { assert_eq!(n(*x), *want, "{x}"); }
    assert_eq!(n(1e301), format!("1{}", "0".repeat(301)));
    assert_eq!(n(5e-324), format!("0.{}5", "0".repeat(323)));
}
#[test]
fn tidy_number_matches_to_precision() {
    for (x, want) in [(0.1 + 0.2, 0.3), (9007199254740991.0, 9007199255000000.0), (0.99999999995, 0.9999999999),
                      (99999999995.0, 100000000000.0), (1234567890.5, 1234567891.0)] {
        assert_eq!(tidy_number(x), want, "{x}");
    }
}
#[test]
fn answers_become_numbers_only_when_they_look_like_numbers() {
    assert!(matches!(to_answer(" 42 "), Value::Number(x) if x == 42.0));
    assert!(matches!(to_answer("-3.5"), Value::Number(x) if x == -3.5));
    assert!(matches!(to_answer("007"), Value::Number(x) if x == 7.0));
    assert_eq!(format_value(&to_answer("-0")), "0");
    for t in ["4 cats", "1e5", "  ", ".5"] { assert_eq!(format_value(&to_answer(t)), t); }
}
#[test]
fn nested_lists_show_flat_and_empty_lists_show_nothing() {
    let v = Value::List(List::new(vec![Value::Number(1.0), Value::List(List::new(vec![])), Value::Number(2.0)]));
    assert_eq!(format_value(&v), "1, , 2");
}
#[test]
fn a_million_deep_list_shows_compares_and_drops() {
    let mut v = Value::Number(1.0);
    for _ in 0..1_000_000 { v = Value::List(List::new(vec![v])); }
    assert_eq!(format_value(&v), "1");
    assert!(same(&v, &v.clone()));
    drop(v);
}
#[test]
fn text_compares_ignoring_capitals_and_edge_spaces() {
    assert!(same(&Value::Text(" Rainy ".into()), &Value::Text("rainy".into())));
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test values`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `value.rs`.**

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test values`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/value.rs crates/monsoon/src/lib.rs crates/monsoon/tests/values.rs
git commit -m "feat(rust): values and number display"
```

---

## Task 9: Runtime operations

**Files:**
- Create: `crates/monsoon/src/ops.rs`, `crates/monsoon/tests/ops.rs`
- Reference: `packages/runtime/src/ops.ts`, `packages/runtime/test/ops.test.ts`

**Interfaces:**
- Consumes: `Value`, `List`, `tidy_number`, `format_value`, `same` (Task 8); `MonsoonError`, `TOO_BIG` (Task 3).
- Produces, each returning `Result<_, MonsoonError>` with the TypeScript message for that operation. `label: Option<&str>` is `Some(name)` when the list expression is a plain name, else `None` (TypeScript's `'the list'`):
  - `add, sub, mul, div(a: &Value, b: &Value, line) -> Result<Value>`; `neg(a, line)`
  - `is(a, b) -> bool`, `is_not(a, b) -> bool`; `more, less, at_least, at_most(a, b, line) -> Result<bool>`; `contains(a, b, line) -> Result<bool>`
  - `yes_no(v: &Value, keyword: &str, line) -> Result<bool>`
  - `item(list, index, line, label) -> Result<Value>`; `length(v, line) -> Result<f64>` (graphemes via `unicode_segmentation::UnicodeSegmentation::graphemes(s, true)`)
  - `list_add(value: &Value, list: &Value, line, label) -> Result<()>`; `list_remove(value, list, line, label) -> Result<()>`; `iter_snapshot(list, line, label) -> Result<Vec<Value>>`
  - `random(a, b, line, r: f64) -> Result<f64>`; `random_item(list, line, label, r: f64) -> Result<Value>` (`r` is the host's number in `[0,1)`)
  - `round(v, line) -> Result<f64>` (JavaScript `Math.round`: `let f = x.floor(); if x - f >= 0.5 { f + 1.0 } else { f }`)
  - `times(n, line) -> Result<f64>`; `range_bounds(from, to, line) -> Result<(f64, f64)>`; `wait_seconds(v, line) -> Result<f64>`
  - `pub const LIST_IN_ITSELF: &str = "A list can't be put inside itself.";`

D2: `list_add` fails with `LIST_IN_ITSELF` when the target list is the value itself or is reachable from it through nested lists (walk with an explicit stack, comparing with `List::ptr_eq`).

- [ ] **Step 1: Port every test in `ops.test.ts`**, and add:

```rust
#[test]
fn a_list_cant_be_put_inside_itself() {
    let a = Value::List(List::new(vec![Value::Number(1.0)]));
    assert_eq!(err_of(list_add(&a, &a, 3, Some("a"))), (3, "A list can't be put inside itself.".into(), None));
    let b = Value::List(List::new(vec![a.clone()]));
    assert_eq!(err_of(list_add(&b, &a, 4, Some("a"))).1, "A list can't be put inside itself.");
}
#[test]
fn length_counts_letters_a_reader_sees() {
    for (t, want) in [("☔", 1.0), ("👍🏽", 1.0), ("café", 4.0), ("cafe\u{301}", 4.0), ("", 0.0)] {
        assert_eq!(length(&Value::Text(t.into()), 1).unwrap(), want, "{t}");
    }
}
#[test]
fn round_matches_javascript() {
    for (x, want) in [(2.5, 3.0), (-2.5, -2.0), (0.49999999999999994, 0.0), (-0.4, 0.0), (1.5, 2.0)] {
        assert_eq!(round(&Value::Number(x), 1).unwrap(), want, "{x}");
    }
}
#[test]
fn random_uses_the_hosts_number() {
    assert_eq!(random(&Value::Number(1.0), &Value::Number(6.0), 1, 0.0).unwrap(), 1.0);
    assert_eq!(random(&Value::Number(6.0), &Value::Number(1.0), 1, 0.999).unwrap(), 6.0);
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test ops`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `ops.rs`.**

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test ops --test values`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/ops.rs crates/monsoon/src/lib.rs crates/monsoon/tests/ops.rs
git commit -m "feat(rust): runtime operations"
```

---

## Task 10: Bytecode, the bytecode compiler and the listing

**Files:**
- Create: `crates/monsoon/src/bytecode.rs`, `crates/monsoon/tests/bytecode.rs`
- Modify: `crates/monsoon/src/compile.rs` (add `compile`)
- Reference: `packages/compiler/src/js/generate.ts` (what each statement and expression does, in which order, with which line)

**Interfaces:**
- Consumes: `CheckedProgram`, `assigned_names`, `check_source` (Task 7); `Value` (Task 8); `OUR_BUG` (Task 3).
- Produces:
  - `pub enum Slot { Global(u32), Local(u32) }`
  - `pub enum Op` with exactly the instructions in the table below (`Debug, Clone, PartialEq`).
  - `pub struct Chunk { pub name: String, pub params: Vec<String>, pub code: Vec<Op>, pub lines: Vec<usize>, pub constants: Vec<Value>, pub local_names: Vec<String> }` (`code.len() == lines.len()`).
  - `pub struct Program { pub main: Chunk, pub words: Vec<Chunk>, pub global_names: Vec<String> }`
  - `pub fn listing(program: &Program) -> String`
  - `compile.rs`: `pub fn compile(source: &str) -> Result<bytecode::Program, MonsoonError>`; it runs `check_source` then the bytecode compiler inside `std::panic::catch_unwind`, and a panic becomes `MonsoonError::new(1, OUR_BUG)`.

Instructions (listing text in the middle column; `<label>` is the list's name when the list expression is a plain name, and is left out otherwise):

| Op | Listing | Effect |
|---|---|---|
| `Constant(u32)` | `number 2` / `text "Hi"` | push a constant |
| `Bool(bool)` | `yes` / `no` | push |
| `MakeList(u32)` | `make list 3` | pop n values (in order), push a new list |
| `Get(Slot)` | `get score` | push; an empty slot fails with the TypeScript `need` message and Try |
| `Set(Slot)` | `set score` | pop into the slot |
| `Drop` | `drop` | pop |
| `Plus` `Minus` `Times` `Divide` `Negate` | `plus` `minus` `times` `divide` `negate` | ops `add` `sub` `mul` `div` `neg` |
| `Is` `IsNot` `More` `Less` `AtLeast` `AtMost` `Contains` | `is` `is not` `is more than` `is less than` `is at least` `is at most` `contains` | comparisons |
| `NeedYesNo(Check)` | `need yes/no for "if"` | `yes_no` on the top value, which stays; `Check` is one of `if`, `repeat until`, `and`, `or`, `not` |
| `Not` | `not` | flip a yes/no |
| `Jump(u32)` | `jump to 9` | |
| `JumpIfNo(u32)` | `if no, jump to 9` | pop a yes/no |
| `Ask` | `ask` | pop the prompt; the VM pauses with `Step::Ask`; the answer is pushed on resume |
| `Print` | `print` | pop, show `format_value` |
| `Random` | `random` | pop to, from |
| `RandomItem(Option<u32>)` | `random item of <label>` | |
| `Round` | `round` | |
| `Item(Option<u32>)` | `item of <label>` | pop index, then list (the list is evaluated first, as TypeScript) |
| `Length` | `length of` | |
| `ListAdd(Option<u32>)` | `add to <label>` | pop list, then value (value evaluated first) |
| `ListRemove(Option<u32>)` | `remove from <label>` | same order |
| `RepeatStart` | `repeat-start` | replace the count with `times(count)` |
| `RepeatNext(u32)` | `repeat-next, done: jump to 9` | count 0 → pop and jump; else count − 1 |
| `CountStart` | `count-start` | pop to, from; push from, to (validated by `range_bounds`) |
| `CountNext(Slot, u32)` | `count-next n, done: jump to 9` | past the end → pop both and jump; else set the slot and step toward `to` by 1 |
| `ListStart(Option<u32>)` | `list-start <label>` | pop list, push a snapshot list and index 0 |
| `ListNext(Slot, u32)` | `list-next n, done: jump to 9` | past the end → pop both and jump; else set the slot, index + 1 |
| `Call(u32, u32)` | `call greet` | call word i with n arguments; the result is ignored |
| `CallForValue(u32, u32)` | `call greet for a value` | as `Call`; the word must give back a value (else R15 on this line) |
| `GiveBack` | `give back` | pop, return to the caller |
| `EndWord` | `end of word` | return with no value |
| `Stop` | `stop` | the program finishes |
| `Wait` | `wait` | pop seconds (`wait_seconds`), pause with `Step::Wait` |
| `End` | `end` | main finishes |

Compiling rules:
- Each instruction's line is the line TypeScript passes for that operation (`e.line` for expressions, `b.cond.line` for `if`/`else if` checks, `s.line` for statements and loop starts). `Jump` back to a loop head, and loop-next instructions, use the loop statement's line. `End`/`EndWord` use the line of the chunk's last statement, or 1 if it has none.
- `and`: left, `NeedYesNo(and)`, `JumpIfNo(F)`, right, `NeedYesNo(and)`, `Jump(E)`, F: `Bool(false)`, E:. `or` is the mirror image (`Not` + `JumpIfNo`, or an equivalent pair; keep the listing readable).
- `AskStmt` is `Ask` then `Drop`.
- Globals: `CheckedProgram.globals` in order → `Global(i)`. In a word: params are `Local(0..k)`, then `assigned_names(body)` minus globals minus params; any other name is a global (TypeScript's scoping).
- Words compile first, in definition order; `Define` statements emit nothing in main.

Listing format: chunks in order main, then each word; each chunk starts with a header line (`main`, or `to greet` / `to greet with name, age`), then one line per instruction formatted `format!("{:>6}  line {:<4} {}", index_from_1, line, text)`; chunks are separated by one blank line; the listing ends with a newline. Jump targets are shown as 1-based instruction numbers.

- [ ] **Step 1: Write the failing tests** (`tests/bytecode.rs`)

```rust
#[test]
fn hello_listing_is_pinned() {
    let src = "# Your first Monsoon program\nprint \"Hello, world!\"\n\nrepeat 2 times\n    print \"Keep going!\"\n";
    assert_eq!(listing(&compile(src).unwrap()), "\
main
     1  line 2    text \"Hello, world!\"
     2  line 2    print
     3  line 4    number 2
     4  line 4    repeat-start
     5  line 4    repeat-next, done: jump to 9
     6  line 5    text \"Keep going!\"
     7  line 5    print
     8  line 4    jump to 5
     9  line 4    end
");
}
#[test]
fn words_are_listed_after_main() {
    let text = listing(&compile("to greet with name\n    print \"Hi \" + name\ngreet with \"Asha\"").unwrap());
    assert!(text.starts_with("main\n"));
    assert!(text.contains("\n\nto greet with name\n"));
    assert!(text.contains("call greet"));
    assert!(text.contains("end of word"));
}
#[test]
fn the_listing_is_the_same_every_time() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/rock-paper-scissors.mon")).unwrap();
    assert_eq!(listing(&compile(&src).unwrap()), listing(&compile(&src).unwrap()));
}
#[test]
fn compile_gives_the_same_errors_as_check() {
    for src in ["shw 1", "x = ", "print y", "café = 1"] {
        assert_eq!(compile(src).err(), check_source(src).err(), "{src}");
    }
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test bytecode`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `bytecode.rs` and `compile`.**

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test bytecode`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/bytecode.rs crates/monsoon/src/compile.rs crates/monsoon/src/lib.rs crates/monsoon/tests/bytecode.rs
git commit -m "feat(rust): bytecode and bytecode compiler"
```

---

## Task 11: The VM, hosts and the golden examples

**Files:**
- Create: `crates/monsoon/src/vm.rs`, `crates/monsoon/src/host.rs`, `crates/monsoon/tests/vm.rs`, `crates/monsoon/tests/examples.rs`
- Modify: `crates/monsoon/tests/common/mod.rs` (add `run_src`, `read_expected`)
- Reference: `packages/runtime/src/run.ts`, `packages/runtime/src/hosts/scripted.ts`, `packages/runtime/test/run.test.ts`, `packages/compiler/test/generate.test.ts`, `test/examples.test.ts`

**Interfaces:**
- Consumes: `bytecode::*`, `compile` (Task 10); `ops::*` (Task 9); `value::*` (Task 8); `RUNAWAY`, `OUR_BUG` (Task 3).
- Produces:
  - `pub trait Host { fn show(&mut self, text: &str); fn ask(&mut self, prompt: &str) -> Option<String>; fn sleep(&mut self, seconds: f64); fn random(&mut self) -> f64; }` (`ask` returns `None` when input has ended).
  - `pub struct ScriptedHost { pub transcript: Vec<String>, pub slept: Vec<f64>, .. }`, `ScriptedHost::new(answers: &[&str])`; `show` records the text; `ask` records `"? {prompt} → {answer}"` or returns `None` when no answers are left; `sleep` records seconds and returns at once; `random` returns `0.0`.
  - `pub enum Step { Finished, Ask(String), Wait(f64), Error(MonsoonError), SliceUsed }`
  - `pub struct Vm<'p>`; `Vm::new(program: &'p Program) -> Vm<'p>`; `fn run(&mut self, host: &mut dyn Host, budget: usize) -> Step` (uses only `host.show` and `host.random`); `fn answer(&mut self, typed: &str)` (pushes `to_answer(typed)`).
  - `pub enum RunResult { Finished, Stopped, Error(MonsoonError) }` (`Debug, PartialEq`); `pub fn run_program(program: &Program, host: &mut dyn Host) -> RunResult`: slices of 10,000 instructions; `Ask` → `host.ask` (`None` → `Stopped`); `Wait` → `host.sleep`.
  - `pub const MAX_FRAMES: usize = 10_000;`
  - tests: `common::run_src(src: &str, answers: &[&str]) -> (Vec<String>, RunResult)`; `common::read_expected(path: &Path) -> (Vec<String>, Vec<String>)` (answers, transcript), a hand-written reader for these JSON files (objects, arrays, strings with all JSON escapes including `\uXXXX` surrogate pairs, whitespace including `\r\n`).

VM rules:
- Frames live on a `Vec` in the VM, never on Rust's stack. A call that would make the frame count exceed `MAX_FRAMES` (main counts as one) fails with `RUNAWAY` on the call instruction's line.
- `Vm::run` wraps its loop in `catch_unwind(AssertUnwindSafe(..))`; a panic becomes `Step::Error(MonsoonError::new(current_line, OUR_BUG))` and the VM refuses to run again (it returns that same error).
- A word's locals start empty on every call.

- [ ] **Step 1: Write the failing tests**

`tests/examples.rs`: port `test/examples.test.ts`: at least 9 `examples/*.mon`, each with `examples/expected/<name>.json`; each runs with `ScriptedHost::new(answers)` and must give `RunResult::Finished` and exactly the transcript.

`tests/vm.rs`: port every test in `run.test.ts` and `generate.test.ts` as `run_src` programs (skip the JavaScript-only ones: "names that are JavaScript keywords" becomes "names like `function` and `let` run"; "names with any letters" becomes the D1 error; "loops give the host a turn" becomes `slices_end_and_resume`), and add:

```rust
#[test]
fn runaway_recursion_is_r8_on_the_call_line() {
    let (_, r) = run_src("to forever\n    print 1\n    forever\nforever", &[]);
    assert_eq!(r, RunResult::Error(MonsoonError::new(3, RUNAWAY)));
}
#[test]
fn deep_but_finite_recursion_works() {
    let src = "to down with n\n    if n is more than 0\n        down with n - 1\n    else\n        print \"bottom\"\ndown with 9000";
    assert_eq!(run_src(src, &[]), (vec!["bottom".to_string()], RunResult::Finished));
}
#[test]
fn input_ending_during_ask_stops_quietly() {
    assert_eq!(run_src("name = ask \"Name?\"\nprint name", &[]).1, RunResult::Stopped);
}
#[test]
fn a_list_inside_itself_is_a_runtime_error() {
    assert_eq!(run_src("a = list 1, 2\nadd a to a", &[]).1, RunResult::Error(MonsoonError::new(2, "A list can't be put inside itself.")));
}
#[test]
fn a_hundred_thousand_deep_list_prints() {
    let src = "a = list 1\nrepeat 100000 times\n    a = list a\nprint a\nprint a is a";
    assert_eq!(run_src(src, &[]).0, vec!["1", "yes"]);
}
#[test]
fn wait_asks_the_host_to_sleep() {
    let program = compile("wait 0.5 seconds\nprint 1").unwrap();
    let mut host = ScriptedHost::new(&[]);
    assert_eq!(run_program(&program, &mut host), RunResult::Finished);
    assert_eq!(host.slept, vec![0.5]);
}
#[test]
fn slices_end_and_resume() {
    let program = compile("repeat 100000 times\n    x = 1\nprint \"done\"").unwrap();
    let mut vm = Vm::new(&program);
    let mut host = ScriptedHost::new(&[]);
    assert!(matches!(vm.run(&mut host, 100), Step::SliceUsed));
    loop { match vm.run(&mut host, 10_000) { Step::SliceUsed => continue, Step::Finished => break, s => panic!("{s:?}") } }
    assert_eq!(host.transcript, vec!["done"]);
}
#[test]
fn emoji_and_accents_print_compare_and_count() {
    let src = "t = \"Café ☔\"\nprint t\nprint t is \"  café ☔ \"\nprint length of t";
    assert_eq!(run_src(src, &[]).0, vec!["Café ☔", "yes", "6"]);
}
```

In `src/vm.rs`, a unit test for the last line of defence:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::{Chunk, Op, Program, Slot};
    use crate::errors::{MonsoonError, OUR_BUG};
    use crate::host::ScriptedHost;

    #[test]
    fn a_vm_bug_shows_r9_not_a_panic() {
        // Reading a global slot that doesn't exist makes the VM index out of bounds.
        let main = Chunk { name: "main".into(), params: vec![], code: vec![Op::Get(Slot::Global(5)), Op::End],
                           lines: vec![7, 7], constants: vec![], local_names: vec![] };
        let program = Program { main, words: vec![], global_names: vec![] };
        let mut vm = Vm::new(&program);
        let mut host = ScriptedHost::new(&[]);
        let want = MonsoonError::new(7, OUR_BUG);
        assert!(matches!(vm.run(&mut host, 100), Step::Error(e) if e == want));
        assert!(matches!(vm.run(&mut host, 100), Step::Error(e) if e == want));
    }
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test vm --test examples`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `host.rs` and `vm.rs`.**

- [ ] **Step 4: Run every test so far**

Run: `cargo test -p monsoon`
Expected: PASS, including every golden example.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/vm.rs crates/monsoon/src/host.rs crates/monsoon/src/lib.rs crates/monsoon/tests
git commit -m "feat(rust): Monsoon VM; all examples pass"
```

---

## Task 12: No-panic check and every message pinned

**Files:**
- Create: `crates/monsoon/tests/no_panic.rs`, `crates/monsoon/tests/messages.rs`
- Reference: "Error catalogue" in `docs/superpowers/plans/2026-12-05-monsoon-1-text-language-and-cli.md:41-92` (T1–T4, H1–H8, P1–P11, C1–C6, R1–R16), as changed by milestone-1 rulings in the TypeScript code (the code wins) and by Task 1 (H1 removed; `print`/`else` wording)

**Interfaces:**
- Consumes: `compile`, `Vm`, `Step`, `ScriptedHost` (Tasks 10–11).

- [ ] **Step 1: Write the test**

- A xorshift64 generator with a fixed seed (print the seed and the failing source on failure).
- `random_token_soup`: 5,000 sources, each 1–40 pieces drawn from: every keyword, names (`x`, `score`, `a_1`), numbers (`0`, `7`, `2.5`, `99999999999999999999`), texts (`"hi"`, `"☔"`, `""`), symbols (`+ - * / ( ) , =`), `\n`, `\n    `, `#`, `café`, `"unclosed`, `\u{200b}`, `\r`.
- `random_small_programs`: 2,000 programs of 1–12 lines built from statement templates (`x = <e>`, `print <e>`, `if <e>`/`else` with an indented body, `repeat <e> times`, `for each n from <e> to <e>`, `add <e> to xs`, `to w with a` + body + `w with <e>`, `give back <e>`, `wait 0`, `stop`) over expressions (numbers, names, `ask "?"`, `list 1, 2`, `item 1 of xs`, `length of <e>`, `random 1 to 3`, `<e> + <e>`, `not <e>`).
- For each source: `std::panic::catch_unwind(|| { if let Ok(p) = compile(src) { drive a Vm for at most 50 slices of 1,000 instructions, answering every Ask with "1" and ignoring Wait } })` must be `Ok`. A `Step::Error` is fine; only a panic fails.

- [ ] **Step 2: Run it**

Run: `cargo test -p monsoon --test no_panic --release`
Expected: PASS. If it finds a panic, fix the cause in the owning module with a regression test in that module's test file first (red, then green), and ledger it.

- [ ] **Step 3: Pin every message**

For each catalogue code, and for each message string in `tokenizer.rs`, `habits.rs`, `parser.rs`, `checker.rs`, `ops.rs`, `vm.rs` and `cli.rs`, find a Rust test that asserts the full message (and `Try:` line, if any). For each one with no test, add one to `tests/messages.rs`, named after its code (`t3_…`, `p7_…`, `r14_…`), running a Monsoon program through `compile` or `run_src` and asserting `(line, message, try)` exactly as the TypeScript code produces it. Also add one test each for D2–D5, D9–D11 if not already pinned.

Run: `cargo test -p monsoon --test messages`
Expected: PASS. (These tests describe code that already exists, so they may pass at once. Check one by changing a word in its expected text and watching it fail.)

- [ ] **Step 4: Commit**

```bash
git add crates/monsoon/tests/no_panic.rs crates/monsoon/tests/messages.rs
git commit -m "test(rust): random programs never panic, and every message is pinned"
```

---

## Task 13: The `monsoon` program (library side)

**Files:**
- Create: `crates/monsoon/src/cli.rs`, `crates/monsoon/tests/cli.rs`
- Reference: `packages/cli/src/main.ts`, `packages/cli/test/main.test.ts`

**Interfaces:**
- Consumes: `compile`, `check_source` (Tasks 7, 10); `listing` (Task 10); `run_program`, `RunResult`, `Host`, `ScriptedHost` (Task 11); `format_error` (Task 3).
- Produces:
  - `pub const USAGE: &str` — exactly:
    ```
    Monsoon — a programming language for first-time coders

      monsoon run <file.mon>        run a program
      monsoon check <file.mon>      look for mistakes without running
      monsoon bytecode <file.mon>   show the bytecode Monsoon makes
    ```
    (no trailing newline; `out`/`err` add one).
  - `pub enum FileRead { Text(String), Missing, Unreadable }`
  - `pub trait CliIo { fn out(&mut self, text: &str); fn err(&mut self, text: &str); fn read_file(&mut self, path: &str) -> FileRead; fn host(&mut self) -> &mut dyn Host; }`
  - `pub fn main_with(args: &[String], io: &mut dyn CliIo) -> i32`

Behaviour (as `main.ts`, plus `bytecode`): no args / `help` / `--help` → `USAGE` on out, 0. `--version` → `env!("CARGO_PKG_VERSION")`, 0. An unknown command or a missing file argument → `USAGE` on err, 1. `Missing` → ``Can't find <file>. Check the file name and the folder you're in.`` on err, 1. `Unreadable` → the D10 message, 1. A compile error → `format_error` on err, 1. `check` → `No problems found in <file>.`, 0. `bytecode` → `listing` without its final newline on out, 0. `run` → `Finished`/`Stopped` 0, `Error` → `format_error` on err, 1.

- [ ] **Step 1: Port every test in `main.test.ts`** with a `FakeIo` (files map, out/err vectors, a `ScriptedHost`), using `print`, and the new `USAGE`; add:

```rust
#[test]
fn bytecode_prints_the_listing() {
    let mut io = FakeIo::new(&[("hello.mon", "print 1")], &[]);
    assert_eq!(main_with(&args(&["bytecode", "hello.mon"]), &mut io), 0);
    assert_eq!(io.out, vec!["main\n     1  line 1    number 1\n     2  line 1    print\n     3  line 1    end"]);
}
#[test]
fn bytecode_with_a_mistake_gives_the_check_error() {
    let mut io = FakeIo::new(&[("bad.mon", "shw 1")], &[]);
    assert_eq!(main_with(&args(&["bytecode", "bad.mon"]), &mut io), 1);
    assert!(io.err[0].starts_with("Line 1: `shw` isn't a Monsoon word."));
}
#[test]
fn an_unreadable_file_is_d10() {
    let mut io = FakeIo::with_unreadable("secret.mon");
    assert_eq!(main_with(&args(&["run", "secret.mon"]), &mut io), 1);
    assert_eq!(io.err, vec!["Can't open secret.mon. Check that it's a file you're allowed to read."]);
}
#[test]
fn input_ending_exits_zero_quietly() {
    let mut io = FakeIo::new(&[("ask.mon", "x = ask \"Name?\"\nprint x")], &[]);
    assert_eq!(main_with(&args(&["run", "ask.mon"]), &mut io), 0);
    assert!(io.err.is_empty());
}
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test cli`
Expected: FAIL to compile.

- [ ] **Step 3: Implement `cli.rs`.**

- [ ] **Step 4: Run the tests**

Run: `cargo test -p monsoon --test cli`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/cli.rs crates/monsoon/src/lib.rs crates/monsoon/tests/cli.rs
git commit -m "feat(rust): monsoon run, check and bytecode"
```

---

## Task 14: The terminal and the real `monsoon` binary

**Files:**
- Create: `crates/monsoon/src/terminal.rs`, `crates/monsoon/tests/cli_process.rs`
- Modify: `crates/monsoon/src/main.rs`
- Reference: `packages/runtime/src/hosts/terminal.ts`, `packages/cli/bin/monsoon.js`

**Interfaces:**
- Consumes: `main_with`, `CliIo`, `FileRead` (Task 13); `Host` (Task 11).
- Produces:
  - `pub struct TerminalHost` implementing `Host`: `show` writes `text\n` to stdout; `ask` writes `"{prompt} "`, **flushes**, reads one line as bytes (`read_until(b'\n')`), 0 bytes → `None`, removes one trailing `\n` then one `\r`, converts with `String::from_utf8_lossy`; `sleep` uses `std::thread::sleep(sleep_duration(s))`; `random` is xorshift64* seeded from the system clock, returning `(x >> 11) as f64 / (1u64 << 53) as f64`. A write that fails with `BrokenPipe` ends the process with exit code 0 at once; other write errors are ignored.
  - `pub fn sleep_duration(seconds: f64) -> std::time::Duration` = `Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX)`.
- `main.rs`: install a panic hook that prints nothing; run `main_with(std::env::args().skip(1)…, &mut RealIo)` on a thread built with a 64 MiB stack; exit with its code. `RealIo::read_file`: `NotFound` or a directory → `Missing`; any other error → `Unreadable`; bytes → `from_utf8_lossy`. `out`/`err` write a line and ignore errors (except `BrokenPipe` on stdout, as above).

- [ ] **Step 1: Write the failing tests** (`tests/cli_process.rs`, running `env!("CARGO_BIN_EXE_monsoon")`; temporary files go in `std::env::temp_dir()` with unique names), and a unit test in `terminal.rs`:

```rust
#[test] fn runs_hello_example()            // run ../../examples/hello.mon → stdout "Hello, world!\nKeep going!\nKeep going!\n", exit 0
#[test] fn version_and_usage()             // --version → "0.1.0\n"; no args → USAGE + "\n" on stdout, 0; "fly" → USAGE on stderr, 1
#[test] fn a_missing_file()                // stderr "Can't find nope.mon. Check the file name and the folder you're in.\n", exit 1
#[test] fn a_folder_is_not_found()         // run <temp dir path> → the same "Can't find" line, exit 1
#[cfg(unix)] #[test] fn unreadable_file_is_d10()   // chmod 000 a temp file (skip if running as root) → D10 line, exit 1
#[test] fn prompt_is_flushed_before_reading()     // stdin "Asha\n" to `name = ask "Name?"` + `print "Hi " + name` → stdout exactly "Name? Hi Asha\n"
#[test] fn crlf_answer_is_a_number()       // stdin "8\r\n" to `n = ask "N?"` + `print n + 1` → stdout "N? 9\n"
#[test] fn invalid_utf8_answer_is_text()   // stdin b"\xff\n" to `t = ask "T?"` + `print length of t` → "T? 1\n", exit 0
#[test] fn invalid_utf8_source_reports_symbol()  // file bytes b"print 1 \xff" → stderr "Line 1: Monsoon doesn't use the symbol `\u{fffd}`.\n", exit 1
#[test] fn input_ending_stops_quietly()    // a program that keeps asking, stdin "hello\n" then closed → exit 0, stderr empty
#[test] fn closed_stdout_ends_quietly()    // `repeat until no` + `print "x"`; read one line from stdout, drop the pipe; process ends within 5 s, exit code 0, stderr has no "panicked"
#[test] fn a_runtime_error_exits_one()     // `print 1 / 0` → stderr "Line 1: You can't divide by zero.\n", exit 1
#[test] fn bytecode_command_prints_listing()      // bytecode examples/hello.mon → stdout equals the Task 10 pinned listing, exit 0
#[test] fn nothing_ever_mentions_panicked() // run each program above; no stderr contains "panicked" or "RUST_BACKTRACE"

// src/terminal.rs
#[cfg(test)] mod tests { #[test] fn sleep_duration_saturates() {
    assert_eq!(sleep_duration(0.5), Duration::from_millis(500));
    assert_eq!(sleep_duration(1e20), Duration::MAX);
    assert_eq!(sleep_duration(f64::MAX), Duration::MAX);
} }
```

- [ ] **Step 2: Run them to make sure they fail**

Run: `cargo test -p monsoon --test cli_process`
Expected: FAIL (the binary does nothing yet).

- [ ] **Step 3: Implement `terminal.rs` and `main.rs`.**

- [ ] **Step 4: Run the whole suite and try it by hand**

Run: `cargo test -p monsoon && cargo run -q -- run examples/weather.mon <<< "sunny"`
Expected: all tests PASS; the program prints `Is it rainy or sunny? Wear a cap 😎` and `An emoji counts as 1 letter`.

- [ ] **Step 5: Commit**

```bash
git add crates/monsoon/src/terminal.rs crates/monsoon/src/main.rs crates/monsoon/tests/cli_process.rs
git commit -m "feat(rust): the monsoon program in the terminal"
```

---

## Task 15: Tests on Windows, macOS and Linux

**Files:**
- Create: `.github/workflows/test.yml`, `.gitattributes`

- [ ] **Step 1: Write the workflow**

- `.gitattributes`: `* text=auto eol=lf` (so Windows checkouts keep the shared `.mon` and `.json` files byte-identical).
- `test.yml`: on `push` (all branches) and `pull_request`; job `test`, `strategy.matrix.os: [ubuntu-latest, macos-latest, windows-latest]`, `fail-fast: false`; steps: `actions/checkout@v4`; `rustup toolchain install stable --profile minimal && rustup default stable`; `cargo test --locked --workspace`. No third-party actions.

- [ ] **Step 2: Push the branch and watch the run**

```bash
git add .gitattributes .github/workflows/test.yml
git commit -m "ci: run the Rust tests on Windows, macOS and Linux"
git push -u origin rust-vm
gh run watch "$(gh run list --branch rust-vm --workflow test.yml --commit "$(git rev-parse HEAD)" --limit 1 --json databaseId -q '.[0].databaseId')" --exit-status
```

Expected: all three jobs succeed. A failure that only happens on one system is fixed with a test that reproduces it (red on that system in CI, green after), then pushed again.

---

## Task 16: Release builds and the one-line installers

**Files:**
- Create: `.github/workflows/release.yml`, `install.sh`, `install.ps1`

**`install.sh`** (POSIX `sh`, `set -eu`), behaviour:
- `fail()` prints one sentence to stderr and exits 1. Messages: no `curl` → `Monsoon's installer needs curl. Install curl, then run this again.`; unsupported system → `Monsoon doesn't have a version for this computer yet ($os $arch).`; no release found → `Couldn't find a Monsoon release to download.`; download or unpack fails → `Couldn't download Monsoon. Check your internet connection and try again.`
- Target from `uname -s`/`uname -m`: Darwin + arm64/aarch64 → `aarch64-apple-darwin`; Darwin + x86_64 → `x86_64-apple-darwin`; Linux + x86_64/amd64 → `x86_64-unknown-linux-gnu`.
- Version: `$MONSOON_VERSION` if set; else the last path part of `curl -fsSL -o /dev/null -w '%{url_effective}' https://github.com/Sambit1110/monsoon/releases/latest` (if that part is `latest` or `releases`, fail "no release").
- Download `https://github.com/Sambit1110/monsoon/releases/download/$version/monsoon-$version-$target.tar.gz` into `mktemp -d`, unpack, move `monsoon` to `$HOME/.monsoon/bin/monsoon`, `chmod +x`. Running it again replaces the file.
- PATH: the line `export PATH="$HOME/.monsoon/bin:$PATH"` is appended once (only if not already present) to `~/.zshrc` for zsh, `~/.bashrc` and (if it exists) `~/.bash_profile` for bash, else `~/.profile`.
- Last line printed: `Monsoon $version is installed. Open a new terminal and type: monsoon --version`

**`install.ps1`**, behaviour:
- `param([string]$Version = $env:MONSOON_VERSION)`; all work inside a function, so a failure prints one red sentence and **returns** (never `exit`, which would close the user's window under `irm | iex`). Same failure sentences as `install.sh`.
- TLS 1.2 on, `Invoke-WebRequest -UseBasicParsing` (Windows PowerShell 5.1 works too).
- Version: `$Version`, else `(Invoke-RestMethod https://api.github.com/repos/Sambit1110/monsoon/releases/latest).tag_name`.
- Download `monsoon-$Version-x86_64-pc-windows-msvc.zip` to a temp folder, `Expand-Archive`, copy `monsoon.exe` to `$env:LOCALAPPDATA\Monsoon\bin`.
- Add that folder to the user PATH (`[Environment]::SetEnvironmentVariable('Path', …, 'User')`) only if absent, and to `$env:Path` for this session.
- Last line: `Monsoon $Version is installed. Open a new terminal and type: monsoon --version`

**`release.yml`**, on `push` of tags matching `'[0-9]*.[0-9]*.[0-9]*'`, `permissions: contents: write`, workflow-level `env: TAG: ${{ github.ref_name }}` and `GH_TOKEN: ${{ github.token }}`:
1. `build`, matrix of (target, os): (`x86_64-pc-windows-msvc`, `windows-latest`), (`aarch64-apple-darwin`, `macos-latest`), (`x86_64-apple-darwin`, `macos-latest`), (`x86_64-unknown-linux-gnu`, `ubuntu-22.04`). Steps: checkout; **version check** — the tag must equal the `version` in `crates/monsoon/Cargo.toml`, or start with that version followed by `-test.`, else fail; `rustup target add $target`; `cargo build --release --locked --target $target`; package `monsoon-$TAG-$target.tar.gz` (binary `monsoon` at the archive root; `tar -czf … -C target/$target/release monsoon`) or `.zip` with `monsoon.exe` (`Compress-Archive`); `actions/upload-artifact@v4`.
2. `release` (needs build): `actions/download-artifact@v4`; `gh release create "$TAG" <files> --title "Monsoon $TAG" --notes "…"`, adding `--prerelease --latest=false` when the tag contains `-test.`.
3. `install-test` (needs release), matrix `[ubuntu-latest, macos-latest, windows-latest]`: checkout the tag; on Mac/Linux `MONSOON_VERSION="$TAG" sh install.sh`, then `"$HOME/.monsoon/bin/monsoon" --version` and `"$HOME/.monsoon/bin/monsoon" run examples/hello.mon`; on Windows (pwsh) `./install.ps1 -Version $env:TAG`, then the same two commands with `"$env:LOCALAPPDATA\Monsoon\bin\monsoon.exe"`. The job fails if the binary is missing or either command fails.

- [ ] **Step 1: Check the scripts parse**

Run: `sh -n install.sh && pwsh -NoProfile -Command '$null = [scriptblock]::Create((Get-Content -Raw install.ps1))' 2>/dev/null || echo "pwsh not installed: parse check runs in CI"`
Expected: no syntax errors.

- [ ] **Step 2: Commit, push, and cut the first test pre-release**

```bash
git add install.sh install.ps1 .github/workflows/release.yml
git commit -m "feat: release builds and one-line installers"
git push origin rust-vm
git tag 0.1.0-test.1 && git push origin 0.1.0-test.1
gh run watch "$(gh run list --workflow release.yml --event push --limit 1 --json databaseId -q '.[0].databaseId')" --exit-status
```

Expected: build, release and all three install-test jobs succeed; `gh release view 0.1.0-test.1 --json isPrerelease,assets -q '.isPrerelease, (.assets | length)'` prints `true` and `4`; `gh release view --json tagName` does not show `0.1.0-test.1` as latest. A fix after a failure goes out as `0.1.0-test.2`, and so on.

- [ ] **Step 3: Install on this Mac without touching the real home folder**

Run: `T=$(mktemp -d) && HOME=$T SHELL=/bin/zsh MONSOON_VERSION=0.1.0-test.1 sh install.sh && $T/.monsoon/bin/monsoon --version && grep -c monsoon $T/.zshrc && HOME=$T SHELL=/bin/zsh MONSOON_VERSION=0.1.0-test.1 sh install.sh >/dev/null && grep -c monsoon $T/.zshrc`
Expected: `0.1.0`, then `1`, then `1` again (the PATH line is added only once).

---

## Task 17: Remove TypeScript, update the docs

**Files:**
- Delete: `packages/`, `test/`, `package.json`, `package-lock.json`, `tsconfig.base.json`, `vitest.config.ts` (and local `node_modules/`)
- Modify: `README.md` ("Try it"), `.gitignore` (drop Node entries), `docs/superpowers/specs/2026-12-05-monsoon-vm-design.md` (D10, D11 rows in section 7)

- [ ] **Step 1: Delete the TypeScript side and check nothing else needs it**

Run: `git rm -r -q packages test package.json package-lock.json tsconfig.base.json vitest.config.ts && rm -rf node_modules && grep -rIl --exclude-dir=target --exclude-dir=.git -e "npm " -e "node " -e "vitest" -e "namaste" -e "otherwise" . | grep -v "^./docs/superpowers/"`
Expected: only `README.md` (if anything) is listed; it is fixed in Step 2.

- [ ] **Step 2: Rewrite README "Try it"**

The section shows the two install lines (spec 5.1), then `monsoon run examples/hello.mon`, `monsoon check examples/quiz.mon` and `monsoon bytecode examples/hello.mon`, and says Monsoon has its own compiler and VM. Every Monsoon example in the README uses `print` and `else`.

- [ ] **Step 3: Add D10 and D11 to the design's section 7 table** (exact rows from this plan's table).

- [ ] **Step 4: Run the tests and push**

```bash
cargo test --locked --workspace
git add -A
git commit -m "chore: remove the TypeScript version; Monsoon is all Rust now"
git push origin rust-vm
gh run watch "$(gh run list --branch rust-vm --workflow test.yml --commit "$(git rev-parse HEAD)" --limit 1 --json databaseId -q '.[0].databaseId')" --exit-status
```

Expected: local tests PASS; CI green on all three systems.

---

## Task 18: Release 0.1.0 — STOP and ask Sambit first

Nothing in this task happens without Sambit's go-ahead, asked for in chat, each time.

- [ ] **Step 1: Ask** for the go-ahead to (a) merge `rust-vm` into `main` and push `main`, and (b) tag and release `0.1.0`. Show the final report first: the D-table rows added (D10, D11), every ledgered ruling, and the CI and installer results.
- [ ] **Step 2 (after a yes to (a)):** `git checkout main && git merge --no-ff rust-vm && cargo test --locked --workspace && git push origin main`. Expected: tests pass; CI on `main` green.
- [ ] **Step 3 (after a yes to (b)):** `git tag 0.1.0 && git push origin 0.1.0`, then watch `release.yml`. Expected: build, release and install-test succeed; `gh release view --json tagName -q .tagName` prints `0.1.0`.
- [ ] **Step 4:** Install from the real one-liner into a temporary home: `T=$(mktemp -d) && curl -fsSL https://raw.githubusercontent.com/Sambit1110/monsoon/main/install.sh | HOME=$T SHELL=/bin/zsh sh && $T/.monsoon/bin/monsoon --version`. Expected: `0.1.0`.
- [ ] **Step 5:** Delete every test pre-release and its tag: for each `0.1.0-test.N`, `gh release delete 0.1.0-test.N --yes --cleanup-tag`. Expected: `gh release list` shows only `0.1.0`.
