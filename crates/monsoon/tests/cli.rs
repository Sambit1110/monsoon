use monsoon::cli::{CliIo, FileRead, USAGE, main_with};
use monsoon::host::{Host, ScriptedHost};

struct FakeIo {
    files: Vec<(String, String)>,
    unreadable: Option<String>,
    out: Vec<String>,
    err: Vec<String>,
    host: ScriptedHost,
}

impl FakeIo {
    fn new(files: &[(&str, &str)], answers: &[&str]) -> FakeIo {
        FakeIo {
            files: files
                .iter()
                .map(|(p, t)| (p.to_string(), t.to_string()))
                .collect(),
            unreadable: None,
            out: Vec::new(),
            err: Vec::new(),
            host: ScriptedHost::new(answers),
        }
    }
    fn with_unreadable(path: &str) -> FakeIo {
        let mut io = FakeIo::new(&[], &[]);
        io.unreadable = Some(path.to_string());
        io
    }
}

impl CliIo for FakeIo {
    fn out(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn err(&mut self, text: &str) {
        self.err.push(text.to_string());
    }
    fn read_file(&mut self, path: &str) -> FileRead {
        if self.unreadable.as_deref() == Some(path) {
            return FileRead::Unreadable;
        }
        match self.files.iter().find(|(p, _)| p == path) {
            Some((_, t)) => FileRead::Text(t.clone()),
            None => FileRead::Missing,
        }
    }
    fn host(&mut self) -> &mut dyn Host {
        &mut self.host
    }
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

const EXPECTED_USAGE: &str = "Monsoon — a programming language for first-time coders\n\n  monsoon run <file.mon>        run a program\n  monsoon check <file.mon>      look for mistakes without running\n  monsoon bytecode <file.mon>   show the bytecode Monsoon makes";

#[test]
fn runs_a_program() {
    let mut io = FakeIo::new(&[("hello.mon", "print \"Hello\"")], &[]);
    assert_eq!(main_with(&args(&["run", "hello.mon"]), &mut io), 0);
    assert_eq!(io.host.transcript, vec!["Hello"]);
}

#[test]
fn a_missing_file() {
    let mut io = FakeIo::new(&[], &[]);
    assert_eq!(main_with(&args(&["run", "missing.mon"]), &mut io), 1);
    assert_eq!(
        io.err,
        vec!["Can't find missing.mon. Check the file name and the folder you're in."]
    );
}

#[test]
fn a_compile_mistake() {
    let mut io = FakeIo::new(&[("bad.mon", "prnt 1")], &[]);
    assert_eq!(main_with(&args(&["run", "bad.mon"]), &mut io), 1);
    assert!(io.err[0].starts_with("Line 1: `prnt` isn't a Monsoon word."));
}

#[test]
fn a_mistake_while_running() {
    let mut io = FakeIo::new(&[("oops.mon", "print 1 / 0")], &[]);
    assert_eq!(main_with(&args(&["run", "oops.mon"]), &mut io), 1);
    assert_eq!(io.err, vec!["Line 1: You can't divide by zero."]);
}

#[test]
fn an_empty_file() {
    let mut io = FakeIo::new(&[("empty.mon", "")], &[]);
    assert_eq!(main_with(&args(&["run", "empty.mon"]), &mut io), 0);
    assert!(io.out.is_empty());
    assert!(io.err.is_empty());
    assert!(io.host.transcript.is_empty());
}

#[test]
fn check_no_problems() {
    let mut io = FakeIo::new(&[("good.mon", "print 1")], &[]);
    assert_eq!(main_with(&args(&["check", "good.mon"]), &mut io), 0);
    assert_eq!(io.out, vec!["No problems found in good.mon."]);
}

#[test]
fn check_a_problem() {
    let mut io = FakeIo::new(&[("bad.mon", "prnt 1")], &[]);
    assert_eq!(main_with(&args(&["check", "bad.mon"]), &mut io), 1);
    assert_eq!(io.err.len(), 1);
}

#[test]
fn no_arguments_and_help_show_usage() {
    for a in [&[][..], &["help"], &["--help"]] {
        let mut io = FakeIo::new(&[], &[]);
        assert_eq!(main_with(&args(a), &mut io), 0);
        assert_eq!(io.out, vec![EXPECTED_USAGE]);
    }
    assert_eq!(USAGE, EXPECTED_USAGE);
}

#[test]
fn an_unknown_command() {
    let mut io = FakeIo::new(&[], &[]);
    assert_eq!(main_with(&args(&["fly"]), &mut io), 1);
    assert_eq!(io.err, vec![EXPECTED_USAGE]);
}

#[test]
fn a_missing_file_argument() {
    let mut io = FakeIo::new(&[], &[]);
    assert_eq!(main_with(&args(&["run"]), &mut io), 1);
    assert_eq!(io.err, vec![EXPECTED_USAGE]);
}

#[test]
fn version() {
    let mut io = FakeIo::new(&[], &[]);
    assert_eq!(main_with(&args(&["--version"]), &mut io), 0);
    assert_eq!(io.out, vec![env!("CARGO_PKG_VERSION")]);
}

#[test]
fn extra_arguments_are_ignored() {
    let mut io = FakeIo::new(&[("hello.mon", "print 1")], &[]);
    assert_eq!(main_with(&args(&["run", "hello.mon", "extra"]), &mut io), 0);
    assert_eq!(io.host.transcript, vec!["1"]);
}

#[test]
fn bytecode_prints_the_listing() {
    let mut io = FakeIo::new(&[("hello.mon", "print 1")], &[]);
    assert_eq!(main_with(&args(&["bytecode", "hello.mon"]), &mut io), 0);
    assert_eq!(
        io.out,
        vec!["main\n     1  line 1    number 1\n     2  line 1    print\n     3  line 1    end"]
    );
}

#[test]
fn bytecode_with_a_mistake_gives_the_check_error() {
    let mut io = FakeIo::new(&[("bad.mon", "prnt 1")], &[]);
    assert_eq!(main_with(&args(&["bytecode", "bad.mon"]), &mut io), 1);
    assert!(io.err[0].starts_with("Line 1: `prnt` isn't a Monsoon word."));
}

#[test]
fn an_unreadable_file_is_d10() {
    let mut io = FakeIo::with_unreadable("secret.mon");
    assert_eq!(main_with(&args(&["run", "secret.mon"]), &mut io), 1);
    assert_eq!(
        io.err,
        vec!["Can't open secret.mon. Check that it's a file you're allowed to read."]
    );
}

#[test]
fn input_ending_exits_zero_quietly() {
    let mut io = FakeIo::new(&[("ask.mon", "x = ask \"Name?\"\nprint x")], &[]);
    assert_eq!(main_with(&args(&["run", "ask.mon"]), &mut io), 0);
    assert!(io.err.is_empty());
}
