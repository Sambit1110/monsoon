mod common;
use common::err_of;
use monsoon::ops::*;
use monsoon::value::{List, Value};

fn n(x: f64) -> Value {
    Value::Number(x)
}
fn t(s: &str) -> Value {
    Value::Text(s.into())
}
fn list(items: Vec<Value>) -> Value {
    Value::List(List::new(items))
}
fn msg<T>(r: Result<T, monsoon::errors::MonsoonError>) -> String {
    err_of(r).1
}
fn as_num(v: Value) -> f64 {
    match v {
        Value::Number(x) => x,
        other => panic!("not a number: {other:?}"),
    }
}
fn as_text(v: Value) -> String {
    match v {
        Value::Text(s) => s.to_string(),
        other => panic!("not text: {other:?}"),
    }
}
fn len_of(v: &Value) -> usize {
    match v {
        Value::List(l) => l.items().len(),
        _ => panic!("not a list"),
    }
}

#[test]
fn plus_adds_numbers_and_joins_text() {
    assert_eq!(as_text(add(&t("Score: "), &n(5.0), 1).unwrap()), "Score: 5");
    assert_eq!(as_num(add(&n(2.0), &n(3.0), 1).unwrap()), 5.0);
}
#[test]
fn dividing_by_zero_is_r1() {
    assert_eq!(
        err_of(div(&n(1.0), &n(0.0), 3)),
        (3, "You can't divide by zero.".into(), None)
    );
}
#[test]
fn maths_on_text_is_r4() {
    assert_eq!(
        err_of(sub(&t("a"), &n(1.0), 2)),
        (2, "`-` only works with numbers.".into(), None)
    );
    assert_eq!(
        msg(mul(&t("a"), &n(1.0), 2)),
        "`*` only works with numbers."
    );
    assert_eq!(
        msg(div(&t("a"), &n(1.0), 2)),
        "`/` only works with numbers."
    );
    assert_eq!(msg(neg(&t("a"), 2)), "`-` only works with numbers.");
    assert_eq!(
        msg(add(&n(1.0), &Value::Bool(true), 2)),
        "`+` only works with numbers."
    );
    assert_eq!(as_num(neg(&n(2.0), 1).unwrap()), -2.0);
}
#[test]
fn plus_with_a_list_is_r12() {
    assert_eq!(
        msg(add(&list(vec![t("a")]), &n(1.0), 2)),
        "`+` can't join a list. To put something in a list, use `add`."
    );
}

#[test]
fn text_compares_ignoring_capitals_and_edge_spaces() {
    assert!(is(&t(" paris"), &t("Paris")));
    assert!(!is(&n(5.0), &t("5")));
    assert!(is_not(&n(1.0), &n(2.0)));
    assert!(contains(&t("Hello"), &t("ELL"), 1).unwrap());
    assert!(contains(&list(vec![t("Red"), t("Blue")]), &t("red"), 1).unwrap());
    assert_eq!(
        msg(contains(&n(1.0), &n(1.0), 1)),
        "`contains` only works with text and lists."
    );
}
#[test]
fn more_than_needs_numbers_r5() {
    assert_eq!(
        err_of(more(&t("a"), &n(1.0), 4)),
        (4, "`is more than` only works with numbers.".into(), None)
    );
    assert_eq!(
        msg(less(&t("a"), &n(1.0), 4)),
        "`is less than` only works with numbers."
    );
    assert_eq!(
        msg(at_least(&t("a"), &n(1.0), 4)),
        "`is at least` only works with numbers."
    );
    assert_eq!(
        msg(at_most(&t("a"), &n(1.0), 4)),
        "`is at most` only works with numbers."
    );
    assert!(at_least(&n(3.0), &n(3.0), 1).unwrap());
    assert!(less(&n(2.0), &n(3.0), 1).unwrap());
}
#[test]
fn a_check_must_be_yes_or_no_r3() {
    assert_eq!(
        err_of(yes_no(&n(5.0), "if", 2)),
        (
            2,
            "`if` needs a check that is yes or no, like `score is 5`.".into(),
            None
        )
    );
    assert!(yes_no(&Value::Bool(true), "if", 2).unwrap());
}

#[test]
fn items_start_at_1() {
    assert_eq!(
        as_text(item(&list(vec![t("a")]), &n(1.0), 1, Some("x")).unwrap()),
        "a"
    );
}
#[test]
fn a_missing_item_is_r2() {
    assert_eq!(
        err_of(item(
            &list(vec![t("red"), t("green")]),
            &n(5.0),
            7,
            Some("colours")
        )),
        (
            7,
            "`colours` has 2 items, so there is no item 5.".into(),
            None
        )
    );
    assert_eq!(
        msg(item(&list(vec![t("red")]), &n(2.0), 7, Some("colours"))),
        "`colours` has 1 item, so there is no item 2."
    );
    assert_eq!(
        msg(item(&list(vec![t("red")]), &n(0.0), 7, None)),
        "This list has 1 item, so there is no item 0."
    );
    assert_eq!(
        msg(item(&n(1.0), &n(1.0), 7, Some("score"))),
        "`item … of` needs a list, but `score` isn't one."
    );
}
#[test]
fn removing_something_that_is_not_there_is_r11() {
    assert_eq!(
        err_of(list_remove(
            &t("blue"),
            &list(vec![t("red")]),
            2,
            Some("colours")
        )),
        (
            2,
            "`colours` doesn't have \"blue\" in it, so it can't be removed.".into(),
            None
        )
    );
    assert_eq!(
        msg(list_remove(&n(4.0), &list(vec![]), 2, None)),
        "This list doesn't have 4 in it, so it can't be removed."
    );
}
#[test]
fn add_needs_a_list_r13() {
    assert_eq!(
        err_of(list_add(&n(1.0), &n(5.0), 2, Some("score"))),
        (
            2,
            "`add … to` needs a list, but `score` isn't one.".into(),
            None
        )
    );
    assert_eq!(
        msg(list_add(&n(1.0), &n(5.0), 2, None)),
        "`add … to` needs a list, but this isn't one."
    );
}
#[test]
fn add_remove_length() {
    let l = list(vec![t("a")]);
    list_add(&t("b"), &l, 1, Some("l")).unwrap();
    list_remove(&t("A"), &l, 1, Some("l")).unwrap();
    assert_eq!(len_of(&l), 1);
    assert_eq!(as_text(item(&l, &n(1.0), 1, None).unwrap()), "b");
    assert_eq!(length(&l, 1).unwrap(), 1.0);
    assert_eq!(length(&t("नमस्ते"), 1).unwrap(), 3.0);
    assert_eq!(length(&t("🌧️"), 1).unwrap(), 1.0);
    assert_eq!(length(&t("Asha"), 1).unwrap(), 4.0);
    assert_eq!(
        msg(length(&n(1.0), 1)),
        "`length of` only works with text and lists."
    );
}
#[test]
fn iter_snapshot_is_a_copy() {
    let l = list(vec![n(1.0), n(2.0)]);
    let snap = iter_snapshot(&l, 1, Some("l")).unwrap();
    list_add(&n(3.0), &l, 1, Some("l")).unwrap();
    assert_eq!(snap.len(), 2);
    assert_eq!(len_of(&l), 3);
    assert_eq!(
        msg(iter_snapshot(&n(1.0), 1, Some("x"))),
        "`for each … in` needs a list, but `x` isn't one."
    );
}

#[test]
fn range_bounds_and_times() {
    assert_eq!(range_bounds(&n(3.0), &n(1.0), 1).unwrap(), (3.0, 1.0));
    assert_eq!(
        msg(range_bounds(&n(1.5), &n(3.0), 1)),
        "`for each … from` needs whole numbers, like `for each n from 1 to 10`."
    );
    assert_eq!(
        msg(times(&n(-1.0), 1)),
        "`repeat` needs a whole number of times, like `repeat 3 times`."
    );
    assert_eq!(times(&n(3.0), 1).unwrap(), 3.0);
}
#[test]
fn random_uses_the_given_source() {
    assert_eq!(random(&n(1.0), &n(10.0), 1, 0.0).unwrap(), 1.0);
    assert_eq!(random(&n(1.0), &n(10.0), 1, 0.999999).unwrap(), 10.0);
    let l = list(vec![t("x"), t("y")]);
    assert_eq!(as_text(random_item(&l, 1, Some("l"), 0.0).unwrap()), "x");
    assert_eq!(as_text(random_item(&l, 1, Some("l"), 0.999).unwrap()), "y");
    assert_eq!(
        msg(random_item(&list(vec![]), 1, Some("l"), 0.0)),
        "`l` has 0 items, so there is no item 1."
    );
}
#[test]
fn random_needs_whole_numbers_r10() {
    assert_eq!(
        msg(random(&n(1.5), &n(3.0), 1, 0.0)),
        "`random` needs two whole numbers, like `random 1 to 10`."
    );
}
#[test]
fn wait_needs_seconds() {
    assert_eq!(wait_seconds(&n(0.5), 1).unwrap(), 0.5);
    assert_eq!(
        msg(wait_seconds(&t("x"), 1)),
        "`wait` needs a number of seconds, like `wait 1 second`."
    );
    assert_eq!(
        msg(wait_seconds(&n(-1.0), 1)),
        "`wait` needs a number of seconds, like `wait 1 second`."
    );
}
#[test]
fn round_works() {
    assert_eq!(round(&n(2.6), 1).unwrap(), 3.0);
    assert_eq!(msg(round(&t("a"), 1)), "`round` only works with numbers.");
}

#[test]
fn numbers_that_show_the_same_are_the_same() {
    let s = n(0.1 + 0.2);
    assert!(is(&s, &n(0.3)));
    assert!(!is_not(&s, &n(0.3)));
    assert!(!more(&s, &n(0.3), 1).unwrap());
    assert!(at_most(&s, &n(0.3), 1).unwrap());
    assert!(contains(&list(vec![n(0.3)]), &s, 1).unwrap());
}
#[test]
fn a_number_that_shows_as_whole_counts_as_whole() {
    let w = n((0.1 + 0.2) * 10.0);
    assert_eq!(times(&w, 1).unwrap(), 3.0);
    assert_eq!(
        as_text(item(&list(vec![t("a"), t("b"), t("c")]), &w, 1, None).unwrap()),
        "c"
    );
    assert_eq!(range_bounds(&n(1.0), &w, 1).unwrap(), (1.0, 3.0));
}
#[test]
fn maths_that_goes_past_the_biggest_number_is_an_error() {
    let big = (
        4,
        "This number got too big for Monsoon to work with.".to_string(),
        None,
    );
    assert_eq!(err_of(mul(&n(1e300), &n(1e300), 4)), big);
    assert_eq!(err_of(add(&n(1.7e308), &n(1.7e308), 4)), big);
    assert_eq!(err_of(sub(&n(-1.7e308), &n(1.7e308), 4)), big);
    assert_eq!(err_of(div(&n(1e300), &n(1e-300), 4)), big);
}

#[test]
fn a_list_cant_be_put_inside_itself() {
    let a = Value::List(List::new(vec![Value::Number(1.0)]));
    assert_eq!(
        err_of(list_add(&a, &a, 3, Some("a"))),
        (3, "A list can't be put inside itself.".into(), None)
    );
    let b = Value::List(List::new(vec![a.clone()]));
    assert_eq!(
        err_of(list_add(&b, &a, 4, Some("a"))).1,
        "A list can't be put inside itself."
    );
}
#[test]
fn a_shared_inner_list_is_walked_once_and_a_dag_is_fine() {
    let shared = list(vec![n(1.0)]);
    let mid1 = list(vec![shared.clone(), shared.clone()]);
    let mid2 = list(vec![shared.clone(), mid1.clone()]);
    let top = list(vec![]);
    list_add(&mid1, &top, 1, Some("top")).unwrap();
    list_add(&mid2, &top, 1, Some("top")).unwrap();
    // shared is inside top, so top cannot go into shared
    assert_eq!(
        msg(list_add(&top, &shared, 1, Some("s"))),
        "A list can't be put inside itself."
    );
}
#[test]
fn removing_a_list_from_itself_does_not_panic() {
    let a = list(vec![n(1.0)]);
    assert!(list_remove(&a, &a, 1, Some("a")).is_err());
}
#[test]
fn length_counts_letters_a_reader_sees() {
    for (s, want) in [
        ("☔", 1.0),
        ("👍🏽", 1.0),
        ("café", 4.0),
        ("cafe\u{301}", 4.0),
        ("", 0.0),
    ] {
        assert_eq!(length(&Value::Text(s.into()), 1).unwrap(), want, "{s}");
    }
}
#[test]
fn round_matches_javascript() {
    for (x, want) in [
        (2.5, 3.0),
        (-2.5, -2.0),
        (0.49999999999999994, 0.0),
        (-0.4, 0.0),
        (1.5, 2.0),
    ] {
        assert_eq!(round(&Value::Number(x), 1).unwrap(), want, "{x}");
    }
}
#[test]
fn random_uses_the_hosts_number() {
    assert_eq!(
        random(&Value::Number(1.0), &Value::Number(6.0), 1, 0.0).unwrap(),
        1.0
    );
    assert_eq!(
        random(&Value::Number(6.0), &Value::Number(1.0), 1, 0.999).unwrap(),
        6.0
    );
}
