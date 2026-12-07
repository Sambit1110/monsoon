//! The pure rules for areas: which door a door leads to, and the tile beside a door.
//!
//! Tiles are counted from 1, as in the maps.

use crate::bytecode::Door;
use crate::engine::{AreaId, Facing};

/// The tile a thing arrives on beside a door: the first free one of the side it faces, then
/// right, left, down and up. A tile is free if it is inside the area (`size` is its width and
/// height) and not `blocked` (a solid thing or a door is there). With none free, the door's own
/// tile.
pub fn beside(door: (u32, u32), size: (u32, u32), facing: Facing, blocked: &dyn Fn(u32, u32) -> bool) -> (u32, u32) {
    let (x, y) = door;
    let side = |f: Facing| match f {
        Facing::Right => (x.checked_add(1), Some(y)),
        Facing::Left => (x.checked_sub(1), Some(y)),
        Facing::Down => (Some(x), y.checked_add(1)),
        Facing::Up => (Some(x), y.checked_sub(1)),
    };
    let order = [Facing::Right, Facing::Left, Facing::Down, Facing::Up];
    std::iter::once(facing)
        .chain(order.into_iter().filter(|&f| f != facing))
        .filter_map(|f| match side(f) {
            (Some(cx), Some(cy)) => Some((cx, cy)),
            _ => None,
        })
        .find(|&(cx, cy)| (1..=size.0).contains(&cx) && (1..=size.1).contains(&cy) && !blocked(cx, cy))
        .unwrap_or(door)
}

/// The door with the same digit in another area, and that area.
pub fn partner(doors: &[(AreaId, Door)], from: AreaId, digit: u8) -> Option<(AreaId, Door)> {
    doors.iter().copied().find(|(area, door)| *area != from && door.digit == digit)
}
