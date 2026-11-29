// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/line.cpp.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The out-of-line `LINE` members (libs/kimath/src/geometry/line.cpp) at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `libs.kimath.src.geometry.line.application.ui.p001` owns all four bodies, attached here
//! to the header unit's [`Line`] as its C++ members: `Intersect( const SEG& )`
//! ([`Line::intersect_seg`]), `Intersect( const LINE& )` ([`Line::intersect_line`]), `Distance`
//! ([`Line::distance`]) and `NearestPoint` ([`Line::nearest_point`]). The overloads take the
//! suffixes of the accepted `SEG` port.
//!
//! The `LINE` type, its constructors, `operator==` and `GetContainedSeg` are inline in
//! `geometry/line.h`, owned by [`LINE_HEADER_UNIT`] ([`crate::line`]). Each body reads only the
//! line's one member, `SEG m_seg` (through [`Line::get_contained_seg`]), and `aOther.m_seg` for
//! the other line; no body calls another `LINE` member.
//!
//! `SEG::Intersect`, `SEG::Contains` and `SEG::LineDistance` are the accepted seg.cpp port
//! ([`crate::seg`]); `rescale<int64_t>` is the accepted util.cpp port. Signed `int` and `int64_t`
//! overflow is undefined in the C++ and is refused with [`SegError::Undefined`] at the first such
//! operation; the C++20 conversions (the clamping `VECTOR2<int64_t> -> VECTOR2I` constructor of
//! the `NearestPoint` return) keep their defined results.
use crate::line::{Line, LineEcoord};
use crate::math_util;
use crate::seg::{OptVector2I, Seg, SegError, SegResult};
use crate::vector::{Vector2, Vector2I, Vector2L};

/// This unit.
pub const UNIT: &str = "libs.kimath.src.geometry.line.application.ui.p001";
/// Owner of `geometry/line.h` (the `LINE` type and its inline members).
pub const LINE_HEADER_UNIT: &str = "libs.kimath.include.geometry.application.pure.p001";

fn checked<T>(value: Option<T>) -> SegResult<T> {
    value.ok_or(SegError::Undefined)
}

impl Line {
    /// `LINE::Intersect( const SEG& aSeg )`: the two lines' intersection, kept only when it lies
    /// on `seg` (`SEG::Contains` with its default threshold 3).
    pub fn intersect_seg(&self, seg: &Seg) -> SegResult<OptVector2I> {
        let line_seg = self.get_contained_seg();
        // intersect as two lines
        let intersection = seg.intersect(line_seg, false, true)?;

        if let Some(point) = intersection {
            // Not parallel.
            // That was two lines, but we need to check if the intersection is on
            // the requested segment
            if seg.contains_point(point, 3)? {
                return Ok(intersection);
            }
        }
        Ok(None)
    }

    /// `LINE::Intersect( const LINE& aOther )`: `aOther.m_seg.Intersect( m_seg, false, true )`.
    pub fn intersect_line(&self, other: &Line) -> SegResult<OptVector2I> {
        let (line_seg, other_seg) = (self.get_contained_seg(), other.get_contained_seg());
        // Defer to the SEG implementation
        other_seg.intersect(line_seg, false, true)
    }

    /// `LINE::Distance( const VECTOR2I& aPoint )`: `m_seg.LineDistance( aPoint )` (unsigned).
    pub fn distance(&self, point: Vector2I) -> SegResult<i32> {
        let line_seg = self.get_contained_seg();
        // Just defer to the SEG implementation
        line_seg.line_distance(point, false)
    }

    /// `LINE::NearestPoint( const VECTOR2I& aPoint )`: the projection of `point` on the line,
    /// without `SEG::NearestPoint`'s clamp to the segment.
    pub fn nearest_point(&self, point: Vector2I) -> SegResult<Vector2I> {
        let line_seg = self.get_contained_seg();
        // Same as the SEG implementation, but without the early return
        // if the point isn't on the segment.

        // `VECTOR2L d( m_seg.B.x - m_seg.A.x, m_seg.B.y - m_seg.A.y )`: the differences are `int`.
        let (a, b) = (line_seg.a, line_seg.b);
        let d: Vector2L = Vector2::new(
            i64::from(checked(b.x.checked_sub(a.x))?),
            i64::from(checked(b.y.checked_sub(a.y))?),
        );
        // `ecoord l_squared( d.x * d.x + d.y * d.y )` in int64_t.
        let l_squared = checked(
            d.x.checked_mul(d.x)
                .and_then(|xx| d.y.checked_mul(d.y).and_then(|yy| xx.checked_add(yy))),
        )?;

        if l_squared == 0 {
            return Ok(a);
        }

        // `d.Dot( aPoint - m_seg.A )`: an `int` difference, widened exactly to `VECTOR2L`.
        let pa = point.try_sub(a)?;
        let t = d.dot(Vector2::new(i64::from(pa.x), i64::from(pa.y)))?;

        let xp = math_util::rescale_i64_int128(t, d.x, l_squared)?;
        let yp = math_util::rescale_i64_int128(t, d.y, l_squared)?;

        // `VECTOR2<ecoord>( m_seg.A.x + xp, m_seg.A.y + yp )`, converted to the `VECTOR2I` result
        // by the integral converting constructor, which clamps each component to the `int` range.
        let x = checked(i64::from(a.x).checked_add(xp))?;
        let y = checked(i64::from(a.y).checked_add(yp))?;
        let clamp = |v: LineEcoord| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        Ok(Vector2::new(clamp(x), clamp(y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(ax: i32, ay: i32, bx: i32, by: i32) -> Seg {
        Seg::from_coords(ax, ay, bx, by)
    }

    fn line(ax: i32, ay: i32, bx: i32, by: i32) -> Line {
        Line::from_seg(seg(ax, ay, bx, by))
    }

    #[test]
    fn nearest_point_projects_beyond_the_segment() {
        let l = line(0, 0, 10, 0);
        assert_eq!(
            l.nearest_point(Vector2::new(25, 7)),
            Ok(Vector2::new(25, 0))
        );
        assert_eq!(
            l.nearest_point(Vector2::new(-3, -7)),
            Ok(Vector2::new(-3, 0))
        );
        // A point line keeps A.
        assert_eq!(
            line(4, 5, 4, 5).nearest_point(Vector2::new(9, 9)),
            Ok(Vector2::new(4, 5))
        );
    }

    #[test]
    fn nearest_point_refuses_int_overflow_and_clamps_the_result() {
        // B.x - A.x is an int difference.
        assert_eq!(
            line(0, 0, i32::MAX, 0).nearest_point(Vector2::new(5, 9)),
            Ok(Vector2::new(5, 0))
        );
        assert_eq!(
            line(-1, 0, i32::MAX, 0).nearest_point(Vector2::new(0, 0)),
            Err(SegError::Undefined)
        );
        // So is aPoint - A.
        assert_eq!(
            line(i32::MAX, 0, -1, 0).nearest_point(Vector2::new(i32::MIN, 0)),
            Err(SegError::Undefined)
        );
        // The diagonal through the origin and (1, -1): (MAX, MAX) projects to (0, 0).
        assert_eq!(
            line(0, 0, 1, -1).nearest_point(Vector2::new(i32::MAX, i32::MAX)),
            Ok(Vector2::new(0, 0))
        );
        // A line near the corner whose projection of the origin lies beyond INT_MAX: the
        // converting constructor clamps x.
        let corner = line(i32::MAX - 5, i32::MIN + 12, i32::MAX, i32::MIN + 24);
        assert_eq!(
            corner.nearest_point(Vector2::new(0, -1)).map(|p| p.x),
            Ok(i32::MAX)
        );
    }

    #[test]
    fn intersections_and_distance_defer_to_seg() {
        let l = line(0, 0, 10, 10);
        assert_eq!(
            l.intersect_seg(&seg(20, 0, 0, 20)),
            Ok(Some(Vector2::new(10, 10)))
        );
        // The lines cross at (10, 10), outside the segment.
        assert_eq!(l.intersect_seg(&seg(20, 0, 15, 5)), Ok(None));
        assert_eq!(
            l.intersect_line(&line(20, 0, 15, 5)),
            Ok(Some(Vector2::new(10, 10)))
        );
        assert_eq!(l.intersect_line(&line(1, 0, 11, 10)), Ok(None));
        assert_eq!(line(0, 0, 10, 0).distance(Vector2::new(50, -7)), Ok(7));
    }
}
