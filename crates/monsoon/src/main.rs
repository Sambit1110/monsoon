use monsoon::bytecode::Program;
use monsoon::assets::Assets;
use monsoon::cli::{AssetRead, CliIo, FileRead, main_with, read_asset_from_disk};
use monsoon::errors::{WORKER_PANIC, format_error};
use monsoon::game::{Game, GameState, FrameOutput};
use monsoon::host::Host;
use monsoon::terminal::{TerminalHost, write_stderr, write_stdout};
use monsoon::window::{self, FromWindow, ToWindow};
use std::sync::mpsc::{self, Receiver, Sender};

/// The window title: the file's name, without the folders in front of it.
fn window_title(file: &str) -> String {
    std::path::Path::new(file)
        .file_name()
        .map_or_else(|| file.to_string(), |name| name.to_string_lossy().into_owned())
}

struct RealIo {
    host: TerminalHost,
    to_window: Sender<ToWindow>,
    from_window: Receiver<FromWindow>,
}

impl CliIo for RealIo {
    fn out(&mut self, text: &str) {
        write_stdout(&format!("{text}\n"));
    }

    fn err(&mut self, text: &str) {
        write_stderr(&format!("{text}\n"));
    }

    fn read_file(&mut self, path: &str) -> FileRead {
        if std::path::Path::new(path).is_dir() {
            return FileRead::Missing;
        }
        match std::fs::read(path) {
            Ok(bytes) => FileRead::Text(String::from_utf8_lossy(&bytes).into_owned()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => FileRead::Missing,
            Err(_) => FileRead::Unreadable,
        }
    }

    fn host(&mut self) -> &mut dyn Host {
        &mut self.host
    }

    fn read_asset(&mut self, path: &str) -> AssetRead {
        read_asset_from_disk(path)
    }

    fn play(&mut self, program: &Program, file: &str, assets: Assets) -> i32 {
        let mut random = TerminalHost::new();
        let Assets { names, pictures, sounds } = assets;
        let mut game = Game::with_names(program, names, Box::new(move || random.random()));
        let open = ToWindow::Open {
            title: window_title(file),
            pictures,
            sounds,
        };
        if self.to_window.send(open).is_err() {
            return 1;
        }
        let mut failed = false;
        while let Ok(FromWindow::Frame(input)) = self.from_window.recv() {
            let FrameOutput {
                draw,
                printed,
                sounds,
                state,
            } = game.frame(&input);
            for line in &printed {
                self.out(line);
            }
            if let GameState::Failed(e) = &state
                && !failed
            {
                failed = true;
                self.err(&format_error(e));
            }
            let output = FrameOutput {
                draw,
                printed: Vec::new(),
                sounds,
                state,
            };
            if self.to_window.send(ToWindow::Frame(output)).is_err() {
                break;
            }
        }
        i32::from(failed)
    }
}

fn run(to_window: Sender<ToWindow>, from_window: Receiver<FromWindow>) -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut io = RealIo {
        host: TerminalHost::new(),
        to_window,
        from_window,
    };
    main_with(&args, &mut io)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // Try the big stack first, then smaller ones, then the default.
    const MIB: usize = 1024 * 1024;
    for stack in [Some(64 * MIB), Some(16 * MIB), Some(8 * MIB), None] {
        let (to_window, from_worker) = mpsc::channel();
        let (to_worker, from_window) = mpsc::channel();
        let done = to_window.clone();
        let mut builder = std::thread::Builder::new();
        if let Some(bytes) = stack {
            builder = builder.stack_size(bytes);
        }
        let Ok(worker) = builder.spawn(move || {
            let code = run(to_window, from_window);
            let _ = done.send(ToWindow::Done(code));
            code
        }) else {
            continue;
        };
        // The first thing the worker says decides whether there is a window.
        if let Ok(ToWindow::Open { title, pictures, sounds }) = from_worker.recv() {
            window::open(title, pictures, sounds, to_worker, from_worker, worker);
        }
        let code = worker.join().unwrap_or_else(|_| {
            write_stderr(&format!("{WORKER_PANIC}\n"));
            1
        });
        std::process::exit(code);
    }
    write_stderr(&format!("{WORKER_PANIC}\n"));
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::window_title;

    #[test]
    fn the_title_is_the_file_name() {
        assert_eq!(window_title("examples/games/catch-the-star.mon"), "catch-the-star.mon");
        assert_eq!(window_title("ball.mon"), "ball.mon");
        assert_eq!(window_title(".."), "..");
    }
}
