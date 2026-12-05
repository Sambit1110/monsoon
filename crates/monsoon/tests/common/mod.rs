#![allow(dead_code)]
use monsoon::errors::MonsoonError;

/// The (line, message, try) of an error result; panics if the result is Ok.
pub fn err_of<T>(r: Result<T, MonsoonError>) -> (usize, String, Option<String>) {
    match r {
        Ok(_) => panic!("expected an error, got Ok"),
        Err(e) => (e.line, e.message, e.try_instead),
    }
}
