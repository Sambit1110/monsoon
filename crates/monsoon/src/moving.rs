//! Movement rules over plain boxes. No engine state: boxes in, a distance out.

/// A box in tiles: a centre and half the width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box2 {
    pub x: f64,
    pub y: f64,
    pub hw: f64,
    pub hh: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

impl Box2 {
    /// The (low, high) ends of the box along an axis.
    pub fn span(self, axis: Axis) -> (f64, f64) {
        match axis {
            Axis::X => (self.x - self.hw, self.x + self.hw),
            Axis::Y => (self.y - self.hh, self.y + self.hh),
        }
    }
}

/// Moves the centre of a box to the nearest place where the box is inside the world's edges
/// (`x` in `[0.5, width + 0.5]`, `y` in `[0.5, height + 0.5]`). A box too big for the world
/// lines up with the top-left edges.
pub fn keep_inside(b: Box2, world: (f64, f64)) -> (f64, f64) {
    let fit = |v: f64, half: f64, size: f64| v.min(size + 0.5 - half).max(0.5 + half);
    (fit(b.x, b.hw, world.0), fit(b.y, b.hh, world.1))
}

/// How far the world's edges let a box move along an axis: `delta`, cut short at the edge.
pub fn edge_delta(mover: Box2, delta: f64, axis: Axis, world: (f64, f64)) -> f64 {
    let (lo, hi) = mover.span(axis);
    let size = if axis == Axis::X { world.0 } else { world.1 };
    if delta > 0.0 {
        delta.min((size + 0.5 - hi).max(0.0))
    } else {
        delta.max((0.5 - lo).min(0.0))
    }
}

/// The distance a box may move along one axis: `delta` cut short by the world's edges and by
/// the first solid box in its path, so it stops flush against it. Solid boxes that the mover
/// already overlaps are ignored, so a box can walk out of one. Meeting edge to edge is not
/// overlapping.
pub fn sweep_axis(mover: Box2, delta: f64, axis: Axis, solids: &[Box2], world: (f64, f64)) -> f64 {
    let mut allowed = edge_delta(mover, delta, axis, world);
    if allowed == 0.0 {
        return 0.0;
    }
    let other = if axis == Axis::X { Axis::Y } else { Axis::X };
    let (m_lo, m_hi) = mover.span(axis);
    let (mo_lo, mo_hi) = mover.span(other);
    for s in solids {
        let (s_lo, s_hi) = s.span(axis);
        let (so_lo, so_hi) = s.span(other);
        // Beside the path, not in it.
        if so_hi <= mo_lo || so_lo >= mo_hi {
            continue;
        }
        if allowed > 0.0 && s_lo >= m_hi {
            allowed = allowed.min(s_lo - m_hi);
        } else if allowed < 0.0 && s_hi <= m_lo {
            allowed = allowed.max(s_hi - m_lo);
        }
    }
    allowed
}
