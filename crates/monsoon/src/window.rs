//! The game window: drawing the draw list with macroquad.
//!
//! Everything is laid out in view pixels (640 x 480) and scaled to the window
//! with black bars around it. This is the only file that talks to macroquad.

use crate::assets::Rgba;
use crate::ast::Key;
use crate::engine::{Colour, DrawItem, SoundCmd, COLUMNS, MAX_SOUNDS, ROWS, TILE};
use crate::errors::{NO_WINDOW, WORKER_PANIC};
use crate::game::{FixedStep, FrameInput, FrameOutput, GameState, STEPS_PER_SECOND};
use crate::talk::{SPEECH_BOX, choice_button};
use crate::terminal::write_stderr;
use macroquad::prelude::*;
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use monsoon_sound::{AudioContext, PlaySoundParams, Sound};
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

/// The most lines of text a speech box shows.
const SPEECH_LINES: usize = 4;

/// The longest start of `text` that `fits` with `...` after it, then the `...` (three ASCII
/// dots, which every font has).
fn cut_with_dots(text: &str, fits: impl Fn(&str) -> bool) -> String {
    let mut shown = text.to_string();
    while !shown.is_empty() && !fits(&format!("{shown}...")) {
        shown.pop();
    }
    shown.push_str("...");
    shown
}

/// The speech box: a dark box with a light border, the name (if any) in yellow at the top left,
/// then the text wrapped, at most 4 lines, a cut line ending in `...`.
fn speech_box(name: Option<&str>, text: &str, lb: &Letterbox) {
    let s = lb.scale;
    let (bx, by, bw, bh) = SPEECH_BOX;
    let (x, y, w, h) = (lb.left + bx as f32 * s, lb.top + by as f32 * s, bw as f32 * s, bh as f32 * s);
    draw_rectangle(x, y, w, h, Color::from_rgba(20, 20, 30, 240));
    draw_rectangle_lines(x, y, w, h, 2.0 * s, Color::from_rgba(230, 230, 230, 255));
    let font_size = (16.0 * s).round().max(1.0) as u16;
    let (pad, line_h) = (12.0 * s, 22.0 * s);
    let max_w = w - 2.0 * pad;
    let mut baseline = y + pad + 14.0 * s;
    if let Some(name) = name {
        draw_text(name, x + pad, baseline, font_size as f32, YELLOW);
        baseline += line_h;
    }
    let mut lines = wrap(text, font_size, max_w);
    if lines.len() > SPEECH_LINES {
        lines.truncate(SPEECH_LINES);
        let last = &mut lines[SPEECH_LINES - 1];
        *last = cut_with_dots(last, |t| measure_text(t, None, font_size, 1.0).width <= max_w);
    }
    for (i, line) in lines.iter().enumerate() {
        draw_text(line, x + pad, baseline + line_h * i as f32, font_size as f32, WHITE);
    }
}

/// The choice box: the speech box with the said text (if any), then a button for each choice at
/// `choice_button`. The selected button has a brighter fill and a yellow border.
fn choice_box(name: Option<&str>, text: Option<&str>, options: &[String], selected: usize, lb: &Letterbox) {
    speech_box(name, text.unwrap_or(""), lb);
    let s = lb.scale;
    let font_size = (16.0 * s).round().max(1.0);
    for (i, option) in options.iter().enumerate() {
        let (bx, by, bw, bh) = choice_button(i, options.len());
        let (x, y, w, h) = (lb.left + bx as f32 * s, lb.top + by as f32 * s, bw as f32 * s, bh as f32 * s);
        let lit = i == selected;
        let fill = if lit { Color::from_rgba(70, 70, 120, 255) } else { Color::from_rgba(30, 30, 45, 240) };
        draw_rectangle(x, y, w, h, fill);
        let border = if lit { YELLOW } else { Color::from_rgba(230, 230, 230, 255) };
        draw_rectangle_lines(x, y, w, h, 2.0 * s, border);
        let mut shown = option.clone();
        let max_w = w - 16.0 * s;
        if measure_text(&shown, None, font_size as u16, 1.0).width > max_w {
            shown = cut_with_dots(&shown, |t| measure_text(t, None, font_size as u16, 1.0).width <= max_w);
        }
        draw_text(&shown, x + 8.0 * s, y + 19.0 * s, font_size, WHITE);
    }
}

/// The size a picture is drawn at: as big as fits inside a square box of
/// `side`, keeping its shape. Whole pixels, so the edges stay crisp.
pub fn fit_in_box(width: f32, height: f32, side: f32) -> (f32, f32) {
    let longest = width.max(height).max(1.0);
    let scale = side / longest;
    ((width * scale).round().max(1.0), (height * scale).round().max(1.0))
}

/// Draws a picture centred on (cx, cy), fitted inside a box of `side` window pixels.
fn draw_picture(texture: &Texture2D, cx: f32, cy: f32, side: f32, flip: bool) {
    let (w, h) = fit_in_box(texture.width(), texture.height(), side);
    draw_texture_ex(
        texture,
        (cx - w / 2.0).round(),
        (cy - h / 2.0).round(),
        WHITE,
        DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: flip, ..Default::default() },
    );
}

/// Draws the ground picture tiled `columns` by `rows`, from the corner at `(x, y)` view pixels.
/// Only the tiles that fall in the view are drawn.
fn draw_ground(texture: &Texture2D, lb: &Letterbox, x: f32, y: f32, columns: u32, rows: u32) {
    let s = lb.scale;
    let tile = TILE as f32;
    let first = |origin: f32| ((-origin / tile).floor().max(0.0)) as u32;
    let last = |origin: f32, view: f32, count: u32| (((view - origin) / tile).ceil().max(0.0) as u32).min(count);
    for r in first(y)..last(y, VIEW_H, rows) {
        for c in first(x)..last(x, VIEW_W, columns) {
            let left = (lb.left + (x + c as f32 * tile) * s).round();
            let top = (lb.top + (y + r as f32 * tile) * s).round();
            let right = (lb.left + (x + (c + 1) as f32 * tile) * s).round();
            let bottom = (lb.top + (y + (r + 1) as f32 * tile) * s).round();
            draw_texture_ex(
                texture,
                left,
                top,
                WHITE,
                DrawTextureParams { dest_size: Some(vec2(right - left, bottom - top)), ..Default::default() },
            );
        }
    }
}

/// The sound commands of several game steps, as one frame's worth: at most 8
/// plays, the same sound at most once, and only the last music command.
pub fn merge_sounds(steps: &[Vec<SoundCmd>]) -> Vec<SoundCmd> {
    let all: Vec<SoundCmd> = steps.iter().flatten().copied().collect();
    let last_music = all.iter().rposition(|c| !matches!(c, SoundCmd::Play(_)));
    let mut out: Vec<SoundCmd> = Vec::new();
    let mut plays = 0;
    for (i, cmd) in all.iter().enumerate() {
        match cmd {
            SoundCmd::Play(_) => {
                if plays < MAX_SOUNDS && !out.contains(cmd) {
                    plays += 1;
                    out.push(*cmd);
                }
            }
            _ if Some(i) == last_music => out.push(*cmd),
            _ => {}
        }
    }
    out
}

/// What the speakers should do for one frame's sound commands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SoundAction {
    Play(usize),
    StopMusic,
    StartMusic(usize),
}

/// Turns sound commands into actions, remembering the music that is playing in
/// `music`. Asking for the music that already plays does nothing, so a `forever`
/// loop with `play music` does not restart the song every frame.
pub fn plan_sounds(music: &mut Option<usize>, cmds: &[SoundCmd]) -> Vec<SoundAction> {
    let mut out = Vec::new();
    for cmd in cmds {
        match *cmd {
            SoundCmd::Play(id) => out.push(SoundAction::Play(id.0 as usize)),
            SoundCmd::Music(id) => {
                let id = id.0 as usize;
                if *music == Some(id) {
                    continue;
                }
                if music.take().is_some() {
                    out.push(SoundAction::StopMusic);
                }
                out.push(SoundAction::StartMusic(id));
                *music = Some(id);
            }
            SoundCmd::StopMusic => {
                if music.take().is_some() {
                    out.push(SoundAction::StopMusic);
                }
            }
        }
    }
    out
}

/// The speakers: each sound is loaded the first time it is needed, and one
/// piece of music plays at a time.
struct Speakers {
    ctx: AudioContext,
    files: Vec<Vec<u8>>,
    loaded: Vec<Option<Sound>>,
    music: Option<usize>,
}

/// The sound with this id, loading it the first time.
fn load_sound<'a>(ctx: &AudioContext, files: &[Vec<u8>], loaded: &'a mut [Option<Sound>], id: usize) -> Option<&'a Sound> {
    let file = files.get(id)?;
    let slot = loaded.get_mut(id)?;
    Some(slot.get_or_insert_with(|| Sound::load(ctx, file)))
}

impl Speakers {
    fn new(files: Vec<Vec<u8>>) -> Speakers {
        let loaded = files.iter().map(|_| None).collect();
        Speakers { ctx: AudioContext::new(), files, loaded, music: None }
    }

    fn stop_music(&mut self) {
        if let Some(id) = self.music.take()
            && let Some(Some(sound)) = self.loaded.get(id)
        {
            sound.stop(&self.ctx);
        }
    }

    fn act(&mut self, cmds: &[SoundCmd]) {
        // `plan_sounds` has already updated `self.music`, so stopping goes by the
        // sound that was playing before this frame's commands.
        let mut playing = self.music;
        for action in plan_sounds(&mut self.music, cmds) {
            match action {
                SoundAction::Play(id) => {
                    if let Some(sound) = load_sound(&self.ctx, &self.files, &mut self.loaded, id) {
                        sound.play(&self.ctx, PlaySoundParams { looped: false, volume: 1.0 });
                    }
                }
                SoundAction::StopMusic => {
                    if let Some(id) = playing.take()
                        && let Some(Some(sound)) = self.loaded.get(id)
                    {
                        sound.stop(&self.ctx);
                    }
                }
                SoundAction::StartMusic(id) => {
                    if let Some(sound) = load_sound(&self.ctx, &self.files, &mut self.loaded, id) {
                        sound.play(&self.ctx, PlaySoundParams { looped: true, volume: 1.0 });
                    }
                    playing = Some(id);
                }
            }
        }
    }
}

/// Draws one frame's draw list. Outside the view stays black.
pub fn render(items: &[DrawItem], lb: &Letterbox, textures: &[Texture2D]) {
    clear_background(BLACK);
    let s = lb.scale;
    for item in items {
        match item {
            DrawItem::Clear(c) => {
                draw_rectangle(lb.left, lb.top, VIEW_W * s, VIEW_H * s, colour(*c));
            }
            DrawItem::Ground { picture, x, y, columns, rows } => {
                if let Some(texture) = textures.get(picture.0 as usize) {
                    draw_ground(texture, lb, *x as f32, *y as f32, *columns, *rows);
                }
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
            DrawItem::Picture { x, y, side, picture, flip } => {
                if let Some(texture) = textures.get(picture.0 as usize) {
                    draw_picture(texture, lb.left + *x as f32 * s, lb.top + *y as f32 * s, *side as f32 * s, *flip);
                }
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
            DrawItem::Speech { name, text } => speech_box(name.as_deref(), text, lb),
            DrawItem::Choices { name, text, options, selected } => {
                choice_box(name.as_deref(), text.as_deref(), options, *selected, lb)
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
    Open { title: String, pictures: Vec<Rgba>, sounds: Vec<Vec<u8>> },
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
    pictures: Vec<Rgba>,
    sounds: Vec<Vec<u8>>,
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
                // One texture per picture, crisp when scaled up.
                let textures: Vec<Texture2D> = pictures
                    .iter()
                    .map(|p| {
                        let texture = Texture2D::from_rgba8(p.width as u16, p.height as u16, &p.pixels);
                        texture.set_filter(FilterMode::Nearest);
                        texture
                    })
                    .collect();
                let mut speakers = Speakers::new(sounds);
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
                        speakers.stop_music();
                        let _ = to_worker.send(FromWindow::Quit);
                        finish(&worker);
                    };
                    // The sounds of every step in this frame, not only the last.
                    let mut step_sounds: Vec<Vec<SoundCmd>> = Vec::new();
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
                            Ok(ToWindow::Frame(mut output)) => {
                                step_sounds.push(std::mem::take(&mut output.sounds));
                                last = Some(output);
                            }
                            _ => finish(&worker),
                        }
                    }
                    if due > 0 {
                        speakers.act(&merge_sounds(&step_sounds));
                    }
                    if let Some(output) = &last {
                        if matches!(output.state, GameState::Stopped | GameState::Failed(_)) {
                            speakers.stop_music();
                        }
                        if catch_unwind(AssertUnwindSafe(|| render(&output.draw, &lb, &textures))).is_err() {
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
    fn a_picture_fits_inside_its_box_keeping_its_shape() {
        assert_eq!(fit_in_box(16.0, 16.0, 32.0), (32.0, 32.0));
        assert_eq!(fit_in_box(32.0, 16.0, 64.0), (64.0, 32.0));
        assert_eq!(fit_in_box(10.0, 40.0, 20.0), (5.0, 20.0));
        assert_eq!(fit_in_box(0.0, 0.0, 20.0).0, 1.0);
    }

    #[test]
    fn sounds_from_every_step_are_kept_within_the_limits() {
        use crate::assets::SoundId;
        let (a, b, c) = (SoundCmd::Play(SoundId(1)), SoundCmd::Play(SoundId(2)), SoundCmd::Play(SoundId(3)));
        let steps = vec![vec![a], vec![b, a], vec![c]];
        assert_eq!(merge_sounds(&steps), vec![a, b, c]);
        let many: Vec<Vec<SoundCmd>> = (0..12).map(|i| vec![SoundCmd::Play(SoundId(i))]).collect();
        assert_eq!(merge_sounds(&many).len(), 8);
        let m1 = SoundCmd::Music(SoundId(5));
        let m2 = SoundCmd::Music(SoundId(6));
        assert_eq!(merge_sounds(&[vec![m1], vec![a, SoundCmd::StopMusic], vec![m2]]), vec![a, m2]);
        assert_eq!(merge_sounds(&[vec![m1, SoundCmd::StopMusic]]), vec![SoundCmd::StopMusic]);
        assert!(merge_sounds(&[]).is_empty());
    }

    #[test]
    fn music_already_playing_is_not_restarted() {
        use crate::assets::SoundId;
        let (a, b) = (SoundId(1), SoundId(2));
        let mut music = None;
        assert_eq!(plan_sounds(&mut music, &[SoundCmd::Music(a)]), vec![SoundAction::StartMusic(1)]);
        assert_eq!(plan_sounds(&mut music, &[SoundCmd::Music(a)]), vec![]);
        assert_eq!(plan_sounds(&mut music, &[SoundCmd::Music(a), SoundCmd::Play(b)]), vec![SoundAction::Play(2)]);
        assert_eq!(
            plan_sounds(&mut music, &[SoundCmd::Music(b)]),
            vec![SoundAction::StopMusic, SoundAction::StartMusic(2)]
        );
        assert_eq!(plan_sounds(&mut music, &[SoundCmd::StopMusic]), vec![SoundAction::StopMusic]);
        assert_eq!(plan_sounds(&mut music, &[SoundCmd::Music(b)]), vec![SoundAction::StartMusic(2)]);
        assert_eq!(
            plan_sounds(&mut music, &[SoundCmd::StopMusic, SoundCmd::Music(b)]),
            vec![SoundAction::StopMusic, SoundAction::StartMusic(2)]
        );
    }

    #[test]
    fn a_cut_line_ends_in_three_dots() {
        // Three ASCII dots, which every font has.
        let fits = |s: &str| s.chars().count() <= 6;
        assert_eq!(cut_with_dots("abcdefgh", fits), "abc...");
        assert_eq!(cut_with_dots("ab", fits), "ab...");
        assert_eq!(cut_with_dots("abcdefgh", |_: &str| false), "...");
    }

    #[test]
    fn the_view_scales_by_whole_numbers_and_is_centred() {
        let lb = letterbox(1920.0, 1080.0);
        assert_eq!((lb.scale, lb.left, lb.top), (2.0, 320.0, 60.0));
        let small = letterbox(320.0, 480.0);
        assert_eq!((small.scale, small.left, small.top), (0.5, 0.0, 120.0));
        assert_eq!(to_view(&lb, 320.0 + 640.0, 60.0 + 480.0), (320.0, 240.0));
    }
}
