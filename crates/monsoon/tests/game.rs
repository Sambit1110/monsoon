use monsoon::{ast::Key, compile::compile, engine::*, game::*};

fn with<F: FnOnce(&mut Game)>(src: &str, f: F) {
    let p = compile(src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    f(&mut g);
}
fn tick(g: &mut Game, dt: f64, keys: &[Key]) -> FrameOutput {
    g.frame(&FrameInput { dt, keys_down: keys.to_vec(), clicks: vec![] })
}
fn circle_x(out: &FrameOutput) -> f64 {
    out.draw.iter().find_map(|d| match d { DrawItem::Circle { x, .. } => Some(*x), _ => None }).unwrap()
}

#[test]
fn top_level_lines_run_in_the_first_frame() {
    with("ball = circle red\nmove ball right 2", |g| {
        let out = tick(g, 1.0 / 60.0, &[]);
        assert_eq!(circle_x(&out), 384.0);
        assert_eq!(out.state, GameState::Done);
    });
}
#[test]
fn forever_starts_after_the_top_level_lines() {
    with("ball = circle\nforever\n    move ball right 0.5", |g| {
        for _ in 0..3 { tick(g, 1.0 / 60.0, &[]); }
        assert_eq!(circle_x(&tick(g, 1.0 / 60.0, &[])), (12.0 - 0.5) * 32.0); // 10.5 + 3 × 0.5
    });
}
#[test]
fn a_held_key_fires_on_press_then_every_eighth_of_a_second() {
    with("n = 0\nwhen right key\n    n = n + 1\nforever\n    if n is 4\n        print \"four\"", |g| {
        tick(g, 0.0, &[]); // top level
        // Frames of 1/16 s: n is 1 at the press (frame 1), then 2, 3, 4 at frames 3, 5, 7.
        let mut first_four = None;
        for frame in 1..=8 {
            let out = tick(g, 0.0625, &[Key::Right]);
            if first_four.is_none() && out.printed.first().map(String::as_str) == Some("four") {
                first_four = Some(frame);
            }
        }
        assert_eq!(first_four, Some(7));
    });
}
#[test]
fn every_fires_on_its_seconds() {
    with("n = 0\nevery 1 second\n    n = n + 1\n    print n", |g| {
        tick(g, 0.0, &[]);
        let mut printed = vec![];
        for _ in 0..21 { printed.extend(tick(g, 0.1, &[]).printed); } // 2.1 s: dt is at most 0.1
        assert_eq!(printed, vec!["1", "2"]);
    });
}
#[test]
fn touching_fires_once_each_time_they_start_touching() {
    with("a = square at 5, 5\nb = square at 5, 5\nn = 0\nwhen a touches b\n    n = n + 1\n    print n", |g| {
        let mut printed = vec![];
        for _ in 0..4 { printed.extend(tick(g, 0.01, &[]).printed); }
        assert_eq!(printed, vec!["1"]);
    });
}
#[test]
fn a_click_on_a_shape_fires_its_event() {
    with("ball = circle\nwhen ball is clicked\n    print \"hit\"", |g| {
        tick(g, 0.0, &[]);
        let out = g.frame(&FrameInput { dt: 0.01, keys_down: vec![], clicks: vec![(320.0, 240.0)] });
        assert_eq!(out.printed, vec!["hit"]); // fired and ran in the click frame
        let miss = g.frame(&FrameInput { dt: 0.01, keys_down: vec![], clicks: vec![(5.0, 5.0)] });
        assert!(miss.printed.is_empty());
    });
}
#[test]
fn an_event_still_running_is_not_started_again() {
    with("n = 0\nwhen space key\n    wait 1 second\n    n = n + 1\n    print n", |g| {
        tick(g, 0.0, &[]);
        let mut printed = vec![];
        printed.extend(tick(g, 0.1, &[Key::Space]).printed);
        printed.extend(tick(g, 0.1, &[]).printed);
        printed.extend(tick(g, 0.1, &[Key::Space]).printed);
        for _ in 0..20 { printed.extend(tick(g, 0.1, &[]).printed); }
        assert_eq!(printed, vec!["1"]);
    });
}
#[test]
fn wait_pauses_only_its_own_block() {
    with("ball = circle\nwhen space key\n    wait 5 seconds\nforever\n    move ball right 0.1", |g| {
        tick(g, 0.0, &[]);
        tick(g, 0.1, &[Key::Space]);
        let x = circle_x(&tick(g, 0.1, &[]));
        assert!(x > 320.0); // forever kept moving the ball while the space block waits
    });
}
#[test]
fn names_set_in_one_event_are_seen_by_others() {
    with("when space key\n    found = yes\nwhen q key\n    print found", |g| {
        tick(g, 0.0, &[]);
        tick(g, 0.1, &[Key::Space]);
        tick(g, 0.1, &[]);
        assert_eq!(tick(g, 0.1, &[Key::Letter('q')]).printed, vec!["yes"]);
    });
}
#[test]
fn print_shows_on_screen_for_three_seconds() {
    with("print \"hello\"\nforever\n    wait 1 second", |g| {
        let out = tick(g, 0.0, &[]);
        assert_eq!(out.printed, vec!["hello"]);
        assert!(out.draw.contains(&DrawItem::Messages(vec!["hello".into()])));
        for _ in 0..31 { tick(g, 0.1, &[]); }
        assert!(!tick(g, 0.1, &[]).draw.iter().any(|d| matches!(d, DrawItem::Messages(_))));
    });
}
#[test]
fn stop_freezes_the_game_with_a_banner() {
    with("when space key\n    stop", |g| {
        tick(g, 0.0, &[]);
        let out = tick(g, 0.1, &[Key::Space]);
        assert_eq!(out.state, GameState::Stopped);
        assert_eq!(out.draw.last(), Some(&DrawItem::Banner("The game has ended. Press Esc to close.".into())));
    });
}
#[test]
fn removed_shapes_never_touch_and_moving_one_is_an_error() {
    with("star = circle at 5, 5\nplayer = circle at 5, 5\nremove star\nwhen star touches player\n    print \"touch\"\nwhen space key\n    move star left 1", |g| {
        let mut printed = vec![];
        for _ in 0..3 { printed.extend(tick(g, 0.1, &[]).printed); }
        assert!(printed.is_empty());
        let out = tick(g, 0.1, &[Key::Space]);
        match out.state { GameState::Failed(e) => assert_eq!((e.line, e.message.as_str()), (7, "That circle has been removed from the game.")), s => panic!("{s:?}") }
        assert!(matches!(out.draw.last(), Some(DrawItem::ErrorBox(t)) if t.starts_with("Line 7: That circle")));
    });
}
#[test]
fn an_endless_top_level_loop_keeps_frames_coming() {
    with("ball = circle\nn = 0\nrepeat until n is -1\n    n = n + 1", |g| {
        for _ in 0..3 {
            let out = tick(g, 0.1, &[]);
            assert_eq!(out.state, GameState::Running);
            assert!(out.draw.iter().any(|d| matches!(d, DrawItem::Circle { .. })));
        }
    });
}

// ---- extra rules from the brief ----

#[test]
fn a_finished_game_keeps_its_picture_and_state() {
    with("print \"hi\"\nball = circle", |g| {
        let first = tick(g, 0.1, &[]);
        assert_eq!(first.state, GameState::Done);
        let later = tick(g, 5.0, &[Key::Space]);
        assert_eq!(later.state, GameState::Done);
        assert_eq!(later.draw, first.draw);
        assert!(later.printed.is_empty());
    });
}
#[test]
fn a_frozen_game_runs_nothing_more() {
    with("n = 0\nwhen space key\n    stop\nforever\n    n = n + 1\n    print n", |g| {
        tick(g, 0.0, &[]);
        let stopped = tick(g, 0.1, &[Key::Space]);
        assert_eq!(stopped.state, GameState::Stopped);
        let later = tick(g, 0.1, &[]);
        assert_eq!(later.state, GameState::Stopped);
        assert!(later.printed.is_empty());
        assert_eq!(later.draw, stopped.draw);
    });
}
#[test]
fn only_the_latest_three_lines_show_on_screen() {
    with("print 1\nprint 2\nprint 3\nprint 4\nforever\n    wait 1 second", |g| {
        let out = tick(g, 0.0, &[]);
        assert_eq!(out.printed, vec!["1", "2", "3", "4"]);
        assert!(out.draw.contains(&DrawItem::Messages(vec!["2".into(), "3".into(), "4".into()])));
    });
}
#[test]
fn frame_time_is_clamped() {
    with("n = 0\nevery 1 second\n    n = n + 1\n    print n", |g| {
        tick(g, 0.0, &[]);
        // A huge dt counts as 0.1 s, so nine frames are only 0.9 s.
        for _ in 0..9 { assert!(tick(g, 100.0, &[]).printed.is_empty()); }
        // A negative dt counts as 0, however many there are.
        for _ in 0..5 { assert!(tick(g, -5.0, &[]).printed.is_empty()); }
        let mut printed = vec![];
        for _ in 0..3 { printed.extend(tick(g, 100.0, &[]).printed); }
        assert_eq!(printed, vec!["1"]);
    });
}
#[test]
fn one_click_fires_every_event_whose_subject_holds_the_shape() {
    with("a = circle\nb = a\nwhen a is clicked\n    print \"a\"\nwhen b is clicked\n    print \"b\"", |g| {
        tick(g, 0.0, &[]);
        let out = g.frame(&FrameInput { dt: 0.01, keys_down: vec![], clicks: vec![(320.0, 240.0)] });
        assert_eq!(out.printed, vec!["a", "b"]);
    });
}
#[test]
fn touching_the_edge_fires_when_it_starts() {
    with("ball = circle at 1, 5\nwhen ball touches edge\n    print \"edge\"", |g| {
        let mut printed = vec![];
        for _ in 0..3 { printed.extend(tick(g, 0.01, &[]).printed); }
        assert_eq!(printed, vec!["edge"]);
    });
}
#[test]
fn the_print_log_stays_small_in_a_long_game() {
    with("forever\n    print \"tick\"", |g| {
        tick(g, 0.0, &[]);
        for _ in 0..1000 {
            let out = tick(g, 0.016, &[]);
            assert!(g.log_len() <= 3);
            let shown = out.draw.iter().find_map(|d| match d { DrawItem::Messages(m) => Some(m.len()), _ => None });
            assert!(shown.unwrap() <= 3);
        }
    });
}

fn run_frames(src: &str, frames: usize) -> FrameOutput {
    let p = compile(src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let mut out = tick(&mut g, 1.0 / 60.0, &[]);
    for _ in 0..frames {
        out = tick(&mut g, 1.0 / 60.0, &[]);
    }
    out
}
const TOO_BIG_TEXT: &str = "This number got too big for Monsoon to work with.";

fn huge() -> String { format!("1{}", "0".repeat(308)) }

// Changed for worlds: a thing can no longer pass the world's edges, so a position never runs away
// to infinity. The huge moves now stop at the edge and the game keeps running.
#[test]
fn a_position_that_runs_away_stops_at_the_edge_not_a_panic() {
    let src = format!("ball = circle red\nforever\n    move ball right {0}", huge());
    assert_eq!(run_frames(&src, 5).state, GameState::Running);
}
#[test]
fn moving_after_a_huge_position_never_panics_the_driver() {
    let src = format!("b = circle red\nb2 = square red\nwhen b touches b2\n    print 1\nforever\n    move b right {0}\n    move b2 left x of b", huge());
    assert_eq!(run_frames(&src, 5).state, GameState::Running);
}
#[test]
fn moving_or_setting_past_the_biggest_number_is_too_big() {
    let h = huge();
    // Changed for worlds: moves and jumps stop at the world's edges, so they no longer run out of
    // numbers. Only a number that is itself too big (here `{h} * 10`) is still an error.
    for line in [
        format!("move b right {h}\nmove b right {h}"),
        format!("move b down {h}\nmove b down {h}"),
        format!("x of b = {h}\nx of b = x of b + {h}"),
        format!("move b to {h}, 1\nmove b right {h}"),
    ] {
        assert!(!matches!(run_frames(&format!("b = circle red\n{line}"), 1).state, GameState::Failed(_)), "{line}");
    }
    for line in [
        format!("move b right {h} * 10"),
        format!("x of b = {h} * 10"),
        format!("move b to {h} * 10, 1"),
    ] {
        match run_frames(&format!("b = circle red\n{line}"), 1).state {
            GameState::Failed(e) => assert_eq!(e.message, TOO_BIG_TEXT, "{line}"),
            s => panic!("{line}: {s:?}"),
        }
    }
}

#[test]
fn a_finished_game_still_fades_its_printed_lines() {
    with("print \"bye\"\nball = circle", |g| {
        let first = tick(g, 0.0, &[]);
        assert_eq!(first.state, GameState::Done);
        assert!(first.draw.contains(&DrawItem::Messages(vec!["bye".into()])));
        let mut last = first;
        for _ in 0..31 { last = tick(g, 0.1, &[]); }
        assert_eq!(last.state, GameState::Done);
        assert!(!last.draw.iter().any(|d| matches!(d, DrawItem::Messages(_))));
        assert!(last.printed.is_empty());
    });
}
#[test]
fn a_shape_pushed_to_infinity_and_back_never_panics_the_touch_check() {
    let h = huge();
    let src = format!("b = circle red\nc = square red\nwhen b touches c\n    print 1\nforever\n    move b right {h}\n    move b right {h}\n    move b left x of b\n    move c left x of b");
    assert_eq!(run_frames(&src, 3).state, GameState::Running);
}
