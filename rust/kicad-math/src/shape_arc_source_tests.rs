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
fn convert_to_polyline_reaches_the_accepted_approximation_helpers() -> ShapeResult<()> {
    let arc = ShapeArc::from_three_points(v(1000000, 0), v(0, 1000000), v(-1000000, 0), 0)?;
    let mut actual = 0;
    let chain = arc.convert_to_polyline(5000, Some(&mut actual))?;
    // Genuine native geometry-utils caller replay: 18 vertices, effective error 4839.
    assert_eq!(
        chain.cpoints(),
        &[
            v(1000000, 0),
            v(997593, 98254),
            v(959256, 290987),
            v(884055, 472537),
            v(774881, 635928),
            v(635928, 774881),
            v(472537, 884055),
            v(290987, 959256),
            v(98254, 997593),
            v(-98254, 997593),
            v(-290987, 959256),
            v(-472537, 884055),
            v(-635928, 774881),
            v(-774881, 635928),
            v(-884055, 472537),
            v(-959256, 290987),
            v(-997593, 98254),
            v(-1000000, 0)
        ]
    );
    assert_eq!(actual, 4839);
    let tiny = ShapeArc::from_three_points(v(2, 0), v(0, 2), v(-2, 0), 0)?;
    let mut err = 0;
    let chain = tiny.convert_to_polyline(5000, Some(&mut err))?;
    assert_eq!(chain.cpoints(), &[v(2, 0), v(-2, 0)]);
    assert_eq!(err, 2);
    Ok(())
}

#[test]
fn convert_to_polyline_converts_the_radius_before_the_count() -> ShapeResult<()> {
    // External radius about 2191775812.25: the implicit double -> int argument of
    // GetArcToSegmentCount is undefined, and is evaluated before the call.
    let wide = ShapeArc::from_three_points(
        v(1_500_000_000, 0),
        v(0, 1_500_000_000),
        v(-500_000_000, 0),
        i32::MAX,
    )?;
    assert_eq!(
        wide.convert_to_polyline(1, None).err(),
        Some(ShapeError::Undefined)
    );
    // Just inside int (2147483646.75 truncates to 2147483646): the call is reached.
    let inside = ShapeArc::from_three_points(
        v(1_500_000_000, 0),
        v(0, 1_500_000_000),
        v(-500_000_000, 0),
        2_058_899_316,
    )?;
    let mut actual = 0;
    let chain = inside.convert_to_polyline(1_000_000, Some(&mut actual))?;
    assert_eq!(chain.point_count(), 69);
    assert_eq!(chain.cpoints().first(), Some(&v(1_500_000_000, 0)));
    assert_eq!(chain.cpoints().last(), Some(&v(-500_000_000, 0)));
    assert_eq!(actual, 999_295);
    Ok(())
}

/// A rectangle whose `Outline()` is a fixed chain of its corners, standing in for the
/// shape_rect port (`SHAPE_LINE_CHAIN::SetClosed` is not ported yet, so the chain stays open).
struct OutlineOf(Vec<Vector2I>);

impl RectOutline for OutlineOf {
    fn outline(&self) -> ShapeResult<ShapeLineChain> {
        let mut chain = ShapeLineChain::new();
        for p in &self.0 {
            chain.append(*p, false)?;
        }
        Ok(chain)
    }
}

struct DeferredOutline;

impl RectOutline for DeferredOutline {
    fn outline(&self) -> ShapeResult<ShapeLineChain> {
        deferred_rect_outline()
    }
}

fn rect_outline() -> OutlineOf {
    OutlineOf(vec![v(20, 20), v(40, 20), v(40, 30), v(20, 30)])
}

#[test]
fn nearest_points_rect_defers_at_each_callee() -> ShapeResult<()> {
    let arc = ShapeArc::from_three_points(v(10, 0), v(0, 10), v(-10, 0), 2)?;
    let (mut a, mut b, mut d) = (v(1, 2), v(3, 4), 7);
    assert_eq!(
        arc.nearest_points_rect(&DeferredOutline, &mut a, &mut b, &mut d)
            .err(),
        Some(ShapeError::Unported {
            upstream: "SHAPE_RECT::Outline",
            unit: SHAPE_RECT_UNIT
        })
    );
    assert_eq!((a, b, d), (v(1, 2), v(3, 4), i64::MAX));
    d = 7;
    assert_eq!(
        arc.nearest_points_rect(&rect_outline(), &mut a, &mut b, &mut d)
            .err(),
        Some(ShapeError::Unported {
            upstream: "SHAPE::NearestPoints(const SHAPE*, VECTOR2I&, VECTOR2I&) const",
            unit: SHAPE_NEAREST_POINTS_UNIT
        })
    );
    assert_eq!((a, b, d), (v(1, 2), v(3, 4), i64::MAX));
    Ok(())
}

#[test]
fn nearest_points_rect_continuation() -> ShapeResult<()> {
    let arc = ShapeArc::from_three_points(v(10, 0), v(0, 10), v(-10, 0), 2)?;
    let mut seen = Vec::new();
    // The callee sees the outline as `this` and the arc as `aOther`; it writes its own point
    // (the outline's) and the other's, and its result is discarded.
    let mut callee = |this: &ShapeLineChain,
                      other: &dyn Shape,
                      pt_this: &mut Vector2I,
                      pt_other: &mut Vector2I|
     -> ShapeResult<bool> {
        let other = other.as_any().downcast_ref::<ShapeArc>();
        seen.push((
            this.cpoints().to_vec(),
            other.map(|o| (o.get_p0(), o.get_arc_mid(), o.get_p1(), o.get_width())),
            *pt_this,
            *pt_other,
        ));
        *pt_this = v(20, 20);
        *pt_other = v(7, 7);
        Ok(false)
    };
    let (mut a, mut b, mut d) = (v(1, 2), v(3, 4), 7);
    let found =
        arc.nearest_points_rect_with(&rect_outline(), &mut callee, &mut a, &mut b, &mut d)?;
    assert!(found);
    assert_eq!(
        seen,
        vec![(
            vec![v(20, 20), v(40, 20), v(40, 30), v(20, 30)],
            Some((v(10, 0), v(0, 10), v(-10, 0), 2)),
            v(3, 4),
            v(1, 2)
        )]
    );
    // aPtA is the arc's point, aPtB the outline's: 13^2 + 13^2.
    assert_eq!((a, b, d), (v(7, 7), v(20, 20), 338));

    // The final SquaredDistance overflows int64_t: undefined, after both points are written.
    let mut far = |_: &ShapeLineChain,
                   _: &dyn Shape,
                   pt_this: &mut Vector2I,
                   pt_other: &mut Vector2I|
     -> ShapeResult<bool> {
        *pt_this = v(i32::MAX, i32::MAX);
        *pt_other = v(i32::MIN, i32::MIN);
        Ok(true)
    };
    d = 7;
    assert_eq!(
        arc.nearest_points_rect_with(&rect_outline(), &mut far, &mut a, &mut b, &mut d)
            .err(),
        Some(ShapeError::Undefined)
    );
    assert_eq!(
        (a, b, d),
        (v(i32::MIN, i32::MIN), v(i32::MAX, i32::MAX), i64::MAX)
    );
    Ok(())
}
