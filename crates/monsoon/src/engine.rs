//! The games engine: shapes, geometry and the draw list.
//!
//! Pure Rust: no window, no clock, no files. Coordinates in shapes are in
//! tiles (`x` = column, `y` = row, from 1 at the top-left); the draw list is in
//! view pixels, with `x, y` the centre of each item.

use crate::assets::{AssetNames, PictureId, SoundId};
use crate::moving::{Axis, Box2, edge_delta, keep_inside, sweep_stop};
use std::collections::HashMap;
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

/// A handle to a group of things (a legend line's name in a world map).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GroupId(pub u32);

/// How a thing moves by itself. Behaviours arrive in a later step; none exist yet.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {}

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
    /// The group this thing belongs to, if any.
    pub group: Option<GroupId>,
    /// Does this thing block movement?
    pub solid: bool,
    /// Is this thing fixed to the screen instead of the world?
    pub on_screen: bool,
    /// Tiles per second, for behaviours.
    pub speed: f64,
    pub behaviour: Option<Behaviour>,
    /// How a thing made from a group shows as text, set when it is made.
    pub label: Option<std::rc::Rc<str>>,
}

impl Thing {
    /// Half the width and half the height, in tiles.
    pub fn half_extent(&self) -> (f64, f64) {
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
    /// The ground picture, tiled `columns` by `rows`; `x, y` is the top-left corner of world
    /// tile 1, 1 in view pixels.
    Ground { picture: PictureId, x: f64, y: f64, columns: u32, rows: u32 },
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

/// One group of things: a name, the look and solidity a new member gets, and its members.
struct Group {
    name: String,
    picture: Option<PictureId>,
    solid: bool,
    single: bool,
    members: Vec<ThingId>,
}

/// The tile cells (inclusive) that a solid thing's box covers.
type Cells = (i32, i32, i32, i32);

/// The shapes and the background.
pub struct Engine {
    things: Vec<Thing>,
    groups: Vec<Group>,
    /// The size of the world in tiles, if the program has a map.
    world: Option<(u32, u32)>,
    ground: Option<PictureId>,
    /// The solid things, by the tile cells they cover.
    grid: HashMap<(i32, i32), Vec<ThingId>>,
    /// The cells each thing is in the grid under (parallel to `things`).
    cells: Vec<Option<Cells>>,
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
        Engine {
            things: Vec::new(),
            groups: Vec::new(),
            world: None,
            ground: None,
            grid: HashMap::new(),
            cells: Vec::new(),
            background: Colour::Black, names, clock: 0.0,
            sounds: Vec::new(),
        }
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
        let mut thing = Thing {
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
            group: None,
            solid: false,
            on_screen: false,
            speed: 3.0,
            behaviour: None,
            label: None,
        };
        // Placed exactly, then kept inside the world's edges (made is not moved).
        let (hw, hh) = thing.half_extent();
        (thing.x, thing.y) = keep_inside(Box2 { x, y, hw, hh }, self.world_size());
        self.things.push(thing);
        self.cells.push(None);
        ThingId((self.things.len() - 1) as u32)
    }

    /// Sets the size of the world, in tiles.
    pub fn set_world(&mut self, width: u32, height: u32) {
        self.world = Some((width, height));
    }

    /// The world's width and height in tiles (the screen's, when the program has no map).
    pub fn world_size(&self) -> (f64, f64) {
        match self.world {
            Some((w, h)) => (w as f64, h as f64),
            None => (COLUMNS, ROWS),
        }
    }

    /// Makes a group. `picture` and `solid` are what a new member looks like.
    pub fn add_group(&mut self, name: &str, picture: Option<PictureId>, solid: bool, single: bool) -> GroupId {
        self.groups.push(Group { name: name.to_string(), picture, solid, single, members: Vec::new() });
        GroupId((self.groups.len() - 1) as u32)
    }

    /// Adds a thing of size 1 to a group, looking and blocking as the group says.
    pub fn add_member(&mut self, group: GroupId, x: f64, y: f64) -> ThingId {
        let (picture, solid) = {
            let g = &self.groups[group.0 as usize];
            (g.picture, g.solid)
        };
        self.add_tile(group, picture, solid, x, y)
    }

    /// Adds a thing of size 1 to a group with its own picture and solidity. No picture is a
    /// white square.
    pub fn add_tile(&mut self, group: GroupId, picture: Option<PictureId>, solid: bool, x: f64, y: f64) -> ThingId {
        let id = match picture {
            Some(p) => self.make_picture(p, 1.0, x, y),
            None => self.make(ShapeKind::Square, Colour::White, 1.0, x, y, String::new()),
        };
        let label: std::rc::Rc<str> = self.group_label(group).into();
        let t = self.thing_mut(id);
        t.group = Some(group);
        t.solid = solid;
        t.label = Some(label);
        self.groups[group.0 as usize].members.push(id);
        self.reindex(id);
        id
    }

    /// The things of a group that are not removed, in the order made.
    pub fn members(&self, group: GroupId) -> Vec<ThingId> {
        self.groups[group.0 as usize].members.iter().copied().filter(|&m| !self.thing(m).removed).collect()
    }

    pub fn group_name(&self, group: GroupId) -> &str {
        &self.groups[group.0 as usize].name
    }

    /// Does the group have exactly one thing in the map?
    pub fn group_single(&self, group: GroupId) -> bool {
        self.groups[group.0 as usize].single
    }

    /// How a thing of this group shows as text: `the NAME` for a group with one tile in the map,
    /// else `a NAME` or `an NAME`, with `_` shown as a space.
    fn group_label(&self, group: GroupId) -> String {
        let name = self.group_name(group).replace('_', " ");
        if self.group_single(group) {
            format!("the {name}")
        } else if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
            format!("an {name}")
        } else {
            format!("a {name}")
        }
    }

    /// How many groups there are.
    pub fn group_count(&self) -> usize {
        self.groups.len()
    }

    /// Sets the picture drawn tiled under the whole world.
    pub fn set_ground(&mut self, picture: Option<PictureId>) {
        self.ground = picture;
    }

    /// The solid-thing grid cell that holds a coordinate.
    fn cell(&self, v: f64) -> i32 {
        let (w, h) = self.world_size();
        (v + 0.5).floor().clamp(-1.0, w.max(h) + 2.0) as i32
    }

    /// The cells a thing's box covers, if it is in the grid at all.
    fn cells_of(&self, id: ThingId) -> Option<Cells> {
        let t = self.thing(id);
        if !t.solid || t.removed || t.on_screen {
            return None;
        }
        let (w, h) = t.half_extent();
        Some((self.cell(t.x - w), self.cell(t.x + w), self.cell(t.y - h), self.cell(t.y + h)))
    }

    /// Brings the solid-thing grid up to date after a thing was made, moved, resized or removed.
    pub fn reindex(&mut self, id: ThingId) {
        let new = self.cells_of(id);
        let old = self.cells[id.0 as usize];
        if new == old {
            return;
        }
        if let Some((x0, x1, y0, y1)) = old {
            for cx in x0..=x1 {
                for cy in y0..=y1 {
                    if let Some(v) = self.grid.get_mut(&(cx, cy)) {
                        v.retain(|&t| t != id);
                        if v.is_empty() {
                            self.grid.remove(&(cx, cy));
                        }
                    }
                }
            }
        }
        if let Some((x0, x1, y0, y1)) = new {
            for cx in x0..=x1 {
                for cy in y0..=y1 {
                    self.grid.entry((cx, cy)).or_default().push(id);
                }
            }
        }
        self.cells[id.0 as usize] = new;
    }

    /// The boxes of the solid things in a region (tiles), apart from `except`.
    fn solids_in(&self, lo: (f64, f64), hi: (f64, f64), except: ThingId) -> Vec<Box2> {
        let mut ids: Vec<ThingId> = Vec::new();
        for cx in self.cell(lo.0)..=self.cell(hi.0) {
            for cy in self.cell(lo.1)..=self.cell(hi.1) {
                if let Some(v) = self.grid.get(&(cx, cy)) {
                    ids.extend(v.iter().copied().filter(|&t| t != except));
                }
            }
        }
        ids.sort_by_key(|t| t.0);
        ids.dedup();
        ids.into_iter().map(|t| self.box_of(t)).collect()
    }

    fn box_of(&self, id: ThingId) -> Box2 {
        let t = self.thing(id);
        let (hw, hh) = t.half_extent();
        Box2 { x: t.x, y: t.y, hw, hh }
    }

    /// Moves a thing by `dx` then `dy`, each stopping flush against the world's edges and the
    /// first solid thing in the way. A thing fixed to the screen just moves.
    pub fn move_by(&mut self, id: ThingId, dx: f64, dy: f64) {
        if self.thing(id).on_screen {
            let t = self.thing(id);
            let (x, y) = (t.x + dx, t.y + dy);
            self.set_position(id, x, y);
            return;
        }
        let world = self.world_size();
        for (axis, delta) in [(Axis::X, dx), (Axis::Y, dy)] {
            let b = self.box_of(id);
            let reach = edge_delta(b, delta, axis, world);
            let (lo, hi) = match axis {
                Axis::X => ((b.x - b.hw + reach.min(0.0), b.y - b.hh), (b.x + b.hw + reach.max(0.0), b.y + b.hh)),
                Axis::Y => ((b.x - b.hw, b.y - b.hh + reach.min(0.0)), (b.x + b.hw, b.y + b.hh + reach.max(0.0))),
            };
            let solids = if self.thing(id).removed { Vec::new() } else { self.solids_in(lo, hi, id) };
            let (allowed, stop) = sweep_stop(b, delta, axis, &solids, world);
            let t = self.thing(id);
            let (x, y) = match (axis, stop) {
                (Axis::X, Some(c)) => (c, t.y),
                (Axis::Y, Some(c)) => (t.x, c),
                (Axis::X, None) => (t.x + allowed, t.y),
                (Axis::Y, None) => (t.x, t.y + allowed),
            };
            self.set_position(id, x, y);
        }
    }

    /// Places a thing exactly there, then keeps it inside the world's edges.
    pub fn jump(&mut self, id: ThingId, x: f64, y: f64) {
        if self.thing(id).on_screen {
            self.set_position(id, x, y);
            return;
        }
        let (hw, hh) = self.thing(id).half_extent();
        let (x, y) = keep_inside(Box2 { x, y, hw, hh }, self.world_size());
        self.set_position(id, x, y);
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
        self.reindex(id);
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
        self.reindex(id);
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

    /// Has the shape reached any side of the world (or gone past it)?
    pub fn touching_edge(&self, a: ThingId) -> bool {
        let t = self.thing(a);
        if t.removed || t.on_screen {
            return false;
        }
        let (w, h) = t.half_extent();
        let (width, height) = self.world_size();
        t.x - w <= 0.5 || t.x + w >= width + 0.5 || t.y - h <= 0.5 || t.y + h >= height + 0.5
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

    /// What to draw: `Clear`, the ground, the solid things, the other world things, then the things
    /// fixed to the screen, each in the order made. Things off the view (by more than a tile) are left out.
    pub fn draw_list(&self) -> Vec<DrawItem> {
        let mut items = vec![DrawItem::Clear(self.background)];
        if let Some(picture) = self.ground {
            let (w, h) = self.world_size();
            items.push(DrawItem::Ground { picture, x: 0.0, y: 0.0, columns: w as u32, rows: h as u32 });
        }
        let live = |t: &&Thing| !t.removed;
        let passes: [&dyn Fn(&Thing) -> bool; 3] =
            [&|t| !t.on_screen && t.solid, &|t| !t.on_screen && !t.solid, &|t| t.on_screen];
        for pass in passes {
            for t in self.things.iter().filter(live).filter(|t| pass(t)) {
                if !self.in_view(t) {
                    continue;
                }
                self.draw_thing(t, &mut items);
            }
        }
        items
    }

    /// Does a thing's box overlap the view, widened by a tile on every side?
    fn in_view(&self, t: &Thing) -> bool {
        let (w, h) = t.half_extent();
        t.x + w > 0.5 - 1.0 && t.x - w < COLUMNS + 0.5 + 1.0 && t.y + h > 0.5 - 1.0 && t.y - h < ROWS + 0.5 + 1.0
    }

    fn draw_thing(&self, t: &Thing, items: &mut Vec<DrawItem>) {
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
            return;
        }
        items.push(match t.kind {
            ShapeKind::Circle => DrawItem::Circle { x, y, diameter: t.size * TILE, colour },
            ShapeKind::Square | ShapeKind::Picture => DrawItem::Square { x, y, side: t.size * TILE, colour },
            ShapeKind::Text => DrawItem::Text { x, y, height: 0.6 * t.size * TILE, colour, text: t.text.clone() },
        });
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
