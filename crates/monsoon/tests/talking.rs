//! Talking: `say`, `when … talks to`, facing, and a game that freezes while a box is up.

use monsoon::{
    ast::Key,
    bytecode::Program,
    compile::compile,
    engine::{DrawItem, Facing, GroupId, ThingId},
    errors::{
        CHOOSE_FEW, CHOOSE_IN_TEXT, CHOOSE_LIST_SIZE, CHOOSE_MANY, CHOOSE_WHERE, SAY_IN_TEXT, SAY_WHAT, TALKS_SHAPE,
    },
    talk::choice_button,
    game::{FrameInput, FrameOutput, Game, GameState},
};

const DT: f64 = 1.0 / 16.0;

fn build(src: &str) -> Program {
    compile(src).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.message))
}

fn err(src: &str) -> (usize, String) {
    let e = compile(src).expect_err("should not compile");
    assert!(e.try_instead.is_none(), "unexpected Try line: {:?}", e.try_instead);
    (e.line, e.message)
}

/// A game with its first frame done (dt 0), so the top-level lines have run.
fn start(p: &Program) -> Game<'_> {
    let mut g = Game::new(p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    g
}

fn frame(g: &mut Game, keys: &[Key]) -> FrameOutput {
    let out = g.frame(&FrameInput { dt: DT, keys_down: keys.to_vec(), clicks: vec![] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    out
}

fn click(g: &mut Game, keys: &[Key]) -> FrameOutput {
    let out = g.frame(&FrameInput { dt: DT, keys_down: keys.to_vec(), clicks: vec![(5.0, 5.0)] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    out
}

/// The speech box in a frame's draw list: (name, text).
fn speech(out: &FrameOutput) -> Option<(Option<String>, String)> {
    out.draw.iter().find_map(|d| match d {
        DrawItem::Speech { name, text } => Some((name.clone(), text.clone())),
        _ => None,
    })
}

fn speeches(out: &FrameOutput) -> usize {
    out.draw.iter().filter(|d| matches!(d, DrawItem::Speech { .. })).count()
}

fn said(name: Option<&str>, text: &str) -> Option<(Option<String>, String)> {
    Some((name.map(String::from), text.to_string()))
}

fn messages(out: &FrameOutput) -> Option<Vec<String>> {
    out.draw.iter().find_map(|d| match d {
        DrawItem::Messages(m) => Some(m.clone()),
        _ => None,
    })
}

fn hero(g: &Game) -> ThingId {
    g.engine().hero().expect("a hero")
}

fn pos(g: &Game, id: ThingId) -> (f64, f64) {
    let t = g.engine().thing(id);
    (t.x, t.y)
}

/// The first member of the group with this name (the slime, the old man).
fn first_of(g: &Game, name: &str) -> ThingId {
    let e = g.engine();
    let group = (0..e.group_count() as u32).map(GroupId).find(|&id| e.group_name(id) == name).expect("the group");
    e.members(group)[0]
}

const LEGEND: &str = "@ is hero, picture knight\no is old_man, solid\nT is tree, solid\ns is slime\nv is villager\n";

/// A world made of `rows`, where the hero can't walk: pressing an arrow key only turns them.
fn talk_src(rows: &str, rest: &str) -> String {
    format!("{LEGEND}world\n{rows}speed of hero = 0\nhero moves with arrow keys\n{rest}")
}

const OLD_MAN: &str = "    TTTTTT\n    T@o..T\n    TTTTTT\n";
const HELLO_BYE: &str = "when hero talks to old_man\n    say \"Hello\"\n    say \"Bye\"\n";

#[test]
fn talking_to_the_old_man_shows_his_line() {
    let p = build(&talk_src(OLD_MAN, HELLO_BYE));
    let mut g = start(&p);
    frame(&mut g, &[Key::Right]);
    assert_eq!(g.engine().thing(hero(&g)).facing, Facing::Right);
    frame(&mut g, &[]);
    let out = frame(&mut g, &[Key::Space]);
    assert_eq!(out.draw.last(), Some(&DrawItem::Speech { name: Some("old man".into()), text: "Hello".into() }));
    let next = frame(&mut g, &[Key::Space]);
    assert_eq!(next.draw.last(), Some(&DrawItem::Speech { name: Some("old man".into()), text: "Hello".into() }));
}

#[test]
fn space_neither_skips_nor_restarts_a_talk() {
    let p = build(&talk_src(OLD_MAN, HELLO_BYE));
    let mut g = start(&p);
    frame(&mut g, &[Key::Right]);
    frame(&mut g, &[]);
    for _ in 0..10 {
        assert_eq!(speech(&frame(&mut g, &[Key::Space])), said(Some("old man"), "Hello"));
    }
    assert_eq!(speech(&frame(&mut g, &[])), said(Some("old man"), "Hello"));
    for _ in 0..10 {
        assert_eq!(speech(&frame(&mut g, &[Key::Space])), said(Some("old man"), "Bye"));
    }
    assert_eq!(speech(&frame(&mut g, &[])), said(Some("old man"), "Bye"));
    assert_eq!(speech(&frame(&mut g, &[Key::Space])), None);
    for _ in 0..10 {
        assert_eq!(speech(&frame(&mut g, &[Key::Space])), None);
    }
    // A new press starts the talk again.
    frame(&mut g, &[]);
    assert_eq!(speech(&frame(&mut g, &[Key::Space])), said(Some("old man"), "Hello"));
}

/// Does pressing space (after turning with `turn`, if any) open a box?
fn talks(rows: &str, turn: Option<Key>) -> bool {
    let p = build(&talk_src(rows, "when hero talks to old_man\n    say \"Hello\"\n"));
    let mut g = start(&p);
    if let Some(k) = turn {
        frame(&mut g, &[k]);
        frame(&mut g, &[]);
    }
    speech(&frame(&mut g, &[Key::Space])).is_some()
}

#[test]
fn talks_to_needs_next_to_and_facing() {
    // Next to and facing: right, and down (everyone starts facing down).
    assert!(talks(OLD_MAN, Some(Key::Right)));
    assert!(talks("    TTTT\n    T@.T\n    To.T\n    TTTT\n", None));
    // Facing away.
    assert!(!talks(OLD_MAN, Some(Key::Left)));
    assert!(!talks(OLD_MAN, None));
    // Two tiles away.
    assert!(!talks("    TTTTTT\n    T@.o.T\n    TTTTTT\n", Some(Key::Right)));
    // Level with the hero's row, but a whole tile across.
    assert!(!talks("    TTTTT\n    T@..T\n    T.o.T\n    TTTTT\n", Some(Key::Right)));
}

#[test]
fn nearest_one_talks() {
    let rows = "    TTTTTT\n    T@v..T\n    T....T\n    TTTTTT\n";
    let rest = "add villager at 2.8, 2.5\nwhen hero talks to a villager\n    say x of that villager\n";
    let p = build(&talk_src(rows, rest));
    let mut g = start(&p);
    frame(&mut g, &[Key::Right]);
    frame(&mut g, &[]);
    let out = frame(&mut g, &[Key::Space]);
    assert_eq!(speeches(&out), 1);
    assert_eq!(speech(&out), said(Some("villager"), "2.8"));
    frame(&mut g, &[]);
    assert_eq!(speech(&frame(&mut g, &[Key::Space])), None);
    for _ in 0..5 {
        assert_eq!(speech(&frame(&mut g, &[])), None);
    }
}

#[test]
fn the_game_freezes_while_a_box_is_up() {
    let rows = "    TTTTTTTTTTTT\n    T@o.......sT\n    TTTTTTTTTTTT\n";
    let rest = "slime chases hero\nn = 0\nevery 0.5 seconds\n    n = n + 1\n    print n\nforever\n    wait 1 second\n    print \"tick\"\nwhen hero talks to old_man\n    say \"Hello\"\n";
    let p = build(&talk_src(rows, rest));
    // `a` talks; `b` is the same game where nobody talks.
    let mut a = start(&p);
    let mut b = start(&p);
    let slime = first_of(&a, "slime");
    for _ in 0..13 {
        assert_eq!(frame(&mut a, &[Key::Right]), frame(&mut b, &[Key::Right]));
    }
    let up = frame(&mut a, &[Key::Space]);
    let b_up = frame(&mut b, &[]);
    assert_eq!(speech(&up), said(Some("old man"), "Hello"));
    assert_eq!(up.printed, b_up.printed);
    assert!(messages(&up).is_some());
    let frozen_at = pos(&a, slime);
    // 3 seconds with the box up: long enough for every timer, wait and printed line.
    for _ in 0..48 {
        let out = frame(&mut a, &[]);
        assert!(out.printed.is_empty());
        assert_eq!(out.draw, up.draw);
        assert_eq!(pos(&a, slime), frozen_at);
    }
    let closed = click(&mut a, &[]);
    assert_eq!(speech(&closed), None);
    assert!(closed.printed.is_empty());
    assert_eq!(messages(&closed), messages(&up));
    assert_eq!(pos(&a, slime), frozen_at);
    // Then everything carries on from where it was, as if the box had never been up.
    let mut b_slime = pos(&b, slime);
    for _ in 0..60 {
        let (out, b_out) = (frame(&mut a, &[]), frame(&mut b, &[]));
        assert_eq!(out.printed, b_out.printed);
        assert_eq!(messages(&out), messages(&b_out));
        // The slime lost the one step of the frame the box went up.
        assert_eq!(pos(&a, slime), b_slime);
        b_slime = pos(&b, slime);
    }
    assert_ne!(pos(&a, slime), frozen_at);
}

#[test]
fn one_box_at_a_time() {
    // The pest touches the hero from the start; the old man is below, and the hero faces down.
    let rows = "    TTTTTTTTTT\n    T@......sT\n    To.......T\n    TTTTTTTTTT\n";
    let rest = "slime chases hero\npest = square green at 2.2, 2\nwhen hero touches pest\n    say \"Ouch\"\nwhen hero talks to old_man\n    say \"Hello\"\n";
    let p = build(&talk_src(rows, rest));
    let mut g = start(&p);
    let slime = first_of(&g, "slime");
    let still = pos(&g, slime);
    let out = frame(&mut g, &[Key::Space]);
    assert_eq!(speeches(&out), 1);
    assert_eq!(speech(&out), said(None, "Ouch"));
    for _ in 0..5 {
        assert_eq!(speech(&frame(&mut g, &[])), said(None, "Ouch"));
    }
    // Closing the first box shows the second at once, and nothing has moved.
    let out = frame(&mut g, &[Key::Space]);
    assert_eq!(speeches(&out), 1);
    assert_eq!(speech(&out), said(Some("old man"), "Hello"));
    assert_eq!(pos(&g, slime), still);
    frame(&mut g, &[]);
    assert_eq!(pos(&g, slime), still);
    assert_eq!(speech(&frame(&mut g, &[Key::Space])), None);
    assert_eq!(pos(&g, slime), still);
    frame(&mut g, &[]);
    assert_ne!(pos(&g, slime), still);
}

#[test]
fn keys_held_through_a_box_are_swallowed() {
    let rows = "    TTTTTTTTT\n    T...@o..T\n    TTTTTTTTT\n";
    let src = format!(
        "{LEGEND}world\n{rows}hero moves with arrow keys\nwhen left key\n    print \"left\"\nwhen hero talks to old_man\n    say \"Hello\"\n"
    );
    let p = build(&src);
    let mut g = start(&p);
    frame(&mut g, &[Key::Right]);
    frame(&mut g, &[]);
    let h = hero(&g);
    let x = pos(&g, h).0;
    assert!(speech(&frame(&mut g, &[Key::Space])).is_some());
    for _ in 0..5 {
        let out = frame(&mut g, &[Key::Left]);
        assert!(out.printed.is_empty());
        assert!(speech(&out).is_some());
        assert_eq!(pos(&g, h).0, x);
    }
    let out = click(&mut g, &[Key::Left]);
    assert_eq!(speech(&out), None);
    assert!(out.printed.is_empty());
    assert_eq!(pos(&g, h).0, x);
    // Walking starts at once; `when left key` waits for a new press.
    let out = frame(&mut g, &[Key::Left]);
    assert!(out.printed.is_empty());
    assert!(pos(&g, h).0 < x);
    for _ in 0..5 {
        assert!(frame(&mut g, &[Key::Left]).printed.is_empty());
    }
    frame(&mut g, &[]);
    assert_eq!(frame(&mut g, &[Key::Left]).printed, ["left"]);
}

#[test]
fn a_key_released_during_a_box_fires_on_the_next_tap() {
    // Left is held as the box goes up, let go while it is up, then tapped once after it closes.
    // Whenever the box went up in left's repeat timing, the tap fires `when left key` at once.
    let src = talk_src(OLD_MAN, "when left key\n    print \"left\"\nwhen space key\n    say \"Hi\"\n");
    let p = build(&src);
    for held in 1..=4 {
        let mut g = start(&p);
        for _ in 0..held {
            frame(&mut g, &[Key::Left]);
        }
        assert!(speech(&frame(&mut g, &[Key::Left, Key::Space])).is_some());
        frame(&mut g, &[]);
        assert_eq!(speech(&click(&mut g, &[])), None);
        assert_eq!(frame(&mut g, &[Key::Left]).printed, ["left"], "after holding left {held} frames");
    }
}

#[test]
fn a_click_closes_a_speech_box() {
    let p = build(&talk_src(OLD_MAN, HELLO_BYE));
    let mut g = start(&p);
    frame(&mut g, &[Key::Right]);
    frame(&mut g, &[]);
    assert_eq!(speech(&frame(&mut g, &[Key::Space])), said(Some("old man"), "Hello"));
    assert_eq!(speech(&click(&mut g, &[Key::Space])), said(Some("old man"), "Bye"));
    assert_eq!(speech(&click(&mut g, &[])), None);
}

#[test]
fn say_outside_talks_has_no_name() {
    let src = "hero = square at 5, 5\npest = square at 5, 5\nwhen hero touches pest\n    say \"Ouch\"\n";
    let p = build(src);
    let mut g = start(&p);
    let out = frame(&mut g, &[]);
    assert_eq!(out.draw.last(), Some(&DrawItem::Speech { name: None, text: "Ouch".into() }));
}

#[test]
fn facing_follows_movement() {
    let rows = "    TTTTTTTTTT\n    T........T\n    T...@...sT\n    TTTTTTTTTT\n";
    let rest = "slime chases hero\nwhen m key\n    move hero to 3, 2\nwhen k key\n    move hero left 1\nwhen j key\n    x of hero = 6\n";
    let src = format!("{LEGEND}world\n{rows}hero moves with arrow keys\n{rest}");
    let p = build(&src);
    let mut g = start(&p);
    let h = hero(&g);
    let slime = first_of(&g, "slime");
    let facing = |g: &Game, id: ThingId| g.engine().thing(id).facing;
    assert_eq!(facing(&g, h), Facing::Down);
    frame(&mut g, &[Key::Up]);
    assert_eq!(facing(&g, h), Facing::Up);
    frame(&mut g, &[Key::Up, Key::Right]);
    assert_eq!(facing(&g, h), Facing::Right);
    assert_eq!(facing(&g, slime), Facing::Left);
    // Blocked by the trees below, but still turning to face them.
    let before = pos(&g, h);
    for _ in 0..3 {
        frame(&mut g, &[Key::Down]);
    }
    let after = pos(&g, h);
    frame(&mut g, &[Key::Down]);
    assert_eq!(pos(&g, h), after);
    assert_ne!(before, after);
    assert_eq!(facing(&g, h), Facing::Down);
    // Jumps keep the facing.
    frame(&mut g, &[Key::Letter('m')]);
    assert_eq!(pos(&g, h), (3.0, 2.0));
    assert_eq!(facing(&g, h), Facing::Down);
    frame(&mut g, &[]);
    frame(&mut g, &[Key::Letter('j')]);
    assert_eq!(pos(&g, h).0, 6.0);
    assert_eq!(facing(&g, h), Facing::Down);
    // Other moves face the way they went.
    frame(&mut g, &[Key::Letter('k')]);
    assert_eq!(pos(&g, h).0, 5.0);
    assert_eq!(facing(&g, h), Facing::Left);
}

#[test]
fn say_messages() {
    assert_eq!(err("hero = square\nsay\n"), (2, SAY_WHAT.into()));
    assert_eq!(err("say \"hi\"\n"), (1, SAY_IN_TEXT.into()));
    assert_eq!(
        err("hero = square\nold_man = square\nwhen hero talks old_man\n    say \"hi\"\n"),
        (3, TALKS_SHAPE.into())
    );
    assert_eq!(err("hero = square\nwhen hero talks to\n    say \"hi\"\n"), (2, TALKS_SHAPE.into()));
    assert!(compile(&format!("{LEGEND}world\n    @o\nwhen hero talks to old_man\n    move that old_man left 1\n    move that hero right 1\n")).is_ok());
    assert_eq!(
        SAY_WHAT,
        "`say` needs something to say, like `say \"Hello!\"`."
    );
    assert_eq!(SAY_IN_TEXT, "`say` works in games. In a text program, use `print`.");
    assert_eq!(TALKS_SHAPE, "A `talks to` line looks like `when hero talks to old_man`.");
}

#[test]
fn a_talk_starts_with_an_article_too() {
    let rows = "    TTTTTT\n    T@v..T\n    TTTTTT\n";
    let p = build(&talk_src(rows, "when a hero talks to a villager\n    say \"Hi\"\n"));
    let mut g = start(&p);
    frame(&mut g, &[Key::Right]);
    frame(&mut g, &[]);
    assert_eq!(speech(&frame(&mut g, &[Key::Space])), said(Some("villager"), "Hi"));
}

/// The choice box in a frame's draw list: (name, text, options, selected).
type Choices = (Option<String>, Option<String>, Vec<String>, usize);

fn choices(out: &FrameOutput) -> Option<Choices> {
    out.draw.iter().find_map(|d| match d {
        DrawItem::Choices { name, text, options, selected } => {
            Some((name.clone(), text.clone(), options.clone(), *selected))
        }
        _ => None,
    })
}

fn picked(g: &mut Game) -> FrameOutput {
    frame(g, &[Key::Space])
}

/// A game where talking to the old man puts up `block`'s choice box (hero faces right).
fn choosing(block: &str) -> Program {
    build(&talk_src(OLD_MAN, &format!("when hero talks to old_man\n{block}")))
}

/// Opens the box: turn right, let go, press space.
fn open_box(g: &mut Game) -> FrameOutput {
    frame(g, &[Key::Right]);
    frame(g, &[]);
    frame(g, &[Key::Space])
}

const SWORD: &str = "    answer = choose \"Give me a sword\", \"Bye\"\n    print answer\n";

#[test]
fn choose_gives_back_the_picked_text() {
    let p = choosing(SWORD);
    let mut g = start(&p);
    let up = open_box(&mut g);
    let (name, text, options, selected) = choices(&up).expect("a choice box");
    assert_eq!((name.as_deref(), text, selected), (Some("old man"), None, 0));
    assert_eq!(options, vec!["Give me a sword".to_string(), "Bye".to_string()]);
    frame(&mut g, &[]);
    assert_eq!(choices(&frame(&mut g, &[Key::Down])).unwrap().3, 1);
    frame(&mut g, &[]);
    let done = picked(&mut g);
    assert!(choices(&done).is_none());
    assert_eq!(done.printed, vec!["Bye".to_string()]);
}

#[test]
fn space_that_opens_a_choice_box_does_not_pick() {
    let p = choosing(SWORD);
    let mut g = start(&p);
    open_box(&mut g);
    for _ in 0..5 {
        assert!(choices(&frame(&mut g, &[Key::Space])).is_some());
    }
    // Space released and pressed again picks the first one.
    frame(&mut g, &[]);
    assert_eq!(picked(&mut g).printed, vec!["Give me a sword".to_string()]);
}

#[test]
fn choose_keeps_the_last_said_text() {
    let p = choosing("    say \"Hi\"\n    say \"The cave is dangerous.\"\n    answer = choose \"Go on\", \"Stay\"\n");
    let mut g = start(&p);
    let up = open_box(&mut g);
    assert_eq!(speech(&up), said(Some("old man"), "Hi"));
    frame(&mut g, &[]);
    assert_eq!(speech(&picked(&mut g)), said(Some("old man"), "The cave is dangerous."));
    frame(&mut g, &[]);
    let (name, text, options, _) = choices(&picked(&mut g)).expect("a choice box");
    assert_eq!(name.as_deref(), Some("old man"));
    assert_eq!(text.as_deref(), Some("The cave is dangerous."));
    assert_eq!(options.len(), 2);
}

#[test]
fn selection_does_not_wrap() {
    let p = choosing("    answer = choose \"a\", \"b\", \"c\"\n    print answer\n");
    let mut g = start(&p);
    open_box(&mut g);
    let selected = |g: &mut Game, k: &[Key]| choices(&frame(g, k)).unwrap().3;
    assert_eq!(selected(&mut g, &[Key::Up]), 0);
    frame(&mut g, &[]);
    // Holding down for 30 frames moves only once.
    for _ in 0..30 {
        assert_eq!(selected(&mut g, &[Key::Down]), 1);
    }
    frame(&mut g, &[]);
    assert_eq!(selected(&mut g, &[Key::Down]), 2);
    frame(&mut g, &[]);
    assert_eq!(selected(&mut g, &[Key::Down]), 2);
    frame(&mut g, &[]);
    assert_eq!(picked(&mut g).printed, vec!["c".to_string()]);
}

#[test]
fn up_goes_back_one() {
    let p = choosing("    answer = choose \"a\", \"b\", \"c\"\n    print answer\n");
    let mut g = start(&p);
    open_box(&mut g);
    for k in [Key::Down, Key::Down, Key::Up] {
        frame(&mut g, &[]);
        frame(&mut g, &[k]);
    }
    frame(&mut g, &[]);
    assert_eq!(picked(&mut g).printed, vec!["b".to_string()]);
}

#[test]
fn clicking_a_button_picks_it() {
    let p = choosing("    answer = choose \"a\", \"b\", \"c\"\n    print answer\n");
    let mut g = start(&p);
    open_box(&mut g);
    let click_at = |g: &mut Game, x: f64, y: f64| {
        g.frame(&FrameInput { dt: DT, keys_down: vec![], clicks: vec![(x, y)] })
    };
    // A click outside every button does nothing.
    assert!(choices(&click_at(&mut g, 20.0, 20.0)).is_some());
    let (bx, by, bw, bh) = choice_button(1, 3);
    let out = click_at(&mut g, bx + bw / 2.0, by + bh / 2.0);
    assert!(choices(&out).is_none());
    assert_eq!(out.printed, vec!["b".to_string()]);
}

#[test]
fn choose_from_a_list() {
    let p = choosing("    answer = choose list 1, 2, 3\n    print answer + 1\n");
    let mut g = start(&p);
    let up = open_box(&mut g);
    assert_eq!(choices(&up).unwrap().2, vec!["1".to_string(), "2".to_string(), "3".to_string()]);
    for _ in 0..2 {
        frame(&mut g, &[]);
        frame(&mut g, &[Key::Down]);
    }
    frame(&mut g, &[]);
    // The number stays a number: 3 + 1.
    assert_eq!(picked(&mut g).printed, vec!["4".to_string()]);
}

#[test]
fn the_game_freezes_while_choosing() {
    let rows = "    TTTTTTTTTTTT\n    T@o.......sT\n    TTTTTTTTTTTT\n";
    let rest = "slime chases hero\nforever\n    wait 1 second\n    print \"tick\"\nwhen hero talks to old_man\n    answer = choose \"a\", \"b\"\n    print answer\n";
    let p = build(&talk_src(rows, rest));
    let mut g = start(&p);
    let slime = first_of(&g, "slime");
    frame(&mut g, &[Key::Right]);
    frame(&mut g, &[]);
    let up = frame(&mut g, &[Key::Space]);
    assert!(choices(&up).is_some());
    let frozen_at = pos(&g, slime);
    for _ in 0..48 {
        let out = frame(&mut g, &[]);
        assert!(out.printed.is_empty());
        assert_eq!(out.draw, up.draw);
        assert_eq!(pos(&g, slime), frozen_at);
    }
    let out = picked(&mut g);
    assert_eq!(out.printed, vec!["a".to_string()]);
    assert_eq!(pos(&g, slime), frozen_at);
}

#[test]
fn choose_messages() {
    let game = "hero = square\n";
    assert_eq!(err(&format!("{game}answer = choose \"Yes\"\n")), (2, CHOOSE_FEW.into()));
    assert_eq!(
        err(&format!("{game}answer = choose 1, 2, 3, 4, 5, 6, 7\n")),
        (2, CHOOSE_MANY.into())
    );
    assert!(compile(&format!("{game}answer = choose 1, 2, 3, 4, 5, 6\n")).is_ok());
    assert_eq!(err(&format!("{game}print choose \"a\", \"b\"\n")), (2, CHOOSE_WHERE.into()));
    assert_eq!(err(&format!("{game}choose \"a\", \"b\"\n")), (2, CHOOSE_WHERE.into()));
    assert_eq!(err("answer = choose \"a\", \"b\"\n"), (1, CHOOSE_IN_TEXT.into()));
    assert_eq!(CHOOSE_IN_TEXT, "`choose` works in games. In a text program, use `ask`.");
    assert_eq!(
        CHOOSE_WHERE,
        "`choose` goes on the right of `=`, like `answer = choose \"Yes\", \"No\"`."
    );
    assert_eq!(
        CHOOSE_FEW,
        "`choose` needs at least 2 choices, like `choose \"Yes\", \"No\"`, or a list of them."
    );
    assert_eq!(CHOOSE_MANY, "`choose` can show at most 6 choices.");
    assert_eq!(CHOOSE_LIST_SIZE, "`choose` needs 2 to 6 choices, but the list has {n}.");
}

fn run_error(src: &str) -> (usize, String) {
    let p = build(src);
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    match out.state {
        GameState::Failed(e) => (e.line, e.message),
        other => panic!("expected a runtime error, got {other:?}"),
    }
}

#[test]
fn choose_runtime_errors() {
    assert_eq!(
        run_error("hero = square\nanswer = choose list 1\n"),
        (2, "`choose` needs 2 to 6 choices, but the list has 1.".to_string())
    );
    assert_eq!(
        run_error("hero = square\nanswer = choose list 1, 2, 3, 4, 5, 6, 7\n"),
        (2, "`choose` needs 2 to 6 choices, but the list has 7.".to_string())
    );
    assert_eq!(run_error("hero = square\nx = 5\nanswer = choose x\n"), (3, CHOOSE_FEW.to_string()));
}
