//! The golden examples: each `examples/*.mon` must give exactly its expected transcript.

mod common;
use common::{parse_expected, read_expected};
use monsoon::compile::compile;
use monsoon::host::ScriptedHost;
use monsoon::vm::{RunResult, run_program};
use std::path::{Path, PathBuf};

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn example_names() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(examples_dir())
        .unwrap()
        .filter_map(|e| {
            let name = e.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".mon").map(str::to_string)
        })
        .collect();
    names.sort();
    names
}

fn check_example(name: &str) {
    let dir = examples_dir();
    let source = std::fs::read_to_string(dir.join(format!("{name}.mon"))).unwrap();
    let (answers, transcript) = read_expected(&dir.join("expected").join(format!("{name}.json")));
    let program =
        compile(&source).unwrap_or_else(|e| panic!("{name}: line {}: {}", e.line, e.message));
    let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
    // ScriptedHost's random is always 0: `random a to b` gives a, `random item of` the first item.
    let mut host = ScriptedHost::new(&answers);
    assert_eq!(
        run_program(&program, &mut host),
        RunResult::Finished,
        "{name}"
    );
    assert_eq!(host.transcript, transcript, "{name}");
}

#[test]
fn there_are_examples_each_with_an_expected_file() {
    let names = example_names();
    assert!(names.len() >= 9, "{names:?}");
    for name in &names {
        assert!(
            examples_dir()
                .join("expected")
                .join(format!("{name}.json"))
                .exists(),
            "{name}"
        );
    }
}

#[test]
fn every_example_gives_its_expected_transcript() {
    for name in example_names() {
        check_example(&name);
    }
}

#[test]
fn greeter() {
    check_example("greeter");
}
#[test]
fn guess_the_number() {
    check_example("guess-the-number");
}
#[test]
fn hello() {
    check_example("hello");
}
#[test]
fn quiz() {
    check_example("quiz");
}
#[test]
fn rock_paper_scissors() {
    check_example("rock-paper-scissors");
}
#[test]
fn story() {
    check_example("story");
}
#[test]
fn times_table() {
    check_example("times-table");
}
#[test]
fn tip_calculator() {
    check_example("tip-calculator");
}
#[test]
fn weather() {
    check_example("weather");
}

#[test]
fn the_reader_handles_every_json_escape_and_crlf() {
    let text = "{\r\n  \"answers\": [ \"a\\\"b\", \"\\\\ \\/ \\b\\f\\n\\r\\t\" ],\r\n  \"extra\": { \"n\": [1, -2.5e3, true, false, null] },\r\n  \"transcript\": [\"\\u00e9 \\u2614 \\ud83d\\ude0e\", \"plain ☔\"]\r\n}\r\n";
    let (answers, transcript) = parse_expected(text);
    assert_eq!(answers, vec!["a\"b", "\\ / \u{8}\u{c}\n\r\t"]);
    assert_eq!(transcript, vec!["é ☔ 😎", "plain ☔"]);
}

#[test]
fn the_reader_handles_empty_arrays() {
    assert_eq!(
        parse_expected("{\"answers\":[],\"transcript\":[]}"),
        (vec![], vec![])
    );
}
