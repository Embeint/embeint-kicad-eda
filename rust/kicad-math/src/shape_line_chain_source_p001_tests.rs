// SPDX-License-Identifier: GPL-3.0-or-later
use crate::box2::Box2I;
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::mirror::FlipDirection;
use crate::seg::Seg;
use crate::shape::{Shape, ShapeError, ShapeLineChainBase, ShapeResult};
use crate::shape_arc::ShapeArc;
use crate::shape_line_chain::ClipperZValue;
use crate::shape_line_chain::{Intersection, ShapeLineChain, SHAPES_ARE_PT};
use crate::shape_line_chain_source::WxAssert;
use crate::shape_line_chain_source_p001::{
    collide_point_base, get_arc_polygonization_max_error, squared_distance_base, ClipperPathError,
    ClipperPoint64, SlcHost, UNIT, WX_CHECK_INSERT_ARC, WX_CHECK_SEGMENT,
};
use crate::vector::{Vector2, Vector2I};

fn v(x: i32, y: i32) -> Vector2I {
    Vector2::new(x, y)
}

fn chain(points: &[(i32, i32)], closed: bool) -> ShapeLineChain {
    let pts: Vec<_> = points.iter().map(|&(x, y)| v(x, y)).collect();
    let shapes = vec![SHAPES_ARE_PT; pts.len()];
    ShapeLineChain::from_members(pts, shapes, vec![], closed, 0, Box2I::default())
}

/// A host that records the assertion lines and lets each body continue.
#[derive(Default)]
struct Recording {
    lines: Vec<u32>,
}

impl SlcHost for Recording {
    fn log(&self) -> &dyn KimathLog {
        &PINNED_LOG
    }

    fn on_assert(&mut self, assert: &WxAssert) -> ShapeResult<()> {
        self.lines.push(assert.line);
        Ok(())
    }
}

fn deferred_assert() -> ShapeError {
    ShapeError::Unported {
        upstream: "wxOnAssert",
        unit: UNIT,
    }
}

/// An arc chain: the arc (0, 65) .. (65, 0) through (39, 52)... on the circle of radius 65 about
/// the origin, clockwise, as three points with arc 0.
fn arc_chain() -> ShapeLineChain {
    let arc = ShapeArc::from_three_points(v(0, 65), v(52, 39), v(65, 0), 0);
    let arcs = arc.map(|a| vec![a]).unwrap_or_default();
    ShapeLineChain::from_members(
        vec![v(0, 65), v(52, 39), v(65, 0), v(100, 0)],
        vec![(0, -1), (0, -1), (0, -1), (-1, -1)],
        arcs,
        false,
        0,
        Box2I::default(),
    )
}

#[test]
fn constructors() -> ShapeResult<()> {
    let c = ShapeLineChain::from_ints(&[1, 2, 3, 4, 3, 4])?;
    assert_eq!(c.cpoints(), &[v(1, 2), v(3, 4)]);
    assert_eq!(
        ShapeLineChain::from_ints(&[1, 2, 3]).err(),
        Some(ShapeError::Undefined)
    );

    let c = ShapeLineChain::from_points(&[v(0, 0), v(5, 0), v(0, 0)], true)?;
    assert_eq!(c.cpoints(), &[v(0, 0), v(5, 0)]);
    assert!(c.is_closed());

    // Clipper2: a z beyond the buffer is ignored, an arc index outside the arc buffer throws.
    let path = [
        ClipperPoint64 { x: 0, y: 0, z: 0 },
        ClipperPoint64 { x: 5, y: 5, z: 7 },
    ];
    let z = [ClipperZValue {
        first_arc_idx: 3,
        second_arc_idx: -1,
    }];
    assert_eq!(
        ShapeLineChain::from_clipper_path(&path, &z, &[]).err(),
        Some(ClipperPathError::OutOfRange)
    );
    let c =
        ShapeLineChain::from_clipper_path(&path, &[], &[]).map_err(|_| ShapeError::Undefined)?;
    assert!(c.is_closed());
    assert_eq!(c.point_count(), 2);
    Ok(())
}

#[test]
fn segments_and_shapes() -> ShapeResult<()> {
    let open = chain(&[(0, 0), (10, 0), (10, 10), (0, 10)], false);
    assert_eq!(open.segment(-1)?, Seg::with_index(v(10, 10), v(0, 10), 2));
    assert_eq!(open.segment(3).err(), Some(deferred_assert()));
    let mut host = Recording::default();
    assert_eq!(
        open.segment_with(3, &mut host)?,
        Seg::new(v(0, 10), v(0, 10))
    );
    assert_eq!(host.lines, vec![WX_CHECK_SEGMENT.line]);
    assert_eq!(
        chain(&[], false).segment_with(0, &mut host)?,
        Seg::from_coords(0, 0, 0, 0)
    );

    assert_eq!(open.next_shape(0)?, 1);
    assert_eq!(open.next_shape(2)?, -1);
    assert_eq!(open.next_shape(-1)?, -1);
    assert_eq!(open.shape_count_with(&mut host)?, 3);
    let closed = chain(&[(0, 0), (10, 0), (10, 10), (0, 10)], true);
    assert_eq!(closed.next_shape(2)?, 3);
    assert_eq!(closed.shape_count_with(&mut host)?, 4);

    // The arc chain: the arc is one shape, then the straight segment.
    let a = arc_chain();
    assert_eq!(a.next_shape(0)?, 2);
    assert_eq!(a.shape_count_with(&mut host)?, 2);
    Ok(())
}

#[test]
fn editing() -> ShapeResult<()> {
    let mut c = chain(&[(0, 0), (10, 0), (10, 10), (0, 10)], false);
    c.remove_range(1, 2)?;
    assert_eq!(c.cpoints(), &[v(0, 0), v(0, 10)]);

    let mut c = chain(&[(0, 0), (10, 0), (10, 10)], false);
    assert_eq!(c.split_at_point(v(5, 0), false)?, 1);
    assert_eq!(c.cpoints(), &[v(0, 0), v(5, 0), v(10, 0), v(10, 10)]);
    assert_eq!(c.find(v(10, 0), 0)?, 2);
    assert_eq!(c.find(v(11, 1), 2)?, 2);
    assert_eq!(c.find(v(50, 50), 0)?, -1);

    let mut host = Recording::default();
    assert_eq!(c.path_length_with(v(10, 5), -1, &mut host)?, 15);
    assert_eq!(c.length()?, 20);

    // Replacing a range by a line that starts at the range's first point.
    let mut c = chain(&[(0, 0), (10, 0), (20, 0), (30, 0)], false);
    let line = chain(&[(10, 0), (15, 5), (20, 5)], false);
    c.replace_chain_with(1, 2, &line, &mut host)?;
    assert_eq!(
        c.cpoints(),
        &[v(0, 0), v(10, 0), v(15, 5), v(20, 5), v(30, 0)]
    );
    assert!(host.lines.is_empty());

    // Insert( size_t, const SHAPE_ARC& ): any vertex but 0 runs past m_shapes.rend().
    let small = ShapeArc::from_three_points(v(0, 0), v(10, 10), v(20, 0), 0)?;
    let mut c = chain(&[(0, 0), (10, 0)], false);
    assert_eq!(
        c.insert_arc_with(1, &small, &mut host).err(),
        Some(ShapeError::Undefined)
    );
    assert_eq!(c.insert_arc_with(5, &small, &mut host), Ok(()));
    assert_eq!(host.lines, vec![WX_CHECK_INSERT_ARC.line]);
    Ok(())
}

#[test]
fn arcs_are_reversed_converted_and_kept_in_capacity() -> ShapeResult<()> {
    let a = arc_chain();
    let r = a.reverse()?;
    assert_eq!(r.cpoints()[0], v(100, 0));
    assert_eq!(r.cshapes(), &[(-1, -1), (0, -1), (0, -1), (0, -1)]);
    assert_eq!(r.carcs()[0].get_p0(), v(65, 0));

    let mut c = arc_chain();
    c.convert_arc(-1)?;
    assert_eq!(c.arc_count(), 0);
    assert!(c.cshapes().iter().all(|s| *s == SHAPES_ARE_PT));
    // An index still negative after counting from the back erases outside the arcs.
    let mut c = arc_chain();
    assert_eq!(c.convert_arc(-5).err(), Some(ShapeError::Undefined));

    let mut c = arc_chain();
    let other = arc_chain();
    let mut host = Recording::default();
    c.append_chain_with(&other, &mut host)?;
    assert_eq!(c.arc_count(), 2);
    assert_eq!(c.arcs_capacity(), 2);
    Ok(())
}

#[test]
fn undefined_arithmetic_is_refused() {
    let mut c = chain(&[(i32::MIN, 0)], false);
    assert_eq!(
        c.mirror(v(0, 0), FlipDirection::LeftRight).err(),
        Some(ShapeError::Undefined)
    );
    let mut pt0 = v(0, 0);
    let mut pt1 = v(0, 0);
    let mut dist = 0;
    assert_eq!(
        ShapeLineChain::closest_points_ranges(
            &[v(i32::MIN, i32::MIN)],
            &[v(i32::MAX, i32::MAX)],
            &mut pt0,
            &mut pt1,
            &mut dist
        )
        .err(),
        Some(ShapeError::Undefined)
    );
    assert_eq!(
        get_arc_polygonization_max_error(),
        ShapeArc::default_accuracy_for_pcb() / 5
    );
}

#[test]
fn base_bodies_dispatch_to_the_chain_override() -> ShapeResult<()> {
    let sq = chain(&[(0, 0), (100, 0), (100, 100), (0, 100)], true);
    let base: &dyn ShapeLineChainBase = &sq;
    assert!(base.point_inside_with(v(50, 50), 0, false, &PINNED_LOG)?);
    assert_eq!(squared_distance_base(base, v(50, 50), false)?, 0);
    assert_eq!(squared_distance_base(base, v(50, 50), true)?, 2500);
    // The clearance is PointInside's accuracy: within it of a closed outline counts as inside.
    let mut actual = -1;
    assert!(collide_point_base(
        base,
        v(150, 50),
        60,
        Some(&mut actual),
        None
    )?);
    assert_eq!(actual, 0);
    let open = chain(&[(0, 0), (100, 0), (100, 100), (0, 100)], false);
    let mut location = v(0, 0);
    assert!(collide_point_base(
        &open,
        v(150, 50),
        60,
        Some(&mut actual),
        Some(&mut location)
    )?);
    assert_eq!((actual, location), (50, v(100, 50)));
    assert!(sq.collide_point(v(50, 50), 0, None, None)?);
    Ok(())
}

#[test]
fn intersections_sort_the_whole_vector() -> ShapeResult<()> {
    let c = chain(&[(0, 0), (10, 10), (20, 0)], false);
    let mut ip = vec![Intersection {
        p: v(100, 100),
        ..Intersection::default()
    }];
    let n = c.intersect_seg(&Seg::new(v(0, 5), v(20, 5)), &mut ip)?;
    assert_eq!(n, 3);
    assert_eq!(ip[0].p, v(5, 5));
    assert_eq!(ip[1].p, v(15, 5));
    assert_eq!(ip[2].p, v(100, 100));
    assert!(c.intersects_seg(&Seg::new(v(0, 5), v(20, 5)))?);
    assert!(!c.intersects_seg(&Seg::new(v(0, 50), v(20, 50)))?);
    Ok(())
}

#[test]
fn nested_rounded_comparator_and_singleton_domain() -> ShapeResult<()> {
    let c = ShapeLineChain::new();
    let segment = Seg::new(v(0, 0), v(2, 0));
    let mut ip = vec![
        Intersection {
            p: v(1, 1),
            ..Intersection::default()
        },
        Intersection {
            p: v(1, 0),
            ..Intersection::default()
        },
    ];
    assert_eq!(c.intersect_seg(&segment, &mut ip)?, 2);
    assert_eq!(ip[0].p, v(1, 1));
    assert_eq!(ip[1].p, v(1, 0));
    // The separate file-scope class remains a squared extended-coordinate comparator.
    let squared = crate::shape_line_chain_source_p001::CompareOriginDistanceSquared::new(v(0, 0));
    assert!(squared.compare(&ip[1], &ip[0])?);
    let mut ip = vec![Intersection {
        p: v(-1, 0),
        ..Intersection::default()
    }];
    let segment = Seg::new(v(i32::MAX, 0), v(0, 0));
    assert_eq!(c.intersect_seg(&segment, &mut ip)?, 1);
    ip.push(Intersection {
        p: v(0, 0),
        ..Intersection::default()
    });
    assert_eq!(
        c.intersect_seg(&segment, &mut ip),
        Err(ShapeError::Undefined)
    );
    Ok(())
}

#[test]
fn fallible_sort_invokes_only_reached_comparisons() {
    let mut calls = 0;
    let mut singleton = [1];
    let result = crate::shape_line_chain_source::try_stl_sort(&mut singleton, |_, _| {
        calls += 1;
        Err::<bool, _>(ShapeError::Undefined)
    });
    assert_eq!(result, Ok(()));
    assert_eq!(calls, 0);
    let mut pair = [2, 1];
    let result = crate::shape_line_chain_source::try_stl_sort(&mut pair, |_, _| {
        calls += 1;
        Err::<bool, _>(ShapeError::Undefined)
    });
    assert_eq!(result, Err(ShapeError::Undefined));
    assert_eq!(calls, 1);
    assert_eq!(pair, [2, 1]);
}
