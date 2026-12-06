//! The engine's world: groups, solid things, edges and ground.

use monsoon::{
    assets::AssetNames,
    compile::compile,
    engine::*,
    game::*,
};

fn frame(src: &str) -> (monsoon::bytecode::Program, FrameOutput) {
    let program = compile(src).unwrap_or_else(|e| panic!("{}", e.message));
    let out = {
        let mut game = Game::with_names(&program, AssetNames::builtin(), Box::new(|| 0.0));
        game.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] })
    };
    (program, out)
}

fn game_of(program: &monsoon::bytecode::Program) -> Game<'_> {
    let mut game = Game::with_names(program, AssetNames::builtin(), Box::new(|| 0.0));
    let out = game.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    game
}

fn square(e: &mut Engine, x: f64, y: f64, size: f64) -> ThingId {
    e.make(ShapeKind::Square, Colour::Red, size, x, y, String::new())
}

/// An engine with a 20 x 15 world and solid walls at these places.
fn walled(walls: &[(f64, f64)]) -> Engine {
    let mut e = Engine::new();
    e.set_world(20, 15);
    let g = e.add_group("wall", None, true, false);
    for &(x, y) in walls {
        e.add_member(g, x, y);
    }
    e
}

#[test]
fn map_tiles_become_things() {
    let src = "T is tree, solid\nc is coin\n@ is hero, picture knight\nworld\n    T.c\n    .@.\n    TTT\n";
    let program = compile(src).unwrap();
    let game = game_of(&program);
    let e = game.engine();
    let at = |id: ThingId| (e.thing(id).x, e.thing(id).y);
    let trees = e.members(GroupId(0));
    assert_eq!(e.group_name(GroupId(0)), "tree");
    assert_eq!(trees.iter().map(|&t| at(t)).collect::<Vec<_>>(), [(1.0, 1.0), (1.0, 3.0), (2.0, 3.0), (3.0, 3.0)]);
    assert!(trees.iter().all(|&t| e.thing(t).solid && e.thing(t).group == Some(GroupId(0))));
    let coins = e.members(GroupId(1));
    assert_eq!(coins.iter().map(|&t| at(t)).collect::<Vec<_>>(), [(3.0, 1.0)]);
    assert!(!e.thing(coins[0]).solid);
    assert_eq!(e.group_name(GroupId(2)), "hero");
    assert_eq!(e.members(GroupId(2)).iter().map(|&t| at(t)).collect::<Vec<_>>(), [(2.0, 2.0)]);
    assert_eq!(e.world_size(), (3.0, 3.0));
}

#[test]
fn move_into_a_wall_stops_flush() {
    let mut e = walled(&[(4.0, 2.0)]);
    let hero = square(&mut e, 2.0, 2.0, 1.0);
    e.move_by(hero, 5.0, 0.0);
    assert_eq!(e.thing(hero).x, 3.0);
}

#[test]
fn slides_along_a_wall() {
    let mut e = walled(&[(4.0, 2.0)]);
    let hero = square(&mut e, 3.0, 2.0, 1.0);
    e.move_by(hero, 1.0, 1.0);
    assert_eq!((e.thing(hero).x, e.thing(hero).y), (3.0, 3.0));
}

#[test]
fn long_move_stops_at_the_first_wall() {
    let mut e = walled(&[(5.0, 2.0), (9.0, 2.0)]);
    let hero = square(&mut e, 2.0, 2.0, 1.0);
    e.move_by(hero, 10.0, 0.0);
    assert_eq!(e.thing(hero).x, 4.0);
}

#[test]
fn thing_inside_a_wall_can_walk_out() {
    let src = "T is tree, solid\nworld\n    ...........\n    ...........\n    ...........\n    ..T........\nplayer = square red size 1 at 1, 1\nmove player to 3, 4\nmove player right 1\n";
    let (program, _) = frame(src);
    let game = game_of(&program);
    let player = game.engine().thing(ThingId(1));
    assert_eq!((player.x, player.y), (4.0, 4.0));
}

#[test]
fn edges_are_solid() {
    let mut e = Engine::new();
    e.set_world(20, 15);
    let small = square(&mut e, 3.0, 5.0, 1.0);
    e.move_by(small, -50.0, 0.0);
    assert_eq!(e.thing(small).x, 1.0);
    let big = square(&mut e, 3.0, 5.0, 2.0);
    e.move_by(big, -50.0, 0.0);
    assert_eq!(e.thing(big).x, 1.5);
    e.move_by(big, 99.0, 99.0);
    assert_eq!((e.thing(big).x, e.thing(big).y), (19.5, 14.5));
}

#[test]
fn jumps_land_exactly_inside_the_edges() {
    let src = "T is tree, solid\nworld\n    ...........\n    ...........\n    ...........\n    ..T........\nplayer = square red size 1 at 1, 1\nx of player = 30\ny of player = -4\n";
    let program = compile(src).unwrap();
    let game = game_of(&program);
    let p = game.engine().thing(ThingId(1));
    assert_eq!((p.x, p.y), (11.0, 1.0));

    let src = "T is tree, solid\nworld\n    ...........\n    ...........\n    ...........\n    ..T........\nplayer = square red size 1 at 1, 1\nmove player to 3, 4\n";
    let program = compile(src).unwrap();
    let game = game_of(&program);
    let p = game.engine().thing(ThingId(1));
    assert_eq!((p.x, p.y), (3.0, 4.0));

    let program = compile("player = square red size 1 at 5, 5\nx of player = 30\n").unwrap();
    let game = game_of(&program);
    assert_eq!(game.engine().thing(ThingId(0)).x, 20.0);
}

#[test]
fn non_solid_things_pass_through() {
    let mut e = Engine::new();
    e.set_world(20, 15);
    let g = e.add_group("coin", None, false, false);
    e.add_member(g, 4.0, 2.0);
    let hero = square(&mut e, 2.0, 2.0, 1.0);
    e.move_by(hero, 5.0, 0.0);
    assert_eq!(e.thing(hero).x, 7.0);
}

#[test]
fn removed_and_the_mover_itself_never_block() {
    let mut e = walled(&[(4.0, 2.0)]);
    let wall = e.members(GroupId(0))[0];
    e.remove(wall);
    let hero = square(&mut e, 2.0, 2.0, 1.0);
    e.move_by(hero, 5.0, 0.0);
    assert_eq!(e.thing(hero).x, 7.0);
    // A solid thing is blocked by other solid things, never by itself.
    let mut e = walled(&[(4.0, 2.0), (2.0, 2.0)]);
    let mover = e.members(GroupId(0))[1];
    e.move_by(mover, 5.0, 0.0);
    assert_eq!(e.thing(mover).x, 3.0);
}

#[test]
fn solid_look_up_follows_moves() {
    let mut e = walled(&[(4.0, 2.0)]);
    let wall = e.members(GroupId(0))[0];
    e.jump(wall, 4.0, 9.0);
    let hero = square(&mut e, 2.0, 2.0, 1.0);
    e.move_by(hero, 5.0, 0.0);
    assert_eq!(e.thing(hero).x, 7.0);
    // The wall is at 4, 9 now: the old place is free and the new one blocks.
    e.jump(hero, 2.0, 9.0);
    e.move_by(hero, 5.0, 0.0);
    assert_eq!(e.thing(hero).x, 3.0);
}

#[test]
fn touching_edge_uses_the_world() {
    let mut e = Engine::new();
    e.set_world(30, 10);
    let t = square(&mut e, 21.0, 5.0, 1.0);
    assert!(!e.touching_edge(t));
    e.jump(t, 40.0, 5.0);
    assert!(e.touching_edge(t));
}

fn ground_items(out: &FrameOutput) -> Vec<&DrawItem> {
    out.draw.iter().filter(|d| matches!(d, DrawItem::Ground { .. })).collect()
}

#[test]
fn ground_is_drawn_first() {
    let (_, out) = frame("T is tree, solid\nc is coin\nworld\n    cT\n");
    let names = AssetNames::builtin();
    let (grass, tree, coin) = (names.picture("grass").unwrap(), names.picture("tree").unwrap(), names.picture("coin").unwrap());
    assert_eq!(out.draw[0], DrawItem::Clear(Colour::Black));
    assert_eq!(out.draw[1], DrawItem::Ground { picture: grass, x: 0.0, y: 0.0, columns: 2, rows: 1 });
    assert_eq!(out.draw[2], DrawItem::Picture { x: 48.0, y: 16.0, side: 32.0, picture: tree, flip: false });
    assert_eq!(out.draw[3], DrawItem::Picture { x: 16.0, y: 16.0, side: 32.0, picture: coin, flip: false });
}

#[test]
fn ground_line_changes_the_ground() {
    let names = AssetNames::builtin();
    let dirt = names.picture("dirt").unwrap();
    let (_, out) = frame("T is tree\nground dirt\nworld\n    T\n");
    assert!(matches!(ground_items(&out)[..], [DrawItem::Ground { picture, columns: 1, rows: 1, .. }] if *picture == dirt));
    // No world: no ground until a `ground` line runs.
    let (_, out) = frame("ball = circle red\n");
    assert!(ground_items(&out).is_empty());
    let (_, out) = frame("ground dirt\n");
    assert_eq!(out.draw[1], DrawItem::Ground { picture: dirt, x: 0.0, y: 0.0, columns: 20, rows: 15 });
}
