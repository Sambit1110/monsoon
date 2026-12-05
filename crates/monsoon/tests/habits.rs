mod common;

use monsoon::errors::MonsoonError;
use monsoon::habits::{else_line, find_habit};

const H2: &str = "Monsoon uses words instead of symbols.";
const H3: &str = "To compare, use `is`.";
const H4: &str = "Monsoon changes a value with `=` and `+`.";

fn habit(line: &str) -> Option<MonsoonError> {
    find_habit(line, 7)
}

fn tried(line: usize, message: &str, t: &str) -> Option<MonsoonError> {
    Some(MonsoonError::with_try(line, message, t))
}

#[test]
fn print_with_brackets_is_not_a_habit_any_more() {
    assert_eq!(habit("print(\"hi\")"), None);
    assert_eq!(habit("print \"hi\""), None);
    assert_eq!(habit("print = 5"), None);
}

#[test]
fn habit_try_lines_turn_elif_and_otherwise_into_else() {
    assert_eq!(
        find_habit("elif x > 1:", 3),
        tried(3, H2, "else if x is more than 1")
    );
    assert_eq!(find_habit("elif x == 1", 3), tried(3, H3, "else if x is 1"));
    assert_eq!(
        find_habit("else if x = 1", 3),
        tried(3, H3, "else if x is 1")
    );
    assert_eq!(
        find_habit("else:", 3),
        tried(
            3,
            "Monsoon doesn't need a colon at the end of a line.",
            "else"
        )
    );
    assert_eq!(
        find_habit("otherwise:", 3),
        tried(
            3,
            "Monsoon doesn't need a colon at the end of a line.",
            "else"
        )
    );
}

#[test]
fn comparison_symbols_are_h2() {
    assert_eq!(habit("if x > 5:"), tried(7, H2, "if x is more than 5"));
    assert_eq!(habit("if x <= 5"), tried(7, H2, "if x is at most 5"));
    assert_eq!(habit("if a != b"), tried(7, H2, "if a is not b"));
}

#[test]
fn equals_in_a_check_is_h3() {
    assert_eq!(habit("if score = 5"), tried(7, H3, "if score is 5"));
    assert_eq!(habit("if score == 5:"), tried(7, H3, "if score is 5"));
    assert_eq!(
        habit("repeat until a == b"),
        tried(7, H3, "repeat until a is b")
    );
}

#[test]
fn plus_plus_and_plus_equals_are_h4() {
    assert_eq!(habit("score++"), tried(7, H4, "score = score + 1"));
    assert_eq!(habit("score += 10"), tried(7, H4, "score = score + 10"));
    assert_eq!(habit("lives -= 1"), tried(7, H4, "lives = lives - 1"));
}

#[test]
fn list_zero_is_h5() {
    assert_eq!(
        habit("print colours[0]"),
        tried(7, "Lists start at 1 in Monsoon.", "print item 1 of colours")
    );
}

#[test]
fn a_colon_at_the_end_is_h6() {
    assert_eq!(
        habit("repeat 3 times:"),
        tried(
            7,
            "Monsoon doesn't need a colon at the end of a line.",
            "repeat 3 times"
        )
    );
}

#[test]
fn a_semicolon_is_h7() {
    assert_eq!(
        habit("print 1;"),
        tried(
            7,
            "Monsoon doesn't need `;` at the end of a line.",
            "print 1"
        )
    );
}

#[test]
fn braces_are_h8() {
    assert_eq!(
        habit("if yes {"),
        Some(MonsoonError::new(
            7,
            "Monsoon uses indentation instead of { and }. Indent the lines that belong to a block."
        ))
    );
}

#[test]
fn symbols_inside_text_are_ignored() {
    assert_eq!(habit("print \"a > b; [0]\""), None);
}

#[test]
fn a_normal_assignment_is_not_a_habit() {
    assert_eq!(habit("x = 1"), None);
}

#[test]
fn habits_inside_text_are_ignored() {
    assert_eq!(find_habit(r#"print "a > b; {x} :""#, 1), None);
}

#[test]
fn index_habit_counts_from_one() {
    assert_eq!(
        find_habit("print scores[0]", 4),
        Some(MonsoonError::with_try(
            4,
            "Lists start at 1 in Monsoon.",
            "print item 1 of scores"
        ))
    );
}

#[test]
fn compound_assignment() {
    assert_eq!(
        find_habit("score += 5", 1),
        Some(MonsoonError::with_try(
            1,
            "Monsoon changes a value with `=` and `+`.",
            "score = score + 5"
        ))
    );
    assert_eq!(
        find_habit("lives--", 1),
        Some(MonsoonError::with_try(
            1,
            "Monsoon changes a value with `=` and `+`.",
            "lives = lives - 1"
        ))
    );
}

#[test]
fn elif_try_line_says_else_if() {
    assert_eq!(
        find_habit("elif x > 1:", 3),
        Some(MonsoonError::with_try(
            3,
            "Monsoon uses words instead of symbols.",
            "else if x is more than 1"
        ))
    );
}

#[test]
fn else_line_swaps_the_lead_word() {
    assert_eq!(else_line("otherwise"), ("else", "else".to_string()));
    assert_eq!(
        else_line("elif x is 1  # note"),
        ("else if", "else if x is 1".to_string())
    );
    assert_eq!(else_line("elsif if x"), ("else", "else if x".to_string()));
    assert_eq!(
        else_line("elif \"a # b\""),
        ("else if", "else if \"a # b\"".to_string())
    );
}

#[test]
fn emoji_and_other_edge_cases() {
    assert_eq!(habit("print \"😀 > 1\""), None);
    assert_eq!(habit("print \"open"), None);
    assert_eq!(
        habit("x[0] = 5"),
        tried(7, "Lists start at 1 in Monsoon.", "item 1 of x = 5")
    );
    assert_eq!(habit("if x >= 2"), tried(7, H2, "if x is at least 2"));
    assert_eq!(habit("if x < 2"), tried(7, H2, "if x is less than 2"));
}

#[test]
fn index_with_leading_zeros_counts_as_a_number() {
    assert_eq!(
        find_habit("print scores[007]", 1),
        Some(MonsoonError::with_try(
            1,
            "Lists start at 1 in Monsoon.",
            "print item 8 of scores"
        ))
    );
}
