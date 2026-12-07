//! Talking: the speech box, the keys and clicks that close it, and who can talk to whom.
//!
//! Pure Rust: no window, no clock. The driver puts a box up when a run says something, gives
//! the box each frame's keys and clicks while it is up, and draws what `draw` gives back.

use crate::ast::Key;
use crate::engine::{DrawItem, Facing, Thing};

/// The speech box, in view pixels: `(x, y, width, height)`.
pub const SPEECH_BOX: (f64, f64, f64, f64) = (16.0, 336.0, 608.0, 128.0);

/// Button `i` of `n` (0 is the top) in a choice box, in view pixels: `(x, y, width, height)`.
pub fn choice_button(i: usize, n: usize) -> (f64, f64, f64, f64) {
    (368.0, 328.0 - (n as f64 - i as f64) * 36.0, 240.0, 28.0)
}

/// How a box closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TalkDone {
    /// A speech box was closed.
    Said,
    /// A choice box was answered with this choice (0 is the first).
    Chose(usize),
}

/// A choice box.
#[derive(Debug, Clone)]
struct Choice {
    name: Option<String>,
    text: Option<String>,
    options: Vec<String>,
    selected: usize,
}

/// The box on the screen, if any, and the keys that were already down.
#[derive(Debug, Clone, Default)]
pub struct Talk {
    /// The speech box: who is named, and what they say.
    speech: Option<(Option<String>, String)>,
    /// The choice box: who is named, the last said text, the choices and the lit one.
    choice: Option<Choice>,
    /// The keys down at the last look, so only a press that begins while the box is up counts.
    keys_before: Vec<Key>,
}

impl Talk {
    pub fn new() -> Talk {
        Talk::default()
    }

    /// Puts up a speech box. `keys_down` are the keys held now: they don't count as presses.
    pub fn say(&mut self, name: Option<String>, text: String, keys_down: &[Key]) {
        self.speech = Some((name, text));
        self.keys_before = keys_down.to_vec();
    }

    /// Puts up a choice box with the first button lit. `keys_down` are the keys held now: they
    /// don't count as presses.
    pub fn choose(&mut self, name: Option<String>, text: Option<String>, options: Vec<String>, keys_down: &[Key]) {
        self.choice = Some(Choice { name, text, options, selected: 0 });
        self.keys_before = keys_down.to_vec();
    }

    /// Is a box up?
    pub fn is_up(&self) -> bool {
        self.speech.is_some() || self.choice.is_some()
    }

    /// Gives the box this frame's keys and clicks. A fresh press of space or any click closes a
    /// speech box.
    pub fn input(&mut self, keys_down: &[Key], clicks: &[(f64, f64)]) -> Option<TalkDone> {
        let pressed = |k: Key| keys_down.contains(&k) && !self.keys_before.contains(&k);
        let space = pressed(Key::Space);
        let (up, down) = (pressed(Key::Up), pressed(Key::Down));
        self.keys_before = keys_down.to_vec();
        if let Some(c) = &mut self.choice {
            if up {
                c.selected = c.selected.saturating_sub(1);
            }
            if down && c.selected + 1 < c.options.len() {
                c.selected += 1;
            }
            let n = c.options.len();
            let hit = clicks.iter().find_map(|&(x, y)| {
                (0..n).find(|&i| {
                    let (bx, by, bw, bh) = choice_button(i, n);
                    x >= bx && x < bx + bw && y >= by && y < by + bh
                })
            });
            let picked = hit.or(space.then_some(c.selected));
            if let Some(i) = picked {
                self.choice = None;
                return Some(TalkDone::Chose(i));
            }
            return None;
        }
        if self.speech.is_some() && (space || !clicks.is_empty()) {
            self.speech = None;
            return Some(TalkDone::Said);
        }
        None
    }

    /// What to draw for the box, if one is up.
    pub fn draw(&self) -> Option<DrawItem> {
        if let Some(c) = &self.choice {
            return Some(DrawItem::Choices {
                name: c.name.clone(),
                text: c.text.clone(),
                options: c.options.clone(),
                selected: c.selected,
            });
        }
        self.speech.as_ref().map(|(name, text)| DrawItem::Speech { name: name.clone(), text: text.clone() })
    }
}

/// Can `a` talk to `b`: is `b` next to `a`, on the side `a` faces? Next to means at most half a
/// tile between their boxes, and overlapping across (using half-extents).
pub fn can_talk(a: &Thing, b: &Thing) -> bool {
    let ((aw, ah), (bw, bh)) = (a.half_extent(), b.half_extent());
    let level = (b.y - a.y).abs() < ah + bh;
    let in_line = (b.x - a.x).abs() < aw + bw;
    match a.facing {
        Facing::Right => b.x > a.x && (b.x - bw) - (a.x + aw) <= 0.5 && level,
        Facing::Left => b.x < a.x && (a.x - aw) - (b.x + bw) <= 0.5 && level,
        Facing::Down => b.y > a.y && (b.y - bh) - (a.y + ah) <= 0.5 && in_line,
        Facing::Up => b.y < a.y && (a.y - ah) - (b.y + bh) <= 0.5 && in_line,
    }
}
