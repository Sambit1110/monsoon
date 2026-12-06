use monsoon::bytecode::listing;
use monsoon::compile::{check_source, compile};

#[test]
fn hello_listing_is_pinned() {
    let src = "# Your first Monsoon program\nprint \"Hello, world!\"\n\nrepeat 2 times\n    print \"Keep going!\"\n";
    assert_eq!(
        listing(&compile(src).unwrap()),
        "\
main
     1  line 2    text \"Hello, world!\"
     2  line 2    print
     3  line 4    number 2
     4  line 4    repeat-start
     5  line 4    repeat-next, done: jump to 9
     6  line 5    text \"Keep going!\"
     7  line 5    print
     8  line 4    jump to 5
     9  line 4    end
"
    );
}

#[test]
fn words_are_listed_after_main() {
    let text = listing(
        &compile("to greet with name\n    print \"Hi \" + name\ngreet with \"Asha\"").unwrap(),
    );
    assert!(text.starts_with("main\n"));
    assert!(text.contains("\n\nto greet with name\n"));
    assert!(text.contains("call greet"));
    assert!(text.contains("end of word"));
}

#[test]
fn the_listing_is_the_same_every_time() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/rock-paper-scissors.mon"
    ))
    .unwrap();
    assert_eq!(
        listing(&compile(&src).unwrap()),
        listing(&compile(&src).unwrap())
    );
}

#[test]
fn compile_gives_the_same_errors_as_check() {
    for src in ["shw 1", "x = ", "print y", "café = 1"] {
        assert_eq!(compile(src).err(), check_source(src).err(), "{src}");
    }
}

fn texts(src: &str) -> Vec<String> {
    listing(&compile(src).unwrap())
        .lines()
        .map(|l| {
            if l.len() > 18 {
                l[18..].to_string()
            } else {
                l.to_string()
            }
        })
        .collect()
}

#[test]
fn and_is_a_short_circuit() {
    let t = texts("a = yes and no\n");
    assert_eq!(
        t,
        vec![
            "main",
            "yes",
            "need yes/no for \"and\"",
            "if no, jump to 7",
            "no",
            "need yes/no for \"and\"",
            "jump to 8",
            "no",
            "set a",
            "end"
        ]
    );
}

#[test]
fn or_is_the_mirror_image() {
    let t = texts("a = yes or no\n");
    assert_eq!(
        t,
        vec![
            "main",
            "yes",
            "need yes/no for \"or\"",
            "not",
            "if no, jump to 8",
            "no",
            "need yes/no for \"or\"",
            "jump to 9",
            "yes",
            "set a",
            "end"
        ]
    );
}

#[test]
fn a_word_has_params_then_local_slots() {
    let text = listing(&compile("total = 0\nto add_up with a, b\n    sum = a + b\n    total = sum\n    give back sum\nprint add_up with 1, 2\n").unwrap());
    assert!(text.contains("to add_up with a, b\n"));
    assert!(text.contains("get a\n"));
    assert!(text.contains("set sum\n"));
    assert!(text.contains("set total\n"));
    assert!(text.contains("call add_up for a value"));
    assert!(text.contains("give back"));
}

#[test]
fn for_loops_list_their_start_and_next() {
    let text = listing(
        &compile(
            "scores = list 1, 2\nfor each s in scores\n    print s\nfor each n from 1 to 3\n    print n\n",
        )
        .unwrap(),
    );
    assert!(text.contains("list-start scores"));
    assert!(text.contains("list-next s, done: jump to "));
    assert!(text.contains("count-start"));
    assert!(text.contains("count-next n, done: jump to "));
}

#[test]
fn a_shape_listing_is_pinned() {
    let src =
        "ball = circle red at 2, 3\nmove ball left 1\nforever\n    x of ball = x of ball + 1\n";
    assert_eq!(
        listing(&compile(src).unwrap()),
        "\
main
     1  line 1    text \"red\"
     2  line 1    number 1
     3  line 1    number 2
     4  line 1    number 3
     5  line 1    text \"\"
     6  line 1    make circle
     7  line 1    set ball
     8  line 2    get ball
     9  line 2    number 1
    10  line 2    move left
    11  line 2    end

forever
     1  line 4    get ball
     2  line 4    get ball
     3  line 4    get x of
     4  line 4    number 1
     5  line 4    plus
     6  line 4    set x of
     7  line 4    end of event
"
    );
}

#[test]
fn text_examples_are_not_games() {
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples")).unwrap()
    {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "mon") {
            let src = std::fs::read_to_string(&path).unwrap();
            assert!(!compile(&src).unwrap().is_game, "{}", path.display());
        }
    }
    for src in [
        "ball = circle",
        "background red",
        "forever\n    print 1",
        "x = 1\nmove x left 1",
    ] {
        assert!(compile(src).unwrap().is_game, "{src}");
    }
}

#[test]
fn names_set_in_events_are_globals() {
    let p = compile("score = 0\nwhen space key\n    found = yes\n    score = score + 1\n").unwrap();
    assert_eq!(
        p.global_names,
        vec!["score".to_string(), "found".to_string()]
    );
    assert!(p.events[0].chunk.local_names.is_empty());
}

#[test]
fn event_headers_are_listed_after_the_words() {
    let src = "star = circle\nplayer = square\nto hi\n    print 1\nwhen q key\n    print 1\nwhen star touches edge\n    print 1\nwhen star touches player\n    print 1\nwhen star is clicked\n    print 1\nevery 1 second\n    print 1\nevery 2 seconds\n    print 1\n";
    let text = listing(&compile(src).unwrap());
    let at = |h: &str| {
        text.find(&format!("\n{h}\n"))
            .unwrap_or_else(|| panic!("{h}"))
    };
    let order = [
        "to hi",
        "when q key",
        "when star touches edge",
        "when star touches player",
        "when star is clicked",
        "every 1 second",
        "every 2 seconds",
    ];
    for w in order.windows(2) {
        assert!(at(w[0]) < at(w[1]), "{w:?}");
    }
}
