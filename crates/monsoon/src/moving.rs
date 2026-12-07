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

/// Boxes closer than this count as just meeting, so a last-bit rounding error never decides
/// whether a thing is blocked or walks through.
pub const EPS: f64 = 1e-9;

/// The distance a box may move along one axis: `delta` cut short by the world's edges and by
/// the first solid box in its path, so it stops flush against it. Solid boxes that the mover
/// already overlaps are ignored, so a box can walk out of one. Meeting edge to edge is not
/// overlapping. See `sweep_stop` for where the box ends up.
pub fn sweep_axis(mover: Box2, delta: f64, axis: Axis, solids: &[Box2], world: (f64, f64)) -> f64 {
    sweep_stop(mover, delta, axis, solids, world).0
}

/// Like `sweep_axis`, but also gives the centre the box should end at when a solid stopped it:
/// flush against the solid and never overlapping it, whatever the rounding.
pub fn sweep_stop(mover: Box2, delta: f64, axis: Axis, solids: &[Box2], world: (f64, f64)) -> (f64, Option<f64>) {
    let mut allowed = edge_delta(mover, delta, axis, world);
    if allowed == 0.0 {
        return (0.0, None);
    }
    let other = if axis == Axis::X { Axis::Y } else { Axis::X };
    let (m_lo, m_hi) = mover.span(axis);
    let (mo_lo, mo_hi) = mover.span(other);
    let half = if axis == Axis::X { mover.hw } else { mover.hh };
    let centre = if axis == Axis::X { mover.x } else { mover.y };
    let mut stop = None;
    for s in solids {
        let (s_lo, s_hi) = s.span(axis);
        let (so_lo, so_hi) = s.span(other);
        // Beside the path, not in it.
        if so_hi <= mo_lo + EPS || so_lo >= mo_hi - EPS {
            continue;
        }
        if allowed > 0.0 && s_lo >= m_hi - EPS {
            let gap = (s_lo - m_hi).max(0.0);
            if gap <= allowed {
                allowed = gap;
                // The largest centre whose far edge is not past the solid's near edge.
                let mut c = s_lo - half;
                while c + half > s_lo {
                    c = c.next_down();
                }
                stop = Some(c.max(centre));
            }
        } else if allowed < 0.0 && s_hi <= m_lo + EPS {
            let gap = (s_hi - m_lo).min(0.0);
            if gap >= allowed {
                allowed = gap;
                let mut c = s_hi + half;
                while c - half < s_hi {
                    c = c.next_up();
                }
                stop = Some(c.min(centre));
            }
        }
    }
    (allowed, stop)
}

// ---- behaviours ----

/// How far across an axis corner help may slide a thing.
pub const CORNER_REACH: f64 = 0.4;

/// The other axis.
pub fn across(axis: Axis) -> Axis {
    if axis == Axis::X { Axis::Y } else { Axis::X }
}

/// -1, 0 or 1: which way a distance points.
pub fn toward(d: f64) -> f64 {
    if d > 0.0 {
        1.0
    } else if d < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// The step along one axis that goes toward a distance `d` away, without going past it.
pub fn capped_step(d: f64, step: f64) -> f64 {
    toward(d) * step.min(d.abs())
}

/// The axis a chaser moves along first: the one with the larger distance (`x` when level).
pub fn chase_axis(dx: f64, dy: f64) -> Axis {
    if dx.abs() >= dy.abs() { Axis::X } else { Axis::Y }
}

/// The longest a chaser keeps going along a wall, in seconds.
pub const DETOUR_SECONDS: f64 = 3.0;

/// A chaser's detour: the axis it was blocked on, the axis and way it goes instead, and how
/// long it may keep going. `left` of 0 means none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Detour {
    pub primary: Axis,
    pub axis: Axis,
    pub sign: f64,
    pub left: f64,
}

impl Default for Detour {
    fn default() -> Self {
        Detour { primary: Axis::X, axis: Axis::Y, sign: 1.0, left: 0.0 }
    }
}

/// The way a chaser goes on its detour: toward the target along the other axis, or down or
/// right when level with it.
pub fn detour_toward(axis: Axis, d_other: f64) -> Detour {
    let sign = if d_other == 0.0 { 1.0 } else { toward(d_other) };
    Detour { primary: axis, axis: across(axis), sign, left: DETOUR_SECONDS }
}

/// The unit direction the held keys point in: opposite keys cancel, and two at right angles
/// share the speed (each axis at 1/√2).
pub fn key_direction(left: bool, right: bool, up: bool, down: bool) -> (f64, f64) {
    let dx = f64::from(right) - f64::from(left);
    let dy = f64::from(down) - f64::from(up);
    if dx != 0.0 && dy != 0.0 {
        (dx * std::f64::consts::FRAC_1_SQRT_2, dy * std::f64::consts::FRAC_1_SQRT_2)
    } else {
        (dx, dy)
    }
}

/// The direction a wanderer takes for a random number `r`: `[left, right, up, down][floor(r × 4)]`.
pub fn wander_direction(r: f64) -> (f64, f64) {
    let i = ((r * 4.0).floor().max(0.0) as usize).min(3);
    [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)][i]
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum WanderPhase {
    /// About to choose a direction and a time.
    Idle,
    Walking((f64, f64)),
    Pausing,
}

/// A wanderer's walk and pause, one step of time at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WanderState {
    phase: WanderPhase,
    left: f64,
}

impl Default for WanderState {
    fn default() -> Self {
        WanderState::new()
    }
}

impl WanderState {
    pub fn new() -> WanderState {
        WanderState { phase: WanderPhase::Idle, left: 0.0 }
    }

    /// The direction to walk during the next `dt` seconds, or `None` while pausing. A walk
    /// lasts `1 + r` seconds and a pause `0.5 + r`, each `r` a fresh draw.
    pub fn step(&mut self, dt: f64, random: &mut dyn FnMut() -> f64) -> Option<(f64, f64)> {
        if self.phase == WanderPhase::Idle {
            let dir = wander_direction(random());
            self.left = 1.0 + random();
            self.phase = WanderPhase::Walking(dir);
        }
        match self.phase {
            WanderPhase::Walking(dir) => {
                self.left -= dt;
                if self.left <= EPS {
                    self.left = 0.5 + random();
                    self.phase = WanderPhase::Pausing;
                }
                Some(dir)
            }
            _ => {
                self.left -= dt;
                if self.left <= EPS {
                    self.phase = WanderPhase::Idle;
                }
                None
            }
        }
    }

    /// The step just taken was blocked: choose another direction at once.
    pub fn blocked(&mut self, random: &mut dyn FnMut() -> f64) {
        if let WanderPhase::Walking(_) = self.phase {
            self.phase = WanderPhase::Walking(wander_direction(random()));
        }
    }
}

/// Corner help. A box moving `delta` along `axis` is stopped by a solid. If sliding it up to
/// `CORNER_REACH` across the other axis would let it pass, this gives the slide: how far, and
/// the centre it would end at (flush against the blocker). The smaller slide wins.
pub fn corner_help(mover: Box2, delta: f64, axis: Axis, solids: &[Box2], world: (f64, f64)) -> Option<(f64, f64)> {
    sweep_stop(mover, delta, axis, solids, world).1?;
    let other = across(axis);
    let (mo_lo, mo_hi) = mover.span(other);
    let (centre, half) = if other == Axis::X { (mover.x, mover.hw) } else { (mover.y, mover.hh) };
    let mut best: Option<(f64, f64)> = None;
    for s in solids {
        let (so_lo, so_hi) = s.span(other);
        if so_hi <= mo_lo + EPS || so_lo >= mo_hi - EPS {
            continue;
        }
        let mut up = so_hi + half;
        while up - half < so_hi {
            up = up.next_up();
        }
        let mut down = so_lo - half;
        while down + half > so_lo {
            down = down.next_down();
        }
        for c in [up, down] {
            let slide = c - centre;
            if slide == 0.0 || slide.abs() > CORNER_REACH + EPS {
                continue;
            }
            if best.is_some_and(|(b, _)| b.abs() <= slide.abs()) {
                continue;
            }
            let moved = if other == Axis::X { Box2 { x: c, ..mover } } else { Box2 { y: c, ..mover } };
            let fits = keep_inside(moved, world) == (moved.x, moved.y);
            let (passes, _) = sweep_stop(moved, delta, axis, solids, world);
            if fits && (passes - delta).abs() < 1e-12 {
                best = Some((slide, c));
            }
        }
    }
    best
}
