//! The built-in pictures and sounds, and the numbering of every picture and
//! sound a game uses. Pure: it only decodes bytes it is given. It never touches
//! files, the clock, the window or the speakers.

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};

use image::{ImageDecoder, codecs::png::PngDecoder};

/// The most pixels a picture may have, either way.
pub const MAX_PICTURE_SIDE: u32 = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PictureId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SoundId(pub u16);

/// The built-in picture names, in id order.
pub const BUILTIN_PICTURES: &[&str] = &[
    "knight",
    "soldier",
    "wizard",
    "villager",
    "old_man",
    "dwarf",
    "princess",
    "old_woman",
    "slime",
    "cyclops",
    "crab",
    "bat",
    "ghost",
    "spider",
    "rat",
    "chest",
    "open_chest",
    "potion",
    "blue_potion",
    "green_potion",
    "sword",
    "axe",
    "hammer",
    "shield",
    "wall",
    "floor",
    "door",
    "grave",
    "grass",
    "flowers",
    "tree",
    "pine",
    "autumn_tree",
    "bush",
    "mushroom",
    "dirt",
    "path",
    "sign",
    "coin",
    "key",
    "bow",
    "arrow",
    "bomb",
    "bucket",
    "beehive",
    "water",
    "heart",
    "rock",
];

/// The built-in sound names, in id order.
pub const BUILTIN_SOUNDS: &[&str] = &[
    "coin",
    "hit",
    "door",
    "step",
    "chop",
    "slash",
    "bell",
    "glass",
    "metal",
    "click",
    "select",
    "confirm",
    "error",
    "drop",
];

/// The first this-many built-in pictures are characters (they bob and face).
const CHARACTERS: usize = 15;

enum Src {
    Png(&'static [u8]),
    Grid(&'static [&'static str; 16]),
}

static PICTURE_SOURCES: &[(&str, Src)] = &[
    ("knight", Src::Png(include_bytes!("../assets/pictures/knight.png"))),
    ("soldier", Src::Png(include_bytes!("../assets/pictures/soldier.png"))),
    ("wizard", Src::Png(include_bytes!("../assets/pictures/wizard.png"))),
    ("villager", Src::Png(include_bytes!("../assets/pictures/villager.png"))),
    ("old_man", Src::Png(include_bytes!("../assets/pictures/old_man.png"))),
    ("dwarf", Src::Png(include_bytes!("../assets/pictures/dwarf.png"))),
    ("princess", Src::Png(include_bytes!("../assets/pictures/princess.png"))),
    ("old_woman", Src::Png(include_bytes!("../assets/pictures/old_woman.png"))),
    ("slime", Src::Png(include_bytes!("../assets/pictures/slime.png"))),
    ("cyclops", Src::Png(include_bytes!("../assets/pictures/cyclops.png"))),
    ("crab", Src::Png(include_bytes!("../assets/pictures/crab.png"))),
    ("bat", Src::Png(include_bytes!("../assets/pictures/bat.png"))),
    ("ghost", Src::Png(include_bytes!("../assets/pictures/ghost.png"))),
    ("spider", Src::Png(include_bytes!("../assets/pictures/spider.png"))),
    ("rat", Src::Png(include_bytes!("../assets/pictures/rat.png"))),
    ("chest", Src::Png(include_bytes!("../assets/pictures/chest.png"))),
    ("open_chest", Src::Png(include_bytes!("../assets/pictures/open_chest.png"))),
    ("potion", Src::Png(include_bytes!("../assets/pictures/potion.png"))),
    ("blue_potion", Src::Png(include_bytes!("../assets/pictures/blue_potion.png"))),
    ("green_potion", Src::Png(include_bytes!("../assets/pictures/green_potion.png"))),
    ("sword", Src::Png(include_bytes!("../assets/pictures/sword.png"))),
    ("axe", Src::Png(include_bytes!("../assets/pictures/axe.png"))),
    ("hammer", Src::Png(include_bytes!("../assets/pictures/hammer.png"))),
    ("shield", Src::Png(include_bytes!("../assets/pictures/shield.png"))),
    ("wall", Src::Png(include_bytes!("../assets/pictures/wall.png"))),
    ("floor", Src::Png(include_bytes!("../assets/pictures/floor.png"))),
    ("door", Src::Png(include_bytes!("../assets/pictures/door.png"))),
    ("grave", Src::Png(include_bytes!("../assets/pictures/grave.png"))),
    ("grass", Src::Png(include_bytes!("../assets/pictures/grass.png"))),
    ("flowers", Src::Png(include_bytes!("../assets/pictures/flowers.png"))),
    ("tree", Src::Png(include_bytes!("../assets/pictures/tree.png"))),
    ("pine", Src::Png(include_bytes!("../assets/pictures/pine.png"))),
    ("autumn_tree", Src::Png(include_bytes!("../assets/pictures/autumn_tree.png"))),
    ("bush", Src::Png(include_bytes!("../assets/pictures/bush.png"))),
    ("mushroom", Src::Png(include_bytes!("../assets/pictures/mushroom.png"))),
    ("dirt", Src::Png(include_bytes!("../assets/pictures/dirt.png"))),
    ("path", Src::Png(include_bytes!("../assets/pictures/path.png"))),
    ("sign", Src::Png(include_bytes!("../assets/pictures/sign.png"))),
    ("coin", Src::Png(include_bytes!("../assets/pictures/coin.png"))),
    ("key", Src::Png(include_bytes!("../assets/pictures/key.png"))),
    ("bow", Src::Png(include_bytes!("../assets/pictures/bow.png"))),
    ("arrow", Src::Png(include_bytes!("../assets/pictures/arrow.png"))),
    ("bomb", Src::Png(include_bytes!("../assets/pictures/bomb.png"))),
    ("bucket", Src::Png(include_bytes!("../assets/pictures/bucket.png"))),
    ("beehive", Src::Png(include_bytes!("../assets/pictures/beehive.png"))),
    ("water", Src::Grid(&WATER)),
    ("heart", Src::Grid(&HEART)),
    ("rock", Src::Grid(&ROCK)),
];

static SOUND_SOURCES: &[&[u8]] = &[
    include_bytes!("../assets/sounds/coin.ogg"),
    include_bytes!("../assets/sounds/hit.ogg"),
    include_bytes!("../assets/sounds/door.ogg"),
    include_bytes!("../assets/sounds/step.ogg"),
    include_bytes!("../assets/sounds/chop.ogg"),
    include_bytes!("../assets/sounds/slash.ogg"),
    include_bytes!("../assets/sounds/bell.ogg"),
    include_bytes!("../assets/sounds/glass.ogg"),
    include_bytes!("../assets/sounds/metal.ogg"),
    include_bytes!("../assets/sounds/click.ogg"),
    include_bytes!("../assets/sounds/select.ogg"),
    include_bytes!("../assets/sounds/confirm.ogg"),
    include_bytes!("../assets/sounds/error.ogg"),
    include_bytes!("../assets/sounds/drop.ogg"),
];

// Pictures drawn in code. `.` is clear; the letters are in `grid_colour`.
const WATER: [&str; 16] = [
    "BBBBBBBBBBBBBBBB",
    "BBBBWWWWBBBBBBBB",
    "BBBWBBBBWWBBBBBB",
    "BBBBBBBBBBWWWWBB",
    "BBBBBBBBBBBBBBBB",
    "BBBBBBBBBBBBBBBB",
    "WWWBBBBBBBBBBBWW",
    "BBBWWWWBBBBBBBBB",
    "BBWBBBBWWBBBBBBB",
    "BBBBBBBBBWWWWBBB",
    "BBBBBBBBBBBBBBBB",
    "BBBBBBBBBBBBBBBB",
    "BBBBBBBWWWWBBBBB",
    "BBWWBBBBBBWWWBBB",
    "BBBBBBBBBBBBBBBB",
    "BBBBBBBBBBBBBBBB",
];

const HEART: [&str; 16] = [
    "................",
    "................",
    "...OOOO..OOOO...",
    "..OLLRROORRRRO..",
    ".OLLRRRRRRRRRRO.",
    ".OLRRRRRRRRRRRO.",
    ".ORRRRRRRRRRRRO.",
    ".ORRRRRRRRRRRRO.",
    "..ORRRRRRRRRRO..",
    "..ORRRRRRRRRRO..",
    "...ORRRRRRRRO...",
    "....ORRRRRRO....",
    ".....ORRRRO.....",
    "......ORRO......",
    ".......OO.......",
    "................",
];

const ROCK: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    ".....OOOOOO.....",
    "...OOLLLLGGOO...",
    "..OLLLLGGGGGGO..",
    ".OLLLGGGGGGGGGO.",
    ".OLLGGGGGGGGGGO.",
    ".OLGGGGGGGGGGDO.",
    ".OGGGGGGGGGGDDO.",
    ".OGGGGGGGGDDDDO.",
    "..ODDDDDDDDDDO..",
    "...OOOOOOOOOO...",
    "................",
    "................",
];

fn grid_colour(c: u8) -> [u8; 4] {
    match c {
        b'O' => [0x3f, 0x26, 0x31, 0xff], // the packs' dark outline
        b'R' => [0xe8, 0x45, 0x37, 0xff],
        b'L' => [0xff, 0x70, 0x6d, 0xff],
        b'G' => [0x8b, 0x9b, 0xb4, 0xff],
        b'D' => [0x5a, 0x69, 0x88, 0xff],
        b'B' => [0x3b, 0x8f, 0xd9, 0xff],
        b'W' => [0x8f, 0xd3, 0xff, 0xff],
        _ => [0, 0, 0, 0],
    }
}

fn draw_grid(grid: &[&str; 16]) -> Rgba {
    let mut pixels = Vec::with_capacity(16 * 16 * 4);
    for row in grid {
        let bytes = row.as_bytes();
        for x in 0..16 {
            pixels.extend_from_slice(&grid_colour(bytes.get(x).copied().unwrap_or(b'.')));
        }
    }
    Rgba { width: 16, height: 16, pixels }
}

/// A picture as rows of RGBA8 pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct Rgba {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// How many times bigger the docs show each built-in picture.
pub const DOCS_PICTURE_SCALE: u32 = 4;

/// The picture made `times` times bigger: each pixel becomes a `times × times`
/// block with exactly the same RGBA bytes, so it stays crisp.
pub fn scaled(picture: &Rgba, times: u32) -> Rgba {
    let (w, t) = (picture.width as usize, times as usize);
    let mut pixels = Vec::with_capacity(picture.pixels.len() * t * t);
    for row in picture.pixels.chunks_exact(w * 4) {
        let mut wide = Vec::with_capacity(row.len() * t);
        for px in row.chunks_exact(4) {
            for _ in 0..t {
                wide.extend_from_slice(px);
            }
        }
        for _ in 0..t {
            pixels.extend_from_slice(&wide);
        }
    }
    Rgba { width: picture.width * times, height: picture.height * times, pixels }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssetError {
    Broken,
    TooBig { width: u32, height: u32 },
}

/// Decode a PNG. Refuses more than 2048 pixels either way before reading any
/// pixels. Never panics.
pub fn decode_picture(bytes: &[u8]) -> Result<Rgba, AssetError> {
    catch_unwind(AssertUnwindSafe(|| decode_picture_inner(bytes))).unwrap_or(Err(AssetError::Broken))
}

/// The width and height from the PNG header, read straight from the bytes, so a
/// huge picture is refused before anything is decoded.
fn png_header_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || bytes[..8] != *b"\x89PNG\r\n\x1a\n" || bytes[12..16] != *b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Some((width, height))
}

fn decode_picture_inner(bytes: &[u8]) -> Result<Rgba, AssetError> {
    let (width, height) = png_header_size(bytes).ok_or(AssetError::Broken)?;
    if width > MAX_PICTURE_SIDE || height > MAX_PICTURE_SIDE {
        return Err(AssetError::TooBig { width, height });
    }
    let decoder = PngDecoder::new(Cursor::new(bytes)).map_err(|_| AssetError::Broken)?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 || width > MAX_PICTURE_SIDE || height > MAX_PICTURE_SIDE {
        return Err(AssetError::Broken);
    }
    let image = image::DynamicImage::from_decoder(decoder).map_err(|_| AssetError::Broken)?;
    Ok(Rgba { width, height, pixels: image.to_rgba8().into_raw() })
}

/// Decode every frame of a WAV or OGG sound, to be sure it will play. Never
/// panics.
pub fn check_sound(bytes: &[u8]) -> Result<(), AssetError> {
    catch_unwind(AssertUnwindSafe(|| check_sound_inner(bytes))).unwrap_or(Err(AssetError::Broken))
}

fn check_sound_inner(bytes: &[u8]) -> Result<(), AssetError> {
    let mut reader = audrey::Reader::new(Cursor::new(bytes)).map_err(|_| AssetError::Broken)?;
    let description = reader.description();
    if !(1..=2).contains(&description.channel_count()) || !(4000..=384_000).contains(&description.sample_rate()) {
        return Err(AssetError::Broken);
    }
    for sample in reader.samples::<i16>() {
        sample.map_err(|_| AssetError::Broken)?;
    }
    Ok(())
}

/// The names of every picture and sound, built-ins first. The index is the id.
#[derive(Debug, Clone, PartialEq)]
pub struct AssetNames {
    /// Name and "animated" (a built-in character).
    pub pictures: Vec<(String, bool)>,
    pub sounds: Vec<String>,
}

impl AssetNames {
    pub fn builtin() -> AssetNames {
        AssetNames {
            pictures: BUILTIN_PICTURES.iter().enumerate().map(|(i, n)| (n.to_string(), i < CHARACTERS)).collect(),
            sounds: BUILTIN_SOUNDS.iter().map(|n| n.to_string()).collect(),
        }
    }

    pub fn picture(&self, name: &str) -> Option<PictureId> {
        self.pictures.iter().position(|(n, _)| n == name).map(|i| PictureId(i as u16))
    }

    pub fn sound(&self, name: &str) -> Option<SoundId> {
        self.sounds.iter().position(|n| n == name).map(|i| SoundId(i as u16))
    }

    pub fn picture_name(&self, id: PictureId) -> &str {
        &self.pictures[id.0 as usize].0
    }
}

/// Every picture (decoded) and sound (the file bytes), numbered like `names`.
pub struct Assets {
    pub names: AssetNames,
    pub pictures: Vec<Rgba>,
    pub sounds: Vec<Vec<u8>>,
}

impl Assets {
    /// The embedded pack.
    pub fn builtin() -> Assets {
        let pictures = PICTURE_SOURCES
            .iter()
            .map(|(_, src)| match src {
                Src::Png(bytes) => decode_picture(bytes).expect("the built-in pictures are valid"),
                Src::Grid(grid) => draw_grid(grid),
            })
            .collect();
        let sounds = SOUND_SOURCES.iter().map(|b| b.to_vec()).collect();
        Assets { names: AssetNames::builtin(), pictures, sounds }
    }

    /// Add a picture file, named exactly as written. The same name twice gives
    /// the first id.
    pub fn add_picture_file(&mut self, file: &str, bytes: &[u8]) -> Result<PictureId, AssetError> {
        if let Some(id) = self.names.picture(file) {
            return Ok(id);
        }
        let picture = decode_picture(bytes)?;
        let id = u16::try_from(self.pictures.len()).map_err(|_| AssetError::Broken)?;
        self.names.pictures.push((file.to_string(), false));
        self.pictures.push(picture);
        Ok(PictureId(id))
    }

    /// Add a sound file, named exactly as written. The same name twice gives
    /// the first id.
    pub fn add_sound_file(&mut self, file: &str, bytes: &[u8]) -> Result<SoundId, AssetError> {
        if let Some(id) = self.names.sound(file) {
            return Ok(id);
        }
        check_sound(bytes)?;
        let id = u16::try_from(self.sounds.len()).map_err(|_| AssetError::Broken)?;
        self.names.sounds.push(file.to_string());
        self.sounds.push(bytes.to_vec());
        Ok(SoundId(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_line_up() {
        assert_eq!(PICTURE_SOURCES.len(), BUILTIN_PICTURES.len());
        for (i, (name, _)) in PICTURE_SOURCES.iter().enumerate() {
            assert_eq!(*name, BUILTIN_PICTURES[i]);
        }
        assert_eq!(SOUND_SOURCES.len(), BUILTIN_SOUNDS.len());
        assert_eq!(BUILTIN_PICTURES[CHARACTERS - 1], "rat");
        assert_eq!(BUILTIN_PICTURES[CHARACTERS], "chest");
    }

    #[test]
    fn drawn_grids_are_sixteen_by_sixteen() {
        for grid in [&WATER, &HEART, &ROCK] {
            for row in grid {
                assert_eq!(row.len(), 16);
            }
        }
    }
}
