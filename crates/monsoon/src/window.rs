//! The game window: drawing the draw list with macroquad.
//!
//! Everything is laid out in view pixels (640 x 480) and scaled to the window
//! with black bars around it. This is the only file that talks to macroquad.

use crate::ast::Key;
use crate::engine::{Colour, DrawItem, COLUMNS, ROWS, TILE};
use crate::errors::{NO_WINDOW, WORKER_PANIC};
use crate::game::{FixedStep, FrameInput, FrameOutput, STEPS_PER_SECOND};
use crate::terminal::write_stderr;
use macroquad::prelude::*;
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread::JoinHandle;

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
            // Pictures are drawn from their textures once the window loads them.
            DrawItem::Picture { .. } => {}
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

/// What the worker (which runs the game) tells the window.
pub enum ToWindow {
    /// Open the window with this title.
    Open { title: String },
    /// One frame to show.
    Frame(FrameOutput),
    /// The worker is finished with this exit code.
    Done(i32),
}

/// What the window tells the worker.
pub enum FromWindow {
    Frame(FrameInput),
    Quit,
}

const LETTERS: [(KeyCode, char); 26] = [
    (KeyCode::A, 'a'), (KeyCode::B, 'b'), (KeyCode::C, 'c'), (KeyCode::D, 'd'),
    (KeyCode::E, 'e'), (KeyCode::F, 'f'), (KeyCode::G, 'g'), (KeyCode::H, 'h'),
    (KeyCode::I, 'i'), (KeyCode::J, 'j'), (KeyCode::K, 'k'), (KeyCode::L, 'l'),
    (KeyCode::M, 'm'), (KeyCode::N, 'n'), (KeyCode::O, 'o'), (KeyCode::P, 'p'),
    (KeyCode::Q, 'q'), (KeyCode::R, 'r'), (KeyCode::S, 's'), (KeyCode::T, 't'),
    (KeyCode::U, 'u'), (KeyCode::V, 'v'), (KeyCode::W, 'w'), (KeyCode::X, 'x'),
    (KeyCode::Y, 'y'), (KeyCode::Z, 'z'),
];

/// The keys Monsoon knows that are held down right now.
fn keys_down() -> Vec<Key> {
    let mut keys = Vec::new();
    for (code, key) in [
        (KeyCode::Left, Key::Left),
        (KeyCode::Right, Key::Right),
        (KeyCode::Up, Key::Up),
        (KeyCode::Down, Key::Down),
        (KeyCode::Space, Key::Space),
    ] {
        if is_key_down(code) {
            keys.push(key);
        }
    }
    for (code, letter) in LETTERS {
        if is_key_down(code) {
            keys.push(Key::Letter(letter));
        }
    }
    keys
}

/// Left-clicks this frame, in view pixels. Clicks on the black bars are dropped.
fn clicks(lb: &Letterbox) -> Vec<(f64, f64)> {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return Vec::new();
    }
    let (mx, my) = mouse_position();
    let (x, y) = to_view(lb, mx, my);
    if (0.0..VIEW_W as f64).contains(&x) && (0.0..VIEW_H as f64).contains(&y) {
        vec![(x, y)]
    } else {
        Vec::new()
    }
}

type Worker = Rc<Cell<Option<JoinHandle<i32>>>>;

/// Ends the program with the worker's exit code.
fn finish(worker: &Worker) -> ! {
    let code = match worker.take() {
        Some(handle) => handle.join().unwrap_or_else(|_| {
            write_stderr(&format!("{WORKER_PANIC}\n"));
            1
        }),
        None => 1,
    };
    std::process::exit(code);
}

/// The window could not be opened: say so plainly and stop the worker.
fn no_window(to_worker: &Sender<FromWindow>, worker: &Worker) -> ! {
    write_stderr(&format!("{NO_WINDOW}\n"));
    let _ = to_worker.send(FromWindow::Quit);
    if let Some(handle) = worker.take() {
        let _ = handle.join();
    }
    std::process::exit(1);
}

fn bug_exit() -> ! {
    write_stderr(&format!("{WORKER_PANIC}\n"));
    std::process::exit(1);
}

/// Something broke in the window. Before the first frame that means the window
/// could not open; after it, it is a bug.
fn broke(rendered: &Cell<bool>, to_worker: &Sender<FromWindow>, worker: &Worker) -> ! {
    if rendered.get() {
        bug_exit()
    }
    no_window(to_worker, worker)
}

/// Opens the game window on the main thread and runs it until Esc or close.
/// The game itself runs on the worker, which answers each frame sent to it.
pub fn open(
    title: String,
    to_worker: Sender<FromWindow>,
    from_worker: Receiver<ToWindow>,
    worker: JoinHandle<i32>,
) -> ! {
    let worker: Worker = Rc::new(Cell::new(Some(worker)));
    if cfg!(target_os = "linux")
        && std::env::var_os("DISPLAY").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
    {
        no_window(&to_worker, &worker);
    }
    let conf = Conf {
        window_title: title,
        window_width: VIEW_W as i32,
        window_height: VIEW_H as i32,
        window_resizable: true,
        ..Default::default()
    };
    let rendered = Rc::new(Cell::new(false));
    let outcome = {
        let (to_worker, worker, rendered) = (to_worker.clone(), worker.clone(), rendered.clone());
        catch_unwind(AssertUnwindSafe(|| {
            macroquad::Window::from_config(conf, async move {
                prevent_quit();
                // Game logic runs at a fixed 60 steps a second, whatever the
                // screen's refresh rate: real time becomes whole steps here.
                let mut stepper = FixedStep::new();
                let mut pending_clicks: Vec<(f64, f64)> = Vec::new();
                let mut last: Option<FrameOutput> = None;
                loop {
                    let step = catch_unwind(AssertUnwindSafe(|| {
                        if is_key_pressed(KeyCode::Escape) || is_quit_requested() {
                            return None;
                        }
                        let lb = letterbox(screen_width(), screen_height());
                        pending_clicks.extend(clicks(&lb));
                        let mut due = stepper.steps(get_frame_time() as f64);
                        if due == 0 && last.is_none() {
                            due = 1;
                        }
                        Some((lb, due, keys_down()))
                    }));
                    let Ok(step) = step else {
                        broke(&rendered, &to_worker, &worker)
                    };
                    let Some((lb, due, keys)) = step else {
                        let _ = to_worker.send(FromWindow::Quit);
                        finish(&worker);
                    };
                    for i in 0..due {
                        let input = FrameInput {
                            dt: 1.0 / STEPS_PER_SECOND,
                            keys_down: keys.clone(),
                            // Clicks go with the first step only.
                            clicks: if i == 0 { std::mem::take(&mut pending_clicks) } else { Vec::new() },
                        };
                        if to_worker.send(FromWindow::Frame(input)).is_err() {
                            finish(&worker);
                        }
                        match from_worker.recv() {
                            Ok(ToWindow::Frame(output)) => last = Some(output),
                            _ => finish(&worker),
                        }
                    }
                    if let Some(output) = &last {
                        if catch_unwind(AssertUnwindSafe(|| render(&output.draw, &lb))).is_err() {
                            broke(&rendered, &to_worker, &worker);
                        }
                        rendered.set(true);
                    }
                    next_frame().await;
                }
            });
        }))
    };
    match outcome {
        Err(_) => broke(&rendered, &to_worker, &worker),
        // macroquad returned on its own, like a native quit.
        Ok(()) if rendered.get() => {
            let _ = to_worker.send(FromWindow::Quit);
            finish(&worker)
        }
        Ok(()) => no_window(&to_worker, &worker),
    }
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
