# Making games with Monsoon

This guide shows every word Monsoon has for games, one small example at a time. Each example is a whole program: copy it into a file, like `game.mon`, and run it with `monsoon run game.mon`.

The pictures and sounds you can use by name are on the [built-ins page](built-ins.md).

## Running a game

A program opens a game window when it makes a shape or a picture, sets a `background`, has a map, or has a `when`, `every` or `forever` block. Any other program runs in the terminal, like before.

```monsoon
background blue
```

This opens a blue window. The window's title is your file's name.

- Press **Esc**, or close the window, to end the game.
- `print` in a game shows the text at the bottom of the screen for 3 seconds, and in the terminal too.
- `stop` freezes the game and shows "The game has ended. Press Esc to close."
- If something goes wrong while the game runs, it freezes and shows what happened, in the window and in the terminal.

A game can't use `ask`. To ask the player something, use `choose` (see [Talking](#talking)).

## Positions and sizes

The screen is 20 tiles wide and 15 tiles tall. A position is written `column, row`, counted from the top-left corner and starting at 1, so `1, 1` is the top-left tile and `20, 15` is the bottom-right one. Halves are allowed: `10.5, 8` is the middle of the screen.

Sizes are in tiles too. A shape is 1 tile big unless you say otherwise.

## Shapes and text

```monsoon
background black
ball = circle red at 10.5, 8
box = square green size 2 at 4, 4
label = text "Hello!" at 10.5, 2
```

- `circle` and `square` make a shape in a colour. Add `size` to make it bigger or smaller, and `at` to say where it goes. Without `at`, it goes in the middle of the screen.
- `text` puts words on the screen.
- `background` sets the colour behind everything.

The colours are on the [built-ins page](built-ins.md#colours).

You can read and change a shape's size, and a text's words:

```monsoon
ball = circle red
label = text "Score: 0" at 3, 1
size of ball = 3
text of label = "Score: 10"
```

To take a shape off the screen, use `remove ball`. The word `hide` is saved for later: Monsoon doesn't have it yet, and tells you to use `remove` instead.

## Moving

```monsoon
ball = circle red at 2, 8
move ball right 3
move ball down 1
move ball to 15, 4
```

- `move` with `left`, `right`, `up` or `down` and a number of tiles moves a shape that far.
- `move … to` jumps it straight to a position.
- `x of ball` and `y of ball` are its column and row. You can read them and set them:

```monsoon
ball = circle red at 2, 8
x of ball = 10
if y of ball is more than 5
    print "The ball is in the bottom half"
```

## Events

An event block starts with a line that says when to run it. Its lines are indented under it.

```monsoon
background black
ball = circle red

when left key
    move ball left 1

when right key
    move ball right 1

when space key
    print "Jump!"

when ball is clicked
    print "You clicked the ball"
```

- `when … key` runs when a key is pressed: `left`, `right`, `up`, `down`, `space`, or a letter, like `when w key`. Holding the key down runs it again about 8 times a second.
- `when … is clicked` runs when the player clicks a shape with the mouse.
- `when … touches …` runs once each time two things start to touch. `touches edge` means touching the edge of the screen (or the world). Something in the top row, the bottom row or a side column is already touching the edge, so start things a little way in.

```monsoon
background black
player = square blue at 10.5, 14
star = circle yellow size 0.8 at 10.5, 2

when left key
    move player left 1

when right key
    move player right 1

forever
    move star down 0.1

when star touches player
    print "Caught it!"
    move star to 10.5, 2

when star touches edge
    print "Missed!"
    stop
```

- `forever` runs on every frame, about 60 times a second.
- `every` runs every few seconds:

```monsoon
ball = circle red

every 2 seconds
    move ball right 1
```

- `wait` inside an event pauses that event only. The rest of the game keeps going:

```monsoon
ball = circle red

when space key
    size of ball = 3
    wait 1 second
    size of ball = 1
```

If an event fires again while its last run is still going (for example, paused on `wait`), the new one is skipped.

Names you set in an event block, like `score = 5`, are the same names everywhere in the program.

## Pictures and sounds

```monsoon
background green
hero = picture knight at 10.5, 8
chest = picture chest at 15, 4

when hero touches chest
    play sound coin
```

- `picture` makes a thing from a picture. Use a built-in name, or your own PNG file in quotes, like `picture "hero.png"`, next to your `.mon` file.
- `picture of hero` is its picture. Change it with a picture's name in quotes, like `picture of hero = "slime"`.
- `play sound` plays a built-in sound, or your own WAV or OGG file in quotes.
- `play music "song.ogg"` plays your own music over and over, and `stop music` ends it. Monsoon has no built-in music yet.

Characters, like `knight`, bob up and down when they move and turn to face left or right.

See every picture and sound on the [built-ins page](built-ins.md).

## Worlds

A world is a map drawn with letters. Each letter is one tile, and the lines above the map say what each letter means:

```monsoon
T is tree, solid
c is coin
@ is hero, picture knight
world
    TTTTTTTTTT
    T@.....c.T
    T...c....T
    TTTTTTTTTT
```

- `world` starts the map. Each indented line under it is one row. `.` and spaces are empty ground.
- A **legend line** like `c is coin` says what a letter means. If the name is a built-in picture, that picture is used. Otherwise, add the picture: `@ is hero, picture knight`.
- `, solid` makes things block movement. The edges of the world are solid too, and things slide along walls instead of sticking.
- `ground dirt` sets what's under the map. Grass is the ground unless you choose another, like `ground dirt`, `ground path` or `ground floor`. In a game with several areas, it sets the ground of the area the hero is in.

A world can be bigger than the screen. Use the camera (see [The camera](#the-camera)) to follow the hero around it.

## Groups

Every letter in the map makes things in a **group** named by its legend line. All the `c` tiles above are in the group `coin`.

```monsoon
c is coin
@ is hero, picture knight
world
    @....c..c
    ..c......
hero moves with arrow keys
score = 0

when hero touches a coin
    remove that coin
    score = score + 1
    print "Coins: " + score

every 3 seconds
    add coin at 5, 2
```

- In a `when` line, `a coin` means any one coin.
- Inside the block, `that coin` is the one that took part.
- `remove that coin` takes it out of the game.
- `add coin at 5, 2` puts a new coin in the group.

## Behaviours

One line makes a thing keep doing something until you change it:

```monsoon
T is tree, solid
s is slime
b is bat
d is dog, picture villager
@ is hero, picture knight
world
    TTTTTTTTTTTTTTTT
    T@.............T
    T....s.....b...T
    T.d............T
    TTTTTTTTTTTTTTTT
hero moves with arrow keys
slime chases hero
bat wanders
dog follows hero
speed of slime = 1.5
```

- `moves with arrow keys` (or `moves with wasd keys`) lets the player walk the thing around.
- `chases` goes after another thing, and finds its way around walls in a simple way.
- `follows` stays a tile behind another thing.
- `wanders` walks about at random, stopping now and then.
- `stops` ends the behaviour: `slime stops`.
- `speed of slime = 2` sets how many tiles a second it moves. Things move 3 tiles a second unless you change it.

A behaviour on a group, like `slime chases hero`, works on every slime.

## The camera

```monsoon
T is tree, solid
@ is hero, picture knight
world
    TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT
    T@.....................................T
    T......................................T
    TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT
hero moves with arrow keys
camera follows hero
label = text "Explore!" on screen at 3, 1
```

- `camera follows hero` keeps the hero in the middle of the screen. It stops at the world's edges, so you never see outside the world. Without it, the screen shows the top-left of the world.
- `on screen` keeps a shape or text in the same place on the screen while the camera moves, which is handy for a score.

## Talking

People can talk. Stand next to someone, face them and press space, and their `talks to` block runs:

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

- `say` shows a speech box at the bottom of the screen. The player presses space to close it. When `say` is in a `talks to` block, the box also shows the speaker's name, like "old man".
- `choose` shows buttons. The player picks one with the arrow keys and space, or the mouse, and `choose` gives back the chosen words.
- While a speech box or the buttons are up, the whole game waits.

## Areas and doors

A game can have more than one map. Each `area` has a name. A digit in a map is a door: put the same digit in two areas, and walking onto it takes the hero to the other one.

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

when space key
    go to village
```

- The hero is the thing that `moves with arrow keys` (or `wasd keys`). Doors and `go to` carry only the hero, so a thing you move with `when … key` blocks doesn't go through doors.
- The game starts in the first area.
- The hero arrives beside the door, on the side they are facing if it is free.
- Legend lines work in every area.
- `go to village` takes the hero there from code. They arrive at the `@` in that area, or beside its first door.
- `when hero enters cave` runs when the hero arrives in that area.
- Areas remember: a coin you picked up stays gone when you come back, and names like `score` keep their values everywhere.

Only the things in the hero's area move, touch and talk. Things in the other areas wait for you to come back. Key, `every` and `forever` blocks run wherever the hero is.

## Words you can't use as names

These words mean something in games, so you can't use them as names, like `size = 3`. Monsoon tells you if you try.

`circle`, `square`, `text`, `size`, `background`, `move`, `left`, `right`, `up`, `down`, `hide`, `when`, `key`, `touches`, `edge`, `clicked`, `every`, `forever`, `picture`, `play`, `sound`, `music`, `world`, `area`, `solid`, `ground`, `camera`, `moves`, `follows`, `chases`, `wanders`, `stops`, `speed`, `that`, `on`, `screen`, `go`, `enters`, `say`, `talks`, `choose`

The colours (like `red`) are Monsoon words too. `arrow`, `wasd` and `keys` are not, so `keys = 2` still works.

## Example games

These are in the [`examples/games/`](../examples/games) folder:

- [`move-a-ball.mon`](../examples/games/move-a-ball.mon): move a ball with the arrow keys.
- [`bouncing-ball.mon`](../examples/games/bouncing-ball.mon): a ball that bounces off the edges.
- [`catch-the-star.mon`](../examples/games/catch-the-star.mon): catch the falling star before it reaches the bottom.
- [`coin-collector.mon`](../examples/games/coin-collector.mon): walk the knight into coins for points.
- [`walk-around.mon`](../examples/games/walk-around.mon): a knight on the grass, in 4 lines.
- [`maze.mon`](../examples/games/maze.mon): find the treasure in a maze.
- [`slime-forest.mon`](../examples/games/slime-forest.mon): collect coins and run from the slimes.
- [`tiny-rpg.mon`](../examples/games/tiny-rpg.mon): a village, a cave, an old man who talks, and slimes.
