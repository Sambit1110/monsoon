use monsoon::cli::{CliIo, FileRead, main_with};
use monsoon::host::Host;
use monsoon::terminal::{TerminalHost, write_stderr, write_stdout};

struct RealIo {
    host: TerminalHost,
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
}

fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut io = RealIo {
        host: TerminalHost::new(),
    };
    main_with(&args, &mut io)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let code = match std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
    {
        Ok(handle) => handle.join().unwrap_or_else(|_| {
            write_stderr(
                "Something went wrong inside Monsoon. This is a bug in Monsoon, not in your code.\n",
            );
            1
        }),
        Err(_) => run(),
    };
    std::process::exit(code);
}
