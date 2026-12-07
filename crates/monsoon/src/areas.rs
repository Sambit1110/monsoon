//! The pure rules for areas: which door a door leads to, and the tile beside a door.
//!
//! Tiles are counted from 1, as in the maps.

use crate::bytecode::Door;
use crate::engine::AreaId;

/// The tile a thing arrives on beside a door: the first free one of right, left, down and up.
/// A tile is free if it is inside the area (`size` is its width and height) and not `blocked`
/// (a solid thing or a door is there). With none free, the door's own tile.
pub fn beside(door: (u32, u32), size: (u32, u32), blocked: &dyn Fn(u32, u32) -> bool) -> (u32, u32) {
    let (x, y) = door;
    let candidates = [(x.checked_add(1), Some(y)), (x.checked_sub(1), Some(y)), (Some(x), y.checked_add(1)), (Some(x), y.checked_sub(1))];
    candidates
        .into_iter()
        .filter_map(|(cx, cy)| Some((cx?, cy?)))
        .find(|&(cx, cy)| (1..=size.0).contains(&cx) && (1..=size.1).contains(&cy) && !blocked(cx, cy))
        .unwrap_or(door)
}

/// The door with the same digit in another area, and that area.
pub fn partner(doors: &[(AreaId, Door)], from: AreaId, digit: u8) -> Option<(AreaId, Door)> {
    doors.iter().copied().find(|(area, door)| *area != from && door.digit == digit)
}
