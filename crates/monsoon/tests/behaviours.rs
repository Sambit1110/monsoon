//! Behaviours that move things inside the engine: keys, chasing, following, wandering, speed.

use monsoon::{ast::Key, bytecode::Program, compile::compile, engine::*, game::*};

const DT: f64 = 1.0 / 60.0;
const TOL: f64 = 1e-9;

fn build(src: &str) -> Program {
    compile(src).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.message))
}

fn err(src: &str) -> (usize, String) {
    let e = compile(src).err().expect("should not compile");
    (e.line, e.message)
}

/// A game with its first frame done (dt 0), so the top-level lines have run.
fn start<'p>(p: &'p Program, random: Box<dyn FnMut() -> f64>) -> Game<'p> {
    let mut g = Game::new(p, random);
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    g
}

fn frames(g: &mut Game, n: usize, keys: &[Key]) {
    for _ in 0..n {
        let out = g.frame(&FrameInput { dt: DT, keys_down: keys.to_vec(), clicks: vec![] });
        assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    }
}

fn pos(g: &Game, id: ThingId) -> (f64, f64) {
    let t = g.engine().thing(id);
    (t.x, t.y)
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < TOL, "{a} is not {b}");
}

fn one(g: &Game, group: u32) -> ThingId {
    g.engine().members(GroupId(group))[0]
}

fn failed(src: &str) -> (usize, String) {
    let p = build(src);
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let mut state = GameState::Running;
    for _ in 0..3 {
        state = g.frame(&FrameInput { dt: DT, keys_down: vec![], clicks: vec![] }).state;
    }
    match state {
        GameState::Failed(e) => (e.line, e.message),
        other => panic!("expected a failed game, got {other:?}"),
    }
}

#[test]
fn moves_with_arrow_keys_at_speed() {
    let p = build("hero = square red at 2, 8\nhero moves with arrow keys\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 60, &[Key::Right]);
    let (x, y) = pos(&g, ThingId(0));
    near(x, 5.0);
    near(y, 8.0);

    let p = build("hero = square red at 2, 8\nhero moves with arrow keys\nspeed of hero = 2\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 60, &[Key::Right]);
    near(pos(&g, ThingId(0)).0, 4.0);
}

#[test]
fn moves_with_wasd_keys() {
    let p = build("hero = square red at 5, 8\nhero moves with wasd keys\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 60, &[Key::Letter('d')]);
    near(pos(&g, ThingId(0)).0, 8.0);
    frames(&mut g, 60, &[Key::Letter('w')]);
    near(pos(&g, ThingId(0)).1, 5.0);
    // Arrows do nothing for wasd.
    frames(&mut g, 60, &[Key::Left, Key::Down]);
    near(pos(&g, ThingId(0)).0, 8.0);
}

#[test]
fn diagonal_keeps_the_speed() {
    let p = build("hero = square red at 5, 5\nhero moves with arrow keys\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 60, &[Key::Right, Key::Down]);
    let (x, y) = pos(&g, ThingId(0));
    let d = 3.0 / 2f64.sqrt();
    near(x, 5.0 + d);
    near(y, 5.0 + d);
}

#[test]
fn opposite_keys_cancel() {
    let p = build("hero = square red at 5, 5\nhero moves with arrow keys\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 30, &[Key::Left, Key::Right]);
    assert_eq!(pos(&g, ThingId(0)), (5.0, 5.0));
    frames(&mut g, 60, &[Key::Left, Key::Right, Key::Down]);
    let (x, y) = pos(&g, ThingId(0));
    assert_eq!(x, 5.0);
    near(y, 8.0);
}

#[test]
fn chases_goes_around_a_wall() {
    let src = "W is wall, solid\ns is slime\n@ is hero, picture knight\nworld\n    .........\n    ...W.....\n    .s.W.@...\n    .........\n    .........\nslime chases hero\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    let (slime, hero) = (one(&g, 1), one(&g, 2));
    let hero_at = pos(&g, hero);
    frames(&mut g, 600, &[]);
    let (sx, sy) = pos(&g, slime);
    assert_eq!(pos(&g, hero), hero_at);
    assert!((sx - hero_at.0).hypot(sy - hero_at.1) < 0.05 + TOL, "slime stopped at {sx}, {sy}");
}

#[test]
fn fast_chaser_never_passes_through_a_wall() {
    let src = "W is wall, solid\ns is slime\n@ is hero, picture knight\nworld\n    ...W...\n    ...W...\n    .s.W.@.\n    ...W...\n    ...W...\nslime chases hero\nspeed of slime = 50\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    let slime = one(&g, 1);
    let walls = g.engine().members(GroupId(0));
    for _ in 0..300 {
        frames(&mut g, 1, &[]);
        let (sx, sy) = pos(&g, slime);
        for &w in &walls {
            let (wx, wy) = pos(&g, w);
            assert!(!((sx - wx).abs() < 1.0 - TOL && (sy - wy).abs() < 1.0 - TOL), "slime inside a wall at {sx}, {sy}");
        }
    }
    let (sx, _) = pos(&g, slime);
    assert!(sx <= 3.0 + TOL);
}

#[test]
fn follows_stays_a_tile_away() {
    let p = build("hero = circle red at 12, 8\nbat = square blue at 3, 5\nbat follows hero\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 300, &[]);
    let (hx, hy) = pos(&g, ThingId(0));
    let (bx, by) = pos(&g, ThingId(1));
    let d = (hx - bx).hypot(hy - by);
    assert!(d <= 1.0 + TOL && d >= 0.9, "distance {d}");
}

#[test]
fn wanders_with_fixed_random() {
    let p = build("old = circle red at 10, 8\nold wanders\n");
    let mut g = start(&p, Box::new(|| 0.5));
    frames(&mut g, 89, &[]);
    near(pos(&g, ThingId(0)).1, 8.0 - 89.0 * 0.05);
    frames(&mut g, 1, &[]);
    near(pos(&g, ThingId(0)).1, 3.5);
    // A pause of 1.0 s.
    frames(&mut g, 60, &[]);
    near(pos(&g, ThingId(0)).1, 3.5);
    frames(&mut g, 1, &[]);
    near(pos(&g, ThingId(0)).1, 3.45);
    assert_eq!(pos(&g, ThingId(0)).0, 10.0);
}

#[test]
fn wanders_draws_direction_then_times() {
    // left (0.1), walks 1 + 0.0 s, pauses 0.5 + 0.99 s, then down (0.99).
    let seq = [0.1, 0.0, 0.99, 0.99, 0.0];
    let mut i = 0;
    let random = move || {
        let v = seq.get(i).copied().unwrap_or(0.5);
        i += 1;
        v
    };
    let p = build("old = circle red at 10, 8\nold wanders\n");
    let mut g = start(&p, Box::new(random));
    frames(&mut g, 60, &[]);
    let (x, y) = pos(&g, ThingId(0));
    near(x, 7.0);
    near(y, 8.0);
    frames(&mut g, 90, &[]);
    assert_eq!(pos(&g, ThingId(0)), (x, y));
    frames(&mut g, 1, &[]);
    let (x2, y2) = pos(&g, ThingId(0));
    near(x2, 7.0);
    near(y2, 8.05);
}

#[test]
fn wanders_picks_a_new_direction_when_blocked() {
    // First draws: left. The thing starts against the left edge, so it is blocked at once.
    let seq = [0.1, 0.5, 0.9];
    let mut i = 0;
    let random = move || {
        let v = seq.get(i).copied().unwrap_or(0.9);
        i += 1;
        v
    };
    let p = build("old = circle red at 1, 8\nold wanders\n");
    let mut g = start(&p, Box::new(random));
    frames(&mut g, 1, &[]);
    assert_eq!(pos(&g, ThingId(0)), (1.0, 8.0));
    frames(&mut g, 1, &[]);
    // Now down (0.9).
    near(pos(&g, ThingId(0)).1, 8.05);
}

#[test]
fn group_behaviour_reaches_later_members() {
    let src = "s is slime\n@ is hero, picture knight\nworld\n    @.......s\nslime chases hero\nadd slime at 6, 1\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    let slimes = g.engine().members(GroupId(0));
    assert_eq!(slimes.len(), 2);
    frames(&mut g, 30, &[]);
    near(pos(&g, slimes[0]).0, 9.0 - 1.5);
    near(pos(&g, slimes[1]).0, 6.0 - 1.5);
}

#[test]
fn stops_clears_it() {
    let p = build("hero = square red at 5, 5\nhero moves with arrow keys\nhero stops\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 30, &[Key::Right]);
    assert_eq!(pos(&g, ThingId(0)), (5.0, 5.0));

    let src = "s is slime\n@ is hero, picture knight\nworld\n    @.......s\nslime chases hero\nslime stops\nadd slime at 6, 1\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 30, &[]);
    let slimes = g.engine().members(GroupId(0));
    assert_eq!(pos(&g, slimes[0]).0, 9.0);
    assert_eq!(pos(&g, slimes[1]).0, 6.0);
}

#[test]
fn latest_command_wins_on_a_thing() {
    let src = "s is slime\n@ is hero, picture knight\nworld\n    @.......s\nslime chases hero\nslime stops\nslime chases hero\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 30, &[]);
    near(pos(&g, one(&g, 0)).0, 7.5);
}

#[test]
fn nearest_member_is_the_target() {
    let src = "c is coin\ns is slime\nworld\n    c...s....c\nslime chases coin\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 120, &[]);
    near(pos(&g, one(&g, 1)).0, 1.0);
}

#[test]
fn removed_target_stands_still() {
    let p = build("hero = circle red at 10, 8\nbat = square blue at 3, 5\nbat chases hero\nremove hero\n");
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 30, &[]);
    assert_eq!(pos(&g, ThingId(1)), (3.0, 5.0));

    let src = "c is coin\ns is slime\nworld\n    c...s\nslime chases coin\nremove coin\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    frames(&mut g, 30, &[]);
    assert_eq!(pos(&g, one(&g, 1)).0, 5.0);
}

#[test]
fn speed_reads_and_sets() {
    let p = build("hero = square red\nprint speed of hero\nspeed of hero = 1.5\nprint speed of hero\n");
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    assert_eq!(out.printed, ["3", "1.5"]);
}

#[test]
fn speed_on_a_group_reaches_later_members() {
    let src = "s is slime\nworld\n    s....\nspeed of slime = 1\nadd slime at 3, 1\nprint speed of slime\n";
    let p = build(src);
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    // Two slimes now: reading follows the one-member rule.
    match out.state {
        GameState::Failed(e) => assert!(e.message.starts_with("slime has 2 things")),
        other => panic!("{other:?}"),
    }
    let slimes = g.engine().members(GroupId(0));
    assert_eq!(g.engine().thing(slimes[0]).speed, 1.0);
    assert_eq!(g.engine().thing(slimes[1]).speed, 1.0);
}

#[test]
fn negative_speed_error() {
    let (line, message) = failed("hero = circle red\nspeed of hero = -1\n");
    assert_eq!(line, 2);
    assert_eq!(message, "A speed can't be less than 0. Use 0 to keep it still.");
}

#[test]
fn moves_with_error() {
    let (line, message) = err("hero = circle red\nhero moves with mouse\n");
    assert_eq!(line, 2);
    assert_eq!(message, "A `moves with` line looks like `hero moves with arrow keys` or `hero moves with wasd keys`.");
    assert_eq!(err("hero = circle red\nhero moves\n").1, message);
    assert_eq!(err("hero = circle red\nhero moves with arrow\n").1, message);
}

#[test]
fn behaviour_words_need_a_game() {
    for (src, word) in [
        ("x = 1\nx moves with arrow keys\n", "moves"),
        ("x = 1\nx chases x\n", "chases"),
        ("x = 1\nx follows x\n", "follows"),
        ("x = 1\nx wanders\n", "wanders"),
        ("x = 1\nx stops\n", "stops"),
    ] {
        let (line, message) = err(src);
        assert_eq!(line, 2);
        assert_eq!(message, format!("`{word}` works in games. To make a game, add a picture or a shape, like `hero = picture knight`."));
    }
}

#[test]
fn corner_help_slides_into_a_one_tile_gap() {
    let src = "W is wall, solid\n@ is hero, picture knight\nworld\n    ......W.....\n    ......W.....\n    ......W.....\n    ......W.....\n    ....@.......\n    ......W.....\n    ......W.....\n    ......W.....\n    ......W.....\nhero moves with arrow keys\ny of hero = 5.3\n";
    let p = build(src);
    let mut g = start(&p, Box::new(|| 0.0));
    let hero = one(&g, 1);
    near(pos(&g, hero).1, 5.3);
    frames(&mut g, 60, &[Key::Right]);
    let (x, y) = pos(&g, hero);
    assert!(x > 6.5, "hero is at {x}, {y}");
    assert_eq!(y, 5.0);
}

#[test]
fn plain_move_has_no_corner_help() {
    let src = "W is wall, solid\n@ is hero, picture knight\nworld\n    ......W.....\n    ............\n    ....@.W.....\n    ............\n    ......W.....\ny of hero = 3.3\nmove hero right 5\n";
    let p = build(src);
    let g = start(&p, Box::new(|| 0.0));
    let (x, y) = pos(&g, one(&g, 1));
    assert_eq!(x, 6.0);
    near(y, 3.3);
}

fn grid(w: usize, h: usize, marks: &[(char, usize, usize)]) -> String {
    let mut rows = vec![vec!['.'; w]; h];
    for &(c, x, y) in marks {
        rows[y - 1][x - 1] = c;
    }
    rows.iter().map(|r| format!("    {}\n", r.iter().collect::<String>())).collect()
}

fn overlaps_a_solid(g: &Game, who: ThingId) -> bool {
    let (sx, sy) = pos(g, who);
    g.engine().members(GroupId(0)).iter().any(|&w| {
        let (wx, wy) = pos(g, w);
        (sx - wx).abs() < 1.0 - TOL && (sy - wy).abs() < 1.0 - TOL
    })
}

#[test]
fn chases_goes_around_a_long_wall() {
    let mut marks = vec![('s', 4, 8), ('@', 12, 8)];
    marks.extend((5..=11).map(|y| ('W', 8, y)));
    let src = format!(
        "W is wall, solid\ns is slime\n@ is hero, picture knight\nworld\n{}slime chases hero\n",
        grid(15, 15, &marks)
    );
    let p = build(&src);
    let mut g = start(&p, Box::new(|| 0.0));
    let (slime, hero) = (one(&g, 1), one(&g, 2));
    let mut reached = false;
    for _ in 0..600 {
        frames(&mut g, 1, &[]);
        assert!(!overlaps_a_solid(&g, slime));
        if g.engine().touching(slime, hero) {
            reached = true;
            break;
        }
    }
    assert!(reached, "slime stopped at {:?}", pos(&g, slime));
}

#[test]
fn chaser_in_a_dead_end_does_not_panic_or_escape_walls() {
    let mut marks = vec![('s', 4, 8), ('@', 12, 8)];
    marks.extend([('W', 3, 7), ('W', 4, 7), ('W', 5, 7), ('W', 3, 9), ('W', 4, 9), ('W', 5, 9), ('W', 5, 8)]);
    let src = format!(
        "W is wall, solid\ns is slime\n@ is hero, picture knight\nworld\n{}slime chases hero\n",
        grid(15, 15, &marks)
    );
    let p = build(&src);
    let mut g = start(&p, Box::new(|| 0.0));
    let slime = one(&g, 1);
    for _ in 0..600 {
        frames(&mut g, 1, &[]);
        assert!(!overlaps_a_solid(&g, slime), "slime inside a wall at {:?}", pos(&g, slime));
    }
}
