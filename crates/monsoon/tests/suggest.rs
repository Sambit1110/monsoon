use monsoon::errors::{MonsoonError, format_error};
use monsoon::suggest::closest_word;
use monsoon::tokens::is_keyword;

#[test]
fn format_error_without_try() {
    assert_eq!(
        format_error(&MonsoonError::new(3, "Oops.")),
        "Line 3: Oops."
    );
}
#[test]
fn format_error_with_try() {
    assert_eq!(
        format_error(&MonsoonError::with_try(2, "Oops.", "x = 0")),
        "Line 2: Oops.\nTry: x = 0"
    );
}
#[test]
fn closest_word_allows_two_edits_for_long_words() {
    assert_eq!(closest_word("pirnt", &["print", "ask"]), Some("print"));
    assert_eq!(closest_word("repaet", &["repeat"]), Some("repeat"));
}
#[test]
fn closest_word_allows_one_edit_for_short_words() {
    assert_eq!(closest_word("yse", &["yes"]), None);
    assert_eq!(closest_word("ys", &["yes"]), Some("yes"));
}
#[test]
fn closest_word_keeps_the_first_best() {
    assert_eq!(closest_word("ad", &["add", "and"]), Some("add"));
}
#[test]
fn print_and_else_are_words_show_and_otherwise_are_not() {
    assert!(is_keyword("print") && is_keyword("else") && is_keyword("circle") && is_keyword("red"));
    assert!(!is_keyword("show") && !is_keyword("otherwise"));
}
