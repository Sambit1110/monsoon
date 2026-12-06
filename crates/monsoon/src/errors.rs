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
