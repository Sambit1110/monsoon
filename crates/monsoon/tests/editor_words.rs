//! The VS Code grammar must colour exactly Monsoon's words.

use monsoon::tokens::{COLOURS, GAME_WORDS, KEYWORDS};
use std::path::Path;

/// The words in the `"match"` line of the grammar entry called `entry`.
fn grammar_words(entry: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../editors/vscode/syntaxes/monsoon.tmLanguage.json");
    let grammar = std::fs::read_to_string(path).unwrap();
    let start = grammar
        .find(&format!("\"{entry}\": {{"))
        .unwrap_or_else(|| panic!("no `{entry}` entry in the grammar"));
    let rest = &grammar[start..];
    let open = rest.find("\\\\b(?:").unwrap() + "\\\\b(?:".len();
    let close = open + rest[open..].find(")\\\\b").unwrap();
    rest[open..close].split('|').map(str::to_string).collect()
}

fn check(entry: &str, words: &[&str]) {
    assert_eq!(
        grammar_words(entry),
        words,
        "the `{entry}` list in editors/vscode/syntaxes/monsoon.tmLanguage.json must match tokens.rs"
    );
}

#[test]
fn grammar_keywords_match_tokens() {
    check("keywords", KEYWORDS);
}

#[test]
fn grammar_game_words_match_tokens() {
    check("game-words", GAME_WORDS);
}

#[test]
fn grammar_colours_match_tokens() {
    check("colours", COLOURS);
}
