use monsoon::{compile::compile, engine::*, host::Host, vm::{Step, Vm}};

struct StageHost { engine: Engine, shown: Vec<String> }
impl Host for StageHost {
    fn show(&mut self, t: &str) { self.shown.push(t.into()); }
    fn ask(&mut self, _: &str) -> Option<String> { None }
    fn sleep(&mut self, _: f64) {}
    fn random(&mut self) -> f64 { 0.0 }
    fn stage(&mut self) -> Option<&mut Engine> { Some(&mut self.engine) }
}
fn run(src: &str) -> (StageHost, Step) {
    let p = compile(src).unwrap();
    let mut h = StageHost { engine: Engine::new(), shown: vec![] };
    let step = Vm::new(&p).run(&mut h, 100_000);
    (h, step)
}
fn err(src: &str) -> (usize, String) {
    match run(src).1 { Step::Error(e) => (e.line, e.message), s => panic!("{s:?}") }
}

#[test]
fn shapes_are_made_moved_and_read() {
    let (h, step) = run("ball = circle red size 2 at 3, 4\nmove ball right 1.5\nmove ball up 1\nprint x of ball\nprint y of ball\nprint colour of ball\nprint ball");
    assert_eq!(step, Step::Finished);
    assert_eq!(h.shown, vec!["4.5", "3", "red", "a circle"]);
    assert_eq!(h.engine.thing(ThingId(0)).size, 2.0);
}
#[test]
fn background_and_colours_from_values() {
    let (h, _) = run("c = \"blue\"\nbackground c\nb = square\ncolour of b = green");
    assert_eq!(h.engine.draw_list()[0], DrawItem::Clear(Colour::Blue));
    assert_eq!(h.engine.thing(ThingId(0)).colour, Colour::Green);
}
#[test]
fn text_shapes_show_any_value() {
    let (h, _) = run("score = 3\nlabel = text \"x\"\ntext of label = \"Score: \" + score\nprint text of label");
    assert_eq!(h.shown, vec!["Score: 3"]);
}
#[test]
fn shape_mistakes_have_friendly_messages() {
    assert_eq!(err("x = 5\nmove x left 1"), (2, "`move` needs a shape, like `ball = circle red`, but this is a number.".into()));
    assert_eq!(err("b = circle\nmove b left \"far\""), (2, "`move` needs a number, like `move ball left 1`.".into()));
    assert_eq!(err("b = circle\ncolour of b = \"teal\""), (2, "Monsoon doesn't know the colour \"teal\". Colours: red, orange, yellow, green, blue, purple, pink, brown, black, white, grey.".into()));
    assert_eq!(err("b = circle\ntext of b = \"hi\""), (2, "Only a text shape has `text of`, like `label = text \"Hi\"`.".into()));
    assert_eq!(err("b = circle\nremove b\nmove b left 1"), (3, "That circle has been removed from the game.".into()));
}
#[test]
fn sizes_must_be_positive_and_far_shapes_touch_the_edge() {
    assert_eq!(err("b = circle\nsize of b = 0"), (2, "A size must be more than 0.".into()));
    assert_eq!(err("b = circle\nsize of b = -3"), (2, "A size must be more than 0.".into()));
    assert_eq!(err("b = circle size 0"), (1, "A size must be more than 0.".into()));
    let (h, _) = run("b = circle\nx of b = 1000000");
    assert!(h.engine.touching_edge(ThingId(0)));
}
