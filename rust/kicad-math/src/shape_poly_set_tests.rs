// SPDX-License-Identifier: GPL-3.0-or-later
//! In-crate checks of the shape_poly_set.h and shape_poly_tri_index.h port; the oracle corpus
//! (port/cases/libs.kimath.include.geometry.application.ui.p005.jsonl) is the parity evidence.
use crate::box2::Box2I;
use crate::shape_circle::ShapeCircle;
use crate::shape_line_chain::ShapeLineChain;
use crate::shape_poly_set::{
    PolySetError, ShapePolySet, Tri, TriRef, TriangulatedPolygon, VertexIndex, WxCheck,
    SHAPE_POLY_SET_P001_UNIT, SHAPE_POLY_SET_P002_UNIT, UNIT, WX_CHECK_GET_POINT, WX_ON_ASSERT,
};
use crate::shape_poly_tri_index::{
    any_triangle_hit_point, any_triangle_hit_shape, visit_triangle_candidates, TriangulationIndex,
};
use crate::vector::{Vector2, Vector2I};

fn pt(x: i32, y: i32) -> Vector2I {
    Vector2::new(x, y)
}

fn chain(points: &[(i32, i32)]) -> ShapeLineChain {
    let mut c = ShapeLineChain::new();
    for &(x, y) in points {
        c.append(pt(x, y), false).ok();
    }
    c
}

/// One square outline with a triangular hole, and a second outline.
fn sample() -> ShapePolySet {
    let mut set = ShapePolySet::new();
    set.harness_polys_mut().push(vec![
        chain(&[(0, 0), (10, 0), (10, 10), (0, 10)]),
        chain(&[(2, 2), (4, 2), (2, 4)]),
    ]);
    set.harness_polys_mut()
        .push(vec![chain(&[(20, 0), (30, 0)])]);
    set
}

#[test]
fn accessors_follow_the_header() {
    let set = sample();
    assert_eq!(set.outline_count(), 2);
    assert_eq!(set.hole_count(0), 1);
    assert_eq!(set.hole_count(1), 0);
    assert_eq!(set.hole_count(2), 0);
    assert_eq!(set.hole_count(-1), 0);
    assert_eq!(set.chole(0, 0).map(ShapeLineChain::point_count), Ok(3));
    assert_eq!(set.chole(0, 1).err(), Some(PolySetError::Undefined));
    assert_eq!(set.chole(0, i32::MAX).err(), Some(PolySetError::Undefined));
    assert_eq!(set.outline(-1).err(), Some(PolySetError::Undefined));
    assert!(set.is_solid() && !set.is_empty());
    assert_eq!(
        VertexIndex::default(),
        VertexIndex {
            polygon: -1,
            contour: -1,
            vertex: -1
        }
    );
}

#[test]
fn the_vertex_iterator_visits_holes_only_when_asked() {
    let set = sample();
    let walk = |holes: bool| -> Result<Vec<Vector2I>, PolySetError> {
        let mut it = if holes {
            set.iterate_with_holes()?
        } else {
            set.iterate_all()?
        };
        let mut seen = Vec::new();
        while it.to_bool()? {
            seen.push(it.get()?);
            it.advance()?;
        }
        Ok(seen)
    };
    assert_eq!(walk(false).map(|v| v.len()), Ok(6));
    assert_eq!(walk(true).map(|v| v.len()), Ok(9));
    // Past the end, the next CPolygon is outside the set.
    let mut it = set.iterate_outline(1).ok();
    if let Some(it) = it.as_mut() {
        assert_eq!(it.advance(), Ok(()));
        assert_eq!(it.advance(), Ok(()));
        assert_eq!(
            it.get_index(),
            VertexIndex {
                polygon: 2,
                contour: 0,
                vertex: 0
            }
        );
        assert_eq!(it.to_bool(), Ok(false));
        assert_eq!(it.get().err(), Some(PolySetError::Undefined));
    }
}

#[test]
fn operator_bool_needs_no_set_before_the_last_polygon() {
    let set = sample();
    let state = set.iterate(0, 1, false).map(|it| it.detach());
    // Before the last polygon, operator bool reads only the indices: any set gives true.
    assert_eq!(state.as_ref().map(|s| s.before_last_polygon()), Ok(true));
    let empty = ShapePolySet::new();
    assert_eq!(state.map(|s| s.attach(&empty).to_bool()), Ok(Ok(true)));
    let at_last = set.iterate(1, 1, false).map(|it| it.detach());
    assert_eq!(at_last.map(|s| s.before_last_polygon()), Ok(false));
}

#[test]
fn segment_iterators_compare_their_set_by_identity() {
    let set = sample();
    let other = sample();
    let a = set.iterate_segments_all().ok();
    let mut b = set.iterate_segments_all().ok();
    if let (Some(a), Some(b)) = (a, b.as_mut()) {
        assert_eq!(b.advance(), Ok(()));
        assert_eq!(a.is_adjacent(*b), Ok(true));
        assert_eq!(a.is_adjacent(a), Ok(false));
        let c = other.iterate_segments_all().ok();
        assert_eq!(c.map(|c| a.is_adjacent(c)), Some(Ok(false)));
        // Segment is shape_line_chain.cpp's (p001, ported).
        assert_eq!(
            a.get().map(|s| (s.a, s.b, s.index())),
            Ok((pt(0, 0), pt(10, 0), 0))
        );
    }
}

#[test]
fn triangles_read_their_parent_and_assert_outside_their_points() {
    let mut poly = TriangulatedPolygon::new(4);
    poly.set_vertices(&[pt(0, 0), pt(4, 0), pt(0, 3)]);
    poly.set_triangles(&[Tri::new(0, 1, 2)]);
    let tri = poly.tri(0);
    assert_eq!(tri.map(|t| t.area()), Some(Ok(6.0)));
    let mut calls: Vec<WxCheck> = Vec::new();
    let mut host = |c: &WxCheck| {
        calls.push(*c);
        Ok(())
    };
    assert_eq!(
        tri.map(|t| t.get_point_with(3, &mut host)),
        Some(Ok(pt(0, 0)))
    );
    assert_eq!(calls, vec![WX_CHECK_GET_POINT]);
    // The production host defers.
    assert_eq!(
        tri.map(|t| t.get_point(-1)),
        Some(Err(PolySetError::Unported {
            upstream: WX_ON_ASSERT,
            unit: UNIT
        }))
    );
    // A null parent is dereferenced only for an index in [0, 2].
    let free = TriRef::new(Tri::default(), None);
    assert_eq!(free.get_point(0), Err(PolySetError::Undefined));
    assert_eq!(free.get_point_count(), 3);
    let overflow = {
        let mut p = TriangulatedPolygon::new(0);
        p.set_vertices(&[pt(i32::MIN, 0), pt(i32::MAX, 0), pt(0, 0)]);
        p.set_triangles(&[Tri::new(0, 1, 2)]);
        p.tri(0).map(|t| t.area())
    };
    assert_eq!(overflow, Some(Err(PolySetError::Undefined)));
}

#[test]
fn the_move_assignment_empties_its_source() {
    let mut a = TriangulatedPolygon::new(1);
    let mut b = TriangulatedPolygon::new(2);
    b.add_vertex(pt(1, 1));
    b.set_triangles(&[Tri::new(0, 0, 0)]);
    a.move_assign_from(&mut b);
    assert_eq!(
        (
            a.get_source_outline_index(),
            a.get_vertex_count(),
            a.get_triangle_count()
        ),
        (2, 1, 1)
    );
    assert_eq!(
        (
            b.get_source_outline_index(),
            b.get_vertex_count(),
            b.get_triangle_count()
        ),
        (2, 0, 0)
    );
    assert_eq!(a.move_by(pt(i32::MAX, 0)), Err(PolySetError::Undefined));
}

#[test]
fn the_index_and_visitors() {
    let empty = TriangulationIndex::new(&[]);
    assert!(empty.as_ref().is_ok_and(TriangulationIndex::is_empty));
    let mut poly = TriangulatedPolygon::new(0);
    poly.set_vertices(&[pt(0, 0), pt(4, 0), pt(0, 3)]);
    poly.set_triangles(&[Tri::new(0, 1, 2), Tri::new(2, 1, 0)]);
    let polys = [poly];
    // TRI::BBox is shape_poly_set.cpp's.
    assert!(matches!(
        TriangulationIndex::new(&polys),
        Err(PolySetError::Unported {
            unit: SHAPE_POLY_SET_P002_UNIT,
            ..
        })
    ));
    let bbox = Box2I::new(pt(0, 0), Vector2::new(1, 1));
    let mut seen = Vec::new();
    let completed = bbox.map(|b| {
        visit_triangle_candidates(None, &polys, &b, |t| {
            seen.push(t.position);
            Ok(seen.is_empty())
        })
    });
    assert_eq!(completed, Ok(Ok(false)));
    assert_eq!(seen, vec![Some(0)]);
    // No triangle: no candidate and no collision.
    let circle = ShapeCircle::with_center_radius(pt(0, 0), 5);
    assert_eq!(
        any_triangle_hit_shape(None, &[], &circle, 3, None, None),
        Ok(false)
    );
    assert_eq!(any_triangle_hit_point(None, &[], pt(1, 1)), Ok(false));
    // SHAPE_LINE_CHAIN_BASE::Collide (shape_line_chain.cpp p001) is ported.
    assert_eq!(any_triangle_hit_point(None, &polys, pt(1, 1)), Ok(true));
    assert_eq!(any_triangle_hit_point(None, &polys, pt(4, 3)), Ok(false));
}

#[test]
fn forwarders_check_their_arithmetic_before_deferring() {
    let mut set = sample();
    assert_eq!(set.unit_set(i32::MAX).err(), Some(PolySetError::Undefined));
    assert!(matches!(
        set.unit_set(0),
        Err(PolySetError::Unported {
            unit: SHAPE_POLY_SET_P001_UNIT,
            ..
        })
    ));
    let strategy = crate::corner_strategy::CornerStrategy::RoundAllCorners;
    assert_eq!(
        set.deflate(i32::MIN, strategy, 5),
        Err(PolySetError::Undefined)
    );
    assert!(matches!(
        set.deflate(5, strategy, 5),
        Err(PolySetError::Unported { .. })
    ));
    assert!(matches!(
        set.iterate_from_vertex_with_holes(0),
        Err(PolySetError::Unported { .. })
    ));
}
