use monsoon::engine::*;

fn e() -> Engine { Engine::new() }

#[test]
fn a_default_circle_sits_in_the_middle_of_the_view() {
    let mut g = e();
    g.make(ShapeKind::Circle, Colour::White, 1.0, 10.5, 8.0, String::new());
    assert_eq!(g.draw_list(), vec![
        DrawItem::Clear(Colour::Black),
        DrawItem::Circle { x: 320.0, y: 240.0, diameter: 32.0, colour: Colour::White },
    ]);
}
#[test]
fn tile_one_one_is_the_top_left_tile() {
    let mut g = e();
    g.make(ShapeKind::Square, Colour::Red, 1.0, 1.0, 1.0, String::new());
    assert_eq!(g.draw_list()[1], DrawItem::Square { x: 16.0, y: 16.0, side: 32.0, colour: Colour::Red });
    // Changed for worlds: a size 2 square placed at 1, 1 is kept inside the edges, at 1.5, 1.5.
    let mut g = e();
    g.make(ShapeKind::Square, Colour::Red, 2.0, 1.0, 1.0, String::new());
    assert_eq!(g.draw_list()[1], DrawItem::Square { x: 32.0, y: 32.0, side: 64.0, colour: Colour::Red });
}
#[test]
fn text_is_drawn_point_six_tiles_tall_per_size() {
    let mut g = e();
    g.make(ShapeKind::Text, Colour::Yellow, 2.0, 3.0, 2.0, "Hi".into());
    assert_eq!(g.draw_list()[1], DrawItem::Text { x: 80.0, y: 48.0, height: 38.4, colour: Colour::Yellow, text: "Hi".into() });
}
#[test]
fn circles_touch_only_when_they_overlap() {
    let mut g = e();
    let a = g.make(ShapeKind::Circle, Colour::Red, 1.0, 5.0, 5.0, String::new());
    let b = g.make(ShapeKind::Circle, Colour::Red, 1.0, 6.0, 5.0, String::new());
    assert!(!g.touching(a, b)); // just meeting
    g.thing_mut(b).x = 5.9;
    assert!(g.touching(a, b));
}
#[test]
fn a_circle_and_a_square_touch_by_the_nearest_point() {
    let mut g = e();
    let c = g.make(ShapeKind::Circle, Colour::Red, 1.0, 5.0, 5.0, String::new());
    let s = g.make(ShapeKind::Square, Colour::Red, 1.0, 5.9, 5.9, String::new());
    // nearest square corner (5.4, 5.4) is 0.566 from the centre, more than the radius 0.5
    assert!(!g.touching(c, s));
    g.thing_mut(s).x = 5.6; g.thing_mut(s).y = 5.0;
    assert!(g.touching(c, s));
}
#[test]
fn removed_shapes_never_touch_and_are_not_drawn() {
    let mut g = e();
    let a = g.make(ShapeKind::Square, Colour::Red, 1.0, 5.0, 5.0, String::new());
    let b = g.make(ShapeKind::Square, Colour::Red, 1.0, 5.0, 5.0, String::new());
    g.remove(b);
    assert!(!g.touching(a, b));
    assert_eq!(g.draw_list().len(), 2);
}
#[test]
fn touching_the_edge_counts_reaching_it() {
    let mut g = e();
    let a = g.make(ShapeKind::Circle, Colour::Red, 1.0, 1.0, 8.0, String::new());
    assert!(g.touching_edge(a)); // left side at 0.5
    g.thing_mut(a).x = 1.01;
    assert!(!g.touching_edge(a));
    g.thing_mut(a).y = 1_000_000.0;
    assert!(g.touching_edge(a));
}
#[test]
fn a_click_hits_the_last_made_shape_under_it() {
    let mut g = e();
    let a = g.make(ShapeKind::Square, Colour::Red, 2.0, 10.5, 8.0, String::new());
    let b = g.make(ShapeKind::Circle, Colour::Red, 1.0, 10.5, 8.0, String::new());
    assert_eq!(g.hit(320.0, 240.0), Some(b));
    assert_eq!(g.hit(300.0, 222.0), Some(a)); // inside the square, outside the circle
    assert_eq!(g.hit(5.0, 5.0), None);
}
#[test]
fn colours_know_their_names() {
    assert_eq!(Colour::from_name("grey"), Some(Colour::Grey));
    assert_eq!(Colour::from_name("gray"), None);
    assert_eq!(Colour::Red.rgb(), (230, 41, 55));
    assert_eq!(Colour::ALL.map(|c| c.name()).join(", "), "red, orange, yellow, green, blue, purple, pink, brown, black, white, grey");
}
#[test]
fn a_removed_shape_never_touches_the_edge() {
    let mut g = e();
    let a = g.make(ShapeKind::Circle, Colour::Red, 1.0, 1.0, 8.0, String::new());
    assert!(g.touching_edge(a));
    g.remove(a);
    assert!(!g.touching_edge(a));
}

// ---- pictures, the clock and sounds ----
use monsoon::assets::{AssetNames, PictureId, SoundId};

fn id(name: &str) -> PictureId { AssetNames::builtin().picture(name).unwrap() }
fn picture_at(g: &Engine, t: ThingId) -> DrawItem { g.draw_list().into_iter().find(|d| matches!(d, DrawItem::Picture { .. })).unwrap_or_else(|| panic!("no picture for {t:?}")) }

#[test]
fn a_picture_is_drawn_in_its_size_by_size_box() {
    let mut g = e();
    let t = g.make_picture(id("knight"), 2.0, 3.0, 2.0);
    assert_eq!(g.thing(t).kind, ShapeKind::Picture);
    assert_eq!(g.thing(t).picture, Some(id("knight")));
    assert_eq!(g.draw_list()[1], DrawItem::Picture { x: 80.0, y: 48.0, side: 64.0, picture: id("knight"), flip: false });
    assert_eq!(g.names().picture_name(id("knight")), "knight");
}
#[test]
fn a_character_bobs_two_pixels_on_odd_150ms_slots_while_moving() {
    let mut g = e();
    let t = g.make_picture(id("knight"), 1.0, 10.0, 8.0);
    g.tick(0.16); // slot 1 (odd) but made, not moved
    assert_eq!(picture_at(&g, t), DrawItem::Picture { x: 304.0, y: 240.0, side: 32.0, picture: id("knight"), flip: false });
    g.set_position(t, 9.0, 8.0); // x went down: faces left
    assert_eq!(picture_at(&g, t), DrawItem::Picture { x: 272.0, y: 238.0, side: 32.0, picture: id("knight"), flip: true });
    g.tick(0.1); // clock 0.26, slot 1, 0.1 s since the move
    assert!(matches!(picture_at(&g, t), DrawItem::Picture { y, .. } if y == 238.0));
    g.tick(0.1); // clock 0.36, slot 2 (even)
    assert!(matches!(picture_at(&g, t), DrawItem::Picture { y, flip: true, .. } if y == 240.0));
    g.tick(0.1); // clock 0.46, slot 3 (odd) but 0.3 s since the move: still
    assert!(matches!(picture_at(&g, t), DrawItem::Picture { y, flip: true, .. } if y == 240.0));
}
#[test]
fn facing_follows_x_and_ignores_y() {
    let mut g = e();
    let t = g.make_picture(id("wizard"), 1.0, 5.0, 5.0);
    g.set_position(t, 5.0, 4.0);
    assert!(matches!(picture_at(&g, t), DrawItem::Picture { flip: false, .. }));
    g.set_position(t, 4.0, 4.0);
    assert!(matches!(picture_at(&g, t), DrawItem::Picture { flip: true, .. }));
    g.set_position(t, 4.0, 6.0);
    assert!(matches!(picture_at(&g, t), DrawItem::Picture { flip: true, .. }));
    g.set_position(t, 5.0, 6.0);
    assert!(matches!(picture_at(&g, t), DrawItem::Picture { flip: false, .. }));
}
#[test]
fn a_coin_and_a_circle_never_bob_or_flip() {
    let mut g = e();
    let c = g.make_picture(id("coin"), 1.0, 5.0, 5.0);
    g.tick(0.16);
    g.set_position(c, 4.0, 5.0);
    assert_eq!(picture_at(&g, c), DrawItem::Picture { x: 112.0, y: 144.0, side: 32.0, picture: id("coin"), flip: false });
}
#[test]
fn a_picture_is_touched_and_clicked_by_its_whole_box() {
    let mut g = e();
    let p = g.make_picture(id("chest"), 2.0, 5.0, 5.0); // covers 4..6
    let s = g.make(ShapeKind::Square, Colour::Red, 1.0, 6.6, 5.0, String::new()); // 6.1..7.1
    assert!(!g.touching(p, s));
    g.thing_mut(s).x = 6.3;
    assert!(g.touching(p, s));
    let c = g.make(ShapeKind::Circle, Colour::Red, 1.0, 6.4, 5.0, String::new()); // reaches 5.9
    assert!(g.touching(p, c));
    assert_eq!(g.hit(150.0, 150.0), Some(p)); // tile (5.2, 5.2) is inside the 4..6 box
    assert_eq!(g.hit(10.0, 10.0), None);
}
#[test]
fn queued_sounds_are_capped_and_not_repeated() {
    let mut g = e();
    for i in 0..12u16 { g.queue_sound(SoundCmd::Play(SoundId(i))); }
    g.queue_sound(SoundCmd::Play(SoundId(0)));
    let out = g.take_sounds();
    assert_eq!(out, (0..8u16).map(|i| SoundCmd::Play(SoundId(i))).collect::<Vec<_>>());
    assert!(g.take_sounds().is_empty(), "taking empties the queue");
}
#[test]
fn only_the_last_music_command_counts() {
    let mut g = e();
    g.queue_sound(SoundCmd::Music(SoundId(1)));
    g.queue_sound(SoundCmd::Play(SoundId(2)));
    g.queue_sound(SoundCmd::StopMusic);
    g.queue_sound(SoundCmd::Music(SoundId(3)));
    assert_eq!(g.take_sounds(), vec![SoundCmd::Play(SoundId(2)), SoundCmd::Music(SoundId(3))]);
    g.queue_sound(SoundCmd::Music(SoundId(1)));
    g.queue_sound(SoundCmd::StopMusic);
    assert_eq!(g.take_sounds(), vec![SoundCmd::StopMusic]);
}
