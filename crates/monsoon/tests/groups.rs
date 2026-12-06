//! Legend groups as values: `a`, `that`, `add … at`, and one run per pair.

use monsoon::{
    ast::Key,
    bytecode::Trigger,
    compile::compile,
    engine::*,
    game::*,
};

fn err(src: &str) -> (usize, String) {
    let e = compile(src).err().expect("should not compile");
    assert!(e.try_instead.is_none(), "unexpected Try line: {:?}", e.try_instead);
    (e.line, e.message)
}

fn tick(g: &mut Game, dt: f64, keys: &[Key]) -> FrameOutput {
    g.frame(&FrameInput { dt, keys_down: keys.to_vec(), clicks: vec![] })
}

/// Runs a game for some idle frames and gives back everything printed and the last state.
fn idle(src: &str, frames: usize) -> (Vec<String>, GameState) {
    let p = compile(src).unwrap_or_else(|e| panic!("{}", e.message));
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let mut printed = Vec::new();
    let mut state = GameState::Running;
    for _ in 0..frames {
        let out = tick(&mut g, 0.01, &[]);
        printed.extend(out.printed);
        state = out.state;
    }
    (printed, state)
}

fn failed(state: GameState) -> (usize, String) {
    match state {
        GameState::Failed(e) => (e.line, e.message),
        other => panic!("expected a failed game, got {other:?}"),
    }
}

const LEGEND: &str = "c is coin\n@ is hero, picture knight\n";

#[test]
fn touching_a_coin_removes_that_coin() {
    let src = format!(
        "{LEGEND}world\n    @cc..\nwhen right key\n    move hero right 1\nwhen hero touches a coin\n    remove that coin\n"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    tick(&mut g, 0.01, &[]);
    tick(&mut g, 0.01, &[Key::Right]);
    tick(&mut g, 0.01, &[]);
    let coins = g.engine().members(GroupId(0));
    assert_eq!(coins.len(), 1);
    assert_eq!(g.engine().thing(coins[0]).x, 3.0);
    tick(&mut g, 0.2, &[Key::Right]);
    tick(&mut g, 0.01, &[]);
    assert_eq!(g.engine().members(GroupId(0)).len(), 0);
}

#[test]
fn two_coins_touched_in_one_step_run_twice() {
    let src = format!(
        "{LEGEND}world\n    c@c\nsize of hero = 3\nwhen hero touches a coin\n    print x of that coin\n"
    );
    let (printed, state) = idle(&src, 4);
    assert!(!matches!(state, GameState::Failed(_)), "{state:?}");
    assert_eq!(printed, ["1", "3"]);
}

#[test]
fn one_run_at_a_time_per_pair() {
    let src = format!(
        "{LEGEND}world\n    @c.c\nwhen right key\n    move hero to 2, 1\nwhen left key\n    move hero to 1, 1\nwhen up key\n    move hero to 4, 1\nwhen hero touches a coin\n    print x of that coin\n    wait 1 second\n"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let mut printed = Vec::new();
    tick(&mut g, 0.05, &[]);
    for keys in [&[Key::Right][..], &[], &[Key::Left], &[], &[Key::Right], &[], &[Key::Up], &[]] {
        printed.extend(tick(&mut g, 0.05, keys).printed);
    }
    assert_eq!(printed, ["2", "4"]);
}

#[test]
fn group_commands_reach_every_member() {
    let src = format!("{LEGEND}world\n    @ccc\n    ....\nmove coin down 1\n");
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    tick(&mut g, 0.01, &[]);
    let ys: Vec<f64> = g.engine().members(GroupId(0)).iter().map(|&t| g.engine().thing(t).y).collect();
    assert_eq!(ys, [2.0, 2.0, 2.0]);
}

#[test]
fn group_property_rules() {
    let one = format!("{LEGEND}world\n    @ccc\nprint x of hero\n");
    assert_eq!(idle(&one, 2).0, ["1"]);
    let many = format!("{LEGEND}world\n    @ccc\nprint x of coin\n");
    let (line, message) = failed(idle(&many, 2).1);
    assert_eq!(line, 5);
    assert_eq!(message, "coin has 3 things in it. Inside a `when` block, use `that coin`.");
    let none = format!("{LEGEND}world\n    @ccc\nremove coin\nprint x of coin\n");
    let (line, message) = failed(idle(&none, 2).1);
    assert_eq!(line, 6);
    assert_eq!(message, "There are no coin things left in the game.");
}

#[test]
fn add_puts_a_new_member_on_the_map() {
    let src = format!("{LEGEND}world\n    @.......\n    ........\nadd coin at 7, 2\n");
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    tick(&mut g, 0.01, &[]);
    let coins = g.engine().members(GroupId(0));
    assert_eq!(coins.len(), 1);
    let t = g.engine().thing(coins[0]);
    assert_eq!((t.x, t.y), (7.0, 2.0));
    assert_eq!(t.picture, g.engine().names().picture("coin"));
    // A member added later fires `touches` events too.
    let src = format!("{LEGEND}world\n    @.\n    ..\nadd coin at 1, 1\nwhen hero touches a coin\n    print \"hit\"\n");
    assert_eq!(idle(&src, 4).0, ["hit"]);
}

#[test]
fn things_and_groups_as_text() {
    let src = "c is coin\n@ is hero, picture knight\nO is old_man\nA is apple, picture sword\nworld\n    @OAAcc\n\
size of hero = 12\nsize of old_man = 12\nsize of apple = 12\nprint coin\nprint old_man\n\
when hero touches a coin\n    print that hero\n    print that coin\n\
when old_man touches a coin\n    print that old_man\n\
when apple touches a coin\n    print that apple\n";
    let (printed, state) = idle(src, 5);
    assert!(!matches!(state, GameState::Failed(_)), "{state:?}");
    for want in ["the coin group", "the old man group", "the hero", "a coin", "the old man", "an apple"] {
        assert!(printed.iter().any(|l| l == want), "missing {want:?} in {printed:?}");
    }
}

#[test]
fn that_outside_and_not_group_errors() {
    let (line, m) = err(&format!("{LEGEND}world\n    @c\nprint that coin\n"));
    assert_eq!(line, 5);
    assert_eq!(
        m,
        "`that coin` only works inside a `when` block about a coin, like `when hero touches a coin`."
    );
    let src = "A is apple, picture sword\n@ is hero, picture knight\nworld\n    @A\nwhen hero touches an apple\n    print that hero\nprint that apple\n";
    let (line, m) = err(src);
    assert_eq!(line, 7);
    assert_eq!(
        m,
        "`that apple` only works inside a `when` block about an apple, like `when hero touches an apple`."
    );
    let (_, m) = err(&format!("{LEGEND}world\n    @c\nn = 1\nprint that n\n"));
    assert_eq!(m, "`that` goes before a group from the map's legend, like `that coin`.");
    let (_, m) = err(&format!("{LEGEND}world\n    @c\nprint that 5\n"));
    assert_eq!(m, "`that` goes before a group from the map's legend, like `that coin`.");
}

#[test]
fn add_group_only_error() {
    let want = "`add … at` only works with a group from the map's legend, like `add coin at 7, 2`.";
    let (line, m) = err(&format!("{LEGEND}world\n    @c\nadd 5 at 1, 2\n"));
    assert_eq!((line, m.as_str()), (5, want));
    let (_, m) = err(&format!("{LEGEND}world\n    @c\nn = 1\nadd n at 1, 2\n"));
    assert_eq!(m, want);
}

#[test]
fn group_set_error() {
    let (line, m) = err(&format!("{LEGEND}world\n    @c\ncoin = 5\n"));
    assert_eq!(line, 5);
    assert_eq!(
        m,
        "`coin` is a group from the map's legend, so it can't be set to something else. Use another name."
    );
}

#[test]
fn games_only_words_without_a_game() {
    let (_, m) = err("print that coin\n");
    assert_eq!(m, "`that` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.");
    let (_, m) = err("add coin at 1, 1\n");
    assert_eq!(m, "`add … at` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.");
}

#[test]
fn removed_member_message() {
    let src = format!(
        "{LEGEND}world\n    @c\nsize of hero = 3\nwhen hero touches a coin\n    remove that coin\n    print x of that coin\n"
    );
    let (line, m) = failed(idle(&src, 4).1);
    assert_eq!(line, 8);
    assert_eq!(m, "That coin has been removed from the game.");
    let src = "@ is hero, picture knight\nO is old_man\nworld\n    @O\nsize of hero = 3\nwhen hero touches old_man\n    remove that old_man\n    print x of that old_man\n";
    let (_, m) = failed(idle(src, 4).1);
    assert_eq!(m, "That old_man has been removed from the game.");
}

#[test]
fn clicked_group_member() {
    let src = format!("{LEGEND}world\n    @cc\nwhen a coin is clicked\n    print that coin\n    print x of that coin\n");
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    tick(&mut g, 0.01, &[]);
    let out = g.frame(&FrameInput { dt: 0.01, keys_down: vec![], clicks: vec![(80.0, 16.0)] });
    let mut printed = out.printed;
    printed.extend(tick(&mut g, 0.01, &[]).printed);
    assert_eq!(printed, ["a coin", "3"]);
}

#[test]
fn articles_in_event_lines() {
    let src = format!("{LEGEND}s is slime\nworld\n    @cs\nwhen a slime touches hero\n    print 1\nwhen hero touches a coin\n    print 2\n");
    assert!(compile(&src).is_ok());
    let p = compile("when a key\n    print 1\n").unwrap();
    assert_eq!(p.events[0].trigger, Trigger::Key(Key::Letter('a')));
}
