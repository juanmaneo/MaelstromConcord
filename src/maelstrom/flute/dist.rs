//! Manhattan distance (`flute/src/3.1/dist.cpp`).

use crate::maelstrom::Unit;
use crate::maelstrom::point::Point;

/// Manhattan distance between two points. The C original also exposes `dist2`,
/// which performs the same arithmetic through pointers; Rust references make
/// that a second entry point with no separate behavior, so it is not ported.
pub fn dist(p: Point, q: Point) -> Unit {
    (p.get_x() - q.get_x()).abs() + (p.get_y() - q.get_y()).abs()
}
