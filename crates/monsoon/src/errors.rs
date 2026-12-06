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
