mod common;
use common::err_of;
use monsoon::tokenizer::tokenize;
use monsoon::tokens::{Token, TokenKind, TokenKind as K};

const NAMES: &str = "uses letters Monsoon doesn't allow in names. Names use English letters, digits and `_`, like `score` or `player_2`.";
const MIXED: &str =
    "This line mixes tabs and spaces at the start. Indent with only spaces or only tabs.";
const H2: &str = "Monsoon uses words instead of symbols.";

fn kinds(src: &str) -> Vec<TokenKind> {
    tokenize(src).unwrap().iter().map(|t| t.kind).collect()
}

fn values(toks: &[Token]) -> Vec<&str> {
    toks.iter().map(|t| t.value.as_str()).collect()
}

#[test]
fn a_simple_assignment() {
    let toks = tokenize("score = 5\n").unwrap();
    assert_eq!(
        toks.iter().map(|t| t.kind).collect::<Vec<_>>(),
        vec![K::Name, K::Symbol, K::Number, K::Newline, K::Eof]
    );
    assert_eq!(values(&toks[..3]), vec!["score", "=", "5"]);
}

#[test]
fn capitals_are_ignored_in_words_and_names() {
    let t = &tokenize("Print \"Hi\"").unwrap()[0];
    assert_eq!((t.kind, t.value.as_str()), (K::Word, "print"));
    assert_eq!(tokenize("Score").unwrap()[0].value, "score");
}

#[test]
fn indentation_becomes_indent_and_dedent_tokens() {
    assert_eq!(
        kinds("if yes\n    print 1\nprint 2"),
        vec![
            K::Word,
            K::Word,
            K::Newline,
            K::Indent,
            K::Word,
            K::Number,
            K::Newline,
            K::Dedent,
            K::Word,
            K::Number,
            K::Newline,
            K::Eof
        ]
    );
}

#[test]
fn tab_indentation_works_like_spaces() {
    assert_eq!(
        kinds("if yes\n\tprint 1\nprint 2"),
        kinds("if yes\n    print 1\nprint 2")
    );
}

#[test]
fn mixing_tabs_and_spaces_is_t2() {
    assert_eq!(
        err_of(tokenize("if yes\n \tprint 1")),
        (2, MIXED.to_string(), None)
    );
}

#[test]
fn a_line_that_lines_up_with_nothing_is_t3() {
    assert_eq!(
        err_of(tokenize("if yes\n        print 1\n    print 2")),
        (3, "This line doesn't line up with any line above it. Move it so it lines up with the block it belongs to.".to_string(), None)
    );
}

#[test]
fn unfinished_text_is_t1() {
    assert_eq!(
        err_of(tokenize("print \"hi")),
        (
            1,
            "This text has no closing \". Add \" at the end of the text.".to_string(),
            Some("print \"hi\"".to_string())
        )
    );
}

#[test]
fn an_unknown_symbol_is_t4() {
    assert_eq!(
        err_of(tokenize("print 5 @ 2")),
        (1, "Monsoon doesn't use the symbol `@`.".to_string(), None)
    );
}

#[test]
fn curly_quotes_make_text() {
    let t = &tokenize("print “hi”").unwrap()[1];
    assert_eq!((t.kind, t.value.as_str()), (K::Text, "hi"));
}

#[test]
fn notes_and_blank_lines_make_no_tokens() {
    let toks = tokenize("print 1 # a note\n\n# only a note\n").unwrap();
    assert_eq!(values(&toks), vec!["print", "1", "", ""]);
    assert_eq!(
        toks.iter().map(|t| t.kind).collect::<Vec<_>>(),
        vec![K::Word, K::Number, K::Newline, K::Eof]
    );
}

#[test]
fn windows_line_endings_behave_like_plain_ones() {
    assert_eq!(
        tokenize("if yes\r\n    print 1\r\n").unwrap(),
        tokenize("if yes\n    print 1\n").unwrap()
    );
}

#[test]
fn emoji_in_text_and_notes() {
    let toks = tokenize("print \"hello 🌧️ ☔\" # a note 👍").unwrap();
    let texts: Vec<_> = toks.iter().filter(|t| t.kind == K::Text).collect();
    assert_eq!(
        texts,
        vec![&Token {
            kind: K::Text,
            value: "hello 🌧️ ☔".to_string(),
            line: 1
        }]
    );
}

#[test]
fn a_note_can_hold_anything_even_symbols_other_languages_use() {
    for note in [
        "# passes if score > 50",
        "# done;",
        "# step 1:",
        "# check x {",
        "# x == 1",
        "# score += 1",
        "# list[0]",
        "# print(x)",
    ] {
        assert_eq!(
            kinds(&format!("print 1 {note}")),
            vec![K::Word, K::Number, K::Newline, K::Eof],
            "{note}"
        );
    }
}

#[test]
fn a_byte_order_mark_at_the_start_of_the_file_is_ignored() {
    assert_eq!(
        tokenize("\u{feff}print \"hi\"").unwrap(),
        tokenize("print \"hi\"").unwrap()
    );
}

#[test]
fn non_breaking_spaces_pasted_from_a_website_work_like_spaces() {
    assert_eq!(
        tokenize("if yes\n\u{a0}\u{a0}\u{a0}\u{a0}print\u{a0}\"hi\"").unwrap(),
        tokenize("if yes\n    print \"hi\"").unwrap()
    );
}

#[test]
fn a_hidden_character_is_described_not_shown() {
    assert_eq!(
        err_of(tokenize("print\u{200b}1")),
        (1, "This line has a hidden character that Monsoon doesn't use. It often comes from copying code from a website. Delete it, or type the line again.".to_string(), None)
    );
}

#[test]
fn tokenize_reports_habits_on_the_right_line() {
    assert_eq!(
        err_of(tokenize("x = 1\nif x > 5:")),
        (2, H2.to_string(), Some("if x is more than 5".to_string()))
    );
}

#[test]
fn names_use_english_letters_only() {
    for (src, run) in [
        ("café = 5", "café"),
        ("π = 3", "π"),
        ("area² = 4", "area²"),
        ("cafe\u{301} = 1", "cafe\u{301}"),
    ] {
        assert_eq!(
            err_of(tokenize(src)),
            (1, format!("`{run}` {NAMES}"), None),
            "{src}"
        );
    }
}

#[test]
fn english_names_digits_and_underscore_are_fine() {
    assert!(tokenize("player_2 = 1\nScore = 2").is_ok());
}

#[test]
fn text_and_notes_hold_anything() {
    assert!(tokenize("print \"café ☔ 👍🏽\" # π is fine here").is_ok());
}

#[test]
fn habits_run_before_the_names_rule() {
    assert_eq!(
        err_of(tokenize("café++")).1,
        "Monsoon changes a value with `=` and `+`."
    );
}

#[test]
fn bom_crlf_and_nbsp_read_like_plain_text() {
    assert!(tokenize("\u{feff}x\u{a0}= 1\r\nprint x\r\n").is_ok());
}

#[test]
fn a_lone_carriage_return_is_hidden() {
    assert!(
        err_of(tokenize("x = 1\rprint x"))
            .1
            .starts_with("This line has a hidden character")
    );
}

#[test]
fn eof_line_is_the_last_line_number() {
    let toks = tokenize("print 1\n").unwrap();
    assert_eq!(
        (toks.last().unwrap().kind, toks.last().unwrap().line),
        (K::Eof, 2)
    );
}
