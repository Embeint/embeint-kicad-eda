// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn grid(kind: GridKind, pitch: (f64, f64), extent: (f64, f64)) -> GridGeometry {
    GridGeometry {
        kind,
        pitch: Vector2::new(pitch.0, pitch.1),
        extent: Vector2::new(extent.0, extent.1),
        ..GridGeometry::default()
    }
}

fn bits(v: Vector2D) -> (u64, u64) {
    (v.x.to_bits(), v.y.to_bits())
}

#[test]
fn cartesian_snaps_to_the_clamped_lattice() {
    let g = grid(GridKind::CARTESIAN, (10.0, 5.0), (30.0, 10.0));
    assert_eq!(
        g.snap(Vector2::new(14.0, 7.6)),
        Ok(Vector2::new(10.0, 10.0))
    );
    assert_eq!(
        g.snap(Vector2::new(-15.0, 2.5)),
        Ok(Vector2::new(-20.0, 5.0))
    );
    assert_eq!(
        g.snap(Vector2::new(1000.0, -1000.0)),
        Ok(Vector2::new(30.0, -10.0))
    );
    // A non-positive or NaN-free zero pitch returns the point unchanged, bits included.
    let p = Vector2::new(f64::from_bits(0x7ff4_0000_0000_0001), -0.0);
    let flat = grid(GridKind::CARTESIAN, (0.0, 5.0), (30.0, 10.0));
    assert_eq!(flat.snap(p).map(bits), Ok(bits(p)));
}

#[test]
fn polar_snaps_radius_and_spoke() {
    let g = grid(
        GridKind::POLAR,
        (1.0, core::f64::consts::FRAC_PI_2),
        (3.0, 3.0),
    );
    let s = g.snap(Vector2::new(0.1, 2.2));
    assert_eq!(s.map(|v| v.x.abs() < 1e-15 && v.y == 2.0), Ok(true));
    // A point just below the x axis normalises to nearly 2 pi, rounds to spoke 4 and clamps to
    // the last drawn spoke, 1 (pi / 2).
    let s = g.snap(Vector2::new(2.0, -0.1));
    assert_eq!(s.map(|v| v.y), Ok(2.0));
}

#[test]
fn undefined_casts_and_clamps_are_refused() {
    // Truncation beyond INT_MAX.
    let wide = grid(GridKind::CARTESIAN, (1e-300, 1.0), (1.0, 1.0));
    assert_eq!(wide.snap(Vector2::new(0.0, 0.0)), Err(GridError::Undefined));
    // A NaN index.
    let g = grid(GridKind::CARTESIAN, (1.0, 1.0), (5.0, 5.0));
    assert_eq!(
        g.snap(Vector2::new(f64::NAN, 0.0)),
        Err(GridError::Undefined)
    );
    // A negative extent puts std::clamp's upper bound below its lower bound.
    let negative = grid(GridKind::CARTESIAN, (1.0, 1.0), (-2.0, 5.0));
    assert_eq!(
        negative.snap(Vector2::new(0.0, 0.0)),
        Err(GridError::Undefined)
    );
    // -1 < extent / pitch <= 0 truncates to 0 and stays defined.
    let small = grid(GridKind::CARTESIAN, (1.0, 1.0), (-0.5, 5.0));
    assert_eq!(
        small.snap(Vector2::new(3.0, 1.0)),
        Ok(Vector2::new(0.0, 1.0))
    );
}

#[test]
fn unnamed_kinds_assert_then_continue_only_with_a_returning_host() {
    let g = grid(GridKind::from_underlying(7), (1.0, 1.0), (2.0, 3.0));
    let deferred = GeometryError::Unported {
        upstream: WX_ON_ASSERT,
        unit: UNIT,
    };
    assert_eq!(g.area(), Err(deferred));
    assert_eq!(g.contains(Vector2::new(0.0, 0.0), 0.0), Err(deferred));
    assert_eq!(
        g.snap(Vector2::new(0.5, 0.5)),
        Err(GridError::Unported {
            upstream: WX_ON_ASSERT,
            unit: UNIT
        })
    );
    let mut calls = Vec::new();
    let mut host = |f: &WxFail| {
        calls.push(*f);
        Ok(())
    };
    assert_eq!(g.area_with(&mut host), Ok(0.0));
    assert_eq!(
        g.contains_with(Vector2::new(0.0, 0.0), 0.0, &mut host),
        Ok(false)
    );
    assert_eq!(
        g.snap_with(Vector2::new(0.5, 0.5), &mut host),
        Ok(Vector2::new(0.5, 0.5))
    );
    assert_eq!(calls, [WX_FAIL_AREA, WX_FAIL_CONTAINS, WX_FAIL_SNAP]);
}

#[test]
fn area_keeps_the_left_nan_and_clears_signs() {
    let a = f64::from_bits(0x7ff8_0000_0000_00aa);
    let b = f64::from_bits(0xfff8_0000_0000_00bb);
    let polar = grid(GridKind::POLAR, (1.0, 1.0), (a, b));
    assert_eq!(polar.area().map(f64::to_bits), Ok(a.to_bits()));
    let polar = grid(GridKind::POLAR, (1.0, 1.0), (2.0, b));
    // fabs clears the sign of the NaN.
    assert_eq!(polar.area().map(f64::to_bits), Ok(0x7ff8_0000_0000_00bb));
    let cartesian = grid(GridKind::CARTESIAN, (1.0, 1.0), (-2.0, 3.0));
    assert_eq!(cartesian.area(), Ok(24.0));
    let cartesian = grid(
        GridKind::CARTESIAN,
        (1.0, 1.0),
        (f64::from_bits(0xfff0_0000_0000_0001), 3.0),
    );
    assert_eq!(
        cartesian.area().map(f64::to_bits),
        Ok(0x7ff8_0000_0000_0001)
    );
}

#[test]
fn contains_tests_the_covered_region() {
    let g = grid(GridKind::CARTESIAN, (1.0, 1.0), (2.0, 3.0));
    assert_eq!(g.contains(Vector2::new(2.0, -3.0), 0.0), Ok(true));
    assert_eq!(g.contains(Vector2::new(2.5, 0.0), 0.0), Ok(false));
    assert_eq!(g.contains(Vector2::new(2.5, 0.0), 0.5), Ok(true));
    let wedge = grid(GridKind::POLAR, (1.0, 1.0), (5.0, core::f64::consts::PI));
    assert_eq!(wedge.contains(Vector2::new(0.0, 4.0), 0.0), Ok(true));
    assert_eq!(wedge.contains(Vector2::new(0.0, -4.0), 0.0), Ok(false));
    assert_eq!(wedge.contains(Vector2::new(0.0, 6.0), 0.0), Ok(false));
    assert_eq!(wedge.contains(Vector2::new(f64::NAN, 1.0), 0.0), Ok(false));
}

#[test]
fn takes_precedence_over_uses_the_ported_area() {
    let small = grid(GridKind::CARTESIAN, (1.0, 1.0), (1.0, 1.0));
    let large = grid(GridKind::POLAR, (1.0, 1.0), (10.0, 1.0));
    assert_eq!(small.takes_precedence_over(&large), Ok(true));
    assert_eq!(large.takes_precedence_over(&small), Ok(false));
}
