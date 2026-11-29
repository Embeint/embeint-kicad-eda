// SPDX-License-Identifier: GPL-3.0-or-later
//! In-crate checks of the shape_arc.cpp port: the host-dependent continuation of the
//! two-segment constructor and a few values computed by hand. Exact parity with the pinned C++
//! is checked by the oracle corpus (`rust/kicad-shape-arc-shim`).
use super::*;

fn v(x: i32, y: i32) -> Vector2I {
    Vector2::new(x, y)
}

#[test]
fn three_point_arc_values() -> ShapeResult<()> {
    let arc = ShapeArc::from_three_points(v(10, 0), v(0, 10), v(-10, 0), 0)?;
    assert_eq!(arc.get_center(), v(0, 0));
    assert_eq!(arc.get_radius(), 10.0);
    assert_eq!(arc.get_central_angle()?.as_degrees(), 180.0);
    let bbox = arc.bbox_impl(0)?;
    assert_eq!(bbox.position(), v(-10, 0));
    assert_eq!(bbox.size(), Vector2::new(20, 10));
    Ok(())
}

#[test]
fn degenerate_segments_call_the_assertion_host() -> ShapeResult<()> {
    let a = Seg::new(v(0, 0), v(0, 0));
    let b = Seg::new(v(10, 0), v(20, 0));
    // Production defers at wxOnAssert.
    assert_eq!(
        ShapeArc::from_segments(&a, &b, 5, 0).err(),
        Some(ShapeError::Unported {
            upstream: WX_ON_ASSERT,
            unit: UNIT
        })
    );
    // A returning host continues with the release fallback.
    let mut calls = Vec::new();
    let mut host = |w: &WxAssert| -> ShapeResult<()> {
        calls.push(*w);
        Ok(())
    };
    let a = Seg::new(v(0, 0), v(10, 0));
    let b = Seg::new(v(0, 5), v(10, 5));
    let arc = ShapeArc::from_segments_with(&a, &b, 5, 3, &mut host)?;
    assert_eq!(calls, vec![WX_ASSERT_SEGMENTS]);
    assert_eq!(arc.get_p0(), v(0, 0));
    assert_eq!(arc.get_p1(), v(10, 0));
    assert_eq!(arc.get_arc_mid(), v(5, 5));
    assert_eq!(arc.get_width(), 3);
    Ok(())
}

#[test]
fn convert_to_polyline_defers_past_one_segment() -> ShapeResult<()> {
    let arc = ShapeArc::from_three_points(v(1000000, 0), v(0, 1000000), v(-1000000, 0), 0)?;
    assert_eq!(
        arc.convert_to_polyline(5000, None).err(),
        Some(ShapeError::Unported {
            upstream: "GetArcToSegmentCount(int, int, const EDA_ANGLE&)",
            unit: GEOMETRY_UTILS_UNIT
        })
    );
    let tiny = ShapeArc::from_three_points(v(2, 0), v(0, 2), v(-2, 0), 0)?;
    let mut err = 0;
    let chain = tiny.convert_to_polyline(5000, Some(&mut err))?;
    assert_eq!(chain.cpoints(), &[v(2, 0), v(-2, 0)]);
    assert_eq!(err, 2);
    Ok(())
}
