//! Developer-only: shows a fixed draw list in a window. Esc closes it.

use macroquad::prelude::*;
use monsoon::engine::{Colour, DrawItem};
use monsoon::window::{letterbox, render};

#[macroquad::main("Monsoon window demo")]
async fn main() {
    let items = vec![
        DrawItem::Clear(Colour::Blue),
        DrawItem::Circle { x: 320.0, y: 240.0, diameter: 64.0, colour: Colour::Red },
        DrawItem::Square { x: 48.0, y: 48.0, side: 32.0, colour: Colour::Green },
        DrawItem::Text { x: 336.0, y: 64.0, height: 19.2, colour: Colour::White, text: "Hello".into() },
        DrawItem::Messages(vec!["printed line".into()]),
    ];
    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        let lb = letterbox(screen_width(), screen_height());
        render(&items, &lb);
        next_frame().await;
    }
}
