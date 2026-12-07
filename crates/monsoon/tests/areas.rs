//! Area maps and door digits: reading and checking.

use monsoon::{
    ast::Key,
    bytecode::Door,
    compile::compile,
    engine::AreaId,
    game::{FrameInput, Game},
};

mod common;

fn err(src: &str) -> (usize, String) {
    let e = compile(src).err().expect("should not compile");
    assert!(e.try_instead.is_none(), "unexpected Try line: {:?}", e.try_instead);
    (e.line, e.message)
}

const LEGEND: &str = "R is rock, solid\no is old_man\nT is tree, solid\n@ is hero, picture knight\ns is slime\n";

const TWO: &str = "area village
    TTTTTTTTTTTT
    T..@.o.....1
    TTTTTTTTTTTT
area cave
    RRRRRR
    R1..s@
    RRRRRR
";

fn with_legend(maps: &str) -> String {
    format!("{LEGEND}{maps}")
}

#[test]
fn two_areas_compile() {
    let p = compile(&with_legend(TWO)).unwrap();
    assert!(p.is_game);
    let w = p.world.expect("areas");
    assert_eq!(w.areas.len(), 2);
    let (village, cave) = (&w.areas[0], &w.areas[1]);
    assert_eq!((village.name.as_str(), cave.name.as_str()), ("village", "cave"));
    assert_eq!((village.width, village.height), (12, 3));
    assert_eq!(village.doors, vec![Door { digit: 1, x: 12, y: 2 }]);
    assert_eq!(cave.doors, vec![Door { digit: 1, x: 2, y: 2 }]);
    assert_eq!(village.start, Some((4, 2)));
    assert_eq!(cave.start, Some((6, 2)));
}

#[test]
fn a_world_is_one_unnamed_area() {
    let p = compile("T is tree\nworld\n    TT\n").unwrap();
    let w = p.world.unwrap();
    assert_eq!(w.areas.len(), 1);
    assert_eq!(w.areas[0].name, "");
    assert!(w.areas[0].doors.is_empty());
    assert_eq!(w.areas[0].start, None);
}

#[test]
fn at_sign_in_a_later_area_is_only_a_start() {
    let w = compile(&with_legend(TWO)).unwrap().world.unwrap();
    let hero = w.groups.iter().position(|g| g.name == "hero").unwrap() as u32;
    let heroes = |a: usize| w.areas[a].tiles.iter().filter(|t| t.group == hero).count();
    assert_eq!((heroes(0), heroes(1)), (1, 0));
    assert!(w.areas[0].start.is_some() && w.areas[1].start.is_some());
    assert!(w.groups[hero as usize].single);
}

#[test]
fn the_first_area_with_an_at_sign_makes_things() {
    let src = with_legend("area a\n    T1\narea b\n    @1@\n    .2\narea c\n    @2\n");
    let w = compile(&src).unwrap().world.unwrap_or_else(|| panic!());
    let hero = w.groups.iter().position(|g| g.name == "hero").unwrap() as u32;
    let heroes = |a: usize| w.areas[a].tiles.iter().filter(|t| t.group == hero).count();
    assert_eq!((heroes(0), heroes(1), heroes(2)), (0, 2, 0));
    assert_eq!(w.areas[1].start, Some((1, 1)));
    assert!(!w.groups[hero as usize].single);
}

#[test]
fn single_counts_tiles_across_areas() {
    let src = with_legend("area a\n    RT1\narea b\n    R1\n");
    let w = compile(&src).unwrap().world.unwrap();
    let rock = w.groups.iter().position(|g| g.name == "rock").unwrap();
    let tree = w.groups.iter().position(|g| g.name == "tree").unwrap();
    assert!(!w.groups[rock].single);
    assert!(w.groups[tree].single);
}

#[test]
fn area_and_world_together() {
    let m = "A program uses one `world` or several `area` maps, not both.";
    assert_eq!(err("T is tree\nworld\n    T\narea a\n    T1\n"), (4, m.into()));
    assert_eq!(err("T is tree\narea a\n    T1\nworld\n    T\n"), (4, m.into()));
}

#[test]
fn area_needs_a_name() {
    let m = "`area` needs a name, like `area village`.";
    assert_eq!(err("x = 1\narea my cave\n    T\n"), (2, m.into()));
    assert_eq!(err("area world\n    T\n"), (1, m.into()));
    assert_eq!(err("area Cave Two\n    T\n"), (1, m.into()));
    assert_eq!(err("area _x y\n    T\n"), (1, m.into()));
    // Bare `area`, and `area` followed by a number, are half-written area lines (ruling R17).
    assert_eq!(err("area\n    T\n"), (1, m.into()));
    assert_eq!(err("area\n"), (1, m.into()));
    assert_eq!(err("area 5\n    T\n"), (1, m.into()));
    assert_eq!(err("area 2nd\n    T\n"), (1, m.into()));
}

#[test]
fn area_without_a_name_after_it_is_the_usual_word_error() {
    // `area` followed by an operator, `=`, `[`, `(` or `.` is not an area line: it gets the
    // usual error for a Monsoon word, as an indented line does (rulings R14 and R17).
    let word = "`area` is a Monsoon word, so it can't be used as a name. Try another name, like `my_area`.";
    assert_eq!(err("width = 2\narea = width * 3\nprint area\n"), (2, word.into()));
    assert_eq!(err("area = 5\n"), (1, word.into()));
    let lost = "I didn't understand `area` here.";
    for src in ["area + 1\n", "area * 2\n", "area - 1\n", "area / 2\n", "area (1)\n"] {
        assert_eq!(err(src), (1, lost.into()), "{src:?}");
    }
    assert_eq!(err("area . x\n"), (1, "Monsoon doesn't use the symbol `.`.".into()));
    // A bracket gets the usual list hint.
    let (line, message, _) = full_err("area [1]\n");
    assert_eq!((line, message.as_str()), (1, "Lists start at 1 in Monsoon."));
    // And an area line still starts an area.
    assert!(compile("T is tree\narea cave\n    T\n").is_ok());
}

#[test]
fn area_squared_keeps_its_message() {
    let m = "`area²` uses letters Monsoon doesn't allow in names. Names use English letters, digits and `_`, like `score` or `player_2`.";
    assert_eq!(err("area² = 4\nprint area²\n"), (1, m.into()));
}

#[test]
fn area_names_must_be_new() {
    let src = with_legend("area a\n    T1\narea b\n    T1\narea a\n    T\n");
    assert_eq!(err(&src), (10, "There is already an area called `a`, on line 6.".into()));
}

#[test]
fn an_area_needs_rows() {
    let m = "An `area` needs rows of map under it, indented, like `    TTTT`.";
    assert_eq!(err("T is tree\narea a\nx = 1\n"), (2, m.into()));
    assert_eq!(err("T is tree\narea a\n"), (2, m.into()));
}

#[test]
fn a_door_needs_a_partner() {
    let m = "Door `3` is only in area `b`. Put a `3` in one other area too, so the door leads somewhere.";
    let src = with_legend("area a\n    T1\narea b\n    T1\n    T3\n");
    assert_eq!(err(&src), (10, m.into()));
}

#[test]
fn a_door_in_too_many_places() {
    let m = "Door `1` is in the maps too many times. Each door digit goes in exactly two areas, once in each.";
    let three = with_legend("area a\n    T1\narea b\n    T1\narea c\n    T1\n");
    assert_eq!(err(&three), (11, m.into()));
    let twice = with_legend("area a\n    T1\narea b\n    T1\n    1T\n");
    assert_eq!(err(&twice), (10, m.into()));
    let twice_in_one = with_legend("area a\n    T1\n    1T\narea b\n    T1\n");
    assert_eq!(err(&twice_in_one), (8, m.into()));
}

#[test]
fn the_legend_is_shared_but_must_be_complete() {
    let src = with_legend("area a\n    T1\narea b\n    T1\n    TQ\n");
    assert_eq!(
        err(&src),
        (10, "Row 2 of the map uses `Q`, but no line says what it is. Add a line like `Q is tree, solid`.".into())
    );
}

#[test]
fn hash_in_an_area_row() {
    let src = with_legend("area a\n    T1\narea b\n    T#\n");
    assert_eq!(
        err(&src),
        (9, "`#` starts a note in Monsoon, so row 1 of the map can't use it. Use another character, like `W` for a wall.".into())
    );
}

#[test]
fn world_digits_still_error() {
    assert_eq!(
        err("T is tree\nworld\n    T1\n"),
        (3, "Row 1 of the map has `1`. Digits are for doors between areas, so use another character.".into())
    );
}

#[test]
fn area_word_alone_is_not_a_clash() {
    // `area²` and `areas` are other words, not the `area` line.
    let (shown, _) = common::run_src("areas = 2\nprint areas\n", &[]);
    assert_eq!(shown, ["2"]);
}

#[test]
fn area_name_is_not_a_variable() {
    let p = compile("T is tree\narea cave\n    T1\narea hall\n    T1\ncave = 5\nprint cave\n").unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let mut printed = Vec::new();
    for _ in 0..3 {
        printed.extend(g.frame(&FrameInput { dt: 0.01, keys_down: vec![], clicks: vec![] }).printed);
    }
    assert_eq!(printed, ["5"]);
}

// ---- `go to` and `when … enters` ----

/// Runs one frame, giving back what it printed.
fn frame(g: &mut Game, dt: f64, keys: &[Key]) -> Vec<String> {
    let out = g.frame(&FrameInput { dt, keys_down: keys.to_vec(), clicks: vec![] });
    assert!(!matches!(out.state, monsoon::game::GameState::Failed(_)), "{:?}", out.state);
    out.printed
}

fn frames(g: &mut Game, n: usize, dt: f64, keys: &[Key]) -> Vec<String> {
    (0..n).flat_map(|_| frame(g, dt, keys)).collect()
}

fn hero_at(g: &Game) -> (f64, f64) {
    let e = g.engine();
    let h = e.hero().expect("a hero");
    (e.thing(h).x, e.thing(h).y)
}

const CAVE: AreaId = AreaId(1);

#[test]
fn go_to_arrives_on_the_start_tile() {
    let src = format!(
        "{LEGEND}hero moves with arrow keys\n{TWO}every 1 second\n    go to cave\n"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    frames(&mut g, 40, 0.1, &[]);
    assert_eq!(g.engine().area(), CAVE);
    assert_eq!(hero_at(&g), (6.0, 2.0));
}

#[test]
fn go_to_without_a_start_uses_the_first_door() {
    let src = format!(
        "{LEGEND}hero moves with arrow keys\narea village\n    TTTTTT\n    T.@.1T\n    TTTTTT\narea cave\n    RRRRR\n    R1..R\n    RRRRR\nevery 1 second\n    go to cave\n"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    frames(&mut g, 40, 0.1, &[]);
    assert_eq!(g.engine().area(), CAVE);
    assert_eq!(hero_at(&g), (3.0, 2.0));
}

#[test]
fn go_to_with_neither_keeps_the_place() {
    let src = format!(
        "{LEGEND}hero moves with arrow keys\narea village\n    TTTTTT\n    T.@..T\n    TTTTTT\narea wide\n    ......\n    ......\n    ......\nevery 1 second\n    go to wide\n"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    frames(&mut g, 40, 0.1, &[]);
    assert_eq!(g.engine().area(), CAVE);
    assert_eq!(hero_at(&g), (3.0, 2.0));
}

#[test]
fn go_to_without_a_hero_only_changes_the_area() {
    let src = format!("{LEGEND}{TWO}every 1 second\n    go to cave\n");
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let before = hero_at_any(&g);
    frames(&mut g, 40, 0.1, &[]);
    assert_eq!(g.engine().area(), CAVE);
    assert!(g.engine().hero().is_none());
    assert_eq!(hero_at_any(&g), before);
}

/// The place of the first thing made (the `@` tile), hero or not.
fn hero_at_any(g: &Game) -> (f64, f64) {
    let t = g.engine().thing(monsoon::engine::ThingId(0));
    (t.x, t.y)
}

const ENTERS: &str = "hero moves with arrow keys
when g key
    go to cave
when hero enters cave
    print \"cave\"
    print that hero
when slime enters cave
    print \"slime\"
";

#[test]
fn enters_runs_on_each_arrival() {
    let src = format!("{LEGEND}{ENTERS}{TWO}");
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    // Not at the start.
    assert!(frames(&mut g, 5, 0.1, &[]).is_empty());
    // By a door: walk right until the hero is in the cave.
    let mut printed = Vec::new();
    for _ in 0..600 {
        if g.engine().area() == CAVE {
            break;
        }
        printed.extend(frame(&mut g, 0.05, &[Key::Right]));
    }
    assert_eq!(g.engine().area(), CAVE);
    printed.extend(frames(&mut g, 3, 0.05, &[]));
    assert_eq!(printed, ["cave", "the hero"]);
    // By `go to`.
    let mut printed = frame(&mut g, 0.05, &[Key::Letter('g')]);
    printed.extend(frames(&mut g, 3, 0.05, &[]));
    assert_eq!(printed, ["cave", "the hero"]);
}

#[test]
fn enters_from_go_to_runs_in_the_same_step() {
    let src = format!(
        "{LEGEND}hero moves with arrow keys\n{TWO}every 1 second\n    go to cave\n    print \"after\"\nwhen hero enters cave\n    print \"entered\"\n"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    for _ in 0..40 {
        let printed = frame(&mut g, 0.1, &[]);
        if !printed.is_empty() {
            assert_eq!(printed, ["after", "entered"]);
            return;
        }
    }
    panic!("nothing was printed");
}

#[test]
fn enters_for_another_subject_never_runs() {
    let src = format!(
        "{LEGEND}hero moves with arrow keys\n{TWO}every 1 second\n    go to cave\nwhen slime enters cave\n    print \"slime\"\n"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    assert!(frames(&mut g, 40, 0.1, &[]).is_empty());
}

fn full_err(src: &str) -> (usize, String, Option<String>) {
    let e = compile(src).err().expect("should not compile");
    (e.line, e.message, e.try_instead)
}

#[test]
fn go_and_enters_messages() {
    let base = with_legend(TWO);
    let n = base.lines().count() + 1;
    let go = "A `go` line looks like `go to cave`.";
    assert_eq!(full_err(&format!("{base}go cave\n")), (n, go.into(), None));
    assert_eq!(full_err(&format!("{base}go to\n")), (n, go.into(), None));
    assert_eq!(
        full_err(&format!("{base}go to cvae\n")),
        (
            n,
            "There is no area called `cvae`. Did you mean `cave`?".into(),
            Some("go to cave".into())
        )
    );
    assert_eq!(
        full_err(&format!("{base}go to mine\n")),
        (n, "There is no area called `mine`.".into(), None)
    );
    let enters = "An `enters` line looks like `when hero enters cave`.";
    assert_eq!(full_err(&format!("{base}when hero enters\n    print 1\n")), (n, enters.into(), None));
    assert_eq!(
        full_err(&format!("{base}when hero enters mine\n    print 1\n")),
        (n, "There is no area called `mine`.".into(), None)
    );
    assert_eq!(
        full_err(&format!("{base}when hero enters cvae\n    print 1\n")),
        (
            n,
            "There is no area called `cvae`. Did you mean `cave`?".into(),
            Some("when hero enters cave".into())
        )
    );
}

#[test]
fn go_to_needs_areas() {
    let m = |w: &str| format!("`{w}` works with `area` maps, like `area village`, but this program has none.");
    assert_eq!(full_err("T is tree\nworld\n    T\ngo to cave\n"), (4, m("go to"), None));
    assert_eq!(full_err("go to cave\n"), (1, m("go to"), None));
    assert_eq!(
        full_err("@ is hero, picture knight\nworld\n    @\nwhen hero enters cave\n    print 1\n"),
        (4, m("enters"), None)
    );
}

#[test]
fn to_blocks_still_parse() {
    let (shown, _) = common::run_src("to greet with name\n    print name\ngreet with \"Mira\"\n", &[]);
    assert_eq!(shown, ["Mira"]);
}

#[test]
fn enters_accepts_an_article() {
    let src = format!(
        "{LEGEND}hero moves with arrow keys\nwhen g key\n    go to cave\nwhen a hero enters cave\n    print \"entered\"\n{TWO}"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    assert!(frames(&mut g, 3, 0.1, &[]).is_empty());
    let mut printed = frame(&mut g, 0.1, &[Key::Letter('g')]);
    printed.extend(frames(&mut g, 3, 0.1, &[]));
    assert_eq!(printed, ["entered"]);
}

#[test]
fn a_top_level_go_to_runs_no_enters() {
    let src = format!(
        "{LEGEND}hero moves with arrow keys\ngo to cave\nwhen g key\n    go to cave\nwhen hero enters cave\n    print \"entered\"\n{TWO}"
    );
    let p = compile(&src).unwrap();
    let mut g = Game::new(&p, Box::new(|| 0.0));
    assert!(frames(&mut g, 5, 0.1, &[]).is_empty());
    assert_eq!(g.engine().area(), CAVE);
    let mut printed = frame(&mut g, 0.1, &[Key::Letter('g')]);
    printed.extend(frames(&mut g, 3, 0.1, &[]));
    assert_eq!(printed, ["entered"]);
}

#[test]
fn enters_blocks_that_send_each_other_hop_once_a_frame() {
    // Two `enters` blocks that `go to` each other: the game must not hang inside one frame.
    // Each hop after the first waits for the next frame.
    let src = format!(
        "{LEGEND}hero moves with arrow keys\nwhen g key\n    go to cave\nwhen hero enters cave\n    go to village\nwhen hero enters village\n    go to cave\n{TWO}"
    );
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let p = compile(&src).unwrap();
        let mut g = Game::new(&p, Box::new(|| 0.0));
        frames(&mut g, 3, 0.1, &[]);
        frame(&mut g, 0.1, &[Key::Letter('g')]);
        let mut areas = vec![g.engine().area()];
        for _ in 0..6 {
            frame(&mut g, 0.1, &[]);
            areas.push(g.engine().area());
        }
        let _ = tx.send(areas);
    });
    let areas = rx.recv_timeout(std::time::Duration::from_secs(10)).expect("the game hung inside one frame");
    // The `g` frame: `go to cave`, then the cave's `enters` block runs in the same step and goes
    // back to the village. Then one hop each frame.
    let village = AreaId(0);
    assert_eq!(areas, [village, CAVE, village, CAVE, village, CAVE, village]);
}
