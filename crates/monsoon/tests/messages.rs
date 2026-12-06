//! Every message in the error catalogue, pinned in full: (line, message, try).
//! Test names start with the catalogue code (t3_, p7_, r14_ ...) or the difference (d2_ ...).

mod common;

use common::run_src;
use monsoon::compile::compile;
use monsoon::errors::{LIST_TOO_BIG, MonsoonError, OUR_BUG, RUNAWAY, TEXT_TOO_LONG, TOO_BIG};
use monsoon::ops::{MAX_LIST_ITEMS, MAX_TEXT_BYTES};
use monsoon::value::Value;
use monsoon::vm::RunResult;

type Got = (usize, String, Option<String>);

fn want(line: usize, message: &str, try_instead: Option<&str>) -> Got {
    (line, message.to_string(), try_instead.map(str::to_string))
}

/// What compiling the source says is wrong with it.
fn compile_says(src: &str) -> Got {
    match compile(src) {
        Ok(_) => panic!("expected a compile error for:\n{src}"),
        Err(e) => (e.line, e.message, e.try_instead),
    }
}

/// What running the source says is wrong with it (it must compile).
fn run_says(src: &str) -> Got {
    run_says_with(src, &[])
}

fn run_says_with(src: &str, answers: &[&str]) -> Got {
    if let Err(e) = compile(src) {
        panic!("expected the source to compile, got {e:?}:\n{src}");
    }
    match run_src(src, answers).1 {
        RunResult::Error(e) => (e.line, e.message, e.try_instead),
        other => panic!("expected a runtime error, got {other:?} for:\n{src}"),
    }
}

// ---- tokenizer ----

#[test]
fn t1_text_with_no_closing_quote() {
    assert_eq!(
        compile_says("print \"hi"),
        want(
            1,
            "This text has no closing \". Add \" at the end of the text.",
            Some("print \"hi\"")
        )
    );
}

#[test]
fn t2_tabs_and_spaces_mixed() {
    assert_eq!(
        compile_says("if yes\n \tprint 1"),
        want(
            2,
            "This line mixes tabs and spaces at the start. Indent with only spaces or only tabs.",
            None
        )
    );
}

#[test]
fn t3_indent_that_matches_no_block() {
    assert_eq!(
        compile_says("if yes\n        print 1\n    print 2"),
        want(
            3,
            "This line doesn't line up with any line above it. Move it so it lines up with the block it belongs to.",
            None
        )
    );
}

#[test]
fn t4_a_symbol_monsoon_does_not_use() {
    assert_eq!(
        compile_says("x = 5 @ 3"),
        want(1, "Monsoon doesn't use the symbol `@`.", None)
    );
}

#[test]
fn t4_a_hidden_character() {
    assert_eq!(
        compile_says("print 1\u{200b}"),
        want(
            1,
            "This line has a hidden character that Monsoon doesn't use. It often comes from copying code from a website. Delete it, or type the line again.",
            None
        )
    );
}

#[test]
fn d1_names_use_english_letters_only() {
    assert_eq!(
        compile_says("café = 1"),
        want(
            1,
            "`café` uses letters Monsoon doesn't allow in names. Names use English letters, digits and `_`, like `score` or `player_2`.",
            None
        )
    );
}

// ---- habits (H1 was removed: `show` is no longer a Monsoon word) ----

#[test]
fn h2_symbols_instead_of_words() {
    let msg = "Monsoon uses words instead of symbols.";
    assert_eq!(
        compile_says("if x > 5\n    print 1"),
        want(1, msg, Some("if x is more than 5"))
    );
    assert_eq!(
        compile_says("if x <= 5\n    print 1"),
        want(1, msg, Some("if x is at most 5"))
    );
    assert_eq!(
        compile_says("if x != 5:\n    print 1"),
        want(1, msg, Some("if x is not 5"))
    );
}

#[test]
fn h3_equals_to_compare() {
    assert_eq!(
        compile_says("if x == 5\n    print 1"),
        want(1, "To compare, use `is`.", Some("if x is 5"))
    );
    assert_eq!(
        compile_says("if x = 5:\n    print 1"),
        want(1, "To compare, use `is`.", Some("if x is 5"))
    );
}

#[test]
fn h4_changing_a_value_the_c_way() {
    let msg = "Monsoon changes a value with `=` and `+`.";
    assert_eq!(compile_says("x += 3"), want(1, msg, Some("x = x + 3")));
    assert_eq!(compile_says("x++"), want(1, msg, Some("x = x + 1")));
    assert_eq!(compile_says("x -= 2"), want(1, msg, Some("x = x - 2")));
    assert_eq!(compile_says("x--"), want(1, msg, Some("x = x - 1")));
}

#[test]
fn h5_lists_start_at_one() {
    assert_eq!(
        compile_says("print xs[0]"),
        want(
            1,
            "Lists start at 1 in Monsoon.",
            Some("print item 1 of xs")
        )
    );
}

#[test]
fn h6_colon_at_the_end_of_a_line() {
    assert_eq!(
        compile_says("repeat 3 times:\n    print 1"),
        want(
            1,
            "Monsoon doesn't need a colon at the end of a line.",
            Some("repeat 3 times")
        )
    );
}

#[test]
fn h7_semicolon_at_the_end_of_a_line() {
    assert_eq!(
        compile_says("print 1;"),
        want(
            1,
            "Monsoon doesn't need `;` at the end of a line.",
            Some("print 1")
        )
    );
}

#[test]
fn h8_braces_instead_of_indentation() {
    assert_eq!(
        compile_says("if yes {\n    print 1\n}"),
        want(
            1,
            "Monsoon uses indentation instead of { and }. Indent the lines that belong to a block.",
            None
        )
    );
}

// ---- parser ----

#[test]
fn p1_if_without_a_check() {
    assert_eq!(
        compile_says("if\n    print 1"),
        want(
            1,
            "You started an `if` but didn't say what to check.",
            Some("if age is more than 18")
        )
    );
}

#[test]
fn p1b_repeat_until_without_a_check() {
    assert_eq!(
        compile_says("repeat until\n    print 1"),
        want(
            1,
            "You started a `repeat until` but didn't say what to wait for.",
            Some("repeat until guess is secret")
        )
    );
}

#[test]
fn p2_block_lines_not_indented() {
    assert_eq!(
        compile_says("if yes\nprint 1"),
        want(
            1,
            "The lines that belong to this `if` need to be indented under it.",
            Some("    print \"Hello\"")
        )
    );
}

#[test]
fn p3_indented_line_without_a_block_above() {
    assert_eq!(
        compile_says("print 1\n    print 2"),
        want(
            2,
            "This line is indented, but the line above doesn't start a block. Remove the spaces at the start.",
            None
        )
    );
}

#[test]
fn p4_else_without_an_if() {
    assert_eq!(
        compile_says("else\n    print 1"),
        want(
            1,
            "`else` needs an `if` just above it, at the same indentation.",
            None
        )
    );
}

#[test]
fn p5_repeat_without_a_count() {
    assert_eq!(
        compile_says("repeat\n    print 1"),
        want(
            1,
            "`repeat` needs to know how many times or until when.",
            Some("repeat 3 times")
        )
    );
}

#[test]
fn p6_for_each_without_a_name_and_range() {
    assert_eq!(
        compile_says("for each\n    print 1"),
        want(
            1,
            "`for each` needs a name and what to go through.",
            Some("for each n from 1 to 10")
        )
    );
}

#[test]
fn p7_assignment_without_a_value() {
    assert_eq!(
        compile_says("score ="),
        want(1, "`score =` needs a value after the =.", Some("score = 0"))
    );
}

#[test]
fn p8_a_monsoon_word_used_as_a_name() {
    assert_eq!(
        compile_says("item = 5"),
        want(
            1,
            "`item` is a Monsoon word, so it can't be used as a name. Try another name, like `my_item`.",
            None
        )
    );
}

#[test]
fn p9_not_understood() {
    assert_eq!(
        compile_says("print )"),
        want(1, "I didn't understand `)` here.", None)
    );
    assert_eq!(
        compile_says("print \"hi\" \"there\""),
        want(1, "I didn't understand `\"there\"` here.", None)
    );
}

#[test]
fn p9_a_line_that_stops_too_early() {
    assert_eq!(
        compile_says("print 1 +"),
        want(
            1,
            "This line stopped too early. Something is missing after `+`.",
            None
        )
    );
}

#[test]
fn p10_a_game_word_now_parses() {
    assert!(monsoon::parser::parse("forever\n    print 1").is_ok());
}

#[test]
fn p11_a_word_made_inside_a_block() {
    assert_eq!(
        compile_says("if yes\n    to w\n        print 1"),
        want(
            2,
            "Make new words with `to` at the start of a line, not inside another block.",
            None
        )
    );
}

// ---- checker ----

#[test]
fn c1_not_a_monsoon_word_with_a_suggestion() {
    assert_eq!(
        compile_says("pritn \"hi\""),
        want(
            1,
            "`pritn` isn't a Monsoon word. Did you mean `print`?",
            Some("print \"hi\"")
        )
    );
}

#[test]
fn c1_not_a_monsoon_word_and_no_suggestion() {
    assert_eq!(
        compile_says("zzzzzzzz"),
        want(
            1,
            "`zzzzzzzz` isn't a Monsoon word or a name you've made yet.",
            None
        )
    );
}

#[test]
fn c2_a_name_with_no_value_yet() {
    assert_eq!(
        compile_says("print y\ny = 1"),
        want(
            1,
            "`y` doesn't have a value yet. Give it one first, like `y = 0`.",
            Some("y = 0")
        )
    );
}

#[test]
fn c3_wrong_number_of_inputs() {
    assert_eq!(
        compile_says("to w with a, b\n    print a\nw with 1"),
        want(3, "`w` needs 2 inputs (a, b), but got 1.", None)
    );
    assert_eq!(
        compile_says("to w with a\n    print a\nw with 1, 2"),
        want(3, "`w` needs 1 input (a), but got 2.", None)
    );
}

#[test]
fn c3_a_word_that_takes_no_inputs() {
    assert_eq!(
        compile_says("to w\n    print 1\nw with 5"),
        want(3, "`w` doesn't need any inputs, but got 1.", None)
    );
}

#[test]
fn c3_a_word_called_without_with() {
    assert_eq!(
        compile_says("to w with a\n    print a\nw 5"),
        want(3, "To give `w` its inputs, use `with`.", Some("w with 5"))
    );
}

#[test]
fn c4_give_back_outside_a_word() {
    assert_eq!(
        compile_says("give back 1"),
        want(1, "`give back` only works inside a `to` block.", None)
    );
}

#[test]
fn c5_two_words_with_one_name() {
    assert_eq!(
        compile_says("to w\n    print 1\nto w\n    print 2"),
        want(
            3,
            "You already made a word called `w` on line 1. Give this one a different name.",
            None
        )
    );
}

#[test]
fn c6_a_word_that_also_holds_a_value() {
    assert_eq!(
        compile_says("to w\n    print 1\nw = 5"),
        want(
            3,
            "`w` is a word you made with `to`, so it can't also hold a value.",
            None
        )
    );
}

#[test]
fn c6_a_name_used_like_a_word() {
    assert_eq!(
        compile_says("x = 1\nx"),
        want(
            2,
            "`x` is a name, not a word you can run. To see what's in it, use `print`.",
            Some("print x")
        )
    );
}

// ---- runtime ----

#[test]
fn c2_a_name_with_no_value_yet_at_run_time() {
    // `y` is set in one branch, so the checker lets it through but the run can't.
    assert_eq!(
        run_says("if no\n    y = 1\nprint y"),
        want(
            3,
            "`y` doesn't have a value yet. Give it one first, like `y = 0`.",
            Some("y = 0")
        )
    );
}

#[test]
fn r1_divide_by_zero() {
    assert_eq!(
        run_says("print 1 / 0"),
        want(1, "You can't divide by zero.", None)
    );
}

#[test]
fn r2_no_such_item() {
    assert_eq!(
        run_says("xs = list 1, 2\nprint item 3 of xs"),
        want(2, "`xs` has 2 items, so there is no item 3.", None)
    );
    assert_eq!(
        run_says("xs = list 1\nprint item 2 of xs"),
        want(2, "`xs` has 1 item, so there is no item 2.", None)
    );
}

#[test]
fn r2_an_unnamed_list_is_called_this_list() {
    assert_eq!(
        run_says("print item 2 of list 1"),
        want(1, "This list has 1 item, so there is no item 2.", None)
    );
}

#[test]
fn r3_a_check_that_is_not_yes_or_no() {
    assert_eq!(
        run_says("if 5\n    print 1"),
        want(
            1,
            "`if` needs a check that is yes or no, like `score is 5`.",
            None
        )
    );
    assert_eq!(
        run_says("x = 0\nrepeat until x\n    x = 1"),
        want(
            2,
            "`repeat until` needs a check that is yes or no, like `score is 5`.",
            None
        )
    );
}

#[test]
fn r4_arithmetic_on_text() {
    assert_eq!(
        run_says("print \"a\" - 1"),
        want(1, "`-` only works with numbers.", None)
    );
    assert_eq!(
        run_says("print 2 + yes"),
        want(1, "`+` only works with numbers.", None)
    );
    assert_eq!(
        run_says("print \"a\" * 2"),
        want(1, "`*` only works with numbers.", None)
    );
    assert_eq!(
        run_says("print \"a\" / 2"),
        want(1, "`/` only works with numbers.", None)
    );
    assert_eq!(
        run_says("print round \"a\""),
        want(1, "`round` only works with numbers.", None)
    );
}

#[test]
fn r5_comparing_text_by_size() {
    assert_eq!(
        run_says("print \"a\" is more than 1"),
        want(1, "`is more than` only works with numbers.", None)
    );
    assert_eq!(
        run_says("print 1 is at most \"a\""),
        want(1, "`is at most` only works with numbers.", None)
    );
}

#[test]
fn r6_repeat_needs_a_whole_number() {
    assert_eq!(
        run_says("repeat 2.5 times\n    print 1"),
        want(
            1,
            "`repeat` needs a whole number of times, like `repeat 3 times`.",
            None
        )
    );
}

#[test]
fn r8_a_word_that_uses_itself_forever() {
    assert_eq!(run_says("to w\n    w\nw"), want(2, RUNAWAY, None));
    assert_eq!(
        RUNAWAY,
        "Your program keeps using a word inside itself and never stops. Make sure it stops at some point."
    );
}

#[test]
fn r9_our_own_bug_message() {
    assert_eq!(
        OUR_BUG,
        "Something went wrong inside Monsoon here. This is a bug in Monsoon, not in your code."
    );
    assert_eq!(
        MonsoonError::new(1, OUR_BUG).message,
        "Something went wrong inside Monsoon here. This is a bug in Monsoon, not in your code."
    );
}

#[test]
fn r10_random_needs_whole_numbers() {
    assert_eq!(
        run_says("print random 1.5 to 3"),
        want(
            1,
            "`random` needs two whole numbers, like `random 1 to 10`.",
            None
        )
    );
}

#[test]
fn r11_removing_something_that_is_not_there() {
    assert_eq!(
        run_says("xs = list 1, 2\nremove 5 from xs"),
        want(
            2,
            "`xs` doesn't have 5 in it, so it can't be removed.",
            None
        )
    );
    assert_eq!(
        run_says("xs = list 1\nremove \"a\" from xs"),
        want(
            2,
            "`xs` doesn't have \"a\" in it, so it can't be removed.",
            None
        )
    );
}

#[test]
fn r12_plus_cannot_join_a_list() {
    assert_eq!(
        run_says("xs = list 1\nprint xs + 1"),
        want(
            2,
            "`+` can't join a list. To put something in a list, use `add`.",
            None
        )
    );
}

#[test]
fn r13_an_operation_that_needs_a_list() {
    assert_eq!(
        run_says("x = 5\nadd 1 to x"),
        want(2, "`add … to` needs a list, but `x` isn't one.", None)
    );
    assert_eq!(
        run_says("x = 5\nremove 1 from x"),
        want(2, "`remove … from` needs a list, but `x` isn't one.", None)
    );
    assert_eq!(
        run_says("x = 5\nprint item 1 of x"),
        want(2, "`item … of` needs a list, but `x` isn't one.", None)
    );
    assert_eq!(
        run_says("x = 5\nfor each n in x\n    print n"),
        want(2, "`for each … in` needs a list, but `x` isn't one.", None)
    );
    assert_eq!(
        run_says("x = 5\nprint random item of x"),
        want(2, "`random item of` needs a list, but `x` isn't one.", None)
    );
    assert_eq!(
        run_says("print length of 5"),
        want(1, "`length of` only works with text and lists.", None)
    );
    assert_eq!(
        run_says("print 5 contains 1"),
        want(1, "`contains` only works with text and lists.", None)
    );
}

#[test]
fn r14_wait_needs_a_number() {
    assert_eq!(
        run_says("wait \"a\" seconds"),
        want(
            1,
            "`wait` needs a number of seconds, like `wait 1 second`.",
            None
        )
    );
    assert_eq!(
        run_says("wait 0 - 1 seconds"),
        want(
            1,
            "`wait` needs a number of seconds, like `wait 1 second`.",
            None
        )
    );
}

#[test]
fn r15_a_word_that_gives_nothing_back_used_as_a_value() {
    assert_eq!(
        run_says("to w\n    print 1\nx = w\nprint x"),
        want(
            3,
            "`w` doesn't give back a value, so it can't be used here.",
            None
        )
    );
}

#[test]
fn r16_for_each_from_needs_whole_numbers() {
    assert_eq!(
        run_says("for each n from 1.5 to 3\n    print n"),
        want(
            1,
            "`for each … from` needs whole numbers, like `for each n from 1 to 10`.",
            None
        )
    );
}

// ---- the differences D2-D11 ----

#[test]
fn d2_a_list_cannot_go_inside_itself() {
    let msg = "A list can't be put inside itself.";
    assert_eq!(run_says("xs = list 1\nadd xs to xs"), want(2, msg, None));
    // Indirectly: `ys` holds `xs`, then `xs` is added to `ys`.
    assert_eq!(
        run_says("xs = list 1\nys = list xs\nadd ys to xs"),
        want(3, msg, None)
    );
}

#[test]
fn d3_a_number_too_big_for_a_float() {
    let src = format!("x = {}", "9".repeat(400));
    assert_eq!(compile_says(&src), want(1, TOO_BIG, None));
    assert_eq!(TOO_BIG, "This number got too big for Monsoon to work with.");
}

#[test]
fn d4_too_many_brackets_on_one_line() {
    let src = format!("x = {}1{}", "(".repeat(101), ")".repeat(101));
    assert_eq!(
        compile_says(&src),
        want(
            1,
            "This line has too many brackets inside each other. Split it into smaller steps.",
            None
        )
    );
}

#[test]
fn d5_too_many_blocks_inside_each_other() {
    let mut src = String::new();
    for depth in 0..101 {
        src.push_str(&"    ".repeat(depth));
        src.push_str("if yes\n");
    }
    src.push_str(&"    ".repeat(101));
    src.push_str("print 1\n");
    let (line, message, try_instead) = compile_says(&src);
    assert_eq!(
        (message.as_str(), try_instead),
        (
            "This program has too many blocks inside each other. Move some of the inner lines into a `to` block.",
            None
        )
    );
    assert!(
        line >= 100,
        "the error is reported near the deep block, got line {line}"
    );
}

#[test]
fn d9_runaway_recursion_stops_at_ten_thousand_frames() {
    // 9,990 nested calls fit; the runaway one does not. Both end without a panic.
    let finite = "to count_down with k\n    if k is 0\n        give back 0\n    give back 1 + count_down with k - 1\nprint count_down with 5000";
    let (shown, result) = run_src(finite, &[]);
    assert_eq!(shown, vec!["5000".to_string()]);
    assert_eq!(result, RunResult::Finished);
    assert_eq!(run_says("to w\n    w\nw"), want(2, RUNAWAY, None));
}

#[test]
fn d11_an_expression_nested_too_deeply_without_brackets() {
    let msg = "This line is too long and complicated for Monsoon. Split it into smaller steps.";
    let plus = vec!["1"; 300].join(" + ");
    assert_eq!(compile_says(&format!("x = {plus}")), want(1, msg, None));
    let nots = format!("x = {}yes", "not ".repeat(300));
    assert_eq!(compile_says(&nots), want(1, msg, None));
}

// D13: text and lists have a size limit, with a plain message instead of a crash.
// The text test builds one text exactly at the cap (512 MB, once) and joins one more
// letter; the size is checked before anything is copied. A real 2^25-item list would
// need gigabytes, so the list test checks the boundary rule and a real add just under it.
#[test]
fn d13_text_that_would_pass_the_cap_is_refused_before_it_is_built() {
    assert_eq!(
        TEXT_TOO_LONG,
        "This text got too long for Monsoon to work with."
    );
    let big = Value::Text("a".repeat(MAX_TEXT_BYTES).into());
    let e = monsoon::ops::add(&big, &Value::Text("b".into()), 7).unwrap_err();
    assert_eq!(
        (e.line, e.message, e.try_instead),
        want(7, TEXT_TOO_LONG, None)
    );
    let e = monsoon::ops::add(&Value::Number(1.0), &big, 3).unwrap_err();
    assert_eq!(e.message, TEXT_TOO_LONG);
    // Exactly at the cap is still fine, and the length check cannot overflow.
    assert!(!monsoon::ops::too_long(MAX_TEXT_BYTES - 1, 1));
    assert!(monsoon::ops::too_long(MAX_TEXT_BYTES, 1));
    assert!(monsoon::ops::too_long(usize::MAX, 2));
}

#[test]
fn d13_a_list_at_the_cap_refuses_one_more_item() {
    assert_eq!(
        LIST_TOO_BIG,
        "This list got too big for Monsoon to work with."
    );
    assert!(!monsoon::ops::list_is_full(MAX_LIST_ITEMS - 1));
    assert!(monsoon::ops::list_is_full(MAX_LIST_ITEMS));
    assert!(monsoon::ops::list_is_full(usize::MAX));
    let list = Value::List(monsoon::value::List::new(vec![Value::Number(1.0)]));
    monsoon::ops::list_add(&Value::Number(2.0), &list, 4, Some("l")).unwrap();
}

// D13 (showing a list): a list that holds the same list many times can show as far more
// text than fits. The shown size is worked out first (each distinct list once), so the
// program ends with the too-long message at once instead of building the text.
const DOUBLING: &str = "x = list 1\nrepeat 35 times\n    x = list x, x\n";

#[test]
fn d13_printing_a_huge_shared_list_is_refused_before_it_is_built() {
    let src = format!("{DOUBLING}print x\n");
    let (shown, result) = run_src(&src, &[]);
    assert!(shown.is_empty());
    assert_eq!(
        result,
        RunResult::Error(MonsoonError::new(4, TEXT_TOO_LONG))
    );
}

#[test]
fn d13_asking_with_a_huge_shared_list_is_refused_before_it_is_built() {
    let src = format!("{DOUBLING}answer = ask x\nprint answer\n");
    let (_, result) = run_src(&src, &["hi"]);
    assert_eq!(
        result,
        RunResult::Error(MonsoonError::new(4, TEXT_TOO_LONG))
    );
}

#[test]
fn d13_text_contains_a_huge_shared_list_is_refused_before_it_is_built() {
    let src = format!("{DOUBLING}if \"abc\" contains x\n    print \"yes\"\n");
    let (shown, result) = run_src(&src, &[]);
    assert!(shown.is_empty());
    assert_eq!(
        result,
        RunResult::Error(MonsoonError::new(4, TEXT_TOO_LONG))
    );
}

#[test]
fn d13_a_shared_list_that_still_fits_prints_in_full() {
    let (shown, result) = run_src(
        "x = list 1\nrepeat 3 times\n    x = list x, x\nprint x\n",
        &[],
    );
    assert_eq!(result, RunResult::Finished);
    assert_eq!(shown, ["1, 1, 1, 1, 1, 1, 1, 1"]);
}

// ---- games: parse-time messages ----

#[test]
fn g1_an_unknown_colour() {
    assert_eq!(
        compile_says("ball = circle redd"),
        want(
            1,
            "`redd` isn't a colour Monsoon knows. Colours: red, orange, yellow, green, blue, purple, pink, brown, black, white, grey.",
            None
        )
    );
}

#[test]
fn g2_key_names() {
    assert_eq!(
        compile_says("when jump key\n    print 1"),
        want(
            1,
            "Keys for `when` are left, right, up, down, space, or one letter, like `when a key`.",
            None
        )
    );
}

#[test]
fn g3_when_shape() {
    assert_eq!(
        compile_says("when ball does stuff\n    print 1"),
        want(
            1,
            "A `when` line looks like `when left key`, `when ball touches edge`, `when ball touches player` or `when ball is clicked`.",
            None
        )
    );
}

#[test]
fn g4_every_needs_a_plain_number() {
    assert_eq!(
        compile_says("every n seconds\n    print 1"),
        want(
            1,
            "`every` needs a plain number of seconds, like `every 2 seconds`.",
            None
        )
    );
}

#[test]
fn g5_every_needs_a_positive_number() {
    for src in [
        "every 0 seconds\n    print 1",
        "every -2 seconds\n    print 1",
    ] {
        assert_eq!(
            compile_says(src),
            want(1, "`every` needs a number of seconds more than 0.", None)
        );
    }
}

#[test]
fn g6_hide_is_not_yet() {
    assert_eq!(
        compile_says("ball = circle\nhide ball"),
        want(
            2,
            "`hide` isn't part of Monsoon games yet. To take a shape off the screen, use `remove` with its name, like `remove ball`.",
            None
        )
    );
}

#[test]
fn g7_events_cannot_be_nested() {
    assert_eq!(
        compile_says("if yes\n    forever\n        print 1"),
        want(
            2,
            "A `when`, `every` or `forever` block must start at the left edge, not inside another block.",
            None
        )
    );
}

#[test]
fn g8_event_subjects_must_be_set_at_the_top() {
    assert_eq!(
        compile_says("when ball touches edge\n    print 1"),
        want(
            1,
            "`ball` needs to be set outside any block before a `when` block can use it, like `ball = circle red`.",
            None
        )
    );
}

#[test]
fn g9_ask_does_not_work_in_games() {
    assert_eq!(
        compile_says("ball = circle\nname = ask \"Name?\""),
        want(2, "`ask` works in text programs, not in games.", None)
    );
}

// ---- pictures and sound: compile-time messages ----

#[test]
fn ps1_unknown_builtin_picture() {
    assert_eq!(
        compile_says("hero = picture knigt"),
        want(1, "Monsoon has no built-in picture called `knigt`. Did you mean `knight`?", None)
    );
    assert_eq!(
        compile_says("hero = picture zebra"),
        want(
            1,
            "Monsoon has no built-in picture called `zebra`. To use your own picture, write its file name in quotes, like `picture \"zebra.png\"`.",
            None
        )
    );
}

#[test]
fn ps2_unknown_builtin_sound() {
    assert_eq!(
        compile_says("b = circle red\nplay sound con"),
        want(2, "Monsoon has no built-in sound called `con`. Did you mean `coin`?", None)
    );
    assert_eq!(
        compile_says("b = circle red\nplay sound zebra"),
        want(
            2,
            "Monsoon has no built-in sound called `zebra`. To use your own sound, write its file name in quotes, like `play sound \"zebra.wav\"`.",
            None
        )
    );
}

#[test]
fn ps3_music_and_file_types() {
    assert_eq!(
        compile_says("b = circle red\nplay music forest"),
        want(2, "Monsoon doesn't have built-in music yet. Use your own music file, like `play music \"song.ogg\"`.", None)
    );
    assert_eq!(
        compile_says("hero = picture \"hero.jpg\""),
        want(1, "Monsoon can only use PNG pictures. Save hero.jpg as a .png file and use that.", None)
    );
    assert_eq!(
        compile_says("b = circle red\nplay sound \"jump.mp3\""),
        want(2, "Monsoon can only play WAV and OGG sounds. Save jump.mp3 as a .wav or .ogg file and use that.", None)
    );
}

#[test]
fn ps4_picture_and_play_shapes() {
    assert_eq!(
        compile_says("hero = picture"),
        want(1, "`picture` needs a picture name or a file name in quotes, like `picture knight` or `picture \"hero.png\"`.", None)
    );
    assert_eq!(
        compile_says("hero = picture knight red"),
        want(1, "A picture keeps its own colours, so it can't be `red`. For a coloured shape, use `circle red` or `square red`.", None)
    );
    assert_eq!(
        compile_says("play coin"),
        want(1, "A `play` line looks like `play sound coin` or `play music \"song.ogg\"`.", None)
    );
}

#[test]
fn ps5_play_needs_a_game() {
    assert_eq!(
        compile_says("print 1\nplay sound coin"),
        want(2, "`play` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.", None)
    );
    assert_eq!(
        compile_says("print 1\nstop music"),
        want(2, "`stop music` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.", None)
    );
}
