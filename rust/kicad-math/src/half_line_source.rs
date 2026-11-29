// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/half_line.cpp.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The out-of-line `HALF_LINE` members and `VectorsInSameQuadrant`
//! (libs/kimath/src/geometry/half_line.cpp) at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `libs.kimath.src.geometry.half_line.application.ui.p001` owns all five definitions of
//! half_line.cpp: the free function `VectorsInSameQuadrant` ([`vectors_in_same_quadrant`]) and,
//! attached here to the header unit's [`HalfLine`] as its C++ members, `Contains`
//! ([`HalfLine::contains`]), `Intersect( const SEG& )` ([`HalfLine::intersect_seg`]),
//! `Intersect( const HALF_LINE& )` ([`HalfLine::intersect_half_line`]) and `NearestPoint`
//! ([`HalfLine::nearest_point`]). The overloads take the suffixes of the accepted `SEG` and
//! `LINE` ports.
//!
//! The `HALF_LINE` type, its constructors, `GetStart`, `GetContainedPoint`, `operator==` and
//! `GetContainedSeg` are inline in `geometry/half_line.h`, owned by [`HALF_LINE_HEADER_UNIT`]
//! ([`crate::half_line`]). Each body reads the ray's one member, `SEG m_seg`, through
//! [`HalfLine::get_contained_seg`] (the C++ reads `m_seg` directly in every body except
//! `Intersect( const SEG& )`, which copies `GetContainedSeg()`; both are the same segment), and
//! `aOther.m_seg` for the other ray. `ClipHalfLineToBox` is not part of this unit: the global
//! declaration in half_line.h has no definition in the pinned tree, and the defined
//! `KIGEOM::ClipHalfLineToBox` is shape_utils.cpp's.
//!
//! `SEG::Intersect`, `SEG::Contains` and `SEG::LineDistance` are the accepted seg.cpp port
//! ([`crate::seg`]); `rescale<int64_t>` is the accepted util.cpp port. Signed `int` and `int64_t`
//! overflow is undefined in the C++ and is refused with [`SegError::Undefined`] at the first such
//! operation in the pinned evaluation order (the two `VECTOR2I` differences passed to
//! `VectorsInSameQuadrant` are both evaluated before the call, so either overflowing refuses the
//! call; the second test of `Intersect( const HALF_LINE& )` is evaluated only when the first
//! passes). The clamping `VECTOR2<int64_t> -> VECTOR2I` constructor of the `NearestPoint` return
//! keeps its defined result.
use crate::half_line::HalfLine;
use crate::math_util;
use crate::seg::{Ecoord, OptVector2I, Seg, SegError, SegResult};
use crate::vector::{Vector2, Vector2I, Vector2L};

/// This unit.
pub const UNIT: &str = "libs.kimath.src.geometry.half_line.application.ui.p001";
/// Owner of `geometry/half_line.h` (the `HALF_LINE` type and its inline members).
pub const HALF_LINE_HEADER_UNIT: &str = "libs.kimath.include.geometry.application.pure.p001";

fn checked<T>(value: Option<T>) -> SegResult<T> {
    value.ok_or(SegError::Undefined)
}

/// `VectorsInSameQuadrant( const VECTOR2I& aA, const VECTOR2I& aB )`: whether the x and y
/// components of the two vectors have the same signs, zero counting as non-negative.
pub fn vectors_in_same_quadrant(a: Vector2I, b: Vector2I) -> bool {
    // The sign of the x and y components of the vectors must be the same
    ((a.x >= 0) == (b.x >= 0)) && ((a.y >= 0) == (b.y >= 0))
}

/// `VectorsInSameQuadrant( m_seg.B - m_seg.A, aPoint - m_seg.A )` for the ray's segment `seg`:
/// both `VECTOR2I` differences are `int` subtractions and are evaluated before the call.
fn same_quadrant_as_ray(seg: &Seg, point: Vector2I) -> SegResult<bool> {
    let direction = seg.b.try_sub(seg.a)?;
    let offset = point.try_sub(seg.a)?;
    Ok(vectors_in_same_quadrant(direction, offset))
}

impl HalfLine {
    /// `HALF_LINE::Contains( const VECTOR2I& aPoint )`: the point lies in the ray's quadrant
    /// from its start and within a distance of 1 of its infinite line.
    pub fn contains(&self, point: Vector2I) -> SegResult<bool> {
        let m_seg = self.get_contained_seg();
        // Check that the point is on the right side of the ray from
        // the start point
        // This is quick, so we can do it first
        if !same_quadrant_as_ray(m_seg, point)? {
            return Ok(false);
        }

        // Check that the point is within a distance of 1 from the
        // infinite line of the ray
        Ok(m_seg.line_distance(point, false)? <= 1)
    }

    /// `HALF_LINE::Intersect( const SEG& aSeg )`: the crossing of the two infinite lines, kept
    /// when it lies in the ray's quadrant from its start and on `seg` (`SEG::Contains` with its
    /// default threshold 3).
    pub fn intersect_seg(&self, seg: &Seg) -> SegResult<OptVector2I> {
        // Intsersection of two infinite lines
        let ray_seg = *self.get_contained_seg();
        let intersection = seg.intersect(&ray_seg, false, true)?;

        // Reject parallel lines
        let Some(point) = intersection else {
            return Ok(None);
        };

        let m_seg = self.get_contained_seg();
        // Check that the intersection is on the right side of the
        // ray's start point (i.e. equal quadrants)
        if !same_quadrant_as_ray(m_seg, point)? {
            return Ok(None);
        }

        // Check that the intersection is not somewhere past the end
        // of the segment
        if !seg.contains_point(point, 3)? {
            return Ok(None);
        }

        Ok(intersection)
    }

    /// `HALF_LINE::Intersect( const HALF_LINE& aOther )`: `m_seg.Intersect( otherSeg, false,
    /// true )`, kept when it lies in both rays' quadrants from their starts.
    pub fn intersect_half_line(&self, other: &HalfLine) -> SegResult<OptVector2I> {
        let m_seg = self.get_contained_seg();
        // Intsersection of two infinite lines
        let other_seg = *other.get_contained_seg();
        let intersection = m_seg.intersect(&other_seg, false, true)?;

        // Reject parallel lines
        let Some(point) = intersection else {
            return Ok(None);
        };

        // Check that the intersection is on the right side of both
        // rays' start points (i.e. equal quadrants)
        // `||` short-circuits: the other ray's differences are evaluated only when this ray's
        // test passes.
        if !same_quadrant_as_ray(m_seg, point)?
            || !same_quadrant_as_ray(other.get_contained_seg(), point)?
        {
            return Ok(None);
        }

        Ok(intersection)
    }

    /// `HALF_LINE::NearestPoint( const VECTOR2I& aPoint )`: the projection of `point` on the
    /// ray's line, or the start point when the projection falls behind it (or the ray has no
    /// direction).
    pub fn nearest_point(&self, point: Vector2I) -> SegResult<Vector2I> {
        let m_seg = self.get_contained_seg();
        // Same as the SEG implementation, but without the early return
        // if the point isn't on the segment.

        // Inlined for performance reasons
        // `VECTOR2L d( m_seg.B.x - m_seg.A.x, m_seg.B.y - m_seg.A.y )`: the differences are `int`.
        let (a, b) = (m_seg.a, m_seg.b);
        let d: Vector2L = Vector2::new(
            i64::from(checked(b.x.checked_sub(a.x))?),
            i64::from(checked(b.y.checked_sub(a.y))?),
        );
        // `SEG::ecoord l_squared( d.x * d.x + d.y * d.y )` in int64_t.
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

        if t < 0 {
            return Ok(a);
        }

        let xp = math_util::rescale_i64_int128(t, d.x, l_squared)?;
        let yp = math_util::rescale_i64_int128(t, d.y, l_squared)?;

        // `VECTOR2<SEG::ecoord>( m_seg.A.x + xp, m_seg.A.y + yp )`, converted to the `VECTOR2I`
        // result by the integral converting constructor, which clamps each component to the
        // `int` range.
        let x = checked(i64::from(a.x).checked_add(xp))?;
        let y = checked(i64::from(a.y).checked_add(yp))?;
        let clamp = |v: Ecoord| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        Ok(Vector2::new(clamp(x), clamp(y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ray(ax: i32, ay: i32, bx: i32, by: i32) -> HalfLine {
        HalfLine::from_seg(Seg::from_coords(ax, ay, bx, by))
    }

    fn seg(ax: i32, ay: i32, bx: i32, by: i32) -> Seg {
        Seg::from_coords(ax, ay, bx, by)
    }

    #[test]
    fn quadrants_count_zero_as_non_negative() {
        let v = Vector2::new;
        assert!(vectors_in_same_quadrant(v(0, 0), v(5, 7)));
        assert!(vectors_in_same_quadrant(v(-1, -1), v(-9, -2)));
        assert!(!vectors_in_same_quadrant(v(-1, 0), v(0, 0)));
        assert!(!vectors_in_same_quadrant(v(1, -1), v(1, 1)));
    }

    #[test]
    fn contains_checks_the_quadrant_then_the_line() {
        let r = ray(0, 0, 10, 0);
        assert_eq!(r.contains(Vector2::new(1000, 1)), Ok(true));
        assert_eq!(r.contains(Vector2::new(1000, 2)), Ok(false));
        // Behind the start.
        assert_eq!(r.contains(Vector2::new(-5, 0)), Ok(false));
        // The start of a ray with a negative component is in another quadrant.
        assert_eq!(ray(0, 0, -10, 0).contains(Vector2::new(0, 0)), Ok(false));
        assert_eq!(r.contains(Vector2::new(0, 0)), Ok(true));
        // B - A overflows int.
        assert_eq!(
            ray(-1, 0, i32::MAX, 0).contains(Vector2::new(0, 0)),
            Err(SegError::Undefined)
        );
    }

    #[test]
    fn intersections_keep_the_ray_side() {
        let r = ray(0, 0, 10, 10);
        assert_eq!(
            r.intersect_seg(&seg(20, 0, 0, 20)),
            Ok(Some(Vector2::new(10, 10)))
        );
        // The lines cross at (-10, -10), behind the start.
        assert_eq!(r.intersect_seg(&seg(-20, 0, 0, -20)), Ok(None));
        // In front of the start, but off the segment.
        assert_eq!(r.intersect_seg(&seg(40, 0, 35, 5)), Ok(None));
        assert_eq!(
            r.intersect_half_line(&ray(20, 0, 0, 20)),
            Ok(Some(Vector2::new(10, 10)))
        );
        // Behind the other ray's start.
        assert_eq!(r.intersect_half_line(&ray(20, 0, 30, -10)), Ok(None));
        assert_eq!(r.intersect_half_line(&ray(1, 0, 11, 10)), Ok(None));
    }

    #[test]
    fn nearest_point_clamps_to_the_start() {
        let r = ray(0, 0, 10, 0);
        assert_eq!(
            r.nearest_point(Vector2::new(25, 7)),
            Ok(Vector2::new(25, 0))
        );
        assert_eq!(
            r.nearest_point(Vector2::new(-3, -7)),
            Ok(Vector2::new(0, 0))
        );
        assert_eq!(
            ray(4, 5, 4, 5).nearest_point(Vector2::new(9, 9)),
            Ok(Vector2::new(4, 5))
        );
        assert_eq!(
            ray(-1, 0, i32::MAX, 0).nearest_point(Vector2::new(0, 0)),
            Err(SegError::Undefined)
        );
    }
}
