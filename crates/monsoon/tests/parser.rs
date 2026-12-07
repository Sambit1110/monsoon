mod common;
use common::err_of;
use monsoon::ast::*;
use monsoon::parser::parse;

fn first(src: &str) -> Stmt {
    parse(src).unwrap().body.remove(0)
}

fn value_of(src: &str) -> Expr {
    match first(src).kind {
        StmtKind::Assign { value, .. } => value,
        StmtKind::Print(v) => v,
        other => panic!("not a value statement: {other:?}"),
    }
}

fn num(e: &Expr) -> f64 {
    match e.kind {
        ExprKind::Num(n) => n,
        _ => panic!("not a number: {e:?}"),
    }
}

fn text(e: &Expr) -> &str {
    match &e.kind {
        ExprKind::Text(t) => t,
        _ => panic!("not text: {e:?}"),
    }
}

fn name(e: &Expr) -> &str {
    match &e.kind {
        ExprKind::Name(t) => t,
        _ => panic!("not a name: {e:?}"),
    }
}

fn err(src: &str) -> (usize, String, Option<String>) {
    err_of(parse(src))
}

fn e(line: usize, msg: &str, try_: Option<&str>) -> (usize, String, Option<String>) {
    (line, msg.to_string(), try_.map(String::from))
}

// ---- expressions ----

#[test]
fn maths_order() {
    let StmtKind::Assign { name, value } = first("x = 1 + 2 * 3").kind else {
        panic!()
    };
    assert_eq!(name, "x");
    let ExprKind::Binary { op, left, right } = value.kind else {
        panic!()
    };
    assert_eq!(op, BinOp::Add);
    assert_eq!(num(&left), 1.0);
    assert!(matches!(
        right.kind,
        ExprKind::Binary { op: BinOp::Mul, .. }
    ));
}

#[test]
fn comparisons_and_not() {
    let StmtKind::If { branches, .. } = first("if a is more than 5 and not b\n    print 1").kind
    else {
        panic!()
    };
    assert_eq!(branches.len(), 1);
    let ExprKind::Logic { op, left, right } = &branches[0].cond.kind else {
        panic!()
    };
    assert_eq!(*op, LogicOp::And);
    assert!(matches!(
        left.kind,
        ExprKind::Compare {
            op: CompareOp::More,
            ..
        }
    ));
    assert!(matches!(right.kind, ExprKind::Not(_)));
}

#[test]
fn every_comparison_word() {
    let op = |s: &str| match value_of(&format!("x = a {s} b")).kind {
        ExprKind::Compare { op, .. } => op,
        other => panic!("{other:?}"),
    };
    assert_eq!(op("is"), CompareOp::Is);
    assert_eq!(op("is not"), CompareOp::IsNot);
    assert_eq!(op("is more than"), CompareOp::More);
    assert_eq!(op("is less than"), CompareOp::Less);
    assert_eq!(op("is at least"), CompareOp::AtLeast);
    assert_eq!(op("is at most"), CompareOp::AtMost);
    assert_eq!(op("contains"), CompareOp::Contains);
}

#[test]
fn negative_numbers_and_brackets() {
    let ExprKind::Neg(inner) = value_of("x = -(1 + 2)").kind else {
        panic!()
    };
    assert!(matches!(
        inner.kind,
        ExprKind::Binary { op: BinOp::Add, .. }
    ));
}

// ---- statements ----

#[test]
fn if_else_if_else() {
    let StmtKind::If {
        branches,
        else_body,
    } = first("if a\n    print 1\nelse if b\n    print 2\nelse\n    print 3").kind
    else {
        panic!()
    };
    assert_eq!(branches.len(), 2);
    assert_eq!(else_body.unwrap().len(), 1);
    let StmtKind::If { else_body, .. } = first("if a\n    print 1").kind else {
        panic!()
    };
    assert!(else_body.is_none());
}

#[test]
fn the_four_loops() {
    let StmtKind::RepeatTimes { count, .. } = first("repeat 3 times\n    print 1").kind else {
        panic!()
    };
    assert_eq!(num(&count), 3.0);
    let StmtKind::RepeatUntil { cond, .. } = first("repeat until g is s\n    print 1").kind else {
        panic!()
    };
    assert!(matches!(cond.kind, ExprKind::Compare { .. }));
    let StmtKind::ForRange { name: var, .. } = first("for each n from 1 to 10\n    print n").kind
    else {
        panic!()
    };
    assert_eq!(var, "n");
    let StmtKind::ForList { name: n, list, .. } = first("for each c in colours\n    print c").kind
    else {
        panic!()
    };
    assert_eq!(n, "c");
    assert_eq!(name(&list), "colours");
}

#[test]
fn lists() {
    let ExprKind::ListLit(items) = value_of("colours = list \"red\", \"green\"").kind else {
        panic!()
    };
    assert_eq!(items.len(), 2);
    let ExprKind::ListLit(items) = value_of("empty = list").kind else {
        panic!()
    };
    assert!(items.is_empty());
    let StmtKind::ListAdd { value, list } = first("add \"blue\" to colours").kind else {
        panic!()
    };
    assert_eq!(text(&value), "blue");
    assert_eq!(name(&list), "colours");
    let StmtKind::ListRemove { value, .. } = first("remove \"red\" from colours").kind else {
        panic!()
    };
    assert_eq!(text(&value), "red");
    let ExprKind::Item { index, list } = value_of("print item 1 of colours").kind else {
        panic!()
    };
    assert_eq!(num(&index), 1.0);
    assert_eq!(name(&list), "colours");
    assert!(matches!(
        value_of("print length of colours").kind,
        ExprKind::Length(_)
    ));
    assert!(matches!(
        value_of("print random item of colours").kind,
        ExprKind::RandomItem(_)
    ));
    let ExprKind::Random { from, to } = value_of("print random 1 to 10").kind else {
        panic!()
    };
    assert_eq!((num(&from), num(&to)), (1.0, 10.0));
    let ExprKind::Round(v) = value_of("print round x").kind else {
        panic!()
    };
    assert_eq!(name(&v), "x");
}

#[test]
fn making_and_using_words() {
    let body = parse("to plus with a, b\n    give back a + b\ntotal = plus with 3, 4")
        .unwrap()
        .body;
    let StmtKind::Define {
        name,
        params,
        body: inner,
    } = &body[0].kind
    else {
        panic!()
    };
    assert_eq!(name, "plus");
    assert_eq!(params, &["a", "b"]);
    assert!(matches!(inner[0].kind, StmtKind::GiveBack(_)));
    let StmtKind::Assign { value, .. } = &body[1].kind else {
        panic!()
    };
    let ExprKind::CallExpr { name, args } = &value.kind else {
        panic!()
    };
    assert_eq!((name.as_str(), args.len()), ("plus", 2));
    let StmtKind::CallStmt {
        name,
        args,
        missing_with,
    } = first("greet").kind
    else {
        panic!()
    };
    assert_eq!(
        (name.as_str(), args.len(), missing_with),
        ("greet", 0, false)
    );
    let StmtKind::CallStmt { args, .. } = first("greet with \"Asha\"").kind else {
        panic!()
    };
    assert_eq!(text(&args[0]), "Asha");
    let StmtKind::CallStmt {
        args, missing_with, ..
    } = first("greet \"Asha\"").kind
    else {
        panic!()
    };
    assert!(missing_with);
    assert_eq!(args.len(), 1);
}

#[test]
fn ask_wait_stop() {
    let ExprKind::Ask(p) = value_of("name = ask \"Name?\"").kind else {
        panic!()
    };
    assert_eq!(text(&p), "Name?");
    assert!(matches!(
        first("ask \"Press enter\"").kind,
        StmtKind::AskStmt(_)
    ));
    let StmtKind::Wait(s) = first("wait 0.5 seconds").kind else {
        panic!()
    };
    assert_eq!(num(&s), 0.5);
    assert!(matches!(first("wait 1 second").kind, StmtKind::Wait(_)));
    assert!(matches!(first("stop").kind, StmtKind::Stop));
}

#[test]
fn nodes_carry_their_line() {
    assert_eq!(parse("print 1\n\nprint 2").unwrap().body[1].line, 3);
}

// ---- errors ----

#[test]
fn p1_and_p1b() {
    assert_eq!(
        err("if"),
        e(
            1,
            "You started an `if` but didn't say what to check.",
            Some("if age is more than 18")
        )
    );
    assert_eq!(
        err("repeat until"),
        e(
            1,
            "You started a `repeat until` but didn't say what to wait for.",
            Some("repeat until guess is secret")
        )
    );
}

#[test]
fn p2_missing_block() {
    assert_eq!(
        err("if yes\nprint 1"),
        e(
            1,
            "The lines that belong to this `if` need to be indented under it.",
            Some("    print \"Hello\"")
        )
    );
}

#[test]
fn p3_unexpected_indent() {
    assert_eq!(
        err("print 1\n    print 2"),
        e(
            2,
            "This line is indented, but the line above doesn't start a block. Remove the spaces at the start.",
            None
        )
    );
}

#[test]
fn p4_else_without_if() {
    assert_eq!(
        err("else\n    print 1"),
        e(
            1,
            "`else` needs an `if` just above it, at the same indentation.",
            None
        )
    );
}

const IF: &str = "x = 1\nif x is 1\n    print 1\n";

#[test]
fn otherwise_points_to_else() {
    let msg = "`otherwise` isn't a Monsoon word. Did you mean `else`?";
    assert_eq!(
        err(&format!("{IF}otherwise\n    print 2")),
        e(4, msg, Some("else"))
    );
    assert_eq!(
        err(&format!("{IF}otherwise if x is 2\n    print 2")),
        e(4, msg, Some("else if x is 2"))
    );
}

#[test]
fn otherwise_with_only_a_note_points_to_else() {
    assert_eq!(
        err(&format!("{IF}otherwise # a note\n    print 2")),
        e(
            4,
            "`otherwise` isn't a Monsoon word. Did you mean `else`?",
            Some("else")
        )
    );
}

#[test]
fn otherwise_elif_and_elsif_can_be_names() {
    assert!(parse("otherwise = 3\nprint otherwise").is_ok());
    assert!(parse("elif = 1\nelsif = 2\nprint elif + elsif").is_ok());
}

#[test]
fn elif_and_elsif_point_to_else_if() {
    for w in ["elif", "elsif"] {
        assert_eq!(
            err(&format!("{IF}{w} x is 2\n    print 2")),
            e(
                4,
                &format!("`{w}` isn't a Monsoon word. Did you mean `else if`?"),
                Some("else if x is 2")
            )
        );
    }
}

#[test]
fn else_if_without_a_check() {
    assert_eq!(
        err("x = 1\nif x is 1\n    print 1\nelse if\n    print 2"),
        e(
            4,
            "You started an `if` but didn't say what to check.",
            Some("else if age is more than 18")
        )
    );
}

#[test]
fn p5_and_p6() {
    assert_eq!(
        err("repeat"),
        e(
            1,
            "`repeat` needs to know how many times or until when.",
            Some("repeat 3 times")
        )
    );
    assert_eq!(
        err("for each"),
        e(
            1,
            "`for each` needs a name and what to go through.",
            Some("for each n from 1 to 10")
        )
    );
}

#[test]
fn p7_missing_value() {
    assert_eq!(
        err("score ="),
        e(1, "`score =` needs a value after the =.", Some("score = 0"))
    );
}

#[test]
fn p8_keyword_as_a_name() {
    assert_eq!(
        err("list = 3"),
        e(
            1,
            "`list` is a Monsoon word, so it can't be used as a name. Try another name, like `my_list`.",
            None
        )
    );
}

#[test]
fn p9_not_understood() {
    assert_eq!(err("print )"), e(1, "I didn't understand `)` here.", None));
}

#[test]
fn p10_game_words_now_parse() {
    assert!(parse("ball = circle red").is_ok());
    assert!(parse("forever\n    print 1").is_ok());
}

#[test]
fn p11_to_inside_a_block() {
    assert_eq!(
        err("if yes\n    to f\n        print 1"),
        e(
            2,
            "Make new words with `to` at the start of a line, not inside another block.",
            None
        )
    );
}

// ---- limits ----

#[test]
fn a_number_too_big_to_hold() {
    let src = format!("x = 1{}", "0".repeat(400));
    assert_eq!(
        err_of(parse(&src)),
        (
            1,
            "This number got too big for Monsoon to work with.".into(),
            None
        )
    );
}

#[test]
fn a_hundred_brackets_are_fine_but_not_more() {
    assert!(parse(&format!("print {}1{}", "(".repeat(100), ")".repeat(100))).is_ok());
    assert_eq!(
        err_of(parse(&format!(
            "print {}1{}",
            "(".repeat(101),
            ")".repeat(101)
        )))
        .1,
        "This line has too many brackets inside each other. Split it into smaller steps."
    );
}

#[test]
fn a_hundred_blocks_are_fine_but_not_more() {
    let nest = |n: usize| {
        (0..n)
            .map(|i| format!("{}if yes\n", "  ".repeat(i)))
            .collect::<String>()
            + &format!("{}print 1", "  ".repeat(n))
    };
    assert!(parse(&nest(100)).is_ok());
    assert_eq!(
        err_of(parse(&nest(101))),
        (
            101,
            "This program has too many blocks inside each other. Move some of the inner lines into a `to` block."
                .into(),
            None
        )
    );
}

#[test]
fn long_chains_are_fine_up_to_the_limit() {
    assert!(parse(&format!("print 1{}", " + 1".repeat(150))).is_ok());
    let msg = "This line is too long and complicated for Monsoon. Split it into smaller steps.";
    assert_eq!(
        err_of(parse(&format!("print 1{}", " + 1".repeat(5000)))).1,
        msg
    );
    assert_eq!(
        err_of(parse(&format!("print {}yes", "not ".repeat(5000)))).1,
        msg
    );
}

// A leaf is depth 1; a node is 1 + its deepest child. `1 + 1 ...` with k
// operators has depth k + 1, so 199 operators is depth 200 (fine), 200 is not.
#[test]
fn tree_depth_is_bounded_exactly() {
    let msg = "This line is too long and complicated for Monsoon. Split it into smaller steps.";
    assert!(parse(&format!("print 1{}", " + 1".repeat(199))).is_ok());
    assert_eq!(
        err_of(parse(&format!("print 1{}", " + 1".repeat(200)))).1,
        msg
    );
}

#[test]
fn chains_at_different_levels_add_up() {
    let src = format!("print 1{}{}", " * 1".repeat(150), " + 1".repeat(100));
    assert_eq!(
        err_of(parse(&src)).1,
        "This line is too long and complicated for Monsoon. Split it into smaller steps."
    );
}

#[test]
fn brackets_around_chains_add_up() {
    let mut s = "a".to_string();
    for _ in 0..100 {
        s = format!("({s}{})", " + a".repeat(100));
    }
    assert_eq!(
        err_of(parse(&format!("print {s}"))).1,
        "This line is too long and complicated for Monsoon. Split it into smaller steps."
    );
}

// ---- games ----

fn n(v: f64) -> Expr {
    Expr {
        line: 1,
        kind: ExprKind::Num(v),
    }
}

fn nm(s: &str) -> Expr {
    Expr {
        line: 1,
        kind: ExprKind::Name(s.to_string()),
    }
}

fn tx(s: &str) -> Expr {
    Expr {
        line: 1,
        kind: ExprKind::Text(s.to_string()),
    }
}

fn ex(kind: ExprKind) -> Expr {
    Expr { line: 1, kind }
}

fn bx(e: Expr) -> Box<Expr> {
    Box::new(e)
}

#[test]
fn a_shape_takes_its_options_in_any_order() {
    let want = ExprKind::Shape {
        shape: monsoon::engine::ShapeKind::Square,
        colour: Some("green".to_string()),
        size: Some(bx(n(2.0))),
        at: Some((bx(n(3.0)), bx(ex(ExprKind::Neg(bx(n(4.0))))))),
        text: None,
        on_screen: false,
    };
    assert_eq!(value_of("ball = square green at 3, -4 size 2").kind, want);
    assert_eq!(value_of("ball = square size 2 at 3, -4 green").kind, want);
    assert_eq!(
        value_of("ball = circle").kind,
        ExprKind::Shape {
            shape: monsoon::engine::ShapeKind::Circle,
            colour: None,
            size: None,
            at: None,
            text: None,
            on_screen: false,
        }
    );
}

#[test]
fn text_shapes_put_their_words_first() {
    let words = ex(ExprKind::Binary {
        op: BinOp::Add,
        left: bx(tx("Score: ")),
        right: bx(nm("score")),
    });
    assert_eq!(
        value_of("label = text \"Score: \" + score at 1, 1").kind,
        ExprKind::Shape {
            shape: monsoon::engine::ShapeKind::Text,
            colour: None,
            size: None,
            at: Some((bx(n(1.0)), bx(n(1.0)))),
            text: Some(bx(words)),
            on_screen: false,
        }
    );
}

#[test]
fn properties_read_and_set() {
    let read = ex(ExprKind::Prop {
        prop: Prop::X,
        thing: bx(nm("ball")),
    });
    assert_eq!(
        first("x of ball = x of ball + 1").kind,
        StmtKind::SetProp {
            prop: Prop::X,
            thing: nm("ball"),
            value: ex(ExprKind::Binary {
                op: BinOp::Add,
                left: bx(read),
                right: bx(n(1.0)),
            }),
        }
    );
    assert_eq!(
        first("colour of ball = red").kind,
        StmtKind::SetProp {
            prop: Prop::Colour,
            thing: nm("ball"),
            value: tx("red"),
        }
    );
    assert!(matches!(
        first("size of a = 2").kind,
        StmtKind::SetProp {
            prop: Prop::Size,
            ..
        }
    ));
    assert!(matches!(
        first("text of a = \"hi\"").kind,
        StmtKind::SetProp {
            prop: Prop::Text,
            ..
        }
    ));
    assert_eq!(
        first("x = 5").kind,
        StmtKind::Assign {
            name: "x".to_string(),
            value: n(5.0)
        }
    );
    assert_eq!(
        value_of("print colour").kind,
        ExprKind::Name("colour".to_string())
    );
}

#[test]
fn a_name_x_still_works_as_an_item_number() {
    assert_eq!(
        value_of("print item x of list").kind,
        ExprKind::Item {
            index: bx(nm("x")),
            list: bx(ex(ExprKind::ListLit(vec![]))),
        }
    );
}

#[test]
fn move_left_and_move_to() {
    assert_eq!(
        first("move ball left 2").kind,
        StmtKind::Move {
            thing: nm("ball"),
            dir: Dir::Left,
            amount: n(2.0)
        }
    );
    assert!(matches!(
        first("move ball down 1").kind,
        StmtKind::Move { dir: Dir::Down, .. }
    ));
    assert_eq!(
        first("move ball to 3, 4").kind,
        StmtKind::MoveTo {
            thing: nm("ball"),
            x: n(3.0),
            y: n(4.0)
        }
    );
}

#[test]
fn remove_without_from_removes_a_shape() {
    assert_eq!(first("remove star").kind, StmtKind::RemoveThing(nm("star")));
    assert_eq!(
        first("remove 3 from scores").kind,
        StmtKind::ListRemove {
            value: n(3.0),
            list: nm("scores")
        }
    );
}

#[test]
fn event_blocks_parse() {
    let trigger = |src: &str| match first(src).kind {
        StmtKind::Event { trigger, body } => (trigger, body.len()),
        other => panic!("not an event: {other:?}"),
    };
    assert_eq!(
        trigger("when left key\n    move p left 1"),
        (EventTrigger::Key(Key::Left), 1)
    );
    assert_eq!(
        trigger("when q key\n    print 1").0,
        EventTrigger::Key(Key::Letter('q'))
    );
    assert_eq!(
        trigger("when space key\n    print 1").0,
        EventTrigger::Key(Key::Space)
    );
    assert_eq!(
        trigger("when star touches edge\n    print 1").0,
        EventTrigger::Touches {
            thing: "star".to_string(),
            other: EventOther::Edge
        }
    );
    assert_eq!(
        trigger("when star touches player\n    print 1").0,
        EventTrigger::Touches {
            thing: "star".to_string(),
            other: EventOther::Thing("player".to_string())
        }
    );
    assert_eq!(
        trigger("when ball is clicked\n    print 1").0,
        EventTrigger::Clicked("ball".to_string())
    );
    assert_eq!(
        trigger("every 2 seconds\n    print 1").0,
        EventTrigger::Every(2.0)
    );
    assert_eq!(
        trigger("every 1 second\n    print 1").0,
        EventTrigger::Every(1.0)
    );
    assert_eq!(
        trigger("every 0.5 seconds\n    print 1").0,
        EventTrigger::Every(0.5)
    );
    assert_eq!(trigger("forever\n    print 1"), (EventTrigger::Forever, 1));
}

#[test]
fn colour_words_are_text_values() {
    assert_eq!(
        first("background blue").kind,
        StmtKind::Background(tx("blue"))
    );
    assert_eq!(value_of("c = red").kind, ExprKind::Text("red".to_string()));
}

#[test]
fn picture_and_play_statements_parse() {
    use monsoon::ast::{AssetSource, ExprKind, StmtKind};
    let p = parse("play sound coin\nplay music \"a.ogg\"\nstop music\nstop\npicture of h = \"slime\"\nx = picture key at 1, 2 size 3").unwrap();
    assert_eq!(p.body[0].kind, StmtKind::PlaySound(AssetSource::BuiltIn("coin".into())));
    assert_eq!(p.body[1].kind, StmtKind::PlayMusic(AssetSource::File("a.ogg".into())));
    assert_eq!(p.body[2].kind, StmtKind::StopMusic);
    assert_eq!(p.body[3].kind, StmtKind::Stop);
    assert!(matches!(p.body[4].kind, StmtKind::SetProp { prop: monsoon::ast::Prop::Picture, .. }));
    let StmtKind::Assign { value, .. } = &p.body[5].kind else { panic!() };
    assert!(matches!(&value.kind, ExprKind::Picture { source: AssetSource::BuiltIn(n), size: Some(_), at: Some(_), on_screen: false } if n == "key"));
}
