//! The `monsoon` command, without any real I/O: files, the terminal and the
//! program's own input and output all go through `CliIo`.

use crate::assets::{AssetError, Assets};
use crate::bytecode::{FileKind, FileUse, Program, listing};
use crate::compile::{check_source, compile};
use crate::errors::{FILE_BROKEN, FILE_MISSING, FILE_TOO_BIG, MonsoonError, PICTURE_TOO_BIG, format_error};
use crate::host::Host;
use crate::vm::{RunResult, run_program};

pub const USAGE: &str = "Monsoon — a programming language for first-time coders\n\n  monsoon run <file.mon>        run a program\n  monsoon check <file.mon>      look for mistakes without running\n  monsoon bytecode <file.mon>   show the bytecode Monsoon makes";

/// What reading a file gave.
pub enum FileRead {
    Text(String),
    Missing,
    Unreadable,
}

/// What reading a picture or sound file gave.
pub enum AssetRead {
    Bytes(Vec<u8>),
    Missing,
    TooBig,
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
    /// Reads a picture or sound file as bytes.
    fn read_asset(&mut self, path: &str) -> AssetRead;
    /// Plays a game program, with every picture and sound it names already
    /// loaded, in a window. Returns the exit code.
    fn play(&mut self, program: &Program, file: &str, assets: Assets) -> i32;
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
        return match load_assets(&program, file, io) {
            Ok(assets) => io.play(&program, file, assets),
            Err(e) => {
                io.err(&format_error(&e));
                1
            }
        };
    }

    match run_program(&program, io.host()) {
        RunResult::Finished | RunResult::Stopped => 0,
        RunResult::Error(e) => {
            io.err(&format_error(&e));
            1
        }
    }
}

/// The most bytes a picture or sound file may have.
pub const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;

/// Reads a picture or sound file from disk, checking its size first so a
/// huge file is never read.
pub fn read_asset_from_disk(path: &str) -> AssetRead {
    let Ok(meta) = std::fs::metadata(path) else {
        return AssetRead::Missing;
    };
    if meta.is_dir() {
        return AssetRead::Missing;
    }
    if meta.len() > MAX_FILE_BYTES {
        return AssetRead::TooBig;
    }
    match std::fs::read(path) {
        Ok(bytes) => AssetRead::Bytes(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => AssetRead::Missing,
        Err(_) => AssetRead::Unreadable,
    }
}

/// Where a file named in a game is: next to the `.mon` file.
fn beside(mon: &str, file: &str) -> String {
    match std::path::Path::new(mon).parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder.join(file).to_string_lossy().into_owned(),
        _ => file.to_string(),
    }
}

/// Reads every picture and sound file the game names, in the order it first
/// names them. The first one that cannot be used stops everything.
fn load_assets(program: &Program, mon: &str, io: &mut dyn CliIo) -> Result<Assets, MonsoonError> {
    let mon_name = std::path::Path::new(mon)
        .file_name()
        .map_or_else(|| mon.to_string(), |n| n.to_string_lossy().into_owned());
    let mut assets = Assets::builtin();
    for FileUse { kind, file, line } in &program.files {
        let (word, format) = match kind {
            FileKind::Picture => ("picture", "PNG"),
            FileKind::Sound => ("sound", "WAV or OGG"),
        };
        let broken = || MonsoonError::new(*line, FILE_BROKEN.replace("{file}", file).replace("{format}", format));
        let too_big = || MonsoonError::new(*line, FILE_TOO_BIG.replace("{file}", file));
        let bytes = match io.read_asset(&beside(mon, file)) {
            AssetRead::Bytes(bytes) if bytes.len() as u64 > MAX_FILE_BYTES => return Err(too_big()),
            AssetRead::Bytes(bytes) => bytes,
            AssetRead::Missing => {
                let message = FILE_MISSING.replace("{kind}", word).replace("{file}", file).replace("{mon}", &mon_name);
                return Err(MonsoonError::new(*line, message));
            }
            AssetRead::TooBig => return Err(too_big()),
            AssetRead::Unreadable => return Err(broken()),
        };
        let added = match kind {
            FileKind::Picture => assets.add_picture_file(file, &bytes).map(|_| ()),
            FileKind::Sound => assets.add_sound_file(file, &bytes).map(|_| ()),
        };
        match added {
            Ok(()) => {}
            Err(AssetError::Broken) => return Err(broken()),
            Err(AssetError::TooBig { width, height }) => {
                let message = PICTURE_TOO_BIG
                    .replace("{file}", file)
                    .replace("{w}", &width.to_string())
                    .replace("{h}", &height.to_string());
                return Err(MonsoonError::new(*line, message));
            }
        }
    }
    Ok(assets)
}
