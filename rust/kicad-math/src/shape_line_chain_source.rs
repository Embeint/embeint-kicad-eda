// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/shape_line_chain.cpp.
// Copyright (C) 2013 CERN, author Tomasz Wlostowski.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The out-of-line `SHAPE_LINE_CHAIN` and `SHAPE_LINE_CHAIN_BASE` members of
//! libs/kimath/src/geometry/shape_line_chain.cpp lines 2028 to 3308 at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, owned by
//! `libs.kimath.src.geometry.shape_line_chain.application.ui.p002`.
//!
//! Every body of the record is a method of [`ShapeLineChain`] (the line chain type of
//! shape_line_chain.h, [`crate::shape_line_chain`]), of [`PointInsideTracker`] or a free function
//! over [`ShapeLineChainBase`], in the C++ evaluation order. The shape_line_chain.cpp bodies of
//! lines 1 to 2027 it calls (`Segment`, through `CSegment` and `GetSegment`; `Remove( int, int )`,
//! through `Remove( int )`; `NextShape`; `Split( const VECTOR2I&, bool )`; `Find`; `Reverse`;
//! `Slice`; `Intersect( const SHAPE_LINE_CHAIN&, ... )`) are the accepted
//! [`crate::shape_line_chain_source_p001`] ports, with its production host. Calls into bodies
//! other units own return [`ShapeError::Unported`] naming them, after every mutation the C++
//! makes before the call; the continuation after such a call is ported too:
//!
//! - shape_poly_set.cpp `OffsetLineChain` and `AddOutline`:
//!   `libs.kimath.src.geometry.shape_poly_set.application.ui.p001`; `HasHoles`:
//!   `libs.kimath.src.geometry.shape_poly_set.application.ui.p002`.
//!
//! `SHAPE_LINE_CHAIN::Parse` (shape_line_chain.cpp:2635-2680) is not ported yet: it returns
//! [`ShapeError::Unported`] naming this unit, so a call to it is a deferred case.
//!
//! Undefined C++ evaluations (signed overflow, `std::abs` of the minimum, an index outside a
//! vector, a floating-to-integer conversion out of range) are refused with
//! [`ShapeError::Undefined`] at the first such operation. The `assert()`s of
//! `RemoveDuplicatePoints` and `Simplify2` are empty: the reference build defines `NDEBUG`.
//!
//! `double` arithmetic here never meets a NaN operand: the coordinates are integers, the only
//! `0.0 / 0.0` (the centroid of an empty point list) is never read, and `atan2` receives finite
//! arguments. The plain IEEE operations are therefore bit-exact on every target.
use crate::box2::Box2IMinMax;
use crate::circle::Circle;
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::reference_libm;
use crate::seg::Seg;
use crate::shape::{unported, Shape, ShapeError, ShapeLineChainBase, ShapeResult};
use crate::shape_arc::ShapeArc;
use crate::shape_line_chain::{
    Intersection, ShapeLineChain, SHAPES_ARE_PT, SHAPE_IS_PT, SHAPE_LINE_CHAIN_P002_UNIT,
};
use crate::shape_poly_set::{
    PolySetError, ShapePolySet, SHAPE_POLY_SET_P001_UNIT, SHAPE_POLY_SET_P002_UNIT,
};
use crate::trigo::{test_segment_hit_with, TrigoError};
use crate::util;
use crate::vector::{Vector2, Vector2I, Vector2L};

/// This unit.
pub const UNIT: &str = SHAPE_LINE_CHAIN_P002_UNIT;

/// The upstream symbol of the assertion handler a failed `wxASSERT` calls.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

fn checked<T>(value: Option<T>) -> ShapeResult<T> {
    value.ok_or(ShapeError::Undefined)
}

fn poly_set_error(error: PolySetError) -> ShapeError {
    match error {
        PolySetError::Unported { upstream, unit } => ShapeError::Unported { upstream, unit },
        PolySetError::Allocation => ShapeError::Allocation,
        _ => ShapeError::Undefined,
    }
}

fn trigo(error: TrigoError) -> ShapeError {
    match error {
        TrigoError::Unported { upstream, unit } => ShapeError::Unported { upstream, unit },
        TrigoError::Undefined => ShapeError::Undefined,
    }
}

/// `VECTOR2L( v )` of a `VECTOR2I`: exact widening (the converting constructor).
fn wide(v: Vector2I) -> Vector2L {
    Vector2::new(i64::from(v.x), i64::from(v.y))
}

/// `std::abs( a - b )` of two `int`s: the subtraction and the absolute value of `INT_MIN` are
/// undefined.
fn abs_diff(a: i32, b: i32) -> ShapeResult<i32> {
    checked(checked(a.checked_sub(b))?.checked_abs())
}

/// The implicit `double -> int` conversion: truncation, undefined for a NaN or outside `int`.
fn to_int(value: f64) -> ShapeResult<i32> {
    let t = value.trunc();
    if t.is_nan() || !(-2_147_483_648.0..2_147_483_648.0).contains(&t) {
        return Err(ShapeError::Undefined);
    }
    Ok(t as i32)
}

/// `SEG::Distance( const VECTOR2I& aP )` (seg.cpp): `int( isqrt( SquaredDistance( aP ) ) )`, the
/// `int64_t -> int` conversion modular (C++20), with `log` as the wx host of the `KiROUND` in
/// `SquaredDistance`.
fn seg_distance(seg: &Seg, p: Vector2I, log: &dyn KimathLog) -> ShapeResult<i32> {
    let squared = seg.squared_distance_point_with(p, log)?;
    Ok(util::isqrt(squared)? as i32)
}

/// One failed `wxASSERT` of this file: the arguments of `wxOnAssert( __FILE__, __LINE__,
/// __WXFUNCTION__, #cond, nullptr )`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxAssert {
    /// `__LINE__` in the pinned shape_line_chain.cpp.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`).
    pub function: &'static str,
    /// `#cond`.
    pub condition: &'static str,
    /// The message of `wxCHECK_MSG`, `wxCHECK2_MSG` and `wxASSERT_MSG`; `None` for the `nullptr`
    /// of `wxASSERT` and `wxCHECK`.
    pub message: Option<&'static str>,
}

/// `wxASSERT( outline.IsClosed() )` in `OffsetLine`.
pub const WX_ASSERT_OFFSET_CLOSED: WxAssert = WxAssert {
    line: 3039,
    function: "OffsetLine",
    condition: "outline.IsClosed()",
    message: None,
};
/// `wxASSERT( aLeft.CPoint( 0 ) == start )` in `OffsetLine`.
pub const WX_ASSERT_OFFSET_LEFT: WxAssert = WxAssert {
    line: 3097,
    function: "OffsetLine",
    condition: "aLeft.CPoint( 0 ) == start",
    message: None,
};
/// `wxASSERT( aRight.CPoint( 0 ) == start )` in `OffsetLine`.
pub const WX_ASSERT_OFFSET_RIGHT: WxAssert = WxAssert {
    line: 3103,
    function: "OffsetLine",
    condition: "aRight.CPoint( 0 ) == start",
    message: None,
};

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the macro's
/// expansion is this unit's own body, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> ShapeResult<()> {
    // UNPORTED(libs.kimath.src.geometry.shape_line_chain.application.ui.p002): wxOnAssert
    unported(WX_ON_ASSERT, UNIT)
}

/// `wxASSERT( cond )`: the handler is called only when the condition fails.
fn wx_assert(condition: bool, assert: &WxAssert) -> ShapeResult<()> {
    if condition {
        Ok(())
    } else {
        deferred_assert(assert)
    }
}

// Calls into shape_line_chain.cpp p001 and other units' bodies -------------------------------------

/// `SHAPE_LINE_CHAIN::NextShape( int aPointIndex )` (shape_line_chain.cpp p001).
fn next_shape(chain: &ShapeLineChain, point_index: i32) -> ShapeResult<i32> {
    chain.next_shape(point_index)
}

/// `SHAPE_LINE_CHAIN::Split( const VECTOR2I& aP, bool aExact )` (shape_line_chain.cpp p001).
fn split_at(chain: &mut ShapeLineChain, p: Vector2I, exact: bool) -> ShapeResult<i32> {
    chain.split_at_point(p, exact)
}

/// `SHAPE_LINE_CHAIN::Find( const VECTOR2I& aP, int aThreshold = 0 )` (shape_line_chain.cpp
/// p001).
fn find(chain: &ShapeLineChain, p: Vector2I, threshold: i32) -> ShapeResult<i32> {
    chain.find(p, threshold)
}

/// `SHAPE_LINE_CHAIN::Reverse` (shape_line_chain.cpp p001).
fn reverse(chain: &ShapeLineChain) -> ShapeResult<ShapeLineChain> {
    chain.reverse()
}

/// `SHAPE_LINE_CHAIN::Slice( int aStartIndex, int aEndIndex )` (shape_line_chain.cpp p001).
fn slice(chain: &ShapeLineChain, start: i32, end: i32) -> ShapeResult<ShapeLineChain> {
    chain.slice(start, end)
}

/// `SHAPE_LINE_CHAIN::Intersect( const SHAPE_LINE_CHAIN& aChain, INTERSECTIONS& aIp,
/// bool aExcludeColinearAndTouching = false, BOX2I* aChainBBox = nullptr )` with the defaults
/// (shape_line_chain.cpp p001).
fn intersect_chain(
    chain: &ShapeLineChain,
    other: &ShapeLineChain,
    ip: &mut Vec<Intersection>,
) -> ShapeResult<i32> {
    chain.intersect_chain(other, ip, false, None)
}

/// `SHAPE_POLY_SET::OffsetLineChain( const SHAPE_LINE_CHAIN& aLine, int aAmount,
/// CORNER_STRATEGY aCornerStrategy, int aMaxError, bool aSimplify )` (shape_poly_set.cpp).
fn offset_line_chain(
    _poly: &mut ShapePolySet,
    _line: &ShapeLineChain,
    _amount: i32,
    _corner_strategy: i32,
    _max_error: i32,
    _simplify: bool,
) -> ShapeResult<()> {
    // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p001): SHAPE_POLY_SET::OffsetLineChain
    unported("SHAPE_POLY_SET::OffsetLineChain", SHAPE_POLY_SET_P001_UNIT)
}

/// `SHAPE_POLY_SET::HasHoles` (shape_poly_set.cpp).
fn has_holes(_poly: &ShapePolySet) -> ShapeResult<bool> {
    // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::HasHoles
    unported("SHAPE_POLY_SET::HasHoles", SHAPE_POLY_SET_P002_UNIT)
}

/// `SHAPE_POLY_SET::AddOutline( const SHAPE_LINE_CHAIN& aOutline )` (shape_poly_set.cpp).
fn poly_set_add_outline(_buffer: &mut ShapePolySet, _outline: &ShapeLineChain) -> ShapeResult<i32> {
    // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p001): SHAPE_POLY_SET::AddOutline
    unported("SHAPE_POLY_SET::AddOutline", SHAPE_POLY_SET_P001_UNIT)
}

// SHAPE_KEY ----------------------------------------------------------------------------------------

/// `SHAPE_KEY`, the file-local cache entry of `SelfIntersectingWithArcs`.
#[derive(Clone, Copy, Debug)]
pub struct ShapeKey {
    /// `m_FirstIdx`.
    pub first_idx: i32,
    /// `m_ArcIdx`.
    pub arc_idx: i32,
    /// `m_BBox`.
    pub bbox: Box2IMinMax,
}

impl ShapeKey {
    /// `SHAPE_KEY( int aFirstIdx, int aArcIdx, const BOX2I_MINMAX& aBBox )`.
    pub const fn new(first_idx: i32, arc_idx: i32, bbox: Box2IMinMax) -> Self {
        Self {
            first_idx,
            arc_idx,
            bbox,
        }
    }
}

// The SHAPE_LINE_CHAIN_BASE bodies -----------------------------------------------------------------

/// `SHAPE_LINE_CHAIN_BASE::PointInside( const VECTOR2I& aPt, int aAccuracy = 0,
/// bool aUseBBoxCache = false )`: an even-odd ray test along +x over the virtual `GetPoint`s, then
/// `PointOnEdge` when the accuracy exceeds 1. `SHAPE_LINE_CHAIN` overrides it
/// (shape_line_chain.cpp p001); this is the base body, as a qualified call reaches it.
pub fn point_inside_base<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    pt: Vector2I,
    accuracy: i32,
    use_bbox_cache: bool,
) -> ShapeResult<bool> {
    point_inside_base_with(this, pt, accuracy, use_bbox_cache, &PINNED_LOG)
}

/// [`point_inside_base`] with `log` as the wx host of the `KiROUND`s it reaches.
pub fn point_inside_base_with<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    pt: Vector2I,
    accuracy: i32,
    use_bbox_cache: bool,
    log: &dyn KimathLog,
) -> ShapeResult<bool> {
    // Don't check the bounding box unless it's cached. Building it is about the same speed as
    // the rigorous test below and so just slows things down by doing potentially two tests.
    if use_bbox_cache {
        if let Some(bbox) = this.get_cached_bbox() {
            if !bbox.contains(pt)? {
                return Ok(false);
            }
        }
    }

    if !this.is_closed() || this.get_point_count() < 3 {
        return Ok(false);
    }

    // `int pointCount = GetPointCount()`: the size_t -> int conversion is modular.
    let point_count = this.get_point_count() as i32;
    let mut inside = false;
    let mut i = 0;

    while i < point_count {
        let p1 = this.get_point(i)?;
        i += 1;
        let p2 = this.get_point(if i == point_count { 0 } else { i })?;
        let diff = p2.checked_sub(p1)?;

        if diff.y == 0 {
            continue;
        }

        let d = util::rescale(diff.x, checked(pt.y.checked_sub(p1.y))?, diff.y)?;

        if ((p1.y >= pt.y) != (p2.y >= pt.y)) && checked(pt.x.checked_sub(p1.x))? < d {
            inside = !inside;
        }
    }

    // If accuracy is <= 1 (nm) then we skip the accuracy test for performance. Otherwise we use
    // "OnEdge(accuracy)" as a proxy for "Inside(accuracy)".
    if accuracy <= 1 {
        Ok(inside)
    } else {
        Ok(inside || point_on_edge_base_with(this, pt, accuracy, log)?)
    }
}

/// `SHAPE_LINE_CHAIN_BASE::PointOnEdge( const VECTOR2I& aP, int aAccuracy = 0 )`.
pub fn point_on_edge_base<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    accuracy: i32,
) -> ShapeResult<bool> {
    point_on_edge_base_with(this, p, accuracy, &PINNED_LOG)
}

/// [`point_on_edge_base`] with `log` as the wx host of the `KiROUND`s it reaches.
pub fn point_on_edge_base_with<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    accuracy: i32,
    log: &dyn KimathLog,
) -> ShapeResult<bool> {
    Ok(edge_containing_point_base_with(this, p, accuracy, log)? >= 0)
}

/// `SHAPE_LINE_CHAIN_BASE::EdgeContainingPoint( const VECTOR2I& aP, int aAccuracy = 0 )`: the
/// first segment within `aAccuracy + 1` of the point, or -1.
pub fn edge_containing_point_base<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    accuracy: i32,
) -> ShapeResult<i32> {
    edge_containing_point_base_with(this, p, accuracy, &PINNED_LOG)
}

/// [`edge_containing_point_base`] with `log` as the wx host of the `KiROUND` in
/// `SEG::SquaredDistance`.
pub fn edge_containing_point_base_with<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    accuracy: i32,
    log: &dyn KimathLog,
) -> ShapeResult<i32> {
    let threshold = checked(accuracy.checked_add(1))?;
    // Cannot overflow: |threshold| <= 2^31.
    let threshold_sq = i64::from(threshold) * i64::from(threshold);
    let point_count = this.get_point_count();

    if point_count == 0 {
        return Ok(-1);
    } else if point_count == 1 {
        let dist_sq = this.get_point(0)?.squared_distance(p)?;
        return Ok(if dist_sq <= threshold_sq { 0 } else { -1 });
    }

    let seg_count = this.get_segment_count();

    for i in 0..seg_count {
        // `GetSegment( i )` and `return i` convert the size_t to int (modular).
        let s = this.get_segment(i as i32)?;

        if s.a == p || s.b == p {
            return Ok(i as i32);
        }

        if s.squared_distance_point_with(p, log)? <= threshold_sq {
            return Ok(i as i32);
        }
    }

    Ok(-1)
}

// POINT_INSIDE_TRACKER -----------------------------------------------------------------------------

/// `SHAPE_LINE_CHAIN::POINT_INSIDE_TRACKER`: an incremental point-in-polygon test over one or
/// more polylines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointInsideTracker {
    /// `m_point`.
    point: Vector2I,
    /// `m_lastPoint` (value-initialised to (0, 0) by `VECTOR2I()`).
    last_point: Vector2I,
    /// `m_firstPoint` (value-initialised to (0, 0)).
    first_point: Vector2I,
    /// `m_finished`.
    finished: bool,
    /// `m_state`.
    state: i32,
    /// `m_count`.
    count: i32,
}

impl PointInsideTracker {
    /// `POINT_INSIDE_TRACKER( const VECTOR2I& aPoint )`.
    pub fn new(point: Vector2I) -> Self {
        Self {
            point,
            last_point: Vector2::default(),
            first_point: Vector2::default(),
            finished: false,
            state: 0,
            count: 0,
        }
    }

    /// `( double ) ( ip.x - m_point.x ) * ( ipNext.y - m_point.y )
    ///  - ( double ) ( ipNext.x - m_point.x ) * ( ip.y - m_point.y )`: each `int` difference is
    /// undefined on overflow; the products and difference are `double`.
    fn det(&self, ip: Vector2I, ip_next: Vector2I) -> ShapeResult<f64> {
        let a = f64::from(checked(ip.x.checked_sub(self.point.x))?);
        let b = f64::from(checked(ip_next.y.checked_sub(self.point.y))?);
        let c = f64::from(checked(ip_next.x.checked_sub(self.point.x))?);
        let d = f64::from(checked(ip.y.checked_sub(self.point.y))?);
        Ok(a * b - c * d)
    }

    /// `m_state = 1 - m_state`.
    fn flip(&mut self) -> ShapeResult<()> {
        self.state = checked(1i32.checked_sub(self.state))?;
        Ok(())
    }

    /// `processVertex( const VECTOR2I& ip, const VECTOR2I& ipNext )` (private).
    pub fn process_vertex(&mut self, ip: Vector2I, ip_next: Vector2I) -> ShapeResult<bool> {
        let m = self.point;

        if ip_next.y == m.y
            && ((ip_next.x == m.x) || (ip.y == m.y && ((ip_next.x > m.x) == (ip.x < m.x))))
        {
            self.finished = true;
            self.state = -1;
            return Ok(false);
        }

        if (ip.y < m.y) != (ip_next.y < m.y) {
            if ip.x >= m.x {
                if ip_next.x > m.x {
                    self.flip()?;
                } else {
                    let d = self.det(ip, ip_next)?;

                    if d == 0.0 {
                        self.finished = true;
                        self.state = -1;
                        return Ok(false);
                    }

                    if (d > 0.0) == (ip_next.y > ip.y) {
                        self.flip()?;
                    }
                }
            } else if ip_next.x > m.x {
                let d = self.det(ip, ip_next)?;

                if d == 0.0 {
                    self.finished = true;
                    self.state = -1;
                    return Ok(false);
                }

                if (d > 0.0) == (ip_next.y > ip.y) {
                    self.flip()?;
                }
            }
        }

        Ok(true)
    }

    /// `AddPolyline( const SHAPE_LINE_CHAIN& aPolyline )`.
    pub fn add_polyline(&mut self, polyline: &ShapeLineChain) -> ShapeResult<()> {
        if self.count == 0 {
            self.last_point = polyline.cpoint(0)?;
            self.first_point = polyline.cpoint(0)?;
        }

        self.count = checked(self.count.checked_add(polyline.point_count()))?;

        for i in 1..polyline.point_count() {
            let p = polyline.cpoint(i)?;

            if !self.process_vertex(self.last_point, p)? {
                return Ok(());
            }

            self.last_point = p;
        }

        Ok(())
    }

    /// `IsInside`.
    pub fn is_inside(&mut self) -> ShapeResult<bool> {
        self.process_vertex(self.last_point, self.first_point)?;
        Ok(self.state > 0)
    }

    /// The members, for harnesses: `(m_point, m_lastPoint, m_firstPoint, m_finished, m_state,
    /// m_count)`.
    pub const fn members(&self) -> (Vector2I, Vector2I, Vector2I, bool, i32, i32) {
        (
            self.point,
            self.last_point,
            self.first_point,
            self.finished,
            self.state,
            self.count,
        )
    }
}

// SHAPE_LINE_CHAIN ---------------------------------------------------------------------------------

/// The `pts_unique` and `shapes_unique` vectors of the duplicate-vertex pass.
type UniquePoints = (Vec<Vector2I>, Vec<(i64, i64)>);

/// `centroid` in `CompareGeometry`: the `double` sums of the coordinates, each divided by the
/// point count (`size_t -> double`, exact here).
fn centroid(pts: &[Vector2I]) -> (f64, f64) {
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;

    for p in pts {
        sx += f64::from(p.x);
        sy += f64::from(p.y);
    }

    let n = pts.len() as f64;
    (sx / n, sy / n)
}

/// `angleCmp` in `CompareGeometry`: `atan2( p1.y - c.second, p1.x - c.first )
/// < atan2( p2.y - c.second, p2.x - c.first )`.
fn angle_cmp(c: (f64, f64), p1: &Vector2I, p2: &Vector2I) -> bool {
    let a1 = reference_libm::atan2(f64::from(p1.y) - c.1, f64::from(p1.x) - c.0);
    let a2 = reference_libm::atan2(f64::from(p2.y) - c.1, f64::from(p2.x) - c.0);
    a1 < a2
}

impl ShapeLineChain {
    /// `m_points[aIndex]` for a `size_t` index, undefined outside the vector.
    fn point_at(&self, index: u64) -> ShapeResult<Vector2I> {
        let i = usize::try_from(index).map_err(|_| ShapeError::Undefined)?;
        self.points.get(i).copied().ok_or(ShapeError::Undefined)
    }

    /// `m_points[i]` for an `int` index.
    fn point_i(&self, index: i32) -> ShapeResult<Vector2I> {
        let i = usize::try_from(index).map_err(|_| ShapeError::Undefined)?;
        self.points.get(i).copied().ok_or(ShapeError::Undefined)
    }

    /// `m_shapes[i]` for an `int` index.
    fn shape_i(&self, index: i32) -> ShapeResult<(i64, i64)> {
        let i = usize::try_from(index).map_err(|_| ShapeError::Undefined)?;
        self.shapes.get(i).copied().ok_or(ShapeError::Undefined)
    }

    /// `m_shapes[i]` for a `size_t` index.
    fn shape_u(&self, index: usize) -> ShapeResult<(i64, i64)> {
        self.shapes.get(index).copied().ok_or(ShapeError::Undefined)
    }

    /// `IsSharedPt( size_t aIndex )`: whether the point belongs to two arcs.
    pub fn is_shared_pt_impl(&self, index: u64) -> bool {
        match usize::try_from(index).ok().and_then(|i| self.shapes.get(i)) {
            Some(&(first, second)) => first != SHAPE_IS_PT && second != SHAPE_IS_PT,
            None => false,
        }
    }

    /// `IsPtOnArc( size_t aPtIndex )`: whether the point belongs to an arc.
    pub fn is_pt_on_arc(&self, pt_index: u64) -> bool {
        match usize::try_from(pt_index)
            .ok()
            .and_then(|i| self.shapes.get(i))
        {
            Some(&shape) => shape != SHAPES_ARE_PT,
            None => false,
        }
    }

    /// `IsArcSegment( size_t aSegment )`. A segment is part of an arc except in the special case
    /// of two arcs next to each other but without a shared vertex: there is a segment between
    /// the end of the first arc and the start of the second arc. `m_shapes.size() - 1` and
    /// `aSegment + 1` are `size_t` arithmetic (modular).
    pub fn is_arc_segment(&self, segment: u64) -> ShapeResult<bool> {
        let size = self.shapes.len() as u64;
        let mut next_idx = segment.wrapping_add(1);

        if next_idx > size.wrapping_sub(1) {
            if next_idx == size && self.closed && self.is_shared_pt_impl(0) {
                next_idx = 0; // segment between end point and first point
            } else {
                return Ok(false);
            }
        }

        if !self.is_pt_on_arc(segment) {
            return Ok(false);
        }

        let next = usize::try_from(next_idx).map_err(|_| ShapeError::Undefined)?;
        Ok(self.arc_index(segment)? == self.shape_u(next)?.0)
    }

    /// `Arc( ArcIndex( aIndex ) )`: the `ssize_t` index converted to `size_t` (modular).
    fn arc_of(&self, index: u64) -> ShapeResult<&ShapeArc> {
        let arc = self.arc_index(index)?;
        self.arc(arc as u64)
    }

    /// `IsArcStart( size_t aIndex )`.
    pub fn is_arc_start(&self, index: u64) -> ShapeResult<bool> {
        if !self.is_arc_segment(index)? {
            // also does bound checking
            return Ok(false);
        }

        if self.is_shared_pt_impl(index) {
            return Ok(true);
        }

        let arc = self.arc_of(index)?;
        Ok(arc.get_p0() == self.point_at(index)?)
    }

    /// `IsArcEnd( size_t aIndex )`.
    pub fn is_arc_end(&self, index: u64) -> ShapeResult<bool> {
        let len = self.points.len() as u64;
        let mut prev_index = index.wrapping_sub(1);

        if index == 0 {
            prev_index = len.wrapping_sub(1);
        } else if index > len.wrapping_sub(1) {
            return Ok(false); // invalid index requested
        }

        if !self.is_arc_segment(prev_index)? {
            return Ok(false);
        }

        if self.is_shared_pt_impl(index) {
            return Ok(true);
        }

        let arc = self.arc_of(index)?;
        Ok(arc.get_p1() == self.point_at(index)?)
    }

    /// `Clone`: `new SHAPE_LINE_CHAIN( *this )`, the copy constructor (each arc copied by
    /// shape_arc.cpp's `SHAPE_ARC` copy constructor).
    pub fn clone_impl(&self) -> ShapeResult<ShapeLineChain> {
        ShapeLineChain::copy_of(self)
    }

    /// `CheckClearance( const VECTOR2I& aP, const int aDist )`.
    pub fn check_clearance(&self, p: Vector2I, dist: i32) -> ShapeResult<bool> {
        self.check_clearance_with(p, dist, &PINNED_LOG)
    }

    /// [`Self::check_clearance`] with `log` as the wx host of the `KiROUND`s it reaches.
    pub fn check_clearance_with(
        &self,
        p: Vector2I,
        dist: i32,
        log: &dyn KimathLog,
    ) -> ShapeResult<bool> {
        if self.point_count() == 0 {
            return Ok(false);
        } else if self.point_count() == 1 {
            // VECTOR2I::Distance( const VECTOR2L& ): the double norm, compared with the int
            // converted to double.
            return Ok(self.point_i(0)?.distance(wide(p))? <= f64::from(dist));
        }

        let mut i = 0;

        while i < self.segment_count() {
            let s = self.csegment(i)?;

            if s.a == p || s.b == p {
                return Ok(true);
            }

            if seg_distance(&s, p, log)? <= dist {
                return Ok(true);
            }

            i += 1;
        }

        Ok(false)
    }

    /// `SelfIntersecting`: the first pair of non-adjacent segments that touch or cross, by the
    /// points directly (arcs are not considered).
    pub fn self_intersecting(&self) -> ShapeResult<Option<Intersection>> {
        self.self_intersecting_with(&PINNED_LOG)
    }

    /// [`Self::self_intersecting`] with `log` as the wx host of the `KiROUND` in
    /// `SEG::Contains`.
    pub fn self_intersecting_with(&self, log: &dyn KimathLog) -> ShapeResult<Option<Intersection>> {
        let seg_count = self.segment_count();
        let pt_count = self.points.len() as i32;
        let closed = self.closed;

        if seg_count < 2 {
            return Ok(None);
        }

        // Index of the second endpoint of segment i, handling the closed-chain wrap.
        let end_idx = |i: i32| -> ShapeResult<i32> {
            let next = checked(i.checked_add(1))?;
            Ok(if next < pt_count { next } else { 0 })
        };

        for s1 in 0..seg_count {
            let a1 = self.point_i(s1)?;
            let b1 = self.point_i(end_idx(s1)?)?;

            // Expand by 2 to account for Contains() tolerance (SquaredDistance <= 3).
            let s1_min_x = checked(a1.x.min(b1.x).checked_sub(2))?;
            let s1_max_x = checked(a1.x.max(b1.x).checked_add(2))?;
            let s1_min_y = checked(a1.y.min(b1.y).checked_sub(2))?;
            let s1_max_y = checked(a1.y.max(b1.y).checked_add(2))?;

            for s2 in (s1 + 1)..seg_count {
                let a2 = self.point_i(s2)?;
                let b2 = self.point_i(end_idx(s2)?)?;

                let s2_min_x = a2.x.min(b2.x);
                let s2_max_x = a2.x.max(b2.x);

                if s1_max_x < s2_min_x || s2_max_x < s1_min_x {
                    continue;
                }

                let s2_min_y = a2.y.min(b2.y);
                let s2_max_y = a2.y.max(b2.y);

                if s1_max_y < s2_min_y || s2_max_y < s1_min_y {
                    continue;
                }

                let seg1 = Seg::with_index(a1, b1, s1);
                let found = |p: Vector2I| Intersection {
                    p,
                    index_our: s1,
                    index_their: s2,
                    ..Intersection::default()
                };

                if s1 + 1 != s2 && seg1.contains_point_with(a2, 3, log)? {
                    return Ok(Some(found(a2)));
                } else if seg1.contains_point_with(b2, 3, log)?
                    // for closed polylines, the ending point of the last segment == starting
                    // point of the first segment; this is a normal case, not self intersecting
                    && !(closed && s1 == 0 && s2 == seg_count - 1)
                {
                    return Ok(Some(found(b2)));
                } else if let Some(p) = seg1.intersect(&Seg::with_index(a2, b2, s2), true, false)? {
                    return Ok(Some(found(p)));
                }
            }
        }

        Ok(None)
    }

    /// `SelfIntersectingWithArcs`: the first pair of shapes (segments or arcs) that collide.
    pub fn self_intersecting_with_arcs(&self) -> ShapeResult<Option<Intersection>> {
        self.self_intersecting_with_arcs_with(&PINNED_LOG)
    }

    /// [`Self::self_intersecting_with_arcs`] with `log` as the wx host of the `KiROUND`s it
    /// reaches.
    pub fn self_intersecting_with_arcs_with(
        &self,
        log: &dyn KimathLog,
    ) -> ShapeResult<Option<Intersection>> {
        let points_close = |pt1: Vector2I, pt2: Vector2I| -> bool {
            // ( VECTOR2D( aPt1 ) - aPt2 ).SquaredEuclideanNorm() <= 2.0: exact differences of
            // integers, then x * x + y * y.
            let x = f64::from(pt1.x) - f64::from(pt2.x);
            let y = f64::from(pt1.y) - f64::from(pt2.y);
            x * x + y * y <= 2.0
        };

        let collide_arc_seg = |arc: &ShapeArc,
                               seg: &Seg,
                               clearance: i32,
                               location: &mut Vector2I|
         -> ShapeResult<bool> {
            let center = arc.get_center();
            // CIRCLE( const VECTOR2I&, int ): the double radius converted to int.
            let circle = Circle::with_center_radius(center, to_int(arc.get_radius())?);

            let candidate_pts = circle.intersect_seg_with(seg, log)?;

            for candidate in candidate_pts {
                // Skip shared points
                if arc.get_p1() == seg.a && points_close(candidate, seg.a) {
                    continue;
                }

                if seg.b == arc.get_p0() && points_close(candidate, seg.b) {
                    continue;
                }

                let collides =
                    arc.collide_point_impl(candidate, clearance, None, Some(&mut *location))?;

                if collides {
                    return Ok(true);
                }
            }

            Ok(false)
        };

        let collide_arc_arc =
            |arc1: &ShapeArc, arc2: &ShapeArc, location: &mut Vector2I| -> ShapeResult<bool> {
                let mut candidate_pts = Vec::new();

                arc1.intersect_arc(arc2, &mut candidate_pts)?;

                for candidate in candidate_pts {
                    // Skip shared points
                    if arc1.get_p1() == arc2.get_p0() && points_close(candidate, arc1.get_p1()) {
                        continue;
                    }

                    if arc2.get_p1() == arc1.get_p0() && points_close(candidate, arc2.get_p1()) {
                        continue;
                    }

                    *location = candidate;

                    return Ok(true);
                }

                Ok(false)
            };

        let collide_seg_seg = |s1: i32, s2: i32, is: &mut Intersection| -> ShapeResult<bool> {
            let seg1 = self.csegment(s1)?;
            let seg2 = self.csegment(s2)?;

            let s2a = seg2.a;
            let s2b = seg2.b;

            if s1 + 1 != s2 && seg1.contains_point_with(s2a, 3, log)? {
                is.index_our = s1;
                is.index_their = s2;
                is.p = s2a;
                return Ok(true);
            } else if seg1.contains_point_with(s2b, 3, log)?
                // for closed polylines, the ending point of the last segment == starting point
                // of the first segment; this is a normal case, not self intersecting case
                && !(self.closed && s1 == 0 && s2 == self.segment_count() - 1)
            {
                is.index_our = s1;
                is.index_their = s2;
                is.p = s2b;
                return Ok(true);
            } else if let Some(p) = seg1.intersect(&seg2, true, false)? {
                is.index_our = s1;
                is.index_their = s2;
                is.p = p;
                return Ok(true);
            }

            Ok(false)
        };

        let mut is = Intersection::default();

        let mut shape_cache: Vec<ShapeKey> = Vec::new();

        let mut si: i32 = 0;

        while si != -1 {
            // ArcIndex( si ): the int converted to size_t.
            let arci = self.arc_index(si as i64 as u64)?;

            let bbox = if arci == -1 {
                let seg = self.csegment(si)?;
                Box2IMinMax::segment(seg.a, seg.b)
            } else {
                Box2IMinMax::from_arc(self.arc(arci as u64)?)?
            };

            // SHAPE_KEY( int, int, ... ): the ssize_t arc index narrowed to int (modular).
            shape_cache.push(ShapeKey::new(si, arci as i32, bbox));
            si = next_shape(self, si)?;
        }

        for sk1 in 0..shape_cache.len() {
            for sk2 in (sk1 + 1)..shape_cache.len() {
                let mut loc = Vector2I::default();
                let k1 = *shape_cache.get(sk1).ok_or(ShapeError::Undefined)?;
                let k2 = *shape_cache.get(sk2).ok_or(ShapeError::Undefined)?;

                if !k1.bbox.intersects(&k2.bbox) {
                    continue;
                }

                if k1.arc_idx == -1 && k2.arc_idx == -1 {
                    if collide_seg_seg(k1.first_idx, k2.first_idx, &mut is)? {
                        return Ok(Some(is));
                    }
                } else if k1.arc_idx != -1 && k2.arc_idx == -1 {
                    let arc = self.arc(k1.arc_idx as i64 as u64)?;
                    if collide_arc_seg(arc, &self.csegment(k2.first_idx)?, 0, &mut loc)? {
                        is.index_our = k1.first_idx;
                        is.index_their = k2.first_idx;
                        is.p = loc;
                        return Ok(Some(is));
                    }
                } else if k1.arc_idx == -1 && k2.arc_idx != -1 {
                    let arc = self.arc(k2.arc_idx as i64 as u64)?;
                    if collide_arc_seg(arc, &self.csegment(k1.first_idx)?, 0, &mut loc)? {
                        is.index_our = k1.first_idx;
                        is.index_their = k2.first_idx;
                        is.p = loc;
                        return Ok(Some(is));
                    }
                } else if k1.arc_idx != -1 && k2.arc_idx != -1 {
                    let arc1 = self.arc(k1.arc_idx as i64 as u64)?;
                    let arc2 = self.arc(k2.arc_idx as i64 as u64)?;
                    if collide_arc_arc(arc1, arc2, &mut loc)? {
                        is.index_our = k1.first_idx;
                        is.index_their = k2.first_idx;
                        is.p = loc;
                        return Ok(Some(is));
                    }
                }
            }
        }

        Ok(None)
    }

    /// `NearestPoint( const VECTOR2I& aP, bool aAllowInternalShapePoints = true )`.
    pub fn nearest_point(
        &self,
        p: Vector2I,
        allow_internal_shape_points: bool,
    ) -> ShapeResult<Vector2I> {
        self.nearest_point_with(p, allow_internal_shape_points, &PINNED_LOG)
    }

    /// [`Self::nearest_point`] with `log` as the wx host of the `KiROUND`s it reaches.
    pub fn nearest_point_with(
        &self,
        p: Vector2I,
        allow_internal_shape_points: bool,
        log: &dyn KimathLog,
    ) -> ShapeResult<Vector2I> {
        if self.point_count() == 0 {
            // The only right answer here is "don't crash".
            return Ok(Vector2::new(0, 0));
        }

        let mut min_d = i32::MAX;
        let mut nearest: i32 = 0;

        let mut i = 0;

        while i < self.segment_count() {
            let d = seg_distance(&self.csegment(i)?, p, log)?;

            if d < min_d {
                min_d = d;
                nearest = i;
            }

            i += 1;
        }

        // Snap to arc end points if the closest found segment is part of an arc segment.
        if !allow_internal_shape_points
            && nearest > 0
            && nearest < self.point_count()
            && self.is_arc_segment(nearest as u64)?
        {
            let pt_to_seg_start = self.csegment(nearest)?.a.checked_sub(p)?;
            let pt_to_seg_end = self.csegment(nearest)?.b.checked_sub(p)?;

            if pt_to_seg_start.euclidean_norm()? > pt_to_seg_end.euclidean_norm()? {
                nearest += 1;
            }

            // Is this the start or end of an arc? If so, return it directly.
            if self.is_arc_start(nearest as u64)? || self.is_arc_end(nearest as u64)? {
                return self.point_i(nearest);
            }

            let nearest_arc = self.arc_of(nearest as u64)?;
            let pt_to_arc_start = nearest_arc.get_p0().checked_sub(p)?;
            let pt_to_arc_end = nearest_arc.get_p1().checked_sub(p)?;

            if pt_to_arc_start.euclidean_norm()? > pt_to_arc_end.euclidean_norm()? {
                return Ok(nearest_arc.get_p1());
            } else {
                return Ok(nearest_arc.get_p0());
            }
        }

        Ok(self.csegment(nearest)?.nearest_point_point(p)?)
    }

    /// `NearestPoint( const SEG& aSeg, int& dist )`: the vertex nearest to the segment's line.
    /// `dist` is left unchanged for an empty chain.
    pub fn nearest_point_seg(&self, seg: &Seg, dist: &mut i32) -> ShapeResult<Vector2I> {
        if self.point_count() == 0 {
            // The only right answer here is "don't crash".
            return Ok(Vector2::new(0, 0));
        }

        let mut nearest = 0;

        *dist = i32::MAX;

        for i in 0..self.point_count() {
            let d = seg.line_distance(self.cpoint(i)?, false)?;

            if d < *dist {
                *dist = d;
                nearest = i;
            }
        }

        self.cpoint(nearest)
    }

    /// `NearestSegment( const VECTOR2I& aP )`.
    pub fn nearest_segment(&self, p: Vector2I) -> ShapeResult<i32> {
        self.nearest_segment_with(p, &PINNED_LOG)
    }

    /// [`Self::nearest_segment`] with `log` as the wx host of the `KiROUND`s it reaches.
    pub fn nearest_segment_with(&self, p: Vector2I, log: &dyn KimathLog) -> ShapeResult<i32> {
        let mut min_d = i32::MAX;
        let mut nearest = 0;

        let mut i = 0;

        while i < self.segment_count() {
            let d = seg_distance(&self.csegment(i)?, p, log)?;

            if d < min_d {
                min_d = d;
                nearest = i;
            }

            i += 1;
        }

        Ok(nearest)
    }

    /// `Format( bool aCplusPlus = true )`: the points as C++ source; the flag is unused (the arcs
    /// are not written: "fixme: arcs").
    pub fn format(&self, _cplus_plus: bool) -> ShapeResult<String> {
        let mut ss = String::from("SHAPE_LINE_CHAIN( { ");

        for i in 0..self.point_count() {
            let p = self.point_i(i)?;
            ss.push_str(&format!("VECTOR2I( {}, {})", p.x, p.y));

            if i != self.point_count() - 1 {
                ss.push_str(", ");
            }
        }

        ss.push_str("}, ");
        ss.push_str(if self.closed { "true" } else { "false" });
        ss.push_str(" );");

        Ok(ss)
    }

    /// `CompareGeometry( const SHAPE_LINE_CHAIN& aOther, bool aCyclicalCompare = false,
    /// int aEpsilon = 0 )`.
    pub fn compare_geometry(
        &self,
        other: &ShapeLineChain,
        cyclical_compare: bool,
        epsilon: i32,
    ) -> ShapeResult<bool> {
        self.compare_geometry_with(other, cyclical_compare, epsilon, &PINNED_LOG)
    }

    /// [`Self::compare_geometry`] with `log` as the wx host of the `KiROUND`s it reaches.
    pub fn compare_geometry_with(
        &self,
        other: &ShapeLineChain,
        cyclical_compare: bool,
        epsilon: i32,
        log: &dyn KimathLog,
    ) -> ShapeResult<bool> {
        let mut a = ShapeLineChain::copy_of(self)?;
        let mut b = ShapeLineChain::copy_of(other)?;
        a.simplify_with(0, log)?;
        b.simplify_with(0, log)?;

        if a.points.len() != b.points.len() {
            return Ok(false);
        }

        if cyclical_compare {
            let mut a_verts = a.points.clone();
            let mut b_verts = b.points.clone();

            let a_c = centroid(&a_verts);
            let b_c = centroid(&b_verts);

            // sort by angle around centroid so that cyclic vertex order doesn't matter
            stl_sort(&mut a_verts, |p1, p2| angle_cmp(a_c, p1, p2));
            stl_sort(&mut b_verts, |p1, p2| angle_cmp(b_c, p1, p2));

            for (pa, pb) in a_verts.iter().zip(b_verts.iter()) {
                if abs_diff(pa.x, pb.x)? > epsilon || abs_diff(pa.y, pb.y)? > epsilon {
                    return Ok(false);
                }
            }
        } else {
            for i in 0..a.point_count() {
                if abs_diff(a.cpoint(i)?.x, b.cpoint(i)?.x)? > epsilon
                    || abs_diff(a.cpoint(i)?.y, b.cpoint(i)?.y)? > epsilon
                {
                    return Ok(false);
                }
            }
        }

        Ok(true)
    }

    /// `Intersects( const SHAPE_LINE_CHAIN& aChain )`: `Intersect( aChain, dummy ) != 0`.
    pub fn intersects_chain(&self, chain: &ShapeLineChain) -> ShapeResult<bool> {
        let mut dummy = Vec::new();
        Ok(intersect_chain(self, chain, &mut dummy)? != 0)
    }

    /// `Parse( std::stringstream& aStream )` (shape_line_chain.cpp:2635-2680): not ported yet.
    pub fn parse(&mut self, _stream: &str) -> ShapeResult<bool> {
        // UNPORTED(libs.kimath.src.geometry.shape_line_chain.application.ui.p002): SHAPE_LINE_CHAIN::Parse
        unported("SHAPE_LINE_CHAIN::Parse", UNIT)
    }

    /// `PointAlong( int aPathLength )`: the point at a distance along the chain.
    pub fn point_along(&self, path_length: i32) -> ShapeResult<Vector2I> {
        self.point_along_with(path_length, &PINNED_LOG)
    }

    /// [`Self::point_along`] with `log` as the wx host of the `KiROUND` in `VECTOR2::Resize`.
    pub fn point_along_with(&self, path_length: i32, log: &dyn KimathLog) -> ShapeResult<Vector2I> {
        let mut total: i32 = 0;

        if path_length == 0 {
            return self.cpoint(0);
        }

        let mut i = 0;

        while i < self.segment_count() {
            let s = self.csegment(i)?;
            let l = s.length()?;

            if checked(total.checked_add(l))? >= path_length {
                let d = s.b.checked_sub(s.a)?;
                let resized = d.resize_with(checked(path_length.checked_sub(total))?, log)?;
                return Ok(s.a.try_add(resized)?);
            }

            total = checked(total.checked_add(l))?;
            i += 1;
        }

        self.clast_point()
    }

    /// `Area( bool aAbsolute = true )`: the shoelace sum
    /// (https://www.mathopenref.com/coordpolygonarea2.html), 0 for an open chain.
    pub fn area(&self, absolute: bool) -> ShapeResult<f64> {
        if !self.closed {
            return Ok(0.0);
        }

        let mut area = 0.0f64;
        // `int size = m_points.size()`: modular.
        let size = self.points.len() as i32;
        let mut j = size.wrapping_sub(1);

        for i in 0..size {
            let pj = self.point_i(j)?;
            let pi = self.point_i(i)?;
            area += (f64::from(pj.x) + f64::from(pi.x)) * (f64::from(pj.y) - f64::from(pi.y));
            j = i;
        }

        if absolute {
            Ok((area * 0.5).abs()) // The result would be negative if points are anti-clockwise
        } else {
            Ok(-area * 0.5) // The result would be negative if points are anti-clockwise
        }
    }

    /// The duplicate-vertex pass shared by `RemoveDuplicatePoints` and `Simplify2`'s stage 1,
    /// with `np` the point count it compares against.
    fn unique_points(&self, np: i32) -> ShapeResult<UniquePoints> {
        let mut pts_unique = Vec::new();
        let mut shapes_unique = Vec::new();
        let mut i = 0;

        while i < np {
            let mut j = checked(i.checked_add(1))?;

            // We can eliminate duplicate vertices as long as they are part of the same shape, OR
            // if one of them is part of a shape and one is not.
            while j < np
                && self.point_i(i)? == self.point_i(j)?
                && (self.shape_i(i)? == self.shape_i(j)?
                    || self.shape_i(i)? == SHAPES_ARE_PT
                    || self.shape_i(j)? == SHAPES_ARE_PT)
            {
                j += 1;
            }

            let mut shape_to_keep = self.shape_i(i)?;

            if shape_to_keep == SHAPES_ARE_PT {
                shape_to_keep = self.shape_i(j - 1)?;
            }

            pts_unique.push(self.cpoint(i)?);
            shapes_unique.push(shape_to_keep);

            i = j;
        }

        Ok((pts_unique, shapes_unique))
    }

    /// `RemoveDuplicatePoints`.
    pub fn remove_duplicate_points(&mut self) -> ShapeResult<()> {
        // Always try to keep at least 2 points otherwise, we're not really a line
        if self.point_count() < 3 {
            return Ok(());
        } else if self.point_count() == 3 {
            if self.point_i(0)? == self.point_i(1)? || self.point_i(1)? == self.point_i(2)? {
                self.remove(1)?;
            }

            return Ok(());
        }

        // `while( i < PointCount() )`: the count does not change during the pass.
        let (pts_unique, shapes_unique) = self.unique_points(self.point_count())?;

        self.points.clear();
        self.shapes.clear();

        for (p0, shape) in pts_unique.into_iter().zip(shapes_unique) {
            self.points.push(p0);
            self.shapes.push(shape);
        }

        Ok(())
    }

    /// `Simplify( int aTolerance = 0 )`: removes intermediate plain points within the tolerance
    /// of the segment that would replace them.
    pub fn simplify(&mut self, tolerance: i32) -> ShapeResult<()> {
        self.simplify_with(tolerance, &PINNED_LOG)
    }

    /// [`Self::simplify`] with `log` as the wx host of the `KiROUND` in `TestSegmentHit`.
    pub fn simplify_with(&mut self, tolerance: i32, log: &dyn KimathLog) -> ShapeResult<()> {
        if self.point_count() < 3 {
            return Ok(());
        }

        let n = self.points.len();
        let point = |i: usize| self.points.get(i).copied().ok_or(ShapeError::Undefined);

        let mut new_points: Vec<Vector2I> = Vec::new();
        let mut new_shapes: Vec<(i64, i64)> = Vec::new();

        let mut start_idx = 0usize;

        while start_idx < n {
            new_points.push(point(start_idx)?);
            new_shapes.push(self.shape_u(start_idx)?);

            // If the line is not closed, we need at least 3 points before simplifying
            if !self.closed && start_idx == n - 2 {
                break;
            }

            // Initialize the end index to be two points ahead of start
            let mut end_idx = (start_idx + 2) % n;
            let mut can_simplify = true;

            while can_simplify && end_idx != start_idx && (end_idx > start_idx || self.closed) {
                // Test all points between start_idx and end_idx
                let mut test_idx = (start_idx + 1) % n;

                while test_idx != end_idx {
                    // Only intermediate test points must be regular points (not arcs). Allow
                    // start or end to be arc endpoints so collinear segments adjacent to arcs can
                    // still be simplified while preserving arcs.
                    if self.shape_u(test_idx)?.0 != SHAPE_IS_PT {
                        can_simplify = false;
                        break;
                    }

                    // Test if the point is within the allowed error
                    if !test_segment_hit_with(
                        point(test_idx)?,
                        point(start_idx)?,
                        point(end_idx)?,
                        tolerance,
                        log,
                    )
                    .map_err(trigo)?
                    {
                        can_simplify = false;
                        break;
                    }

                    test_idx = (test_idx + 1) % n;
                }

                if can_simplify {
                    // If we can simplify, move end_idx one further
                    end_idx = (end_idx + 1) % n;
                }
            }

            // If we couldn't simplify at all, move to the next point
            if end_idx == (start_idx + 2) % n {
                start_idx += 1;
            } else {
                // Otherwise, jump to the last point we could include in the simplification
                let new_start_idx = (end_idx + n - 1) % n;

                // If we looped all the way around, we're done
                if new_start_idx <= start_idx {
                    break;
                }

                start_idx = new_start_idx;
            }
        }

        let back_point = *self.points.last().ok_or(ShapeError::Undefined)?;

        // If we have only one point, we need to add a second point to make a line
        if new_points.len() == 1 {
            new_points.push(back_point);
            new_shapes.push(*self.shapes.last().ok_or(ShapeError::Undefined)?);
        }

        // If we are not closed, then the start and end points of the original line need to be
        // the start and end points of the new line.
        if !self.closed && Some(&back_point) != new_points.last() {
            new_points.push(back_point);
            new_shapes.push(*self.shapes.last().ok_or(ShapeError::Undefined)?);
        }

        self.points = new_points;
        self.shapes = new_shapes;
        Ok(())
    }

    /// `Split( const VECTOR2I& aStart, const VECTOR2I& aEnd, SHAPE_LINE_CHAIN& aPre,
    /// SHAPE_LINE_CHAIN& aMid, SHAPE_LINE_CHAIN& aPost )`.
    pub fn split_into(
        &self,
        start: Vector2I,
        end: Vector2I,
        pre: &mut ShapeLineChain,
        mid: &mut ShapeLineChain,
        post: &mut ShapeLineChain,
    ) -> ShapeResult<()> {
        self.split_into_with(start, end, pre, mid, post, &PINNED_LOG)
    }

    /// [`Self::split_into`] with `log` as the wx host of the `KiROUND`s it reaches.
    pub fn split_into_with(
        &self,
        start: Vector2I,
        end: Vector2I,
        pre: &mut ShapeLineChain,
        mid: &mut ShapeLineChain,
        post: &mut ShapeLineChain,
        log: &dyn KimathLog,
    ) -> ShapeResult<()> {
        let cp = end;

        let n = self.nearest_point_with(cp, false, log)?;
        let m = self.nearest_point_with(start, false, log)?;

        let mut l = ShapeLineChain::copy_of(self)?;
        split_at(&mut l, n, true)?;
        split_at(&mut l, m, true)?;

        let mut i_start = find(&l, m, 0)?;
        let mut i_end = find(&l, n, 0)?;

        if i_start > i_end {
            let reversed = reverse(&l)?;
            l.assign_from(&reversed)?;
            i_start = find(&l, m, 0)?;
            i_end = find(&l, n, 0)?;
        }

        pre.assign_from(&slice(&l, 0, i_start)?)?;
        post.assign_from(&slice(&l, i_end, -1)?)?;
        mid.assign_from(&slice(&l, i_start, i_end)?)?;
        Ok(())
    }

    /// `Simplify2( bool aRemoveColinear = true )`: removes duplicate vertices, then (optionally)
    /// collinear plain points. The C++ returns `*this`.
    pub fn simplify2(&mut self, remove_colinear: bool) -> ShapeResult<()> {
        // Always try to keep at least 2 points otherwise, we're not really a line
        if self.point_count() < 3 {
            return Ok(());
        } else if self.point_count() == 3 {
            if self.point_i(0)? == self.point_i(1)? || self.point_i(1)? == self.point_i(2)? {
                self.remove(1)?;
            }

            return Ok(());
        }

        // stage 1: eliminate duplicate vertices
        let np = self.point_count();
        let (pts_unique, shapes_unique) = self.unique_points(np)?;

        self.points.clear();
        self.shapes.clear();
        // `np = pts_unique.size()`: modular, and never more than the original count.
        let np = pts_unique.len() as i32;
        let pt = |i: i32| -> ShapeResult<Vector2I> {
            let i = usize::try_from(i).map_err(|_| ShapeError::Undefined)?;
            pts_unique.get(i).copied().ok_or(ShapeError::Undefined)
        };
        let shape = |i: i32| -> ShapeResult<(i64, i64)> {
            let i = usize::try_from(i).map_err(|_| ShapeError::Undefined)?;
            shapes_unique.get(i).copied().ok_or(ShapeError::Undefined)
        };

        let mut i = 0;

        // stage 2: eliminate colinear segments
        while i < np - 2 {
            let p0 = pt(i)?;
            let mut n = i;

            if remove_colinear && shape(i)? == SHAPES_ARE_PT && shape(i + 1)? == SHAPES_ARE_PT {
                while n < np - 2
                    && (Seg::new(p0, pt(n + 2)?).line_distance(pt(n + 1)?, false)? <= 1
                        || Seg::new(p0, pt(n + 2)?).collinear(&Seg::new(p0, pt(n + 1)?))?)
                {
                    n += 1;
                }
            }

            self.points.push(p0);
            self.shapes.push(shape(i)?);

            if n > i {
                i = n;
            }

            if n == np - 2 {
                self.points.push(pt(np - 1)?);
                self.shapes.push(shape(np - 1)?);
                return Ok(());
            }

            i += 1;
        }

        if np > 1 {
            self.points.push(pt(np - 2)?);
            self.shapes.push(shape(np - 2)?);
        }

        self.points.push(pt(np - 1)?);
        self.shapes.push(shape(np - 1)?);

        Ok(())
    }

    /// `OffsetLine( int aAmount, CORNER_STRATEGY aCornerStrategy, int aMaxError,
    /// SHAPE_LINE_CHAIN& aLeft, SHAPE_LINE_CHAIN& aRight, bool aSimplify = false )`.
    /// `CORNER_STRATEGY` is an `enum class` (underlying `int`), so it is passed as its value: every
    /// `int` is a valid value.
    pub fn offset_line(
        &self,
        amount: i32,
        corner_strategy: i32,
        max_error: i32,
        left: &mut ShapeLineChain,
        right: &mut ShapeLineChain,
        simplify: bool,
    ) -> ShapeResult<bool> {
        if self.point_count() < 2 {
            return Ok(false);
        }

        let mut poly = ShapePolySet::new();
        offset_line_chain(
            &mut poly,
            self,
            amount,
            corner_strategy,
            max_error,
            simplify,
        )?;

        if poly.outline_count() != 1 {
            return Ok(false);
        }

        if poly.coutline(0).map_err(poly_set_error)?.point_count() < 3 {
            return Ok(false);
        }

        if has_holes(&poly)? {
            return Ok(false);
        }

        let outline = ShapeLineChain::copy_of(poly.coutline(0).map_err(poly_set_error)?)?;
        self.offset_line_outline(outline, left, right)
    }

    /// The `OffsetLine` continuation from `SHAPE_LINE_CHAIN outline = poly.COutline( 0 );`, with
    /// `outline` that copy.
    fn offset_line_outline(
        &self,
        mut outline: ShapeLineChain,
        left: &mut ShapeLineChain,
        right: &mut ShapeLineChain,
    ) -> ShapeResult<bool> {
        wx_assert(outline.is_closed(), &WX_ASSERT_OFFSET_CLOSED)?;

        let start = self.cpoint(0)?;
        let end = self.clast_point()?;

        split_at(&mut outline, start, true)?;
        split_at(&mut outline, end, true)?;

        let id_a = find(&outline, start, 0)?;
        let id_b = find(&outline, end, 0)?;

        if id_a == -1 || id_b == -1 {
            return Ok(false);
        }

        left.clear();
        right.clear();

        let mut i = id_a;
        loop {
            left.append(outline.cpoint(i)?, false)?;

            i = checked(checked(i.checked_add(1))?.checked_rem(outline.point_count()))?;

            if i == id_b {
                left.append(outline.cpoint(i)?, false)?;
                break;
            }

            if i == id_a {
                return Ok(false);
            }
        }

        if left.point_count() < 2 {
            return Ok(false);
        }

        let mut i = id_b;
        loop {
            right.append(outline.cpoint(i)?, false)?;

            i = checked(checked(i.checked_add(1))?.checked_rem(outline.point_count()))?;

            if i == id_a {
                right.append(outline.cpoint(i)?, false)?;
                break;
            }

            if i == id_b {
                return Ok(false);
            }
        }

        if right.point_count() < 2 {
            return Ok(false);
        }

        if left.cpoint(0)? != start {
            let reversed = reverse(left)?;
            left.assign_from(&reversed)?;
            wx_assert(left.cpoint(0)? == start, &WX_ASSERT_OFFSET_LEFT)?;
        }

        if right.cpoint(0)? != start {
            let reversed = reverse(right)?;
            right.assign_from(&reversed)?;
            wx_assert(right.cpoint(0)? == start, &WX_ASSERT_OFFSET_RIGHT)?;
        }

        let base = Seg::new(self.cpoint(0)?, self.cpoint(1)?);
        let side_left = base.side(left.cpoint(1)?)?;
        let side_right = base.side(right.cpoint(1)?)?;

        if side_left == 0 || side_right == 0 {
            return Ok(false);
        }

        if side_left == side_right {
            return Ok(false);
        }

        if side_left > 0 && side_right < 0 {
            core::mem::swap(left, right);
        }

        if left.point_count() < 4 {
            return Ok(false);
        }

        if right.point_count() < 4 {
            return Ok(false);
        }

        left.remove(0)?;
        left.remove(left.point_count() - 1)?;

        right.remove(0)?;
        right.remove(right.point_count() - 1)?;

        Ok(true)
    }

    /// `TransformToPolygon( SHAPE_POLY_SET& aBuffer, int aError, ERROR_LOC aErrorLoc )`:
    /// `aBuffer.AddOutline( *this )`; the error and its location are unused. The chain's
    /// [`ShapeLineChainBase::transform_to_polygon`] override calls this body, so a call through
    /// the trait defers exactly as this one does; the trait default is the base's empty body.
    pub fn transform_to_polygon_impl(
        &self,
        buffer: &mut ShapePolySet,
        _error: i32,
        _error_loc: crate::approximation::ErrorLoc,
    ) -> ShapeResult<()> {
        poly_set_add_outline(buffer, self)?;
        Ok(())
    }

    /// `Clone` as the `SHAPE*` the virtual call returns.
    pub fn clone_shape_impl(&self) -> ShapeResult<Option<Box<dyn Shape>>> {
        Ok(Some(Box::new(self.clone_impl()?)))
    }
}

// std::sort (libstdc++, GCC 13.3) ------------------------------------------------------------------

/// libstdc++'s `_S_threshold`.
const SORT_THRESHOLD: usize = 16;

/// `std::sort( first, last, comp )` exactly as libstdc++ 13 performs it (introsort with a
/// median-of-three pivot moved to the front, an unguarded partition, a heap sort below the depth
/// limit, and a final insertion sort), so elements the comparator finds equivalent end in the
/// same order. `comp` must be a strict weak ordering, as the C++ requires.
pub(crate) fn stl_sort<T: Copy, F: FnMut(&T, &T) -> bool>(v: &mut [T], mut comp: F) {
    let result = try_stl_sort(v, |a, b| Ok::<_, core::convert::Infallible>(comp(a, b)));
    match result {
        Ok(()) => (),
        Err(never) => match never {},
    }
}

/// The same libstdc++ ordering, stopping at the first failed comparison. No key scratch
/// allocation or extra comparator invocation is introduced (a singleton invokes none).
pub(crate) fn try_stl_sort<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    mut comp: F,
) -> Result<(), E> {
    let n = v.len();
    if n != 0 {
        // __lg( n ) * 2.
        let depth_limit = (usize::BITS - 1 - n.leading_zeros()) as usize * 2;
        introsort_loop(v, 0, n, depth_limit, &mut comp)?;
        final_insertion_sort(v, 0, n, &mut comp)?;
    }
    Ok(())
}

fn introsort_loop<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    mut last: usize,
    mut depth_limit: usize,
    comp: &mut F,
) -> Result<(), E> {
    while last - first > SORT_THRESHOLD {
        if depth_limit == 0 {
            // std::__partial_sort( first, last, last ): __heap_select then __sort_heap.
            make_heap(v, first, last, comp)?;
            sort_heap(v, first, last, comp)?;
            return Ok(());
        }
        depth_limit -= 1;
        let cut = unguarded_partition_pivot(v, first, last, comp)?;
        introsort_loop(v, cut, last, depth_limit, comp)?;
        last = cut;
    }
    Ok(())
}

fn move_median_to_first<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    result: usize,
    a: usize,
    b: usize,
    c: usize,
    comp: &mut F,
) -> Result<(), E> {
    if comp(&v[a], &v[b])? {
        if comp(&v[b], &v[c])? {
            v.swap(result, b);
        } else if comp(&v[a], &v[c])? {
            v.swap(result, c);
        } else {
            v.swap(result, a);
        }
    } else if comp(&v[a], &v[c])? {
        v.swap(result, a);
    } else if comp(&v[b], &v[c])? {
        v.swap(result, c);
    } else {
        v.swap(result, b);
    }
    Ok(())
}

fn unguarded_partition<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    mut first: usize,
    mut last: usize,
    pivot: usize,
    comp: &mut F,
) -> Result<usize, E> {
    loop {
        while comp(&v[first], &v[pivot])? {
            first += 1;
        }
        last -= 1;
        while comp(&v[pivot], &v[last])? {
            last -= 1;
        }
        if first >= last {
            return Ok(first);
        }
        v.swap(first, last);
        first += 1;
    }
}

fn unguarded_partition_pivot<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    last: usize,
    comp: &mut F,
) -> Result<usize, E> {
    let mid = first + (last - first) / 2;
    move_median_to_first(v, first, first + 1, mid, last - 1, comp)?;
    unguarded_partition(v, first + 1, last, first, comp)
}

fn unguarded_linear_insert<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    mut last: usize,
    comp: &mut F,
) -> Result<(), E> {
    let val = v[last];
    let mut next = last - 1;
    while comp(&val, &v[next])? {
        v[last] = v[next];
        last = next;
        next -= 1;
    }
    v[last] = val;
    Ok(())
}

fn insertion_sort<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    last: usize,
    comp: &mut F,
) -> Result<(), E> {
    if first == last {
        return Ok(());
    }
    for i in (first + 1)..last {
        if comp(&v[i], &v[first])? {
            let val = v[i];
            v.copy_within(first..i, first + 1);
            v[first] = val;
        } else {
            unguarded_linear_insert(v, i, comp)?;
        }
    }
    Ok(())
}

fn final_insertion_sort<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    last: usize,
    comp: &mut F,
) -> Result<(), E> {
    if last - first > SORT_THRESHOLD {
        insertion_sort(v, first, first + SORT_THRESHOLD, comp)?;
        for i in (first + SORT_THRESHOLD)..last {
            unguarded_linear_insert(v, i, comp)?;
        }
    } else {
        insertion_sort(v, first, last, comp)?;
    }
    Ok(())
}

fn push_heap<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    mut hole: usize,
    top: usize,
    value: T,
    comp: &mut F,
) -> Result<(), E> {
    let mut parent = hole.wrapping_sub(1) / 2;
    while hole > top && comp(&v[first + parent], &value)? {
        v[first + hole] = v[first + parent];
        hole = parent;
        parent = hole.wrapping_sub(1) / 2;
    }
    v[first + hole] = value;
    Ok(())
}

fn adjust_heap<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    mut hole: usize,
    len: usize,
    value: T,
    comp: &mut F,
) -> Result<(), E> {
    let top = hole;
    let mut second_child = hole;
    while second_child < len.saturating_sub(1) / 2 {
        second_child = 2 * (second_child + 1);
        if comp(&v[first + second_child], &v[first + second_child - 1])? {
            second_child -= 1;
        }
        v[first + hole] = v[first + second_child];
        hole = second_child;
    }
    if len & 1 == 0 && second_child == (len - 2) / 2 {
        second_child = 2 * (second_child + 1);
        v[first + hole] = v[first + second_child - 1];
        hole = second_child - 1;
    }
    push_heap(v, first, hole, top, value, comp)?;
    Ok(())
}

fn make_heap<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    last: usize,
    comp: &mut F,
) -> Result<(), E> {
    let len = last - first;
    if len < 2 {
        return Ok(());
    }
    let mut parent = (len - 2) / 2;
    loop {
        let value = v[first + parent];
        adjust_heap(v, first, parent, len, value, comp)?;
        if parent == 0 {
            return Ok(());
        }
        parent -= 1;
    }
}

fn sort_heap<T: Copy, E, F: FnMut(&T, &T) -> Result<bool, E>>(
    v: &mut [T],
    first: usize,
    mut last: usize,
    comp: &mut F,
) -> Result<(), E> {
    while last - first > 1 {
        last -= 1;
        // __pop_heap( first, last, last ).
        let value = v[last];
        v[last] = v[first];
        adjust_heap(v, first, 0, last - first, value, comp)?;
    }
    Ok(())
}
