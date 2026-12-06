// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad geometry/point_types.h; copyright The KiCad Developers.
//! Header-owned geometric point meanings. The metadata member is an `int`, so
//! `TypedPoint2I` retains every signed value, including combinations and unknown bits.
use crate::Vector2I;

pub const PT_NONE: i32 = 0;
pub const PT_CENTER: i32 = 1 << 0;
pub const PT_END: i32 = 1 << 1;
pub const PT_MID: i32 = 1 << 2;
pub const PT_QUADRANT: i32 = 1 << 3;
pub const PT_CORNER: i32 = 1 << 4;
pub const PT_INTERSECTION: i32 = 1 << 5;
pub const PT_ON_ELEMENT: i32 = 1 << 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypedPoint2I {
    pub point: Vector2I,
    pub types: i32,
}

impl TypedPoint2I {
    pub const fn new(point: Vector2I, types: i32) -> Self {
        Self { point, types }
    }
}
