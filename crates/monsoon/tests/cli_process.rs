//! The real `monsoon` binary, run as a student would run it.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_monsoon");
const HELLO_LISTING: &str = "\
main
     1  line 2    text \"Hello, world!\"
     2  line 2    print
     3  line 4    number 2
     4  line 4    repeat-start
     5  line 4    repeat-next, done: jump to 9
     6  line 5    text \"Keep going!\"
     7  line 5    print
     8  line 4    jump to 5
     9  line 4    end
";

struct Out {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    code: i32,
}

impl Out {
    fn out(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }
    fn err(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
    }
}

fn temp_path(name: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("monsoon-{}-{n}-{name}", std::process::id()))
}

/// Runs the binary with `args`, feeding it `stdin`, and waits (at most 20 s).
fn run(args: &[&str], stdin: &[u8]) -> Out {
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let data = stdin.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = input.write_all(&data);
    });
    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let out_reader = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = stdout.read_to_end(&mut v);
        v
    });
    let err_reader = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = stderr.read_to_end(&mut v);
        v
    });
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            panic!("monsoon did not finish in 20 s: {args:?}");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let _ = writer.join();
    Out {
        stdout: out_reader.join().unwrap(),
        stderr: err_reader.join().unwrap(),
        code: status.code().unwrap_or(-1),
    }
}

/// Writes `source` to a temp file, runs it, removes the file.
fn run_source(source: &[u8], stdin: &[u8]) -> Out {
    let path = temp_path("program.mon");
    std::fs::write(&path, source).unwrap();
    let out = run(&["run", path.to_str().unwrap()], stdin);
    let _ = std::fs::remove_file(&path);
    out
}

fn assert_never_panicked(out: &Out) {
    let err = out.err();
    assert!(!err.contains("panicked"), "{err}");
    assert!(!err.contains("RUST_BACKTRACE"), "{err}");
}

#[test]
fn runs_hello_example() {
    let out = run(&["run", "../../examples/hello.mon"], b"");
    assert_eq!(out.out(), "Hello, world!\nKeep going!\nKeep going!\n");
    assert_eq!(out.code, 0);
    assert_never_panicked(&out);
}

#[test]
fn version_and_usage() {
    let v = run(&["--version"], b"");
    assert_eq!((v.out().as_str(), v.code), ("0.1.0\n", 0));

    let none = run(&[], b"");
    assert_eq!(none.out(), format!("{}\n", monsoon::cli::USAGE));
    assert_eq!(none.code, 0);

    let fly = run(&["fly"], b"");
    assert_eq!(fly.err(), format!("{}\n", monsoon::cli::USAGE));
    assert_eq!(fly.out(), "");
    assert_eq!(fly.code, 1);
}

#[test]
fn a_missing_file() {
    let out = run(&["run", "nope.mon"], b"");
    assert_eq!(
        out.err(),
        "Can't find nope.mon. Check the file name and the folder you're in.\n"
    );
    assert_eq!(out.code, 1);
    assert_never_panicked(&out);
}

#[test]
fn a_folder_is_not_found() {
    let dir = std::env::temp_dir();
    let path = dir.to_str().unwrap();
    let out = run(&["run", path], b"");
    assert_eq!(
        out.err(),
        format!("Can't find {path}. Check the file name and the folder you're in.\n")
    );
    assert_eq!(out.code, 1);
}

#[cfg(unix)]
#[test]
fn unreadable_file_is_d10() {
    use std::os::unix::fs::PermissionsExt;
    let path = temp_path("locked.mon");
    std::fs::write(&path, "print 1").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&path).is_ok() {
        println!("note: running as a user who can read anything; skipping the D10 check");
    } else {
        let p = path.to_str().unwrap();
        let out = run(&["run", p], b"");
        assert_eq!(
            out.err(),
            format!("Can't open {p}. Check that it's a file you're allowed to read.\n")
        );
        assert_eq!(out.code, 1);
        assert_never_panicked(&out);
    }
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn prompt_is_flushed_before_reading() {
    let out = run_source(b"name = ask \"Name?\"\nprint \"Hi \" + name", b"Asha\n");
    assert_eq!(out.out(), "Name? Hi Asha\n");
    assert_eq!(out.code, 0);
    assert_never_panicked(&out);
}

#[test]
fn crlf_answer_is_a_number() {
    let out = run_source(b"n = ask \"N?\"\nprint n + 1", b"8\r\n");
    assert_eq!(out.out(), "N? 9\n");
    assert_eq!(out.code, 0);
    assert_never_panicked(&out);
}

#[test]
fn invalid_utf8_answer_is_text() {
    let out = run_source(b"t = ask \"T?\"\nprint length of t", b"\xff\n");
    assert_eq!(out.out(), "T? 1\n");
    assert_eq!(out.code, 0);
    assert_never_panicked(&out);
}

#[test]
fn invalid_utf8_source_reports_symbol() {
    let out = run_source(b"print 1 \xff", b"");
    assert_eq!(
        out.err(),
        "Line 1: Monsoon doesn't use the symbol `\u{fffd}`.\n"
    );
    assert_eq!(out.code, 1);
    assert_never_panicked(&out);
}

#[test]
fn input_ending_stops_quietly() {
    let out = run_source(
        b"repeat until no\n    x = ask \"More?\"\n    print x",
        b"hello\n",
    );
    assert_eq!(out.code, 0);
    assert_eq!(out.err(), "");
    assert_eq!(out.out(), "More? hello\nMore? ");
}

#[test]
fn closed_stdout_ends_quietly() {
    let path = temp_path("forever.mon");
    std::fs::write(&path, "repeat until no\n    print \"x\"").unwrap();
    let mut child = Command::new(BIN)
        .args(["run", path.to_str().unwrap()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut one = [0u8; 2];
    stdout.read_exact(&mut one).unwrap();
    assert_eq!(&one, b"x\n");
    drop(stdout);
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if start.elapsed() > Duration::from_secs(5) {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut err = String::new();
    let _ = child.stderr.take().unwrap().read_to_string(&mut err);
    let _ = std::fs::remove_file(&path);
    let status = status.expect("monsoon kept running after stdout closed");
    assert_eq!(status.code(), Some(0));
    assert!(!err.contains("panicked"), "{err}");
}

#[test]
fn a_runtime_error_exits_one() {
    let out = run_source(b"print 1 / 0", b"");
    assert_eq!(out.err(), "Line 1: You can't divide by zero.\n");
    assert_eq!(out.out(), "");
    assert_eq!(out.code, 1);
    assert_never_panicked(&out);
}

#[test]
fn bytecode_command_prints_listing() {
    let out = run(&["bytecode", "../../examples/hello.mon"], b"");
    assert_eq!(out.out(), HELLO_LISTING);
    assert_eq!(out.code, 0);
}

#[test]
fn nothing_ever_mentions_panicked() {
    let programs: [(&[u8], &[u8]); 8] = [
        (b"print 1 / 0", b""),
        (b"print 1 \xff", b""),
        (b"t = ask \"T?\"\nprint length of t", b"\xff\n"),
        (b"n = ask \"N?\"\nprint n + 1", b"8\r\n"),
        (
            b"repeat until no\n    x = ask \"More?\"\n    print x",
            b"a\n",
        ),
        (b"print \"a\" + 1 + [1]", b""),
        (b"print", b""),
        (b"to f\n    f\nf", b""),
    ];
    for (source, stdin) in programs {
        assert_never_panicked(&run_source(source, stdin));
    }
    for args in [
        &["run", "nope.mon"][..],
        &["check", "nope.mon"],
        &["zzz"],
        &["run"],
    ] {
        assert_never_panicked(&run(args, b""));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn no_display_on_linux_gives_a_plain_sentence() {
    let path = temp_path("game.mon");
    std::fs::write(&path, "ball = circle").unwrap();
    let out = Command::new(BIN)
        .args(["run", path.to_str().unwrap()])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "Monsoon couldn't open a game window on this computer.\n"
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn a_missing_picture_stops_before_any_window() {
    let dir = temp_path("missing-picture");
    std::fs::create_dir_all(&dir).unwrap();
    let mon = dir.join("game.mon");
    std::fs::write(&mon, "hero = picture \"hero.png\"").unwrap();
    let out = run(&["run", mon.to_str().unwrap()], b"");
    assert_eq!(out.code, 1);
    assert_eq!(out.err(), "Line 1: Can't find the picture hero.png next to game.mon.\n");
    assert!(out.stdout.is_empty());

    std::fs::write(dir.join("hero.png"), "not a png").unwrap();
    let out = run(&["run", mon.to_str().unwrap()], b"");
    assert_eq!(out.code, 1);
    assert_eq!(
        out.err(),
        "Line 1: Monsoon couldn't read hero.png. Check that it really is a PNG file.\n"
    );
    assert_never_panicked(&out);
    let _ = std::fs::remove_dir_all(&dir);
}
