// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! `GRID_GEOMETRY::KIND` has one Rust representation per C++ value: every public way to make
//! the underlying values 0 and 1 yields `CARTESIAN` and `POLAR`, which compare equal, hash
//! alike and take the named branches of `Snap`, `Contains` and `Area` (grid_geometry.cpp), never
//! the `default:` `wxFAIL_MSG`. The tuple constructor and field are private (the `compile_fail`
//! examples on `GridKind`), so no other construction exists outside the crate.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use kicad_math::geometry_headers::{GridGeometry, GridKind};
use kicad_math::grid_geometry::{WxFail, UNIT, WX_ON_ASSERT};
use kicad_math::{eda_angle::GeometryError, Vector2, Vector2D};

const CONST_CARTESIAN: GridKind = GridKind::from_underlying(0);
const CONST_POLAR: GridKind = GridKind::from_underlying(1);

/// Every public construction of the underlying value 0.
fn zeros() -> [GridKind; 5] {
    [
        GridKind::CARTESIAN,
        GridKind::from_underlying(0),
        GridKind::default(),
        GridGeometry::default().kind,
        CONST_CARTESIAN,
    ]
}

/// Every public construction of the underlying value 1.
fn ones() -> [GridKind; 3] {
    [GridKind::POLAR, GridKind::from_underlying(1), CONST_POLAR]
}

fn hash(kind: GridKind) -> u64 {
    let mut h = DefaultHasher::new();
    kind.hash(&mut h);
    h.finish()
}

/// The review's reproduction grid: extent (2, 3), pitch (1, 1), zero origin and orientation.
fn grid(kind: GridKind) -> GridGeometry {
    GridGeometry {
        kind,
        pitch: Vector2::new(1.0, 1.0),
        extent: Vector2::new(2.0, 3.0),
        ..GridGeometry::default()
    }
}

fn bits(v: Vector2D) -> (u64, u64) {
    (v.x.to_bits(), v.y.to_bits())
}

/// Area, Contains (default tolerance and 0.25) and Snap on a few points, with the production
/// host and with a host that records any wxOnAssert; the recording host must stay unused.
fn observe(kind: GridKind) -> Vec<u64> {
    let g = grid(kind);
    let mut fails: Vec<WxFail> = Vec::new();
    let mut host = |f: &WxFail| {
        fails.push(*f);
        Ok(())
    };
    let mut out = Vec::new();
    let area = g.area();
    assert_eq!(area, g.area_with(&mut host));
    out.push(area.map(f64::to_bits).unwrap_or(u64::MAX));
    for p in [(0.0, 0.0), (0.6, 2.4), (-1.7, 0.2), (2.4, -3.1), (5.0, 5.0)] {
        let p = Vector2::new(p.0, p.1);
        for tolerance in [0.0, 0.25] {
            let c = g.contains(p, tolerance);
            assert_eq!(c, g.contains_with(p, tolerance, &mut host));
            out.push(u64::from(c == Ok(true)));
        }
        let s = g.snap(p);
        assert_eq!(s.map(bits), g.snap_with(p, &mut host).map(bits));
        let (x, y) = s.map(bits).unwrap_or((u64::MAX, u64::MAX));
        out.extend([x, y]);
    }
    assert!(fails.is_empty(), "{kind:?} reached wxFAIL_MSG: {fails:?}");
    out
}

#[test]
fn every_construction_of_zero_and_one_is_the_named_kind() {
    for k in zeros() {
        assert_eq!(k, GridKind::CARTESIAN);
        assert_eq!(k.underlying(), 0);
        assert_eq!(hash(k), hash(GridKind::CARTESIAN));
        assert_eq!(format!("{k:?}"), "CARTESIAN");
        assert!(matches!(k, GridKind::CARTESIAN));
        assert_ne!(k, GridKind::POLAR);
    }
    for k in ones() {
        assert_eq!(k, GridKind::POLAR);
        assert_eq!(k.underlying(), 1);
        assert_eq!(hash(k), hash(GridKind::POLAR));
        assert_eq!(format!("{k:?}"), "POLAR");
        assert!(matches!(k, GridKind::POLAR));
    }
    for v in [-1, 2, 7, i32::MIN, i32::MAX] {
        let k = GridKind::from_underlying(v);
        assert_eq!(k.underlying(), v);
        assert_ne!(k, GridKind::CARTESIAN);
        assert_ne!(k, GridKind::POLAR);
        assert_eq!(k, GridKind::from_underlying(v));
        assert_eq!(format!("{k:?}"), format!("KIND({v})"));
    }
}

#[test]
fn zero_and_one_take_the_named_branches_of_every_body() {
    // The review's table: Cartesian Area 4 * 2 * 3 = 24, polar 0.5 * 2 * 2 * 3 = 6, and the
    // origin inside both.
    for k in zeros() {
        assert_eq!(grid(k).area(), Ok(24.0));
        assert_eq!(grid(k).contains(Vector2::new(0.0, 0.0), 0.0), Ok(true));
        assert_eq!(
            grid(k).snap(Vector2::new(0.6, 2.4)).map(bits),
            Ok(bits(Vector2::new(1.0, 2.0)))
        );
        assert_eq!(observe(k), observe(GridKind::CARTESIAN));
    }
    for k in ones() {
        assert_eq!(grid(k).area(), Ok(6.0));
        assert_eq!(grid(k).contains(Vector2::new(0.0, 0.0), 0.0), Ok(true));
        assert_eq!(observe(k), observe(GridKind::POLAR));
    }
    assert_ne!(observe(GridKind::CARTESIAN), observe(GridKind::POLAR));
}

#[test]
fn only_other_values_reach_the_default_branch() {
    let deferred = GeometryError::Unported {
        upstream: WX_ON_ASSERT,
        unit: UNIT,
    };
    for v in [-1, 2, i32::MIN, i32::MAX] {
        let g = grid(GridKind::from_underlying(v));
        assert_eq!(g.area(), Err(deferred));
        assert_eq!(g.contains(Vector2::new(0.0, 0.0), 0.0), Err(deferred));
    }
    // Equal priorities compare both areas (TakesPrecedenceOver): the canonical forms of 0 and 1
    // are defined, 24 < 6 is false and 6 < 24 is true.
    let a = grid(GridKind::from_underlying(0));
    let b = grid(GridKind::from_underlying(1));
    assert_eq!(a.takes_precedence_over(&b), Ok(false));
    assert_eq!(b.takes_precedence_over(&a), Ok(true));
}
