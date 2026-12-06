//! The game window: drawing the draw list with macroquad.
//!
//! Everything is laid out in view pixels (640 x 480) and scaled to the window
//! with black bars around it. This is the only file that talks to macroquad.

use crate::engine::{Colour, DrawItem, COLUMNS, ROWS, TILE};
use macroquad::prelude::*;

const VIEW_W: f32 = (COLUMNS * TILE) as f32;
const VIEW_H: f32 = (ROWS * TILE) as f32;

/// Where the view sits inside the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letterbox {
    pub scale: f32,
    pub left: f32,
    pub top: f32,
}

/// Picks the biggest whole-number scale that fits, or shrinks to fit if even
/// one-to-one is too big, and centres the view.
pub fn letterbox(window_w: f32, window_h: f32) -> Letterbox {
    let whole = (window_w / VIEW_W).min(window_h / VIEW_H).floor();
    let scale = if whole >= 1.0 { whole } else { (window_w / VIEW_W).min(window_h / VIEW_H) };
    Letterbox { scale, left: (window_w - VIEW_W * scale) / 2.0, top: (window_h - VIEW_H * scale) / 2.0 }
}

/// Turns a point on the window into view pixels.
pub fn to_view(lb: &Letterbox, sx: f32, sy: f32) -> (f64, f64) {
    (((sx - lb.left) / lb.scale) as f64, ((sy - lb.top) / lb.scale) as f64)
}

fn colour(c: Colour) -> Color {
    let (r, g, b) = c.rgb();
    Color::from_rgba(r, g, b, 255)
}

/// Draws centred text with its middle at (cx, cy), in window pixels.
fn centred_text(text: &str, cx: f32, cy: f32, size: f32, c: Color) {
    if text.is_empty() {
        return;
    }
    let font_size = size.round().clamp(1.0, 2000.0) as u16;
    let dims = measure_text(text, None, font_size, 1.0);
    draw_text(text, cx - dims.width / 2.0, cy - dims.height / 2.0 + dims.offset_y, font_size as f32, c);
}

/// Breaks text into lines no wider than `max_w` window pixels.
fn wrap(text: &str, font_size: u16, max_w: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let tried = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && measure_text(&tried, None, font_size, 1.0).width > max_w {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = tried;
            }
        }
        lines.push(line);
    }
    lines
}

/// A dark box in the middle of the view with wrapped text inside.
fn message_box(text: &str, lb: &Letterbox) {
    let s = lb.scale;
    let font_size = (16.0 * s).round().max(1.0) as u16;
    let lines = wrap(text, font_size, (VIEW_W - 64.0) * s);
    let line_h = 22.0 * s;
    let box_h = line_h * lines.len() as f32 + 32.0 * s;
    let box_y = lb.top + (VIEW_H * s - box_h) / 2.0;
    draw_rectangle(lb.left + 16.0 * s, box_y, (VIEW_W - 32.0) * s, box_h, Color::from_rgba(20, 20, 20, 235));
    for (i, line) in lines.iter().enumerate() {
        centred_text(line, lb.left + VIEW_W * s / 2.0, box_y + 16.0 * s + line_h * (i as f32 + 0.5), font_size as f32, WHITE);
    }
}

/// Draws one frame's draw list. Outside the view stays black.
pub fn render(items: &[DrawItem], lb: &Letterbox) {
    clear_background(BLACK);
    let s = lb.scale;
    for item in items {
        match item {
            DrawItem::Clear(c) => {
                draw_rectangle(lb.left, lb.top, VIEW_W * s, VIEW_H * s, colour(*c));
            }
            DrawItem::Circle { x, y, diameter, colour: c } => {
                draw_poly(lb.left + *x as f32 * s, lb.top + *y as f32 * s, 64, *diameter as f32 * s / 2.0, 0.0, colour(*c));
            }
            DrawItem::Square { x, y, side, colour: c } => {
                let side = *side as f32 * s;
                draw_rectangle(lb.left + *x as f32 * s - side / 2.0, lb.top + *y as f32 * s - side / 2.0, side, side, colour(*c));
            }
            DrawItem::Text { x, y, height, colour: c, text } => {
                centred_text(text, lb.left + *x as f32 * s, lb.top + *y as f32 * s, *height as f32 * s, colour(*c));
            }
            DrawItem::Messages(lines) => {
                let font_size = 16.0 * s;
                let line_h = 20.0 * s;
                let n = lines.len() as f32;
                for (i, line) in lines.iter().enumerate() {
                    let y = lb.top + VIEW_H * s - 8.0 * s - line_h * (n - i as f32 - 1.0);
                    draw_text(line, lb.left + 8.0 * s, y, font_size, WHITE);
                }
            }
            DrawItem::ErrorBox(text) | DrawItem::Banner(text) => message_box(text, lb),
        }
    }
    // Keep anything drawn past the edges of the view hidden behind the bars.
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, lb.left, h, BLACK);
    draw_rectangle(lb.left + VIEW_W * s, 0.0, w, h, BLACK);
    draw_rectangle(0.0, 0.0, w, lb.top, BLACK);
    draw_rectangle(0.0, lb.top + VIEW_H * s, w, h, BLACK);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_scales_by_whole_numbers_and_is_centred() {
        let lb = letterbox(1920.0, 1080.0);
        assert_eq!((lb.scale, lb.left, lb.top), (2.0, 320.0, 60.0));
        let small = letterbox(320.0, 480.0);
        assert_eq!((small.scale, small.left, small.top), (0.5, 0.0, 120.0));
        assert_eq!(to_view(&lb, 320.0 + 640.0, 60.0 + 480.0), (320.0, 240.0));
    }
}
