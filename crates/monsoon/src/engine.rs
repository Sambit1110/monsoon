//! The games engine: shapes, geometry and the draw list.
//!
//! Pure Rust: no window, no clock, no files. Coordinates in shapes are in
//! tiles (`x` = column, `y` = row, from 1 at the top-left); the draw list is in
//! view pixels, with `x, y` the centre of each item.

use crate::assets::{AssetNames, PictureId, SoundId};
use crate::ast::{Key, KeySet};
use crate::moving::{
    Axis, Box2, CORNER_REACH, Detour, WanderState, across, capped_step, chase_axis, corner_help, detour_toward,
    edge_delta, key_direction, keep_inside, sweep_stop, toward,
};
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

/// A handle to an area (an `area` map, in written order; a `world` or no map is area 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AreaId(pub u32);

/// The way a thing faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
    Up,
    Down,
}

/// What a chaser or follower goes after: one thing, or the nearest member of a group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Thing(ThingId),
    Group(GroupId),
}

/// How a thing moves by itself.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {
    MovesWith(KeySet),
    Chases(Target),
    Follows(Target),
    Wanders(WanderState),
}

/// Chasers stop when closer than this to the target's centre.
const CHASE_STOP: f64 = 0.05;
/// Followers stop when this close or closer.
const FOLLOW_STOP: f64 = 1.0;
/// Movement smaller than this is no progress.
const NO_PROGRESS: f64 = 1e-12;
/// The speed of a thing nobody has set.
const DEFAULT_SPEED: f64 = 3.0;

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
    /// A chaser's detour around something in its way.
    pub detour: Detour,
    /// How a thing made from a group shows as text, set when it is made.
    pub label: Option<std::rc::Rc<str>>,
    /// The area this thing is in (a thing on the screen is in every area).
    pub area: AreaId,
    /// The way it faces: set by walking with keys and by moves, kept by jumps.
    pub facing: Facing,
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
    /// The speech box: who is talking (if anyone is named) and what they say.
    Speech { name: Option<String>, text: String },
    /// The choice box: the speech box with a button for each choice; `selected` is the lit one.
    Choices { name: Option<String>, text: Option<String>, options: Vec<String>, selected: usize },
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
    /// What a new member does by itself, and how fast.
    behaviour: Option<Behaviour>,
    speed: f64,
}

/// The area and the tile cells (inclusive) that a solid thing's box covers.
type Cells = (u32, i32, i32, i32, i32);

/// One area: its name, size, ground and start tile.
struct Area {
    name: String,
    /// The size in tiles, if the program has a map.
    size: Option<(u32, u32)>,
    ground: Option<PictureId>,
    start: Option<(u32, u32)>,
}

/// The shapes and the background.
pub struct Engine {
    things: Vec<Thing>,
    groups: Vec<Group>,
    /// Every area; area 0 always exists.
    areas: Vec<Area>,
    /// Has `add_area` named area 0 yet?
    areas_added: bool,
    current: AreaId,
    /// Every door, in the order made.
    doors: Vec<(AreaId, crate::bytecode::Door)>,
    /// The hero and the door whose tile their centre was in at the last check or arrival.
    in_door: Option<(ThingId, usize)>,
    /// The arrivals that carried a hero since the last `take_arrivals`.
    arrivals: Vec<(AreaId, ThingId)>,
    /// The solid things, by area and the tile cells they cover.
    grid: HashMap<(u32, i32, i32), Vec<ThingId>>,
    /// The cells each thing is in the grid under (parallel to `things`).
    cells: Vec<Option<Cells>>,
    background: Colour,
    names: AssetNames,
    /// The animation clock, in seconds of game time.
    clock: f64,
    sounds: Vec<SoundCmd>,
    /// The thing the camera follows, if any.
    camera_target: Option<Target>,
    /// The camera offset in tiles; the last one worked out, kept when the target is gone.
    camera: std::cell::Cell<(f64, f64)>,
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
            areas: vec![Area { name: String::new(), size: None, ground: None, start: None }],
            areas_added: false,
            current: AreaId(0),
            doors: Vec::new(),
            in_door: None,
            arrivals: Vec::new(),
            grid: HashMap::new(),
            cells: Vec::new(),
            background: Colour::Black, names, clock: 0.0,
            sounds: Vec::new(),
            camera_target: None,
            camera: std::cell::Cell::new((0.0, 0.0)),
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
        self.make_on(kind, colour, size, x, y, text, false)
    }

    /// Adds a shape, fixed to the screen when `on_screen` (such a shape is placed exactly, not
    /// kept inside the world).
    #[allow(clippy::too_many_arguments)]
    pub fn make_on(&mut self, kind: ShapeKind, colour: Colour, size: f64, x: f64, y: f64, text: String, on_screen: bool) -> ThingId {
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
            on_screen,
            speed: DEFAULT_SPEED,
            behaviour: None,
            detour: Detour::default(),
            label: None,
            area: self.current,
            facing: Facing::Down,
        };
        // Placed exactly, then kept inside the world's edges (made is not moved). A thing on the
        // screen is kept inside the screen instead.
        let (hw, hh) = thing.half_extent();
        let bounds = if on_screen { (COLUMNS, ROWS) } else { self.world_size() };
        (thing.x, thing.y) = keep_inside(Box2 { x, y, hw, hh }, bounds);
        self.things.push(thing);
        self.cells.push(None);
        ThingId((self.things.len() - 1) as u32)
    }

    /// Sets the size of the current area, in tiles.
    pub fn set_world(&mut self, width: u32, height: u32) {
        self.areas[self.current.0 as usize].size = Some((width, height));
    }

    /// Adds an area of this size. The first call names and sizes area 0; each later call makes
    /// a new area, with grass as its ground.
    pub fn add_area(&mut self, name: &str, width: u32, height: u32) -> AreaId {
        if !self.areas_added {
            self.areas_added = true;
            let area = &mut self.areas[0];
            area.name = name.to_string();
            area.size = Some((width, height));
            return AreaId(0);
        }
        let ground = self.names.picture("grass");
        self.areas.push(Area { name: name.to_string(), size: Some((width, height)), ground, start: None });
        AreaId((self.areas.len() - 1) as u32)
    }

    /// Makes another area current, carrying nobody (used while building).
    pub fn set_area(&mut self, area: AreaId) {
        self.current = area;
    }

    /// The current area.
    pub fn area(&self) -> AreaId {
        self.current
    }

    /// An area's name (`""` for a `world` or no map).
    pub fn area_name(&self, area: AreaId) -> &str {
        &self.areas[area.0 as usize].name
    }

    /// How many areas there are.
    pub fn area_count(&self) -> usize {
        self.areas.len()
    }

    /// Sets the current area's start tile.
    pub fn set_start(&mut self, x: u32, y: u32) {
        self.areas[self.current.0 as usize].start = Some((x, y));
    }

    /// Adds a door in the current area: a thing showing the `door` picture that blocks nothing,
    /// belongs to no group and shows as text as `a door`.
    pub fn add_door(&mut self, digit: u8, x: u32, y: u32) -> ThingId {
        let (fx, fy) = (x as f64, y as f64);
        let id = match self.names.picture("door") {
            Some(p) => self.make_picture(p, 1.0, fx, fy),
            None => self.make(ShapeKind::Square, Colour::Brown, 1.0, fx, fy, String::new()),
        };
        self.thing_mut(id).label = Some("a door".into());
        self.doors.push((self.current, crate::bytecode::Door { digit, x, y }));
        id
    }

    /// The hero: the first thing in the current area, in the order made, that moves with keys.
    pub fn hero(&self) -> Option<ThingId> {
        self.things
            .iter()
            .position(|t| {
                !t.removed && !t.on_screen && t.area == self.current && matches!(t.behaviour, Some(Behaviour::MovesWith(_)))
            })
            .map(|i| ThingId(i as u32))
    }

    /// Travels to an area: the hero (if any) arrives on its start tile, or beside its first door
    /// in reading order, or else keeps their place, kept inside the new area. Without a hero only
    /// the area changes.
    pub fn go_to(&mut self, area: AreaId) {
        let Some(hero) = self.hero() else {
            self.current = area;
            return;
        };
        let first_door = self
            .doors
            .iter()
            .filter(|(a, _)| *a == area)
            .map(|(_, d)| (d.x, d.y))
            .min_by_key(|&(x, y)| (y, x));
        let at = match (self.areas[area.0 as usize].start, first_door) {
            (Some(start), _) => Some(start),
            (None, Some(door)) => Some(self.beside_door(area, door, hero)),
            (None, None) => None,
        };
        self.arrive(area, hero, at);
    }

    /// Door travel: a hero whose centre has just entered a door's tile is carried beside the
    /// door with the same digit in the other area, and the `door` sound plays.
    pub fn check_doors(&mut self) {
        if self.doors.is_empty() {
            return;
        }
        let Some(hero) = self.hero() else {
            self.in_door = None;
            return;
        };
        let now = self.door_under(hero);
        let entered = now.is_some() && self.in_door != now.map(|d| (hero, d));
        self.in_door = now.map(|d| (hero, d));
        let Some(d) = now.filter(|_| entered) else { return };
        let (from, door) = self.doors[d];
        let Some((area, to)) = crate::areas::partner(&self.doors, from, door.digit) else { return };
        let at = self.beside_door(area, (to.x, to.y), hero);
        self.arrive(area, hero, Some(at));
        if let Some(sound) = self.names.sound("door") {
            self.queue_sound(SoundCmd::Play(sound));
        }
    }

    /// The arrivals that carried a hero since the last call, in order.
    pub fn take_arrivals(&mut self) -> Vec<(AreaId, ThingId)> {
        std::mem::take(&mut self.arrivals)
    }

    /// The door in the current area whose tile cell holds the thing's centre, if any.
    fn door_under(&self, id: ThingId) -> Option<usize> {
        let t = self.thing(id);
        self.doors.iter().position(|(a, d)| {
            *a == t.area && (t.x - d.x as f64).abs() < 0.5 && (t.y - d.y as f64).abs() < 0.5
        })
    }

    /// The tile beside a door in an area, for this hero, trying the side they face first: tiles
    /// with a solid thing (other than the hero) or a door are not free.
    fn beside_door(&self, area: AreaId, door: (u32, u32), hero: ThingId) -> (u32, u32) {
        let size = self.areas[area.0 as usize].size.unwrap_or((COLUMNS as u32, ROWS as u32));
        let blocked = |x: u32, y: u32| {
            if self.doors.iter().any(|(a, d)| *a == area && (d.x, d.y) == (x, y)) {
                return true;
            }
            let Some(ids) = self.grid.get(&(area.0, x as i32, y as i32)) else { return false };
            ids.iter().filter(|&&t| t != hero).any(|&t| {
                let b = self.box_of(t);
                (b.x - x as f64).abs() < b.hw + 0.5 - crate::moving::EPS
                    && (b.y - y as f64).abs() < b.hh + 0.5 - crate::moving::EPS
            })
        };
        crate::areas::beside(door, size, self.thing(hero).facing, &blocked)
    }

    /// The hero arrives in an area: it becomes current, then the hero is placed exactly there
    /// (or kept where they are, inside the new area), keeping the way they face.
    fn arrive(&mut self, area: AreaId, hero: ThingId, at: Option<(u32, u32)>) {
        self.current = area;
        let flip = self.thing(hero).flip;
        self.thing_mut(hero).area = area;
        let (x, y) = match at {
            Some((x, y)) => (x as f64, y as f64),
            None => (self.thing(hero).x, self.thing(hero).y),
        };
        self.jump(hero, x, y);
        self.thing_mut(hero).flip = flip;
        self.reindex(hero);
        self.in_door = self.door_under(hero).map(|d| (hero, d));
        self.arrivals.push((area, hero));
    }

    /// Makes the camera follow a thing (or the only member of a group), or stop following.
    pub fn set_camera(&mut self, target: Option<Target>) {
        self.camera_target = target;
        self.camera();
    }

    /// The camera offset in tiles: how far the view's top-left corner is from the world's. The
    /// view's centre is the target's centre, kept inside the world; a world smaller than the view
    /// on an axis does not scroll on it. A target that is gone keeps the last offset.
    pub fn camera(&self) -> (f64, f64) {
        let target = self.camera_target.and_then(|target| match target {
            Target::Thing(id) => Some(id),
            Target::Group(g) => match self.members(g).as_slice() {
                [only] => Some(*only),
                _ => None,
            },
        });
        if let Some(t) = target.map(|id| self.thing(id)).filter(|t| self.live(t)) {
            let (width, height) = self.world_size();
            let axis = |at: f64, view: f64, world: f64| (at - 0.5 - view / 2.0).clamp(0.0, (world - view).max(0.0));
            self.camera.set((axis(t.x, COLUMNS, width), axis(t.y, ROWS, height)));
        }
        self.camera.get()
    }

    /// The current area's width and height in tiles (the screen's, when the program has no map).
    pub fn world_size(&self) -> (f64, f64) {
        self.size_of(self.current)
    }

    /// An area's width and height in tiles (the screen's, when the program has no map).
    fn size_of(&self, area: AreaId) -> (f64, f64) {
        match self.areas[area.0 as usize].size {
            Some((w, h)) => (w as f64, h as f64),
            None => (COLUMNS, ROWS),
        }
    }

    /// Is a thing in play here: not removed, and in the current area or on the screen?
    fn live(&self, t: &Thing) -> bool {
        !t.removed && (t.on_screen || t.area == self.current)
    }

    /// Makes a group. `picture` and `solid` are what a new member looks like.
    pub fn add_group(&mut self, name: &str, picture: Option<PictureId>, solid: bool, single: bool) -> GroupId {
        self.groups.push(Group { name: name.to_string(), picture, solid, single, members: Vec::new(), behaviour: None, speed: DEFAULT_SPEED });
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
        let (behaviour, speed) = {
            let g = &self.groups[group.0 as usize];
            (g.behaviour.clone(), g.speed)
        };
        let t = self.thing_mut(id);
        t.behaviour = behaviour;
        t.speed = speed;
        self.groups[group.0 as usize].members.push(id);
        self.reindex(id);
        id
    }

    /// The things of a group in the current area that are not removed, in the order made.
    pub fn members(&self, group: GroupId) -> Vec<ThingId> {
        self.groups[group.0 as usize].members.iter().copied().filter(|&m| self.live(self.thing(m))).collect()
    }

    /// The things of a group in every area that are not removed, in the order made.
    pub fn all_members(&self, group: GroupId) -> Vec<ThingId> {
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

    /// Sets the picture drawn tiled under the whole of the current area.
    pub fn set_ground(&mut self, picture: Option<PictureId>) {
        self.areas[self.current.0 as usize].ground = picture;
    }

    /// The solid-thing grid cell that holds a coordinate in an area.
    fn cell(&self, area: AreaId, v: f64) -> i32 {
        let (w, h) = self.size_of(area);
        (v + 0.5).floor().clamp(-1.0, w.max(h) + 2.0) as i32
    }

    /// The cells a thing's box covers, if it is in the grid at all.
    fn cells_of(&self, id: ThingId) -> Option<Cells> {
        let t = self.thing(id);
        if !t.solid || t.removed || t.on_screen {
            return None;
        }
        let (w, h) = t.half_extent();
        let a = t.area;
        Some((a.0, self.cell(a, t.x - w), self.cell(a, t.x + w), self.cell(a, t.y - h), self.cell(a, t.y + h)))
    }

    /// Brings the solid-thing grid up to date after a thing was made, moved, resized or removed.
    pub fn reindex(&mut self, id: ThingId) {
        let new = self.cells_of(id);
        let old = self.cells[id.0 as usize];
        if new == old {
            return;
        }
        if let Some((a, x0, x1, y0, y1)) = old {
            for cx in x0..=x1 {
                for cy in y0..=y1 {
                    if let Some(v) = self.grid.get_mut(&(a, cx, cy)) {
                        v.retain(|&t| t != id);
                        if v.is_empty() {
                            self.grid.remove(&(a, cx, cy));
                        }
                    }
                }
            }
        }
        if let Some((a, x0, x1, y0, y1)) = new {
            for cx in x0..=x1 {
                for cy in y0..=y1 {
                    self.grid.entry((a, cx, cy)).or_default().push(id);
                }
            }
        }
        self.cells[id.0 as usize] = new;
    }

    /// The boxes of the solid things in a region (tiles) of `except`'s area, apart from `except`.
    fn solids_in(&self, lo: (f64, f64), hi: (f64, f64), except: ThingId) -> Vec<Box2> {
        let a = self.thing(except).area;
        let mut ids: Vec<ThingId> = Vec::new();
        for cx in self.cell(a, lo.0)..=self.cell(a, hi.0) {
            for cy in self.cell(a, lo.1)..=self.cell(a, hi.1) {
                if let Some(v) = self.grid.get(&(a.0, cx, cy)) {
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

    /// Is the thing in the game's current area (not removed, and not fixed to the screen)?
    pub fn is_here(&self, id: ThingId) -> bool {
        let t = self.thing(id);
        !t.removed && !t.on_screen && t.area == self.current
    }

    /// Turns a thing to face the way it went from `(x0, y0)`: the way `x` changed, or the way
    /// `y` changed if `x` didn't. A thing that didn't move keeps its facing.
    fn face_moved(&mut self, id: ThingId, x0: f64, y0: f64) {
        let t = self.thing_mut(id);
        if t.x != x0 {
            t.facing = if t.x < x0 { Facing::Left } else { Facing::Right };
        } else if t.y != y0 {
            t.facing = if t.y < y0 { Facing::Up } else { Facing::Down };
        }
    }

    /// Moves a thing by `dx` then `dy`, each stopping flush against the world's edges and the
    /// first solid thing in the way, and turns it the way it went. A thing fixed to the screen
    /// just moves.
    pub fn move_by(&mut self, id: ThingId, dx: f64, dy: f64) {
        let (x0, y0) = (self.thing(id).x, self.thing(id).y);
        self.shift(id, dx, dy);
        self.face_moved(id, x0, y0);
    }

    fn shift(&mut self, id: ThingId, dx: f64, dy: f64) {
        if self.thing(id).on_screen {
            let t = self.thing(id);
            let (x, y) = (t.x + dx, t.y + dy);
            let (hw, hh) = t.half_extent();
            let (x, y) = keep_inside(Box2 { x, y, hw, hh }, (COLUMNS, ROWS));
            self.set_position(id, x, y);
            return;
        }
        let world = self.size_of(self.thing(id).area);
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

    /// Gives a thing a behaviour (or none), forgetting any detour.
    pub fn set_behaviour(&mut self, id: ThingId, behaviour: Option<Behaviour>) {
        let t = self.thing_mut(id);
        t.behaviour = behaviour;
        t.detour = Detour::default();
    }

    /// Gives a group's members, now and later, a behaviour (or none).
    pub fn set_group_behaviour(&mut self, group: GroupId, behaviour: Option<Behaviour>) {
        self.groups[group.0 as usize].behaviour = behaviour.clone();
        for id in self.all_members(group) {
            self.set_behaviour(id, behaviour.clone());
        }
    }

    /// Sets the speed of a group's members, now and later.
    pub fn set_group_speed(&mut self, group: GroupId, speed: f64) {
        self.groups[group.0 as usize].speed = speed;
        for id in self.all_members(group) {
            self.thing_mut(id).speed = speed;
        }
    }

    /// Runs every behaviour for one step of `dt` seconds, in the order things were made.
    pub fn update(&mut self, dt: f64, keys_down: &[Key], random: &mut dyn FnMut() -> f64) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        for i in 0..self.things.len() {
            let id = ThingId(i as u32);
            if !self.live(&self.things[i]) {
                continue;
            }
            let Some(mut behaviour) = self.things[i].behaviour.take() else { continue };
            let (x0, y0) = (self.things[i].x, self.things[i].y);
            self.run_behaviour(id, &mut behaviour, dt, keys_down, random);
            // Walking with keys turns the thing in `run_behaviour`; other behaviours face the way they went.
            if !matches!(behaviour, Behaviour::MovesWith(_)) {
                self.face_moved(id, x0, y0);
            }
            self.things[i].behaviour = Some(behaviour);
        }
    }

    fn run_behaviour(&mut self, id: ThingId, b: &mut Behaviour, dt: f64, keys: &[Key], random: &mut dyn FnMut() -> f64) {
        let step = self.thing(id).speed * dt;
        match b {
            Behaviour::MovesWith(set) => {
                let (l, r, u, d) = match set {
                    KeySet::Arrows => (Key::Left, Key::Right, Key::Up, Key::Down),
                    KeySet::Wasd => (Key::Letter('a'), Key::Letter('d'), Key::Letter('w'), Key::Letter('s')),
                };
                let held = |k: Key| keys.contains(&k);
                let (dx, dy) = key_direction(held(l), held(r), held(u), held(d));
                self.walk(id, Axis::X, dx * step, step);
                self.walk(id, Axis::Y, dy * step, step);
                // Face the way the held keys point, even when blocked; across beats up and down.
                let t = self.thing_mut(id);
                if dx != 0.0 {
                    t.facing = if dx < 0.0 { Facing::Left } else { Facing::Right };
                } else if dy != 0.0 {
                    t.facing = if dy < 0.0 { Facing::Up } else { Facing::Down };
                }
            }
            Behaviour::Chases(target) => self.chase(id, *target, CHASE_STOP, false, step, dt),
            Behaviour::Follows(target) => self.chase(id, *target, FOLLOW_STOP, true, step, dt),
            Behaviour::Wanders(state) => {
                let Some((dx, dy)) = state.step(dt, random) else { return };
                let (axis, delta) = if dx != 0.0 { (Axis::X, dx * step) } else { (Axis::Y, dy * step) };
                let (forward, slid) = self.walk(id, axis, delta, step);
                if step > 0.0 && slid == 0.0 && forward < step - 1e-9 {
                    state.blocked(random);
                }
            }
        }
    }

    /// Where a chaser's target is: the thing, or the nearest member of a group (the first made
    /// on a tie). `None` when there is nothing left to go after.
    fn target_centre(&self, id: ThingId, target: Target) -> Option<(f64, f64)> {
        let me = self.thing(id);
        match target {
            Target::Thing(t) => {
                let t = self.thing(t);
                self.live(t).then_some((t.x, t.y))
            }
            Target::Group(g) => {
                let mut best: Option<(f64, (f64, f64))> = None;
                for m in self.members(g).into_iter().filter(|&m| m != id) {
                    let t = self.thing(m);
                    let d = (t.x - me.x).hypot(t.y - me.y);
                    if best.is_none_or(|(b, _)| d < b) {
                        best = Some((d, (t.x, t.y)));
                    }
                }
                best.map(|(_, p)| p)
            }
        }
    }

    /// One step of `chases` or `follows`.
    fn chase(&mut self, id: ThingId, target: Target, stop_at: f64, inclusive: bool, step: f64, dt: f64) {
        let Some((tx, ty)) = self.target_centre(id, target) else {
            self.thing_mut(id).detour = Detour::default();
            return;
        };
        let (x, y) = (self.thing(id).x, self.thing(id).y);
        let (dx, dy) = (tx - x, ty - y);
        let dist = dx.hypot(dy);
        if (inclusive && dist <= stop_at) || (!inclusive && dist < stop_at) {
            self.thing_mut(id).detour = Detour::default();
            return;
        }
        let along = |axis: Axis| if axis == Axis::X { dx } else { dy };
        let detour = self.thing(id).detour;
        if detour.left > 0.0 {
            // Keep going along the wall until a step toward the target is free again.
            let d = along(detour.primary);
            if d == 0.0 {
                self.thing_mut(id).detour = Detour::default();
            } else {
                let (forward, slid) = self.walk(id, detour.primary, capped_step(d, step), step);
                if forward + slid > NO_PROGRESS {
                    self.thing_mut(id).detour = Detour::default();
                    return;
                }
                self.detour_step(id, detour, along(detour.axis), step, dt);
                return;
            }
        }
        let axis = chase_axis(dx, dy);
        let (forward, slid) = self.walk(id, axis, capped_step(along(axis), step), step);
        if forward + slid <= NO_PROGRESS {
            let detour = detour_toward(axis, along(across(axis)));
            self.detour_step(id, detour, along(detour.axis), step, dt);
        }
    }

    /// A step along the other axis, while a chaser goes around what blocked it.
    fn detour_step(&mut self, id: ThingId, mut detour: Detour, d: f64, step: f64, dt: f64) {
        let delta = if toward(d) == detour.sign { capped_step(d, step) } else { detour.sign * step };
        let (forward, slid) = self.walk(id, detour.axis, delta, step);
        if forward + slid <= NO_PROGRESS {
            // Blocked this way too: go the other way along the wall.
            detour.sign = -detour.sign;
        }
        detour.left = (detour.left - dt).max(0.0);
        if detour.left <= 1e-9 {
            detour.left = 0.0;
        }
        self.thing_mut(id).detour = detour;
    }

    /// Moves a thing along one axis as a behaviour does: stopping flush against edges and
    /// solids, and, if a solid in the way can be slid past (corner help), sliding by up to
    /// `slide` across. Returns how far it went along the axis, and how far it slid across.
    fn walk(&mut self, id: ThingId, axis: Axis, delta: f64, slide: f64) -> (f64, f64) {
        if delta == 0.0 {
            return (0.0, 0.0);
        }
        if self.thing(id).on_screen {
            let t = self.thing(id);
            let (x, y) = if axis == Axis::X { (t.x + delta, t.y) } else { (t.x, t.y + delta) };
            self.set_position(id, x, y);
            return (delta.abs(), 0.0);
        }
        let world = self.size_of(self.thing(id).area);
        let b = self.box_of(id);
        let reach = edge_delta(b, delta, axis, world);
        let margin = CORNER_REACH;
        let (lo, hi) = match axis {
            Axis::X => ((b.x - b.hw + reach.min(0.0), b.y - b.hh - margin), (b.x + b.hw + reach.max(0.0), b.y + b.hh + margin)),
            Axis::Y => ((b.x - b.hw - margin, b.y - b.hh + reach.min(0.0)), (b.x + b.hw + margin, b.y + b.hh + reach.max(0.0))),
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
        let forward = allowed.abs();
        let mut slid = 0.0;
        if stop.is_some()
            && forward < delta.abs() - NO_PROGRESS
            && let Some((shift, centre)) = corner_help(b, delta, axis, &solids, world)
        {
            let other = across(axis);
            let now = self.box_of(id);
            let before = if other == Axis::X { now.x } else { now.y };
            let want = if shift.abs() <= slide + 1e-9 { shift } else { shift.signum() * slide };
            self.slide(id, other, want);
            let after = self.box_of(id);
            let after = if other == Axis::X { after.x } else { after.y };
            slid = (after - before).abs();
            if want == shift && (after - before - shift).abs() < 1e-9 {
                // All the way: land exactly flush against the corner.
                let t = self.thing(id);
                let (x, y) = if other == Axis::X { (centre, t.y) } else { (t.x, centre) };
                self.set_position(id, x, y);
            }
        }
        (forward, slid)
    }

    /// A plain sweep along one axis (no corner help).
    fn slide(&mut self, id: ThingId, axis: Axis, delta: f64) {
        let world = self.size_of(self.thing(id).area);
        let b = self.box_of(id);
        let reach = edge_delta(b, delta, axis, world);
        let (lo, hi) = match axis {
            Axis::X => ((b.x - b.hw + reach.min(0.0), b.y - b.hh), (b.x + b.hw + reach.max(0.0), b.y + b.hh)),
            Axis::Y => ((b.x - b.hw, b.y - b.hh + reach.min(0.0)), (b.x + b.hw, b.y + b.hh + reach.max(0.0))),
        };
        let solids = self.solids_in(lo, hi, id);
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

    /// Places a thing exactly there, then keeps it inside its area's edges (the screen's, for a thing on the screen).
    pub fn jump(&mut self, id: ThingId, x: f64, y: f64) {
        let (hw, hh) = self.thing(id).half_extent();
        let bounds = if self.thing(id).on_screen { (COLUMNS, ROWS) } else { self.size_of(self.thing(id).area) };
        let (x, y) = keep_inside(Box2 { x, y, hw, hh }, bounds);
        self.set_position(id, x, y);
    }

    /// Adds a picture (in a `size` by `size` box) and returns its id.
    pub fn make_picture(&mut self, picture: PictureId, size: f64, x: f64, y: f64) -> ThingId {
        self.make_picture_on(picture, size, x, y, false)
    }

    /// As `make_picture`, fixed to the screen when `on_screen`.
    pub fn make_picture_on(&mut self, picture: PictureId, size: f64, x: f64, y: f64, on_screen: bool) -> ThingId {
        let id = self.make_on(ShapeKind::Picture, Colour::White, size, x, y, String::new(), on_screen);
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

    /// Do two shapes overlap? Just meeting does not count, unless one of them is solid (solid things
    /// stop flush against what they meet); removed shapes never touch.
    pub fn touching(&self, a: ThingId, b: ThingId) -> bool {
        let (a, b) = (self.thing(a), self.thing(b));
        if a.removed || b.removed || a.on_screen || b.on_screen || a.area != self.current || b.area != self.current {
            return false;
        }
        // Solid things stop flush against each other, so for them meeting counts as touching.
        let slack = if a.solid || b.solid { crate::moving::EPS } else { 0.0 };
        let circle = |t: &Thing| t.kind == ShapeKind::Circle;
        match (circle(a), circle(b)) {
            (true, true) => {
                let (dx, dy) = (a.x - b.x, a.y - b.y);
                let reach = (a.size + b.size) / 2.0 + slack;
                if slack > 0.0 {
                    dx * dx + dy * dy <= reach * reach
                } else {
                    dx * dx + dy * dy < reach * reach
                }
            }
            (true, false) => circle_touches_box(a, b, slack),
            (false, true) => circle_touches_box(b, a, slack),
            (false, false) => {
                let ((aw, ah), (bw, bh)) = (a.half_extent(), b.half_extent());
                if slack > 0.0 {
                    (a.x - b.x).abs() <= aw + bw + slack && (a.y - b.y).abs() <= ah + bh + slack
                } else {
                    (a.x - b.x).abs() < aw + bw && (a.y - b.y).abs() < ah + bh
                }
            }
        }
    }

    /// Has the shape reached any side of the world (or gone past it)?
    pub fn touching_edge(&self, a: ThingId) -> bool {
        let t = self.thing(a);
        if t.removed || t.on_screen || t.area != self.current {
            return false;
        }
        let (w, h) = t.half_extent();
        let (width, height) = self.world_size();
        t.x - w <= 0.5 || t.x + w >= width + 0.5 || t.y - h <= 0.5 || t.y + h >= height + 0.5
    }

    /// The last-made shape under a point in view pixels, if any. Things on the screen are checked
    /// first, then the world's things, which the camera has moved.
    pub fn hit(&self, px: f64, py: f64) -> Option<ThingId> {
        let (cx, cy) = self.camera();
        let screen = (px / TILE + 0.5, py / TILE + 0.5);
        let world = (screen.0 + cx, screen.1 + cy);
        let find = |on_screen: bool, (x, y): (f64, f64)| {
            self.things
                .iter()
                .enumerate()
                .rev()
                .find(|(_, t)| self.live(t) && t.on_screen == on_screen && covers(t, x, y))
                .map(|(i, _)| ThingId(i as u32))
        };
        find(true, screen).or_else(|| find(false, world))
    }

    /// What to draw: `Clear`, the ground, the solid things, the other world things, then the things
    /// fixed to the screen, each in the order made. Things off the view (by more than a tile) are left out.
    pub fn draw_list(&self) -> Vec<DrawItem> {
        let mut items = vec![DrawItem::Clear(self.background)];
        if let Some(picture) = self.areas[self.current.0 as usize].ground {
            let (w, h) = self.world_size();
            let (cx, cy) = self.camera();
            items.push(DrawItem::Ground { picture, x: -cx * TILE, y: -cy * TILE, columns: w as u32, rows: h as u32 });
        }
        let camera = self.camera();
        let live = |t: &&Thing| self.live(t);
        let passes: [&dyn Fn(&Thing) -> bool; 3] =
            [&|t| !t.on_screen && t.solid, &|t| !t.on_screen && !t.solid, &|t| t.on_screen];
        for pass in passes {
            for t in self.things.iter().filter(live).filter(|t| pass(t)) {
                // Things on the screen are not moved by the camera.
                let (cx, cy) = if t.on_screen { (0.0, 0.0) } else { camera };
                if !Self::in_view(t, cx, cy) {
                    continue;
                }
                self.draw_thing(t, cx, cy, &mut items);
            }
        }
        items
    }

    /// Does a thing's box overlap the view (at camera offset `cx, cy`), widened by a tile on every side?
    fn in_view(t: &Thing, cx: f64, cy: f64) -> bool {
        let (w, h) = t.half_extent();
        let (x, y) = (t.x - cx, t.y - cy);
        x + w > 0.5 - 1.0 && x - w < COLUMNS + 0.5 + 1.0 && y + h > 0.5 - 1.0 && y - h < ROWS + 0.5 + 1.0
    }

    fn draw_thing(&self, t: &Thing, cx: f64, cy: f64, items: &mut Vec<DrawItem>) {
        let (x, y) = ((t.x - 0.5 - cx) * TILE, (t.y - 0.5 - cy) * TILE);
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
fn circle_touches_box(c: &Thing, b: &Thing, slack: f64) -> bool {
    let (w, h) = b.half_extent();
    let nx = c.x.clamp(b.x - w, b.x + w);
    let ny = c.y.clamp(b.y - h, b.y + h);
    let (dx, dy) = (c.x - nx, c.y - ny);
    let r = c.size / 2.0 + slack;
    if slack > 0.0 {
        dx * dx + dy * dy <= r * r
    } else {
        dx * dx + dy * dy < r * r
    }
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
