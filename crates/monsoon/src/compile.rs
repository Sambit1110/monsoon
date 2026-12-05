//! Turning source text into something the VM can run.

use crate::checker::{CheckedProgram, check};
use crate::errors::MonsoonError;
use crate::parser::parse;

/// Parse a program and check it for mistakes.
pub fn check_source(source: &str) -> Result<CheckedProgram, MonsoonError> {
    check(parse(source)?, source)
}

/// Check a program, then turn it into bytecode.
pub fn compile(source: &str) -> Result<crate::bytecode::Program, MonsoonError> {
    let checked = check_source(source)?;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::bytecode::compile_checked(&checked)
    }));
    match result {
        Ok(program) => program,
        Err(_) => Err(MonsoonError::new(1, crate::errors::OUR_BUG)),
    }
}
