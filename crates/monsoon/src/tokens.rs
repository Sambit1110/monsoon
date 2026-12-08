#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Word,
    Name,
    Number,
    Text,
    Symbol,
    Newline,
    Indent,
    Dedent,
    Eof,
    /// One row of a `world` map: the text after the map's left edge, trailing spaces kept.
    MapRow,
    /// An `area NAME` line; the value is the area name. Its `MapRow`s follow.
    AreaStart,
    /// The first character of a legend line like `@ is hero`; the value is that character.
    LegendChar,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub value: String,
    pub line: usize,
}

pub const COLOURS: &[&str] = &[
    "red", "orange", "yellow", "green", "blue", "purple", "pink", "brown", "black", "white", "grey",
];

pub const GAME_WORDS: &[&str] = &[
    "circle",
    "square",
    "text",
    "size",
    "background",
    "move",
    "left",
    "right",
    "up",
    "down",
    "hide",
    "when",
    "key",
    "touches",
    "edge",
    "clicked",
    "every",
    "forever",
    "picture",
    "play",
    "sound",
    "music",
    "world",
    "area",
    "solid",
    "ground",
    "camera",
    "moves",
    "follows",
    "chases",
    "wanders",
    "stops",
    "speed",
    "that",
    "on",
    "screen",
    "go",
    "enters",
    "say",
    "talks",
    "choose",
];

/// Every Monsoon word other than the game words and colours.
pub const KEYWORDS: &[&str] = &[
    "print", "ask", "if", "else", "is", "not", "more", "less", "than", "at", "least", "most",
    "contains", "and", "or", "repeat", "times", "until", "for", "each", "from", "to", "in", "list",
    "add", "remove", "item", "of", "length", "random", "round", "with", "give", "back", "yes",
    "no", "stop", "wait", "second", "seconds",
];

/// True for every Monsoon word (KEYWORDS, GAME_WORDS and COLOURS); none can be used as a name.
pub fn is_keyword(w: &str) -> bool {
    KEYWORDS.contains(&w) || GAME_WORDS.contains(&w) || COLOURS.contains(&w)
}
