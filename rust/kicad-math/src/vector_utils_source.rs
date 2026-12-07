// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad geometry/vector_utils.cpp; copyright The KiCad Developers.
//! All source-owned vector utilities at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//! Integral expressions retain their source widths and truncation order. The private
//! rounding templates have only the source's `int` instantiations here.
use crate::geometry_pure_headers_p002::point_is_in_direction;
use crate::seg::{Seg, SegError, SegResult};
use crate::vector::{Vector2, Vector2I};

pub const UNIT: &str = "libs.kimath.src.geometry.vector_utils.application.pure.p001";

pub fn seg_is_in_direction(seg: &Seg, direction: Vector2I) -> SegResult<bool> {
    Ok(point_is_in_direction(seg.b, direction, seg.a)?)
}

pub fn point_projects_onto_segment(point: Vector2I, seg: &Seg) -> SegResult<bool> {
    let projected = seg.nearest_point_point(point)?;
    Ok(projected != seg.a && projected != seg.b)
}

pub fn get_length_ratio_from_start(point: Vector2I, seg: &Seg) -> SegResult<f64> {
    let length = f64::from(seg.length()?);
    let projected_length = f64::from(point.try_sub(seg.a)?.euclidean_norm()?);
    // Both norms are nonnegative finite integers. The only NaN is 0/0; explicitly
    // retain the x86 SSE2 indefinite bits in portable wasm as well as native builds.
    Ok(if length == 0.0 && projected_length == 0.0 {
        f64::from_bits(0xfff8_0000_0000_0000)
    } else {
        projected_length / length
    })
}

pub fn get_projected_point_length_ratio(point: Vector2I, seg: &Seg) -> SegResult<f64> {
    let projected = seg.nearest_point_point(point)?;
    if projected == seg.a {
        return Ok(0.0);
    }
    if projected == seg.b {
        return Ok(1.0);
    }
    get_length_ratio_from_start(projected, seg)
}

/// Return the actual endpoint reference, preserving A's identity on ties and
/// coincident endpoints. Distance widens before subtraction, unlike the ratio.
pub fn get_nearest_endpoint(seg: &Seg, point: Vector2I) -> SegResult<&Vector2I> {
    let point = Vector2::new(i64::from(point.x), i64::from(point.y));
    let start = seg.a.distance(point)?;
    let end = seg.b.distance(point)?;
    Ok(if start <= end { &seg.a } else { &seg.b })
}

fn checked(value: Option<i32>) -> SegResult<i32> {
    value.ok_or(SegError::Undefined)
}
fn round_nearest(x: i32, g: i32) -> SegResult<i32> {
    let half = if x < 0 {
        checked(g.checked_neg())? / 2
    } else {
        g / 2
    };
    let sum = checked(x.checked_add(half))?;
    checked(checked(sum.checked_div(g))?.checked_mul(g))
}
fn round_down(x: i32, g: i32) -> SegResult<i32> {
    let value = if x < 0 {
        checked(checked(x.checked_sub(g))?.checked_add(1))?
    } else {
        x
    };
    checked(checked(value.checked_div(g))?.checked_mul(g))
}
fn round_up(x: i32, g: i32) -> SegResult<i32> {
    let value = if x < 0 {
        x
    } else {
        checked(checked(x.checked_add(g))?.checked_sub(1))?
    };
    checked(checked(value.checked_div(g))?.checked_mul(g))
}
pub fn round_grid(vector: Vector2I, grid: i32) -> SegResult<Vector2I> {
    Ok(Vector2::new(
        round_nearest(vector.x, grid)?,
        round_nearest(vector.y, grid)?,
    ))
}
pub fn round_nw(vector: Vector2I, grid: i32) -> SegResult<Vector2I> {
    Ok(Vector2::new(
        round_down(vector.x, grid)?,
        round_down(vector.y, grid)?,
    ))
}
pub fn round_se(vector: Vector2I, grid: i32) -> SegResult<Vector2I> {
    Ok(Vector2::new(
        round_up(vector.x, grid)?,
        round_up(vector.y, grid)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounded_integer_lengths_and_endpoint_identity() -> SegResult<()> {
        let seg = Seg::new(Vector2::new(0, 0), Vector2::new(3, 4));
        assert_eq!(get_length_ratio_from_start(Vector2::new(1, 1), &seg)?, 0.2);
        assert!(core::ptr::eq(
            get_nearest_endpoint(&seg, Vector2::new(0, 0))?,
            &seg.a
        ));
        assert!(core::ptr::eq(
            get_nearest_endpoint(&seg, Vector2::new(3, 4))?,
            &seg.b
        ));
        let zero = Seg::default();
        assert_eq!(
            get_length_ratio_from_start(zero.a, &zero)?.to_bits(),
            0xfff8_0000_0000_0000
        );
        assert_eq!(
            get_projected_point_length_ratio(zero.a, &zero)?.to_bits(),
            0
        );
        Ok(())
    }
    #[test]
    fn source_rounding_includes_negative_grids_and_reached_overflow() -> SegResult<()> {
        assert_eq!(round_grid(Vector2::new(-5, 5), 10)?, Vector2::new(-10, 10));
        assert_eq!(round_nw(Vector2::new(-5, 5), 10)?, Vector2::new(-10, 0));
        assert_eq!(round_se(Vector2::new(-5, 5), 10)?, Vector2::new(0, 10));
        assert_eq!(round_nw(Vector2::new(1, 2), i32::MIN)?, Vector2::new(0, 0));
        assert_eq!(
            round_grid(Vector2::new(-1, 0), i32::MIN),
            Err(SegError::Undefined)
        );
        assert_eq!(
            round_se(Vector2::new(i32::MAX, 0), 1),
            Err(SegError::Undefined)
        );
        Ok(())
    }
}
