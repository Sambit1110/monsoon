# Monsoon's own compiler and VM: design

**Status:** draft for approval · **Date:** 2026-12-05 · **Owner:** Sambit

Decisions marked **(owner)** were made by Sambit in conversation. **(call)** marks
decisions made while writing this document; they are proposals Sambit can
overturn.

This document replaces section 7 (the compiler), section 9 (the command-line tool) and
section 10 (repo layout) of `2026-12-05-monsoon-language-design.md`. It also changes one
language rules of that document: names now use English letters only (section 6.1 here),
and two words change, `print` replacing `show` and `else` replacing `otherwise`
(section 6.2 here). Everything else in that document, the rest of the language above all,
still holds.

---

## 1. Intent and why

Monsoon must be fully its own: when people use Monsoon, they deal with **Monsoon's own
compiler and Monsoon's own VM**, the way they deal with Python's or Java's. There should be
no JavaScript compiler and no Node.js anywhere. **(owner)**

People install Monsoon from the terminal and get one program, `monsoon`, the way they
install Python. **(owner)**

Milestone 1 proved the language with a TypeScript compiler that turns Monsoon into
JavaScript, run by Node. That was the fastest way to a working language, but it borrows
someone else's VM and makes every user install Node first. This work rebuilds the compiler
in Rust, adds Monsoon's own bytecode and Monsoon's own VM, and ships `monsoon` as a single
native program.

### What success looks like

- On a fresh Windows, Mac or Linux machine with nothing else installed, one line in the
  terminal installs `monsoon`, and `monsoon run hello.mon` works from any folder.
- Every example program, and every error message, behaves exactly as it does in milestone
  1.
- `monsoon bytecode hello.mon` shows the bytecode Monsoon made, so anyone can see that
  Monsoon really has its own compiler and VM.
- The repo has no JavaScript or TypeScript left in the compiler.

## 2. Goals, non-goals, anti-goals

**Goals**
- A Rust implementation of the whole pipeline: source → tokens → syntax tree → checked tree
  → Monsoon bytecode → Monsoon VM. **(owner: Rust does everything)**
- One step, like Python: `monsoon run hello.mon` compiles to bytecode in memory and runs
  it. No bytecode files on disk. **(owner)**
- `monsoon bytecode <file.mon>` prints a readable listing of the bytecode. **(owner)**
- The same language as milestone 1: same output, same error messages, word for word. That
  includes every ruling and every final-review fix made in milestone 1.
- Native `monsoon` builds for Windows (x64), macOS (Apple silicon and Intel) and Linux
  (x64), published as GitHub release files, with a one-line installer for each system.
  **(owner: installed from the terminal like Python)**
- Automatic tests on Windows, Mac and Linux on every push.
- A compiler and VM core with no direct operating-system calls, so the same code can later
  be built as WebAssembly for the playground.

**Non-goals (this work)**
- The playground, games and sharing. They come after this work and build on this VM.
- Bytecode files on disk (`.monb`) or a separate build step. **(owner: one step)**
- Speed work: no JIT and no optimiser. Beginner programs are tiny.
- Keywords in any language except English. **(owner: English only, permanently)**
- Homebrew and winget packages. They need approval from Homebrew and Microsoft, so they
  come after launch.
- An npm package. The milestone-1 plan to publish `monsoon-lang` on npm is dropped,
  because Monsoon no longer needs Node. **(owner)**

**Anti-goals: failure even if it works**
- Running or compiling a Monsoon program needs JavaScript or Node.
- A student ever sees a Rust panic, a backtrace, `thread 'main' panicked`, or a raw
  operating-system error.
- A program that can't be stopped with Ctrl+C.
- Two ways to run a program.
- Output or error messages that differ from milestone 1 without a written decision.

## 3. Constraints

- Language: Rust, stable channel (1.100 is installed), edition 2024. **(call)**
- No external crates in the compiler and VM, with one exception: `unicode-segmentation`,
  for counting the letters in text (section 6.5). Rust's standard library has no Unicode
  letter-splitting tables, and an emoji like `"☔"` or `"👍🏽"` must still count as 1 letter.
  **(call)**
- Tests use no external crates either. The test helper reads the existing
  `examples/expected/*.json` files itself. **(call)**
- English only: Monsoon's words stay English, names use English letters only, and nothing
  Monsoon ships contains another language: examples, tests, docs and messages are all
  English. **(owner)** Text a student types inside quotes is their own, so Monsoon doesn't
  block any characters there, emoji included. **(call)**
- Commits are authored by Sambit only, with no Claude attribution anywhere. **(owner)**
- Pushing, tagging and publishing a release happen only with Sambit's go-ahead. **(owner)**
- Licence: MIT, as now.

## 4. Approaches considered

| Approach | What it means | Outcome |
|---|---|---|
| A. Rust does everything | Tokenizer, parser, checker, bytecode compiler and VM in one Rust program. TypeScript is removed once Rust matches it. | **Chosen (owner)**. Fully Monsoon's own; no Node. Costs the most work, because the compiler half is rebuilt too. |
| B. Rust runs bytecode only | TypeScript keeps compiling `.mon` to bytecode; Rust only runs it. | Rejected: `monsoon run` would still need Node to compile. |
| C. VM written in TypeScript | Own bytecode and VM, running on Node or the browser. | Rejected: still needs Node. |
| D. Compile straight to machine code | Like C: native code per operating system. | Rejected: pausing for `ask`, `wait` and Stop, friendly errors and the browser all get much harder, and beginners gain nothing from the speed. |
| E. Compile straight to WebAssembly | Use WebAssembly as the bytecode. | Rejected: pausing mid-program is awkward, and the VM would be the browser's, not Monsoon's. |

Bytecode plus Monsoon's own VM is chosen because the VM decides when to pause. That makes
`ask`, `wait`, Stop, line numbers in errors and a future step-by-step debugger simple.
**(owner, after discussion)**

## 5. What people see

### 5.1 Installing **(owner: terminal, like Python; details are calls)**

Mac and Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/Sambit1110/monsoon/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/Sambit1110/monsoon/main/install.ps1 | iex
```

What the scripts do:
- Find the operating system and processor, and download the matching `monsoon` from the
  latest GitHub release of `Sambit1110/monsoon`.
- Put it in a folder in the user's home: `~/.monsoon/bin` on Mac and Linux,
  `%LOCALAPPDATA%\Monsoon\bin` on Windows. No administrator password is needed.
- Add that folder to the user's PATH, and print one line telling them to open a new
  terminal and type `monsoon --version`.
- Running the script again updates `monsoon` to the latest release.
- An optional version picks a specific release instead of the latest:
  `MONSOON_VERSION=0.1.0-test.1` before `sh`, or `-Version` in PowerShell. This lets the
  release workflow test the installers on a test pre-release, which never becomes
  "latest". **(call)**

Each script fails with one plain sentence if anything goes wrong (no internet, an
unsupported system), never a wall of shell errors.

Release files are named `monsoon-<version>-<target>.tar.gz` (`.zip` on Windows), with
these targets: `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `x86_64-apple-darwin`,
`x86_64-unknown-linux-gnu`. **(call)**

### 5.2 The command

```
Monsoon — a programming language for first-time coders

  monsoon run <file.mon>        run a program
  monsoon check <file.mon>      look for mistakes without running
  monsoon bytecode <file.mon>   show the bytecode Monsoon makes
```

- `run`, `check`, `--version`, `help`, the usage text, the missing-file message and exit
  codes behave as in milestone 1. The only addition is the `bytecode` line above.
- `monsoon --version` prints the version from `Cargo.toml`. The first release is `0.1.0`.
  **(call)**
- Ctrl+C ends the program at once, including during `ask` and `wait`. It uses the
  operating system's default behaviour, so no signal handling code is needed. **(call)**
- When input runs out (Ctrl+D, or a piped file that ends), the program stops quietly, as
  milestone 1 was fixed to do.

### 5.3 `monsoon bytecode`

This prints each word (function) and the main program as a numbered list of instructions,
with the source line of each one, for example:

```
main
     1  line 1   text "Hello, world!"
     2  line 1   print
     3  line 3   number 2
     4  line 3   repeat-start
   ...
```

The exact instruction names and layout are the builder's choice, but the listing must:
- show plain words a curious student can follow;
- stay the same from run to run, so tests can pin it;
- give the same errors as `check` when the program has a mistake.

## 6. How it works inside

### 6.1 The pipeline

The front end is ported from the TypeScript version module by module: tokens, tokenizer,
habits, syntax tree, parser, suggestions, checker. Each rule, message and `Try:` line comes
across unchanged. The TypeScript code and tests are the reference; the builder reads them
directly.

After the checker, a new **bytecode compiler** turns the checked tree into bytecode, and
the **VM** runs it.

**One deliberate change from milestone 1: names use English letters only.** **(owner)**
- A name starts with an English letter (`a–z`, any capitals) and continues with English
  letters, digits `0–9` and `_`. Monsoon's words were already English.
- Monsoon doesn't block any characters a student types inside quotes or in notes, emoji
  included.
- Habit checks (H1–H8) still run first on each line, as in milestone 1. During
  tokenizing, a non-English letter outside text and notes gets a new friendly error
  instead of T4. For `café = 5`, the error is: "`café` uses letters Monsoon doesn't allow
  in names. Names use English letters, digits and `_`, like `score` or `player_2`." There
  is no `Try:` line, because Monsoon can't guess the name the student meant.
  **(call: wording)**

**No Hindi anywhere in the project.** **(owner)**
- The `namaste` example is removed and replaced by an English example, `weather.mon`,
  which still covers emoji in text:

  ```
  sky = ask "Is it rainy or sunny?"
  if sky is "rainy"
      print "Take an umbrella ☔"
  else
      print "Wear a cap 😎"
  print "An emoji counts as " + length of "☔" + " letter"
  ```

- Every test that uses Hindi text uses English text and emoji instead.
- The TypeScript version gets the same example swap, so the shared golden tests stay the
  same for both. Its other Hindi tests go when TypeScript is removed. The TypeScript name
  rule is not changed, because it is being removed.
- This also means the tokenizer needs no Unicode letter tables.

### 6.2 Two words change: `print` and `else` **(owner)**

- `print` replaces `show`: `print "Hello"`, `print score`.
- `else` replaces `otherwise`, and `else if` replaces `otherwise if`.
- `show` and `otherwise` stop being Monsoon words. There is still only one way to do each
  thing.
- **This change is made in the TypeScript version first**, as step 0 of the work, so the
  reference, the shared examples and the README all use the new words before the Rust
  port starts. Rust then copies the updated reference. **(call)**
- What follows from it **(calls)**:
  - The H1 habit (`print(...)` → "use `show`") goes away. `print("hi")` now just works,
    because brackets around a value were always allowed, so Python's way of writing it
    runs too.
  - Every message and `Try:` line that names `show` or `otherwise` names `print` or
    `else` instead. For example, P4 becomes "`else` needs an `if` just above it, at the
    same indentation." The H3 habit recognises `else if` lines.
  - The special suggestion that sends `prnt` to `show` goes away. `prnt` is now close to
    `print`, so the normal suggestion finds it.
  - Words from other languages get a suggestion that points somewhere useful, instead of
    a dead end. `show`, `say`, `echo`, `puts` and `display` at the start of a line
    suggest `print`. `otherwise`, `elif` and `elsif` suggest `else` (or `else if` when a
    check follows). For example, `show "hi"` gives "`show` isn't a Monsoon word. Did you
    mean `print`?" with "Try: print "hi"".
  - Every example and the README switch to `print` and `else`. The golden transcripts
    don't change, because they only hold what the programs print and the answers.

### 6.3 The bytecode **(call; details left to the builder)**

- A stack machine, like Java's and Python's VMs: instructions push and pop values on a
  stack.
- Each word, and the main program, compiles to a chunk: a list of instructions, a line
  number for every instruction, and a table of constants.
- Names are resolved at compile time. Top-level names become numbered global slots, and
  inputs and names inside a `to` block become numbered local slots. The scope rules of
  milestone 1 stay exactly the same.
- Instructions are a Rust `enum`, kept in memory only. There is no file format, because
  there are no bytecode files.

### 6.4 The VM **(call)**

- **It runs in slices and can pause.** The VM runs instructions until the program finishes,
  needs an answer (`ask`), needs to wait (`wait`), hits an error, or has used up its slice.
  It then returns to whoever is driving it, saying which of these happened. The driver
  answers or waits, then resumes the VM.
- A terminal driver simply blocks on reading a line or sleeping. The browser driver later
  will hand control back to the page between slices, so a program can never freeze the tab.
  This is what makes the WebAssembly playground possible later without changing the VM.
- **Errors always know their line**, because every instruction carries its source line.
- **Words call each other on the VM's own frame stack**, not Rust's. A program that keeps
  calling itself ends with the milestone-1 R8 message on the right line once it reaches
  10,000 frames. A Rust stack overflow can never happen. **(call)**
- **A last line of defence.** If the VM itself has a bug and panics, the panic is caught at
  the top and shown as the milestone-1 R9 message ("Something went wrong inside Monsoon
  here…") with the current line. A student never sees a Rust panic.

### 6.5 Values

- A number is a 64-bit float, the same as milestone 1. Comparisons, whole-number checks and
  display follow the milestone-1 rules exactly:
  - numbers compare as they are shown (10 significant digits);
  - display never uses `e+` or `e-`;
  - whole numbers are exact up to 9,007,199,254,740,991, and bigger ones are rounded to 10
    significant digits;
  - maths that goes past the largest number gives "This number got too big for Monsoon to
    work with."
- Text is Unicode. Comparing text ignores capitals and spaces at either end. `length of`
  counts the letters a reader sees (grapheme clusters, via `unicode-segmentation`).
- yes/no.
- A list is shared when it is given to another name, exactly as in milestone 1. Memory is
  reference-counted.
- A list can't be put inside itself. `add a to a` gives a new runtime error: "A list can't
  be put inside itself." This closes milestone-1 minor M3 and stops reference cycles.
  **(call)**

### 6.6 Hosts

The VM only talks to a small `Host` interface: show a line, ask for a line (or report that
input has ended), sleep. The terminal host uses standard input and output, and tests use a
scripted host, the same idea as milestone 1. The playground will add a browser host later.
The compiler and VM core never touch files, the terminal or the clock directly.

## 7. The reference, and every difference from milestone 1

**The reference is the TypeScript code after step 0** (the `print` and `else` change,
section 6.2), not the plan's error catalogue. Where
the two differ, the code wins, because milestone-1 rulings and fixes changed messages after
the catalogue was written. Rust copies the code's behaviour and messages exactly,
including known small issues such as `round -2.5` and the missing single-quote hint. The
rule is parity first, improvements after the switch, as separate work. **(call)**

**The only exceptions are the differences listed here.** Each is deliberate:

| # | Milestone 1 (TypeScript) | Rust version |
|---|---|---|
| D1 | Names may use any alphabet | English letters, digits and `_` only, with the new error in section 6.1 **(owner)** |
| D2 | `add a to a` works, then showing `a` gives R8 | Runtime error: "A list can't be put inside itself." **(call)** |
| D3 | A number in the code too big to hold (e.g. 400 digits) shows as `∞` | Compile error on its line: "This number got too big for Monsoon to work with." **(call)** |
| D4 | Thousands of nested brackets crash the compiler with a raw JavaScript error | More than 100 brackets nested inside each other on one line: "This line has too many brackets inside each other. Split it into smaller steps." **(call)** |
| D5 | Blocks nested very deep rely on JavaScript's stack | More than 100 blocks nested inside each other: "This program has too many blocks inside each other. Move some of the inner lines into a `to` block." **(call)** |
| D6 | Showing or comparing a very deeply nested list gives R8 | Shown and compared without recursion. Output is the same as milestone 1 wherever milestone 1 works. **(call)** |
| D7 | `wait` with a huge number of seconds prints a Node warning and skips the wait | It waits. **(call)** |
| D8 | Ctrl+C stops the program and exits with code 0 | The operating system's default: the program ends, with exit code 130 on Mac and Linux and Windows' own code on Windows. Beginners don't see exit codes, and this needs no signal-handling code. **(call)** |
| D9 | Runaway recursion ends with R8 at about 9,000 calls | R8 at 10,000 calls (section 6.4) **(call)** |
| D10 | A file that exists but can't be read (no permission) | "Can't open <file>. Check that it's a file you're allowed to read." and exit code 1 **(call)** |
| D11 | An expression nested very deep for reasons other than brackets (e.g. 300 terms joined by `+`, or `not not not …`) works, because JavaScript's stack is large | More than 200 levels deep: "This line is too long and complicated for Monsoon. Split it into smaller steps." **(call)** |
| D12 | The `list[N]` habit's Try line adds 1 with JavaScript numbers, so a huge index shows in `e+` form: `scores[999999999999999999999]` gives `Try: print item 1e+21 of scores` | The Try line adds 1 with exact digits: `Try: print item 1000000000000000000000 of scores` **(call)** |
| D13 | A very long text ends with a JavaScript limit error shown as R8; a list that keeps growing exhausts memory and ends in a raw crash | Text over 2^29 bytes, including the text a list would show as when printed, asked or searched for, ends with "This text got too long for Monsoon to work with." and a list already holding 2^25 items ends with "This list got too big for Monsoon to work with.", both on the line that tried it **(call)** |

D4 and D5 limit how deep the syntax tree can go, so the parser, checker and bytecode
compiler can safely use recursion, and a Rust stack overflow can't happen anywhere.

If the builder finds any other place where the TypeScript version crashes, shows
`Infinity`, `NaN` or `∞`, or shows a raw JavaScript error, they fix it with a friendly
message, add it to this table, and tell Sambit in the final report. Everything else is
copied exactly. **(call)**

## 8. Repo layout

During the work, the Rust code lives beside the TypeScript packages:

```
monsoon/
  Cargo.toml                 Rust workspace
  crates/monsoon/            the compiler, VM and the `monsoon` program (lib + bin)
    src/  tokens, tokenizer, habits, ast, parser, suggest, checker,
          bytecode, compile, vm, value, errors, host, cli, main
    tests/                   golden examples, errors, CLI
  examples/                  shared by both implementations during the switch
  install.sh  install.ps1
  .github/workflows/         tests on 3 systems; release build on a version tag
  packages/                  TypeScript, removed at the end
```

**(call: one crate with a library and the `monsoon` program; the module split mirrors the
TypeScript one so the port can be checked side by side)**

When the Rust version passes everything (section 9), the TypeScript side is removed:
`packages/`, the root `package.json`, `package-lock.json`, `tsconfig.base.json` and
`vitest.config.ts`. The README's "Try it" section becomes the install line plus
`monsoon run`.

## 9. Testing

- **Golden examples:** every `examples/*.mon` runs with its `examples/expected/*.json`
  answers and must produce the exact transcript. These files are shared with the TypeScript
  tests during the switch, so both versions are held to the same results.
- **Every error has an exact-message test:** T1–T4, H1–H8, P1–P11, C1–C6, R1–R16, every
  message added by milestone-1 rulings and fixes, and the new "list inside itself" message.
  The TypeScript unit tests are ported as the starting list.
- **CLI tests:** usage, `--version`, a missing file, `check`, `run`, `bytecode`, exit codes
  and end of input.
- **Inputs most likely to bite** (from milestone 1's review), each with a test:
  - Windows line endings, a byte order mark and non-breaking spaces;
  - an empty program or only notes;
  - runaway recursion (R8 on the right line);
  - deep but finite recursion within 10,000 frames still works;
  - emoji and accented letters in text display, compare and count correctly;
  - huge and tiny numbers;
  - input ending during `ask`;
  - a VM panic shown as R9.
- **No-panic check:** a test generates thousands of random token sequences and small random
  programs, and asserts that compiling and running never panics. It uses a simple built-in
  random generator, not a crate.
- **Automatic tests on every push** with GitHub Actions: `cargo test` on Windows, macOS and
  Linux.
- **The installers are tested too:** the release workflow runs each install script against
  the new release on its own system, then runs `monsoon --version`.

## 10. Settled with Sambit

- **Names** use English letters only (section 6.1). **(owner)**
- **Words:** `print` replaces `show`, and `else` replaces `otherwise` (section 6.2).
  **(owner)**
- **No Hindi** anywhere in the project (section 6.1). **(owner)**
- **GitHub before 0.1.0:** the builder may push a work branch (`rust-vm`, never `main`)
  to `Sambit1110/monsoon`, and create test pre-releases named `0.1.0-test.N` to run the
  Windows, Linux and installer tests. Test pre-releases are marked as pre-releases, never
  become "latest", and are deleted after 0.1.0 is released. Anything on `main` and the real
  `0.1.0` release still need Sambit's go-ahead each time. **(owner)**

## 11. Order of work

0. In the TypeScript version: `print` replaces `show` and `else` replaces `otherwise`,
   with every message, habit, suggestion, example, test and the README updated (section
   6.2), and the `namaste` example replaced by `weather.mon` (section 6.1). All tests
   pass.
1. Rust front end (tokenizer, habits, parser, checker) with every error message identical.
2. Bytecode, the bytecode compiler and the VM. All golden examples pass.
3. The `monsoon` program: `run`, `check`, `bytecode`, version and usage.
4. GitHub Actions: tests on 3 systems, and release builds on a version tag.
5. `install.sh` and `install.ps1`, tested against a release.
6. Remove TypeScript, update the README, and release `0.1.0`. The tag and the release only
   happen with Sambit's go-ahead.

## 12. Left to the builder

- The exact instruction set and the `monsoon bytecode` listing format (within section 5.3).
- Value and frame representation details.
- Internal module boundaries beyond the list in section 8.
- How the test helper reads JSON.
- Release workflow details: caching, archive tool, checksum file.

## 13. Known risks

- **Unsigned programs.** The release files are not code-signed. Programs fetched with
  `curl` or PowerShell usually run without warnings, but a file downloaded through a
  browser may be blocked by macOS Gatekeeper or Windows SmartScreen. Signing costs money
  (an Apple developer account, a Windows certificate) and is left for after launch.
- **Number formatting parity.** Matching JavaScript's number display (10 significant digits,
  no exponent) in Rust needs care. The golden and unit tests pin it.
