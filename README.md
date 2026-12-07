# Monsoon

Monsoon is a simple programming language for you my pookies (oh and you can make games with it too)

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

More programs to try are in the [`examples/`](https://github.com/Sambit1110/monsoon/tree/main/examples) folder on GitHub. Copy one into a file, or clone the repo. To find mistakes in your `hello.mon` without running it:

```bash
monsoon check hello.mon
```

To see the instructions Monsoon turns your `hello.mon` into:

```bash
monsoon bytecode hello.mon
```

### Make a game

Monsoon is also for making games. Games arrive in Monsoon 0.2.0, which isn't released yet. Monsoon 0.1.0 can't run them, so this section is for when 0.2.0 comes out.

Save this as `move-a-ball.mon`:

```
# Move a ball with the arrow keys. Each press moves it one tile.
background black
ball = circle red

when left key
    move ball left 1

when right key
    move ball right 1

when up key
    move ball up 1

when down key
    move ball down 1
```

Then run it:

```bash
monsoon run move-a-ball.mon
```

A window opens with a red ball in it. Press the arrow keys to move the ball. Press Esc to close the window.

A game can also have a world drawn as a map. Each letter in the map is a thing, and the lines above the map say what the letters mean:

```
T is tree, solid
c is coin
@ is hero, picture knight
world
    TTTTTTTT
    T@....cT
    T......T
    T.c....T
    TTTTTTTT
hero moves with arrow keys
camera follows hero
```

Games can use pictures and sounds too. Monsoon comes with some built in:

```
hero = picture knight at 10.5, 8
play sound coin
```

More games are in the [`examples/games/`](https://github.com/Sambit1110/monsoon/tree/main/examples/games) folder on GitHub.
