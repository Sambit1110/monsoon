# Monsoon: design

**Status:** draft for approval · **Date:** 2026-12-05 · **Owner:** Sambit

Decisions marked **(owner)** were made by Sambit in conversation. **(call)** marks
decisions made while writing this document; they are proposals Sambit can
overturn.

---

## 1. Intent and why

Monsoon is a new programming language, with its own compiler, for people writing code for
the very first time: school and college students who have never programmed. **(owner)**

The goal is a language **simpler than Python**, and to make it well known as an
open-source project on GitHub. It is Sambit's personal project, not a Hextrove product.
**(owner)**

What "simple" means here: a student can read any line out loud and guess what it does.
Plain English words, no symbols to memorise, one obvious way to do each thing, and error
messages that teach instead of scold.

What students make with it: text programs (quizzes, calculators, guessing games) first,
then small games on a screen, like moving a ball with the arrow keys. **(owner)** Anything
they make can be shared as a link a friend opens on any phone. **(owner)**

### What success looks like

- A first-timer opens the playground and runs a working program within a minute, with
  nothing to install and no account.
- A student builds a game they can play in under 10 lines and sends the link to a friend.
- Developers who find the repo star it because the idea lands in ten seconds (the README
  shows the 6-line game next to its ~25-line Python version) and because the compiler is
  readable and built from scratch.

## 2. Goals, non-goals, anti-goals

**Goals (version 1)**
- A small language (about 30 words) covering values, names, decisions, loops, lists,
  functions, and simple games.
- A real compiler: Monsoon source in, JavaScript out. **(owner)**
- A browser playground: editor, Run, Stop, output panel, game screen, examples, share
  links. Laptop first. **(owner)**
- A command-line tool so developers can run `.mon` files on their own machine.
- Error messages good enough that people screenshot them.

**Non-goals (version 1)**
- WebAssembly output. It comes later as a second output of the same compiler. **(owner)**
- A phone-friendly editor. Shared games must play on phones, but writing code is laptop
  first. **(owner)**
- Keywords in Hindi or other languages (a strong later feature).
- Images, sounds, accounts, servers, short links, imports, files, classes or objects.

**Anti-goals: things that would make Monsoon a failure even if it works**
- A student has to memorise a symbol to do something basic (`:`, `{}`, `;`, `==`, `[]`).
- Two ways to do the same thing.
- A student ever sees a JavaScript error, a stack trace, or the word "undefined".
- A program can freeze the browser tab.
- Trying Monsoon needs an install, an account, or an internet connection after the page
  loads.
- The language grows towards a general-purpose language at the expense of simplicity.

## 3. Constraints

- Open source on GitHub under the MIT licence. **(owner: GitHub first, own website later
  if needed; call: MIT)**
- Repo: `github.com/Sambit1110/monsoon` (free as of 2026-12-05). The GitHub organisation
  name `monsoon-lang` is also free; Sambit may want to reserve it (only Sambit can, with their own login).
- npm: the name `monsoon` is taken, so the package is **`monsoon-lang`**; the command it
  installs is still `monsoon`. **(call)**
- File extension: **`.mon`**. **(call)**
- Compiler written in TypeScript with **zero runtime dependencies**, so anyone can read the
  whole thing. The playground may use libraries (React, CodeMirror 6). **(call)**
- Command-line tool needs Node.js 20 or newer. Playground supports current Chrome, Edge,
  Firefox and Safari, and must stay light enough for low-end school-lab laptops.
- Git commits are authored by Sambit only, with no co-author lines.

## 4. Approaches considered

| Approach | Trade-off | Outcome |
|---|---|---|
| **A. TypeScript compiler, outputs JavaScript** | Fastest to build and test; same tools Sambit uses (TypeScript, Vite, React, CodeMirror); browsers run JavaScript directly. Needs generated code that can pause. | **Picked** (owner) |
| B. Rust compiler, outputs WebAssembly | Faster and sounds impressive, but much slower to build and change; beginner programs are tiny, so speed buys nothing; splits the project across two languages. | Rejected |
| C. Interpreter in TypeScript (no translation step) | Simplest; pausing comes free. But it is not a compiler, and moving to one later means rewriting the core. | Rejected |

WebAssembly is planned as a **second output**, not a rewrite: the compiler's last step
("what to turn code into") sits behind one interface so a WebAssembly generator can be
added beside the JavaScript one. **(owner: JavaScript first, WebAssembly later)**

## 5. The language

### 5.1 How code looks

- One instruction per line.
- Blocks (the lines that belong to an `if`, `repeat`, `when`, `to`, etc.) are **indented**
  under it. No colons, no braces, no `end`. The editor indents automatically after a block
  line. Tabs or spaces both work; mixing them inside one block is an error that explains
  itself. **(call)**
- Round brackets are allowed only for grouping maths: `(price + tip) * 2`.
- Notes for humans start with `#`. **(call)**
- Words and names ignore capital letters: `Score`, `SCORE` and `score` are the same name.
  **(call: beginners mistype case constantly; a case-only difference is never what they
  meant)**
- Only straight double quotes make text: `"hello"`. Curly quotes pasted from documents are
  accepted and treated as straight. **(call)**

### 5.2 Values and names

- Numbers: `5`, `3.5`, `-2`.
- Text: `"Hello"`.
- Yes/no: `yes`, `no`.
- Lists: `list "red", "green", "blue"` (see 5.7).
- Shapes (games only, see 5.9).

Give a value a name with `=`:

```text
score = 0
name = "Asha"
score = score + 1
```

A name starts with a letter and may contain letters, digits and `_`. A Monsoon word
(`show`, `if`, …) can't be a name; the error says so and suggests another.

### 5.3 Showing and asking

```text
show "Hello!"
name = ask "What's your name?"
show "Nice to meet you, " + name
```

- `show` puts a value in the output panel. (With a shape it makes the shape visible
  instead; see 5.9.) **(owner: `show`, not `say`)**
- `ask` shows the question, waits for the student to type an answer, and gives it back.
  If the answer is a number, it comes back as a number, so `age = ask "Age?"` then
  `age + 1` works without conversion. **(call)**

### 5.4 Maths and joining text

- `+ - * /` with normal maths order, round brackets for grouping.
- `random 1 to 10` gives a whole number from 1 to 10, both included.
- `round x` rounds to the nearest whole number.
- `+` with text joins: `"Score: " + 5` gives `"Score: 5"`. Numbers are shown rounded to
  10 significant digits, so `0.1 + 0.2` shows `0.3`. **(call)**
- Dividing by zero is a teaching error, never `Infinity`.

### 5.5 Decisions

```text
if score is more than 50
    show "You passed"
otherwise if score is 50
    show "Just made it"
otherwise
    show "Try again"
```

Comparisons: `is`, `is not`, `is more than`, `is less than`, `is at least`, `is at most`,
`contains` (text and lists). Combine with `and`, `or`, `not`.

- Comparing text ignores capitals and spaces at either end, so a quiz answer of
  `" paris"` **is** `"Paris"`. **(call: quizzes are a core first program, and a case
  mismatch is never a wrong answer to a beginner)**
- A number and a text are never equal to each other. (`ask` already turns typed numbers
  into numbers, so this rarely comes up.)

### 5.6 Repeating

```text
repeat 3 times
    show "Keep going!"

repeat until guess is secret
    guess = ask "Guess again"

for each n from 1 to 10
    show n * 7

for each colour in colours
    show colour
```

That is the whole set: a count, an until, and `for each` over a range or a list. There
is no `while` (it would be a second way to write `until`). **(call)**

- `repeat until` checks before each pass, so if the condition is already true the block
  runs zero times.
- `for each n from 10 to 1` counts down. Ranges go up or down by 1.
- The word `to` has three jobs, always told apart by position: at the start of a line it
  makes a new word (5.8); after a number it means a range (`1 to 10`); after `move …` it
  means a destination (`move ball to 0, 0`).

### 5.7 Lists

```text
colours = list "red", "green"
add "blue" to colours
remove "red" from colours
show item 1 of colours        # lists start at 1, like people count
show length of colours
show random item of colours
```

- Item numbers start at **1**. **(call)**
- Asking for an item that isn't there is a teaching error: "colours has 2 items, so there
  is no item 5."
- `length of` also works on text.

### 5.8 Making your own words (functions)

```text
to greet with name
    show "Hello, " + name

greet with "Asha"

to plus with a, b
    give back a + b

total = plus with 3, 4
```

- `to <word>` makes a new word; `with` lists what it needs, separated by commas.
- `give back` returns a value.
- **Scope rule (call):** names made inside a `to` block belong to it. Names made outside
  are visible everywhere, and setting one inside a `to` block changes the outside one.
  (This avoids Python's `global` keyword, which beginners trip over constantly in games.)

### 5.9 Games

**Superseded:** the games design (`docs/superpowers/specs/2026-12-06-monsoon-games-design.md`) replaces this section.

**The screen.** A square game screen, 400 × 400 points. The middle is `0, 0`; `x` goes
right, `y` goes **up**, like a maths-class graph. Edges are at -200 and 200. **(call)**

**Making shapes.**

```text
ball = circle red
player = square green size 40 at 0, -150
score_label = text "Score: 0" at 0, 170
background blue
```

- Shapes: `circle`, `square`, `text "…"`.
- After the shape: an optional colour, then optional `size N` and `at X, Y`, in any order.
  Defaults: colour white, size 30, at `0, 0`. **(call)**
- Positions are always written `X, Y` with a comma, like a point on a graph. The comma
  keeps `at 0, -150` from being read as `0 - 150`. **(call)**
- Colours (fixed list in version 1): red, orange, yellow, green, blue, purple, pink, brown,
  black, white, grey. Unknown colours are a teaching error that lists them.
- A shape appears as soon as it is made; it stays on screen and redraws itself. Students
  never clear or redraw anything. **(owner: "ball = circle red / move ball left 10")**

**Changing shapes.**

```text
move ball left 10            # also right, up, down
move ball to 0 0
x of ball = 100              # x, y, size, colour, text can be read and set
                             # (x and y are property names, not reserved words)
size of ball = size of ball + 5
text of score_label = "Score: " + score
hide ball
show ball
```

**Things that happen.** Event blocks run whenever their event happens, for as long as the
program runs:

```text
when left key                # left, right, up, down, space, or a letter: when a key
    move player left 20

when ball touches player     # fires once each time they start touching
    score = score + 1

when ball touches edge
    move ball to 0, 150

when ball is clicked         # also works for taps on phones
    hide ball

every 1 second
    move ball down 20

forever                      # runs about 30 times a second
    move ball down 2
```

**How a program runs.** The lines outside event blocks run first, top to bottom. If the
program has any `when`, `every` or `forever` blocks, it keeps running after that until the
student presses Stop or a line says `stop`. `wait 1 second` (or `wait 0.5 seconds`) pauses
the block it is in.

**Phones.** When a shared game uses key events, the play view shows on-screen buttons for
exactly those keys. **(call)**

### 5.10 The complete word list (version 1)

`show` `ask` · `if` `otherwise` · `is` `not` `more` `less` `than` `at` `least` `most`
`contains` `and` `or` · `repeat` `times` `until` `for` `each` `from` `to` `in` · `list`
`add` `remove` `item` `of` `length` `random` `round` · `with` `give` `back` · `yes` `no`
· `stop` `wait` `second` `seconds` · `circle` `square` `text` `size` `background` `move`
`left` `right` `up` `down` `hide` `when` `key` `touches` `edge` `clicked` `every`
`forever` · colour names

### 5.11 Example programs (shipped in `examples/`, all tested)

**Guess the number**

```text
secret = random 1 to 10
guess = ask "Guess my number"

repeat until guess is secret
    if guess is more than secret
        show "Too high"
    otherwise
        show "Too low"
    guess = ask "Guess again"

show "You got it!"
```

**Catch the star**

```text
score = 0
background black
player = square blue size 50 at 0, -160
star = circle yellow size 20 at 0, 180
label = text "Score: 0" at -140, 180

when left key
    move player left 20

when right key
    move player right 20

forever
    move star down 3

when star touches player
    score = score + 1
    text of label = "Score: " + score
    x of star = random -180 to 180
    y of star = 180

when star touches edge
    show "Game over! You scored " + score
    stop
```

Other examples to ship: hello, name greeter, times table, quiz with score, tip
calculator, rock-paper-scissors, a "choose your path" story, move-a-ball, bouncing ball.

## 6. Error messages

Every error a student can see follows one pattern:

> **Line 4:** what went wrong, in plain words. How to fix it.
> **Try:** `a corrected version of their own line`

Rules:
- Point at the student's line and words, never at generated JavaScript.
- Use the student's own names in the message.
- Suggest the closest word for typos: "`shw` isn't a Monsoon word. Did you mean `show`?"
- **Catch habits from other languages** and translate them. This is a headline feature:
  - `print("hi")` → "In Monsoon, use `show` to put text on the screen. Try: `show "hi"`"
  - `if x > 5:` → "Monsoon uses words instead of symbols. Try: `if x is more than 5`"
  - `if score = 5` → "To compare, use `is`. Try: `if score is 5`"
  - `score++`, `score += 1` → "Try: `score = score + 1`"
  - `colours[0]` → "Try: `item 1 of colours`. Lists start at 1 in Monsoon."
- Runtime errors (wrong item number, dividing by zero, a name with no value yet, joining a
  shape with text) use the same pattern and stop the program cleanly.
- Show the first error only. Beginners fix one thing at a time. **(call)**

The full catalogue of version-1 errors, each with its exact message and a test, is part of
the plan.

## 7. The compiler

Pipeline, each step its own module:

1. **Read** the source into tokens (words, numbers, text, indents and outdents).
2. **Parse** tokens into a syntax tree (hand-written recursive descent; no parser
   generator, so the code stays readable).
3. **Check** the tree: names used before they have a value, unknown words, wrong number of
   inputs to a `to` word, unknown colours, events in the wrong place.
4. **Generate** JavaScript from the tree, behind a `Backend` interface so a WebAssembly
   generator can be added later.

Public entry point (exact signature left to the plan):
`compile(source) → { ok, js, errors, lineMap }`, where every error carries a line,
column, message and suggestion.

**Pausing.** Generated code must be able to pause so that `ask` waits for an answer,
`wait` works, the Stop button works, and a loop that never ends can't freeze the tab. The
approach: every Monsoon block compiles to a JavaScript generator function; a small
scheduler in the runtime resumes them, giving the browser a turn regularly. Each generated
statement records its Monsoon line, so the playground can show the running line and errors
point at the right place. **(call)**

**Runtime library** (separate package): `show`, `ask`, maths, lists, text, the scheduler,
and the game screen (drawing on a `<canvas>`, keys, clicks, collisions). Two hosts:
- **Browser host**: output panel, ask box, canvas.
- **Terminal host** (for the command line): `show` prints, `ask` reads a line.

## 8. The playground

A web page on GitHub Pages (`sambit1110.github.io/monsoon`), built and deployed by a
GitHub Actions workflow on every push to `main`. **(call)**

```text
┌──────────────────────────────────────────────────────────────┐
│ Monsoon        Examples ▾                 ▶ Run  ■ Stop  Share │
├───────────────────────────────┬──────────────────────────────┤
│ 1  secret = random 1 to 10    │  ┌────────────────────────┐  │
│ 2  guess = ask "Guess my num" │  │      game screen       │  │
│ 3                             │  │ (only when the program │  │
│ 4  repeat until guess is sec  │  │   uses game words)     │  │
│ 5      show "Nope, try again" │  └────────────────────────┘  │
│                               │  Output                      │
│                               │  > Guess my number  [ 4   ]  │
│                               │    Nope, try again           │
└───────────────────────────────┴──────────────────────────────┘
```

- **Editor**: CodeMirror 6 with Monsoon colouring, auto-indent after block lines, and the
  error shown under the line it belongs to.
- **Run / Stop**; the running line is highlighted.
- **Output panel** shows `show` messages; `ask` appears as an input box inside it.
- **Game screen** appears only when the program uses game words.
- **Examples** menu loads the shipped examples.
- The student's code is kept in the browser between visits (local storage), so a refresh
  never loses work.

### Share links

- **Share** compresses the code into the link itself (`…/monsoon/#play=<data>`). No
  server, no account, nothing stored anywhere. Compression uses the browser's built-in
  `CompressionStream`, so no extra library. **(owner: share by link; call: code in the
  link for version 1)**
- Opening a link shows the **play view**: the game or program fills the screen, with
  on-screen buttons for any keys the game uses, a small "Made with Monsoon" line, and two
  buttons: **See the code** and **Make your own**. Every shared game advertises the
  language.
- Very long programs make long links; warn above about 8 KB of code. Short links
  (`/g/abc12`) are a later feature.

## 9. The command-line tool

Installed with `npm install -g monsoon-lang`, giving the `monsoon` command:

- `monsoon run file.mon` runs a text program in the terminal. If the program uses game
  words, it starts a small local server and opens the game in the browser.
- `monsoon build file.mon` writes one self-contained `file.html` that plays the program
  anywhere, offline.
- `monsoon check file.mon` prints errors without running.

## 10. Repo layout

npm workspaces: **(call)**

```text
monsoon/
  packages/compiler/    tokenizer, parser, checker, JS generator (zero dependencies)
  packages/runtime/     show/ask, scheduler, game screen; browser and terminal hosts
  packages/cli/         the `monsoon` command (published as monsoon-lang)
  apps/playground/      Vite + React + CodeMirror site, deployed to GitHub Pages
  examples/             the shipped .mon programs
  docs/                 language guide; this design
  README.md  LICENSE (MIT)
```

## 11. Testing

- Vitest everywhere.
- Tokenizer and parser unit tests.
- **Golden tests**: every file in `examples/` compiles, runs on the terminal host with
  scripted answers to `ask`, and produces the expected output.
- **Error tests**: every error in the catalogue has a test asserting the exact message.
- Game tests run the runtime with a fake canvas and fake clock (key presses, touches,
  `every`, `forever`).
- A test that a loop that never ends can still be stopped.
- Playground pieces are tested with Testing Library.

## 12. Order of work (milestones)

1. **Text language + command line**: show, ask, maths, decisions, loops, lists,
   functions, errors; `monsoon run` and `monsoon check` work in the terminal.
2. **Playground**: editor, Run/Stop, output panel with `ask`, inline errors, examples.
3. **Games**: game screen, shapes, moving, events, collisions.
4. **Sharing**: share links, play view, `monsoon build`.
5. **Launch**: README (6-line game, GIF, Python comparison), GitHub Pages deploy, npm
   publish. Publishing and pushing only with Sambit's go-ahead.

**Later (not in version 1):** WebAssembly output, phone-friendly editor, Hindi keywords,
short links, images and sounds, step-by-step lessons.

## 13. Left to the builder

- Syntax-tree shapes, module boundaries inside each package, and exact type names.
- Scheduler details (how often to give the browser a turn).
- Exact colour values, editor theme, and the playground's visual design.
- Collision method (bounding circles/boxes are fine for version 1).
- Compression format of the share-link data.
