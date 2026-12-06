// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/convex_hull.cpp.
// Copyright (C) 2016 Jean-Pierre Charras, jp.charras at wanadoo.fr
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Andrew's monotone chain, at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! All five definitions belong to `libs.kimath.src.geometry.convex_hull.application.ui.p001`.
//! Fewer than two input points leave the caller's result unchanged. Polygon overloads collect
//! only outlines (not holes), then transform every result point, including retained old output.
//! Coordinate differences are checked as `int` before widening, exactly as the source casts do.
use crate::eda_angle::{EdaAngle, ANGLE_0};
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::shape::{ShapeError, ShapeResult};
use crate::shape_poly_set::{PolySetError, ShapePolySet};
use crate::trigo::TrigoError;
use crate::trigo_header::rotate_point_with;
use crate::{Vector2, Vector2I};

pub const UNIT: &str = "libs.kimath.src.geometry.convex_hull.application.ui.p001";

/// The private `compare_point` predicate, including the y tie-break.
fn compare_point(a: &Vector2I, b: &Vector2I) -> core::cmp::Ordering {
    a.x.cmp(&b.x).then(a.y.cmp(&b.y))
}

/// The cast surrounds each *32-bit subtraction*, not its operands.
fn cross_product(o: Vector2I, a: Vector2I, b: Vector2I) -> ShapeResult<i64> {
    let difference = |a: i32, b: i32| a.checked_sub(b).map(i64::from).ok_or(ShapeError::Undefined);
    let ax = difference(a.x, o.x)?;
    let by = difference(b.y, o.y)?;
    let ay = difference(a.y, o.y)?;
    let bx = difference(b.x, o.x)?;
    (ax * by).checked_sub(ay * bx).ok_or(ShapeError::Undefined)
}

fn point(points: &[Vector2I], index: usize) -> ShapeResult<Vector2I> {
    points.get(index).copied().ok_or(ShapeError::Undefined)
}

fn write(points: &mut [Vector2I], index: usize, value: Vector2I) -> ShapeResult<()> {
    *points.get_mut(index).ok_or(ShapeError::Undefined)? = value;
    Ok(())
}

/// `BuildConvexHull( std::vector<VECTOR2I>&, const std::vector<VECTOR2I>& )`.
/// The result is in reference order; duplicate and collinear interior points are removed.
pub fn build_convex_hull(result: &mut Vec<Vector2I>, input: &[Vector2I]) -> ShapeResult<()> {
    let mut poly = Vec::new();
    poly.try_reserve_exact(input.len())
        .map_err(|_| ShapeError::Allocation)?;
    poly.extend_from_slice(input);
    copied_hull(result, poly)
}

/// `BuildConvexHull( result, result )`: copy the aliased input before mutating output.
pub fn build_convex_hull_in_place(result: &mut Vec<Vector2I>) -> ShapeResult<()> {
    let mut poly = Vec::new();
    poly.try_reserve_exact(result.len())
        .map_err(|_| ShapeError::Allocation)?;
    poly.extend_from_slice(result);
    copied_hull(result, poly)
}

fn copied_hull(result: &mut Vec<Vector2I>, mut poly: Vec<Vector2I>) -> ShapeResult<()> {
    // The reference narrows size_t to int before testing it (Linux conversion modulo 2^32).
    let count = poly.len() as i32;
    if count < 2 {
        return Ok(());
    }
    poly.sort_unstable_by(compare_point);
    let capacity = count.checked_mul(2).ok_or(ShapeError::Undefined)? as usize;
    result
        .try_reserve_exact(capacity.saturating_sub(result.len()))
        .map_err(|_| ShapeError::Allocation)?;
    result.resize(capacity, Vector2::new(0, 0));
    let mut k = 0;
    for p in poly.iter().take(count as usize).copied() {
        while k >= 2 && cross_product(point(result, k - 2)?, point(result, k - 1)?, p)? <= 0 {
            k -= 1;
        }
        write(result, k, p)?;
        k += 1;
    }
    let t = k + 1;
    for p in poly.iter().take(count as usize - 1).rev().copied() {
        while k >= t && cross_product(point(result, k - 2)?, point(result, k - 1)?, p)? <= 0 {
            k -= 1;
        }
        write(result, k, p)?;
        k += 1;
    }
    // The source removes just one repeated closing point, including all-identical inputs.
    if k > 1 && point(result, 0)? == point(result, k - 1)? {
        k -= 1;
    }
    result.truncate(k);
    Ok(())
}

/// The polygon overload's omitted transform is `(VECTOR2I(0,0), ANGLE_0)`.
pub fn build_convex_hull_polygons(
    result: &mut Vec<Vector2I>,
    polygons: &ShapePolySet,
) -> ShapeResult<()> {
    build_convex_hull_transformed(result, polygons, Vector2::new(0, 0), ANGLE_0)
}

/// The polygon/position/rotation overload, with the production wx logging boundary.
pub fn build_convex_hull_transformed(
    result: &mut Vec<Vector2I>,
    polygons: &ShapePolySet,
    position: Vector2I,
    rotation: EdaAngle,
) -> ShapeResult<()> {
    build_convex_hull_transformed_with(result, polygons, position, rotation, &PINNED_LOG)
}

/// Same owned body, with an explicit logging host for diagnostic continuation comparisons.
pub fn build_convex_hull_transformed_with(
    result: &mut Vec<Vector2I>,
    polygons: &ShapePolySet,
    position: Vector2I,
    rotation: EdaAngle,
    log: &dyn KimathLog,
) -> ShapeResult<()> {
    let mut buf = Vec::new();
    for index in 0..polygons.outline_count() {
        let poly = polygons.coutline(index).map_err(|e| match e {
            PolySetError::Unported { upstream, unit } => ShapeError::Unported { upstream, unit },
            PolySetError::Allocation => ShapeError::Allocation,
            _ => ShapeError::Undefined,
        })?;
        for i in 0..poly.point_count() {
            buf.try_reserve(1).map_err(|_| ShapeError::Allocation)?;
            buf.push(poly.cpoint(i)?);
        }
    }
    build_convex_hull(result, &buf)?;
    for p in result {
        rotate_point_with(p, rotation, log).map_err(|e| match e {
            TrigoError::Undefined => ShapeError::Undefined,
            TrigoError::Unported { upstream, unit } => ShapeError::Unported { upstream, unit },
        })?;
        *p = p.try_add(position)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_output_is_transformed_when_no_outline_points_exist() -> ShapeResult<()> {
        let mut output = vec![Vector2::new(5, 7), Vector2::new(-9, 3)];
        build_convex_hull(&mut output, &[Vector2::new(99, 99)])?;
        build_convex_hull_transformed(
            &mut output,
            &ShapePolySet::new(),
            Vector2::new(2, -1),
            crate::eda_angle::ANGLE_90,
        )?;
        assert_eq!(output, vec![Vector2::new(9, -6), Vector2::new(5, 8)]);
        Ok(())
    }
    #[test]
    fn identical_points_do_not_produce_an_empty_hull() -> ShapeResult<()> {
        let p = Vector2::new(i32::MIN, i32::MAX);
        let mut output = Vec::new();
        build_convex_hull(&mut output, &[p, p, p, p])?;
        assert_eq!(output, vec![p, p]);
        Ok(())
    }
    #[test]
    fn two_extreme_points_are_defined_but_reached_int_subtractions_are_not() -> ShapeResult<()> {
        let a = Vector2::new(i32::MIN, 0);
        let b = Vector2::new(i32::MAX, 1);
        let mut output = Vec::new();
        build_convex_hull(&mut output, &[b, a])?;
        assert_eq!(output, vec![a, b]);
        assert_eq!(
            build_convex_hull(&mut output, &[a, b, Vector2::new(0, 0)]),
            Err(ShapeError::Undefined)
        );
        Ok(())
    }

    #[test]
    fn a_deferred_host_preserves_the_completed_point_prefix() {
        let first = Vector2::new(1, 2);
        let overflow = Vector2::new(i32::MAX, i32::MAX);
        let last = Vector2::new(3, 4);
        let mut output = vec![first, overflow, last];
        let result = build_convex_hull_transformed(
            &mut output,
            &ShapePolySet::new(),
            Vector2::new(5, -2),
            EdaAngle::degrees(45.0),
        );
        assert_eq!(
            result,
            Err(ShapeError::Unported {
                upstream: "wxOnAssert",
                unit: "libs.kimath.src.math.util.application.ui.p001"
            })
        );
        assert_eq!(output, vec![Vector2::new(7, -1), overflow, last]);
    }
}
