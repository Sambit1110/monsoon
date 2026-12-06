# Monsoon

Monsoon is a programming language for people writing code for the very first time. Work in progress.

```text
secret = random 1 to 10
guess = ask "Guess my number"

repeat until guess is secret
    if guess is more than secret
        print "Too high"
    else
        print "Too low"
    guess = ask "Guess again"

print "You got it!"
```

## Try it

Monsoon has its own compiler and virtual machine, so there is nothing else to install first.

On Mac or Linux, paste this into a terminal:

```bash
curl -fsSL https://raw.githubusercontent.com/Sambit1110/monsoon/main/install.sh | sh
```

On Windows, paste this into PowerShell:

```powershell
irm https://raw.githubusercontent.com/Sambit1110/monsoon/main/install.ps1 | iex
```

### Your first program

Open a new terminal (so it picks up the new `monsoon` command). In any text editor, make a file called `hello.mon` that contains this one line:

```
print "Hello, world!"
```

Then run it from the folder where you saved it:

```bash
monsoon run hello.mon
```

More programs to try are in the [`examples/`](https://github.com/Sambit1110/monsoon/tree/main/examples) folder on GitHub. Copy one into a file, or clone the repo. To find mistakes in a program without running it:

```bash
monsoon check examples/quiz.mon
```

To see the instructions Monsoon turns a program into:

```bash
monsoon bytecode examples/hello.mon
```
