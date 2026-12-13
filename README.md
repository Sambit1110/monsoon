# Monsoon

Monsoon is a simple programming language for you my pookies (oh and you can make games with it too)

Here is a whole game in Monsoon. A knight collects coins while a slime chases him:

```monsoon
# Walk the knight to the coins with the arrow keys. The slime is coming!
ground grass
hero = picture knight
hero moves with arrow keys
slime = picture slime at 3, 3
slime chases hero
coin = picture coin at 16, 4

when hero touches coin
    play sound coin
    move coin to random 2 to 19, random 2 to 14
```

Save it as `knight-and-slime.mon`, install Monsoon (below), and run `monsoon run knight-and-slime.mon`. Walk with the arrow keys; Esc closes the window.

### The same game in Python

Here is the same game in Python with pygame, a popular way to make games in Python. It is 29 lines to Monsoon's 9 (leaving out blank lines and notes), and it still has no pictures or sound. Python has none built in, so you would have to find picture and sound files and load them yourself. Here the knight is a grey square, the slime a green circle and the coin a yellow one.

```python
import random
import pygame

TILE = 32
pygame.init()
screen = pygame.display.set_mode((20 * TILE, 15 * TILE))
clock = pygame.time.Clock()

hero = pygame.Vector2(10.5, 8)
slime = pygame.Vector2(3, 3)
coin = pygame.Vector2(16, 4)

running = True
while running:
    dt = clock.tick(60) / 1000
    for event in pygame.event.get():
        if event.type == pygame.QUIT:
            running = False

    keys = pygame.key.get_pressed()
    hero.x += (keys[pygame.K_RIGHT] - keys[pygame.K_LEFT]) * 3 * dt
    hero.y += (keys[pygame.K_DOWN] - keys[pygame.K_UP]) * 3 * dt
    hero.x = pygame.math.clamp(hero.x, 0.5, 19.5)
    hero.y = pygame.math.clamp(hero.y, 0.5, 14.5)
    slime.move_towards_ip(hero, 3 * dt)

    if hero.distance_to(coin) < 1:
        coin.update(random.randint(2, 19), random.randint(2, 14))

    screen.fill("forestgreen")
    pygame.draw.circle(screen, "gold", coin * TILE, TILE / 3)
    pygame.draw.circle(screen, "limegreen", slime * TILE, TILE / 2)
    pygame.draw.rect(screen, "silver", (hero * TILE - (TILE / 2, TILE / 2), (TILE, TILE)))
    pygame.display.flip()

pygame.quit()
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

On Linux, games need a desktop, because they open a window. Text programs work anywhere.

### Your first program

Open a new terminal (so it picks up the new `monsoon` command). In any text editor, make a file called `hello.mon` that contains this one line:

```monsoon
print "Hello, world!"
```

Then run it from the folder where you saved it:

```bash
monsoon run hello.mon
```

Programs don't need a window. This one asks you to guess a number:

```monsoon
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

More programs to try are in the [`examples/`](examples) folder. Copy one into a file, or clone the repo. To find mistakes in your `hello.mon` without running it:

```bash
monsoon check hello.mon
```

To see the instructions Monsoon turns your `hello.mon` into:

```bash
monsoon bytecode hello.mon
```

### Make a game

Monsoon is also for making games.

Save this as `move-a-ball.mon`:

```monsoon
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

```monsoon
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

People can talk. Stand next to the old man, face him and press space, and the game starts the `when` block. `say` shows a speech box, and `choose` shows buttons (up and down move, space picks):

```monsoon
T is tree, solid
@ is hero, picture knight
o is old_man
world
    TTTTTTTT
    T@.o...T
    TTTTTTTT
hero moves with arrow keys

when hero talks to old_man
    say "Hello, traveller!"
    answer = choose "Tell me more", "Goodbye"
    if answer is "Tell me more"
        say "The cave to the east is full of slimes."
```

A game can have more than one map. Each `area` has a name, and a digit in a map is a door. Put the same digit in two areas and the hero walks between them. Doors carry the thing that `moves with arrow keys`. `go to cave` also takes the hero there, and `when hero enters cave` runs when they arrive:

```monsoon
T is tree, solid
R is rock, solid
@ is hero, picture knight
area village
    TTTTTTTT
    T@....1T
    TTTTTTTT

area cave
    RRRRRRRR
    R1.....R
    RRRRRRRR
hero moves with arrow keys

when hero enters cave
    say "It is dark in here."
```

The finished [tiny RPG](examples/games/tiny-rpg.mon) in the `examples/games/` folder puts these together.

Games can use pictures and sounds too. Monsoon comes with some built in:

```monsoon
hero = picture knight at 10.5, 8
play sound coin
```

More games are in the [`examples/games/`](examples/games) folder.

Learn every game word: [the games guide](docs/games.md).

See every built-in picture and sound: [built-ins](docs/built-ins.md).
