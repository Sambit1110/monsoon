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
    g.make(ShapeKind::Square, Colour::Red, 2.0, 1.0, 1.0, String::new());
    assert_eq!(g.draw_list()[1], DrawItem::Square { x: 16.0, y: 16.0, side: 64.0, colour: Colour::Red });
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
