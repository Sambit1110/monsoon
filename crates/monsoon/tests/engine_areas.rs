//! Areas in the engine: building every area, only the current area is live, and doors.

use monsoon::{
    areas::{beside, partner},
    assets::AssetNames,
    ast::{Key, KeySet},
    bytecode::{Door, Program},
    compile::compile,
    engine::*,
    game::*,
};

const DT: f64 = 1.0 / 60.0;

const LEGEND: &str = "@ is hero, picture knight\nT is tree, solid\nR is rock, solid\nc is coin\ns is slime\np is potion\nm is sign\n";

fn build(src: &str) -> Program {
    compile(&format!("{LEGEND}{src}")).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.message))
}

fn start(p: &Program) -> Game<'_> {
    let mut g = Game::new(p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    g
}

/// Runs one frame with these keys held, giving back what it printed and played.
fn step(g: &mut Game, keys: &[Key]) -> FrameOutput {
    let out = g.frame(&FrameInput { dt: DT, keys_down: keys.to_vec(), clicks: vec![] });
    assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
    out
}

/// Holds keys until the game is in `area` (at most 600 frames), collecting the sounds.
fn hold_until(g: &mut Game, keys: &[Key], area: AreaId) -> Vec<SoundCmd> {
    let mut sounds = Vec::new();
    for _ in 0..600 {
        if g.engine().area() == area {
            return sounds;
        }
        sounds.extend(step(g, keys).sounds);
    }
    panic!("never reached area {area:?}");
}

fn idle(g: &mut Game, n: usize) -> Vec<String> {
    let mut printed = Vec::new();
    for _ in 0..n {
        printed.extend(step(g, &[]).printed);
    }
    printed
}

fn group(e: &Engine, name: &str) -> GroupId {
    (0..e.group_count() as u32).map(GroupId).find(|&g| e.group_name(g) == name).expect("group")
}

fn pos(e: &Engine, id: ThingId) -> (f64, f64) {
    (e.thing(id).x, e.thing(id).y)
}

fn hero(e: &Engine) -> ThingId {
    e.hero().expect("a hero")
}

fn pictures(out: &[DrawItem], picture: Option<monsoon::assets::PictureId>) -> usize {
    out.iter().filter(|d| matches!(d, DrawItem::Picture { picture: p, .. } if Some(*p) == picture)).count()
}

const VILLAGE: AreaId = AreaId(0);
const CAVE: AreaId = AreaId(1);

const WALK: &str = "hero moves with arrow keys
area village
    TTTTTTTT
    T.@...1T
    TTTTTTTT
area cave
    RRRRRR
    R1...R
    RRRRRR
";

#[test]
fn game_starts_in_the_first_area() {
    let p = build(WALK);
    let g = start(&p);
    let e = g.engine();
    assert_eq!(e.area_count(), 2);
    assert_eq!((e.area(), e.area_name(VILLAGE), e.area_name(CAVE)), (VILLAGE, "village", "cave"));
    assert_eq!(e.world_size(), (8.0, 3.0));
    let draw = e.draw_list();
    let names = AssetNames::builtin();
    let drawn = draw.iter().filter(|d| matches!(d, DrawItem::Picture { .. })).count();
    // 18 trees, the hero and the door.
    assert_eq!(drawn, 20);
    assert_eq!(pictures(&draw, names.picture("rock")), 0);
    assert_eq!(pictures(&draw, names.picture("door")), 1);
    assert_eq!(pictures(&draw, names.picture("tree")), 18);
}

#[test]
fn walking_onto_a_door_travels_beside_its_partner() {
    let p = build(WALK);
    let mut g = start(&p);
    let sounds = hold_until(&mut g, &[Key::Right], CAVE);
    let e = g.engine();
    assert_eq!(pos(e, hero(e)), (3.0, 2.0));
    assert_eq!(e.thing(hero(e)).area, CAVE);
    assert_eq!(e.world_size(), (6.0, 3.0));
    let door = AssetNames::builtin().sound("door").unwrap();
    assert_eq!(sounds.iter().filter(|s| **s == SoundCmd::Play(door)).count(), 1);
}

#[test]
fn door_arrival_does_not_bounce() {
    let p = build(WALK);
    let mut g = start(&p);
    hold_until(&mut g, &[Key::Right], CAVE);
    idle(&mut g, 60);
    assert_eq!(g.engine().area(), CAVE);
    hold_until(&mut g, &[Key::Left], VILLAGE);
    let e = g.engine();
    // The tile right of village door 1 is a tree, so the hero arrives on its left.
    assert_eq!(pos(e, hero(e)), (6.0, 2.0));
    idle(&mut g, 60);
    assert_eq!(g.engine().area(), VILLAGE);
}

#[test]
fn walking_back_through_an_open_door_with_the_key_held_does_not_bounce() {
    // Doors in open floor: the hero arrives on the side they face, so a held key walks them on,
    // away from the door, not straight back onto it.
    let p = build(
        "hero moves with arrow keys
area village
    TTTTTTTTTT
    T.@...1..T
    TTTTTTTTTT
area cave
    RRRRRRRRR
    R...1...R
    RRRRRRRRR
",
    );
    let mut g = start(&p);
    hold_until(&mut g, &[Key::Right], CAVE);
    let e = g.engine();
    assert_eq!(pos(e, hero(e)), (6.0, 2.0));
    let sounds = hold_until(&mut g, &[Key::Left], VILLAGE);
    let e = g.engine();
    assert_eq!(pos(e, hero(e)), (6.0, 2.0));
    let mut played = sounds.len();
    for _ in 0..120 {
        played += step(&mut g, &[Key::Left]).sounds.len();
    }
    let e = g.engine();
    assert_eq!(e.area(), VILLAGE);
    assert_eq!(pos(e, hero(e)), (2.0, 2.0));
    assert_eq!(played, 1, "the door sound plays once");
}

#[test]
fn door_with_no_free_side_does_not_bounce() {
    let p = build(
        "hero moves with arrow keys
area village
    TTTTTTTT
    T.@...1T
    TTTTTTTT
area cave
    RRR
    R1R
    RRR
",
    );
    let mut g = start(&p);
    hold_until(&mut g, &[Key::Right], CAVE);
    let e = g.engine();
    assert_eq!(pos(e, hero(e)), (2.0, 2.0));
    idle(&mut g, 60);
    let e = g.engine();
    assert_eq!(e.area(), CAVE);
    assert_eq!(pos(e, hero(e)), (2.0, 2.0));
}

#[test]
fn areas_remember_what_changed() {
    let p = build(
        "hero moves with arrow keys
move potion right 2
when hero touches a coin
    remove that coin
area village
    TTTTTTTTTT
    T.@c....1T
    T....p...T
    TTTTTTTTTT
area cave
    RRRRR
    R1..R
    RRRRR
",
    );
    let mut g = start(&p);
    let e = g.engine();
    let coin = e.members(group(e, "coin"))[0];
    let potion = e.members(group(e, "potion"))[0];
    assert_eq!(pos(e, potion), (8.0, 3.0));
    hold_until(&mut g, &[Key::Right], CAVE);
    assert!(g.engine().thing(coin).removed);
    idle(&mut g, 10);
    hold_until(&mut g, &[Key::Left], VILLAGE);
    let e = g.engine();
    assert_eq!(pos(e, hero(e)), (8.0, 2.0));
    assert!(e.thing(coin).removed);
    assert!(e.members(group(e, "coin")).is_empty());
    assert_eq!(pictures(&e.draw_list(), AssetNames::builtin().picture("coin")), 0);
    assert_eq!(pos(e, potion), (8.0, 3.0));
}

#[test]
fn other_areas_wait() {
    let p = build(
        "hero moves with arrow keys
slime chases hero
when slime touches hero
    print \"ouch\"
area village
    TTTTTTTT
    T@.....1
    TTTTTTTT
area cave
    RRRRRRR
    R1..s.R
    RRRRRRR
",
    );
    let mut g = start(&p);
    let slime = {
        let e = g.engine();
        let s = group(e, "slime");
        assert!(e.members(s).is_empty(), "the slime is not in the village");
        // The slime is found by looking at every thing.
        (0..).map(ThingId).find(|&t| e.thing(t).group == Some(s)).unwrap()
    };
    let at = pos(g.engine(), slime);
    assert_eq!(at, (5.0, 2.0));
    let mut printed = Vec::new();
    // The hero walks over the place where the cave's slime stands, then waits there.
    for _ in 0..60 {
        printed.extend(step(&mut g, &[Key::Right]).printed);
    }
    let e = g.engine();
    assert!((e.thing(hero(e)).x - 5.0).abs() < 0.5, "{:?}", pos(e, hero(e)));
    printed.extend(idle(&mut g, 60));
    assert_eq!(pos(g.engine(), slime), at);
    assert!(printed.is_empty(), "{printed:?}");
    // In the cave, the slime chases the hero and touches them.
    hold_until(&mut g, &[Key::Right], CAVE);
    let printed = idle(&mut g, 60);
    assert_ne!(pos(g.engine(), slime), at);
    assert_eq!(printed, ["ouch"]);
}

#[test]
fn group_commands_reach_this_area_only() {
    let p = build(
        "hero moves with arrow keys
move coin down 1
print x of slime
when space key
    print x of slime
area village
    TTTTTTTT
    T@c.s.1T
    T......T
    TTTTTTTT
area cave
    RRRRRRR
    R1.c.sR
    R.....R
    RRRRRRR
",
    );
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let first = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    assert_eq!(first.printed, ["5"]);
    let e = g.engine();
    let coin = group(e, "coin");
    let coins: Vec<ThingId> = (0..).map(ThingId).filter(|&t| e.thing(t).group == Some(coin)).take(2).collect();
    assert_eq!(coins.iter().map(|&c| pos(e, c)).collect::<Vec<_>>(), [(3.0, 3.0), (4.0, 2.0)]);
    hold_until(&mut g, &[Key::Right], CAVE);
    idle(&mut g, 5);
    let out = step(&mut g, &[Key::Space]);
    assert_eq!(out.printed, ["6"]);
}

const COINS: &str = "area village
    TTTTTTTT
    T@c...1T
    TTTTTTTT
area cave
    RRRRRRR
    R1.c.cR
    RRRRRRR
";

/// Every coin, in the order made: the village coin, then the two cave coins.
fn coins(e: &Engine) -> Vec<ThingId> {
    let coin = group(e, "coin");
    (0..).map(ThingId).filter(|&t| e.thing(t).group == Some(coin)).take(3).collect()
}

#[test]
fn group_looks_set_at_the_top_reach_every_area() {
    let p = build(&format!("hero moves with arrow keys\nsize of coin = 0.5\npicture of coin = \"heart\"\n{COINS}"));
    let g = start(&p);
    let e = g.engine();
    let heart = e.names().picture("heart");
    for c in coins(e) {
        assert_eq!((e.thing(c).area, e.thing(c).size, e.thing(c).picture), (e.thing(c).area, 0.5, heart));
    }
    assert_eq!(e.thing(coins(e)[2]).area, CAVE);
}

#[test]
fn moving_a_group_leaves_other_areas_alone() {
    let p = build(&format!("hero moves with arrow keys\nmove coin left 10\n{COINS}"));
    let g = start(&p);
    let e = g.engine();
    let at: Vec<(f64, f64)> = coins(e).into_iter().map(|c| pos(e, c)).collect();
    // The village coin stops at the tree; the cave coins stay where they are.
    assert_eq!(at, [(2.0, 2.0), (4.0, 2.0), (6.0, 2.0)]);
}

#[test]
fn reading_a_group_that_is_only_in_another_area() {
    let p = build(&format!("hero moves with arrow keys\nprint x of slime\n{}", COINS.replace("R1.c.cR", "R1.cscR")));
    let mut g = Game::new(&p, Box::new(|| 0.0));
    let out = g.frame(&FrameInput { dt: 0.0, keys_down: vec![], clicks: vec![] });
    let GameState::Failed(e) = out.state else { panic!("should fail: {:?}", out.state) };
    assert_eq!((e.line, e.message.as_str()), (9, "There are no slime things in this area."));
}

#[test]
fn things_made_in_code_join_this_area() {
    let p = build(
        "hero moves with arrow keys
label = text \"Hi\" on screen at 2, 2
when hero touches a sign
    ball = circle red at 5, 3
area village
    TTTTTTT
    T@...1T
    TTTTTTT
area cave
    RRRRRRR
    R1.m..R
    R.....R
    RRRRRRR
",
    );
    let circles = |e: &Engine| e.draw_list().iter().filter(|d| matches!(d, DrawItem::Circle { .. })).count();
    let label = |e: &Engine| e.draw_list().iter().filter(|d| matches!(d, DrawItem::Text { text, .. } if text == "Hi")).count();
    let mut g = start(&p);
    assert_eq!(label(g.engine()), 1);
    hold_until(&mut g, &[Key::Right], CAVE);
    assert_eq!(label(g.engine()), 1);
    for _ in 0..60 {
        step(&mut g, &[Key::Right]);
        if circles(g.engine()) > 0 {
            break;
        }
    }
    assert_eq!(circles(g.engine()), 1);
    hold_until(&mut g, &[Key::Left], VILLAGE);
    assert_eq!(circles(g.engine()), 0);
    assert_eq!(label(g.engine()), 1);
}

#[test]
fn each_area_has_its_own_ground() {
    let p = build(
        "hero moves with arrow keys
when hero touches a sign
    ground dirt
area village
    TTTTTTT
    T@...1T
    TTTTTTT
area cave
    RRRRRRR
    R1.m..R
    RRRRRRR
",
    );
    let ground = |e: &Engine| {
        e.draw_list().iter().find_map(|d| match d {
            DrawItem::Ground { picture, .. } => Some(*picture),
            _ => None,
        })
    };
    let names = AssetNames::builtin();
    let mut g = start(&p);
    assert_eq!(ground(g.engine()), names.picture("grass"));
    hold_until(&mut g, &[Key::Right], CAVE);
    assert_eq!(ground(g.engine()), names.picture("grass"));
    for _ in 0..30 {
        step(&mut g, &[Key::Right]);
    }
    assert_eq!(ground(g.engine()), names.picture("dirt"));
    hold_until(&mut g, &[Key::Left], VILLAGE);
    assert_eq!(ground(g.engine()), names.picture("grass"));
    hold_until(&mut g, &[Key::Right], CAVE);
    assert_eq!(ground(g.engine()), names.picture("dirt"));
}

#[test]
fn go_to_arrives_on_the_start_then_beside_the_first_door_then_in_place() {
    let mut e = Engine::new();
    assert_eq!(e.add_area("a", 10, 5), AreaId(0));
    let hero = e.make(ShapeKind::Square, Colour::Red, 1.0, 2.0, 2.0, String::new());
    e.set_behaviour(hero, Some(Behaviour::MovesWith(KeySet::Arrows)));
    let b = e.add_area("b", 6, 4);
    e.set_area(b);
    e.set_start(5, 3);
    let c = e.add_area("c", 8, 8);
    e.set_area(c);
    e.add_door(2, 2, 6);
    e.add_door(1, 4, 4);
    let d = e.add_area("d", 3, 3);
    e.set_area(AreaId(0));
    assert_eq!(e.hero(), Some(hero));
    e.go_to(b);
    assert_eq!((e.area(), pos(&e, hero), e.thing(hero).area), (b, (5.0, 3.0), b));
    // The first door in reading order is door 1, at 4, 4. The hero faces down (as things
    // start), so they arrive below it.
    e.go_to(c);
    assert_eq!((e.area(), pos(&e, hero)), (c, (4.0, 5.0)));
    e.jump(hero, 7.0, 7.0);
    e.go_to(d);
    assert_eq!((e.area(), pos(&e, hero)), (d, (3.0, 3.0)));
    e.go_to(d);
    assert_eq!(e.take_arrivals(), [(b, hero), (c, hero), (d, hero), (d, hero)]);
    assert!(e.take_arrivals().is_empty());
    // Without a hero, only the area changes.
    e.remove(hero);
    e.go_to(AreaId(0));
    assert_eq!(e.area(), AreaId(0));
    assert!(e.take_arrivals().is_empty());
    assert_eq!(e.thing(hero).area, d);
}

#[test]
fn beside_falls_back_to_right_left_down_up() {
    // Facing down tries down first, then right, left and up.
    let size = (5, 5);
    let f = Facing::Down;
    let none = |_: u32, _: u32| false;
    assert_eq!(beside((3, 3), size, f, &none), (3, 4));
    let down = |x: u32, y: u32| (x, y) == (3, 4);
    assert_eq!(beside((3, 3), size, f, &down), (4, 3));
    let right = |x: u32, y: u32| (x, y) == (4, 3) || (x, y) == (3, 4);
    assert_eq!(beside((3, 3), size, f, &right), (2, 3));
    let sides = |x: u32, y: u32| (y == 3 && x != 3) || (x, y) == (3, 4);
    assert_eq!(beside((3, 3), size, f, &sides), (3, 2));
    let all = |x: u32, y: u32| (x, y) != (3, 3);
    assert_eq!(beside((3, 3), size, f, &all), (3, 3));
    // Outside the area is never free.
    assert_eq!(beside((5, 5), size, f, &none), (4, 5));
    assert_eq!(beside((1, 2), (1, 2), f, &none), (1, 1));
    assert_eq!(beside((1, 1), (1, 1), f, &none), (1, 1));
}

#[test]
fn beside_tries_the_facing_side_first() {
    let size = (5, 5);
    let none = |_: u32, _: u32| false;
    assert_eq!(beside((3, 3), size, Facing::Left, &none), (2, 3));
    assert_eq!(beside((3, 3), size, Facing::Right, &none), (4, 3));
    assert_eq!(beside((3, 3), size, Facing::Up, &none), (3, 2));
    assert_eq!(beside((3, 3), size, Facing::Down, &none), (3, 4));
    // A blocked facing side falls back to right, left, down, up, without trying it again.
    let left = |x: u32, y: u32| (x, y) == (2, 3);
    assert_eq!(beside((3, 3), size, Facing::Left, &left), (4, 3));
    let up_right = |x: u32, y: u32| (x, y) == (3, 2) || (x, y) == (4, 3);
    assert_eq!(beside((3, 3), size, Facing::Up, &up_right), (2, 3));
}

#[test]
fn partner_finds_the_other_area() {
    let door = |digit: u8, x: u32| Door { digit, x, y: 1 };
    let doors = [
        (AreaId(0), door(1, 5)),
        (AreaId(1), door(1, 2)),
        (AreaId(1), door(2, 7)),
        (AreaId(2), door(2, 3)),
    ];
    assert_eq!(partner(&doors, AreaId(0), 1), Some((AreaId(1), door(1, 2))));
    assert_eq!(partner(&doors, AreaId(1), 1), Some((AreaId(0), door(1, 5))));
    assert_eq!(partner(&doors, AreaId(1), 2), Some((AreaId(2), door(2, 3))));
    assert_eq!(partner(&doors, AreaId(2), 2), Some((AreaId(1), door(2, 7))));
    assert_eq!(partner(&doors, AreaId(0), 9), None);
}
