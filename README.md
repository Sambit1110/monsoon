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

Now `monsoon` works from any folder:

```bash
monsoon run examples/hello.mon
```

More programs to try are in [`examples/`](examples). To find mistakes in a program without running it:

```bash
monsoon check examples/quiz.mon
```

To see the instructions Monsoon turns a program into:

```bash
monsoon bytecode examples/hello.mon
```
