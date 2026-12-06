//! The `monsoon` command, without any real I/O: files, the terminal and the
//! program's own input and output all go through `CliIo`.

use crate::bytecode::{Program, listing};
use crate::compile::{check_source, compile};
use crate::errors::format_error;
use crate::host::Host;
use crate::vm::{RunResult, run_program};

pub const USAGE: &str = "Monsoon — a programming language for first-time coders\n\n  monsoon run <file.mon>        run a program\n  monsoon check <file.mon>      look for mistakes without running\n  monsoon bytecode <file.mon>   show the bytecode Monsoon makes";

/// What reading a file gave.
pub enum FileRead {
    Text(String),
    Missing,
    Unreadable,
}

pub trait CliIo {
    /// Writes a line to the normal output.
    fn out(&mut self, text: &str);
    /// Writes a line to the error output.
    fn err(&mut self, text: &str);
    fn read_file(&mut self, path: &str) -> FileRead;
    /// Where the running program's `print` and `ask` go.
    fn host(&mut self) -> &mut dyn Host;
    /// Plays a game program in a window. Returns the exit code.
    fn play(&mut self, program: &Program, file: &str) -> i32;
}

/// The `monsoon` command. Returns the exit code.
pub fn main_with(args: &[String], io: &mut dyn CliIo) -> i32 {
    let command = args.first().map(String::as_str);
    match command {
        None | Some("help") | Some("--help") => {
            io.out(USAGE);
            return 0;
        }
        Some("--version") => {
            io.out(env!("CARGO_PKG_VERSION"));
            return 0;
        }
        _ => {}
    }
    let (Some(command @ ("run" | "check" | "bytecode")), Some(file)) = (command, args.get(1))
    else {
        io.err(USAGE);
        return 1;
    };

    let source = match io.read_file(file) {
        FileRead::Text(text) => text,
        FileRead::Missing => {
            io.err(&format!(
                "Can't find {file}. Check the file name and the folder you're in."
            ));
            return 1;
        }
        FileRead::Unreadable => {
            io.err(&format!(
                "Can't open {file}. Check that it's a file you're allowed to read."
            ));
            return 1;
        }
    };

    if command == "check" {
        return match check_source(&source) {
            Ok(_) => {
                io.out(&format!("No problems found in {file}."));
                0
            }
            Err(e) => {
                io.err(&format_error(&e));
                1
            }
        };
    }

    let program = match compile(&source) {
        Ok(program) => program,
        Err(e) => {
            io.err(&format_error(&e));
            return 1;
        }
    };
    if command == "bytecode" {
        let text = listing(&program);
        io.out(text.strip_suffix('\n').unwrap_or(&text));
        return 0;
    }

    if program.is_game {
        return io.play(&program, file);
    }

    match run_program(&program, io.host()) {
        RunResult::Finished | RunResult::Stopped => 0,
        RunResult::Error(e) => {
            io.err(&format_error(&e));
            1
        }
    }
}
