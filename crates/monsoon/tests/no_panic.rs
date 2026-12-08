//! Random sources must never make the compiler or the VM panic.
//! A `Step::Error` is fine; only a panic (or the "bug in Monsoon" message) fails.

use monsoon::assets::AssetNames;
use monsoon::ast::Key;
use monsoon::compile::compile;
use monsoon::game::{FrameInput, Game, GameState};
use monsoon::errors::OUR_BUG;
use monsoon::engine::Engine;
use monsoon::host::{Host, ScriptedHost};
use monsoon::tokens::{COLOURS, GAME_WORDS, KEYWORDS};
use monsoon::vm::{RunResult, Step, Vm, run_program};

const SEED: u64 = 0x4d4f_4e53_4f4f_4e21;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A number in 0..n.
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Outcome {
    CompileError,
    Finished,
    RuntimeError,
    StillRunning,
}

/// A scripted host that also has a stage, so game programs can run.
struct StageHost {
    inner: ScriptedHost,
    engine: Engine,
}

impl Host for StageHost {
    fn show(&mut self, text: &str) {
        self.inner.show(text);
    }
    fn ask(&mut self, prompt: &str) -> Option<String> {
        self.inner.ask(prompt)
    }
    fn sleep(&mut self, seconds: f64) {
        self.inner.sleep(seconds);
    }
    fn random(&mut self) -> f64 {
        self.inner.random()
    }
    fn stage(&mut self) -> Option<&mut Engine> {
        Some(&mut self.engine)
    }
}

/// Compile and drive a source; Err(why) when something panicked or hit a Monsoon bug.
fn drive(src: &str) -> Result<Outcome, String> {
    let outcome = std::panic::catch_unwind(|| {
        let program = match compile(src) {
            Ok(p) => p,
            Err(e) if e.message == OUR_BUG => {
                return Err("compile gave the bug message".to_string());
            }
            Err(_) => return Ok(Outcome::CompileError),
        };
        let mut vm = Vm::new(&program);
        let mut host = StageHost { inner: ScriptedHost::new(&[]), engine: Engine::new() };
        for _ in 0..50 {
            match vm.run(&mut host, 1000) {
                Step::Finished => return Ok(Outcome::Finished),
                Step::Ask(_) => vm.answer("1"),
                Step::Wait(_) | Step::SliceUsed | Step::EventDone | Step::Say(_) | Step::Choose(_) => {}
                Step::Error(e) if e.message == OUR_BUG => {
                    return Err("the VM gave the bug message".to_string());
                }
                Step::Error(_) => return Ok(Outcome::RuntimeError),
            }
        }
        Ok(Outcome::StillRunning)
    });
    match outcome {
        Ok(r) => r,
        Err(_) => Err("a panic escaped".to_string()),
    }
}

/// Counts of how the sources ended: compile error, finished, runtime error, still running.
fn check_all(name: &str, sources: Vec<String>) -> [usize; 4] {
    println!("{name}: seed {SEED:#x}, {} sources", sources.len());
    let mut failures = Vec::new();
    let mut counts = [0; 4];
    for src in &sources {
        match drive(src) {
            Ok(o) => counts[o as usize] += 1,
            Err(why) => {
                failures.push(format!("{why}\n--- source ---\n{src}\n--------------"));
                if failures.len() >= 5 {
                    break;
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{name} (seed {SEED:#x}) found problems:\n{}",
        failures.join("\n")
    );
    println!(
        "{name}: compile errors {}, finished {}, runtime errors {}, still running {}",
        counts[0], counts[1], counts[2], counts[3]
    );
    counts
}

#[test]
fn random_token_soup() {
    let mut rng = Rng(SEED);
    let extras = [
        "x",
        "score",
        "a_1",
        "0",
        "7",
        "2.5",
        "99999999999999999999",
        "\"hi\"",
        "\"☔\"",
        "\"\"",
        "+",
        "-",
        "*",
        "/",
        "(",
        ")",
        ",",
        "=",
        "\n",
        "\n    ",
        "#",
        "café",
        "\"unclosed",
        "\u{200b}",
        "\r",
    ];
    let words: Vec<&str> = KEYWORDS
        .iter()
        .chain(GAME_WORDS)
        .chain(COLOURS)
        .copied()
        .collect();
    let mut sources = Vec::new();
    for _ in 0..5000 {
        let pieces = 1 + rng.below(40);
        let mut src = String::new();
        for i in 0..pieces {
            if i > 0 && rng.below(4) != 0 {
                src.push(' ');
            }
            if rng.below(2) == 0 {
                src.push_str(rng.pick(&words));
            } else {
                src.push_str(rng.pick(&extras));
            }
        }
        sources.push(src);
    }
    let _ = check_all("random_token_soup", sources);
}

fn expr(rng: &mut Rng, depth: usize) -> String {
    let leaves = [
        "0",
        "1",
        "3",
        "2.5",
        "x",
        "xs",
        "n",
        "ask \"?\"",
        "list 1, 2",
        "random 1 to 3",
    ];
    if depth == 0 {
        return rng.pick(&leaves).to_string();
    }
    match rng.below(8) {
        0 => format!("item 1 of {}", expr(rng, depth - 1)),
        1 => format!("length of {}", expr(rng, depth - 1)),
        2 => format!("{} + {}", expr(rng, depth - 1), expr(rng, depth - 1)),
        3 => format!("(not {})", expr(rng, depth - 1)),
        4 => format!("w with {}", expr(rng, depth - 1)),
        _ => rng.pick(&leaves).to_string(),
    }
}

fn statement(rng: &mut Rng, out: &mut String) {
    // `give back` is only valid inside a word, so it appears only in the `to w` template.
    let e = |rng: &mut Rng| expr(rng, 2);
    match rng.below(12) {
        0 => out.push_str(&format!("x = {}\n", e(rng))),
        1 => out.push_str(&format!("print {}\n", e(rng))),
        2 => {
            out.push_str(&format!("if {}\n    print {}\n", e(rng), e(rng)));
            if rng.below(2) == 0 {
                out.push_str(&format!("else\n    print {}\n", e(rng)));
            }
        }
        3 => out.push_str(&format!("repeat {} times\n    x = {}\n", e(rng), e(rng))),
        4 => out.push_str(&format!(
            "for each n from {} to {}\n    print n\n",
            e(rng),
            e(rng)
        )),
        5 => out.push_str(&format!("add {} to xs\n", e(rng))),
        6 => out.push_str(&format!(
            "to v with a\n    give back {}\nv with {}\n",
            e(rng),
            e(rng)
        )),
        7 => out.push_str("x = 1\n"),
        8 => out.push_str(if rng.below(4) == 0 {
            "wait 0\n"
        } else {
            "wait 0 seconds\n"
        }),
        9 => out.push_str("stop\n"),
        10 => out.push_str("xs = list 1, 2\n"),
        _ => out.push_str(&format!("x = {}\n", e(rng))),
    }
}

#[test]
fn random_small_programs() {
    let mut rng = Rng(SEED ^ 0x9e37_79b9_7f4a_7c15);
    let mut sources = Vec::new();
    for i in 0..2000 {
        // Most programs start by defining the names the templates use, so they get past the checker.
        let mut src = if i % 5 == 0 {
            String::new()
        } else {
            String::from("xs = list 1, 2\nx = 1\nn = 1\nto w with a\n    give back a\n")
        };
        for _ in 0..(1 + rng.below(12)) {
            statement(&mut rng, &mut src);
        }
        sources.push(src);
    }
    let [compile_errors, finished, runtime_errors, _running] =
        check_all("random_small_programs", sources);
    // The run is only evidence if many programs really reach the VM.
    assert!(
        compile_errors <= 1000,
        "too few compiled: {compile_errors} of 2000 failed to compile"
    );
    assert!(finished >= 200, "only {finished} programs finished");
    assert!(
        runtime_errors >= 200,
        "only {runtime_errors} programs ended in a runtime error"
    );
}

#[test]
fn wait_for_a_huge_time_is_recorded_not_a_panic() {
    // D7: a huge `wait` is accepted like any other number and handed to the host.
    // Monsoon has no `1e300` syntax, so the number is written out: a 1 and 300 zeros.
    let src = format!("wait 1{} seconds\nprint \"done\"", "0".repeat(300));
    let program = compile(&src).unwrap_or_else(|e| panic!("compile failed: {e:?}"));
    let mut host = ScriptedHost::new(&[]);
    let result = run_program(&program, &mut host);
    assert_eq!(result, RunResult::Finished);
    assert_eq!(host.slept.len(), 1);
    assert!(host.slept[0] > 1e299);
    assert_eq!(host.transcript, vec!["done"]);
}

// ---- the game driver ----

/// Real built-in picture names, a misspelling, a file name and a plain word.
const PICTURE_WORDS: &[&str] = &["knight", "coin", "slime", "heart", "knigt", "zebra", "\"hero.png\"", "\"a.jpg\"", "n"];
/// Real built-in sound names, a misspelling, a file name and a plain word.
const SOUND_WORDS: &[&str] = &["coin", "hit", "door", "click", "con", "banana", "\"jump.wav\"", "\"jump.mp3\"", "n"];

fn game_expr(rng: &mut Rng, huge: &str) -> String {
    let leaves = [
        "1", "0.5", "-3", "0", "pace", "n", "x of a", "y of b", "size of a", "x of t",
        "random 1 to 20", "length of text of t",
    ];
    match rng.below(10) {
        0..=2 => huge.to_string(),
        3 => format!("{} + {}", rng.pick(&leaves), rng.pick(&leaves)),
        4 => format!("{} * {}", rng.pick(&leaves), rng.pick(&leaves)),
        5 => format!("{} - {}", rng.pick(&leaves), rng.pick(&leaves)),
        _ => rng.pick(&leaves).to_string(),
    }
}

fn game_statement(rng: &mut Rng, huge: &str, out: &mut String, indent: &str) {
    let shape = |rng: &mut Rng| rng.pick(&["a", "b", "t"]);
    let e = |rng: &mut Rng| game_expr(rng, huge);
    let line = match rng.below(27) {
        0..=3 => format!("move {} {} {}", shape(rng), rng.pick(&["left", "right", "up", "down"]), e(rng)),
        4 => format!("move {} to {}, {}", shape(rng), e(rng), e(rng)),
        5 => format!("x of {} = {}", shape(rng), e(rng)),
        6 => format!("y of {} = {}", shape(rng), e(rng)),
        7 => format!("size of {} = {}", shape(rng), e(rng)),
        8 => format!("colour of {} = {}", shape(rng), rng.pick(&["red", "\"blue\"", "n", "\"mauve\""])),
        9 => format!("text of {} = {}", shape(rng), rng.pick(&["\"hey\"", "n", "x of a"])),
        10 => format!("print {}", e(rng)),
        11 | 12 => format!("n = n + {}", e(rng)),
        13 | 14 => format!("pace = pace * {}", rng.pick(&["2", "1000", "pace", "-1"])),
        15 => format!("remove {}", shape(rng)),
        16 => "stop".to_string(),
        17 => format!("wait {} seconds", rng.pick(&["0", "0.05", "0.5"])),
        18 => format!("if {} > {}\n{indent}    print n", e(rng), e(rng)),
        20 => format!("move {0} right {1}\n{indent}move {0} right {1}\n{indent}move {0} left x of {0}", shape(rng), huge),
        21 => format!("x of {0} = {1}\n{indent}x of {0} = x of {0} * 3\n{indent}move b left x of {0}", shape(rng), huge),
        22 => format!("a = picture {}", rng.pick(PICTURE_WORDS)),
        23 => format!("play sound {}", rng.pick(SOUND_WORDS)),
        24 => format!("picture of {} = {}", shape(rng), rng.pick(&["\"knight\"", "\"nope.png\"", "\"\"", "n", "\"coin\"", "\"x.PNG\""])),
        25 => format!("b = picture {} at {}, {}", rng.pick(PICTURE_WORDS), e(rng), e(rng)),
        26 => rng.pick(&["play music \"song.ogg\"", "stop music", "play sound \"hit.wav\""]).to_string(),
        _ => format!("a = {}", rng.pick(&["circle red", "square blue at 3, 3", "text \"yo\"", "n"])),
    };
    out.push_str(indent);
    out.push_str(&line);
    out.push('\n');
}

fn game_source(rng: &mut Rng, huge: &str) -> String {
    let mut src = String::new();
    if rng.below(8) != 0 {
        src.push_str("a = circle red\nb = square blue at 4, 4\nt = text \"hi\"\npace = 1\nn = 0\n");
    }
    for _ in 0..rng.below(4) {
        game_statement(rng, huge, &mut src, "");
    }
    for _ in 0..rng.below(5) {
        let head = match rng.below(10) {
            0 => "when left key".to_string(),
            1 => "when space key".to_string(),
            2 => "when a key".to_string(),
            3 => format!("when {} touches edge", rng.pick(&["a", "b", "t"])),
            4 => format!("when a touches {}", rng.pick(&["b", "t", "a"])),
            5 => format!("when {} is clicked", rng.pick(&["a", "b", "t"])),
            6 => format!("every {} seconds", rng.pick(&["0.1", "1", "2"])),
            _ => "forever".to_string(),
        };
        src.push_str(&head);
        src.push('\n');
        for _ in 0..(1 + rng.below(3)) {
            game_statement(rng, huge, &mut src, "    ");
        }
    }
    src
}

#[test]
fn random_game_programs_never_panic_the_driver() {
    let mut rng = Rng(SEED ^ 0x1234_5678_9abc_def1);
    let huge = format!("1{}", "0".repeat(308));
    let (mut compiled, mut failed) = (0, 0);
    for _ in 0..1500 {
        let src = game_source(&mut rng, &huge);
        let program = match compile(&src) {
            Ok(p) => p,
            Err(e) if e.message == OUR_BUG => panic!("compile gave the bug message:\n{src}"),
            Err(_) => continue,
        };
        compiled += 1;
        let mut frame_rng = Rng(rng.next());
        let mut randoms = Rng(rng.next());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut game = Game::with_names(&program, AssetNames::builtin(), Box::new(move || (randoms.next() % 1000) as f64 / 1000.0));
            for _ in 0..120 {
                let mut keys_down = Vec::new();
                for key in [Key::Left, Key::Right, Key::Up, Key::Down, Key::Space, Key::Letter('a')] {
                    if frame_rng.below(4) == 0 {
                        keys_down.push(key);
                    }
                }
                let clicks = if frame_rng.below(10) == 0 {
                    vec![(frame_rng.below(700) as f64, frame_rng.below(520) as f64)]
                } else {
                    Vec::new()
                };
                let dt = frame_rng.below(250) as f64 / 1000.0;
                let out = game.frame(&FrameInput { dt, keys_down, clicks });
                if let GameState::Failed(e) = &out.state {
                    return if e.message == OUR_BUG { Err("the driver gave the bug message") } else { Ok(true) };
                }
            }
            Ok(false)
        }));
        match result {
            Err(_) => panic!("a panic escaped the game driver:\n--- source ---\n{src}"),
            Ok(Err(why)) => panic!("{why}:\n--- source ---\n{src}"),
            Ok(Ok(did_fail)) => failed += usize::from(did_fail),
        }
    }
    println!("random_game_programs: compiled {compiled} of 1500, ended in a runtime error {failed}");
    assert!(compiled >= 300, "only {compiled} game programs compiled");
    assert!(failed >= 20, "only {failed} game programs ended in a runtime error");
}

// ---- worlds ----

/// Legend lines that are wrong on purpose; one is added to some programs.
const BROKEN_LEGEND_LINES: &[&str] = &[
    "T is tree, solid, solid", "@ is player", "~ is", "s is slime, big", "5 is grass",
    "T is tree, picture zebra", "c is coin", "x is 5",
];

fn world_statement(rng: &mut Rng, out: &mut String, indent: &str, in_event: bool) {
    let mover = |rng: &mut Rng| rng.pick(&["hero", "slime", "coin", "tree", "ghost"]);
    let line = match rng.below(16) {
        0 => format!("{} moves with {} keys", mover(rng), rng.pick(&["arrow", "wasd", "wasd", "arrow", "mouse"])),
        1 => format!("{} chases {}", mover(rng), mover(rng)),
        2 => format!("{} follows {}", mover(rng), mover(rng)),
        3 => format!("{} wanders", mover(rng)),
        4 => format!("{} stops", mover(rng)),
        5 => format!("speed of {} = {}", mover(rng), rng.pick(&["1", "0", "-1", "50", "0.5", "n"])),
        6 => format!("camera follows {}", mover(rng)),
        7 => format!("add {} at {}, {}", rng.pick(&["coin", "slime", "tree", "hero", "dragon"]), rng.pick(&["1", "3", "0", "-2", "99", "2.5"]), rng.pick(&["1", "4", "0", "-1", "99"])),
        8 if in_event => format!("remove that {}", rng.pick(&["coin", "slime", "hero"])),
        9 if in_event => format!("print x of that {}", rng.pick(&["coin", "slime", "hero"])),
        10 => format!("label = text \"Coins: 0\" on screen at {}, {}", rng.pick(&["1", "5", "0", "40"]), rng.pick(&["1", "3", "0"])),
        11 => format!("icon = {} on screen at 2, 2", rng.pick(&["picture coin", "circle red", "square blue", "picture zebra"])),
        12 => format!("print size of {}", mover(rng)),
        13 => format!("move hero {} {}", rng.pick(&["left", "right", "up", "down"]), rng.pick(&["1", "100", "0.3"])),
        8 | 9 | 14 => "n = n + 1".to_string(),
        _ => "stop".to_string(),
    };
    out.push_str(indent);
    out.push_str(&line);
    out.push('\n');
}

fn world_source(rng: &mut Rng) -> String {
    let mut src = String::new();
    src.push_str("T is tree, solid\n~ is water, solid\nc is coin\n@ is hero, picture knight\ns is slime\n");
    if rng.below(4) == 0 {
        src.push_str(rng.pick(BROKEN_LEGEND_LINES));
        src.push('\n');
    }
    if rng.below(6) == 0 {
        src.push_str("ground grass\n");
    }
    src.push_str("n = 0\n");
    if rng.below(12) != 0 {
        src.push_str("world\n");
        let width = 1 + rng.below(30);
        for _ in 0..(1 + rng.below(20)) {
            src.push_str("    ");
            for _ in 0..width {
                src.push_str(rng.pick(&["T", ".", "c", "@", "~", "s", "T", ".", ".", ".", " "]));
            }
            src.push('\n');
        }
    }
    for _ in 0..rng.below(5) {
        world_statement(&mut *rng, &mut src, "", false);
    }
    for _ in 0..rng.below(4) {
        let head = match rng.below(6) {
            0 => "when hero touches a coin".to_string(),
            1 => "when a slime touches the hero".to_string(),
            2 => "when hero touches a slime".to_string(),
            3 => "when hero touches a tree".to_string(),
            4 => "when right key".to_string(),
            _ => "every 1 seconds".to_string(),
        };
        src.push_str(&head);
        src.push('\n');
        for _ in 0..(1 + rng.below(3)) {
            world_statement(&mut *rng, &mut src, "    ", true);
        }
    }
    src
}

#[test]
fn random_world_programs_never_panic_the_driver() {
    let mut rng = Rng(SEED ^ 0x0f0f_1234_5678_9abd);
    let (mut compiled, mut with_world) = (0, 0);
    for _ in 0..700 {
        let src = world_source(&mut rng);
        let program = match compile(&src) {
            Ok(p) => p,
            Err(e) if e.message == OUR_BUG => panic!("compile gave the bug message:\n{src}"),
            Err(_) => continue,
        };
        compiled += 1;
        with_world += usize::from(program.world.is_some());
        let mut frame_rng = Rng(rng.next());
        let mut randoms = Rng(rng.next());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut game = Game::with_names(&program, AssetNames::builtin(), Box::new(move || (randoms.next() % 1000) as f64 / 1000.0));
            for _ in 0..120 {
                let mut keys_down = Vec::new();
                for key in [Key::Left, Key::Right, Key::Up, Key::Down, Key::Letter('a'), Key::Letter('d')] {
                    if frame_rng.below(3) == 0 {
                        keys_down.push(key);
                    }
                }
                let dt = frame_rng.below(250) as f64 / 1000.0;
                let out = game.frame(&FrameInput { dt, keys_down, clicks: Vec::new() });
                if let GameState::Failed(e) = &out.state {
                    return if e.message == OUR_BUG { Err("the driver gave the bug message") } else { Ok(()) };
                }
            }
            Ok(())
        }));
        match result {
            Err(_) => panic!("a panic escaped the game driver:\n--- source ---\n{src}"),
            Ok(Err(why)) => panic!("{why}:\n--- source ---\n{src}"),
            Ok(Ok(())) => {}
        }
    }
    println!("random_world_programs: compiled {compiled} of 700, {with_world} with a world");
    assert!(compiled >= 100, "only {compiled} world programs compiled");
    assert!(with_world >= 50, "only {with_world} had a world");
}

// ---- areas and talking ----

/// One area map: random rows, with `doors` (digits) put on some of them.
fn area_block(rng: &mut Rng, name: &str, doors: &[char]) -> String {
    let width = 3 + rng.below(12);
    let height = 2 + rng.below(6);
    let mut rows: Vec<Vec<char>> = (0..height)
        .map(|_| {
            (0..width)
                .map(|_| match rng.below(500) {
                    0 => rng.pick(&["1", "2"]),
                    _ => rng.pick(&["T", ".", "c", "@", "~", " ", ".", ".", "T"]),
                }
                .chars()
                .next()
                .unwrap())
                .collect()
        })
        .collect();
    // A row that starts with a space would only move the whole map's indent.
    for row in rows.iter_mut() {
        if row[0] == ' ' {
            row[0] = '.';
        }
    }
    for &d in doors {
        let (r, c) = (rng.below(height), rng.below(width));
        rows[r][c] = d;
    }
    let mut out = format!("area {name}\n");
    for row in rows {
        out.push_str("    ");
        out.extend(row);
        out.push('\n');
    }
    out
}

fn talk_statement(rng: &mut Rng, out: &mut String, indent: &str) {
    let area = |rng: &mut Rng| rng.pick(&["village", "cave", "castle", "vilage", "nowhere"]);
    let line = match rng.below(9) {
        0 => format!("say {}", rng.pick(&["\"Hello\"", "n", "\"\"", "1 + 1", "list 1, 2"])),
        1 => format!("go to {}", area(rng)),
        2 => {
            let count = 1 + rng.below(7);
            let items: Vec<String> = (0..count).map(|i| format!("\"c{i}\"")).collect();
            format!("answer = choose {}", items.join(", "))
        }
        3 => "answer = choose list 1, 2, 3".to_string(),
        4 => "answer = choose list 1".to_string(),
        5 => "if answer is \"c1\"\n".to_string() + indent + "    say \"One\"",
        6 => format!("print {}", rng.pick(&["answer", "n", "\"hi\""])),
        7 => "n = n + 1".to_string(),
        _ => format!("move hero {} {}", rng.pick(&["left", "right", "up", "down"]), rng.pick(&["1", "2", "0.3"])),
    };
    out.push_str(indent);
    out.push_str(&line);
    out.push('\n');
}

fn area_source(rng: &mut Rng) -> String {
    let mut src = String::new();
    src.push_str("T is tree, solid\n~ is water, solid\nc is coin\n@ is hero, picture knight\n");
    src.push_str("s is slime\no is old_man\n");
    let count = 1 + rng.below(3);
    let names = ["village", "cave", "castle"];
    for i in 0..count {
        // Door 1 joins areas 0 and 1, door 2 joins areas 1 and 2; one time in six a door is broken.
        let mut doors = Vec::new();
        if (i < 2 && count > 1) && rng.below(6) != 0 {
            doors.push('1');
        }
        if count == 3 && (i == 1 || i == 2) && rng.below(6) != 0 {
            doors.push('2');
        }
        let name = if rng.below(25) == 0 { names[0] } else { names[i] };
        src.push_str(&area_block(&mut *rng, name, &doors));
        if rng.below(3) == 0 {
            src.push_str("    o.s\n");
        }
        src.push('\n');
    }
    src.push_str("n = 0\nanswer = 0\n");
    if rng.below(10) != 0 {
        src.push_str("hero moves with arrow keys\n");
    }
    if rng.below(3) == 0 {
        src.push_str("slime chases hero\n");
    }
    for _ in 0..rng.below(3) {
        talk_statement(&mut *rng, &mut src, "");
    }
    for _ in 0..(1 + rng.below(4)) {
        let head = match rng.below(6) {
            0 => format!("when hero enters {}", rng.pick(&["village", "cave", "castle", "cavee"])),
            1 => "when hero talks to old_man".to_string(),
            2 => "when hero talks to slime".to_string(),
            3 => "when hero touches a slime".to_string(),
            4 => "when space key".to_string(),
            _ => "when hero touches a coin".to_string(),
        };
        src.push_str(&head);
        src.push('\n');
        for _ in 0..(1 + rng.below(3)) {
            talk_statement(&mut *rng, &mut src, "    ");
        }
    }
    src
}

#[test]
fn random_area_and_talking_programs_never_panic_the_driver() {
    let mut rng = Rng(SEED ^ 0x7a1c_0ffe_e5ee_d123);
    let (mut compiled, mut with_areas) = (0, 0);
    for _ in 0..900 {
        let src = area_source(&mut rng);
        let program = match compile(&src) {
            Ok(p) => p,
            Err(e) if e.message == OUR_BUG => panic!("compile gave the bug message:\n{src}"),
            Err(_) => continue,
        };
        compiled += 1;
        with_areas += usize::from(src.contains("area "));
        let mut frame_rng = Rng(rng.next());
        let mut randoms = Rng(rng.next());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut game = Game::with_names(&program, AssetNames::builtin(), Box::new(move || (randoms.next() % 1000) as f64 / 1000.0));
            for _ in 0..180 {
                let mut keys_down = Vec::new();
                for key in [Key::Left, Key::Right, Key::Up, Key::Down, Key::Space, Key::Space] {
                    if frame_rng.below(3) == 0 {
                        keys_down.push(key);
                    }
                }
                let clicks = if frame_rng.below(8) == 0 {
                    vec![(frame_rng.below(700) as f64, frame_rng.below(520) as f64)]
                } else {
                    Vec::new()
                };
                let dt = frame_rng.below(250) as f64 / 1000.0;
                let out = game.frame(&FrameInput { dt, keys_down, clicks });
                if let GameState::Failed(e) = &out.state {
                    return if e.message == OUR_BUG { Err("the driver gave the bug message") } else { Ok(()) };
                }
            }
            Ok(())
        }));
        match result {
            Err(_) => panic!("a panic escaped the game driver:\n--- source ---\n{src}"),
            Ok(Err(why)) => panic!("{why}:\n--- source ---\n{src}"),
            Ok(Ok(())) => {}
        }
    }
    println!("random_area_programs: compiled {compiled} of 900, {with_areas} with areas");
    assert!(compiled >= 150, "only {compiled} area programs compiled");
    assert!(with_areas >= 100, "only {with_areas} had areas");
}
