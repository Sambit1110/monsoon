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
