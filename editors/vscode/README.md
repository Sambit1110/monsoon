# Monsoon for VS Code

Colours and a Run button for [Monsoon](https://github.com/Sambit1110/monsoon) programs and games (`.mon` files).

![A Monsoon game open in VS Code, coloured, with the ▶ Run button in the top right](https://raw.githubusercontent.com/Sambit1110/monsoon/main/docs/media/vscode.png)

## What it does

- **Colours.** Monsoon words, game words, colours, numbers, text in quotes, notes (`# ...`) and the name after `to` each get their own colour.
- **Run button.** Press ▶ in the top right of a `.mon` file (or run **Monsoon: Run Monsoon file** from the Command Palette). It saves the file and runs `monsoon run` in a terminal called "Monsoon", where you can answer `ask` questions.
- **Typing help.** Lines that start a block (`if`, `else`, `repeat`, `for each`, `to`, ...) indent the next line for you, `"` and `(` close themselves, and **Toggle Line Comment** adds or removes `#`.

The Run button needs Monsoon itself. If it isn't installed, the extension tells you the one line to paste to install it.

## Install it from this folder

You need [Node.js](https://nodejs.org). In this folder (`editors/vscode`), run:

```bash
npm install
```

```bash
npm run package
```

That makes `monsoon-0.2.1.vsix`. Install it into VS Code with:

```bash
code --install-extension monsoon-0.2.1.vsix
```

Then open any `.mon` file.

## Adding a word

The grammar in `syntaxes/monsoon.tmLanguage.json` has three word lists, `keywords`, `game-words` and `colours`. They are copies of `KEYWORDS`, `GAME_WORDS` and `COLOURS` in `crates/monsoon/src/tokens.rs`. When a word is added to Monsoon, add it to the same list in the grammar. `cargo test` fails if the two don't match.
