//! The camera, things on the screen, and drawing only what the view shows.

use monsoon::{compile::compile, engine::*, game::*};

fn build(src: &str) -> monsoon::bytecode::Program {
    compile(src).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.message))
}

fn err(src: &str) -> (usize, String) {
    let e = compile(src).err().expect("should not compile");
    assert!(e.try_instead.is_none(), "unexpected Try line: {:?}", e.try_instead);
    (e.line, e.message)
}

fn first_frame<'p>(p: &'p monsoon::bytecode::Program) -> (Game<'p>, FrameOutput) {
    let mut g = Game::new(p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    (g, out)
}

/// A world of `w` x `h` tiles with the hero at `hx, hy`, a camera following it.
fn world_with_hero(w: usize, h: usize, hx: usize, hy: usize, extra: &str) -> String {
    let mut s = String::from("@ is hero, picture knight\nworld\n");
    for y in 1..=h {
        s.push_str("    ");
        for x in 1..=w {
            s.push(if (x, y) == (hx, hy) { '@' } else { '.' });
        }
        s.push('\n');
    }
    s.push_str("camera follows hero\n");
    s.push_str(extra);
    s
}

fn picture_centres(items: &[DrawItem]) -> Vec<(f64, f64)> {
    items
        .iter()
        .filter_map(|i| match i {
            DrawItem::Picture { x, y, .. } => Some((*x, *y)),
            _ => None,
        })
        .collect()
}

fn near(a: (f64, f64), b: (f64, f64)) {
    assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9, "{a:?} is not {b:?}");
}

#[test]
fn camera_shows_top_left_by_default() {
    let p = build(&world_with_hero(60, 40, 5, 4, "").replace("camera follows hero\n", ""));
    let (g, out) = first_frame(&p);
    assert_eq!(g.engine().camera(), (0.0, 0.0));
    near(picture_centres(&out.draw)[0], (4.5 * 32.0, 3.5 * 32.0));
    // A hero far from the top-left is off the view, so it is not drawn.
    let p = build(&world_with_hero(60, 40, 30, 20, "").replace("camera follows hero\n", ""));
    assert!(picture_centres(&first_frame(&p).1.draw).is_empty());
}

#[test]
fn camera_follows_and_stops_at_edges() {
    let p = build(&world_with_hero(60, 40, 30, 20, ""));
    let (g, out) = first_frame(&p);
    assert_eq!(g.engine().camera(), (19.5, 12.0));
    near(picture_centres(&out.draw)[0], (320.0, 240.0));

    let p = build(&world_with_hero(60, 40, 2, 2, ""));
    let (g, _) = first_frame(&p);
    assert_eq!(g.engine().camera(), (0.0, 0.0));

    let p = build(&world_with_hero(60, 40, 59, 39, ""));
    let (g, out) = first_frame(&p);
    assert_eq!(g.engine().camera(), (40.0, 25.0));
    near(picture_centres(&out.draw)[0], ((59.0 - 0.5 - 40.0) * 32.0, (39.0 - 0.5 - 25.0) * 32.0));
}

#[test]
fn small_world_does_not_scroll() {
    let p = build(&world_with_hero(10, 5, 9, 4, ""));
    let (g, out) = first_frame(&p);
    assert_eq!(g.engine().camera(), (0.0, 0.0));
    near(picture_centres(&out.draw)[0], (8.5 * 32.0, 3.5 * 32.0));
}

#[test]
fn the_camera_moves_with_the_hero_each_frame() {
    let p = build(&world_with_hero(60, 40, 30, 20, "hero moves with arrow keys\n"));
    let (mut g, _) = first_frame(&p);
    let hero = g.engine().members(GroupId(0))[0];
    let out = walk_right(&mut g, 30);
    let t = g.engine().thing(hero);
    assert!(t.x > 30.5, "the hero should have moved");
    let (cx, cy) = g.engine().camera();
    assert!((cx - (t.x - 0.5 - 10.0)).abs() < 1e-9 && cy == 12.0);
    // A walking hero bobs up by a couple of pixels, so only x is exact.
    let (px, py) = picture_centres(&out.draw)[0];
    assert!((px - 320.0).abs() < 1e-6 && (238.0..=240.0).contains(&py), "{px}, {py}");
}

fn walk_right(g: &mut Game, frames: usize) -> FrameOutput {
    let mut out = None;
    for _ in 0..frames {
        out = Some(g.frame(&FrameInput { dt: 1.0 / 60.0, keys_down: vec![monsoon::ast::Key::Right], clicks: vec![] }));
    }
    out.unwrap()
}

#[test]
fn a_removed_target_keeps_the_last_offset() {
    let p = build(&world_with_hero(60, 40, 30, 20, "remove hero\n"));
    let (g, _) = first_frame(&p);
    assert_eq!(g.engine().camera(), (19.5, 12.0));
}

#[test]
fn the_ground_moves_with_the_camera() {
    let src = world_with_hero(60, 40, 30, 20, "ground grass\n");
    let p = build(&src);
    let (_, out) = first_frame(&p);
    let ground = out.draw.iter().find(|i| matches!(i, DrawItem::Ground { .. })).expect("a ground");
    let DrawItem::Ground { x, y, columns, rows, .. } = ground else { unreachable!() };
    assert_eq!((*x, *y, *columns, *rows), (-19.5 * 32.0, -12.0 * 32.0, 60, 40));
}

#[test]
fn on_screen_text_stays_put() {
    let extra = "hero moves with arrow keys\nspeed of hero = 20\nlabel = text \"Coins: 0\" on screen at 1, 1\n";
    let p = build(&world_with_hero(60, 40, 2, 2, extra));
    let (mut g, out) = first_frame(&p);
    let text_at = |out: &FrameOutput| {
        out.draw.iter().position(|i| matches!(i, DrawItem::Text { text, .. } if text == "Coins: 0")).expect("the text")
    };
    let first = out.draw[text_at(&out)].clone();
    let hero_at = out.draw.iter().position(|i| matches!(i, DrawItem::Picture { .. })).unwrap();
    assert!(text_at(&out) > hero_at, "on screen things are drawn after world things");
    assert!(matches!(first, DrawItem::Text { x, y, .. } if x == 38.4 && y == 16.0), "{first:?}");

    let out = walk_right(&mut g, 60);
    assert!(g.engine().camera().0 > 0.0);
    assert_eq!(out.draw[text_at(&out)], first);
}

#[test]
fn on_screen_picture_is_drawn_without_the_camera() {
    let extra = "icon = picture coin on screen at 3, 2\n";
    let p = build(&world_with_hero(60, 40, 30, 20, extra));
    let (_, out) = first_frame(&p);
    let centres = picture_centres(&out.draw);
    assert_eq!(centres.len(), 2);
    near(centres[1], (2.5 * 32.0, 1.5 * 32.0));
}

#[test]
fn on_screen_things_never_touch_world_things() {
    let mut e = Engine::new();
    e.set_world(60, 40);
    let world = e.make(ShapeKind::Square, Colour::Red, 1.0, 5.0, 5.0, String::new());
    let screen = e.make(ShapeKind::Square, Colour::Blue, 1.0, 5.0, 5.0, String::new());
    e.thing_mut(screen).on_screen = true;
    assert!(!e.touching(world, screen));
    assert!(!e.touching(screen, world));
    let other = e.make(ShapeKind::Square, Colour::Blue, 1.0, 5.0, 5.0, String::new());
    e.thing_mut(other).on_screen = true;
    assert!(!e.touching(screen, other));
    assert!(!e.touching_edge(screen));
}

#[test]
fn clicks_use_the_camera() {
    let mut e = Engine::new();
    e.set_world(60, 40);
    let hero = e.make(ShapeKind::Square, Colour::Red, 1.0, 30.0, 20.0, String::new());
    let coin = e.make(ShapeKind::Square, Colour::Yellow, 1.0, 31.0, 20.0, String::new());
    e.set_camera(Some(Target::Thing(hero)));
    assert_eq!(e.camera(), (19.5, 12.0));
    assert_eq!(e.hit(320.0, 240.0), Some(hero));
    assert_eq!(e.hit(352.0, 240.0), Some(coin));
    // Where the hero would be with no camera hits nothing.
    assert_eq!(e.hit(29.5 * 32.0, 19.5 * 32.0), None);
    // An on screen thing is checked first, even though it was made first.
    let hud = e.make(ShapeKind::Square, Colour::Blue, 2.0, 12.0, 8.0, String::new());
    e.thing_mut(hud).on_screen = true;
    assert_eq!(e.hit(352.0, 240.0), Some(hud));
    assert_eq!(e.hit(320.0, 240.0), Some(hero));
}

#[test]
fn draw_list_has_only_visible_things() {
    let mut e = Engine::new();
    e.set_world(200, 200);
    let picture = e.names().picture("tree").expect("tree");
    for y in 1..=200 {
        for x in 1..=200 {
            e.make_picture(picture, 1.0, x as f64, y as f64);
        }
    }
    let hero = e.make(ShapeKind::Square, Colour::Red, 1.0, 100.0, 100.0, String::new());
    e.set_camera(Some(Target::Thing(hero)));
    let count = |e: &Engine| e.draw_list().iter().filter(|i| matches!(i, DrawItem::Picture { .. })).count();
    assert!(count(&e) > 0);
    assert!(count(&e) <= (20 + 2 + 1) * (15 + 2 + 1), "{}", count(&e));
    e.set_camera(None);
    assert!(count(&e) <= (20 + 2 + 1) * (15 + 2 + 1));
}

#[test]
fn camera_shape_error() {
    let m = "A `camera` line looks like `camera follows hero`.";
    assert_eq!(err("hero = circle\ncamera hero\n"), (2, m.into()));
    assert_eq!(err("hero = circle\ncamera\n"), (2, m.into()));
    assert_eq!(err("hero = circle\ncamera follows\n"), (2, m.into()));
}

#[test]
fn on_screen_error() {
    let m = "`on` is used as `on screen`, like `label = text \"Coins: 0\" on screen at 1, 1`.";
    assert_eq!(err("a = circle red on at 1, 1\n"), (1, m.into()));
    assert_eq!(err("a = circle red on screens\n"), (1, m.into()));
    assert_eq!(err("a = picture knight on\n"), (1, m.into()));
}

#[test]
fn camera_without_a_game_is_games_only() {
    let (line, m) = err("camera follows hero\n");
    assert_eq!(line, 1);
    assert!(m.starts_with("`camera` works in games."), "{m}");
}

#[test]
fn camera_group_with_many_members_fails() {
    let src = "c is coin\nworld\n    c.c\ncamera follows coin\n";
    let p = build(src);
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    let GameState::Failed(e) = out.state else { panic!("expected a failure") };
    assert_eq!(e.message, "coin has 2 things in it. Inside a `when` block, use `that coin`.");
    assert_eq!(e.line, 4);
}

#[test]
fn on_screen_things_are_not_kept_inside_a_small_world() {
    // A 10 x 3 world: the screen is bigger than the world, but the label stays where it was put.
    let src = "@ is hero, picture knight\nworld\n    @.........\n    ..........\n    ..........\nlabel = text \"Lives: 3\" on screen at 16, 13\n";
    let p = build(src);
    let (g, _) = first_frame(&p);
    let t = g.engine().thing(ThingId(1));
    assert!(t.on_screen);
    assert_eq!((t.x, t.y), (16.0, 13.0));
}

#[test]
fn on_screen_labels_stay_in_a_world_short_on_one_axis() {
    // 60 x 5 with the camera following: it scrolls along x only, and the label does not move.
    let extra = "hero moves with arrow keys\nspeed of hero = 20\nlabel = text \"Score\" on screen at 18, 12\n";
    let p = build(&world_with_hero(60, 5, 2, 2, extra));
    let (mut g, out) = first_frame(&p);
    let label = |g: &Game| {
        let t = g.engine().thing(ThingId(1));
        (t.x, t.y)
    };
    assert_eq!(label(&g), (18.0, 12.0));
    let before = out.draw.iter().find(|i| matches!(i, DrawItem::Text { .. })).cloned().expect("label drawn");
    let out = walk_right(&mut g, 60);
    let (cx, cy) = g.engine().camera();
    assert!(cx > 0.0 && cy == 0.0, "{cx} {cy}");
    assert_eq!(label(&g), (18.0, 12.0));
    assert_eq!(out.draw.iter().find(|i| matches!(i, DrawItem::Text { .. })).cloned(), Some(before));
}

#[test]
fn on_screen_circles_squares_and_pictures_keep_their_place() {
    let src = "@ is hero, picture knight\nworld\n    @.........\n    ..........\n    ..........\n\
        a = circle red on screen at 16, 13\nb = square blue on screen at 18, 12\nc = picture coin on screen at 15, 14\n";
    let p = build(src);
    let (g, _) = first_frame(&p);
    let at = |i: u32| {
        let t = g.engine().thing(ThingId(i));
        (t.x, t.y)
    };
    assert_eq!(at(1), (16.0, 13.0));
    assert_eq!(at(2), (18.0, 12.0));
    assert_eq!(at(3), (15.0, 14.0));
}

#[test]
fn on_screen_things_are_kept_inside_the_screen() {
    let src = "@ is hero, picture knight\nworld\n    @.........\n    ..........\n    ..........\nb = square blue on screen at 25, 20\n";
    let p = build(src);
    let (mut g, _) = first_frame(&p);
    let t = g.engine().thing(ThingId(1));
    assert_eq!((t.x, t.y), (20.0, 15.0));
    // Jumping and moving keep it on the screen too.
    let big = "@ is hero, picture knight\nworld\n    @.........\n    ..........\n    ..........\nb = square blue on screen at 5, 5\nmove b to 30, 30\n";
    let p = build(big);
    g = first_frame(&p).0;
    let t = g.engine().thing(ThingId(1));
    assert_eq!((t.x, t.y), (20.0, 15.0));
    let moved = "@ is hero, picture knight\nworld\n    @.........\nb = square blue on screen at 19, 5\nmove b right 9\n";
    let p = build(moved);
    let t = first_frame(&p).0.engine().thing(ThingId(1)).x;
    assert_eq!(t, 20.0);
}
