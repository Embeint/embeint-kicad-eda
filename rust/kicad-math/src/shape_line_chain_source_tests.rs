// SPDX-License-Identifier: GPL-3.0-or-later
//! In-crate checks of [`crate::shape_line_chain_source`]; the exact comparison with the pinned
//! C++ is the shim's corpus.
use crate::approximation::ErrorLoc;
use crate::box2::Box2I;
use crate::shape::{Shape, ShapeError, ShapeLineChainBase, ShapeResult};
use crate::shape_arc::ShapeArc;
use crate::shape_line_chain::{ShapeLineChain, SHAPES_ARE_PT};
use crate::shape_line_chain_source::{
    edge_containing_point_base, point_inside_base, stl_sort, PointInsideTracker, UNIT,
};
use crate::shape_poly_set::{ShapePolySet, Tri, TriShape, SHAPE_POLY_SET_P001_UNIT};
use crate::vector::{Vector2, Vector2I};

fn v(x: i32, y: i32) -> Vector2I {
    Vector2::new(x, y)
}

fn chain(points: &[(i32, i32)], closed: bool) -> ShapeLineChain {
    let pts: Vec<_> = points.iter().map(|&(x, y)| v(x, y)).collect();
    let shapes = vec![SHAPES_ARE_PT; pts.len()];
    ShapeLineChain::from_members(pts, shapes, Vec::new(), closed, 0, Box2I::default())
}

fn deferred_to<T>(result: ShapeResult<T>, unit: &str) -> bool {
    matches!(result, Err(ShapeError::Unported { unit: u, .. }) if u == unit)
}

#[test]
fn shared_points_need_both_indices() {
    let pts = vec![v(0, 0), v(1, 0), v(2, 0)];
    let shapes = vec![(0, -1), (0, 1), (-1, 1)];
    let c = ShapeLineChain::from_members(pts, shapes, Vec::new(), false, 0, Box2I::default());
    assert!(!c.is_shared_pt_impl(0));
    assert!(c.is_shared_pt_impl(1));
    assert!(!c.is_shared_pt_impl(3));
    assert!(!c.is_shared_pt_impl(u64::MAX));
    assert!(c.is_pt_on_arc(2));
    assert!(!c.is_pt_on_arc(3));
}

#[test]
fn arc_segments_follow_the_next_index() -> ShapeResult<()> {
    let arc = ShapeArc::from_three_points(v(0, 0), v(5, 5), v(10, 0), 0)?;
    let pts = vec![v(0, 0), v(5, 5), v(10, 0), v(20, 0)];
    let shapes = vec![(0, -1), (0, -1), (0, -1), (-1, -1)];
    let c = ShapeLineChain::from_members(pts, shapes, vec![arc], false, 0, Box2I::default());
    assert_eq!(c.is_arc_segment(0), Ok(true));
    assert_eq!(c.is_arc_segment(1), Ok(true));
    assert_eq!(c.is_arc_segment(2), Ok(false));
    assert_eq!(c.is_arc_start(0), Ok(true));
    assert_eq!(c.is_arc_start(1), Ok(false));
    assert_eq!(c.is_arc_end(2), Ok(true));
    assert_eq!(c.is_arc_end(1), Ok(false));
    // An arc index of -1 with a second index is undefined (`m_arcs[size_t( -1 )]`).
    let c = ShapeLineChain::from_members(
        vec![v(0, 0), v(1, 0)],
        vec![(-1, 0), (-1, 0)],
        Vec::new(),
        false,
        0,
        Box2I::default(),
    );
    assert_eq!(c.is_arc_start(0), Err(ShapeError::Undefined));
    Ok(())
}

#[test]
fn area_and_format() {
    let c = chain(&[(0, 0), (10, 0), (10, 10), (0, 10)], true);
    assert_eq!(c.area(true), Ok(100.0));
    assert_eq!(c.area(false), Ok(100.0));
    assert_eq!(chain(&[(0, 0)], false).area(false), Ok(0.0));
    assert_eq!(
        chain(&[(1, -2), (3, 4)], false).format(true),
        Ok("SHAPE_LINE_CHAIN( { VECTOR2I( 1, -2), VECTOR2I( 3, 4)}, false );".to_string())
    );
}

#[test]
fn self_intersection_of_a_bow_tie() -> ShapeResult<()> {
    let c = chain(&[(0, 0), (10, 10), (10, 0), (0, 10)], false);
    let is = c.self_intersecting()?;
    assert_eq!(
        is.map(|is| (is.index_our, is.index_their, is.p)),
        Some((0, 2, v(5, 5)))
    );
    let open = chain(&[(0, 0), (10, 0), (10, 10)], false);
    assert!(open.self_intersecting()?.is_none());
    Ok(())
}

#[test]
fn simplify_removes_collinear_points() -> ShapeResult<()> {
    let mut c = chain(&[(0, 0), (5, 0), (10, 0), (10, 10)], false);
    c.simplify(0)?;
    assert_eq!(c.cpoints(), &[v(0, 0), v(10, 0), v(10, 10)]);
    let mut c = chain(&[(0, 0), (5, 0), (5, 0), (10, 0), (10, 10)], false);
    c.simplify2(true)?;
    assert_eq!(c.cpoints(), &[v(0, 0), v(10, 0), v(10, 10)]);
    Ok(())
}

#[test]
fn deferrals_name_their_owners() {
    // The shape_line_chain.cpp p001 callees (Segment, Remove) are ported.
    let c = chain(&[(0, 0), (10, 0)], false);
    assert_eq!(c.check_clearance(v(1, 1), 3), Ok(true));
    let mut parsed = chain(&[], false);
    assert!(deferred_to(parsed.parse("0 0 0"), UNIT));
    let mut three = chain(&[(0, 0), (0, 0), (1, 1)], false);
    assert_eq!(three.remove_duplicate_points(), Ok(()));
    assert_eq!(three.cpoints(), &[v(0, 0), v(1, 1)]);
    assert_eq!(
        chain(&[(3, 4)], false).check_clearance(v(0, 0), 5),
        Ok(true)
    );
}

/// `TransformToPolygon` through a `SHAPE_LINE_CHAIN_BASE`, as C++ virtual dispatch calls it.
fn transform_generic<S: ShapeLineChainBase + ?Sized>(
    shape: &S,
    buffer: &mut ShapePolySet,
) -> ShapeResult<()> {
    shape.transform_to_polygon(buffer, 1, ErrorLoc::ErrorOutside)
}

#[test]
fn transform_to_polygon_dispatches_to_the_chain_override() {
    let square = chain(&[(0, 0), (10, 0), (10, 10), (0, 10)], true);
    for c in [ShapeLineChain::new(), square] {
        let mut buffer = ShapePolySet::new();
        // The concrete body, the trait method, a generic caller and a trait object all reach
        // SHAPE_LINE_CHAIN::TransformToPolygon, which defers at AddOutline without a mutation.
        assert!(deferred_to(
            c.transform_to_polygon_impl(&mut buffer, 1, ErrorLoc::ErrorOutside),
            SHAPE_POLY_SET_P001_UNIT
        ));
        assert!(deferred_to(
            Shape::transform_to_polygon(&c, &mut buffer, 5, ErrorLoc::ErrorInside),
            SHAPE_POLY_SET_P001_UNIT
        ));
        assert!(deferred_to(
            transform_generic(&c, &mut buffer),
            SHAPE_POLY_SET_P001_UNIT
        ));
        let base: &dyn ShapeLineChainBase = &c;
        assert_eq!(
            transform_generic(base, &mut buffer),
            c.transform_to_polygon_impl(&mut buffer, 1, ErrorLoc::ErrorOutside)
        );
        let shape: &dyn Shape = &c;
        assert_eq!(
            shape.transform_to_polygon(&mut buffer, 1, ErrorLoc::ErrorOutside),
            c.transform_to_polygon_impl(&mut buffer, 1, ErrorLoc::ErrorOutside)
        );
        assert_eq!(buffer.outline_count(), 0);
    }
}

#[test]
fn transform_to_polygon_of_a_tri_is_the_empty_base_body() -> ShapeResult<()> {
    // TRI does not override TransformToPolygon: the base's empty body runs.
    let tri = TriShape {
        tri: Tri { a: 0, b: 1, c: 2 },
        points: [Some(v(0, 0)), Some(v(1, 0)), Some(v(0, 1))],
    };
    let mut buffer = ShapePolySet::new();
    transform_generic(&tri, &mut buffer)?;
    let base: &dyn ShapeLineChainBase = &tri;
    transform_generic(base, &mut buffer)?;
    let shape: &dyn Shape = &tri;
    shape.transform_to_polygon(&mut buffer, i32::MIN, ErrorLoc::ErrorInside)?;
    assert_eq!(buffer.outline_count(), 0);
    Ok(())
}

#[test]
fn base_point_inside_on_a_square() {
    let c = chain(&[(0, 0), (10, 0), (10, 10), (0, 10)], true);
    assert_eq!(point_inside_base(&c, v(5, 5), 0, false), Ok(true));
    assert_eq!(point_inside_base(&c, v(15, 5), 0, false), Ok(false));
    // PointOnEdge reaches Segment (shape_line_chain.cpp p001, ported).
    assert_eq!(point_inside_base(&c, v(15, 5), 2, false), Ok(false));
    assert_eq!(point_inside_base(&c, v(12, 5), 2, false), Ok(true));
    assert_eq!(
        edge_containing_point_base(&chain(&[(3, 4)], false), v(0, 0), 4),
        Ok(0)
    );
}

#[test]
fn tracker_counts_crossings() -> ShapeResult<()> {
    let c = chain(&[(0, 0), (10, 0), (10, 10), (0, 10)], true);
    let mut t = PointInsideTracker::new(v(5, 5));
    t.add_polyline(&c)?;
    assert_eq!(t.is_inside(), Ok(true));
    let mut t = PointInsideTracker::new(v(50, 5));
    t.add_polyline(&c)?;
    assert_eq!(t.is_inside(), Ok(false));
    Ok(())
}

#[test]
fn clone_copies_every_member() -> ShapeResult<()> {
    let c = chain(&[(1, 2), (3, 4)], true);
    let copy = c.clone_shape()?;
    let copy = copy
        .as_ref()
        .and_then(|s| s.as_any().downcast_ref::<ShapeLineChain>());
    assert_eq!(
        copy.map(|s| s.cpoints().to_vec()),
        Some(c.cpoints().to_vec())
    );
    assert_eq!(copy.map(|s| s.is_closed()), Some(true));
    Ok(())
}

#[test]
fn stl_sort_sorts_distinct_keys() {
    let mut keys: Vec<i32> = (0..100).map(|i| (i * 37) % 101).collect();
    stl_sort(&mut keys, |a, b| a < b);
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(keys, sorted);
    // Below the depth limit the heap sort runs: an adversarial constant comparator order.
    let mut equal = vec![7; 40];
    stl_sort(&mut equal, |a, b| a < b);
    assert_eq!(equal, vec![7; 40]);
}
