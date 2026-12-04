# Monsoon 1: Text Language and Command Line — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A working Monsoon compiler and runtime for every non-game feature of the
language, with a `monsoon` command that runs and checks `.mon` files in a terminal.

**Architecture:** npm-workspaces monorepo. `@monsoon/runtime` holds the error type, value
operations, the scheduler and the terminal host. `@monsoon/compiler` turns source into
tokens, a syntax tree, a checked program, and finally JavaScript generator-function code
that calls the runtime through a `$rt` object. `monsoon-lang` (packages/cli) wires them
into the `monsoon` command. Games, the playground, sharing and launch are later plans
(milestones 2–5 of the spec).

**Tech Stack:** TypeScript 5 (ESM, `module: NodeNext`), Node 20+, Vitest. No runtime
dependencies in any package.

**Spec:** `docs/superpowers/specs/2026-12-05-monsoon-language-design.md`

## Global Constraints

- Licence MIT. Compiler and runtime have **zero runtime dependencies** (dev dependencies
  allowed: `typescript`, `vitest`, `@types/node`).
- Node.js 20 or newer. ESM everywhere (`"type": "module"`); relative imports end in `.js`.
- File extension `.mon`. npm package `monsoon-lang`, command `monsoon`.
- Words and names ignore capital letters (names are lowercased by the tokenizer).
- Lists start at 1. Numbers display rounded to 10 significant digits.
- Every student-visible error has the form `Line N: <message>` and, when there is a
  suggestion, a second line `Try: <code>`. Only the first error is shown.
- A student never sees a JavaScript error, stack trace, `undefined`, `NaN` or `Infinity`.
- No `while`; `repeat until` checks before each pass; `for each` ranges step by 1 up or
  down, inclusive.
- Text comparison with `is` / `contains` ignores capitals and spaces at either end. A
  number never equals a text.
- `ask` returns a number when the trimmed answer matches `^-?\d+(\.\d+)?$`, else the text
  as typed.
- Names made inside a `to` block are local; top-level names are visible everywhere and
  assigning one inside a `to` block changes it.
- Commits are authored by the repo owner only, with **no `Co-Authored-By` lines**.

## Error catalogue (version 1, text features)

Tests assert these strings exactly. `‹x›` is filled from the student's code. Backticks are
literal characters in the message.

| ID | Raised by | Message | Try |
|---|---|---|---|
| T1 | tokenizer | ``This text has no closing ". Add " at the end of the text.`` | the line with `"` appended |
| T2 | tokenizer | `This line mixes tabs and spaces at the start. Indent with only spaces or only tabs.` | – |
| T3 | tokenizer | `This line doesn't line up with any line above it. Move it so it lines up with the block it belongs to.` | – |
| T4 | tokenizer | ``Monsoon doesn't use the symbol `‹c›`.`` | – |
| H1 | habits | ``In Monsoon, use `show` to put text on the screen.`` | `show ‹args›` |
| H2 | habits | `Monsoon uses words instead of symbols.` | line with `>`→`is more than`, `<`→`is less than`, `>=`→`is at least`, `<=`→`is at most`, `!=`→`is not`, trailing `:` removed |
| H3 | habits | ``To compare, use `is`.`` | line with the `=`/`==` replaced by `is`, trailing `:` removed |
| H4 | habits | ``Monsoon changes a value with `=` and `+`.`` | `‹n› = ‹n› + ‹k›` (`++` gives k=1; `-=`/`--` use `-`) |
| H5 | habits | `Lists start at 1 in Monsoon.` | `item ‹i+1› of ‹name›` |
| H6 | habits | `Monsoon doesn't need a colon at the end of a line.` | line without the trailing `:` |
| H7 | habits | ``Monsoon doesn't need `;` at the end of a line.`` | line without `;` |
| H8 | habits | `Monsoon uses indentation instead of { and }. Indent the lines that belong to a block.` | – |
| P1 | parser | ``You started an `if` but didn't say what to check.`` | `if age is more than 18` |
| P1b | parser | ``You started a `repeat until` but didn't say what to wait for.`` | `repeat until guess is secret` |
| P2 | parser | ``The lines that belong to this `‹kw›` need to be indented under it.`` | `    show "Hello"` |
| P3 | parser | `This line is indented, but the line above doesn't start a block. Remove the spaces at the start.` | – |
| P4 | parser | ```otherwise` needs an `if` just above it, at the same indentation.`` | – |
| P5 | parser | ```repeat` needs to know how many times or until when.`` | `repeat 3 times` |
| P6 | parser | ```for each` needs a name and what to go through.`` | `for each n from 1 to 10` |
| P7 | parser | ```‹name› =` needs a value after the =.`` | `‹name› = 0` |
| P8 | parser | ``‹w›` is a Monsoon word, so it can't be used as a name. Try another name, like `my_‹w›`.`` (starts with a backtick) | – |
| P9 | parser | ``I didn't understand `‹token›` here.`` | – |
| P10 | parser | ``‹w›` is a game word. Games are coming in a later version of Monsoon.`` (starts with a backtick) | – |
| P11 | parser | ``Make new words with `to` at the start of a line, not inside another block.`` | – |
| C1 | checker | ``‹w›` isn't a Monsoon word. Did you mean `‹s›`?`` (no suggestion: ``‹w›` isn't a Monsoon word or a name you've made yet.``) | the line with ‹w› replaced by ‹s› |
| C2 | checker + runtime | ``‹n›` doesn't have a value yet. Give it one first, like `‹n› = 0`.`` | `‹n› = 0` |
| C3 | checker | ``‹f›` needs ‹k› input(s) (‹params›), but got ‹m›.`` (“input” when k is 1) | – |
| C4 | checker | ```give back` only works inside a `to` block.`` | – |
| C5 | checker | ``You already made a word called `‹f›` on line ‹L›. Give this one a different name.`` | – |
| C6 | checker | ``‹f›` is a word you made with `to`, so it can't also hold a value.`` | – |
| R1 | runtime | `You can't divide by zero.` | – |
| R2 | runtime | ``‹list›` has ‹k› item(s), so there is no item ‹i›.`` (“item” when k is 1; ‹list› is the source name, or `the list`) | – |
| R3 | runtime | ``‹kw›` needs a check that is yes or no, like `score is 5`.`` | – |
| R4 | runtime | ``‹op›` only works with numbers.`` | – |
| R5 | runtime | ``‹cmp›` only works with numbers.`` (‹cmp› is e.g. `is more than`) | – |
| R6 | runtime | ```repeat` needs a whole number of times, like `repeat 3 times`.`` | – |
| R8 | runtime | `Your program keeps using a word inside itself and never stops. Make sure it stops at some point.` | – |
| R9 | runtime | `Something went wrong inside Monsoon here. This is a bug in Monsoon, not in your code.` | – |
| R10 | runtime | ```random` needs two whole numbers, like `random 1 to 10`.`` | – |
| R11 | runtime | ``‹list›` doesn't have ‹value› in it, so it can't be removed.`` (‹value› formatted, text in quotes) | – |
| R12 | runtime | ```+` can't join a list. To put something in a list, use `add`.`` | – |
| R13 | runtime | ```‹op›` needs a list, but `‹name›` isn't one.`` (‹op› is `add … to`, `remove … from`, `item … of`, `for each … in`, `random item of`) | – |
| R14 | runtime | ```wait` needs a number of seconds, like `wait 1 second`.`` | – |
| R15 | runtime | ``‹f›` doesn't give back a value, so it can't be used here.`` | – |
| R16 | runtime | ```for each … from` needs whole numbers, like `for each n from 1 to 10`.`` | – |

## Review Focus

1. **Windows line endings** — a `.mon` file saved with `\r\n` must behave exactly like
   `\n`. Test in Task 2.
2. **Empty program / only notes** — compiles and runs to `finished` with no output and no
   error. Tests in Tasks 7 and 9.
3. **Runaway recursion** (`to loop` / `    loop`) — must end with R8 on the right line, not
   a JavaScript `RangeError`. Test in Task 8.
4. **Bugs inside Monsoon** — any non-Monsoon exception during a run becomes R9 with the
   current line; raw JS never reaches the student. Test in Task 8.
5. **Non-English text** — Hindi and emoji inside text and notes tokenize, display and
   compare correctly (`show "नमस्ते 🌧️"`). Test in Task 2 and an example in Task 10.

---

## File structure

```text
monsoon/
  package.json                 workspaces, scripts: test, build
  tsconfig.base.json           strict, ES2022, NodeNext
  vitest.config.ts             aliases @monsoon/* to src for tests
  .gitignore  LICENSE  README.md
  packages/runtime/
    src/errors.ts              MonsoonError, MonsoonRuntimeError, formatError
    src/values.ts              Value, MonsoonList, formatValue, toAnswer
    src/ops.ts                 createRuntime(): the $rt object (operators, lists, show/ask/wait, tick)
    src/run.ts                 run(): drives generated code, Host interface, RunResult
    src/hosts/scripted.ts      ScriptedHost for tests and golden files
    src/hosts/terminal.ts      TerminalHost (stdout / readline)
    src/index.ts
    test/*.test.ts
  packages/compiler/
    src/tokens.ts              Token, TokenKind, KEYWORDS, GAME_WORDS, COLOURS
    src/tokenizer.ts           tokenize()
    src/habits.ts              findHabit()
    src/ast.ts                 syntax-tree types
    src/parser.ts              parse()
    src/suggest.ts             closestWord()
    src/checker.ts             check()
    src/backend.ts             Backend interface
    src/js/generate.ts         jsBackend
    src/compile.ts             compile()
    src/index.ts
    test/*.test.ts
  packages/cli/
    src/main.ts                main(argv, io)
    bin/monsoon.js             #! entry
    test/main.test.ts
  examples/*.mon
  examples/expected/*.json     { "answers": [...], "transcript": [...] }
  test/examples.test.ts        golden tests over examples/
```

Package names: `@monsoon/runtime` and `@monsoon/compiler` are private workspace packages;
`packages/cli/package.json` is named `monsoon-lang` with `"bin": { "monsoon": "bin/monsoon.js" }`.
Dependency direction: compiler → runtime (for `MonsoonError`/`formatError` only);
cli → compiler, runtime. Runtime depends on nothing.

---

### Task 1: Repo scaffold

**Files:**
- Create: `package.json`, `tsconfig.base.json`, `vitest.config.ts`, `.gitignore`, `LICENSE`,
  `README.md`, `packages/{runtime,compiler,cli}/package.json`,
  `packages/{runtime,compiler,cli}/tsconfig.json`, `packages/*/src/index.ts`
- Test: `packages/runtime/test/smoke.test.ts`

**Interfaces:**
- Produces: `npm test` (= `vitest run`) and `npm run build` (= `tsc -b packages/runtime packages/compiler packages/cli`) at the repo root. Each package's `exports` maps `.` to `./dist/index.js` (types `./dist/index.d.ts`); `vitest.config.ts` aliases `@monsoon/runtime` → `packages/runtime/src/index.ts` and `@monsoon/compiler` → `packages/compiler/src/index.ts`.

- [ ] **Step 1: Write the smoke test** `packages/runtime/test/smoke.test.ts`: `import * as rt from '@monsoon/runtime'` and `expect(rt).toBeDefined()`.
- [ ] **Step 2: Run it** — `npx vitest run` → FAIL (no config / module not found).
- [ ] **Step 3: Create the scaffold.** Root `package.json`: `"private": true`, `"type": "module"`, `"workspaces": ["packages/*"]`, `"engines": { "node": ">=20" }`, dev deps `typescript@^5`, `vitest@^3`, `@types/node@^20`. `tsconfig.base.json`: `strict`, `target ES2022`, `module/moduleResolution NodeNext`, `declaration`, `composite`. Each package tsconfig extends it with `rootDir: src`, `include: ["src"]` (tests are run by Vitest, never built), `outDir: dist`, and `references` to the packages it uses. `LICENSE`: MIT, `Copyright (c) 2026 <value of git config user.name>`. `README.md`: one paragraph (“Monsoon is a programming language for people writing code for the very first time. Work in progress.”) plus the guess-the-number example from spec 5.11. `.gitignore`: `node_modules`, `dist`. Run `npm install`.
- [ ] **Step 4: Run** `npm test` → PASS; `npm run build` → exits 0.
- [ ] **Step 5: Commit** — also add `docs/superpowers/plans/` (this plan).
  ```bash
  git add -A && git commit -m "chore: monorepo scaffold"
  ```

### Task 2: Errors and tokenizer

**Files:**
- Create: `packages/runtime/src/errors.ts`, `packages/compiler/src/tokens.ts`, `packages/compiler/src/tokenizer.ts`
- Test: `packages/runtime/test/errors.test.ts`, `packages/compiler/test/tokenizer.test.ts`

**Interfaces:**
- Produces (runtime): `interface MonsoonError { line: number; message: string; tryInstead?: string }`; `class MonsoonRuntimeError extends Error { constructor(public detail: MonsoonError) }`; `function formatError(e: MonsoonError): string`.
- Produces (compiler): `type TokenKind = 'word' | 'name' | 'number' | 'text' | 'symbol' | 'newline' | 'indent' | 'dedent' | 'eof'`; `interface Token { kind: TokenKind; value: string; line: number }`; `const KEYWORDS: ReadonlySet<string>` (every word in spec 5.10, lowercase); `const GAME_WORDS: ReadonlySet<string>` (`circle square text size background move left right up down hide when key touches edge clicked every forever`); `const COLOURS: ReadonlySet<string>` (spec 5.9 list); `class CompileError extends Error { constructor(public detail: MonsoonError) }` (in tokens.ts); `function tokenize(source: string): Token[]` — throws `CompileError`.

Tokenizer rules: split on `\r\n` or `\n`; blank and note-only lines (`#…`) produce no tokens; `#` outside text starts a note; leading whitespace computes indentation with an indent stack (emit `indent`/`dedent`, T2 on mixed tabs and spaces within one line's leading whitespace, T3 on a dedent to an unknown level); `newline` after each non-blank line; `eof` at the end with closing `dedent`s. Words: letters, digits, `_`, starting with a letter, lowercased; kind `word` if in KEYWORDS (or COLOURS), else `name`. Numbers: `\d+(\.\d+)?` (minus is a symbol). Text: `"` … `"`; curly quotes `“ ”` are treated as `"`; T1 when unclosed; value excludes quotes. Symbols: `+ - * / ( ) , =`; any other character outside text → T4. Text and notes may contain any Unicode.

- [ ] **Step 1: Write failing tests.**
  - `formatError` gives `"Line 4: Oops."` without `tryInstead` and `"Line 4: Oops.\nTry: show \"hi\""` with it.
  - `tokenize('score = 5\n')` → kinds `name symbol number newline eof`, values `score = 5`.
  - `tokenize('Show "Hi"')[0]` → `{ kind: 'word', value: 'show' }` (capitals ignored); `tokenize('Score')[0].value === 'score'`.
  - Indentation: `'if yes\n    show 1\nshow 2'` → kinds include `indent` after the first `newline` and `dedent` before the second `show`.
  - Tabs-only indentation tokenizes like spaces-only.
  - `'if yes\n \tshow 1'` throws CompileError with message T2 on line 2.
  - `'if yes\n        show 1\n    show 2'` throws T3 on line 3.
  - `'show "hi'` throws T1 on line 1 with `tryInstead` `show "hi"`.
  - `'show 5 @ 2'` throws T4 with `` Monsoon doesn't use the symbol `@`. ``.
  - `'show “hi”'` gives a text token `hi`.
  - Notes: `'show 1 # a note\n# only a note\n'` → tokens for `show 1` only.
  - **Review Focus 1:** `tokenize('if yes\r\n    show 1\r\n')` deep-equals `tokenize('if yes\n    show 1\n')`.
  - **Review Focus 5:** `tokenize('show "नमस्ते 🌧️" # टिप्पणी')` → one text token `नमस्ते 🌧️`, no error.
- [ ] **Step 2: Run** `npx vitest run packages/compiler/test/tokenizer.test.ts packages/runtime/test/errors.test.ts` → FAIL (modules missing).
- [ ] **Step 3: Implement** `errors.ts`, `tokens.ts`, `tokenizer.ts` per the rules above. Export from both packages' `index.ts`.
- [ ] **Step 4: Run** the same command → PASS.
- [ ] **Step 5: Commit** `git commit -am "feat: tokenizer and error format"` (add new files first).

### Task 3: Habits from other languages

**Files:**
- Create: `packages/compiler/src/habits.ts`
- Test: `packages/compiler/test/habits.test.ts`

**Interfaces:**
- Produces: `function findHabit(line: string, lineNo: number): MonsoonError | null` — inspects one raw source line (outside text) for the H1–H8 patterns; `tokenize` calls it on each line **before** tokenizing that line, so habits win over T4.

- [ ] **Step 1: Write failing tests** (each asserts `message` and `tryInstead` exactly):
  - `print("hi")` → H1, try `show "hi"`.
  - `if x > 5:` → H2, try `if x is more than 5`; `if x <= 5` → try `if x is at most 5`; `if a != b` → try `if a is not b`.
  - `if score = 5` → H3, try `if score is 5`; `if score == 5:` → same try; `repeat until a == b` → try `repeat until a is b`.
  - `score++` → H4, try `score = score + 1`; `score += 10` → try `score = score + 10`; `lives -= 1` → try `lives = lives - 1`.
  - `show colours[0]` → H5, try `show item 1 of colours`.
  - `repeat 3 times:` → H6, try `repeat 3 times`.
  - `show 1;` → H7, try `show 1`.
  - `if yes {` → H8.
  - Text is ignored: `show "a > b; [0]"` → `null`.
  - `tokenize('x = 1\nif x > 5:')` throws with H2 on line 2.
- [ ] **Step 2: Run** `npx vitest run packages/compiler/test/habits.test.ts` → FAIL.
- [ ] **Step 3: Implement** `findHabit` with regex checks on the line with text literals masked, in this order: H1, H5, H4, H2 (`!=`, `>=`, `<=`, `>`, `<`), H3, H8, H7, H6. H3 fires on `==` anywhere, or on a single `=` only when the line starts with `if`, `otherwise if` or `repeat until` (so `x = 1` is untouched). Build `tryInstead` from the student's own line. Wire it into `tokenize`.
- [ ] **Step 4: Run** the habits and tokenizer tests → PASS.
- [ ] **Step 5: Commit** `git commit -m "feat: catch habits from other languages"`.

### Task 4: Syntax tree and parser

**Files:**
- Create: `packages/compiler/src/ast.ts`, `packages/compiler/src/parser.ts`
- Test: `packages/compiler/test/parser.test.ts`

**Interfaces:**
- Consumes: `tokenize`, `Token`, `CompileError`, `GAME_WORDS`.
- Produces: `function parse(source: string): Program` (tokenizes internally); `interface Program { body: Stmt[] }`. Every node has `line: number`. Exact union (implementers may add fields, not rename these):
  - `Stmt` = `Assign{name, value}` · `Show{value}` · `AskStmt{prompt}` · `If{branches: {cond, body}[], otherwise?: Stmt[]}` · `RepeatTimes{count, body}` · `RepeatUntil{cond, body}` · `ForRange{name, from, to, body}` · `ForList{name, list, body}` · `ListAdd{value, list}` · `ListRemove{value, list}` · `Define{name, params: string[], body}` · `CallStmt{name, args}` · `GiveBack{value}` · `Stop{}` · `Wait{seconds}`
  - `Expr` = `Num{value}` · `Text{value}` · `Bool{value}` · `Name{name}` · `Binary{op: '+'|'-'|'*'|'/', left, right}` · `Neg{value}` · `Compare{op: 'is'|'isNot'|'more'|'less'|'atLeast'|'atMost'|'contains', left, right}` · `Logic{op: 'and'|'or', left, right}` · `Not{value}` · `Ask{prompt}` · `Random{from, to}` · `RandomItem{list}` · `Round{value}` · `Item{index, list}` · `Length{value}` · `ListLit{items}` · `CallExpr{name, args}`

Grammar decisions:
- Precedence (low → high): `or` < `and` < `not` < comparison < `+ -` < `* /` < unary `-` < primary.
- `ask E`, `random E to E`, `item E of E` take full additive expressions for E; `round P`, `length of P`, `random item of P` take a primary P (literal, name, bracketed expression, or call). `list E, E, …` takes comma-separated full expressions to end of line; bare `list` is an empty list.
- A line starting with a name: `name = E` → Assign; `name with E, E` or bare `name` → CallStmt. In expressions, `name with E, E` → CallExpr; a bare name is `Name` (the checker turns names of defined words into calls).
- `to name` / `to name with a, b` → Define; only allowed at top level (P11 otherwise).
- `wait E second` / `wait E seconds`.
- `otherwise if C` continues the preceding `If`; `otherwise` without a preceding `If` at the same level → P4.
- Any statement starting with a word in `GAME_WORDS` → P10 (milestone 3 replaces this).
- Assigning to a keyword (`list = 3`) → P8.

- [ ] **Step 1: Write failing tests** (compare trees with `toMatchObject`, ignoring extra fields):
  - `x = 1 + 2 * 3` → `Assign{name:'x', value: Binary{op:'+', right: Binary{op:'*'}}}`.
  - `if a is more than 5 and not b` → If cond `Logic{op:'and', left: Compare{op:'more'}, right: Not{}}`.
  - `if a\n    show 1\notherwise if b\n    show 2\notherwise\n    show 3` → one `If` with 2 branches and `otherwise` length 1.
  - `repeat 3 times`, `repeat until g is s`, `for each n from 1 to 10`, `for each c in colours` → the four loop nodes.
  - `colours = list "red", "green"` → `ListLit` with 2 items; `empty = list` → 0 items.
  - `add "blue" to colours`, `remove "red" from colours`, `show item 1 of colours`, `show length of colours`, `show random item of colours`, `show random 1 to 10`, `show round x`.
  - `to plus with a, b\n    give back a + b\ntotal = plus with 3, 4` → `Define{params:['a','b']}` then `Assign{value: CallExpr{name:'plus', args: 2}}`.
  - `greet` → `CallStmt{name:'greet', args: []}`; `name = ask "Name?"` → `Ask`; `ask "Press enter"` → `AskStmt`.
  - `wait 0.5 seconds`, `stop`.
  - Errors (exact message): `if` alone → P1; `repeat until` alone → P1b; `if yes\nshow 1` → P2 with ‹kw› `if`; `show 1\n    show 2` → P3; `otherwise` at top → P4; `repeat` → P5; `for each` → P6; `score =` → P7 with try `score = 0`; `list = 3` → P8 with `my_list`; `show )` → P9 with `)`; `ball = circle red` → P10 with `circle`; `if yes\n    to f\n        show 1` → P11.
- [ ] **Step 2: Run** `npx vitest run packages/compiler/test/parser.test.ts` → FAIL.
- [ ] **Step 3: Implement** `ast.ts` and a hand-written recursive-descent `parse` (no parser generator).
- [ ] **Step 4: Run** → PASS.
- [ ] **Step 5: Commit** `git commit -m "feat: parser"`.

### Task 5: Checker and suggestions

**Files:**
- Create: `packages/compiler/src/suggest.ts`, `packages/compiler/src/checker.ts`
- Test: `packages/compiler/test/checker.test.ts`

**Interfaces:**
- Consumes: `Program`, `KEYWORDS`.
- Produces: `function closestWord(word: string, candidates: Iterable<string>): string | null` — Levenshtein distance ≤ 2 (≤ 1 for words of 3 letters or fewer), ties broken by candidate order; `interface CheckedProgram extends Program { words: Map<string, { params: string[]; line: number }>; globals: Set<string> }`; `function check(program: Program): CheckedProgram` — throws `CompileError`; replaces `Name` nodes that refer to defined words with `CallExpr{args: []}`.

Rules: `to` words are known everywhere (hoisted). A name is known at a use if it was assigned (or is a loop name / parameter) on an earlier line in a visible scope; inside a `to` block every top-level assigned name counts as known. Unknown `CallStmt`/`Name` → C1 (suggest from KEYWORDS ∪ defined words ∪ known names) or C2 when the name is assigned later in the program. Argument count mismatch → C3. `give back` outside `to` → C4. Duplicate `to` → C5. Assigning to a defined word → C6.

- [ ] **Step 1: Write failing tests:**
  - `closestWord('shw', KEYWORDS)` → `'show'`; `closestWord('zzzzz', KEYWORDS)` → `null`.
  - `shw "hi"` → C1 `` `shw` isn't a Monsoon word. Did you mean `show`? `` with try `show "hi"`.
  - `blorp` → C1 no-suggestion form.
  - `show score\nscore = 1` → C2 with try `score = 0` on line 1.
  - `to plus with a, b\n    give back a + b\nshow plus with 1` → C3 `` `plus` needs 2 inputs (a, b), but got 1. ``.
  - `give back 1` → C4. Two `to greet` → C5 naming the first line. `to greet\n    show 1\ngreet = 3` → C6.
  - Calling a word before its `to` line is fine: `greet\nto greet\n    show 1` checks without error.
  - Inside a `to` block, a top-level name assigned later is fine: `to f\n    show score\nscore = 1\nf`.
  - `to roll\n    give back 4\nx = roll` → the `Name` becomes `CallExpr{name:'roll', args: []}`.
- [ ] **Step 2: Run** `npx vitest run packages/compiler/test/checker.test.ts` → FAIL.
- [ ] **Step 3: Implement** `suggest.ts` and `checker.ts`.
- [ ] **Step 4: Run** → PASS.
- [ ] **Step 5: Commit** `git commit -m "feat: checker with suggestions"`.

### Task 6: Runtime values and operations

**Files:**
- Create: `packages/runtime/src/values.ts`, `packages/runtime/src/ops.ts`
- Test: `packages/runtime/test/values.test.ts`, `packages/runtime/test/ops.test.ts`

**Interfaces:**
- Produces (`values.ts`): `class MonsoonList { constructor(public items: Value[]) }`; `type Value = number | string | boolean | MonsoonList`; `function formatValue(v: Value): string`; `function toAnswer(typed: string): Value`.
- Produces (`ops.ts`): `interface RuntimeOptions { random?: () => number; sliceMs?: number }`; `type Request = { kind: 'ask'; prompt: string } | { kind: 'wait'; ms: number } | { kind: 'turn' }`; `const STOP: unique symbol`; `function createRuntime(show: (text: string) => void, options?: RuntimeOptions): Rt` where `Rt` has exactly these members (all `line` arguments are the Monsoon line for errors; every error is thrown as `MonsoonRuntimeError`):
  - `at(line): void` — records the current line (`currentLine` getter)
  - `need(v, name, line)` → C2 if `v === undefined`
  - `add(a,b,line)` `sub` `mul` `div` `neg(a,line)` — R4 / R1 / R12
  - `is(a,b): boolean` `isNot` `more(a,b,line)` `less` `atLeast` `atMost` (R5) `contains(a,b,line)`
  - `yesNo(v, kw, line): boolean` — R3 unless `v` is boolean
  - `list(...items): MonsoonList` `item(list,i,line,label)` (R2, R13) `length(v,line)` `listAdd(v,list,line,label)` `listRemove(v,list,line,label)` (R11, R13) `iter(list,line,label): Value[]` (snapshot copy)
  - `random(a,b,line)` (R10; `a > b` allowed) `randomItem(list,line,label)` `round(v,line)`
  - `times(n,line): number` (R6) `range(from,to,line): Generator<number>` (R16)
  - `show(v): void` — calls `show(formatValue(v))`
  - `ask(prompt): Request` `wait(seconds,line): Request` (R14) `tick(): boolean` (true when more than `sliceMs`, default 10, has passed since the last turn) `result(v, name, line)` → R15 if `v === undefined`
  - `stop(): never` — throws `STOP`

- [ ] **Step 1: Write failing tests:**
  - `formatValue(0.1 + 0.2)` → `'0.3'`; `formatValue(7)` → `'7'`; `formatValue(true)` → `'yes'`; `formatValue(new MonsoonList(['a', 2]))` → `'a, 2'`; `formatValue('नमस्ते')` unchanged.
  - `toAnswer(' 42 ')` → `42`; `toAnswer('-3.5')` → `-3.5`; `toAnswer('Asha')` → `'Asha'`; `toAnswer('4 cats')` → `'4 cats'`.
  - `rt.add('Score: ', 5, 1)` → `'Score: 5'`; `rt.add(2, 3, 1)` → `5`.
  - `rt.div(1, 0, 3)` throws R1 on line 3; `rt.sub('a', 1, 2)` throws `` `-` only works with numbers. ``.
  - `rt.is(' paris', 'Paris')` → `true`; `rt.is(5, '5')` → `false`; `rt.contains('Hello', 'ELL', 1)` → `true`.
  - `rt.more('a', 1, 4)` throws `` `is more than` only works with numbers. ``.
  - `rt.item(rt.list('red','green'), 5, 7, 'colours')` throws `` `colours` has 2 items, so there is no item 5. ``; with one item the message says `1 item`.
  - `rt.item(rt.list('a'), 1, 1, 'x')` → `'a'` (1-based).
  - `rt.listRemove('blue', rt.list('red'), 2, 'colours')` throws `` `colours` doesn't have "blue" in it, so it can't be removed. ``.
  - `rt.listAdd(1, 5, 2, 'score')` throws `` `add … to` needs a list, but `score` isn't one. ``.
  - `[...rt.range(3, 1, 1)]` → `[3, 2, 1]`; `rt.range(1.5, 3, 1)` throws R16; `rt.times(-1, 1)` throws R6.
  - `createRuntime(s, { random: () => 0 }).random(1, 10, 1)` → `1`; with `() => 0.999999` → `10`; `rt.random(1.5, 3, 1)` throws R10.
  - `rt.yesNo(5, 'if', 2)` throws `` `if` needs a check that is yes or no, like `score is 5`. ``.
  - `rt.wait('x', 1)` throws R14; `rt.wait(0.5, 1)` → `{ kind: 'wait', ms: 500 }`.
  - `rt.need(undefined, 'score', 9)` throws C2 with try `score = 0`.
- [ ] **Step 2: Run** `npx vitest run packages/runtime/test` → FAIL.
- [ ] **Step 3: Implement** `values.ts` and `ops.ts`.
- [ ] **Step 4: Run** → PASS.
- [ ] **Step 5: Commit** `git commit -m "feat: runtime values and operations"`.

### Task 7: JavaScript generator and `compile()`

**Files:**
- Create: `packages/compiler/src/backend.ts`, `packages/compiler/src/js/generate.ts`, `packages/compiler/src/compile.ts`
- Test: `packages/compiler/test/generate.test.ts`

**Interfaces:**
- Consumes: `parse`, `check`, `CheckedProgram`, the `Rt` member names from Task 6.
- Produces: `interface Backend { name: string; generate(program: CheckedProgram): string }`; `const jsBackend: Backend`; `type CompileResult = { ok: true; js: string } | { ok: false; error: MonsoonError }`; `function compile(source: string, backend?: Backend): CompileResult` (default `jsBackend`; catches `CompileError` into `{ ok: false }`). Spec §7 sketches `errors`; this returns a single `error` because only the first error is ever shown.

**Generated-code contract** (Task 8 depends on it): the output string is the **body of a generator function with one parameter `$rt`**. Conventions:
- Monsoon names become `v_<name>`, words become `f_<name>` (avoids JS reserved words).
- All top-level assigned names are declared `let v_x;` at the top; every `Define` becomes a hoisted `function* f_name(v_a, v_b) { … }`; inside it, names assigned in its body that are not top-level names and not parameters are declared with `let` at the function top.
- Every statement starts with `$rt.at(<line>);`. Every read of a name is `$rt.need(v_x, "x", line)`.
- Calls: `(yield* f_name(args))`; a call used as a value is wrapped `$rt.result((yield* f_name(…)), "name", line)`.
- `ask P` → `(yield $rt.ask(P))`; `AskStmt` → `yield $rt.ask(P);`; `wait` → `yield $rt.wait(S, line)`; `stop` → `$rt.stop()`.
- Conditions use `$rt.yesNo(expr, "<kw>", line)` where kw is `if`, `repeat until`, `and`, `or`, `not`; `and`/`or` compile to JS `&&`/`||` over `yesNo` results.
- Every loop body ends with `if ($rt.tick()) yield { kind: 'turn' };`.
- `RepeatTimes` → `for (let i = $rt.times(N, line); i > 0; i--)`; `ForRange` → `for (v_n of $rt.range(…))`; `ForList` → `for (v_c of $rt.iter(L, line, label))`, where `label` is the source name when the list expression is a `Name`, else `"the list"` (same for `item`, `listAdd`, `listRemove`, `randomItem`).

- [ ] **Step 1: Write failing tests** (run the generated code with a tiny in-test driver: build `new GeneratorFunction('$rt', js)`, iterate it, answer `ask` requests from an array, ignore `turn`/`wait`, collect shown text):
  - `compile('show 1 + 2')` → `ok: true`, and running it shows `['3']`.
  - `compile('shw 1')` → `{ ok: false, error: { line: 1, message: <C1> } }`.
  - **Review Focus 2:** `compile('')` and `compile('# just a note\n')` → `ok: true` and run with no output.
  - `name = ask "Name?"\nshow "Hi " + name` with answer `'Asha'` → `['Hi Asha']`.
  - Functions and scope: `count = 0\nto bump\n    count = count + 1\n    bonus_points = 5\nbump\nbump\nshow count` → `['2']`; adding a last line `show bonus_points` makes `compile` fail with the C1 no-suggestion form (`bonus_points` is local to `bump`).
  - Recursion: `to fact with n\n    if n is 1\n        give back 1\n    give back n * (fact with n - 1)\nshow fact with 5` → `['120']`.
  - Names that are JS keywords work: `class = 3\nshow class` → `['3']`.
  - `for each n from 3 to 1\n    show n` → `['3','2','1']`; `for each c in list "a", "b"\n    show c` → `['a','b']`.
  - `repeat until x is 3` with `x` incremented in the body ends after 3 passes.
  - Generated JS for `repeat 2 times\n    show 1` contains `$rt.tick()`.
- [ ] **Step 2: Run** `npx vitest run packages/compiler/test/generate.test.ts` → FAIL.
- [ ] **Step 3: Implement** `backend.ts`, `js/generate.ts`, `compile.ts`; export `compile`, `jsBackend`, `Backend`, `CompileResult` from the package index.
- [ ] **Step 4: Run** the whole suite `npm test` → PASS.
- [ ] **Step 5: Commit** `git commit -m "feat: JavaScript generator and compile()"`.

### Task 8: Running programs (scheduler and hosts)

**Files:**
- Create: `packages/runtime/src/run.ts`, `packages/runtime/src/hosts/scripted.ts`, `packages/runtime/src/hosts/terminal.ts`
- Test: `packages/runtime/test/run.test.ts`, `packages/runtime/test/terminal.test.ts`

**Interfaces:**
- Consumes: `createRuntime`, `Request`, `STOP`, the generated-code contract (Task 7).
- Produces:
  - `interface Host { show(text: string): void; ask(prompt: string): Promise<string>; sleep(ms: number): Promise<void> }`
  - `type RunResult = { status: 'finished' } | { status: 'stopped' } | { status: 'error'; error: MonsoonError }`
  - `interface RunHandle { done: Promise<RunResult>; stop(): void }`
  - `function run(js: string, host: Host, options?: RuntimeOptions): RunHandle`
  - `class ScriptedHost implements Host { constructor(answers: string[]); transcript: string[] }` — `show` pushes the text; `ask` pushes `` `? ${prompt} → ${answer}` `` and resolves the next answer (rejects with `Error('ScriptedHost: no answer left for "<prompt>"')` when none are left); `sleep` resolves immediately.
  - `class TerminalHost implements Host { constructor(input: NodeJS.ReadableStream, output: NodeJS.WritableStream) ; close(): void }` — `show` writes the text and `\n`; `ask` writes `prompt + ' '` and resolves the next input line (lines queued, so piped input works); `sleep` uses `setTimeout`.

Driver: build the generator from `js`, resume it in a loop. On `{kind:'ask'}` await `host.ask` and resume with `toAnswer(answer)`; on `{kind:'wait'}` await `host.sleep(ms)`; on `{kind:'turn'}` await `host.sleep(0)`. Check the stop flag before each resume. `STOP` thrown → `finished`. `MonsoonRuntimeError` → `error` with its detail. `RangeError` (stack overflow) → R8 at `rt.currentLine`. Any other exception → R9 at `rt.currentLine`.

- [ ] **Step 1: Write failing tests** (compile with `@monsoon/compiler` in the test — dev-only import):
  - `show "hi"` with ScriptedHost → `finished`, transcript `['hi']`.
  - `age = ask "Age?"\nshow age + 1` with answers `['13']` → transcript `['? Age? → 13', '14']`.
  - `show 1\nstop\nshow 2` → `finished`, transcript `['1']`.
  - `show item 3 of list "a"` → `error` with R2 on line 1.
  - Stoppable loop: `x = 0\nrepeat until x is -1\n    x = x + 1`; call `stop()` after 50 ms → `done` resolves `stopped` within 1 s.
  - `wait 0.2 seconds` calls `host.sleep(200)`.
  - **Review Focus 3:** `to loop\n    loop\nloop` → `error`, message R8, line 2.
  - **Review Focus 4:** running `'$rt.at(4); null.x;'` directly → `error` with R9 on line 4, and the result contains no `TypeError` text.
  - TerminalHost: with a `PassThrough` input containing `"Asha\n"`, `name = ask "Name?"\nshow "Hi " + name` writes `"Name? Hi Asha\n"` to the output stream.
- [ ] **Step 2: Run** `npx vitest run packages/runtime/test/run.test.ts packages/runtime/test/terminal.test.ts` → FAIL.
- [ ] **Step 3: Implement** `run.ts`, `hosts/scripted.ts`, `hosts/terminal.ts`; export them.
- [ ] **Step 4: Run** `npm test` → PASS.
- [ ] **Step 5: Commit** `git commit -m "feat: run programs with stop, ask and wait"`.

### Task 9: The `monsoon` command

**Files:**
- Create: `packages/cli/src/main.ts`, `packages/cli/bin/monsoon.js`
- Modify: `packages/cli/package.json` (name `monsoon-lang`, `bin`, deps on the two workspace packages)
- Test: `packages/cli/test/main.test.ts`

**Interfaces:**
- Consumes: `compile`, `run`, `formatError`, `TerminalHost`, `Host`.
- Produces: `interface CliIO { out(text: string): void; err(text: string): void; readFile(path: string): string | null; host: Host; onInterrupt(stop: () => void): void }`; `function main(argv: string[], io: CliIO): Promise<number>` (exit code). `bin/monsoon.js` calls it with real IO (`process.stdout/stderr`, `fs.readFileSync` returning `null` on ENOENT, a `TerminalHost` on stdin/stdout, `process.once('SIGINT', …)`), sets `process.exitCode`, and closes the host.

Behaviour (exact copy):
- `monsoon run <file>` — missing file: err `Can't find <file>. Check the file name and the folder you're in.` → 1. Compile error: err `formatError(error)` → 1. Runtime error: err `formatError(error)` → 1. Finished or stopped → 0.
- `monsoon check <file>` — no problems: out `No problems found in <file>.` → 0; compile error → err + 1.
- `monsoon`, `monsoon help`, `monsoon --help` → out the usage text below → 0. Unknown command → err usage → 1. `monsoon --version` → out the version from `packages/cli/package.json` → 0.

```text
Monsoon — a programming language for first-time coders

  monsoon run <file.mon>     run a program
  monsoon check <file.mon>   look for mistakes without running
```

- [ ] **Step 1: Write failing tests** with a fake `CliIO` (ScriptedHost, in-memory files):
  - `run hello.mon` (`show "Hello"`) → 0, host transcript `['Hello']`.
  - `run missing.mon` → 1, err contains `Can't find missing.mon.`.
  - `run bad.mon` (`shw 1`) → 1, err starts `Line 1: \`shw\` isn't a Monsoon word.`.
  - `check good.mon` → 0, out `No problems found in good.mon.`; `check bad.mon` → 1.
  - `run oops.mon` (`show 1 / 0`) → 1, err `Line 1: You can't divide by zero.`.
  - **Review Focus 2:** `run empty.mon` (`''`) → 0 with no output.
  - `[]` and `['--help']` → 0 with the usage text; `['fly']` → 1.
- [ ] **Step 2: Run** `npx vitest run packages/cli/test/main.test.ts` → FAIL.
- [ ] **Step 3: Implement** `main.ts` and `bin/monsoon.js`.
- [ ] **Step 4: Run** `npm test` → PASS; then `npm run build && printf 'show "Hi"\n' > /tmp/hi.mon && node packages/cli/bin/monsoon.js run /tmp/hi.mon` → prints `Hi`.
- [ ] **Step 5: Commit** `git commit -m "feat: monsoon run and check"`.

### Task 10: Examples and golden tests

**Files:**
- Create: `examples/hello.mon`, `examples/greeter.mon`, `examples/times-table.mon`, `examples/quiz.mon`, `examples/tip-calculator.mon`, `examples/guess-the-number.mon` (exactly as spec 5.11), `examples/rock-paper-scissors.mon`, `examples/story.mon`, `examples/namaste.mon` (Review Focus 5: shows Hindi text and an emoji), and `examples/expected/<name>.json` for each
- Create: `test/examples.test.ts`
- Modify: `README.md` (how to run: `npm install`, `npm run build`, `node packages/cli/bin/monsoon.js run examples/guess-the-number.mon`)

**Interfaces:**
- Consumes: `compile`, `run`, `ScriptedHost`.
- Produces: golden-file format `{ "answers": string[], "transcript": string[] }`.

- [ ] **Step 1: Write the golden test** `test/examples.test.ts`: for every `examples/*.mon`, read `examples/expected/<name>.json`, compile (assert `ok`), run with `new ScriptedHost(answers)` and `{ random: () => 0 }` (so `random a to b` gives `a` and `random item` gives the first item), assert result `finished` and `host.transcript` equals `transcript`. Also assert every `.mon` file has an expected file.
- [ ] **Step 2: Run** `npx vitest run test/examples.test.ts` → FAIL (no examples yet).
- [ ] **Step 3: Write the examples and expected files.** Each example uses only words from this milestone and is at most about 20 lines; together they use every statement kind at least once (quiz: lists + text comparison ignoring capitals; tip-calculator: maths + `round`; times-table: `for each … from`; story: `if/otherwise if/otherwise` + `to` words; rock-paper-scissors: `random item of` + `repeat until`). For guess-the-number, `random` gives 1, answers `["5", "1"]`, transcript `["? Guess my number → 5", "Too high", "? Guess again → 1", "You got it!"]`.
- [ ] **Step 4: Run** `npm test` → PASS; then run each example by hand once with `node packages/cli/bin/monsoon.js run examples/<name>.mon` to check it reads well in a real terminal.
- [ ] **Step 5: Commit** `git commit -m "feat: example programs with golden tests"`.

---

## After this plan

Next plans, one per remaining spec milestone, each written when the previous one is
merged: **2 Playground**, **3 Games** (replaces P10 with the game words), **4 Sharing**
(share links, play view, `monsoon build`), **5 Launch** (README, GitHub Pages, npm
publish — pushing and publishing only with the owner's go-ahead).
