// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/shape_line_chain.cpp.
// Copyright (C) 2013-2017 CERN, author Tomasz Wlostowski.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The out-of-line `SHAPE_LINE_CHAIN` and `SHAPE_LINE_CHAIN_BASE` members of
//! libs/kimath/src/geometry/shape_line_chain.cpp lines 1 to 2027 at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, owned by
//! `libs.kimath.src.geometry.shape_line_chain.application.ui.p001`.
//!
//! Every body of the record is a method of [`ShapeLineChain`] (shape_line_chain.h's line chain,
//! [`crate::shape_line_chain`]), a free function over [`ShapeLineChainBase`] (the
//! `SHAPE_LINE_CHAIN_BASE` bodies: `Collide` and `SquaredDistance`), or the file-scope
//! [`CompareOriginDistanceSquared`] and [`get_arc_polygonization_max_error`], in the C++ evaluation
//! order. The `SHAPE_LINE_CHAIN_BASE` bodies call `PointInside` through the virtual
//! [`ShapeLineChainBase::point_inside_with`], which reaches `SHAPE_LINE_CHAIN`'s override (this
//! file's [`ShapeLineChain::point_inside_chain_with`]) on a chain and the base body on a `TRI`.
//!
//! Callees are the accepted ports: shape_line_chain.h (p004) and shape_line_chain.cpp p002
//! (`IsSharedPt`, `IsArcStart`, `Area`, `PointOnEdge`, ...), `SEG`, `SHAPE_ARC`
//! (`ConstructFromStartEndCenter`, `Collide`, `ConvertToPolyline`, `Rotate`, `Mirror`, `Reverse`,
//! `GetLength`), `RotatePoint`, `rescale`, `KiROUND`, `BOX2I` and `BOX2I_MINMAX`. Their own typed
//! deferrals propagate (`ConvertToPolyline` defers at `GetArcToSegmentCount` once an arc needs more
//! than one segment; a `KiROUND` overflow log defers at the production `kimathLogOverflow`).
//!
//! The wx assertion handler a failed `wxCHECK` / `wxASSERT` calls is a host effect: each body has
//! a `*_with` variant taking a [`SlcHost`], whose [`SlcHost::on_assert`] receives the arguments of
//! the `wxOnAssert` call ([`WxAssert`]); the body continues (with the `wxCHECK` fallback) only when
//! the host returns. The production host [`ProductionHost`] defers there (no unit ports the wx
//! handler; the macro expansion is this unit's body, so the deferral names this unit) and uses
//! [`PINNED_LOG`] for `KiROUND`. The `assert()`s are empty: the reference build defines `NDEBUG`.
//!
//! Undefined C++ evaluations (signed overflow, an index outside a vector, a range insertion or
//! erasure outside a vector, a floating-to-integer conversion out of range, and in
//! `Insert( size_t, const SHAPE_ARC&, int )` the iteration past `m_shapes.rend()` that any vertex
//! but 0 reaches) are refused with [`ShapeError::Undefined`] at the first such operation, after
//! every mutation the C++ makes before it.
//!
//! `m_arcs.capacity()` is kept as libstdc++ 13 grows it (`_M_check_len`: the size plus the larger of
//! the size and the insertion count), because the header unit's copy assignment observes it.
use crate::box2::{Box2I, Box2IMinMax};
use crate::eda_angle::EdaAngle;
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::mirror::FlipDirection;
use crate::seg::{Ecoord, Seg};
use crate::shape::{unported, Shape, ShapeError, ShapeLineChainBase, ShapeResult};
use crate::shape_arc::ShapeArc;
use crate::shape_line_chain::{
    ClipperZValue, Intersection, ShapeLineChain, SHAPES_ARE_PT, SHAPE_IS_PT,
    SHAPE_LINE_CHAIN_P001_UNIT,
};
use crate::shape_line_chain_source::{edge_containing_point_base_with, stl_sort, WxAssert};
use crate::trigo::TrigoError;
use crate::trigo_header;
use crate::util;
use crate::vector::{Vector2I, Vector2L};

/// This unit.
pub const UNIT: &str = SHAPE_LINE_CHAIN_P001_UNIT;

/// The upstream symbol of the assertion handler a failed `wxCHECK` or `wxASSERT` calls.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// `VECTOR2I::ECOORD_MAX`.
const ECOORD_MAX: Ecoord = i64::MAX;

const fn site(
    line: u32,
    function: &'static str,
    condition: &'static str,
    message: Option<&'static str>,
) -> WxAssert {
    WxAssert {
        line,
        function,
        condition,
        message,
    }
}

/// shape_line_chain.cpp:149, `wxASSERT` in the Clipper2 path constructor.
pub const WX_ASSERT_CLIPPER_SIZES: WxAssert = site(
    149,
    "SHAPE_LINE_CHAIN",
    "m_shapes.size() == m_points.size()",
    None,
);
/// shape_line_chain.cpp:193, `wxCHECK` in `fixIndicesRotation`.
pub const WX_CHECK_FIX_INDICES: WxAssert = site(
    193,
    "fixIndicesRotation",
    "m_shapes.size() == m_points.size()",
    None,
);
/// shape_line_chain.cpp:278, `wxCHECK_MSG` in `amendArc`.
pub const WX_CHECK_AMEND_ARC: WxAssert = site(
    278,
    "amendArc",
    "aArcIndex < m_arcs.size()",
    Some("Invalid arc index requested."),
);
/// shape_line_chain.cpp:303, `wxCHECK_MSG` in `splitArc`.
pub const WX_CHECK_SPLIT_ARC: WxAssert = site(
    303,
    "splitArc",
    "aPtIndex < static_cast<ssize_t>( m_shapes.size() )",
    Some("Invalid point index requested."),
);
/// shape_line_chain.cpp:486, `wxASSERT_MSG` in `Collide( const VECTOR2I&, ... )`.
pub const WX_ASSERT_COLLIDE_POINT_WIDTH: WxAssert = site(
    486,
    "Collide",
    "arc.GetWidth() == 0",
    Some("Invalid arc width - should be zero"),
);
/// shape_line_chain.cpp:883, `wxASSERT_MSG` in `Collide( const SEG&, ... )`.
pub const WX_ASSERT_COLLIDE_SEG_WIDTH: WxAssert = site(
    883,
    "Collide",
    "arc.GetWidth() == 0",
    Some("Invalid arc width - should be zero"),
);
/// shape_line_chain.cpp:1020, `wxASSERT` in `Replace( int, int, const SHAPE_LINE_CHAIN& )`.
pub const WX_ASSERT_REPLACE_ORDER: WxAssert =
    site(1020, "Replace", "aStartIndex <= aEndIndex", None);
/// shape_line_chain.cpp:1021, `wxASSERT` in `Replace( int, int, const SHAPE_LINE_CHAIN& )`.
pub const WX_ASSERT_REPLACE_END: WxAssert = site(
    1021,
    "Replace",
    "aEndIndex < static_cast<int>( m_points.size() )",
    None,
);
/// shape_line_chain.cpp:1082, `wxCHECK` in `Remove( int, int )`.
pub const WX_CHECK_REMOVE: WxAssert =
    site(1082, "Remove", "m_shapes.size() == m_points.size()", None);
/// shape_line_chain.cpp:1274, `wxCHECK2_MSG` in `ShapeCount`.
pub const WX_CHECK_SHAPE_COUNT: WxAssert = site(
    1274,
    "ShapeCount",
    "m_points.size() == m_shapes.size()",
    Some("Invalid chain!"),
);
/// shape_line_chain.cpp:1295, `wxCHECK` in `Segment`.
pub const WX_CHECK_SEGMENT: WxAssert =
    site(1295, "Segment", "aIndex < segCount && aIndex >= 0", None);
/// shape_line_chain.cpp:1338, `wxCHECK2_MSG` in `NextShape`.
pub const WX_CHECK_NEXT_SHAPE: WxAssert = site(
    1338,
    "NextShape",
    "m_shapes[aPointIndex].first != SHAPE_IS_PT",
    Some("malformed chain!"),
);
/// shape_line_chain.cpp:1432, the first `wxCHECK` of `Slice`.
pub const WX_CHECK_SLICE_START: WxAssert = site(1432, "Slice", "aStartIndex >= 0", None);
/// shape_line_chain.cpp:1433.
pub const WX_CHECK_SLICE_END: WxAssert = site(1433, "Slice", "aEndIndex >= 0", None);
/// shape_line_chain.cpp:1434.
pub const WX_CHECK_SLICE_START_COUNT: WxAssert =
    site(1434, "Slice", "aStartIndex < PointCount()", None);
/// shape_line_chain.cpp:1435.
pub const WX_CHECK_SLICE_END_COUNT: WxAssert =
    site(1435, "Slice", "aEndIndex < PointCount()", None);
/// shape_line_chain.cpp:1436.
pub const WX_CHECK_SLICE_ORDER: WxAssert = site(1436, "Slice", "aEndIndex >= aStartIndex", None);
/// shape_line_chain.cpp:1533, `wxASSERT_MSG` in `Slice`.
pub const WX_ASSERT_SLICE_ARC: WxAssert = site(
    1533,
    "Slice",
    "!IsArcSegment( i )",
    Some("Still on an arc segment, we missed something..."),
);
/// shape_line_chain.cpp:1545, `wxASSERT` in `Slice`.
pub const WX_ASSERT_SLICE_SIZES: WxAssert = site(
    1545,
    "Slice",
    "rv.m_points.size() == rv.m_shapes.size()",
    None,
);
/// shape_line_chain.cpp:1648, `wxCHECK` in `Insert( size_t, const VECTOR2I& )`.
pub const WX_CHECK_INSERT_POINT: WxAssert = site(1648, "Insert", "aVertex < m_points.size()", None);
/// shape_line_chain.cpp:1669, `wxCHECK` in `Insert( size_t, const SHAPE_ARC&, int )`.
pub const WX_CHECK_INSERT_ARC: WxAssert = site(1669, "Insert", "aVertex < m_points.size()", None);

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the macro's
/// expansion is this unit's own body, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> ShapeResult<()> {
    // UNPORTED(libs.kimath.src.geometry.shape_line_chain.application.ui.p001): wxOnAssert
    unported(WX_ON_ASSERT, UNIT)
}

/// The host effects of this file: the wx log of a `KiROUND` overflow and the wx assertion
/// handler.
pub trait SlcHost {
    /// The wx host of the `KiROUND`s the bodies reach.
    fn log(&self) -> &dyn KimathLog;
    /// `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, #cond, msg )`: `Ok` when the handler
    /// returned.
    fn on_assert(&mut self, assert: &WxAssert) -> ShapeResult<()>;
}

/// The production host: [`PINNED_LOG`] and the deferred [`deferred_assert`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ProductionHost;

impl SlcHost for ProductionHost {
    fn log(&self) -> &dyn KimathLog {
        &PINNED_LOG
    }

    fn on_assert(&mut self, assert: &WxAssert) -> ShapeResult<()> {
        deferred_assert(assert)
    }
}

/// `wxASSERT( cond )` / `wxASSERT_MSG`: the handler is called only when the condition fails.
fn wx_assert(host: &mut dyn SlcHost, condition: bool, assert: &WxAssert) -> ShapeResult<()> {
    if condition {
        Ok(())
    } else {
        host.on_assert(assert)
    }
}

fn checked<T>(value: Option<T>) -> ShapeResult<T> {
    value.ok_or(ShapeError::Undefined)
}

fn trigo(error: TrigoError) -> ShapeError {
    match error {
        TrigoError::Unported { upstream, unit } => ShapeError::Unported { upstream, unit },
        TrigoError::Undefined => ShapeError::Undefined,
    }
}

/// A signed index into a vector of `len` elements (`operator[]` converts it to `size_t`):
/// undefined when negative or past the end.
fn index(i: i64, len: usize) -> ShapeResult<usize> {
    usize::try_from(i)
        .ok()
        .filter(|i| *i < len)
        .ok_or(ShapeError::Undefined)
}

/// An unsigned index into a vector of `len` elements.
fn uindex(i: u64, len: usize) -> ShapeResult<usize> {
    usize::try_from(i)
        .ok()
        .filter(|i| *i < len)
        .ok_or(ShapeError::Undefined)
}

/// `begin() + n` as an insertion or erasure position: undefined outside `[0, len]`.
fn position(n: i64, len: usize) -> ShapeResult<usize> {
    usize::try_from(n)
        .ok()
        .filter(|n| *n <= len)
        .ok_or(ShapeError::Undefined)
}

/// The implicit `double -> int` conversion: truncation, undefined for a NaN or outside `int`.
/// An int count passed to a C++ vector size parameter. A negative count converts to a
/// size_t beyond vector::max_size(), throwing a defined length/resource exception.
fn allocation_size(value: i32) -> ShapeResult<usize> {
    usize::try_from(value).map_err(|_| ShapeError::Allocation)
}

fn to_int(value: f64) -> ShapeResult<i32> {
    let t = value.trunc();
    if t.is_nan() || !(-2_147_483_648.0..2_147_483_648.0).contains(&t) {
        return Err(ShapeError::Undefined);
    }
    Ok(t as i32)
}

/// The implicit `double -> long long` conversion: truncation, undefined for a NaN or outside the
/// range.
fn to_i64(value: f64) -> ShapeResult<i64> {
    let t = value.trunc();
    if t.is_nan() || !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&t) {
        return Err(ShapeError::Undefined);
    }
    Ok(t as i64)
}

/// `SEG::Distance( const VECTOR2I& aP )` (seg.cpp): `int( isqrt( SquaredDistance( aP ) ) )`, the
/// `int64_t -> int` conversion modular, with `log` as the wx host of the `KiROUND` in
/// `SquaredDistance`.
fn seg_distance(seg: &Seg, p: Vector2I, log: &dyn KimathLog) -> ShapeResult<i32> {
    let squared = seg.squared_distance_point_with(p, log)?;
    Ok(util::isqrt(squared)? as i32)
}

/// `VECTOR2I( a - b ).EuclideanNorm()`: the `int` subtractions (undefined on overflow), then the
/// rounded, capped norm.
fn norm_of_difference(a: Vector2I, b: Vector2I) -> ShapeResult<i32> {
    Ok(a.checked_sub(b)?.euclidean_norm()?)
}

/// `alg::run_on_pair( pair, f )`: `f( pair.first )`, then `f( pair.second )`.
fn run_on_pair(
    pair: &mut (i64, i64),
    mut f: impl FnMut(&mut i64) -> ShapeResult<()>,
) -> ShapeResult<()> {
    f(&mut pair.0)?;
    f(&mut pair.1)
}

/// `getArcPolygonizationMaxError()`: `SHAPE_ARC::DefaultAccuracyForPCB() / 5`. This polyline is
/// only used for display; the native arc is still used for output, so a higher definition than
/// the typical maxError is used.
pub const fn get_arc_polygonization_max_error() -> i32 {
    ShapeArc::default_accuracy_for_pcb() / 5
}

/// `Clipper2Lib::Point64` with `USINGZ`: 64-bit coordinates and the `z_type` (`int64_t`) value,
/// the element of `Clipper2Lib::Path64` (kicad-clipper2 depends on this crate, so the type is
/// restated here as plain data).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipperPoint64 {
    /// `x`.
    pub x: i64,
    /// `y`.
    pub y: i64,
    /// `z`.
    pub z: i64,
}

/// Why the Clipper2 path constructor did not return a chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipperPathError {
    /// `aArcBuffer.at( aArcIndex )` threw `std::out_of_range` (the exception leaves the
    /// constructor).
    OutOfRange,
    /// An undefined evaluation or a typed deferral.
    Shape(ShapeError),
}

impl From<ShapeError> for ClipperPathError {
    fn from(error: ShapeError) -> Self {
        Self::Shape(error)
    }
}

/// The file-scope `compareOriginDistance` of shape_line_chain.cpp (not the header's
/// `SHAPE_LINE_CHAIN::compareOriginDistance`, [`crate::shape_line_chain::CompareOriginDistance`]):
/// orders intersections by the squared distance of their point from the origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompareOriginDistanceSquared {
    /// `m_origin`.
    pub origin: Vector2I,
}

impl CompareOriginDistanceSquared {
    /// `compareOriginDistance( const VECTOR2I& aOrigin )`.
    pub const fn new(origin: Vector2I) -> Self {
        Self { origin }
    }

    /// `( VECTOR2L( m_origin ) - aA.p ).SquaredEuclideanNorm()`: the `int64_t` difference (exact)
    /// and its saturating squared norm.
    pub fn key(&self, a: &Intersection) -> ShapeResult<i64> {
        let d = Vector2L::new(
            i64::from(self.origin.x) - i64::from(a.p.x),
            i64::from(self.origin.y) - i64::from(a.p.y),
        );
        Ok(d.squared_euclidean_norm()?)
    }

    /// `operator()( const INTERSECTION& aA, const INTERSECTION& aB )`.
    pub fn compare(&self, a: &Intersection, b: &Intersection) -> ShapeResult<bool> {
        Ok(self.key(a)? < self.key(b)?)
    }
}

/// `SEG_EXTENT`, the compact bounding-box record of `Intersect( const SHAPE_LINE_CHAIN&, ... )`.
#[derive(Clone, Copy, Debug)]
struct SegExtent {
    min_x: i32,
    max_x: i32,
    min_y: i32,
    max_y: i32,
    seg_idx: i32,
}

/// Name lookup inside Intersect selects the nested header comparator: int differences and
/// rounded/capped EuclideanNorm keys, not the separately owned file-scope squared comparator.
fn sort_by_origin_distance(ip: &mut [Intersection], origin: Vector2I) -> ShapeResult<()> {
    let comp = crate::shape_line_chain::CompareOriginDistance::new(origin);
    crate::shape_line_chain_source::try_stl_sort(ip, |a, b| comp.compare(a, b))
}

// The SHAPE_LINE_CHAIN_BASE bodies -----------------------------------------------------------------

/// `SHAPE_LINE_CHAIN_BASE::Collide( const VECTOR2I& aP, int aClearance = 0, int* aActual = nullptr,
/// VECTOR2I* aLocation = nullptr )`: inside a closed outline, or the nearest segment within the
/// clearance. `PointInside` and `GetSegment` are virtual calls.
pub fn collide_point_base_with<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    clearance: i32,
    actual: Option<&mut i32>,
    location: Option<&mut Vector2I>,
    log: &dyn KimathLog,
) -> ShapeResult<bool> {
    if this.is_closed() && this.point_inside_with(p, clearance, false, log)? {
        if let Some(location) = location {
            *location = p;
        }

        if let Some(actual) = actual {
            *actual = 0;
        }

        return Ok(true);
    }

    let mut closest_dist_sq = ECOORD_MAX;
    let clearance_sq = Seg::square(clearance);
    let mut nearest = Vector2I::default();

    for i in 0..this.get_segment_count() {
        // `GetSegment( i )` converts the size_t to int (modular).
        let s = this.get_segment(i as i32)?;
        let pn = s.nearest_point_point(p)?;
        let dist_sq = pn.checked_sub(p)?.squared_euclidean_norm()?;

        if dist_sq < closest_dist_sq {
            nearest = pn;
            closest_dist_sq = dist_sq;

            if closest_dist_sq == 0 {
                break;
            }

            // If we're not looking for aActual then any collision will do
            if closest_dist_sq < clearance_sq && actual.is_none() {
                break;
            }
        }
    }

    if closest_dist_sq == 0 || closest_dist_sq < clearance_sq {
        if let Some(location) = location {
            *location = nearest;
        }

        if let Some(actual) = actual {
            *actual = to_int((closest_dist_sq as f64).sqrt())?;
        }

        return Ok(true);
    }

    Ok(false)
}

/// [`collide_point_base_with`] with the production log host.
pub fn collide_point_base<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    clearance: i32,
    actual: Option<&mut i32>,
    location: Option<&mut Vector2I>,
) -> ShapeResult<bool> {
    collide_point_base_with(this, p, clearance, actual, location, &PINNED_LOG)
}

/// `SHAPE_LINE_CHAIN_BASE::Collide( const SEG& aSeg, int aClearance = 0, int* aActual = nullptr,
/// VECTOR2I* aLocation = nullptr )`.
pub fn collide_seg_base_with<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    seg: &Seg,
    clearance: i32,
    actual: Option<&mut i32>,
    location: Option<&mut Vector2I>,
    log: &dyn KimathLog,
) -> ShapeResult<bool> {
    if this.is_closed() && this.point_inside_with(seg.a, 0, false, log)? {
        if let Some(location) = location {
            *location = seg.a;
        }

        if let Some(actual) = actual {
            *actual = 0;
        }

        return Ok(true);
    }

    let mut closest_dist_sq = ECOORD_MAX;
    let clearance_sq = Seg::square(clearance);
    let mut nearest = Vector2I::default();

    for i in 0..this.get_segment_count() {
        let s = this.get_segment(i as i32)?;
        let dist_sq = s.squared_distance_seg(seg)?;

        if dist_sq < closest_dist_sq {
            if location.is_some() {
                nearest = s.nearest_point_seg(seg)?;
            }

            closest_dist_sq = dist_sq;

            if closest_dist_sq == 0 {
                break;
            }

            // If we're not looking for aActual then any collision will do
            if closest_dist_sq < clearance_sq && actual.is_none() {
                break;
            }
        }
    }

    if closest_dist_sq == 0 || closest_dist_sq < clearance_sq {
        if let Some(location) = location {
            *location = nearest;
        }

        if let Some(actual) = actual {
            *actual = to_int((closest_dist_sq as f64).sqrt())?;
        }

        return Ok(true);
    }

    Ok(false)
}

/// [`collide_seg_base_with`] with the production log host.
pub fn collide_seg_base<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    seg: &Seg,
    clearance: i32,
    actual: Option<&mut i32>,
    location: Option<&mut Vector2I>,
) -> ShapeResult<bool> {
    collide_seg_base_with(this, seg, clearance, actual, location, &PINNED_LOG)
}

/// `SHAPE_LINE_CHAIN_BASE::SquaredDistance( const VECTOR2I& aP, bool aOutlineOnly = false )`: 0
/// inside a closed outline (unless only the outline counts), else the smallest squared distance
/// to a segment (`VECTOR2I::ECOORD_MAX` without segments).
pub fn squared_distance_base_with<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    outline_only: bool,
    log: &dyn KimathLog,
) -> ShapeResult<Ecoord> {
    let mut d = ECOORD_MAX;

    if this.is_closed() && this.point_inside_with(p, 0, false, log)? && !outline_only {
        return Ok(0);
    }

    for s in 0..this.get_segment_count() {
        d = d.min(
            this.get_segment(s as i32)?
                .squared_distance_point_with(p, log)?,
        );
    }

    Ok(d)
}

/// [`squared_distance_base_with`] with the production log host.
pub fn squared_distance_base<S: ShapeLineChainBase + ?Sized>(
    this: &S,
    p: Vector2I,
    outline_only: bool,
) -> ShapeResult<Ecoord> {
    squared_distance_base_with(this, p, outline_only, &PINNED_LOG)
}

// SHAPE_LINE_CHAIN ---------------------------------------------------------------------------------

impl ShapeLineChain {
    /// `m_arcs.capacity()` before inserting `n` arcs: libstdc++'s `_M_check_len( n )` when they do
    /// not fit.
    fn grow_arcs(&mut self, n: usize) -> ShapeResult<()> {
        self.grow_arcs_with(n, |arcs, extra| {
            arcs.try_reserve_exact(extra)
                .map_err(|_| ShapeError::Allocation)
        })
    }

    fn grow_arcs_with(
        &mut self,
        n: usize,
        reserve: impl FnOnce(&mut Vec<ShapeArc>, usize) -> ShapeResult<()>,
    ) -> ShapeResult<()> {
        let size = self.arcs.len();
        let capacity = if self.arcs_capacity.saturating_sub(size) < n {
            size.checked_add(size.max(n))
                .ok_or(ShapeError::Allocation)?
        } else {
            self.arcs_capacity
        };
        reserve(&mut self.arcs, capacity.saturating_sub(size))?;
        self.arcs_capacity = capacity;
        Ok(())
    }

    /// `m_arcs.push_back( aArc )`.
    fn push_arc(&mut self, arc: ShapeArc) -> ShapeResult<()> {
        self.grow_arcs(1)?;
        self.arcs.push(arc);
        Ok(())
    }

    /// `m_arcs.insert( m_arcs.begin() + aPos, aArc )`.
    fn insert_arc_at(&mut self, pos: i64, arc: ShapeArc) -> ShapeResult<()> {
        let pos = position(pos, self.arcs.len())?;
        self.grow_arcs(1)?;
        self.arcs.insert(pos, arc);
        Ok(())
    }

    /// `m_arcs.insert( m_arcs.end(), aOther.begin(), aOther.end() )`: each arc copy-constructed
    /// (shape_arc.cpp) in order.
    fn append_arcs(&mut self, other: &[ShapeArc]) -> ShapeResult<()> {
        self.grow_arcs(other.len())?;
        for arc in other {
            // The accepted SHAPE_ARC copy constructor copies plain fields; no allocation.
            self.arcs.push(ShapeArc::copy_of(arc)?);
        }
        Ok(())
    }

    /// `m_shapes[i]` for an `ssize_t`/`int` index.
    fn shape_s(&self, i: i64) -> ShapeResult<(i64, i64)> {
        Ok(self.shapes[index(i, self.shapes.len())?])
    }

    /// `m_shapes[i]` as a reference.
    fn shape_s_mut(&mut self, i: i64) -> ShapeResult<&mut (i64, i64)> {
        let i = index(i, self.shapes.len())?;
        Ok(&mut self.shapes[i])
    }

    /// `m_points[i]` for an `ssize_t`/`int` index.
    fn point_s(&self, i: i64) -> ShapeResult<Vector2I> {
        Ok(self.points[index(i, self.points.len())?])
    }

    /// `m_arcs[i]` for an `ssize_t` index (converted to `size_t`).
    fn arc_s(&self, i: i64) -> ShapeResult<&ShapeArc> {
        Ok(&self.arcs[index(i, self.arcs.len())?])
    }

    /// `ArcIndex( aIndex )` for an `ssize_t`/`int` argument converted to `size_t` (modular).
    fn arc_index_s(&self, i: i64) -> ShapeResult<i64> {
        self.arc_index(i as u64)
    }

    // Constructors -------------------------------------------------------------------------------

    /// `SHAPE_LINE_CHAIN( const std::vector<int>& aV )`: `Append( aV[i], aV[i+1] )` for each even
    /// `i`; an odd count reads past the vector (undefined).
    pub fn from_ints(v: &[i32]) -> ShapeResult<Self> {
        let mut chain = Self::new();
        let mut i = 0;

        while i < v.len() {
            let x = v[i];
            let y = *v.get(i + 1).ok_or(ShapeError::Undefined)?;
            chain.append_xy(x, y, false)?;
            i += 2;
        }

        Ok(chain)
    }

    /// `SHAPE_LINE_CHAIN( const std::vector<VECTOR2I>& aV, bool aClosed = false )`: the points,
    /// one `SHAPES_ARE_PT` pair each, then `SetClosed( aClosed )`.
    pub fn from_points(v: &[Vector2I], closed: bool) -> ShapeResult<Self> {
        Self::from_points_with(v, closed, &mut ProductionHost)
    }

    /// [`Self::from_points`] with `host`.
    pub fn from_points_with(
        v: &[Vector2I],
        closed: bool,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<Self> {
        let mut chain = Self::new();
        chain
            .points
            .try_reserve_exact(v.len())
            .map_err(|_| ShapeError::Allocation)?;
        chain.points.extend_from_slice(v);
        chain
            .shapes
            .try_reserve_exact(v.len())
            .map_err(|_| ShapeError::Allocation)?;
        chain.shapes.resize(v.len(), SHAPES_ARE_PT);
        chain.set_closed_with(closed, host)?;
        Ok(chain)
    }

    /// `SHAPE_LINE_CHAIN( const SHAPE_ARC& aArc, bool aClosed = false,
    /// std::optional<int> aMaxError = {} )`: the width is the arc's; the arc is appended with
    /// the given maximum error or `getArcPolygonizationMaxError()`, then `SetClosed( aClosed )`.
    pub fn from_arc(arc: &ShapeArc, closed: bool, max_error: Option<i32>) -> ShapeResult<Self> {
        Self::from_arc_with(arc, closed, max_error, &mut ProductionHost)
    }

    /// [`Self::from_arc`] with `host`.
    pub fn from_arc_with(
        arc: &ShapeArc,
        closed: bool,
        max_error: Option<i32>,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<Self> {
        let mut chain = Self::new();
        chain.width = Shape::get_width(arc);

        match max_error {
            Some(max_error) => chain.append_arc_with_error_with(arc, max_error, host)?,
            None => {
                chain.append_arc_with_error_with(arc, get_arc_polygonization_max_error(), host)?
            }
        }

        chain.set_closed_with(closed, host)?;
        Ok(chain)
    }

    /// `SHAPE_LINE_CHAIN( const Clipper2Lib::Path64& aPath,
    /// const std::vector<CLIPPER_Z_VALUE>& aZValueBuffer, const std::vector<SHAPE_ARC>& aArcBuffer )`:
    /// a closed chain of the path's points (`Append( x, y )`, the `int64_t -> int` conversions
    /// modular), each point's arc indices loaded from the z-value its `z` names (arcs copied from
    /// the buffer in first-use order), then `fixIndicesRotation`.
    pub fn from_clipper_path(
        path: &[ClipperPoint64],
        z_value_buffer: &[ClipperZValue],
        arc_buffer: &[ShapeArc],
    ) -> Result<Self, ClipperPathError> {
        Self::from_clipper_path_with(path, z_value_buffer, arc_buffer, &mut ProductionHost)
    }

    /// [`Self::from_clipper_path`] with `host`.
    pub fn from_clipper_path_with(
        path: &[ClipperPoint64],
        z_value_buffer: &[ClipperZValue],
        arc_buffer: &[ShapeArc],
        host: &mut dyn SlcHost,
    ) -> Result<Self, ClipperPathError> {
        let mut chain = Self::new();
        chain.closed = true;
        let mut loaded_arcs: Vec<(i64, i64)> = Vec::new();
        chain
            .points
            .try_reserve(path.len())
            .map_err(|_| ShapeError::Allocation)?;
        chain
            .shapes
            .try_reserve(path.len())
            .map_err(|_| ShapeError::Allocation)?;

        let load_arc = |chain: &mut Self,
                        loaded: &mut Vec<(i64, i64)>,
                        arc_index: i64|
         -> Result<i64, ClipperPathError> {
            if arc_index == SHAPE_IS_PT {
                return Ok(SHAPE_IS_PT);
            } else if !loaded.iter().any(|(key, _)| *key == arc_index) {
                // `loadedArcs.insert( { aArcIndex, m_arcs.size() } )` comes first, then
                // `aArcBuffer.at( aArcIndex )` (the size_t conversion of a negative index is
                // huge) may throw; the map entry is local to the constructor.
                loaded
                    .try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                loaded.push((arc_index, chain.arcs.len() as i64));
                let arc = usize::try_from(arc_index)
                    .ok()
                    .and_then(|i| arc_buffer.get(i))
                    .ok_or(ClipperPathError::OutOfRange)?;
                let copy = ShapeArc::copy_of(arc)?;
                chain.push_arc(copy)?;
            }

            // The entry exists: `at` cannot throw.
            Ok(loaded
                .iter()
                .find(|(key, _)| *key == arc_index)
                .map(|(_, value)| *value)
                .unwrap_or(SHAPE_IS_PT))
        };

        for (ii, point) in path.iter().enumerate() {
            chain.append_xy(point.x as i32, point.y as i32, false)?;

            // Add arc info (if exists)
            let idx_z = point.z as i32;

            if idx_z < 0 || idx_z >= z_value_buffer.len() as i32 {
                continue;
            }

            let z = z_value_buffer[idx_z as usize];
            let first = load_arc(&mut chain, &mut loaded_arcs, z.first_arc_idx)?;
            chain.shape_s_mut(ii as i64)?.0 = first;
            let second = load_arc(&mut chain, &mut loaded_arcs, z.second_arc_idx)?;
            chain.shape_s_mut(ii as i64)?.1 = second;
        }

        // Clipper shouldn't return duplicate contiguous points. if it did, these would be
        // removed during Append() and we would have different number of shapes to points
        let sizes = chain.shapes.len() == chain.points.len();
        wx_assert(host, sizes, &WX_ASSERT_CLIPPER_SIZES)?;

        // Clipper might mess up the rotation of the indices such that an arc can be split between
        // the end point and wrap around to the start point. Lets fix the indices up now
        chain.fix_indices_rotation_with(host)?;
        Ok(chain)
    }

    /// `convertToClipper2( bool aRequiredOrientation, std::vector<CLIPPER_Z_VALUE>& aZValueBuffer,
    /// std::vector<SHAPE_ARC>& aArcBuffer )`: the chain (reversed when its orientation differs)
    /// as a Clipper2 path whose `z` indexes a new z-value per point, the arc indices offset by the
    /// arcs already in the buffer; the chain's arcs are appended to the buffer.
    pub fn convert_to_clipper2(
        &self,
        required_orientation: bool,
        z_value_buffer: &mut Vec<ClipperZValue>,
        arc_buffer: &mut Vec<ShapeArc>,
    ) -> ShapeResult<Vec<ClipperPoint64>> {
        let mut c_path = Vec::new();
        let mut input = ShapeLineChain::new();
        let orientation = self.area(false)? >= 0.0;
        let shape_offset = arc_buffer.len() as i64;

        if orientation != required_orientation {
            let reversed = self.reverse()?;
            // Reverse returns const SHAPE_LINE_CHAIN: C++ selects copy assignment.
            input.assign_from(&reversed)?;
        } else {
            input.assign_from(self)?;
        }

        let point_count = input.point_count();
        c_path
            .try_reserve_exact(allocation_size(point_count)?)
            .map_err(|_| ShapeError::Allocation)?;

        for i in 0..point_count {
            let vertex = input.cpoint(i)?;

            let z_value = ClipperZValue::from_indices(input.shape_s(i64::from(i))?, shape_offset)?;
            let z_value_ptr = z_value_buffer.len();
            z_value_buffer
                .try_reserve(1)
                .map_err(|_| ShapeError::Allocation)?;
            z_value_buffer.push(z_value);

            c_path.push(ClipperPoint64 {
                x: i64::from(vertex.x),
                y: i64::from(vertex.y),
                z: z_value_ptr as i64,
            });
        }

        arc_buffer
            .try_reserve(input.arcs.len())
            .map_err(|_| ShapeError::Allocation)?;
        for arc in &input.arcs {
            arc_buffer.push(ShapeArc::copy_of(arc)?);
        }

        Ok(c_path)
    }

    /// `fixIndicesRotation`: rotate the points and shapes right until point 0 is a plain point or
    /// an arc start, at most `m_shapes.size() + 1` times.
    pub fn fix_indices_rotation(&mut self) -> ShapeResult<()> {
        self.fix_indices_rotation_with(&mut ProductionHost)
    }

    /// [`Self::fix_indices_rotation`] with `host`.
    pub fn fix_indices_rotation_with(&mut self, host: &mut dyn SlcHost) -> ShapeResult<()> {
        if self.shapes.len() != self.points.len() {
            return host.on_assert(&WX_CHECK_FIX_INDICES);
        }

        if self.shapes.len() <= 1 {
            return Ok(());
        }

        let mut rotations: usize = 0;

        while self.arc_index(0)? != SHAPE_IS_PT && !self.is_arc_start(0)? {
            // Rotate right
            self.points.rotate_right(1);
            self.shapes.rotate_right(1);

            // Sanity check - avoid infinite loops  (NB: wxCHECK is not thread-safe)
            let previous = rotations;
            rotations += 1;
            if previous > self.shapes.len() {
                return Ok(());
            }
        }

        Ok(())
    }

    /// `mergeFirstLastPointIfNeeded`: a closed chain whose last point repeats the first drops it
    /// (moving its arc to the first point's first index); an open chain whose first point is
    /// shared by two arcs gets a duplicate at the end.
    pub fn merge_first_last_point_if_needed_with(
        &mut self,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        if self.closed {
            if self.points.len() > 1 && self.points.first() == self.points.last() {
                let last = (self.shapes.len() as u64).wrapping_sub(1);
                if self.arc_index(last)? != SHAPE_IS_PT {
                    let front = self.shapes.first_mut().ok_or(ShapeError::Undefined)?;
                    front.1 = front.0;
                    let arc = self.arc_index(last)?;
                    self.shapes[0].0 = arc;
                }

                self.points.pop();
                self.shapes.pop().ok_or(ShapeError::Undefined)?;

                self.fix_indices_rotation_with(host)?;
            }
        } else if self.points.len() > 1 && self.is_shared_pt_impl(0) {
            // Create a duplicate point at the end
            let front_point = self.points[0];
            self.points
                .try_reserve_exact(1)
                .map_err(|_| ShapeError::Allocation)?;
            self.points.push(front_point);
            let front = self.shapes[0];
            self.shapes
                .try_reserve_exact(1)
                .map_err(|_| ShapeError::Allocation)?;
            self.shapes.push((front.0, SHAPE_IS_PT));
            self.shapes[0].0 = self.shapes[0].1;
            self.shapes[0].1 = SHAPE_IS_PT;
        }

        Ok(())
    }

    /// `SetClosed( bool aClosed )` with `host` for `mergeFirstLastPointIfNeeded`.
    pub fn set_closed_with(&mut self, closed: bool, host: &mut dyn SlcHost) -> ShapeResult<()> {
        self.closed = closed;
        self.merge_first_last_point_if_needed_with(host)
    }

    /// `convertArc( ssize_t aArcIndex )`: drop the arc and every reference to it, renumbering
    /// the later arcs; a negative index counts from the back.
    pub fn convert_arc(&mut self, arc_index: i64) -> ShapeResult<()> {
        let mut arc_index = arc_index;
        if arc_index < 0 {
            arc_index = arc_index.wrapping_add(self.arcs.len() as i64);
        }

        if arc_index >= self.arcs.len() as i64 {
            return Ok(());
        }

        // Clear the shapes references
        for sh in &mut self.shapes {
            run_on_pair(sh, |shape_index| {
                if *shape_index == arc_index {
                    *shape_index = SHAPE_IS_PT;
                }

                if *shape_index > arc_index {
                    *shape_index = checked(shape_index.checked_sub(1))?;
                }
                Ok(())
            })?;

            if sh.1 != SHAPE_IS_PT && sh.0 == SHAPE_IS_PT {
                core::mem::swap(&mut sh.0, &mut sh.1);
            }
        }

        // A negative index (one still below 0 after the adjustment) erases outside the vector.
        let at = index(arc_index, self.arcs.len())?;
        self.arcs.remove(at);
        Ok(())
    }

    /// `amendArc( size_t aArcIndex, const VECTOR2I& aNewStart, const VECTOR2I& aNewEnd )`: the arc
    /// rebuilt from the new end points around its centre, in its direction.
    pub fn amend_arc_with(
        &mut self,
        arc_index: u64,
        new_start: Vector2I,
        new_end: Vector2I,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        if arc_index >= self.arcs.len() as u64 {
            return host.on_assert(&WX_CHECK_AMEND_ARC);
        }

        let i = uindex(arc_index, self.arcs.len())?;
        let center = self.arcs[i].get_center();
        let clockwise = self.arcs[i].is_clockwise()?;

        // Try to preseve the centre of the original arc
        let mut new_arc = ShapeArc::new();
        new_arc.construct_from_start_end_center(new_start, new_end, center, clockwise, 0.0)?;

        self.arcs[i].assign_from(&new_arc);
        Ok(())
    }

    /// `splitArc( ssize_t aPtIndex, bool aCoincident = false )`: split the arc at the point,
    /// either coincident (both arcs share the point) or with a straight segment from the
    /// previous point.
    pub fn split_arc_with(
        &mut self,
        pt_index: i64,
        coincident: bool,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        let mut pt_index = pt_index;
        if pt_index < 0 {
            pt_index = pt_index.wrapping_add(self.shapes.len() as i64);
        }

        let upt = pt_index as u64;

        if !self.is_shared_pt_impl(upt) && self.is_arc_start(upt)? {
            return Ok(()); // Nothing to do
        }

        if !self.is_pt_on_arc(upt) {
            return Ok(()); // Nothing to do
        }

        if pt_index >= self.shapes.len() as i64 {
            return host.on_assert(&WX_CHECK_SPLIT_ARC);
        }

        if self.is_shared_pt_impl(upt) || self.is_arc_end(upt)? {
            if coincident || pt_index == 0 {
                return Ok(()); // nothing to do
            }

            let first_arc_index = self.shape_s(pt_index)?.0;

            let new_start = self.arc_s(first_arc_index)?.get_p0(); // don't amend the start
            let new_end = self.point_s(pt_index.wrapping_sub(1))?;
            self.amend_arc_with(first_arc_index as u64, new_start, new_end, host)?;

            if self.is_shared_pt_impl(upt) {
                let sh = self.shape_s_mut(pt_index)?;
                sh.0 = sh.1;
                sh.1 = SHAPE_IS_PT;
            } else {
                *self.shape_s_mut(pt_index)? = SHAPES_ARE_PT;
            }

            return Ok(());
        }

        let curr_arc_idx = self.arc_index(upt)?;
        let current = index(curr_arc_idx, self.arcs.len())?;

        let mut new_arc1 = ShapeArc::new();
        let mut new_arc2 = ShapeArc::new();

        let arc1_end = if coincident {
            self.point_s(pt_index)?
        } else {
            self.point_s(pt_index.wrapping_sub(1))?
        };
        let arc2_start = self.point_s(pt_index)?;

        let (p0, p1, center) = {
            let arc = &self.arcs[current];
            (arc.get_p0(), arc.get_p1(), arc.get_center())
        };
        let clockwise = self.arcs[current].is_clockwise()?;
        new_arc1.construct_from_start_end_center(p0, arc1_end, center, clockwise, 0.0)?;

        let clockwise = self.arcs[current].is_clockwise()?;
        new_arc2.construct_from_start_end_center(arc2_start, p1, center, clockwise, 0.0)?;

        if !coincident && self.arc_index_s(pt_index.wrapping_sub(1))? != curr_arc_idx {
            //Ignore newArc1 as it has zero points
            self.arcs[current].assign_from(&new_arc2);
        } else {
            self.arcs[current].assign_from(&new_arc1);
            self.insert_arc_at(curr_arc_idx + 1, new_arc2)?;

            if coincident {
                self.shape_s_mut(pt_index)?.1 = curr_arc_idx + 1;
                pt_index = checked(pt_index.checked_add(1))?;
            }

            // Only change the arc indices for the second half of the point range
            let mut i = pt_index as i32;
            while i < self.point_count() {
                run_on_pair(self.shape_s_mut(i64::from(i))?, |index| {
                    if *index != SHAPE_IS_PT {
                        *index = checked(index.checked_add(1))?;
                    }
                    Ok(())
                })?;
                i += 1;
            }
        }

        Ok(())
    }

    // Collide ------------------------------------------------------------------------------------

    /// `SHAPE_LINE_CHAIN::Collide( const VECTOR2I& aP, int aClearance = 0, int* aActual = nullptr,
    /// VECTOR2I* aLocation = nullptr )`: inside a closed chain, the nearest straight segment
    /// within the clearance, else the first arc that collides.
    pub fn collide_point_with(
        &self,
        p: Vector2I,
        clearance: i32,
        mut actual: Option<&mut i32>,
        mut location: Option<&mut Vector2I>,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<bool> {
        if self.is_closed() && self.point_inside_chain_with(p, clearance, false, host.log())? {
            if let Some(location) = location {
                *location = p;
            }

            if let Some(actual) = actual {
                *actual = 0;
            }

            return Ok(true);
        }

        let mut closest_dist_sq = ECOORD_MAX;
        let clearance_sq = Seg::square(clearance);
        let mut nearest = Vector2I::default();

        // Collide line segments
        for i in 0..self.get_segment_count() {
            if self.is_arc_segment(i as u64)? {
                continue;
            }

            let s = self.segment_with(i as i32, host)?;
            let pn = s.nearest_point_point(p)?;
            let dist_sq = pn.checked_sub(p)?.squared_euclidean_norm()?;

            if dist_sq < closest_dist_sq {
                nearest = pn;
                closest_dist_sq = dist_sq;

                if closest_dist_sq == 0 {
                    break;
                }

                // If we're not looking for aActual then any collision will do
                if closest_dist_sq < clearance_sq && actual.is_none() {
                    break;
                }
            }
        }

        if closest_dist_sq == 0 || closest_dist_sq < clearance_sq {
            if let Some(location) = location {
                *location = nearest;
            }

            if let Some(actual) = actual {
                *actual = to_int((closest_dist_sq as f64).sqrt())?;
            }

            return Ok(true);
        }

        // Collide arc segments
        for arc in &self.arcs {
            // The arcs in the chain should have zero width
            wx_assert(
                host,
                Shape::get_width(arc) == 0,
                &WX_ASSERT_COLLIDE_POINT_WIDTH,
            )?;

            if arc.collide_point_impl(
                p,
                clearance,
                actual.as_deref_mut(),
                location.as_deref_mut(),
            )? {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// `SHAPE_LINE_CHAIN::Collide( const SEG& aSeg, int aClearance = 0, int* aActual = nullptr,
    /// VECTOR2I* aLocation = nullptr )`.
    pub fn collide_seg_with(
        &self,
        seg: &Seg,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<bool> {
        if self.is_closed() && self.point_inside_chain_with(seg.a, 0, false, host.log())? {
            if let Some(location) = location {
                *location = seg.a;
            }

            if let Some(actual) = actual {
                *actual = 0;
            }

            return Ok(true);
        }

        let mut closest_dist_sq = ECOORD_MAX;
        let clearance_sq = Seg::square(clearance);
        let mut nearest = Vector2I::default();

        // Collide line segments
        let mut i: i32 = 0;
        while i < self.get_segment_count() as i32 {
            if self.is_arc_segment(i as u64)? {
                i += 1;
                continue;
            }

            let s = self.segment_with(i, host)?;
            let dist_sq = s.squared_distance_seg(seg)?;

            if dist_sq < closest_dist_sq {
                if location.is_some() {
                    nearest = s.nearest_point_seg(seg)?;
                }

                closest_dist_sq = dist_sq;

                if closest_dist_sq == 0 {
                    break;
                }

                // If we're not looking for aActual then any collision will do
                if closest_dist_sq < clearance_sq && actual.is_none() {
                    break;
                }
            }
            i += 1;
        }

        if closest_dist_sq == 0 || closest_dist_sq < clearance_sq {
            if let Some(location) = location {
                *location = nearest;
            }

            if let Some(actual) = actual {
                *actual = to_int((closest_dist_sq as f64).sqrt())?;
            }

            return Ok(true);
        }

        let mut dist: i32 = i32::MAX;
        let mut closest_dist: Ecoord = i64::from(i32::MAX);

        // A chain with no straight segments never measured anything, so the sentinel has no root
        if closest_dist_sq != ECOORD_MAX {
            closest_dist = i64::from(util::round_i32_with(
                (closest_dist_sq as f64).sqrt(),
                host.log(),
            )?);
        }

        // Collide arc segments
        for arc in &self.arcs {
            let mut pos = Vector2I::default();

            // The arcs in the chain should have zero width
            wx_assert(
                host,
                Shape::get_width(arc) == 0,
                &WX_ASSERT_COLLIDE_SEG_WIDTH,
            )?;

            let want_dist = actual.is_some() || location.is_some();
            let collided = arc.collide_seg_impl(
                seg,
                clearance,
                if want_dist { Some(&mut dist) } else { None },
                if location.is_some() {
                    Some(&mut pos)
                } else {
                    None
                },
            )?;

            if collided {
                if actual.is_none() {
                    return Ok(true);
                }

                if i64::from(dist) < closest_dist {
                    closest_dist = i64::from(dist);
                    nearest = pos;
                }
            }
        }

        if closest_dist == 0 || closest_dist < i64::from(clearance) {
            if let Some(location) = location {
                *location = nearest;
            }

            if let Some(actual) = actual {
                *actual = closest_dist as i32;
            }

            return Ok(true);
        }

        Ok(false)
    }

    /// `Rotate( const EDA_ANGLE& aAngle, const VECTOR2I& aCenter )`: every point
    /// (`RotatePoint`), then every arc (`SHAPE_ARC::Rotate`).
    pub fn rotate_with(
        &mut self,
        angle: EdaAngle,
        center: Vector2I,
        log: &dyn KimathLog,
    ) -> ShapeResult<()> {
        for pt in &mut self.points {
            trigo_header::rotate_point_about_with(pt, center, angle, log).map_err(trigo)?;
        }

        for arc in &mut self.arcs {
            arc.rotate_impl(angle, center)?;
        }

        Ok(())
    }

    // Closest points and segments ------------------------------------------------------------------

    /// `ClosestSegmentsFast( const SHAPE_LINE_CHAIN& aOther, VECTOR2I& aPt0, VECTOR2I& aPt1 )`:
    /// the closest segments among the five nearest pairs of point boxes (up to 100 boxes per
    /// chain, at least 20 points each). The out-parameters are written only for a better pair.
    pub fn closest_segments_fast(
        &self,
        other: &ShapeLineChain,
        pt0: &mut Vector2I,
        pt1: &mut Vector2I,
    ) -> ShapeResult<bool> {
        #[derive(Clone, Copy, Default)]
        struct BoxRec {
            bbox: Box2IMinMax,
            center: Vector2I,
            radius: i32,
            valid: bool,
        }

        #[derive(Clone, Copy)]
        struct DistPair {
            dist: i64,
            id_a: usize,
            id_b: usize,
        }

        const C_MAX_BOXES: i32 = 100;
        const C_MIN_PTS_PER_BOX: i32 = 20;

        let my_pts = &self.points;
        let other_pts = &other.points;

        let my_points_per_box = C_MIN_PTS_PER_BOX.max(checked(
            ((my_pts.len() / C_MAX_BOXES as usize) as i32).checked_add(1),
        )?);
        let other_points_per_box = C_MIN_PTS_PER_BOX.max(checked(
            ((other_pts.len() / C_MAX_BOXES as usize) as i32).checked_add(1),
        )?);

        // `( size + perBox - 1 ) / perBox` in size_t arithmetic (no wrap for a vector's size),
        // then converted to int.
        let my_num_boxes = my_pts.len().div_ceil(my_points_per_box as usize) as i32;
        let other_num_boxes = other_pts.len().div_ceil(other_points_per_box as usize) as i32;

        let boxes = |n: i32| -> ShapeResult<Vec<BoxRec>> {
            let n = allocation_size(n)?;
            let mut v = Vec::new();
            v.try_reserve_exact(n).map_err(|_| ShapeError::Allocation)?;
            v.resize(n, BoxRec::default());
            Ok(v)
        };
        let mut my_boxes = boxes(my_num_boxes)?;
        let mut other_boxes = boxes(other_num_boxes)?;

        // Calculate bounding boxes
        let fill = |pts: &[Vector2I], per_box: i32, out: &mut [BoxRec]| -> ShapeResult<()> {
            for (i, pt) in pts.iter().enumerate() {
                let rec = out
                    .get_mut(i / per_box as usize)
                    .ok_or(ShapeError::Undefined)?;

                if rec.valid {
                    rec.bbox.merge(*pt);
                } else {
                    rec.bbox = Box2IMinMax::point(*pt);
                    rec.valid = true;
                }
            }
            Ok(())
        };
        fill(my_pts, my_points_per_box, &mut my_boxes)?;
        fill(other_pts, other_points_per_box, &mut other_boxes)?;

        // Store centers and radiuses
        for rec in my_boxes.iter_mut().chain(other_boxes.iter_mut()) {
            rec.center = rec.bbox.center();
            rec.radius = to_int(rec.bbox.diameter()? / 2.0)?;
        }

        // Find closest pairs
        let mut pairs_to_test: Vec<DistPair> = Vec::new();

        for (ia, ca) in my_boxes.iter().enumerate() {
            for (ib, cb) in other_boxes.iter().enumerate() {
                if !ca.valid || !cb.valid {
                    continue;
                }

                let pa = Vector2L::new(i64::from(ca.center.x), i64::from(ca.center.y));
                let pb = Vector2L::new(i64::from(cb.center.x), i64::from(cb.center.y));

                let mut dist = Vector2L::new(pb.x - pa.x, pb.y - pa.y).euclidean_norm()?;

                dist -= i64::from(ca.radius);
                dist -= i64::from(cb.radius);

                pairs_to_test
                    .try_reserve(1)
                    .map_err(|_| ShapeError::Allocation)?;
                pairs_to_test.push(DistPair {
                    dist,
                    id_a: ia,
                    id_b: ib,
                });
            }
        }

        stl_sort(&mut pairs_to_test, |a, b| a.dist < b.dist);

        const C_POLY_PAIRS_LIMIT: usize = 5;

        // Find closest segments in tested pairs
        let mut total_closest_dist_sq = ECOORD_MAX;

        for pair in pairs_to_test.iter().take(C_POLY_PAIRS_LIMIT) {
            let mut pt_a = Vector2I::default();
            let mut pt_b = Vector2I::default();
            let mut dist_sq: i64 = 0;

            let my_start_id = pair.id_a * my_points_per_box as usize;
            let mut my_end_id = my_start_id + my_points_per_box as usize;

            if my_end_id > my_pts.len() {
                my_end_id = my_pts.len();
            }

            let my_prev_pt = my_pts[if my_start_id == 0 {
                my_pts.len() - 1
            } else {
                my_start_id - 1
            }];

            let other_start_id = pair.id_b * other_points_per_box as usize;
            let mut other_end_id = other_start_id + other_points_per_box as usize;

            if other_end_id > other_pts.len() {
                other_end_id = other_pts.len();
            }

            let other_prev_pt = other_pts[if other_start_id == 0 {
                other_pts.len() - 1
            } else {
                other_start_id - 1
            }];

            if Self::closest_segments(
                my_prev_pt,
                my_pts
                    .get(my_start_id..my_end_id)
                    .ok_or(ShapeError::Undefined)?,
                other_prev_pt,
                other_pts
                    .get(other_start_id..other_end_id)
                    .ok_or(ShapeError::Undefined)?,
                &mut pt_a,
                &mut pt_b,
                &mut dist_sq,
            )? && dist_sq < total_closest_dist_sq
            {
                total_closest_dist_sq = dist_sq;
                *pt0 = pt_a;
                *pt1 = pt_b;
            }
        }

        Ok(total_closest_dist_sq != ECOORD_MAX)
    }

    /// `ClosestSegments( const VECTOR2I& aMyPrevPt, const point_citer& aMyStart,
    /// const point_citer& aMyEnd, const VECTOR2I& aOtherPrevPt, const point_citer& aOtherStart,
    /// const point_citer& aOtherEnd, VECTOR2I& aPt0, VECTOR2I& aPt1, int64_t& aDistSq )`: the
    /// closest pair over every segment of each range (each starting at its previous point).
    /// `aDistSq` is written unless a range is empty; the points only for a closer pair.
    #[allow(clippy::too_many_arguments)]
    pub fn closest_segments(
        my_prev_pt: Vector2I,
        my: &[Vector2I],
        other_prev_pt: Vector2I,
        other: &[Vector2I],
        pt0: &mut Vector2I,
        pt1: &mut Vector2I,
        dist_sq_out: &mut i64,
    ) -> ShapeResult<bool> {
        if my.is_empty() {
            return Ok(false);
        }

        if other.is_empty() {
            return Ok(false);
        }

        let mut closest_dist_sq = ECOORD_MAX;
        let mut last_pt_a = my_prev_pt;

        for pt_a in my {
            let mut last_pt_b = other_prev_pt;

            for pt_b in other {
                let seg_a = Seg::new(last_pt_a, *pt_a);
                let seg_b = Seg::new(last_pt_b, *pt_b);

                let mut nearest_a = Vector2I::default();
                let mut nearest_b = Vector2I::default();

                let mut dist_sq: i64 = 0;

                if seg_a.nearest_points(&seg_b, &mut nearest_a, &mut nearest_b, &mut dist_sq)?
                    && dist_sq < closest_dist_sq
                {
                    closest_dist_sq = dist_sq;
                    *pt0 = nearest_a;
                    *pt1 = nearest_b;
                }

                last_pt_b = *pt_b;
            }

            last_pt_a = *pt_a;
        }

        *dist_sq_out = closest_dist_sq;
        Ok(closest_dist_sq != ECOORD_MAX)
    }

    /// `ClosestPoints( const point_citer& aMyStart, const point_citer& aMyEnd,
    /// const point_citer& aOtherStart, const point_citer& aOtherEnd, VECTOR2I& aPt0,
    /// VECTOR2I& aPt1, int64_t& aDistSq )`: the closest pair of points (the squared distance an
    /// `int64_t` sum, undefined on overflow). `aDistSq` is always written.
    pub fn closest_points_ranges(
        my: &[Vector2I],
        other: &[Vector2I],
        pt0: &mut Vector2I,
        pt1: &mut Vector2I,
        dist_sq_out: &mut i64,
    ) -> ShapeResult<bool> {
        let mut closest_dist_sq = ECOORD_MAX;

        for pt_a in my {
            for pt_b in other {
                let dx = i64::from(pt_b.x) - i64::from(pt_a.x);
                let dy = i64::from(pt_b.y) - i64::from(pt_a.y);

                let dist_sq = checked(
                    dx.checked_mul(dx)
                        .and_then(|x| dy.checked_mul(dy).and_then(|y| x.checked_add(y))),
                )?;

                if dist_sq < closest_dist_sq {
                    closest_dist_sq = dist_sq;
                    *pt0 = *pt_a;
                    *pt1 = *pt_b;
                }
            }
        }

        *dist_sq_out = closest_dist_sq;
        Ok(closest_dist_sq != ECOORD_MAX)
    }

    /// `ClosestPoints( const SHAPE_LINE_CHAIN& aOther, VECTOR2I& aPt0, VECTOR2I& aPt1 )`.
    pub fn closest_points(
        &self,
        other: &ShapeLineChain,
        pt0: &mut Vector2I,
        pt1: &mut Vector2I,
    ) -> ShapeResult<bool> {
        let mut dist_sq = 0;
        Self::closest_points_ranges(&self.points, &other.points, pt0, pt1, &mut dist_sq)
    }

    // Reverse, arcs, length, mirror -----------------------------------------------------------------

    /// `Reverse`: a copy with the points, shapes and arcs reversed, the arc indices mirrored, the
    /// shared points' indices swapped and every arc reversed.
    pub fn reverse(&self) -> ShapeResult<ShapeLineChain> {
        let mut a = ShapeLineChain::copy_of(self)?;

        a.points.reverse();
        a.shapes.reverse();
        a.arcs.reverse();

        let arc_count = a.arcs.len() as i64;

        for sh in &mut a.shapes {
            if *sh != SHAPES_ARE_PT {
                run_on_pair(sh, |shape_index| {
                    if *shape_index != SHAPE_IS_PT {
                        // size_t arithmetic, converted to ssize_t (modular).
                        *shape_index = arc_count.wrapping_sub(*shape_index).wrapping_sub(1);
                    }
                    Ok(())
                })?;

                if sh.1 != SHAPE_IS_PT {
                    // If the second element is populated, the first one should be too!
                    // Switch round first and second in shared points, as part of reversing the
                    // chain
                    core::mem::swap(&mut sh.0, &mut sh.1);
                }
            }
        }

        for arc in &mut a.arcs {
            arc.reverse();
        }

        a.closed = self.closed;

        Ok(a)
    }

    /// `ClearArcs`: convert every arc to points, last first.
    pub fn clear_arcs(&mut self) -> ShapeResult<()> {
        let mut arc_index = self.arcs.len() as i64 - 1;
        while arc_index >= 0 {
            self.convert_arc(arc_index)?;
            arc_index -= 1;
        }
        Ok(())
    }

    /// `Length`: the straight segments' `SEG::Length`s, then each arc's `GetLength` (each
    /// `long long += double` converts the sum back, undefined outside the range).
    pub fn length(&self) -> ShapeResult<i64> {
        self.length_with(&mut ProductionHost)
    }

    /// [`Self::length`] with `host`.
    pub fn length_with(&self, host: &mut dyn SlcHost) -> ShapeResult<i64> {
        let mut l: i64 = 0;

        for i in 0..self.segment_count() {
            // Only include segments that aren't part of arc shapes
            if !self.is_arc_segment(i as u64)? {
                l = checked(l.checked_add(i64::from(self.segment_with(i, host)?.length()?)))?;
            }
        }

        for arc in &self.arcs {
            l = to_i64(l as f64 + arc.get_length()?)?;
        }

        Ok(l)
    }

    /// `Mirror( const VECTOR2I& aRef, FLIP_DIRECTION aFlipDirection )`: `-c + 2 * ref` for each
    /// point's coordinate, then each arc.
    pub fn mirror(&mut self, reference: Vector2I, direction: FlipDirection) -> ShapeResult<()> {
        let reflect = |c: i32, v: i32| -> ShapeResult<i32> {
            let negated = checked(c.checked_neg())?;
            checked(negated.checked_add(checked(v.checked_mul(2))?))
        };

        for pt in &mut self.points {
            if direction == FlipDirection::LeftRight {
                pt.x = reflect(pt.x, reference.x)?;
            } else {
                pt.y = reflect(pt.y, reference.y)?;
            }
        }

        for arc in &mut self.arcs {
            arc.mirror(reference, direction)?;
        }

        Ok(())
    }

    /// `Mirror( const SEG& axis )`.
    pub fn mirror_seg(&mut self, axis: &Seg) -> ShapeResult<()> {
        for pt in &mut self.points {
            *pt = axis.reflect_point(*pt)?;
        }

        for arc in &mut self.arcs {
            arc.mirror_seg(axis)?;
        }

        Ok(())
    }

    // Replace, Remove --------------------------------------------------------------------------------

    /// `Replace( int aStartIndex, int aEndIndex, const VECTOR2I& aP )`: `Remove`, then
    /// `Insert( aStartIndex, aP )` (the index converted to `size_t`).
    pub fn replace_point_with(
        &mut self,
        start_index: i32,
        end_index: i32,
        p: Vector2I,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        self.remove_range_with(start_index, end_index, host)?;
        self.insert_point_with(start_index as i64 as u64, p, host)
    }

    /// `Replace( int aStartIndex, int aEndIndex, const SHAPE_LINE_CHAIN& aLine )`: the range
    /// replaced by the line, without repeating a coincident first or last point; the line's arcs
    /// are appended and its arc indices offset.
    pub fn replace_chain_with(
        &mut self,
        start_index: i32,
        end_index: i32,
        line: &ShapeLineChain,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        let mut start_index = start_index;
        let mut end_index = end_index;

        // Neither sum can overflow: the index is negative and the count is not.
        if end_index < 0 {
            end_index += self.point_count();
        }

        if start_index < 0 {
            start_index += self.point_count();
        }

        // We only process lines in order in this house
        wx_assert(host, start_index <= end_index, &WX_ASSERT_REPLACE_ORDER)?;
        wx_assert(
            host,
            end_index < self.points.len() as i32,
            &WX_ASSERT_REPLACE_END,
        )?;

        let mut new_line = ShapeLineChain::copy_of(line)?;

        // Zero points to add?
        if new_line.point_count() == 0 {
            return self.remove_range_with(start_index, end_index, host);
        }

        // Remove coincident points in the new line
        if new_line.points[0] == self.point_s(i64::from(start_index))? {
            start_index = checked(start_index.checked_add(1))?;
            new_line.remove_range_with(0, 0, host)?;

            // Zero points to add?
            if new_line.point_count() == 0 {
                return self.remove_range_with(start_index, end_index, host);
            }
        }

        let back = *new_line.points.last().ok_or(ShapeError::Undefined)?;
        if back == self.point_s(i64::from(end_index))? && end_index > 0 {
            end_index -= 1;
            new_line.remove_range_with(-1, -1, host)?;
        }

        self.remove_range_with(start_index, end_index, host)?;

        // Zero points to add?
        if new_line.point_count() == 0 {
            return Ok(());
        }

        // The total new arcs index is added to the new arc indices
        let prev_arc_count = self.arcs.len() as i64;
        let mut new_shapes = Vec::new();
        new_shapes
            .try_reserve_exact(new_line.shapes.len())
            .map_err(|_| ShapeError::Allocation)?;
        new_shapes.extend_from_slice(&new_line.shapes);

        for shape_pair in &mut new_shapes {
            run_on_pair(shape_pair, |shape| {
                if *shape != SHAPE_IS_PT {
                    // ssize_t += size_t: modular.
                    *shape = shape.wrapping_add(prev_arc_count);
                }
                Ok(())
            })?;
        }

        let at = position(i64::from(start_index), self.shapes.len())?;
        self.shapes
            .try_reserve(new_shapes.len())
            .map_err(|_| ShapeError::Allocation)?;
        self.shapes.splice(at..at, new_shapes);
        let at = position(i64::from(start_index), self.points.len())?;
        self.points
            .try_reserve(new_line.points.len())
            .map_err(|_| ShapeError::Allocation)?;
        self.points.splice(at..at, new_line.points.iter().copied());
        self.append_arcs(&new_line.arcs)?;

        Ok(())
    }

    /// `Remove( int aStartIndex, int aEndIndex )`: remove the points of the range (negative
    /// indices count from the back), splitting arcs at the range's ends and converting the arcs
    /// it overlaps; the chain is opened during the removal and its closed state restored.
    pub fn remove_range_with(
        &mut self,
        start_index: i32,
        end_index: i32,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        if self.shapes.len() != self.points.len() {
            return host.on_assert(&WX_CHECK_REMOVE);
        }

        let mut start_index = start_index;
        let mut end_index = end_index;

        // Unwrap the chain first (correctly handling removing arc at
        // end of chain coincident with start)
        let closed_state = self.is_closed();
        self.set_closed_with(false, host)?;

        if end_index < 0 {
            end_index += self.point_count();
        }

        if start_index < 0 {
            start_index += self.point_count();
        }

        if start_index >= self.point_count()
            || end_index >= self.point_count()
            || start_index > end_index
        {
            return self.set_closed_with(closed_state, host);
        }

        // Split arcs, making arcs coincident
        let s = start_index as i64 as u64;
        if !self.is_arc_start(s)? && self.is_pt_on_arc(s) {
            self.split_arc_with(i64::from(start_index), false, host)?;
        }

        if self.is_shared_pt_impl(start_index as i64 as u64) {
            // Don't delete the shared point
            start_index = checked(start_index.checked_add(1))?;
        }

        let e = end_index as i64 as u64;
        if !self.is_arc_end(e)? && self.is_pt_on_arc(e) && end_index < self.point_count() - 1 {
            self.split_arc_with(i64::from(end_index) + 1, true, host)?;
        }

        if self.is_shared_pt_impl(end_index as i64 as u64) {
            // Don't delete the shared point
            end_index = checked(end_index.checked_sub(1))?;
        }

        if start_index > end_index {
            return self.set_closed_with(closed_state, host);
        }

        let mut extra_arcs: Vec<u64> = Vec::new();
        let mut log_arc_idx_removal = |shape_index: i64| -> ShapeResult<()> {
            if shape_index != SHAPE_IS_PT {
                if let Err(at) = extra_arcs.binary_search(&(shape_index as u64)) {
                    extra_arcs
                        .try_reserve_exact(1)
                        .map_err(|_| ShapeError::Allocation)?;
                    extra_arcs.insert(at, shape_index as u64);
                }
            }
            Ok(())
        };

        // Remove any overlapping arcs in the point range
        let mut i = start_index;
        loop {
            if i > end_index {
                break;
            }

            if self.is_shared_pt_impl(i as i64 as u64) {
                if i == start_index {
                    // Only remove the arc on the second index
                    log_arc_idx_removal(self.shape_s(i64::from(i))?.1)?;
                } else if i == end_index {
                    // Only remove the arc on the first index
                    log_arc_idx_removal(self.shape_s(i64::from(i))?.0)?;
                }
            } else {
                let pair = self.shape_s(i64::from(i))?;
                log_arc_idx_removal(pair.0)?;
                log_arc_idx_removal(pair.1)?;
            }

            if i == end_index {
                break;
            }
            i += 1;
        }

        for arc in extra_arcs {
            self.convert_arc(arc as i64)?;
        }

        // erase( begin() + aStartIndex, begin() + aEndIndex + 1 ): a valid range of each vector.
        let erase = |len: usize| -> ShapeResult<(usize, usize)> {
            let first = position(i64::from(start_index), len)?;
            let last = position(i64::from(end_index) + 1, len)?;
            if first > last {
                return Err(ShapeError::Undefined);
            }
            Ok((first, last))
        };
        let (first, last) = erase(self.shapes.len())?;
        self.shapes.drain(first..last);
        let (first, last) = erase(self.points.len())?;
        self.points.drain(first..last);

        self.set_closed_with(closed_state, host)
    }

    // Split, Find, ShapeCount, Segment, NextShape -----------------------------------------------------

    /// `Split( const VECTOR2I& aP, bool aExact = false )`: insert the point into the segment it
    /// lies on (within 1), returning its index, or -1.
    pub fn split_at_point(&mut self, p: Vector2I, exact: bool) -> ShapeResult<i32> {
        self.split_at_point_with(p, exact, &mut ProductionHost)
    }

    /// [`Self::split_at_point`] with `host`.
    pub fn split_at_point_with(
        &mut self,
        p: Vector2I,
        exact: bool,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<i32> {
        let mut ii: i32 = -1;
        let mut min_dist: i32 = 2;

        let found_index = self.find(p, 0)?;

        if found_index >= 0 && exact {
            return Ok(found_index);
        }

        for s in 0..self.segment_count() {
            let seg = self.segment_with(s, host)?;
            let dist = seg_distance(&seg, p, host.log())?;

            // make sure we are not producing a 'slightly concave' primitive. This might happen
            // if aP lies very close to one of already existing points.
            if dist < min_dist && seg.a != p && seg.b != p {
                min_dist = dist;
                if found_index < 0 || s < found_index {
                    ii = s;
                }
            }
        }

        if ii < 0 {
            ii = found_index;
        }

        if ii >= 0 {
            // Don't create duplicate points
            if self.get_point(ii)? == p {
                return Ok(ii);
            }

            let new_index = ii as u64 + 1;

            if self.is_arc_segment(ii as u64)? {
                let at = position(new_index as i64, self.points.len())?;
                self.points
                    .try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                self.points.insert(at, p);
                let arc = self.arc_index(ii as u64)?;
                let at = position(new_index as i64, self.shapes.len())?;
                self.shapes
                    .try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                self.shapes.insert(at, (arc, SHAPE_IS_PT));
                // Make the inserted point a shared point
                self.split_arc_with(new_index as i64, true, host)?;
            } else {
                self.insert_point_with(new_index, p, host)?;
            }

            return Ok(new_index as i32);
        }

        Ok(-1)
    }

    /// `Find( const VECTOR2I& aP, int aThreshold = 0 )`: the first point equal to (or within the
    /// threshold of) `aP`, or -1.
    pub fn find(&self, p: Vector2I, threshold: i32) -> ShapeResult<i32> {
        for s in 0..self.point_count() {
            if threshold == 0 {
                if self.cpoint(s)? == p {
                    return Ok(s);
                }
            } else if norm_of_difference(self.cpoint(s)?, p)? <= threshold {
                return Ok(s);
            }
        }

        Ok(-1)
    }

    /// `FindSegment( const VECTOR2I& aP, int aThreshold = 1 )`: the first segment within the
    /// threshold of `aP`, or -1.
    pub fn find_segment_with(
        &self,
        p: Vector2I,
        threshold: i32,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<i32> {
        for s in 0..self.segment_count() {
            if seg_distance(&self.segment_with(s, host)?, p, host.log())? <= threshold {
                return Ok(s);
            }
        }

        Ok(-1)
    }

    /// `ShapeCount`: the number of shapes (segments and arcs), 0 below two points.
    pub fn shape_count_with(&self, host: &mut dyn SlcHost) -> ShapeResult<i32> {
        if self.points.len() != self.shapes.len() {
            host.on_assert(&WX_CHECK_SHAPE_COUNT)?;
            return Ok(0);
        }

        if self.points.len() < 2 {
            return Ok(0);
        }

        let mut num_shapes = 1;
        let mut i = self.next_shape_with(0, host)?;

        while i != -1 {
            num_shapes += 1;
            i = self.next_shape_with(i, host)?;
        }

        Ok(num_shapes)
    }

    /// `Segment( int aIndex )`: a negative index counts from the back; an index outside the
    /// segments asserts and returns `SEG( back, back )` (or `SEG( 0, 0, 0, 0 )` when empty).
    pub fn segment_with(&self, index: i32, host: &mut dyn SlcHost) -> ShapeResult<Seg> {
        let seg_count = self.segment_count();
        let mut index = index;

        if index < 0 {
            index += seg_count;
        }

        if !(index < seg_count && index >= 0) {
            host.on_assert(&WX_CHECK_SEGMENT)?;
            return Ok(match self.points.last() {
                Some(back) => Seg::new(*back, *back),
                None => Seg::from_coords(0, 0, 0, 0),
            });
        }

        let i = index as usize;
        if index == (self.points.len() as u64).wrapping_sub(1) as i32 && self.closed {
            Ok(Seg::with_index(self.points[i], self.points[0], index))
        } else {
            Ok(Seg::with_index(
                *self.points.get(i).ok_or(ShapeError::Undefined)?,
                *self.points.get(i + 1).ok_or(ShapeError::Undefined)?,
                index,
            ))
        }
    }

    /// `NextShape( int aPointIndex )`: the point index of the next shape (segment or arc), or -1
    /// at the end (no wrap-around).
    pub fn next_shape(&self, point_index: i32) -> ShapeResult<i32> {
        self.next_shape_with(point_index, &mut ProductionHost)
    }

    /// [`Self::next_shape`] with `host`.
    pub fn next_shape_with(&self, point_index: i32, host: &mut dyn SlcHost) -> ShapeResult<i32> {
        let mut point_index = point_index;

        if point_index < 0 {
            point_index += self.point_count();
        }

        if point_index < 0 {
            return Ok(-1);
        }

        let last_index = self.point_count() - 1;

        // Last point?
        if point_index >= last_index {
            return Ok(-1); // we don't want to wrap around
        }

        if self.shape_s(i64::from(point_index))? == SHAPES_ARE_PT {
            if point_index == last_index - 1 {
                return Ok(if self.closed { last_index } else { -1 });
            }
            return Ok(point_index + 1);
        }

        let arc_start = point_index;

        // The second element should only get populated when the point is shared between two
        // shapes. If not a shared point, then the index should always go on the first element.
        if self.shape_s(i64::from(point_index))?.0 == SHAPE_IS_PT {
            host.on_assert(&WX_CHECK_NEXT_SHAPE)?;
            return Ok(-1);
        }

        let current_arc_idx = self.arc_index(point_index as u64)?;

        // Now skip the rest of the arc
        while point_index < last_index && self.arc_index(point_index as u64)? == current_arc_idx {
            point_index += 1;
        }

        let here = self.shape_s(i64::from(point_index))?;
        let index_still_on_arc = here.0 == current_arc_idx || here.1 == current_arc_idx;

        // We want the last vertex of the arc if the initial point was the start of one
        // Well-formed arcs should generate more than one point to travel above
        if point_index - arc_start > 1 && !index_still_on_arc {
            point_index -= 1;
        }

        if point_index == last_index {
            if !self.closed || self.is_arc_segment(point_index as u64)? {
                return Ok(-1); //no shape
            }
            return Ok(last_index); // Segment between last point and the start of the chain
        }

        Ok(point_index)
    }

    /// `SetPoint( int aIndex, const VECTOR2I& aPos )`: move the point (the index wraps once) and
    /// convert the arcs it belonged to.
    pub fn set_point(&mut self, index: i32, pos: Vector2I) -> ShapeResult<()> {
        let mut index = index;
        if index < 0 {
            index += self.point_count();
        } else if index >= self.point_count() {
            index -= self.point_count();
        }

        let p = self::index(i64::from(index), self.points.len())?;
        self.points[p] = pos;

        // run_on_pair( m_shapes[aIndex], ... ): the second element is read after the first
        // conversion changed it.
        let s = self::index(i64::from(index), self.shapes.len())?;
        let first = self.shapes[s].0;
        if first != SHAPE_IS_PT {
            self.convert_arc(first)?;
        }
        let second = self.shapes[s].1;
        if second != SHAPE_IS_PT {
            self.convert_arc(second)?;
        }

        Ok(())
    }

    /// `RemoveShape( int aPointIndex )`: remove the point's arc (from its start to its end) or the
    /// plain point.
    pub fn remove_shape_with(
        &mut self,
        point_index: i32,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        let mut point_index = point_index;
        if point_index < 0 {
            point_index += self.point_count();
        }

        if point_index >= self.point_count() || point_index < 0 {
            return Ok(()); // Invalid index, fail gracefully
        }

        if self.shape_s(i64::from(point_index))? == SHAPES_ARE_PT {
            return self.remove_range_with(point_index, point_index, host);
        }

        let mut start = point_index;
        let mut end = point_index;
        let arc_idx = self.arc_index(point_index as u64)? as i32;

        if !self.is_arc_start(start as u64)? {
            // aPointIndex is not a shared point, so iterate backwards to find the start of the arc
            while start > 0 && self.arc_index((i64::from(start) - 1) as u64)? == i64::from(arc_idx)
            {
                start -= 1;
            }
        }

        if !self.is_arc_end(end as u64)? || start == end {
            end = self.next_shape_with(end, host)?; // can be -1 to indicate end of chain
        }

        self.remove_range_with(start, end, host)
    }

    // Slice ------------------------------------------------------------------------------------------

    /// `Slice( int aStartIndex, int aEndIndex )`: `Slice( aStartIndex, aEndIndex,
    /// getArcPolygonizationMaxError() )`.
    pub fn slice(&self, start_index: i32, end_index: i32) -> ShapeResult<ShapeLineChain> {
        self.slice_with_error_with(
            start_index,
            end_index,
            get_arc_polygonization_max_error(),
            &mut ProductionHost,
        )
    }

    /// `Slice( int aStartIndex, int aEndIndex, int aMaxError )`: the sub-chain of the point range,
    /// arcs cut at the range's ends rebuilt around their centres.
    pub fn slice_with_error_with(
        &self,
        start_index: i32,
        end_index: i32,
        max_error: i32,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<ShapeLineChain> {
        let mut rv = ShapeLineChain::new();
        let mut start_index = start_index;
        let mut end_index = end_index;

        if end_index < 0 {
            end_index += self.point_count();
        }

        if start_index < 0 {
            start_index += self.point_count();
        }

        // Bad programmer checks
        for (ok, site) in [
            (start_index >= 0, &WX_CHECK_SLICE_START),
            (end_index >= 0, &WX_CHECK_SLICE_END),
            (
                start_index < self.point_count(),
                &WX_CHECK_SLICE_START_COUNT,
            ),
            (end_index < self.point_count(), &WX_CHECK_SLICE_END_COUNT),
            (end_index >= start_index, &WX_CHECK_SLICE_ORDER),
        ] {
            if !ok {
                host.on_assert(site)?;
                return Ok(ShapeLineChain::new());
            }
        }

        let num_points = self.point_count();

        if self.is_arc_segment(start_index as u64)? && !self.is_arc_start(start_index as u64)? {
            if start_index == end_index {
                rv.append(self.point_s(i64::from(start_index))?, false)?;
                return Ok(rv);
            }

            // Cutting in middle of an arc, lets split it
            let arc_to_split_index = self.arc_index(start_index as u64)?;
            let arc_to_split = self.arc(arc_to_split_index as u64)?;

            // Copy the points as arc points
            let mut i = start_index;
            while i <= end_index && arc_to_split_index == self.arc_index_s(i64::from(i))? {
                let p = self.point_s(i64::from(i))?;
                rv.points
                    .try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                rv.points.push(p);
                rv.shapes
                    .try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                rv.shapes.push((rv.arcs.len() as i64, SHAPE_IS_PT));
                rv.bbox.merge_point(p)?;
                i += 1;
            }

            // Create a new arc from the existing one, with different start point.
            let mut new_arc = ShapeArc::new();
            let new_arc_start = self.point_s(i64::from(start_index))?;

            // The slice may also finish inside this arc
            let new_arc_end = *rv.points.last().ok_or(ShapeError::Undefined)?;

            let center = arc_to_split.get_center();
            let clockwise = arc_to_split.is_clockwise()?;
            new_arc.construct_from_start_end_center(
                new_arc_start,
                new_arc_end,
                center,
                clockwise,
                0.0,
            )?;

            rv.push_arc(new_arc)?;

            start_index = checked(start_index.checked_add(rv.point_count()))?;
        }

        let mut i = start_index;
        while i <= end_index && i < num_points {
            if i == -1 {
                return Ok(rv); // NextShape reached the end
            }

            let next_shape = self.next_shape_with(i, host)?;
            let is_last_shape = next_shape < 0;

            if self.is_arc_start(i as u64)? {
                if (is_last_shape && end_index != (num_points - 1)) || (next_shape > end_index) {
                    if i == end_index {
                        // Single point on an arc, just append the single point
                        rv.append(self.point_s(i64::from(i))?, false)?;
                        return Ok(rv);
                    }

                    // Cutting in middle of an arc, lets split it
                    let arc_index = self.arc_index(i as u64)?;
                    let current_arc = self.arc(arc_index as u64)?;

                    // Copy the points as arc points
                    while i <= end_index && i < num_points {
                        if arc_index != self.arc_index(i as u64)? {
                            break;
                        }

                        let p = self.point_s(i64::from(i))?;
                        rv.points
                            .try_reserve_exact(1)
                            .map_err(|_| ShapeError::Allocation)?;
                        rv.points.push(p);
                        rv.shapes
                            .try_reserve_exact(1)
                            .map_err(|_| ShapeError::Allocation)?;
                        rv.shapes.push((rv.arcs.len() as i64, SHAPE_IS_PT));
                        rv.bbox.merge_point(p)?;
                        i += 1;
                    }

                    // Create a new arc from the existing one, with different end point.
                    let mut new_arc = ShapeArc::new();
                    let new_arc_end = self.point_s(i64::from(end_index))?;

                    let p0 = current_arc.get_p0();
                    let center = current_arc.get_center();
                    let clockwise = current_arc.is_clockwise()?;
                    new_arc.construct_from_start_end_center(
                        p0,
                        new_arc_end,
                        center,
                        clockwise,
                        0.0,
                    )?;

                    rv.push_arc(new_arc)?;

                    return Ok(rv);
                } else {
                    // append the whole arc
                    let current_arc = self.arc(self.arc_index(i as u64)? as u64)?;
                    rv.append_arc_with_error_with(current_arc, max_error, host)?;
                }

                if is_last_shape {
                    return Ok(rv);
                }
            } else {
                let on_arc = self.is_arc_segment(i as u64)?;
                wx_assert(host, !on_arc, &WX_ASSERT_SLICE_ARC)?;

                if i == start_index {
                    rv.append(self.point_s(i64::from(i))?, false)?;
                }

                let next_point_is_arc = if is_last_shape {
                    false
                } else {
                    self.is_arc_segment(next_shape as u64)?
                };

                if !next_point_is_arc && i < self.segment_count() && i < end_index {
                    let b = self.segment_with(i, host)?.b;
                    rv.append(b, false)?;
                }
            }

            i = self.next_shape_with(i, host)?;
        }

        let sizes = rv.points.len() == rv.shapes.len();
        wx_assert(host, sizes, &WX_ASSERT_SLICE_SIZES)?;

        Ok(rv)
    }

    // Append, Insert ---------------------------------------------------------------------------------

    /// `Append( const SHAPE_LINE_CHAIN& aOtherLine )`: the other line's arcs and points (its first
    /// point only when it differs from the last one, else its arc joins the last point), its arc
    /// indices offset, then `mergeFirstLastPointIfNeeded`. Appending a chain to itself is not
    /// expressible here (the C++ inserts a vector's own range into itself, a precondition
    /// violation).
    pub fn append_chain_with(
        &mut self,
        other_line: &ShapeLineChain,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        if other_line.point_count() == 0 {
            return Ok(());
        }

        let num_arcs = self.arcs.len() as i64;
        self.append_arcs(&other_line.arcs)?;

        let fix_shape_indices = |shape_indices: (i64, i64)| -> (i64, i64) {
            let fix = |index: i64| {
                if index != SHAPE_IS_PT {
                    index.wrapping_add(num_arcs)
                } else {
                    index
                }
            };
            (fix(shape_indices.0), fix(shape_indices.1))
        };

        if self.point_count() == 0 || other_line.cpoint(0)? != self.clast_point()? {
            let p = other_line.cpoint(0)?;
            self.points
                .try_reserve_exact(1)
                .map_err(|_| ShapeError::Allocation)?;
            self.points.push(p);
            let first = *other_line.shapes.first().ok_or(ShapeError::Undefined)?;
            self.shapes
                .try_reserve_exact(1)
                .map_err(|_| ShapeError::Allocation)?;
            self.shapes.push(fix_shape_indices(first));
            self.bbox.merge_point(p)?;
        } else if other_line.is_arc_segment(0)? {
            // Associate the new arc shape with the last point of this chain
            let first = other_line.shapes.first().ok_or(ShapeError::Undefined)?.0;
            let back = self.shapes.last_mut().ok_or(ShapeError::Undefined)?;
            if *back == SHAPES_ARE_PT {
                back.0 = first.wrapping_add(num_arcs);
            } else {
                back.1 = first.wrapping_add(num_arcs);
            }
        }

        for i in 1..other_line.point_count() {
            let p = other_line.cpoint(i)?;
            self.points
                .try_reserve_exact(1)
                .map_err(|_| ShapeError::Allocation)?;
            self.points.push(p);

            let arc_index = other_line.arc_index(i as u64)?;

            if arc_index != SHAPE_IS_PT {
                let shape = other_line.shape_s(i64::from(i))?;
                self.shapes
                    .try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                self.shapes.push(fix_shape_indices(shape));
            } else {
                self.shapes
                    .try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                self.shapes.push(SHAPES_ARE_PT);
            }

            self.bbox.merge_point(p)?;
        }

        self.merge_first_last_point_if_needed_with(host)
    }

    /// `Append( const SHAPE_ARC& aArc )`: `Append( aArc, getArcPolygonizationMaxError() )`.
    pub fn append_arc_with(&mut self, arc: &ShapeArc, host: &mut dyn SlcHost) -> ShapeResult<()> {
        self.append_arc_with_error_with(arc, get_arc_polygonization_max_error(), host)
    }

    /// `Append( const SHAPE_ARC& aArc, int aMaxError )`: the arc's polyline, with the arc (width
    /// 0) attached when it has more than two points.
    pub fn append_arc_with_error_with(
        &mut self,
        arc: &ShapeArc,
        max_error: i32,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        let mut chain = arc.convert_to_polyline(max_error, None)?;

        if chain.point_count() > 2 {
            chain.push_arc(ShapeArc::copy_of(arc)?)?;
            if let Some(last) = chain.arcs.last_mut() {
                Shape::set_width(last, 0);
            }

            for sh in &mut chain.shapes {
                sh.0 = 0;
            }
        }

        self.append_chain_with(&chain, host)
    }

    /// `Insert( size_t aVertex, const VECTOR2I& aP )`: append at the end, else insert a plain
    /// point (splitting the arc it lands in).
    pub fn insert_point_with(
        &mut self,
        vertex: u64,
        p: Vector2I,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        if vertex == self.points.len() as u64 {
            return self.append(p, false);
        }

        if vertex >= self.points.len() as u64 {
            return host.on_assert(&WX_CHECK_INSERT_POINT);
        }

        if vertex > 0 && self.is_pt_on_arc(vertex) {
            self.split_arc_with(vertex as i64, false, host)?;
        }

        //@todo need to check we aren't creating duplicate points
        let at = position(vertex as i64, self.points.len())?;
        self.points
            .try_reserve_exact(1)
            .map_err(|_| ShapeError::Allocation)?;
        self.points.insert(at, p);
        let at = position(vertex as i64, self.shapes.len())?;
        self.shapes
            .try_reserve_exact(1)
            .map_err(|_| ShapeError::Allocation)?;
        self.shapes.insert(at, SHAPES_ARE_PT);

        Ok(())
    }

    /// `Insert( size_t aVertex, const SHAPE_ARC& aArc )`: `Insert( aVertex, aArc,
    /// getArcPolygonizationMaxError() )`.
    pub fn insert_arc_with(
        &mut self,
        vertex: u64,
        arc: &ShapeArc,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        self.insert_arc_with_error_with(vertex, arc, get_arc_polygonization_max_error(), host)
    }

    /// `Insert( size_t aVertex, const SHAPE_ARC& aArc, int aMaxError )`: the arc (width 0) placed
    /// after the frontmost arc reference, the later indices renumbered, and its polyline inserted
    /// at the vertex. The search loop runs from `m_shapes.rbegin()` to `m_shapes.rend() + aVertex`,
    /// which for any vertex but 0 runs past the vector's start (undefined).
    pub fn insert_arc_with_error_with(
        &mut self,
        vertex: u64,
        arc: &ShapeArc,
        max_error: i32,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<()> {
        if vertex >= self.points.len() as u64 {
            return host.on_assert(&WX_CHECK_INSERT_ARC);
        }

        if vertex > 0 && self.is_pt_on_arc(vertex) {
            self.split_arc_with(vertex as i64, false, host)?;
        }

        // Step 1: Find the position for the new arc in the existing arc vector
        if vertex != 0 {
            return Err(ShapeError::Undefined);
        }

        let mut arc_pos = self.arcs.len() as i64;

        for sh in self.shapes.iter().rev() {
            if *sh != SHAPES_ARE_PT {
                arc_pos = sh.0.max(sh.1);
                arc_pos = checked(arc_pos.checked_add(1))?;
            }
        }

        //Increment all arc indices before inserting the new arc
        for sh in &mut self.shapes {
            run_on_pair(sh, |index| {
                if *index >= arc_pos {
                    *index = checked(index.checked_add(1))?;
                }
                Ok(())
            })?;
        }

        let mut arc_copy = ShapeArc::copy_of(arc)?;
        Shape::set_width(&mut arc_copy, 0);
        self.insert_arc_at(arc_pos, arc_copy)?;

        // Step 2: Add the arc polyline points to the chain
        //@todo need to check we aren't creating duplicate points at start or end
        let chain = arc.convert_to_polyline(max_error, None)?;
        let at = position(vertex as i64, self.points.len())?;
        self.points
            .try_reserve(chain.points.len())
            .map_err(|_| ShapeError::Allocation)?;
        self.points.splice(at..at, chain.points.iter().copied());

        // Step 3: Add the vector of indices to the shape vector
        //@todo need to check we aren't creating duplicate points at start or end
        let count = allocation_size(chain.point_count())?;
        let at = position(vertex as i64, self.shapes.len())?;
        self.shapes
            .try_reserve(count)
            .map_err(|_| ShapeError::Allocation)?;
        self.shapes
            .splice(at..at, core::iter::repeat_n((arc_pos, SHAPE_IS_PT), count));

        Ok(())
    }

    // Intersect -------------------------------------------------------------------------------------

    /// `Intersect( const SEG& aSeg, std::vector<INTERSECTION>& aIp )`: append the intersections
    /// with every segment whose box overlaps the segment's, then sort the whole vector by the
    /// rounded/capped distance from `aSeg.A` (the nested header comparator); returns its size.
    pub fn intersect_seg(&self, seg: &Seg, ip: &mut Vec<Intersection>) -> ShapeResult<i32> {
        let seg_count = self.segment_count();
        let pt_count = self.points.len() as i32;

        let seg_min_x = seg.a.x.min(seg.b.x);
        let seg_max_x = seg.a.x.max(seg.b.x);
        let seg_min_y = seg.a.y.min(seg.b.y);
        let seg_max_y = seg.a.y.max(seg.b.y);

        for s in 0..seg_count {
            let pt_a = self.point_s(i64::from(s))?;
            let pt_b = self.point_s(i64::from(if s + 1 < pt_count { s + 1 } else { 0 }))?;

            if pt_a.x.max(pt_b.x) < seg_min_x
                || pt_a.x.min(pt_b.x) > seg_max_x
                || pt_a.y.max(pt_b.y) < seg_min_y
                || pt_a.y.min(pt_b.y) > seg_max_y
            {
                continue;
            }

            if let Some(p) = Seg::with_index(pt_a, pt_b, s).intersect(seg, false, false)? {
                let is = Intersection {
                    valid: true,
                    index_our: s,
                    index_their: -1,
                    is_corner_our: false,
                    is_corner_their: false,
                    p,
                };
                ip.try_reserve(1).map_err(|_| ShapeError::Allocation)?;
                ip.try_reserve_exact(1)
                    .map_err(|_| ShapeError::Allocation)?;
                ip.push(is);
            }
        }

        sort_by_origin_distance(ip, seg.a)?;

        Ok(ip.len() as i32)
    }

    /// `Intersects( const SEG& aSeg )`: whether any segment whose box overlaps the segment's
    /// intersects it.
    pub fn intersects_seg(&self, seg: &Seg) -> ShapeResult<bool> {
        let seg_count = self.segment_count();
        let pt_count = self.points.len() as i32;

        let seg_min_x = seg.a.x.min(seg.b.x);
        let seg_max_x = seg.a.x.max(seg.b.x);
        let seg_min_y = seg.a.y.min(seg.b.y);
        let seg_max_y = seg.a.y.max(seg.b.y);

        for s in 0..seg_count {
            let pt_a = self.point_s(i64::from(s))?;
            let pt_b = self.point_s(i64::from(if s + 1 < pt_count { s + 1 } else { 0 }))?;

            if pt_a.x.max(pt_b.x) < seg_min_x
                || pt_a.x.min(pt_b.x) > seg_max_x
                || pt_a.y.max(pt_b.y) < seg_min_y
                || pt_a.y.min(pt_b.y) > seg_max_y
            {
                continue;
            }

            if Seg::new(pt_a, pt_b).intersects(seg)? {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// `Intersect( const SHAPE_LINE_CHAIN& aChain, std::vector<INTERSECTION>& aIp,
    /// bool aExcludeColinearAndTouching = false, BOX2I* aChainBBox = nullptr )`: append every
    /// intersection of our segments with theirs (collinear overlaps as the contained end points
    /// unless excluded); their segments are scanned in libstdc++ `std::sort` order of their
    /// minimum x. Returns the vector's size.
    pub fn intersect_chain(
        &self,
        chain: &ShapeLineChain,
        ip: &mut Vec<Intersection>,
        exclude_colinear_and_touching: bool,
        chain_bbox: Option<&Box2I>,
    ) -> ShapeResult<i32> {
        self.intersect_chain_with(
            chain,
            ip,
            exclude_colinear_and_touching,
            chain_bbox,
            &PINNED_LOG,
        )
    }

    /// [`Self::intersect_chain`] with `log` as the wx host of the `KiROUND` in `SEG::Contains`.
    pub fn intersect_chain_with(
        &self,
        chain: &ShapeLineChain,
        ip: &mut Vec<Intersection>,
        exclude_colinear_and_touching: bool,
        chain_bbox: Option<&Box2I>,
        log: &dyn KimathLog,
    ) -> ShapeResult<i32> {
        let our_seg_count = self.segment_count();
        let their_seg_count = chain.segment_count();

        if our_seg_count == 0 || their_seg_count == 0 {
            return Ok(0);
        }

        let bb_other = match chain_bbox {
            Some(b) => Box2IMinMax::from_box(b)?,
            None => Box2IMinMax::from_box(&Shape::bbox(chain, 0)?)?,
        };
        let our_pt_count = self.points.len() as i32;
        let their_pt_count = chain.points.len() as i32;
        let their_pts = &chain.points;

        let count = allocation_size(their_seg_count)?;
        let mut their_segs: Vec<Seg> = Vec::new();
        their_segs
            .try_reserve_exact(count)
            .map_err(|_| ShapeError::Allocation)?;
        let mut sorted: Vec<SegExtent> = Vec::new();
        sorted
            .try_reserve_exact(count)
            .map_err(|_| ShapeError::Allocation)?;

        // Pre-build SEGs for the other chain so each is constructed exactly once
        for i in 0..their_seg_count {
            let pa = *their_pts.get(i as usize).ok_or(ShapeError::Undefined)?;
            let pb = *their_pts
                .get(if i + 1 < their_pt_count { i + 1 } else { 0 } as usize)
                .ok_or(ShapeError::Undefined)?;
            their_segs.push(Seg::with_index(pa, pb, i));
        }

        // Compact extent array for cache-friendly scanning, sorted by minX
        for (i, s) in their_segs.iter().enumerate() {
            sorted.push(SegExtent {
                min_x: s.a.x.min(s.b.x),
                max_x: s.a.x.max(s.b.x),
                min_y: s.a.y.min(s.b.y),
                max_y: s.a.y.max(s.b.y),
                seg_idx: i as i32,
            });
        }

        stl_sort(&mut sorted, |a, b| a.min_x < b.min_x);

        for s1 in 0..our_seg_count {
            let a1 = self.point_s(i64::from(s1))?;
            let b1 = self.point_s(i64::from(if s1 + 1 < our_pt_count { s1 + 1 } else { 0 }))?;

            let our_min_x = a1.x.min(b1.x);
            let our_max_x = a1.x.max(b1.x);
            let our_min_y = a1.y.min(b1.y);
            let our_max_y = a1.y.max(b1.y);

            if our_max_x < bb_other.left
                || our_min_x > bb_other.right
                || our_max_y < bb_other.top
                || our_min_y > bb_other.bottom
            {
                continue;
            }

            let a = Seg::with_index(a1, b1, s1);

            // Find the right boundary in the sorted extents: first entry where minX > ourMaxX.
            // Everything past this point is too far right to overlap.
            let right_end = sorted.partition_point(|e| our_max_x >= e.min_x);

            for jt in &sorted[..right_end] {
                if jt.max_x < our_min_x || jt.max_y < our_min_y || jt.min_y > our_max_y {
                    continue;
                }

                let b = their_segs[jt.seg_idx as usize];

                let mut is = Intersection {
                    index_our: s1,
                    index_their: jt.seg_idx,
                    is_corner_our: false,
                    is_corner_their: false,
                    valid: true,
                    ..Intersection::default()
                };

                let p = a.intersect(&b, false, false)?;

                if !exclude_colinear_and_touching && a.collinear(&b)? {
                    if a.contains_point_with(b.a, 3, log)? {
                        is.p = b.a;
                        is.is_corner_their = true;
                        ip.try_reserve_exact(1)
                            .map_err(|_| ShapeError::Allocation)?;
                        ip.push(is);
                    }

                    if a.contains_point_with(b.b, 3, log)? {
                        is.p = b.b;
                        is.index_their += 1;
                        is.is_corner_their = true;
                        ip.try_reserve_exact(1)
                            .map_err(|_| ShapeError::Allocation)?;
                        ip.push(is);
                    }

                    if b.contains_point_with(a.a, 3, log)? {
                        is.p = a.a;
                        is.is_corner_our = true;
                        ip.try_reserve_exact(1)
                            .map_err(|_| ShapeError::Allocation)?;
                        ip.push(is);
                    }

                    if b.contains_point_with(a.b, 3, log)? {
                        is.p = a.b;
                        is.index_our += 1;
                        is.is_corner_our = true;
                        ip.try_reserve_exact(1)
                            .map_err(|_| ShapeError::Allocation)?;
                        ip.push(is);
                    }
                } else if let Some(p) = p {
                    is.p = p;
                    is.is_corner_our = false;
                    is.is_corner_their = false;

                    if p == a.a {
                        is.is_corner_our = true;
                    }

                    if p == a.b {
                        is.is_corner_our = true;
                        is.index_our += 1;
                    }

                    if p == b.a {
                        is.is_corner_their = true;
                    }

                    if p == b.b {
                        is.is_corner_their = true;
                        is.index_their += 1;
                    }

                    ip.try_reserve_exact(1)
                        .map_err(|_| ShapeError::Allocation)?;
                    ip.push(is);
                }
            }
        }

        Ok(ip.len() as i32)
    }

    // PathLength, PointInside -------------------------------------------------------------------------

    /// `PathLength( const VECTOR2I& aP, int aIndex = -1 )`: the length along the chain to `aP` on
    /// the segment with the given index (or the first segment containing it), or -1.
    pub fn path_length_with(
        &self,
        p: Vector2I,
        index: i32,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<i32> {
        let mut sum: i32 = 0;

        for i in 0..self.segment_count() {
            let seg = self.segment_with(i, host)?;
            let index_match = if index >= 0 {
                if index == self.segment_count() {
                    i == self.segment_count() - 1
                } else {
                    i == index
                }
            } else {
                seg.contains_point_with(p, 3, host.log())?
            };

            if index_match {
                sum = checked(sum.checked_add(norm_of_difference(p, seg.a)?))?;
                return Ok(sum);
            }

            sum = checked(sum.checked_add(seg.length()?))?;
        }

        Ok(-1)
    }

    /// `SHAPE_LINE_CHAIN::PointInside( const VECTOR2I& aPt, int aAccuracy = 0,
    /// bool aUseBBoxCache = false )`: the override of `SHAPE_LINE_CHAIN_BASE::PointInside`, an
    /// even-odd ray test along +x over the points directly, then `PointOnEdge` when the accuracy
    /// exceeds 1.
    pub fn point_inside(
        &self,
        pt: Vector2I,
        accuracy: i32,
        use_bbox_cache: bool,
    ) -> ShapeResult<bool> {
        self.point_inside_chain_with(pt, accuracy, use_bbox_cache, &PINNED_LOG)
    }

    /// [`Self::point_inside`] with `log` as the wx host of the `KiROUND`s it reaches.
    pub fn point_inside_chain_with(
        &self,
        pt: Vector2I,
        accuracy: i32,
        use_bbox_cache: bool,
        log: &dyn KimathLog,
    ) -> ShapeResult<bool> {
        if use_bbox_cache && !self.bbox.contains(pt)? {
            return Ok(false);
        }

        let point_count = self.points.len() as i32;

        if !self.closed || point_count < 3 {
            return Ok(false);
        }

        // Direct access to m_points avoids virtual GetPoint() dispatch and per-call bounds checking
        let pts = &self.points;
        let mut inside = false;
        let mut i: i32 = 0;

        while i < point_count {
            let p1 = *pts.get(i as usize).ok_or(ShapeError::Undefined)?;
            i += 1;
            let p2 = *pts
                .get(if i == point_count { 0 } else { i } as usize)
                .ok_or(ShapeError::Undefined)?;
            let diff = p2.checked_sub(p1)?;

            if diff.y == 0 {
                continue;
            }

            let d = util::rescale(diff.x, checked(pt.y.checked_sub(p1.y))?, diff.y)?;

            if ((p1.y >= pt.y) != (p2.y >= pt.y)) && checked(pt.x.checked_sub(p1.x))? < d {
                inside = !inside;
            }
        }

        if accuracy <= 1 {
            Ok(inside)
        } else {
            Ok(inside || edge_containing_point_base_with(self, pt, accuracy, log)? >= 0)
        }
    }
}

#[cfg(test)]
mod allocation_tests {
    use super::*;

    #[test]
    fn vector_count_conversion_is_a_resource_failure() {
        assert_eq!(allocation_size(-1), Err(ShapeError::Allocation));
        assert_eq!(allocation_size(i32::MIN), Err(ShapeError::Allocation));
        assert_eq!(allocation_size(0), Ok(0));
        assert_eq!(allocation_size(i32::MAX), Ok(i32::MAX as usize));
    }

    #[test]
    fn failed_reservation_retains_arc_capacity_and_members() {
        let mut chain = ShapeLineChain::new();
        assert_eq!(chain.append(Vector2I::new(9, 7), false), Ok(()));
        let points = chain.points.clone();
        let shapes = chain.shapes.clone();
        let bbox = chain.bbox;
        let result = chain.grow_arcs_with(1, |arcs, extra| {
            assert!(arcs.is_empty());
            assert_eq!(extra, 1);
            // A deterministic allocator boundary failure on an otherwise valid growth.
            Err(ShapeError::Allocation)
        });
        assert_eq!(result, Err(ShapeError::Allocation));
        assert_eq!(chain.arcs_capacity, 0);
        assert!(chain.arcs.is_empty());
        assert_eq!(chain.points, points);
        assert_eq!(chain.shapes, shapes);
        assert_eq!(chain.bbox.origin(), bbox.origin());
        assert_eq!(chain.bbox.size(), bbox.size());
        assert_eq!(chain.grow_arcs(usize::MAX), Err(ShapeError::Allocation));
        assert_eq!(chain.arcs_capacity, 0);
        assert_eq!(chain.grow_arcs(1), Ok(()));
        assert_eq!(chain.arcs_capacity, 1);
    }
}
