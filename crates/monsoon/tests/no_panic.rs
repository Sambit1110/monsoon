//! Random sources must never make the compiler or the VM panic.
//! A `Step::Error` is fine; only a panic (or the "bug in Monsoon" message) fails.

use monsoon::compile::compile;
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
                Step::Wait(_) | Step::SliceUsed | Step::EventDone => {}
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
