//! The games engine: shapes, geometry and the draw list.
//!
//! Pure Rust: no window, no clock, no files. Coordinates in shapes are in
//! tiles (`x` = column, `y` = row, from 1 at the top-left); the draw list is in
//! view pixels, with `x, y` the centre of each item.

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
}

impl ShapeKind {
    /// The word used for this kind in messages.
    pub fn name(self) -> &'static str {
        match self {
            ShapeKind::Circle => "circle",
            ShapeKind::Square => "square",
            ShapeKind::Text => "text",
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
}

impl Thing {
    /// Half the width and half the height, in tiles.
    fn half_extent(&self) -> (f64, f64) {
        match self.kind {
            ShapeKind::Circle | ShapeKind::Square => (self.size / 2.0, self.size / 2.0),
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
    Messages(Vec<String>),
    ErrorBox(String),
    Banner(String),
}

/// The shapes and the background.
pub struct Engine {
    things: Vec<Thing>,
    background: Colour,
}

impl Default for Engine {
    fn default() -> Self {
        Engine::new()
    }
}

impl Engine {
    /// An empty game with a black background.
    pub fn new() -> Engine {
        Engine { things: Vec::new(), background: Colour::Black }
    }

    /// Adds a shape and returns its id.
    pub fn make(&mut self, kind: ShapeKind, colour: Colour, size: f64, x: f64, y: f64, text: String) -> ThingId {
        self.things.push(Thing { kind, colour, x, y, size, text, removed: false });
        ThingId((self.things.len() - 1) as u32)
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
            items.push(match t.kind {
                ShapeKind::Circle => DrawItem::Circle { x, y, diameter: t.size * TILE, colour },
                ShapeKind::Square => DrawItem::Square { x, y, side: t.size * TILE, colour },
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
