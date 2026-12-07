/// An error a student can see: always about one line of their program.
#[derive(Debug, Clone, PartialEq)]
pub struct MonsoonError {
    pub line: usize,
    pub message: String,
    pub try_instead: Option<String>,
}

impl MonsoonError {
    pub fn new(line: usize, message: impl Into<String>) -> Self {
        MonsoonError {
            line,
            message: message.into(),
            try_instead: None,
        }
    }

    pub fn with_try(
        line: usize,
        message: impl Into<String>,
        try_instead: impl Into<String>,
    ) -> Self {
        MonsoonError {
            line,
            message: message.into(),
            try_instead: Some(try_instead.into()),
        }
    }
}

pub fn format_error(e: &MonsoonError) -> String {
    let first = format!("Line {}: {}", e.line, e.message);
    match &e.try_instead {
        Some(t) if !t.is_empty() => format!("{first}\nTry: {t}"),
        _ => first,
    }
}

pub const RUNAWAY: &str = "Your program keeps using a word inside itself and never stops. Make sure it stops at some point.";
pub const OUR_BUG: &str =
    "Something went wrong inside Monsoon here. This is a bug in Monsoon, not in your code.";
pub const TOO_BIG: &str = "This number got too big for Monsoon to work with.";
pub const TEXT_TOO_LONG: &str = "This text got too long for Monsoon to work with.";
pub const LIST_TOO_BIG: &str = "This list got too big for Monsoon to work with.";

// Game messages found while reading the program.
pub const COLOUR_UNKNOWN: &str = "`{word}` isn't a colour Monsoon knows. Colours: red, orange, yellow, green, blue, purple, pink, brown, black, white, grey.";
pub const KEY_NAMES: &str =
    "Keys for `when` are left, right, up, down, space, or one letter, like `when a key`.";
pub const WHEN_SHAPE: &str = "A `when` line looks like `when left key`, `when ball touches edge`, `when ball touches player` or `when ball is clicked`.";
pub const GO_SHAPE: &str = "A `go` line looks like `go to cave`.";
pub const ENTERS_SHAPE: &str = "An `enters` line looks like `when hero enters cave`.";
pub const TALKS_SHAPE: &str = "A `talks to` line looks like `when hero talks to old_man`.";
pub const SAY_WHAT: &str = "`say` needs something to say, like `say \"Hello!\"`.";
pub const CHOOSE_IN_TEXT: &str = "`choose` works in games. In a text program, use `ask`.";
pub const CHOOSE_WHERE: &str = "`choose` goes on the right of `=`, like `answer = choose \"Yes\", \"No\"`.";
pub const CHOOSE_FEW: &str = "`choose` needs at least 2 choices, like `choose \"Yes\", \"No\"`, or a list of them.";
pub const CHOOSE_MANY: &str = "`choose` can show at most 6 choices.";
pub const CHOOSE_LIST_SIZE: &str = "`choose` needs 2 to 6 choices, but the list has {n}.";
pub const SAY_IN_TEXT: &str = "`say` works in games. In a text program, use `print`.";
pub const AREA_UNKNOWN: &str = "There is no area called `{name}`.";
pub const AREA_UNKNOWN_HINT: &str = "There is no area called `{name}`. Did you mean `{suggestion}`?";
pub const AREAS_NONE: &str = "`{word}` works with `area` maps, like `area village`, but this program has none.";
pub const EVERY_NUMBER: &str = "`every` needs a plain number of seconds, like `every 2 seconds`.";
pub const EVERY_POSITIVE: &str = "`every` needs a number of seconds more than 0.";
pub const HIDE_NOT_YET: &str = "`hide` isn't part of Monsoon games yet. To take a shape off the screen, use `remove` with its name, like `remove ball`.";
pub const EVENT_NESTED: &str =
    "A `when`, `every` or `forever` block must start at the left edge, not inside another block.";
pub const EVENT_SUBJECT: &str = "`{name}` needs to be set outside any block before a `when` block can use it, like `{name} = circle red`.";
pub const ASK_IN_GAME: &str = "`ask` works in text programs, not in games.";

// Game messages found while the game runs.
pub const SIZE_POSITIVE: &str = "A size must be more than 0.";
pub const TEXT_ONLY: &str = "Only a text shape has `text of`, like `label = text \"Hi\"`.";

// The game window.
pub const NO_WINDOW: &str = "Monsoon couldn't open a game window on this computer.";
pub const WORKER_PANIC: &str =
    "Something went wrong inside Monsoon. This is a bug in Monsoon, not in your code.";

// Picture and sound messages found while reading the program.
pub const PICTURE_UNKNOWN_HINT: &str = "Monsoon has no built-in picture called `{word}`. Did you mean `{suggestion}`?";
pub const PICTURE_UNKNOWN: &str = "Monsoon has no built-in picture called `{word}`. To use your own picture, write its file name in quotes, like `picture \"{word}.png\"`.";
pub const SOUND_UNKNOWN_HINT: &str = "Monsoon has no built-in sound called `{word}`. Did you mean `{suggestion}`?";
pub const SOUND_UNKNOWN: &str = "Monsoon has no built-in sound called `{word}`. To use your own sound, write its file name in quotes, like `play sound \"{word}.wav\"`.";
pub const MUSIC_NONE: &str = "Monsoon doesn't have built-in music yet. Use your own music file, like `play music \"song.ogg\"`.";
pub const PICTURE_TYPE: &str = "Monsoon can only use PNG pictures. Save {file} as a .png file and use that.";
pub const SOUND_TYPE: &str = "Monsoon can only play WAV and OGG sounds. Save {file} as a .wav or .ogg file and use that.";
pub const PICTURE_QUOTED: &str = "`{word}` is a built-in picture, so write it without quotes, like `picture {word}`.";
pub const SOUND_QUOTED: &str = "`{word}` is a built-in sound, so write it without quotes, like `play sound {word}`.";
pub const PICTURE_NEEDS_QUOTES: &str = "After `picture of`, put the picture's name in quotes, like `picture of {shape} = \"{word}\"`.";
pub const PICTURE_WHAT: &str = "`picture` needs a picture name or a file name in quotes, like `picture knight` or `picture \"hero.png\"`.";
pub const PICTURE_COLOUR: &str = "A picture keeps its own colours, so it can't be `{word}`. For a coloured shape, use `circle {word}` or `square {word}`.";
pub const PLAY_WHAT: &str = "A `play` line looks like `play sound coin` or `play music \"song.ogg\"`.";
pub const MOVES_WITH: &str = "A `moves with` line looks like `hero moves with arrow keys` or `hero moves with wasd keys`.";
pub const SPEED_NEGATIVE: &str = "A speed can't be less than 0. Use 0 to keep it still.";
pub const GAMES_ONLY: &str = "`{word}` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.";
pub const PICTURE_ONLY: &str = "Only a picture has `picture of`, like `chest = picture chest`.";
pub const NO_COLOUR: &str = "A picture keeps its own colours, so it has no `colour of`.";
pub const PICTURE_RUNTIME: &str = "Monsoon doesn't know the picture \"{shown}\". Use a built-in picture like \"knight\", or a picture file your program names in quotes, like `picture \"hero.png\"`.";
pub const NEEDS_TEXT: &str = "`picture of` needs a picture name in quotes, like `picture of hero = \"slime\"`.";

// Picture and sound files, before the window opens.
pub const FILE_MISSING: &str = "Can't find the {kind} {file} next to {mon}.";
pub const FILE_BROKEN: &str = "Monsoon couldn't read {file}. Check that it really is a {format} file.";
pub const PICTURE_TOO_BIG: &str = "{file} is {w} × {h} pixels. Pictures can be at most 2048 × 2048.";
pub const FILE_TOO_BIG: &str = "{file} is too big. Picture and sound files can be at most 20 MB.";

// Maps and legends, found while reading the program.
pub const MAP_TWO: &str = "A program can have only one `world`.";
pub const AREA_AND_WORLD: &str = "A program uses one `world` or several `area` maps, not both.";
pub const AREA_NAME: &str = "`area` needs a name, like `area village`.";
pub const AREA_TWICE: &str = "There is already an area called `{name}`, on line {line}.";
pub const AREA_EMPTY: &str = "An `area` needs rows of map under it, indented, like `    TTTT`.";
pub const DOOR_ALONE: &str = "Door `{d}` is only in area `{area}`. Put a `{d}` in one other area too, so the door leads somewhere.";
pub const DOOR_MANY: &str = "Door `{d}` is in the maps too many times. Each door digit goes in exactly two areas, once in each.";
pub const MAP_EMPTY: &str = "A `world` needs rows of map under it, indented, like `    TTTT`.";
pub const MAP_HASH: &str = "`#` starts a note in Monsoon, so row {row} of the map can't use it. Use another character, like `W` for a wall.";
pub const MAP_DIGIT: &str = "Row {row} of the map has `{c}`. Digits are for doors between areas, so use another character.";
pub const MAP_CHAR: &str = "Row {row} of the map has `{c}`, which isn't on an ordinary keyboard. Use a letter or a symbol like `~` or `*`.";
pub const MAP_ROW_INDENT: &str = "Row {row} of the map starts further left than the first row. Every row must start in the same column as the first.";
pub const LEGEND_MISSING: &str = "Row {row} of the map uses `{c}`, but no line says what it is. Add a line like `{c} is tree, solid`.";
pub const LEGEND_NO_MAP: &str = "`{c} is {name}` says what `{c}` means in a map, but this program has no `world`.";
pub const LEGEND_TWICE: &str = "`{c}` already has a line saying what it is, on line {line}.";
pub const LEGEND_SHAPE: &str = "A legend line looks like `T is tree, solid` or `@ is hero, picture knight`.";
pub const LEGEND_CHAR: &str = "`{c}` can't be used in a map: `.` and spaces are empty ground, `#` starts a note, and digits are for doors.";
pub const LEGEND_NEEDS_PICTURE: &str = "`{name}` isn't a built-in picture, so say which picture to use, like `{c} is {name}, picture knight`.";
pub const LEGEND_KEYWORD: &str = "`{name}` is a Monsoon word, so a group can't be called `{name}`. Use another name with the picture, like `{c} is gold_{name}, picture {name}`.";
pub const GROUP_SET: &str = "`{name}` is a group from the map's legend, so it can't be set to something else. Use another name.";
pub const GROUND_WHAT: &str = "`ground` needs a picture name or a PNG file in quotes, like `ground dirt` or `ground \"sand.png\"`.";
pub const THAT_OUTSIDE: &str = "`that {name}` only works inside a `when` block about {article} {name}, like `when hero touches {article} {name}`.";
pub const THAT_NOT_GROUP: &str = "`that` goes before a group from the map's legend, like `that coin`.";
pub const ADD_GROUP_ONLY: &str = "`add … at` only works with a group from the map's legend, like `add coin at 7, 2`.";
pub const CAMERA_SHAPE: &str = "A `camera` line looks like `camera follows hero`.";
pub const ON_SCREEN: &str = "`on` is used as `on screen`, like `label = text \"Coins: 0\" on screen at 1, 1`.";
pub const GROUP_MANY: &str = "{name} has {n} things in it. Inside a `when` block, use `that {name}`.";
pub const GROUP_EMPTY: &str = "There are no {name} things left in the game.";
/// A group with no things in the current area, but some in another.
pub const GROUP_NOT_HERE: &str = "There are no {name} things in this area.";
