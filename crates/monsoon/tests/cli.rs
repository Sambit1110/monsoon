use monsoon::assets::Assets;
use monsoon::cli::{AssetRead, CliIo, FileRead, read_asset_from_disk, USAGE, main_with};
use monsoon::bytecode::Program;
use monsoon::host::{Host, ScriptedHost};

struct FakeIo {
    files: Vec<(String, String)>,
    unreadable: Option<String>,
    out: Vec<String>,
    err: Vec<String>,
    host: ScriptedHost,
    played: Vec<String>,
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
            played: Vec::new(),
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
    fn read_asset(&mut self, _path: &str) -> AssetRead {
        AssetRead::Missing
    }
    fn play(&mut self, _program: &Program, file: &str, _assets: Assets) -> i32 {
        self.played.push(file.to_string());
        0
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

#[test]
fn a_game_program_is_played_not_run_in_the_terminal() {
    let mut io = FakeIo::new(&[("game.mon", "ball = circle")], &[]);
    assert_eq!(main_with(&args(&["run", "game.mon"]), &mut io), 0);
    assert_eq!(io.played, vec!["game.mon"]);
    assert!(io.out.is_empty() && io.err.is_empty());
}

#[test]
fn a_text_program_never_reaches_play() {
    let mut io = FakeIo::new(&[("hello.mon", "print \"Hi\"")], &[]);
    assert_eq!(main_with(&args(&["run", "hello.mon"]), &mut io), 0);
    assert_eq!(io.host.transcript, vec!["Hi"]);
    assert!(io.played.is_empty());
}

#[test]
fn check_and_bytecode_do_not_open_a_window() {
    let mut io = FakeIo::new(&[("game.mon", "ball = circle")], &[]);
    assert_eq!(main_with(&args(&["check", "game.mon"]), &mut io), 0);
    assert_eq!(io.out, vec!["No problems found in game.mon."]);
    assert!(io.played.is_empty());
    let mut io = FakeIo::new(&[("game.mon", "ball = circle")], &[]);
    assert_eq!(main_with(&args(&["bytecode", "game.mon"]), &mut io), 0);
    assert!(!io.out.is_empty());
    assert!(io.played.is_empty());
}

// ---- picture and sound files, read from a real folder ----

/// Reads real files, like the binary does, and remembers what it was asked to play.
struct DiskIo {
    out: Vec<String>,
    err: Vec<String>,
    host: ScriptedHost,
    /// (picture count, sound count) of each game handed to `play`.
    played: Vec<(usize, usize)>,
}

impl DiskIo {
    fn new() -> DiskIo {
        DiskIo { out: Vec::new(), err: Vec::new(), host: ScriptedHost::new(&[]), played: Vec::new() }
    }
}

impl CliIo for DiskIo {
    fn out(&mut self, text: &str) {
        self.out.push(text.to_string());
    }
    fn err(&mut self, text: &str) {
        self.err.push(text.to_string());
    }
    fn read_file(&mut self, path: &str) -> FileRead {
        match std::fs::read(path) {
            Ok(bytes) => FileRead::Text(String::from_utf8_lossy(&bytes).into_owned()),
            Err(_) => FileRead::Missing,
        }
    }
    fn host(&mut self) -> &mut dyn Host {
        &mut self.host
    }
    fn read_asset(&mut self, path: &str) -> AssetRead {
        read_asset_from_disk(path)
    }
    fn play(&mut self, _program: &Program, _file: &str, assets: Assets) -> i32 {
        self.played.push((assets.pictures.len(), assets.sounds.len()));
        assert_eq!(assets.names.pictures.len(), assets.pictures.len());
        assert_eq!(assets.names.sounds.len(), assets.sounds.len());
        0
    }
}

fn temp_folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("monsoon-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const COIN_PNG: &[u8] = include_bytes!("../assets/pictures/coin.png");

/// A tiny valid WAV: 8000 Hz, mono, 16-bit, 100 samples of silence.
fn tiny_wav() -> Vec<u8> {
    let data_len: u32 = 200;
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data_len).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&8000u32.to_le_bytes());
    w.extend_from_slice(&16000u32.to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&data_len.to_le_bytes());
    w.extend_from_slice(&vec![0u8; data_len as usize]);
    w
}

/// Runs `monsoon run` on `<dir>/<mon_name>` with the given source.
fn run_game(dir: &std::path::Path, mon_name: &str, source: &str) -> (i32, DiskIo) {
    let mon = dir.join(mon_name);
    std::fs::write(&mon, source).unwrap();
    let mut io = DiskIo::new();
    let code = main_with(&args(&["run", mon.to_str().unwrap()]), &mut io);
    (code, io)
}

fn builtin_counts() -> (usize, usize) {
    let a = Assets::builtin();
    (a.pictures.len(), a.sounds.len())
}

#[test]
fn file_problems_stop_before_the_window() {
    let dir = temp_folder("problems");

    // No hero.png at all.
    let (code, io) = run_game(&dir, "game.mon", "hero = picture \"hero.png\"");
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 1: Can't find the picture hero.png next to game.mon."]);
    assert!(io.played.is_empty());

    // A folder is not a file.
    std::fs::create_dir_all(dir.join("hero.png")).unwrap();
    let (code, io) = run_game(&dir, "game.mon", "hero = picture \"hero.png\"");
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 1: Can't find the picture hero.png next to game.mon."]);
    std::fs::remove_dir_all(dir.join("hero.png")).unwrap();

    // Not a PNG.
    std::fs::write(dir.join("hero.png"), "not a png").unwrap();
    let (code, io) = run_game(&dir, "game.mon", "hero = picture \"hero.png\"");
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 1: Monsoon couldn't read hero.png. Check that it really is a PNG file."]);
    assert!(io.played.is_empty());

    // A sound that is empty; the line is the line that names it.
    std::fs::write(dir.join("jump.wav"), "").unwrap();
    let source = "hero = picture knight\nplay sound \"jump.wav\"";
    let (code, io) = run_game(&dir, "game.mon", source);
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 2: Monsoon couldn't read jump.wav. Check that it really is a WAV or OGG file."]);
    assert!(io.played.is_empty());

    // A picture wider than 2048 pixels (only the header is needed to say so).
    let mut wide = b"\x89PNG\r\n\x1a\n".to_vec();
    wide.extend_from_slice(&13u32.to_be_bytes());
    wide.extend_from_slice(b"IHDR");
    wide.extend_from_slice(&3000u32.to_be_bytes());
    wide.extend_from_slice(&2500u32.to_be_bytes());
    wide.extend_from_slice(&[8, 6, 0, 0, 0]);
    std::fs::write(dir.join("wide.png"), wide).unwrap();
    let (code, io) = run_game(&dir, "game.mon", "hero = picture \"wide.png\"");
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 1: wide.png is 3000 × 2500 pixels. Pictures can be at most 2048 × 2048."]);

    // 21 MB, picture and sound.
    std::fs::write(dir.join("big.png"), vec![0u8; 21 * 1024 * 1024]).unwrap();
    let (code, io) = run_game(&dir, "game.mon", "hero = picture \"big.png\"");
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 1: big.png is too big. Picture and sound files can be at most 20 MB."]);
    std::fs::write(dir.join("big.ogg"), vec![0u8; 21 * 1024 * 1024]).unwrap();
    let (code, io) = run_game(&dir, "game.mon", "hero = picture knight\nplay music \"big.ogg\"");
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 2: big.ogg is too big. Picture and sound files can be at most 20 MB."]);
    assert!(io.played.is_empty());

    // The first file that fails, in the order the program names them.
    std::fs::write(dir.join("hero.png"), COIN_PNG).unwrap();
    let source = "a = picture \"hero.png\"\nb = picture \"nope.png\"\nc = picture \"wide.png\"";
    let (code, io) = run_game(&dir, "game.mon", source);
    assert_eq!(code, 1);
    assert_eq!(io.err, vec!["Line 2: Can't find the picture nope.png next to game.mon."]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn files_are_found_next_to_the_mon_file() {
    let root = temp_folder("next-to");
    let dir = root.join("my games");
    std::fs::create_dir_all(dir.join("art")).unwrap();
    std::fs::write(dir.join("art").join("Hero.PNG"), COIN_PNG).unwrap();
    std::fs::write(dir.join("jump.WAV"), tiny_wav()).unwrap();
    std::fs::write(root.join("shared.png"), COIN_PNG).unwrap();
    let (pictures, sounds) = builtin_counts();

    let (code, io) = run_game(&dir, "x.mon", "hero = picture \"art/Hero.PNG\"");
    assert_eq!((code, io.err.clone()), (0, Vec::<String>::new()));
    assert_eq!(io.played, vec![(pictures + 1, sounds)]);

    let (code, io) = run_game(&dir, "x.mon", "hero = picture \"../shared.png\"");
    assert_eq!((code, io.err.clone()), (0, Vec::<String>::new()));
    assert_eq!(io.played, vec![(pictures + 1, sounds)]);

    // The same file used twice is loaded once; a sound counts too.
    let source = "a = picture \"art/Hero.PNG\"\nb = picture \"art/Hero.PNG\"\nplay sound \"jump.WAV\"";
    let (code, io) = run_game(&dir, "x.mon", source);
    assert_eq!((code, io.err.clone()), (0, Vec::<String>::new()));
    assert_eq!(io.played, vec![(pictures + 1, sounds + 1)]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_game_with_no_files_gets_just_the_built_ins() {
    let dir = temp_folder("builtins");
    let (code, io) = run_game(&dir, "x.mon", "hero = picture knight\nplay sound coin");
    assert_eq!(code, 0);
    assert_eq!(io.played, vec![builtin_counts()]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn check_and_bytecode_do_not_read_the_files() {
    let dir = temp_folder("check");
    let mon = dir.join("x.mon");
    std::fs::write(&mon, "hero = picture \"hero.png\"").unwrap();
    for command in ["check", "bytecode"] {
        let mut io = DiskIo::new();
        assert_eq!(main_with(&args(&[command, mon.to_str().unwrap()]), &mut io), 0, "{command}");
        assert!(io.err.is_empty() && io.played.is_empty());
    }
    let _ = std::fs::remove_dir_all(&dir);
}
