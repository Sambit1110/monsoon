//! Turning source text into something the VM can run.

use crate::checker::{CheckedProgram, check};
use crate::errors::MonsoonError;
use crate::parser::parse;

/// Parse a program and check it for mistakes.
pub fn check_source(source: &str) -> Result<CheckedProgram, MonsoonError> {
    check(parse(source)?, source)
}
