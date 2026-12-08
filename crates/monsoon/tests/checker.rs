mod common;
use common::err_of;
use monsoon::ast::{ExprKind, StmtKind};
use monsoon::compile::check_source;
use monsoon::suggest::closest_word;
use monsoon::tokens::KEYWORDS;

fn e(source: &str) -> (usize, String, Option<String>) {
    err_of(check_source(source))
}

fn t(line: usize, message: &str, try_instead: Option<&str>) -> (usize, String, Option<String>) {
    (line, message.to_string(), try_instead.map(String::from))
}

#[test]
fn words_from_other_languages_point_to_print() {
    for w in ["show", "echo", "puts", "display"] {
        assert_eq!(
            e(&format!("{w} \"hi\"")),
            t(
                1,
                &format!("`{w}` isn't a Monsoon word. Did you mean `print`?"),
                Some("print \"hi\"")
            )
        );
    }
    // `say` is a Monsoon word now, for games.
    assert_eq!(
        e("say \"hi\""),
        t(1, "`say` works in games. In a text program, use `print`.", None)
    );
}

#[test]
fn prnt_is_close_to_print() {
    assert_eq!(
        e("prnt \"hi\""),
        t(
            1,
            "`prnt` isn't a Monsoon word. Did you mean `print`?",
            Some("print \"hi\"")
        )
    );
}

#[test]
fn a_word_called_show_can_still_be_made_and_used() {
    assert!(check_source("to show\n    print 1\nshow").is_ok());
}

#[test]
fn closest_word_finds_a_near_word() {
    assert_eq!(closest_word("prnt", KEYWORDS), Some("print"));
    assert_eq!(closest_word("repaet", KEYWORDS), Some("repeat"));
}

#[test]
fn closest_word_gives_up_on_far_words() {
    assert_eq!(closest_word("zzzzz", KEYWORDS), None);
}

#[test]
fn c1_with_a_suggestion() {
    assert_eq!(
        e("pirnt \"hi\""),
        t(
            1,
            "`pirnt` isn't a Monsoon word. Did you mean `print`?",
            Some("print \"hi\"")
        )
    );
}

#[test]
fn suggestions_only_offer_words_that_fit_where_the_mistake_is() {
    assert_eq!(
        e("prnt \"hi\""),
        t(
            1,
            "`prnt` isn't a Monsoon word. Did you mean `print`?",
            Some("print \"hi\"")
        )
    );
    assert_eq!(
        e("print colr"),
        t(
            1,
            "`colr` isn't a Monsoon word or a name you've made yet.",
            None
        )
    );
    assert_eq!(
        e("colour = \"red\"\nprint colr"),
        t(
            2,
            "`colr` isn't a Monsoon word. Did you mean `colour`?",
            Some("print colour")
        )
    );
    assert_eq!(
        e("x = rondom"),
        t(
            1,
            "`rondom` isn't a Monsoon word. Did you mean `random`?",
            Some("x = random")
        )
    );
}

#[test]
fn c1_without_a_suggestion() {
    assert_eq!(
        e("blorp"),
        t(
            1,
            "`blorp` isn't a Monsoon word or a name you've made yet.",
            None
        )
    );
}

#[test]
fn c2_a_name_used_before_it_has_a_value() {
    assert_eq!(
        e("print score\nscore = 1"),
        t(
            1,
            "`score` doesn't have a value yet. Give it one first, like `score = 0`.",
            Some("score = 0")
        )
    );
}

#[test]
fn a_name_on_its_own_line_is_not_a_word_you_can_run() {
    let expected = t(
        2,
        "`score` is a name, not a word you can run. To see what's in it, use `print`.",
        Some("print score"),
    );
    assert_eq!(e("score = 5\nscore"), expected);
    assert_eq!(e("score = 5\nscore 6"), expected);
}

#[test]
fn c3_wrong_number_of_inputs() {
    assert_eq!(
        e("to plus with a, b\n    give back a + b\nprint plus with 1"),
        t(3, "`plus` needs 2 inputs (a, b), but got 1.", None)
    );
    assert_eq!(
        e("to twice with n\n    give back n * 2\nprint twice with 1, 2"),
        t(3, "`twice` needs 1 input (n), but got 2.", None)
    );
}

#[test]
fn c4_give_back_outside_a_word() {
    assert_eq!(
        e("give back 1"),
        t(1, "`give back` only works inside a `to` block.", None)
    );
}

#[test]
fn c5_the_same_word_twice() {
    assert_eq!(
        e("to greet\n    print 1\nto greet\n    print 2"),
        t(
            3,
            "You already made a word called `greet` on line 1. Give this one a different name.",
            None
        )
    );
}

#[test]
fn c6_a_word_used_as_a_value_name() {
    assert_eq!(
        e("to greet\n    print 1\ngreet = 3"),
        t(
            3,
            "`greet` is a word you made with `to`, so it can't also hold a value.",
            None
        )
    );
}

#[test]
fn words_can_be_used_before_their_to_line() {
    assert!(check_source("greet\nto greet\n    print 1").is_ok());
}

#[test]
fn inside_a_word_top_level_names_made_later_are_fine() {
    assert!(check_source("to f\n    print score\nscore = 1\nf").is_ok());
}

#[test]
fn a_bare_word_name_becomes_a_call() {
    let c = check_source("to roll\n    give back 4\nx = roll").unwrap();
    match &c.body[1].kind {
        StmtKind::Assign { name, value } => {
            assert_eq!(name, "x");
            assert_eq!(
                value.kind,
                ExprKind::CallExpr {
                    name: "roll".into(),
                    args: vec![]
                }
            );
        }
        other => panic!("expected Assign, got {other:?}"),
    }
    assert_eq!(c.words.len(), 1);
    assert_eq!(c.words[0].0, "roll");
    assert_eq!(c.words[0].1.params, Vec::<String>::new());
    assert_eq!(c.words[0].1.line, 1);
    assert!(c.globals.contains(&"x".to_string()));
}

#[test]
fn a_word_given_inputs_without_with() {
    assert_eq!(
        e("to greet with name\n    print name\ngreet \"Asha\""),
        t(
            3,
            "To give `greet` its inputs, use `with`.",
            Some("greet with \"Asha\"")
        )
    );
}

#[test]
fn names_inside_words_stay_inside() {
    let e = err_of(check_source(
        "to setup\n    secret = 1\nsetup\nprint secret",
    ));
    assert_eq!(e.0, 4);
}

#[test]
fn words_and_globals_are_listed_in_order() {
    let c =
        check_source("b = 1\na = 2\nto hi with name\n    print name\nto bye\n    print 1").unwrap();
    assert_eq!(c.globals, vec!["b", "a"]);
    assert_eq!(
        c.words.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        vec!["hi", "bye"]
    );
}
