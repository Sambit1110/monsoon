use monsoon::value::{List, Value, format_value, same, tidy_number, to_answer};

fn n(x: f64) -> String {
    format_value(&Value::Number(x))
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

#[test]
fn numbers_show_plainly() {
    assert_eq!(n(0.1 + 0.2), "0.3");
    assert_eq!(n(7.0), "7");
    assert_eq!(n(-2.5), "-2.5");
}

#[test]
fn yes_and_no() {
    assert_eq!(format_value(&Value::Bool(true)), "yes");
    assert_eq!(format_value(&Value::Bool(false)), "no");
}

#[test]
fn lists_and_text() {
    let v = Value::List(List::new(vec![text("a"), Value::Number(2.0)]));
    assert_eq!(format_value(&v), "a, 2");
    assert_eq!(format_value(&text("👍🏽 🌧️")), "👍🏽 🌧️");
}

#[test]
fn very_big_and_very_small_numbers_never_use_exponents() {
    assert_eq!(n(9007199254740991.0), "9007199254740991");
    assert_eq!(n(9223372036854775808.0), "9223372037000000000");
    assert_eq!(
        n(15511210043330985984000000.0),
        "15511210040000000000000000"
    );
    assert_eq!(n(1e-7), "0.0000001");
    assert_eq!(n(1.0 / 3.0), "0.3333333333");
    assert_eq!(n(123456789.123456), "123456789.1");
    assert_eq!(n(-0.5), "-0.5");
}

#[test]
fn answers_become_numbers_when_they_look_like_numbers() {
    assert!(matches!(to_answer(" 42 "), Value::Number(x) if x == 42.0));
    assert!(matches!(to_answer("-3.5"), Value::Number(x) if x == -3.5));
}

#[test]
fn anything_else_stays_text() {
    let big = "9".repeat(400);
    assert_eq!(format_value(&to_answer(&big)), big);
    assert!(matches!(to_answer(&big), Value::Text(_)));
    assert!(matches!(to_answer("Asha"), Value::Text(t) if &*t == "Asha"));
    assert!(matches!(to_answer("4 cats"), Value::Text(t) if &*t == "4 cats"));
}

#[test]
fn number_display_matches_milestone_one() {
    let cases: &[(f64, &str)] = &[
        (0.1 + 0.2, "0.3"),
        (1.0 / 3.0, "0.3333333333"),
        (2.0 / 3.0, "0.6666666667"),
        (-2.0 / 3.0, "-0.6666666667"),
        (1234567890.5, "1234567891"),
        (1234567889.5, "1234567890"),
        (-1234567890.5, "-1234567891"),
        (9007199254740991.0, "9007199254740991"),
        (9007199254740992.0, "9007199255000000"),
        (9223372036854775808.0, "9223372037000000000"),
        (1e21, "1000000000000000000000"),
        (1e-7, "0.0000001"),
        (123456789.123456, "123456789.1"),
        (0.000001234567891, "0.000001234567891"),
        (-0.5, "-0.5"),
        (100.0, "100"),
        (-0.0, "0"),
        (1.5511210043330986e25, "15511210040000000000000000"),
        (99999999995.0, "99999999995"),
        (0.99999999995, "1"),
        (9999999999.5, "10000000000"),
    ];
    for (x, want) in cases {
        assert_eq!(n(*x), *want, "{x}");
    }
    assert_eq!(n(1e301), format!("1{}", "0".repeat(301)));
    assert_eq!(n(5e-324), format!("0.{}5", "0".repeat(323)));
}

#[test]
fn tidy_number_matches_to_precision() {
    for (x, want) in [
        (0.1 + 0.2, 0.3),
        (9007199254740991.0, 9007199255000000.0),
        (0.99999999995, 0.9999999999),
        (99999999995.0, 100000000000.0),
        (1234567890.5, 1234567891.0),
    ] {
        assert_eq!(tidy_number(x), want, "{x}");
    }
    assert!(tidy_number(f64::INFINITY).is_infinite());
    assert!(tidy_number(f64::NAN).is_nan());
}

#[test]
fn answers_become_numbers_only_when_they_look_like_numbers() {
    assert!(matches!(to_answer(" 42 "), Value::Number(x) if x == 42.0));
    assert!(matches!(to_answer("-3.5"), Value::Number(x) if x == -3.5));
    assert!(matches!(to_answer("007"), Value::Number(x) if x == 7.0));
    assert_eq!(format_value(&to_answer("-0")), "0");
    for t in ["4 cats", "1e5", "  ", ".5"] {
        assert_eq!(format_value(&to_answer(t)), t);
    }
}

#[test]
fn nested_lists_show_flat_and_empty_lists_show_nothing() {
    let v = Value::List(List::new(vec![
        Value::Number(1.0),
        Value::List(List::new(vec![])),
        Value::Number(2.0),
    ]));
    assert_eq!(format_value(&v), "1, , 2");
    let w = Value::List(List::new(vec![
        Value::List(List::new(vec![Value::Number(1.0), Value::Number(2.0)])),
        Value::Number(3.0),
    ]));
    assert_eq!(format_value(&w), "1, 2, 3");
}

fn deep(depth: usize) -> Value {
    let mut v = Value::Number(1.0);
    for _ in 0..depth {
        v = Value::List(List::new(vec![v]));
    }
    v
}

#[test]
fn a_million_deep_list_shows_compares_and_drops() {
    let v = deep(1_000_000);
    assert_eq!(format_value(&v), "1");
    assert!(same(&v, &v.clone()));
    let w = deep(1_000_000);
    assert!(same(&v, &w));
    drop(v);
    drop(w);
}

#[test]
fn text_compares_ignoring_capitals_and_edge_spaces() {
    assert!(same(&text(" Rainy "), &text("rainy")));
    assert!(!same(&text("rainy"), &text("sunny")));
}

#[test]
fn same_follows_the_rules_for_each_kind() {
    assert!(same(&Value::Number(0.1 + 0.2), &Value::Number(0.3)));
    assert!(!same(&Value::Number(1.0), &Value::Number(2.0)));
    assert!(same(&Value::Bool(true), &Value::Bool(true)));
    assert!(!same(&Value::Bool(true), &Value::Bool(false)));
    assert!(!same(&Value::Number(1.0), &text("1")));
    assert!(!same(&Value::Bool(true), &text("yes")));
    let a = Value::List(List::new(vec![Value::Number(1.0), text("A")]));
    let b = Value::List(List::new(vec![Value::Number(1.0), text("a ")]));
    let c = Value::List(List::new(vec![Value::Number(1.0)]));
    assert!(same(&a, &b));
    assert!(!same(&a, &c));
    assert!(!same(&a, &Value::Number(1.0)));
}

#[test]
fn list_edits_are_shared() {
    let l = List::new(vec![Value::Number(1.0), Value::Number(2.0)]);
    let alias = l.clone();
    alias.push(Value::Number(3.0));
    assert_eq!(l.items().len(), 3);
    assert!(l.ptr_eq(&alias));
    assert!(!l.ptr_eq(&List::new(vec![])));
    l.remove_at(0);
    assert_eq!(format_value(&Value::List(alias)), "2, 3");
}

#[test]
fn shown_len_matches_the_shown_text() {
    use monsoon::value::shown_len;
    let list = |items: Vec<Value>| Value::List(List::new(items));
    let shared = list(vec![Value::Number(12.5), text("héllo"), Value::Bool(true)]);
    let cases = vec![
        Value::Number(-0.25),
        Value::Bool(false),
        text(""),
        text("日本"),
        list(vec![]),
        list(vec![list(vec![])]),
        list(vec![list(vec![]), list(vec![])]),
        list(vec![Value::Number(1.0), list(vec![]), text("a")]),
        shared.clone(),
        list(vec![
            shared.clone(),
            shared.clone(),
            list(vec![shared.clone(), text("z")]),
        ]),
        list(vec![
            list(vec![list(vec![Value::Bool(false)])]),
            Value::Number(3.0),
        ]),
    ];
    for v in &cases {
        assert_eq!(
            shown_len(v),
            format_value(v).len(),
            "for {}",
            format_value(v)
        );
    }
}

#[test]
fn shown_len_of_a_huge_shared_list_is_quick_and_past_the_cap() {
    use monsoon::ops::MAX_TEXT_BYTES;
    use monsoon::value::shown_len;
    let mut x = Value::List(List::new(vec![Value::Number(1.0)]));
    for _ in 0..200 {
        x = Value::List(List::new(vec![x.clone(), x]));
    }
    assert!(shown_len(&x) > MAX_TEXT_BYTES);
}

#[test]
fn a_shape_shows_as_a_word_and_is_only_itself() {
    use monsoon::engine::{ShapeKind, ThingId};
    use monsoon::value::Thing;
    let a = Value::Thing(Thing {
        id: ThingId(1),
        kind: ShapeKind::Circle,
        label: None,
    });
    let b = Value::Thing(Thing {
        id: ThingId(2),
        kind: ShapeKind::Circle,
        label: None,
    });
    assert_eq!(format_value(&a), "a circle");
    assert!(monsoon::ops::is(&a, &a.clone()));
    assert!(!monsoon::ops::is(&a, &b));
    assert!(!monsoon::ops::is(&a, &Value::Text("a circle".into())));
}

#[test]
fn a_shape_joins_text_and_sits_in_lists_but_has_no_order() {
    use monsoon::engine::{ShapeKind, ThingId};
    use monsoon::value::Thing;
    let sq = Value::Thing(Thing {
        id: ThingId(3),
        kind: ShapeKind::Square,
        label: None,
    });
    let joined = monsoon::ops::add(&text("I see "), &sq, 1).unwrap();
    assert_eq!(format_value(&joined), "I see a square");
    let list = Value::List(List::new(vec![sq.clone(), Value::Number(1.0)]));
    assert_eq!(format_value(&list), "a square, 1");
    assert_eq!(monsoon::ops::show(&list, 1).unwrap(), "a square, 1");
    assert!(monsoon::ops::more(&sq, &sq, 1).is_err());
    assert!(monsoon::ops::less(&sq, &sq, 1).is_err());
}
