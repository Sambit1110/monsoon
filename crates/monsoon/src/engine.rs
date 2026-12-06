//! The games engine: shapes, geometry and the draw list.
//!
//! Pure Rust: no window, no clock, no files. Coordinates in shapes are in
//! tiles (`x` = column, `y` = row, from 1 at the top-left); the draw list is in
//! view pixels, with `x, y` the centre of each item.

use crate::assets::{AssetNames, PictureId, SoundId};
use unicode_segmentation::UnicodeSegmentation;

/// Pixels per tile.
pub const TILE: f64 = 32.0;
/// Columns on the screen.
pub const COLUMNS: f64 = 20.0;
/// Rows on the screen.
pub const ROWS: f64 = 15.0;

/// A handle to a shape made in the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThingId(pub u32);

/// The kinds of shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    Circle,
    Square,
    Text,
    Picture,
}

impl ShapeKind {
    /// The word used for this kind in messages.
    pub fn name(self) -> &'static str {
        match self {
            ShapeKind::Circle => "circle",
            ShapeKind::Square => "square",
            ShapeKind::Text => "text",
            ShapeKind::Picture => "picture",
        }
    }
}

/// The colours a shape or the background can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Pink,
    Brown,
    Black,
    White,
    Grey,
}

impl Colour {
    /// Every colour, in the order Monsoon lists them.
    pub const ALL: [Colour; 11] = [
        Colour::Red,
        Colour::Orange,
        Colour::Yellow,
        Colour::Green,
        Colour::Blue,
        Colour::Purple,
        Colour::Pink,
        Colour::Brown,
        Colour::Black,
        Colour::White,
        Colour::Grey,
    ];

    /// Looks a colour up by its exact lower-case name.
    pub fn from_name(s: &str) -> Option<Colour> {
        Colour::ALL.into_iter().find(|c| c.name() == s)
    }

    /// The colour's name.
    pub fn name(self) -> &'static str {
        match self {
            Colour::Red => "red",
            Colour::Orange => "orange",
            Colour::Yellow => "yellow",
            Colour::Green => "green",
            Colour::Blue => "blue",
            Colour::Purple => "purple",
            Colour::Pink => "pink",
            Colour::Brown => "brown",
            Colour::Black => "black",
            Colour::White => "white",
            Colour::Grey => "grey",
        }
    }

    /// The colour as red, green, blue.
    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Colour::Red => (230, 41, 55),
            Colour::Orange => (255, 161, 0),
            Colour::Yellow => (253, 249, 0),
            Colour::Green => (0, 228, 48),
            Colour::Blue => (0, 121, 241),
            Colour::Purple => (200, 122, 255),
            Colour::Pink => (255, 109, 194),
            Colour::Brown => (127, 106, 79),
            Colour::Black => (0, 0, 0),
            Colour::White => (255, 255, 255),
            Colour::Grey => (130, 130, 130),
        }
    }
}

/// One shape in the game. Positions and sizes are in tiles.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    pub kind: ShapeKind,
    pub colour: Colour,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub text: String,
    pub removed: bool,
    /// Which picture a picture shows (`None` for the other kinds).
    pub picture: Option<PictureId>,
    /// The game time of the last change of `x` or `y` (made is not moved).
    pub moved_at: Option<f64>,
    /// Facing left (only built-in characters ever change this).
    pub flip: bool,
}

impl Thing {
    /// Half the width and half the height, in tiles.
    fn half_extent(&self) -> (f64, f64) {
        match self.kind {
            ShapeKind::Circle | ShapeKind::Square | ShapeKind::Picture => (self.size / 2.0, self.size / 2.0),
            ShapeKind::Text => {
                let letters = self.text.graphemes(true).count() as f64;
                (0.3 * self.size * letters / 2.0, 0.6 * self.size / 2.0)
            }
        }
    }
}

/// One thing to draw, in view pixels (`x, y` are centres).
#[derive(Debug, Clone, PartialEq)]
pub enum DrawItem {
    Clear(Colour),
    Circle { x: f64, y: f64, diameter: f64, colour: Colour },
    Square { x: f64, y: f64, side: f64, colour: Colour },
    Text { x: f64, y: f64, height: f64, colour: Colour, text: String },
    /// `y` already includes the bob; `side` is the box the picture fits in.
    Picture { x: f64, y: f64, side: f64, picture: PictureId, flip: bool },
    Messages(Vec<String>),
    ErrorBox(String),
    Banner(String),
}

/// A sound command for the speakers, sent out with each frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundCmd {
    Play(SoundId),
    Music(SoundId),
    StopMusic,
}

/// A thing counts as moving for this long after its position last changed, in seconds.
const MOVING_FOR: f64 = 0.2;
/// A moving character bobs on every other slot of this length, in seconds.
const BOB_SLOT: f64 = 0.15;
/// How far a bob lifts a character, in view pixels.
const BOB_PIXELS: f64 = 2.0;
/// The most `play sound` commands that go out in one frame.
pub const MAX_SOUNDS: usize = 8;

/// The shapes and the background.
pub struct Engine {
    things: Vec<Thing>,
    background: Colour,
    names: AssetNames,
    /// The animation clock, in seconds of game time.
    clock: f64,
    sounds: Vec<SoundCmd>,
}

impl Default for Engine {
    fn default() -> Self {
        Engine::new()
    }
}

impl Engine {
    /// An empty game with a black background.
    pub fn new() -> Engine {
        Engine::with_names(AssetNames::builtin())
    }

    /// An empty game that knows these picture and sound names.
    pub fn with_names(names: AssetNames) -> Engine {
        Engine { things: Vec::new(), background: Colour::Black, names, clock: 0.0, sounds: Vec::new() }
    }

    /// The picture and sound names this game knows.
    pub fn names(&self) -> &AssetNames {
        &self.names
    }

    /// Moves the animation clock on by `dt` seconds.
    pub fn tick(&mut self, dt: f64) {
        if dt.is_finite() && dt > 0.0 {
            self.clock += dt;
        }
    }

    /// Adds a shape and returns its id.
    pub fn make(&mut self, kind: ShapeKind, colour: Colour, size: f64, x: f64, y: f64, text: String) -> ThingId {
        self.things.push(Thing {
            kind,
            colour,
            x,
            y,
            size,
            text,
            removed: false,
            picture: None,
            moved_at: None,
            flip: false,
        });
        ThingId((self.things.len() - 1) as u32)
    }

    /// Adds a picture (in a `size` by `size` box) and returns its id.
    pub fn make_picture(&mut self, picture: PictureId, size: f64, x: f64, y: f64) -> ThingId {
        let id = self.make(ShapeKind::Picture, Colour::White, size, x, y, String::new());
        self.thing_mut(id).picture = Some(picture);
        id
    }

    fn animated(&self, picture: Option<PictureId>) -> bool {
        picture.is_some_and(|p| self.names.pictures.get(p.0 as usize).is_some_and(|(_, a)| *a))
    }

    /// Puts a shape at a new place. A change of `x` or `y` counts as moving, and a
    /// character turns to face the way `x` went (a move that only changes `y` keeps its facing).
    pub fn set_position(&mut self, id: ThingId, x: f64, y: f64) {
        let animated = self.animated(self.thing(id).picture);
        let clock = self.clock;
        let t = self.thing_mut(id);
        if t.x == x && t.y == y {
            return;
        }
        if animated {
            if x < t.x {
                t.flip = true;
            } else if x > t.x {
                t.flip = false;
            }
        }
        t.x = x;
        t.y = y;
        t.moved_at = Some(clock);
    }

    /// Queues a sound command for the end of this frame.
    pub fn queue_sound(&mut self, cmd: SoundCmd) {
        self.sounds.push(cmd);
    }

    /// The sound commands for this frame, with the limits applied: at most 8 plays, the same
    /// sound at most once, and of the music commands only the last one.
    pub fn take_sounds(&mut self) -> Vec<SoundCmd> {
        let queued = std::mem::take(&mut self.sounds);
        let last_music = queued.iter().rposition(|c| !matches!(c, SoundCmd::Play(_)));
        let mut out: Vec<SoundCmd> = Vec::new();
        let mut plays = 0;
        for (i, cmd) in queued.iter().enumerate() {
            match cmd {
                SoundCmd::Play(_) => {
                    if plays < MAX_SOUNDS && !out.contains(cmd) {
                        out.push(*cmd);
                        plays += 1;
                    }
                }
                _ if Some(i) == last_music => out.push(*cmd),
                _ => {}
            }
        }
        out
    }

    /// The shape with this id.
    pub fn thing(&self, id: ThingId) -> &Thing {
        &self.things[id.0 as usize]
    }

    /// The shape with this id, to change.
    pub fn thing_mut(&mut self, id: ThingId) -> &mut Thing {
        &mut self.things[id.0 as usize]
    }

    /// Takes a shape off the screen for good.
    pub fn remove(&mut self, id: ThingId) {
        self.thing_mut(id).removed = true;
    }

    /// Sets the background colour.
    pub fn set_background(&mut self, c: Colour) {
        self.background = c;
    }

    /// Do two shapes overlap? Just meeting does not count; removed shapes never touch.
    pub fn touching(&self, a: ThingId, b: ThingId) -> bool {
        let (a, b) = (self.thing(a), self.thing(b));
        if a.removed || b.removed {
            return false;
        }
        let circle = |t: &Thing| t.kind == ShapeKind::Circle;
        match (circle(a), circle(b)) {
            (true, true) => {
                let (dx, dy) = (a.x - b.x, a.y - b.y);
                let reach = (a.size + b.size) / 2.0;
                dx * dx + dy * dy < reach * reach
            }
            (true, false) => circle_touches_box(a, b),
            (false, true) => circle_touches_box(b, a),
            (false, false) => {
                let ((aw, ah), (bw, bh)) = (a.half_extent(), b.half_extent());
                (a.x - b.x).abs() < aw + bw && (a.y - b.y).abs() < ah + bh
            }
        }
    }

    /// Has the shape reached any side of the screen (or gone past it)?
    pub fn touching_edge(&self, a: ThingId) -> bool {
        let t = self.thing(a);
        if t.removed {
            return false;
        }
        let (w, h) = t.half_extent();
        t.x - w <= 0.5 || t.x + w >= COLUMNS + 0.5 || t.y - h <= 0.5 || t.y + h >= ROWS + 0.5
    }

    /// The last-made shape under a point in view pixels, if any.
    pub fn hit(&self, px: f64, py: f64) -> Option<ThingId> {
        let (x, y) = (px / TILE + 0.5, py / TILE + 0.5);
        self.things
            .iter()
            .enumerate()
            .rev()
            .find(|(_, t)| !t.removed && covers(t, x, y))
            .map(|(i, _)| ThingId(i as u32))
    }

    /// What to draw: `Clear` first, then the shapes in the order made.
    pub fn draw_list(&self) -> Vec<DrawItem> {
        let mut items = vec![DrawItem::Clear(self.background)];
        for t in self.things.iter().filter(|t| !t.removed) {
            let (x, y) = ((t.x - 0.5) * TILE, (t.y - 0.5) * TILE);
            let colour = t.colour;
            if let Some(picture) = t.picture {
                let animated = self.animated(Some(picture));
                let moving = animated && t.moved_at.is_some_and(|at| self.clock - at < MOVING_FOR);
                let bob = moving && (self.clock / BOB_SLOT).floor() % 2.0 == 1.0;
                items.push(DrawItem::Picture {
                    x,
                    y: if bob { y - BOB_PIXELS } else { y },
                    side: t.size * TILE,
                    picture,
                    flip: animated && t.flip,
                });
                continue;
            }
            items.push(match t.kind {
                ShapeKind::Circle => DrawItem::Circle { x, y, diameter: t.size * TILE, colour },
                ShapeKind::Square | ShapeKind::Picture => DrawItem::Square { x, y, side: t.size * TILE, colour },
                ShapeKind::Text => DrawItem::Text {
                    x,
                    y,
                    height: 0.6 * t.size * TILE,
                    colour,
                    text: t.text.clone(),
                },
            });
        }
        items
    }
}

/// Does a circle overlap a box shape? Distance to the nearest box point < radius.
fn circle_touches_box(c: &Thing, b: &Thing) -> bool {
    let (w, h) = b.half_extent();
    let nx = c.x.clamp(b.x - w, b.x + w);
    let ny = c.y.clamp(b.y - h, b.y + h);
    let (dx, dy) = (c.x - nx, c.y - ny);
    let r = c.size / 2.0;
    dx * dx + dy * dy < r * r
}

/// Is a point (in tiles) inside a shape?
fn covers(t: &Thing, x: f64, y: f64) -> bool {
    match t.kind {
        ShapeKind::Circle => {
            let (dx, dy) = (x - t.x, y - t.y);
            let r = t.size / 2.0;
            dx * dx + dy * dy <= r * r
        }
        _ => {
            let (w, h) = t.half_extent();
            (x - t.x).abs() <= w && (y - t.y).abs() <= h
        }
    }
}
