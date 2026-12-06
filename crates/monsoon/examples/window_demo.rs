//! Developer-only: shows a fixed draw list in a window. Esc closes it.

use macroquad::prelude::*;
use monsoon::engine::{Colour, DrawItem, Engine, ShapeKind};
use monsoon::window::{letterbox, render};

#[macroquad::main("Monsoon window demo")]
async fn main() {
    let mut engine = Engine::new();
    engine.set_background(Colour::Blue);
    engine.make(ShapeKind::Circle, Colour::Red, 2.0, 10.5, 8.0, String::new());
    engine.make(ShapeKind::Square, Colour::Green, 1.0, 1.0, 1.0, String::new());
    engine.make(ShapeKind::Text, Colour::White, 1.0, 10.5, 2.0, "Hello".into());
    let mut items = engine.draw_list();
    items.push(DrawItem::Messages(vec!["printed line".into()]));
    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        let lb = letterbox(screen_width(), screen_height());
        render(&items, &lb, &[]);
        next_frame().await;
    }
}
