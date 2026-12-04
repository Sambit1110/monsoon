# Monsoon

Monsoon is a programming language for people writing code for the very first time. Work in progress.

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

## Try it

You need [Node.js](https://nodejs.org) 20 or newer. In this folder, run once:

```bash
npm install
npm run setup
```

Now `monsoon` works from any folder:

```bash
monsoon run examples/guess-the-number.mon
```

More programs to try are in [`examples/`](examples). To find mistakes in a program without running it:

```bash
monsoon check examples/quiz.mon
```
