//! The VM, run end to end: ports of `run.test.ts` and `generate.test.ts`, plus Rust-only rules.

mod common;
use common::run_src;
use monsoon::compile::compile;
use monsoon::errors::{MonsoonError, OUR_BUG, RUNAWAY};
use monsoon::host::{Host, ScriptedHost};
use monsoon::vm::{MAX_FRAMES, RunResult, Step, Vm, run_program};

fn shown(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|s| s.to_string()).collect()
}

fn output(src: &str, answers: &[&str]) -> Vec<String> {
    let (out, result) = run_src(src, answers);
    assert_eq!(result, RunResult::Finished, "{src}");
    out
}

// ---- run.test.ts ----

#[test]
fn a_finished_program() {
    assert_eq!(
        run_src("print \"hi\"", &[]),
        (shown(&["hi"]), RunResult::Finished)
    );
}

#[test]
fn ask_gives_back_numbers_as_numbers() {
    assert_eq!(
        output("age = ask \"Age?\"\nprint age + 1", &["13"]),
        shown(&["? Age? → 13", "14"])
    );
}

#[test]
fn stop_ends_the_program_normally() {
    assert_eq!(
        run_src("print 1\nstop\nprint 2", &[]),
        (shown(&["1"]), RunResult::Finished)
    );
}

#[test]
fn a_runtime_mistake() {
    assert_eq!(
        run_src("print item 3 of list \"a\"", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "This list has 1 item, so there is no item 3."
        ))
    );
}

#[test]
fn a_loop_that_never_ends_can_be_stopped() {
    // There is no stop handle: the VM hands back control after each slice, and the caller
    // stops by not calling `run` again.
    let program = compile("x = 0\nrepeat until x is -1\n    x = x + 1").unwrap();
    let mut vm = Vm::new(&program);
    let mut host = ScriptedHost::new(&[]);
    for _ in 0..20 {
        assert!(matches!(vm.run(&mut host, 10_000), Step::SliceUsed));
    }
}

/// A host that only records how long it was asked to sleep.
struct SleepRecorder {
    slept: Vec<f64>,
}

impl Host for SleepRecorder {
    fn show(&mut self, _text: &str) {}
    fn ask(&mut self, _prompt: &str) -> Option<String> {
        Some(String::new())
    }
    fn sleep(&mut self, seconds: f64) {
        self.slept.push(seconds);
    }
    fn random(&mut self) -> f64 {
        0.0
    }
}

#[test]
fn wait_asks_any_host_to_sleep() {
    let program = compile("wait 0.2 seconds").unwrap();
    let mut host = SleepRecorder { slept: vec![] };
    assert_eq!(run_program(&program, &mut host), RunResult::Finished);
    assert!(host.slept.contains(&0.2));
}

#[test]
fn a_word_that_uses_itself_forever() {
    assert_eq!(
        run_src("to loop\n    loop\nloop", &[]).1,
        RunResult::Error(MonsoonError::new(2, RUNAWAY))
    );
}

// "a bug inside Monsoon never shows JavaScript" is `a_vm_bug_shows_r9_not_a_panic` in src/vm.rs.

// ---- generate.test.ts ----

#[test]
fn shows_a_sum() {
    assert_eq!(output("print 1 + 2", &[]), shown(&["3"]));
}

#[test]
fn reports_the_first_error() {
    assert_eq!(
        run_src("prnt 1", &[]),
        (
            vec![],
            RunResult::Error(MonsoonError::with_try(
                1,
                "`prnt` isn't a Monsoon word. Did you mean `print`?",
                "print 1"
            ))
        )
    );
}

#[test]
fn an_empty_program_or_only_notes() {
    assert_eq!(output("", &[]), shown(&[]));
    assert_eq!(output("# just a note\n", &[]), shown(&[]));
}

#[test]
fn ask() {
    assert_eq!(
        output("name = ask \"Name?\"\nprint \"Hi \" + name", &["Asha"]),
        shown(&["? Name? → Asha", "Hi Asha"])
    );
}

#[test]
fn words_change_top_level_names_and_keep_their_own_names_to_themselves() {
    let src =
        "count = 0\nto bump\n    count = count + 1\n    bonus_points = 5\nbump\nbump\nprint count";
    assert_eq!(output(src, &[]), shown(&["2"]));
    assert_eq!(
        run_src(&format!("{src}\nprint bonus_points"), &[]).1,
        RunResult::Error(MonsoonError::new(
            8,
            "`bonus_points` isn't a Monsoon word or a name you've made yet."
        ))
    );
}

#[test]
fn recursion() {
    let src = "to fact with n\n    if n is 1\n        give back 1\n    give back n * (fact with n - 1)\nprint fact with 5";
    assert_eq!(output(src, &[]), shown(&["120"]));
}

#[test]
fn names_with_letters_outside_english_are_the_d1_error() {
    assert_eq!(
        run_src("side = 3\narea² = side * side\nprint area²", &[]).1,
        RunResult::Error(MonsoonError::new(
            2,
            "`area²` uses letters Monsoon doesn't allow in names. Names use English letters, digits and `_`, like `score` or `player_2`."
        ))
    );
}

#[test]
fn names_like_function_and_let_run() {
    assert_eq!(
        output(
            "function = 3\nprint function\nlet = 4\nprint let\nclass = 5\nprint class",
            &[]
        ),
        shown(&["3", "4", "5"])
    );
}

#[test]
fn for_each_counting_and_over_a_list() {
    assert_eq!(
        output("for each n from 3 to 1\n    print n", &[]),
        shown(&["3", "2", "1"])
    );
    assert_eq!(
        output("for each c in list \"a\", \"b\"\n    print c", &[]),
        shown(&["a", "b"])
    );
}

#[test]
fn repeat_until() {
    assert_eq!(
        output("x = 0\nrepeat until x is 3\n    x = x + 1\nprint x", &[]),
        shown(&["3"])
    );
}

#[test]
fn repeat_if_else_lists_maths() {
    let src = [
        "colours = list \"red\"",
        "add \"blue\" to colours",
        "repeat 2 times",
        "    print length of colours",
        "if item 2 of colours is \"BLUE\"",
        "    print \"yes\"",
        "else",
        "    print \"no\"",
        "print round 2.6 + -1",
    ]
    .join("\n");
    assert_eq!(output(&src, &[]), shown(&["2", "2", "yes", "2"]));
}

// ---- the brief's Rust-only rules ----

#[test]
fn runaway_recursion_is_r8_on_the_call_line() {
    let (_, r) = run_src(
        "to keep_going\n    print 1\n    keep_going\nkeep_going",
        &[],
    );
    assert_eq!(r, RunResult::Error(MonsoonError::new(3, RUNAWAY)));
}

#[test]
fn deep_but_finite_recursion_works() {
    let src = "to count_down with n\n    if n is more than 0\n        count_down with n - 1\n    else\n        print \"bottom\"\ncount_down with 9000";
    assert_eq!(
        run_src(src, &[]),
        (vec!["bottom".to_string()], RunResult::Finished)
    );
}

#[test]
fn input_ending_during_ask_stops_quietly() {
    assert_eq!(
        run_src("name = ask \"Name?\"\nprint name", &[]).1,
        RunResult::Stopped
    );
}

#[test]
fn a_list_inside_itself_is_a_runtime_error() {
    assert_eq!(
        run_src("a = list 1, 2\nadd a to a", &[]).1,
        RunResult::Error(MonsoonError::new(2, "A list can't be put inside itself."))
    );
}

#[test]
fn a_hundred_thousand_deep_list_prints() {
    let src = "a = list 1\nrepeat 100000 times\n    a = list a\nprint a\nprint a is a";
    assert_eq!(run_src(src, &[]).0, vec!["1", "yes"]);
}

#[test]
fn wait_asks_the_host_to_sleep() {
    let program = compile("wait 0.5 seconds\nprint 1").unwrap();
    let mut host = ScriptedHost::new(&[]);
    assert_eq!(run_program(&program, &mut host), RunResult::Finished);
    assert_eq!(host.slept, vec![0.5]);
}

#[test]
fn slices_end_and_resume() {
    let program = compile("repeat 100000 times\n    x = 1\nprint \"done\"").unwrap();
    let mut vm = Vm::new(&program);
    let mut host = ScriptedHost::new(&[]);
    assert!(matches!(vm.run(&mut host, 100), Step::SliceUsed));
    loop {
        match vm.run(&mut host, 10_000) {
            Step::SliceUsed => continue,
            Step::Finished => break,
            s => panic!("{s:?}"),
        }
    }
    assert_eq!(host.transcript, vec!["done"]);
}

#[test]
fn emoji_and_accents_print_compare_and_count() {
    let src = "t = \"Café ☔\"\nprint t\nprint t is \"  café ☔ \"\nprint length of t";
    assert_eq!(run_src(src, &[]).0, vec!["Café ☔", "yes", "6"]);
}

// ---- more VM behaviour, each pinned against the TypeScript runtime's messages ----

#[test]
fn max_frames_is_ten_thousand() {
    assert_eq!(MAX_FRAMES, 10_000);
    // main plus 9,999 word frames is allowed; one more is runaway.
    let src = "to count_down with n\n    if n is more than 0\n        count_down with n - 1\ncount_down with 9998";
    assert_eq!(run_src(src, &[]).1, RunResult::Finished);
    let src = "to count_down with n\n    if n is more than 0\n        count_down with n - 1\ncount_down with 9999";
    assert_eq!(
        run_src(src, &[]).1,
        RunResult::Error(MonsoonError::new(3, RUNAWAY))
    );
}

#[test]
fn a_name_without_a_value_yet_in_a_word() {
    let src = "to show_it\n    if 1 is 2\n        x = 1\n    print x\nshow_it";
    assert_eq!(
        run_src(src, &[]).1,
        RunResult::Error(MonsoonError::with_try(
            4,
            "`x` doesn't have a value yet. Give it one first, like `x = 0`.",
            "x = 0"
        ))
    );
}

#[test]
fn a_global_without_a_value_yet() {
    let src = "if 1 is 2\n    y = 1\nprint y";
    assert_eq!(
        run_src(src, &[]).1,
        RunResult::Error(MonsoonError::with_try(
            3,
            "`y` doesn't have a value yet. Give it one first, like `y = 0`.",
            "y = 0"
        ))
    );
}

#[test]
fn a_words_own_names_start_empty_on_every_call() {
    let src = "to once with first\n    if first\n        seen = 1\n    print seen\nonce with yes\nonce with no";
    let (out, result) = run_src(src, &[]);
    assert_eq!(out, shown(&["1"]));
    assert_eq!(
        result,
        RunResult::Error(MonsoonError::with_try(
            4,
            "`seen` doesn't have a value yet. Give it one first, like `seen = 0`.",
            "seen = 0"
        ))
    );
}

#[test]
fn a_word_that_gives_nothing_back_used_as_a_value() {
    let src = "to nothing\n    print \"hi\"\nx = nothing";
    let (out, result) = run_src(src, &[]);
    assert_eq!(out, shown(&["hi"]));
    assert_eq!(
        result,
        RunResult::Error(MonsoonError::new(
            3,
            "`nothing` doesn't give back a value, so it can't be used here."
        ))
    );
}

#[test]
fn a_give_back_used_as_a_statement_is_ignored() {
    let src =
        "to two\n    print \"in\"\n    give back 2\n    print \"never\"\ntwo\nprint (two) + 1";
    assert_eq!(output(src, &[]), shown(&["in", "in", "3"]));
}

#[test]
fn give_back_from_inside_loops_returns_at_once() {
    let src = "to find with things, wanted\n    for each t in things\n        for each n from 1 to 3\n            if t is wanted\n                give back n\n    give back 0\nprint find with (list \"a\", \"b\"), \"b\"\nprint find with (list \"a\"), \"z\"";
    assert_eq!(output(src, &[]), shown(&["1", "0"]));
}

#[test]
fn a_word_in_an_expression_keeps_the_values_around_it() {
    let src = "to double with n\n    give back n * 2\nprint 1 + (double with 3) + (double with (double with 1))";
    assert_eq!(output(src, &[]), shown(&["11"]));
}

#[test]
fn and_or_not_short_circuit_like_typescript() {
    // The right side is never looked at, so `oops` (with no value) is not an error.
    let src = "if 1 is 2\n    oops = 1\nprint no and oops\nprint yes or oops\nprint not no\nprint yes and no\nprint no or yes";
    assert_eq!(output(src, &[]), shown(&["no", "yes", "yes", "no", "yes"]));
}

#[test]
fn and_or_need_yes_or_no() {
    assert_eq!(
        run_src("print 1 and yes", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`and` needs a check that is yes or no, like `score is 5`."
        ))
    );
    assert_eq!(
        run_src("print no or 2", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`or` needs a check that is yes or no, like `score is 5`."
        ))
    );
    assert_eq!(
        run_src("print not 3", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`not` needs a check that is yes or no, like `score is 5`."
        ))
    );
    assert_eq!(
        run_src("x = 1\nif x\n    print 1", &[]).1,
        RunResult::Error(MonsoonError::new(
            2,
            "`if` needs a check that is yes or no, like `score is 5`."
        ))
    );
    assert_eq!(
        run_src("repeat until 5\n    print 1", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`repeat until` needs a check that is yes or no, like `score is 5`."
        ))
    );
}

#[test]
fn else_if_chains_take_the_first_yes() {
    let src = "for each n from 1 to 3\n    if n is 1\n        print \"one\"\n    else if n is 2\n        print \"two\"\n    else\n        print \"many\"";
    assert_eq!(output(src, &[]), shown(&["one", "two", "many"]));
}

#[test]
fn counting_up_down_and_a_single_number() {
    assert_eq!(
        output("for each n from 1 to 3\n    print n", &[]),
        shown(&["1", "2", "3"])
    );
    assert_eq!(
        output("for each n from 2 to 2\n    print n", &[]),
        shown(&["2"])
    );
    assert_eq!(
        output("for each n from -1 to -3\n    print n", &[]),
        shown(&["-1", "-2", "-3"])
    );
    assert_eq!(
        output(
            "for each n from 1 to 3\n    n = 10\n    print n\nprint n",
            &[]
        ),
        shown(&["10", "10", "10", "10"])
    );
}

#[test]
fn counting_needs_whole_numbers() {
    assert_eq!(
        run_src("for each n from 1 to 2.5\n    print n", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`for each … from` needs whole numbers, like `for each n from 1 to 10`."
        ))
    );
}

#[test]
fn for_each_over_a_list_uses_a_snapshot() {
    let src = "things = list 1, 2\nfor each t in things\n    add t * 10 to things\n    print t\nprint things";
    assert_eq!(output(src, &[]), shown(&["1", "2", "1, 2, 10, 20"]));
}

#[test]
fn for_each_needs_a_list() {
    assert_eq!(
        run_src("x = 5\nfor each t in x\n    print t", &[]).1,
        RunResult::Error(MonsoonError::new(
            2,
            "`for each … in` needs a list, but `x` isn't one."
        ))
    );
    assert_eq!(
        run_src("for each t in 5\n    print t", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`for each … in` needs a list, but this isn't one."
        ))
    );
}

#[test]
fn repeat_zero_times_and_a_bad_count() {
    assert_eq!(
        output("repeat 0 times\n    print 1\nprint 2", &[]),
        shown(&["2"])
    );
    assert_eq!(
        run_src("repeat 1.5 times\n    print 1", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`repeat` needs a whole number of times, like `repeat 3 times`."
        ))
    );
}

#[test]
fn list_messages_use_the_lists_name() {
    assert_eq!(
        run_src("pets = list \"cat\"\nprint item 2 of pets", &[]).1,
        RunResult::Error(MonsoonError::new(
            2,
            "`pets` has 1 item, so there is no item 2."
        ))
    );
    assert_eq!(
        run_src("pets = list \"cat\"\nremove \"dog\" from pets", &[]).1,
        RunResult::Error(MonsoonError::new(
            2,
            "`pets` doesn't have \"dog\" in it, so it can't be removed."
        ))
    );
    assert_eq!(
        run_src("pets = 3\nadd 1 to pets", &[]).1,
        RunResult::Error(MonsoonError::new(
            2,
            "`add … to` needs a list, but `pets` isn't one."
        ))
    );
    assert_eq!(
        run_src("pets = list\nprint random item of pets", &[]).1,
        RunResult::Error(MonsoonError::new(
            2,
            "`pets` has 0 items, so there is no item 1."
        ))
    );
}

#[test]
fn item_evaluates_the_list_before_the_index() {
    let src =
        "pets = list \"cat\", \"dog\"\nprint item 2 of pets\nprint item (length of pets) of pets";
    assert_eq!(output(src, &[]), shown(&["dog", "dog"]));
}

#[test]
fn arithmetic_errors_have_the_typescript_messages() {
    assert_eq!(
        run_src("print 1 / 0", &[]).1,
        RunResult::Error(MonsoonError::new(1, "You can't divide by zero."))
    );
    assert_eq!(
        run_src("print \"a\" - 1", &[]).1,
        RunResult::Error(MonsoonError::new(1, "`-` only works with numbers."))
    );
    assert_eq!(
        run_src("x = \"a\"\nprint -x", &[]).1,
        RunResult::Error(MonsoonError::new(2, "`-` only works with numbers."))
    );
    assert_eq!(
        run_src("print \"a\" is more than 1", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`is more than` only works with numbers."
        ))
    );
}

#[test]
fn comparisons_and_contains() {
    let src = "print 0.1 + 0.2 is 0.3\nprint 2 is not 3\nprint 3 is at least 3\nprint 2 is at most 1\nprint 1 is less than 2\nprint \"Monsoon\" contains \"SOON\"\nprint (list 1, 2) contains 2";
    assert_eq!(
        output(src, &[]),
        shown(&["yes", "yes", "yes", "no", "yes", "yes", "yes"])
    );
}

#[test]
fn random_uses_the_hosts_random() {
    assert_eq!(
        output(
            "print random 3 to 9\nprint random item of list \"a\", \"b\"",
            &[]
        ),
        shown(&["3", "a"])
    );
}

#[test]
fn random_with_a_high_random_gives_the_top() {
    struct High;
    impl Host for High {
        fn show(&mut self, text: &str) {
            assert_eq!(text, "9, b");
        }
        fn ask(&mut self, _: &str) -> Option<String> {
            None
        }
        fn sleep(&mut self, _: f64) {}
        fn random(&mut self) -> f64 {
            0.999
        }
    }
    let program =
        compile("print list (random 3 to 9), (random item of list \"a\", \"b\")").unwrap();
    assert_eq!(run_program(&program, &mut High), RunResult::Finished);
}

#[test]
fn ask_shows_the_prompt_as_text_and_ask_alone_drops_the_answer() {
    let src = "ask 1 + 1\nx = ask list \"a\", 2\nprint x";
    assert_eq!(
        output(src, &["ok", " 42 "]),
        shown(&["? 2 → ok", "? a, 2 →  42 ", "42"])
    );
}

#[test]
fn answers_that_are_not_numbers_stay_text() {
    assert_eq!(
        output("x = ask \"?\"\nprint x + 1", &["1e3"]),
        shown(&["? ? → 1e3", "1e31"])
    );
}

#[test]
fn wait_needs_a_number_of_seconds() {
    assert_eq!(
        run_src("wait \"soon\" seconds", &[]).1,
        RunResult::Error(MonsoonError::new(
            1,
            "`wait` needs a number of seconds, like `wait 1 second`."
        ))
    );
}

#[test]
fn stop_inside_a_word_ends_the_whole_program() {
    let src = "to quit\n    print \"bye\"\n    stop\nquit\nprint \"after\"";
    assert_eq!(run_src(src, &[]), (shown(&["bye"]), RunResult::Finished));
}

#[test]
fn errors_stay_errors_and_finished_stays_finished() {
    let program = compile("print 1 / 0").unwrap();
    let mut vm = Vm::new(&program);
    let mut host = ScriptedHost::new(&[]);
    let want = MonsoonError::new(1, "You can't divide by zero.");
    assert!(matches!(vm.run(&mut host, 100), Step::Error(e) if e == want));
    assert!(matches!(vm.run(&mut host, 100), Step::Error(e) if e == want));

    let program = compile("print 1").unwrap();
    let mut vm = Vm::new(&program);
    assert!(matches!(vm.run(&mut host, 100), Step::Finished));
    assert!(matches!(vm.run(&mut host, 100), Step::Finished));
    assert_eq!(host.transcript, vec!["1"]);
}

#[test]
fn the_vm_pauses_for_ask_and_wait() {
    let program = compile("x = ask \"Name?\"\nwait 2 seconds\nprint \"Hi \" + x").unwrap();
    let mut vm = Vm::new(&program);
    let mut host = ScriptedHost::new(&[]);
    assert!(matches!(vm.run(&mut host, 100), Step::Ask(p) if p == "Name?"));
    vm.answer("Asha");
    assert!(matches!(vm.run(&mut host, 100), Step::Wait(s) if s == 2.0));
    assert!(matches!(vm.run(&mut host, 100), Step::Finished));
    assert_eq!(host.transcript, vec!["Hi Asha"]);
    assert!(host.slept.is_empty(), "Vm::run never sleeps itself");
}

#[test]
fn scripted_host_records_everything() {
    let mut host = ScriptedHost::new(&["one"]);
    host.show("hello");
    assert_eq!(host.ask("First?"), Some("one".to_string()));
    assert_eq!(host.ask("Second?"), None);
    host.sleep(1.5);
    assert_eq!(host.random(), 0.0);
    assert_eq!(host.transcript, vec!["hello", "? First? → one"]);
    assert_eq!(host.slept, vec![1.5]);
}

#[test]
fn errors_never_mention_rust() {
    for src in ["print 1 / 0", "to f\n    f\nf", "print item 0 of list"] {
        let RunResult::Error(e) = run_src(src, &[]).1 else {
            panic!("{src}")
        };
        assert_ne!(e.message, OUR_BUG, "{src}");
        assert!(!e.message.contains("panicked"), "{src}");
    }
}

#[test]
fn counting_where_adding_one_changes_nothing_keeps_going_like_typescript() {
    // 1e16 + 1 is 1e16 in a 64-bit float, so TypeScript's `n <= to` loop never ends.
    let src = "c = 0\nfor each n from 10000000000000000 to 10000000000000000\n    print n\n    c = c + 1\n    if c is 3\n        stop";
    assert_eq!(output(src, &[]), shown(&["10000000000000000"; 3]));
}

// ---- tasks for event blocks ----

mod tasks {
    use monsoon::bytecode::{Chunk, EventChunk, Op, Program, Slot, Trigger};
    use monsoon::errors::RUNAWAY;
    use monsoon::host::ScriptedHost;
    use monsoon::value::Value;
    use monsoon::vm::{Step, Vm};

    fn chunk(name: &str, code: Vec<Op>, constants: Vec<Value>) -> Chunk {
        let lines = vec![1; code.len()];
        Chunk {
            name: name.into(),
            params: vec![],
            code,
            lines,
            constants,
            local_names: vec![],
        }
    }

    fn program(main: Chunk, words: Vec<Chunk>, events: Vec<Chunk>, globals: usize) -> Program {
        Program {
            main,
            words,
            global_names: (0..globals).map(|i| format!("g{i}")).collect(),
            events: events
                .into_iter()
                .map(|chunk| EventChunk {
                    trigger: Trigger::Forever,
                    chunk,
                })
                .collect(),
            is_game: true,
            files: vec![],
            world: None,
        }
    }

    /// main sets global 0 to 0.
    fn main_sets_zero() -> Chunk {
        chunk(
            "main",
            vec![Op::Constant(0), Op::Set(Slot::Global(0)), Op::End],
            vec![Value::Number(0.0)],
        )
    }

    #[test]
    fn event_tasks_share_globals_and_pause_on_their_own() {
        // Adds 1 to global 0, waits 1 second, ends.
        let event = chunk(
            "event",
            vec![
                Op::Get(Slot::Global(0)),
                Op::Constant(0),
                Op::Plus,
                Op::Set(Slot::Global(0)),
                Op::Constant(0),
                Op::Wait,
                Op::EndEvent,
            ],
            vec![Value::Number(1.0)],
        );
        let p = program(main_sets_zero(), vec![], vec![event], 1);
        let mut vm = Vm::new(&p);
        let mut host = ScriptedHost::new(&[]);
        assert_eq!(vm.run(&mut host, 100), Step::Finished);
        let (t1, t2) = (vm.start_event(0, [None, None]), vm.start_event(0, [None, None]));
        assert_ne!(t1, t2);
        assert_eq!(vm.run_task(t1, &mut host, 100), Step::Wait(1.0));
        assert_eq!(vm.run_task(t2, &mut host, 100), Step::Wait(1.0));
        assert!(matches!(vm.global(0), Some(Value::Number(n)) if *n == 2.0));
        assert_eq!(vm.run_task(t1, &mut host, 100), Step::EventDone);
        assert_eq!(vm.run_task(t1, &mut host, 100), Step::EventDone);
        assert_eq!(vm.run_task(t2, &mut host, 100), Step::EventDone);
        assert_eq!(vm.run_task(99, &mut host, 100), Step::EventDone);
        assert!(!vm.stopped());
    }

    #[test]
    fn finished_event_tasks_are_not_kept() {
        let event = chunk("event", vec![Op::EndEvent], vec![]);
        let p = program(main_sets_zero(), vec![], vec![event], 1);
        let mut vm = Vm::new(&p);
        let mut host = ScriptedHost::new(&[]);
        let mut last = 0;
        for _ in 0..10_000 {
            last = vm.start_event(0, [None, None]);
            assert_eq!(vm.run_task(last, &mut host, 100), Step::EventDone);
        }
        assert_eq!(vm.live_tasks(), 1); // only main
        assert_eq!(vm.run_task(last, &mut host, 100), Step::EventDone);
        assert_eq!(vm.start_event(0, [None, None]), last + 1);
    }

    #[test]
    fn stop_in_an_event_finishes_every_task() {
        let event = chunk("event", vec![Op::Stop, Op::EndEvent], vec![]);
        let forever = chunk("other", vec![Op::Jump(0), Op::EndEvent], vec![]);
        let p = program(main_sets_zero(), vec![], vec![event, forever], 1);
        let mut vm = Vm::new(&p);
        let mut host = ScriptedHost::new(&[]);
        let (t, other) = (vm.start_event(0, [None, None]), vm.start_event(1, [None, None]));
        assert_eq!(vm.run_task(other, &mut host, 5), Step::SliceUsed);
        assert_eq!(vm.run_task(t, &mut host, 100), Step::Finished);
        assert!(vm.stopped());
        assert_eq!(vm.run_task(other, &mut host, 100), Step::Finished);
        assert_eq!(vm.run(&mut host, 100), Step::Finished);
    }

    #[test]
    fn an_error_in_an_event_is_the_error_for_every_task() {
        let event = chunk(
            "event",
            vec![Op::Get(Slot::Global(1)), Op::EndEvent],
            vec![],
        );
        let p = program(main_sets_zero(), vec![], vec![event], 2);
        let mut vm = Vm::new(&p);
        let mut host = ScriptedHost::new(&[]);
        let (a, b) = (vm.start_event(0, [None, None]), vm.start_event(0, [None, None]));
        let Step::Error(e) = vm.run_task(a, &mut host, 100) else {
            panic!("expected an error");
        };
        assert!(
            e.message.contains("`g1` doesn't have a value yet"),
            "{}",
            e.message
        );
        assert_eq!(vm.run_task(b, &mut host, 100), Step::Error(e.clone()));
        assert_eq!(vm.run(&mut host, 100), Step::Error(e));
    }

    #[test]
    fn runaway_recursion_is_counted_per_task() {
        // The word calls itself forever.
        let word = chunk("loop", vec![Op::Call(0, 0), Op::EndWord], vec![]);
        let event = chunk("event", vec![Op::Call(0, 0), Op::EndEvent], vec![]);
        let p = program(main_sets_zero(), vec![word], vec![event], 1);
        let mut vm = Vm::new(&p);
        let mut host = ScriptedHost::new(&[]);
        let t = vm.start_event(0, [None, None]);
        let step = loop {
            match vm.run_task(t, &mut host, 1000) {
                Step::SliceUsed => {}
                other => break other,
            }
        };
        assert!(matches!(step, Step::Error(e) if e.message == RUNAWAY));
    }
}
