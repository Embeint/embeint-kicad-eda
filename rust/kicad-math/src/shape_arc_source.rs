// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/shape_arc.cpp.
// Copyright (C) 2017 CERN, author Tomasz Wlostowski.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The out-of-line `SHAPE_ARC` members (libs/kimath/src/geometry/shape_arc.cpp) at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, owned by
//! `libs.kimath.src.geometry.shape_arc.application.ui.p001`.
//!
//! Every definition of shape_arc.cpp is here, in source order, on the [`ShapeArc`] type of the
//! header unit (`libs.kimath.include.geometry.application.ui.p003`, [`crate::shape_arc`]). The
//! header's `Shape` overrides that are out of line (`Collide`, `BBox`, `Rotate`, `Move`, the copy
//! constructor behind `Clone`) forward to these bodies.
//!
//! Callees are the accepted ports: `CalcArcCenter` and `RotatePoint` (trigo.cpp / trigo.h),
//! `SEG` (seg.h / seg.cpp), `CIRCLE` (circle.cpp), `SHAPE_CIRCLE::Collide` (shape_circle.h),
//! `BOX2`, `VECTOR2`, `EDA_ANGLE`, `KiROUND` and the glibc 2.39 `sin` through the forward-only
//! [`crate::reference_libm`] facade.
//! A `KiROUND` overflow keeps the math util unit's `kimathLogOverflow` deferral.
//!
//! Calls into units that are not ported return [`ShapeError::Unported`] naming their owner:
//! `GetArcToSegmentCount` and `CircleToEndSegmentDeltaRadius` (geometry_utils.cpp, in
//! `ConvertToPolyline` once the arc is not approximated by one segment; the radius argument is
//! converted to `int` first), `SHAPE::NearestPoints` (shape_nearest_points.cpp, called on the
//! rectangle's outline in `NearestPoints( const SHAPE_RECT& )`) and `TransformArcToPolygon`
//! (convert_basic_shapes_to_polygon.cpp, the whole body of `TransformToPolygon`, which takes no
//! `SHAPE_POLY_SET` argument because that type has no Rust port yet).
//!
//! `SHAPE_RECT` has no Rust type yet either. `NearestPoints( const SHAPE_RECT& )` uses only
//! `aRect.Outline()` (shape_rect.cpp), so it takes the rectangle as [`RectOutline`]; an
//! implementation without that unit defers through [`deferred_rect_outline`]. Its
//! `SHAPE::NearestPoints` callee is [`LineChainNearestPoints`], [`deferred_line_chain_nearest_points`]
//! in production; the rest of the body runs once both return.
//!
//! The failed `wxASSERT_MSG` of the two-segment constructor first calls the wx assertion
//! handler, a host effect: the caller supplies it as `on_assert` ([`OnAssert`]), which receives
//! the arguments of that `wxOnAssert` call ([`WX_ASSERT_SEGMENTS`]). The production callee
//! [`deferred_assert`] defers; only when a host returns does the body continue.
//!
//! Signed `int`/`int64_t` overflow, `std::abs` of the minimum and out-of-range floating-to-integer
//! conversions are undefined in the C++ and are refused with [`ShapeError::Undefined`] at the
//! first such operation, in the C++ evaluation order.
use crate::box2::Box2I;
use crate::circle::Circle;
use crate::eda_angle::{EdaAngle, GeometryError, ANGLE_0, ANGLE_360, ANGLE_90};
use crate::fp;
use crate::mirror::FlipDirection;
use crate::reference_libm;
use crate::seg::{Ecoord, Seg};
use crate::shape::{unported, Shape, ShapeError, ShapeResult};
use crate::shape_arc::ShapeArc;
use crate::shape_circle::ShapeCircle;
use crate::shape_line_chain::ShapeLineChain;
use crate::stream::{insert_str, StreamError, StreamInsert, StreamState};
use crate::trigo::{self, TrigoError};
use crate::trigo_header;
use crate::util;
use crate::vector::{Vector2, Vector2D, Vector2I, Vector2L, VectorDomainError};

/// This unit.
pub const UNIT: &str = "libs.kimath.src.geometry.shape_arc.application.ui.p001";
/// Owner of geometry_utils.cpp (`GetArcToSegmentCount`, `CircleToEndSegmentDeltaRadius`).
pub const GEOMETRY_UTILS_UNIT: &str = "libs.kimath.src.geometry.geometry_utils.application.ui.p001";
/// Owner of shape_rect.cpp (`SHAPE_RECT::Outline`).
pub const SHAPE_RECT_UNIT: &str = "libs.kimath.src.geometry.shape_rect.application.ui.p001";
/// Owner of shape_nearest_points.cpp (`SHAPE::NearestPoints( const SHAPE*, ... )`).
pub const SHAPE_NEAREST_POINTS_UNIT: &str =
    "libs.kimath.src.geometry.shape_nearest_points.application.ui.p001";
/// Owner of convert_basic_shapes_to_polygon.cpp (`TransformArcToPolygon`).
pub const CONVERT_UNIT: &str =
    "libs.kimath.src.convert_basic_shapes_to_polygon.application.ui.p001";
/// The upstream symbol of the host assertion effect of a failed `wxASSERT_MSG`.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// `(double) std::numeric_limits<int>::max() / 2.0`, the "very large radius" bound
/// (`(double)INT_MAX/2.0` in `update_values`): 1073741823.5.
const HALF_INT_MAX: f64 = 2_147_483_647.0 / 2.0;

/// The arguments one `wxASSERT_MSG( cond, msg )` passes to `wxOnAssert` when
/// `wxTheAssertHandler` is set (wx 3.2 `wxASSERT_MSG_AT`: `#cond` and the message). `__FILE__`
/// is the compiler's spelling of the shape_arc.cpp path and is left to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxAssert {
    /// `__LINE__` in the pinned shape_arc.cpp.
    pub line: u32,
    /// `__WXFUNCTION__` (`__FUNCTION__`; GCC spells a constructor's as the class name).
    pub function: &'static str,
    /// `#cond`.
    pub condition: &'static str,
    /// The message.
    pub message: &'static str,
}

/// shape_arc.cpp:124, `SHAPE_ARC( const SEG&, const SEG&, int, int )`.
pub const WX_ASSERT_SEGMENTS: WxAssert = WxAssert {
    line: 124,
    function: "SHAPE_ARC",
    condition: "false",
    message: "The input segments do not intersect or one is zero length.",
};

/// The `wxOnAssert` callee: `Ok` when the host's handler returned.
pub type OnAssert<'c> = dyn FnMut(&WxAssert) -> ShapeResult<()> + 'c;

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the macro's
/// expansion is this unit's own body, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> ShapeResult<()> {
    // UNPORTED(libs.kimath.src.geometry.shape_arc.application.ui.p001): wxOnAssert
    unported(WX_ON_ASSERT, UNIT)
}

/// `BOX2I_MINMAX( const SHAPE_ARC& aArc )` (box2_minmax.h) takes `aArc.BBox()`, with the default
/// clearance 0: the dependency boundary [`crate::box2::ArcBoundingBox`] that the BOX2 header
/// port left to this unit.
impl crate::box2::ArcBoundingBox for ShapeArc {
    fn bbox(&self) -> crate::util::Result<Box2I> {
        self.bbox_impl(0).map_err(|e| match e {
            ShapeError::Unported { upstream, unit } => {
                VectorDomainError::Unported { upstream, unit }
            }
            ShapeError::Undefined => VectorDomainError::IntegerOverflow,
        })
    }
}

/// The `const SHAPE_RECT& aRect` of `NearestPoints( const SHAPE_RECT& )`, which calls only
/// `aRect.Outline()`. `SHAPE_RECT` (shape_rect.h) has no Rust type yet and its out-of-line
/// `Outline` (shape_rect.cpp) builds a `SHAPE_POLY_SET`; the shape_rect unit implements this on
/// its type, and until then an implementation returns [`deferred_rect_outline`].
pub trait RectOutline {
    /// `const SHAPE_LINE_CHAIN SHAPE_RECT::Outline() const`.
    fn outline(&self) -> ShapeResult<ShapeLineChain>;
}

/// `SHAPE_RECT::Outline` without the shape_rect unit: deferred.
pub fn deferred_rect_outline() -> ShapeResult<ShapeLineChain> {
    // UNPORTED(libs.kimath.src.geometry.shape_rect.application.ui.p001): SHAPE_RECT::Outline
    unported("SHAPE_RECT::Outline", SHAPE_RECT_UNIT)
}

/// `bool SHAPE::NearestPoints( const SHAPE* aOther, VECTOR2I& aPtThis, VECTOR2I& aPtOther )
/// const` (shape_nearest_points.cpp), as `NearestPoints( const SHAPE_RECT& )` calls it: `this`
/// is the rectangle's outline, `aOther` the arc.
pub type LineChainNearestPoints<'c> =
    dyn FnMut(&ShapeLineChain, &dyn Shape, &mut Vector2I, &mut Vector2I) -> ShapeResult<bool> + 'c;

/// The production `SHAPE::NearestPoints` callee: deferred until shape_nearest_points.cpp is
/// ported.
pub fn deferred_line_chain_nearest_points(
    _this: &ShapeLineChain,
    _other: &dyn Shape,
    _pt_this: &mut Vector2I,
    _pt_other: &mut Vector2I,
) -> ShapeResult<bool> {
    // UNPORTED(libs.kimath.src.geometry.shape_nearest_points.application.ui.p001): SHAPE::NearestPoints
    unported(
        "SHAPE::NearestPoints(const SHAPE*, VECTOR2I&, VECTOR2I&) const",
        SHAPE_NEAREST_POINTS_UNIT,
    )
}

impl From<TrigoError> for ShapeError {
    fn from(error: TrigoError) -> Self {
        match error {
            TrigoError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            TrigoError::Undefined => Self::Undefined,
        }
    }
}

impl From<GeometryError> for ShapeError {
    fn from(error: GeometryError) -> Self {
        match error {
            GeometryError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            _ => Self::Undefined,
        }
    }
}

fn checked<T>(value: Option<T>) -> ShapeResult<T> {
    value.ok_or(ShapeError::Undefined)
}

/// The implicit `double -> int` conversion (truncation toward zero), undefined for a NaN or a
/// truncated value outside `int`.
fn double_to_int(value: f64) -> ShapeResult<i32> {
    if value.is_nan() {
        return Err(ShapeError::Undefined);
    }
    let t = value.trunc();
    if !(-2_147_483_648.0..2_147_483_648.0).contains(&t) {
        return Err(ShapeError::Undefined);
    }
    Ok(t as i32)
}

/// The exact `int -> double` vector conversion (`VECTOR2D( const VECTOR2I& )`).
fn dvec(v: Vector2I) -> Vector2D {
    Vector2::new(f64::from(v.x), f64::from(v.y))
}

/// `VECTOR2L( v )`.
fn lvec(v: Vector2I) -> Vector2L {
    Vector2::new(i64::from(v.x), i64::from(v.y))
}

/// `VECTOR2L - VECTOR2I` and `VECTOR2I - VECTOR2L`: `int64_t` components of `int` values, which
/// cannot overflow.
fn lsub(a: Vector2L, b: Vector2L) -> Vector2L {
    Vector2::new(a.x - b.x, a.y - b.y)
}

/// `VECTOR2D( const VECTOR2L& )`: `static_cast<double>` of each component (exact below 2^53;
/// these are differences of `int` values).
fn ltod(v: Vector2L) -> Vector2D {
    Vector2::new(v.x as f64, v.y as f64)
}

/// `EDA_ANGLE( const VECTOR2D& )` of an integer vector.
fn angle_of(v: Vector2I) -> ShapeResult<EdaAngle> {
    Ok(EdaAngle::from_vector(dvec(v))?)
}

/// `EDA_ANGLE( const VECTOR2D& )` of an `int64_t` vector.
fn angle_of_l(v: Vector2L) -> ShapeResult<EdaAngle> {
    Ok(EdaAngle::from_vector(ltod(v))?)
}

/// `KiROUND<double, int>( v )`, logging on overflow.
fn round(value: f64) -> ShapeResult<i32> {
    Ok(util::round_i32(value)?)
}

/// `CIRCLE( const VECTOR2I& aCenter, int aRadius )` with the `double` radius converted
/// implicitly.
fn circle_of(center: Vector2I, radius: f64) -> ShapeResult<Circle> {
    Ok(Circle::with_center_radius(center, double_to_int(radius)?))
}

/// `( a - b ).SquaredEuclideanNorm()` of two `VECTOR2I`.
fn squared_norm_of_difference(a: Vector2I, b: Vector2I) -> ShapeResult<Ecoord> {
    Ok(a.try_sub(b)?.squared_euclidean_norm()?)
}

/// `( aPtB - aPtA ).Resize( aLength )` added to `aPtA`.
fn adjust_towards(a: &mut Vector2I, b: Vector2I, length: i32) -> ShapeResult<()> {
    let dir = b.try_sub(*a)?.resize(length)?;
    a.add_assign(dir)?;
    Ok(())
}

/// `GetArcToSegmentCount( int aRadius, int aErrorMax, const EDA_ANGLE& aArcAngle )`
/// (geometry_utils.cpp). The caller converts its `double` radius to `int` before the call.
fn get_arc_to_segment_count(
    _radius: i32,
    _error_max: i32,
    _arc_angle: EdaAngle,
) -> ShapeResult<i32> {
    // UNPORTED(libs.kimath.src.geometry.geometry_utils.application.ui.p001): GetArcToSegmentCount
    unported(
        "GetArcToSegmentCount(int, int, const EDA_ANGLE&)",
        GEOMETRY_UTILS_UNIT,
    )
}

/// `CircleToEndSegmentDeltaRadius( int aInnerCircleRadius, int aSegCount )`
/// (geometry_utils.cpp). The caller converts its `double` radius to `int` before the call.
fn circle_to_end_segment_delta_radius(_radius: i32, _seg_count: i32) -> ShapeResult<f64> {
    // UNPORTED(libs.kimath.src.geometry.geometry_utils.application.ui.p001): CircleToEndSegmentDeltaRadius
    unported(
        "CircleToEndSegmentDeltaRadius(int, int)",
        GEOMETRY_UTILS_UNIT,
    )
}

/// Arguments of `SHAPE_ARC::Collide`'s out-parameters, reborrowed per candidate.
fn reborrow<'a, T>(value: &'a mut Option<&mut T>) -> Option<&'a mut T> {
    value.as_deref_mut()
}

/// `std::ostream& operator<<( std::ostream& aStream, const SHAPE_ARC& aArc )`:
/// `"Arc( P0=" << GetP0() << " P1=" << GetP1() << " Mid=" << GetArcMid() << " Width=" <<
/// GetWidth() << " )"`, each insertion through the modelled libstdc++ insertion in order.
impl StreamInsert for ShapeArc {
    fn insert(&self, state: &mut StreamState) -> Result<String, StreamError> {
        let mut out = insert_str("Arc( P0=", state)?;
        out.push_str(&self.start.insert(state)?);
        out.push_str(&insert_str(" P1=", state)?);
        out.push_str(&self.end.insert(state)?);
        out.push_str(&insert_str(" Mid=", state)?);
        out.push_str(&self.mid.insert(state)?);
        out.push_str(&insert_str(" Width=", state)?);
        out.push_str(&self.width.insert(state)?);
        out.push_str(&insert_str(" )", state)?);
        Ok(out)
    }
}

impl ShapeArc {
    /// `SHAPE_ARC( const VECTOR2I& aArcCenter, const VECTOR2I& aArcStartPoint,
    /// const EDA_ANGLE& aCenterAngle, int aWidth = 0 )`.
    pub fn from_center_start_angle_impl(
        center: Vector2I,
        start: Vector2I,
        angle: EdaAngle,
        width: i32,
    ) -> ShapeResult<Self> {
        let mut arc = Self::new();
        arc.width = width;
        arc.start = start;

        let mut mid = dvec(start);
        let mut end = dvec(start);
        let center = dvec(center);

        trigo_header::rotate_point_d_about(&mut mid, center, -angle / 2.0);
        trigo_header::rotate_point_d_about(&mut end, center, -angle);

        arc.mid = mid.ki_round()?;
        arc.end = end.ki_round()?;

        arc.update_values()?;
        Ok(arc)
    }

    /// `SHAPE_ARC( const VECTOR2I& aArcStart, const VECTOR2I& aArcMid,
    /// const VECTOR2I& aArcEnd, int aWidth )`.
    pub fn from_three_points_impl(
        start: Vector2I,
        mid: Vector2I,
        end: Vector2I,
        width: i32,
    ) -> ShapeResult<Self> {
        let mut arc = Self::new();
        arc.start = start;
        arc.mid = mid;
        arc.end = end;
        arc.width = width;
        arc.update_values()?;
        Ok(arc)
    }

    /// `SHAPE_ARC( const SEG& aSegmentA, const SEG& aSegmentB, int aRadius, int aWidth )`: the
    /// arc of `aRadius` tangent to both segments, with the production `wxOnAssert`.
    pub fn from_segments(
        segment_a: &Seg,
        segment_b: &Seg,
        radius: i32,
        width: i32,
    ) -> ShapeResult<Self> {
        Self::from_segments_with(segment_a, segment_b, radius, width, &mut deferred_assert)
    }

    /// The two-segment constructor with the host's `wxOnAssert`.
    pub fn from_segments_with(
        segment_a: &Seg,
        segment_b: &Seg,
        radius: i32,
        width: i32,
        on_assert: &mut OnAssert<'_>,
    ) -> ShapeResult<Self> {
        let mut arc = Self::new();
        arc.width = width;

        let p = segment_a.intersect(segment_b, true, true)?;

        // `!p || aSegmentA.Length() == 0 || aSegmentB.Length() == 0`, short-circuited.
        let degenerate = match p {
            None => None,
            Some(p) => {
                if segment_a.length()? == 0 || segment_b.length()? == 0 {
                    None
                } else {
                    Some(p)
                }
            }
        };

        match degenerate {
            None => {
                // Catch bugs in debug
                on_assert(&WX_ASSERT_SEGMENTS)?;

                // Make a 180 degree arc around aSegmentA in case we end up here in release
                arc.start = segment_a.a;
                arc.end = segment_a.b;
                arc.mid = arc.start;

                let arc_center = segment_a.center()?;
                trigo_header::rotate_point_about(&mut arc.mid, arc_center, ANGLE_90)?;
                // mid point at 90 degrees
            }
            Some(p) => {
                let mut p_to_a = segment_a.b.try_sub(p)?;
                let mut p_to_b = segment_b.b.try_sub(p)?;

                if p_to_a.euclidean_norm()? == 0 {
                    p_to_a = segment_a.a.try_sub(p)?;
                }

                if p_to_b.euclidean_norm()? == 0 {
                    p_to_b = segment_b.a.try_sub(p)?;
                }

                let p_to_a_angle = angle_of(p_to_a)?;
                let p_to_b_angle = angle_of(p_to_b)?;

                let alpha = (p_to_a_angle - p_to_b_angle).normalize180();

                // `(double) aRadius / abs( sin( alpha.AsRadians() / 2 ) )`.
                let half = eda_div(alpha.as_radians(), 2.0);
                let dist_pc = eda_div(f64::from(radius), reference_libm::sin(half).abs());
                let ang_pc = p_to_a_angle - alpha / 2.0;
                // `arcCenter.x = p->x + KiROUND( distPC * angPC.Cos() )`, then y.
                let x = checked(p.x.checked_add(round(fp::mul(dist_pc, ang_pc.cos()))?))?;
                let y = checked(p.y.checked_add(round(fp::mul(dist_pc, ang_pc.sin()))?))?;
                let arc_center = Vector2I::new(x, y);

                // The end points of the arc are the orthogonal projected lines from the line
                // segments to the center of the arc
                arc.start = segment_a.line_project(arc_center)?;
                arc.end = segment_b.line_project(arc_center)?;

                //The mid point is rotated start point around center, half the angle of the arc.
                let start_vector = arc.start.try_sub(arc_center)?;
                let end_vector = arc.end.try_sub(arc_center)?;

                let start_angle = angle_of(start_vector)?;
                let end_angle = angle_of(end_vector)?;
                let mid_point_rot_angle = (start_angle - end_angle).normalize180() / 2.0;

                arc.mid = arc.start;
                trigo_header::rotate_point_about(&mut arc.mid, arc_center, mid_point_rot_angle)?;
            }
        }

        arc.update_values()?;
        Ok(arc)
    }

    /// `SHAPE_ARC( const SHAPE_ARC& aOther )`: every member, the calculated ones included.
    pub fn copy_of_impl(other: &ShapeArc) -> Self {
        Self {
            start: other.start,
            mid: other.mid,
            end: other.end,
            width: other.width,
            bbox: other.bbox,
            center: other.center,
            radius: other.radius,
        }
    }

    /// `SHAPE_ARC( const SHAPE_ARC& aOther, int aWidth )`: the copy with `m_width = aWidth`.
    pub fn copy_with_width(other: &ShapeArc, width: i32) -> Self {
        let mut arc = Self::copy_of_impl(other);
        arc.width = width;
        arc
    }

    /// `ConstructFromStartEndAngle( const VECTOR2I& aStart, const VECTOR2I& aEnd,
    /// const EDA_ANGLE& aAngle, double aWidth = 0 )`.
    pub fn construct_from_start_end_angle(
        &mut self,
        start: Vector2I,
        end: Vector2I,
        angle: EdaAngle,
        width: f64,
    ) -> ShapeResult<&mut Self> {
        self.start = start;
        self.mid = start;
        self.end = end;
        // The implicit double -> int conversion of `m_width = aWidth`.
        self.width = double_to_int(width)?;

        let center: Vector2I =
            Vector2I::try_from(trigo::calc_arc_center_angle(dvec(start), dvec(end), angle)?)?;

        trigo_header::rotate_point_about(&mut self.mid, center, -angle / 2.0)?;

        self.update_values()?;

        Ok(self)
    }

    /// `ConstructFromStartEndCenter( const VECTOR2I& aStart, const VECTOR2I& aEnd,
    /// const VECTOR2I& aCenter, bool aClockwise = false, double aWidth = 0 )`. `aWidth` is not
    /// used: the width is kept.
    pub fn construct_from_start_end_center(
        &mut self,
        start: Vector2I,
        end: Vector2I,
        center: Vector2I,
        clockwise: bool,
        _width: f64,
    ) -> ShapeResult<&mut Self> {
        let start_line = start.try_sub(center)?;
        let end_line = end.try_sub(center)?;

        let mut start_angle = angle_of(start_line)?;
        let mut end_angle = angle_of(end_line)?;

        start_angle.normalize();
        end_angle.normalize();

        let mut angle = end_angle - start_angle;

        angle = if clockwise {
            angle.normalize() - ANGLE_360
        } else {
            angle.normalize()
        };

        self.start = start;
        self.end = end;
        self.mid = start;

        trigo_header::rotate_point_about(&mut self.mid, center, -angle / 2.0)?;

        self.update_values()?;

        Ok(self)
    }

    /// `IsEffectiveLine`: the two chords are approximately collinear and run the same way.
    pub fn is_effective_line(&self) -> ShapeResult<bool> {
        let v1 = Seg::new(self.start, self.mid);
        let v2 = Seg::new(self.mid, self.end);

        if !v1.approx_collinear(&v2, 1)? {
            return Ok(false);
        }
        Ok(v1.b.try_sub(v1.a)?.dot(v2.b.try_sub(v2.a)?)? > 0)
    }

    /// `Collide( const SEG& aSeg, int aClearance, int* aActual, VECTOR2I* aLocation )`.
    pub fn collide_seg_impl(
        &self,
        seg: &Seg,
        clearance: i32,
        mut actual: Option<&mut i32>,
        mut location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        let center = self.get_center();
        let radius = dvec(center.try_sub(self.start)?).euclidean_norm()?;

        // CIRCLE and SHAPE_CIRCLE store radius as int.  When the radius exceeds representable
        // range, fall back to segment-based candidate generation to avoid integer overflow.
        if radius >= HALF_INT_MAX {
            let arc_seg1 = Seg::new(self.start, self.mid);
            let arc_seg2 = Seg::new(self.mid, self.end);

            let candidate_pts = [
                seg.nearest_point_point(self.start)?,
                seg.nearest_point_point(self.mid)?,
                seg.nearest_point_point(self.end)?,
                arc_seg1.nearest_point_point(seg.a)?,
                arc_seg1.nearest_point_point(seg.b)?,
                arc_seg2.nearest_point_point(seg.a)?,
                arc_seg2.nearest_point_point(seg.b)?,
                seg.a,
                seg.b,
            ];

            return self.collide_candidates(&candidate_pts, clearance, actual, location);
        }

        let circle = ShapeCircle::with_center_radius(center, double_to_int(radius)?);
        let clearance_sq = Seg::square(clearance);

        // Circle or at least an arc with less space remaining than the clearance
        if self.get_central_angle()?.as_degrees() > 180.0
            && squared_norm_of_difference(self.start, self.end)? < clearance_sq
        {
            let a_dist_sq = squared_norm_of_difference(seg.a, center)?;
            let b_dist_sq = squared_norm_of_difference(seg.b, center)?;
            let radius_sq = Seg::square(double_to_int(fp::sub(radius, f64::from(clearance)))?);

            if a_dist_sq < radius_sq && b_dist_sq < radius_sq {
                return Ok(false);
            }

            return circle.collide_seg(
                seg,
                clearance,
                reborrow(&mut actual),
                reborrow(&mut location),
            );
        }

        // Possible points of the collision are:
        // 1. Intersetion of the segment with the full circle
        // 2. Closest point on the segment to the center of the circle
        // 3. Closest point on the segment to the end points of the arc
        // 4. End points of the segment

        let mut candidate_pts = circle.get_circle().intersect_seg(seg)?;

        candidate_pts.push(seg.nearest_point_point(center)?);
        candidate_pts.push(seg.nearest_point_point(self.start)?);
        candidate_pts.push(seg.nearest_point_point(self.end)?);
        candidate_pts.push(seg.a);
        candidate_pts.push(seg.b);

        self.collide_candidates(&candidate_pts, clearance, actual, location)
    }

    /// The candidate loop of `Collide( const SEG& ... )`: each point through
    /// `Collide( const VECTOR2I& ... )` with the caller's out-parameters.
    fn collide_candidates(
        &self,
        candidate_pts: &[Vector2I],
        clearance: i32,
        mut actual: Option<&mut i32>,
        mut location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        let mut any_collides = false;

        for candidate in candidate_pts {
            let collides = self.collide_point_impl(
                *candidate,
                clearance,
                reborrow(&mut actual),
                reborrow(&mut location),
            )?;
            any_collides |= collides;

            if collides && actual.as_deref().is_none_or(|a| *a == 0) {
                return Ok(true);
            }
        }

        Ok(any_collides)
    }

    /// `IntersectLine( const SEG& aSeg, std::vector<VECTOR2I>* aIpsBuffer )`: appends the
    /// intersections of the line through `aSeg` with the arc and returns how many.
    pub fn intersect_line(&self, seg: &Seg, ips_buffer: &mut Vec<Vector2I>) -> ShapeResult<i32> {
        if seg.a == seg.b {
            // One point does not define a line....
            return Ok(0);
        }

        if self.get_radius() >= HALF_INT_MAX {
            return Ok(0);
        }

        let circ = circle_of(self.get_center(), self.get_radius())?;

        let intersections = circ.intersect_line(seg)?;

        let original_size = ips_buffer.len();

        for intersection in intersections {
            if self.slice_contains_point(intersection)? {
                ips_buffer.push(intersection);
            }
        }

        size_difference(ips_buffer.len(), original_size)
    }

    /// `Intersect( const CIRCLE& aCircle, std::vector<VECTOR2I>* aIpsBuffer )`.
    pub fn intersect_circle(
        &self,
        circle: &Circle,
        ips_buffer: &mut Vec<Vector2I>,
    ) -> ShapeResult<i32> {
        if self.get_radius() >= HALF_INT_MAX {
            return Ok(0);
        }

        let thiscirc = circle_of(self.get_center(), self.get_radius())?;

        let intersections = thiscirc.intersect_circle(circle)?;

        let original_size = ips_buffer.len();

        for intersection in intersections {
            if self.slice_contains_point(intersection)? {
                ips_buffer.push(intersection);
            }
        }

        size_difference(ips_buffer.len(), original_size)
    }

    /// `Intersect( const SHAPE_ARC& aArc, std::vector<VECTOR2I>* aIpsBuffer )`.
    pub fn intersect_arc(
        &self,
        arc: &ShapeArc,
        ips_buffer: &mut Vec<Vector2I>,
    ) -> ShapeResult<i32> {
        if self.get_radius() >= HALF_INT_MAX || arc.get_radius() >= HALF_INT_MAX {
            return Ok(0);
        }

        let thiscirc = circle_of(self.get_center(), self.get_radius())?;
        let othercirc = circle_of(arc.get_center(), arc.get_radius())?;

        let intersections = thiscirc.intersect_circle(&othercirc)?;

        let original_size = ips_buffer.len();

        for intersection in intersections {
            if self.slice_contains_point(intersection)? && arc.slice_contains_point(intersection)? {
                ips_buffer.push(intersection);
            }
        }

        size_difference(ips_buffer.len(), original_size)
    }

    /// `update_values`: the centre, the radius and the bounding box of the start, mid and end
    /// points and of each quadrant point the arc covers.
    pub(crate) fn update_values(&mut self) -> ShapeResult<()> {
        self.center = trigo::calc_arc_center_i(self.start, self.mid, self.end)?;
        // `std::sqrt( ( VECTOR2D( m_start ) - m_center ).SquaredEuclideanNorm() )`.
        let offset = dvec(self.start) - dvec(self.center);
        self.radius = offset.squared_euclidean_norm()?.sqrt();

        // Put start, mid, and end points in the point list
        let mut points = vec![self.start, self.mid, self.end];

        let mut start_angle = self.get_start_angle()?;
        let mut end_angle = start_angle + self.get_central_angle()?;

        // we always count quadrants clockwise (increasing angle)
        if start_angle > end_angle {
            core::mem::swap(&mut start_angle, &mut end_angle);
        }

        let quad_angle_start = double_to_int(eda_div(start_angle.as_degrees(), 90.0).ceil())?;
        let quad_angle_end = double_to_int(eda_div(end_angle.as_degrees(), 90.0).floor())?;

        // very large radius means the arc is similar to a segment
        // so do not try to add more points, center cannot be handled
        // Very large is here > INT_MAX/2
        if self.radius < HALF_INT_MAX {
            let radius = round(self.radius)?;

            // count through quadrants included in arc
            let mut quad_angle = quad_angle_start;
            while quad_angle <= quad_angle_end {
                let mut quad_pt = self.center;

                // `quad_angle % 4` truncates toward zero, as in C++; the `default: assert(
                // false )` is unreachable (and empty under NDEBUG).
                let offset = match quad_angle % 4 {
                    0 => Vector2::new(radius, 0),
                    1 | -3 => Vector2::new(0, radius),
                    2 | -2 => Vector2::new(checked(radius.checked_neg())?, 0),
                    _ => Vector2::new(0, checked(radius.checked_neg())?),
                };
                quad_pt.add_assign(offset)?;

                points.push(quad_pt);
                quad_angle = checked(quad_angle.checked_add(1))?;
            }
        }

        self.bbox.compute(&points)?;
        Ok(())
    }

    /// `BBox( int aClearance = 0 )`.
    pub fn bbox_impl(&self, clearance: i32) -> ShapeResult<Box2I> {
        let mut bbox = self.bbox;

        if self.width != 0 {
            let delta = checked(round(f64::from(self.width) / 2.0)?.checked_add(1))?;
            bbox.inflate_uniform(delta)?;
        }

        if clearance != 0 {
            bbox.inflate_uniform(clearance)?;
        }

        Ok(bbox)
    }

    /// `NearestPoint( const VECTOR2I& aP )`.
    pub fn nearest_point(&self, p: Vector2I) -> ShapeResult<Vector2I> {
        const S_EPSILON: i64 = 8;

        let full_circle = circle_of(self.get_center(), self.get_radius())?;
        let nearest_pt = full_circle.nearest_point(p)?;

        if squared_norm_of_difference(nearest_pt, self.start)? <= S_EPSILON {
            return Ok(self.start);
        }

        if squared_norm_of_difference(nearest_pt, self.end)? <= S_EPSILON {
            return Ok(self.end);
        }

        if self.slice_contains_point(nearest_pt)? {
            return Ok(nearest_pt);
        }

        if squared_norm_of_difference(p, self.start)? <= squared_norm_of_difference(p, self.end)? {
            Ok(self.start)
        } else {
            Ok(self.end)
        }
    }

    /// `NearestPoints( const SHAPE_CIRCLE& aCircle, VECTOR2I& aPtA, VECTOR2I& aPtB,
    /// int64_t& aDistSq )`.
    pub fn nearest_points_circle(
        &self,
        circle: &ShapeCircle,
        pt_a: &mut Vector2I,
        pt_b: &mut Vector2I,
        dist_sq: &mut i64,
    ) -> ShapeResult<bool> {
        if self.get_center() == circle.get_center()
            && self.get_radius() == f64::from(circle.get_radius())
        {
            *pt_a = self.get_p0();
            *pt_b = self.get_p0();
            *dist_sq = 0;
            return Ok(true);
        }

        *dist_sq = i64::MAX;

        let circle1 = circle_of(self.get_center(), self.get_radius())?;
        let circle2 = circle.get_circle();
        let intersections = circle1.intersect_circle(&circle2)?;

        for pt in intersections {
            if self.slice_contains_point(pt)? {
                *pt_a = pt;
                *pt_b = pt;
                *dist_sq = 0;
                return Ok(true);
            }
        }

        let pts = [
            self.start,
            self.end,
            circle1.nearest_point(circle.get_center())?,
        ];

        for pt in pts {
            if self.slice_contains_point(pt)? {
                let nearest_pt2 = circle2.nearest_point(pt)?;
                let d = pt.squared_distance(nearest_pt2)?;

                if d < *dist_sq {
                    *dist_sq = d;
                    *pt_a = pt;
                    *pt_b = nearest_pt2;
                }
            }
        }

        // Adjust point A by half the arc width towards point B
        adjust_towards(pt_a, *pt_b, self.get_width() / 2)?;

        *dist_sq = if *dist_sq < Seg::square(self.get_width() / 2) {
            0
        } else {
            pt_a.squared_distance(*pt_b)?
        };

        Ok(true)
    }

    /// `NearestPoints( const SEG& aSeg, VECTOR2I& aPtA, VECTOR2I& aPtB, int64_t& aDistSq )`.
    pub fn nearest_points_seg(
        &self,
        seg: &Seg,
        pt_a: &mut Vector2I,
        pt_b: &mut Vector2I,
        dist_sq: &mut i64,
    ) -> ShapeResult<bool> {
        *dist_sq = i64::MAX;
        let circle = circle_of(self.get_center(), self.get_radius())?;

        // First check for intersections on the circle
        let intersections = circle.intersect_seg(seg)?;

        for pt in intersections {
            if self.slice_contains_point(pt)? {
                *pt_a = pt;
                *pt_b = pt;
                *dist_sq = 0;
                return Ok(true);
            }
        }

        // Check the endpoints of the segment against the nearest point on the arc
        for pt in [seg.a, seg.b] {
            if self.slice_contains_point(pt)? {
                let nearest_pt = circle.nearest_point(pt)?;
                let d = pt.squared_distance(nearest_pt)?;

                if d < *dist_sq {
                    *dist_sq = d;
                    *pt_a = nearest_pt;
                    *pt_b = pt;
                }
            }
        }

        // Check the endpoints of the arc against the nearest point on the segment
        for pt in [self.start, self.end] {
            let nearest_pt = seg.nearest_point_point(pt)?;
            let d = pt.squared_distance(nearest_pt)?;

            if d < *dist_sq {
                *dist_sq = d;
                *pt_a = pt;
                *pt_b = nearest_pt;
            }
        }

        // Check the closest points on the segment to the circle (for segments outside the arc)
        let seg_nearest_pt = seg.nearest_point_point(self.get_center())?;

        if self.slice_contains_point(seg_nearest_pt)? {
            let circle_nearest_pt = circle.nearest_point(seg_nearest_pt)?;
            let d = seg_nearest_pt.squared_distance(circle_nearest_pt)?;

            if d < *dist_sq {
                *dist_sq = d;
                *pt_a = seg_nearest_pt;
                *pt_b = circle_nearest_pt;
            }
        }

        // Adjust point A by half the arc width towards point B
        adjust_towards(pt_a, *pt_b, self.get_width() / 2)?;

        *dist_sq = if *dist_sq < Seg::square(self.get_width() / 2) {
            0
        } else {
            pt_a.squared_distance(*pt_b)?
        };

        Ok(true)
    }

    /// `NearestPoints( const SHAPE_RECT& aRect, VECTOR2I& aPtA, VECTOR2I& aPtB,
    /// int64_t& aDistSq )`, with the production `SHAPE::NearestPoints` callee
    /// ([`deferred_line_chain_nearest_points`]).
    pub fn nearest_points_rect(
        &self,
        rect: &dyn RectOutline,
        pt_a: &mut Vector2I,
        pt_b: &mut Vector2I,
        dist_sq: &mut i64,
    ) -> ShapeResult<bool> {
        self.nearest_points_rect_with(
            rect,
            &mut deferred_line_chain_nearest_points,
            pt_a,
            pt_b,
            dist_sq,
        )
    }

    /// The body of `NearestPoints( const SHAPE_RECT& )` with its `SHAPE::NearestPoints` callee
    /// supplied: `aDistSq` is set to `INT64_MAX` before `aRect.Outline()`, so it keeps that
    /// value at a deferral in either call.
    pub fn nearest_points_rect_with(
        &self,
        rect: &dyn RectOutline,
        nearest_points: &mut LineChainNearestPoints<'_>,
        pt_a: &mut Vector2I,
        pt_b: &mut Vector2I,
        dist_sq: &mut i64,
    ) -> ShapeResult<bool> {
        *dist_sq = i64::MAX;

        // `SHAPE_LINE_CHAIN lineChain( aRect.Outline() )` is initialised from a prvalue of its
        // own type (the `const` is dropped), so C++17 elides the copy: `lineChain` is the object
        // `Outline()` returns and no constructor of this unit runs.
        let line_chain = rect.outline()?;

        // Reverse the output points to match the rect_outline/arc order
        // (the returned bool is discarded, as in the C++)
        let _found: bool = nearest_points(&line_chain, self, pt_b, pt_a)?;
        *dist_sq = pt_a.squared_distance(*pt_b)?;
        Ok(true)
    }

    /// `NearestPoints( const SHAPE_ARC& aArc, VECTOR2I& aPtA, VECTOR2I& aPtB,
    /// int64_t& aDistSq )`.
    pub fn nearest_points_arc(
        &self,
        arc: &ShapeArc,
        pt_a: &mut Vector2I,
        pt_b: &mut Vector2I,
        dist_sq: &mut i64,
    ) -> ShapeResult<bool> {
        let width_a = self.get_width() / 2;
        let width_b = arc.get_width() / 2;
        let adjust_for_arc_widths =
            |pt_a: &mut Vector2I, pt_b: &mut Vector2I, dist_sq: &mut i64| -> ShapeResult<()> {
                // Adjust point A by half the arc-width towards point B
                adjust_towards(pt_a, *pt_b, width_a)?;

                // Adjust point B by half the other arc-width towards point A
                adjust_towards(pt_b, *pt_a, width_b)?;

                *dist_sq = if *dist_sq < Seg::square(checked(width_a.checked_add(width_b))?) {
                    0
                } else {
                    pt_a.squared_distance(*pt_b)?
                };
                Ok(())
            };

        *dist_sq = i64::MAX;

        let center1 = self.get_center();
        let center2 = arc.get_center();

        // Centers aren't exact, so center_dist_sq won't be exact either
        let center_dist_sq = center1.squared_distance(center2)?;
        let center_epsilon = i64::from(round(eda_div(
            util::min(self.radius, arc.get_radius()),
            1000.0,
        ))?);
        let colocated = center_dist_sq < checked(center_epsilon.checked_mul(center_epsilon))?;

        // Start by checking endpoints
        let pts1 = [self.start, self.end];
        let pts2 = [arc.get_p0(), arc.get_p1()];

        for pt1 in pts1 {
            for pt2 in pts2 {
                let d = pt1.squared_distance(pt2)?;

                if d < *dist_sq {
                    *dist_sq = d;
                    *pt_a = pt1;
                    *pt_b = pt2;

                    if *dist_sq == 0 {
                        return Ok(true);
                    }
                }
            }
        }

        for pt in pts1 {
            if arc.slice_contains_point(pt)? {
                let circle = circle_of(center2, arc.get_radius())?;
                *pt_a = pt;
                *pt_b = circle.nearest_point(pt)?;
                *dist_sq = pt_a.squared_distance(*pt_b)?;

                if colocated || *dist_sq == 0 {
                    if *dist_sq != 0 {
                        adjust_for_arc_widths(pt_a, pt_b, dist_sq)?;
                    }

                    return Ok(true);
                }
            }
        }

        for pt in pts2 {
            if self.slice_contains_point(pt)? {
                let circle = circle_of(center1, self.get_radius())?;
                *pt_a = circle.nearest_point(pt)?;
                *pt_b = pt;
                *dist_sq = pt_a.squared_distance(*pt_b)?;

                if colocated || *dist_sq == 0 {
                    if *dist_sq != 0 {
                        adjust_for_arc_widths(pt_a, pt_b, dist_sq)?;
                    }

                    return Ok(true);
                }
            }
        }

        // The remaining checks are require the arcs to be on non-concentric circles
        if colocated {
            return Ok(true);
        }

        let circle1 = circle_of(center1, self.get_radius())?;
        let circle2 = circle_of(center2, arc.get_radius())?;

        // First check for intersections on the circles
        let intersections = circle1.intersect_circle(&circle2)?;

        for pt in intersections {
            if self.slice_contains_point(pt)? && arc.slice_contains_point(pt)? {
                *pt_a = pt;
                *pt_b = pt;
                *dist_sq = 0;
                return Ok(true);
            }
        }

        // Closest pair of points on the two full circles. For external the pair
        // faces each other between the centers, so each is the nearest point on
        // its circle to the other center. For one circle strictly inside the
        // other the pair lies on the same side, so the outer circle's pt is
        // nearest to the inner center and the inner circle's pt is furthest
        // from the outer center. Intersecting is handled by Intersect() above.
        let r1 = self.get_radius();
        let r2 = arc.get_radius();
        let difference = fp::sub(r1, r2);
        let contained = (center_dist_sq as f64) < fp::mul(difference, difference);

        let (pt1, pt2) = if contained && r1 > r2 {
            (
                circle1.nearest_point(center2)?,
                circle2.furthest_point(center1)?,
            )
        } else if contained {
            (
                circle1.furthest_point(center2)?,
                circle2.nearest_point(center1)?,
            )
        } else {
            (
                circle1.nearest_point(center2)?,
                circle2.nearest_point(center1)?,
            )
        };

        let pt1_in_slice = self.slice_contains_point(pt1)?;
        let pt2_in_slice = arc.slice_contains_point(pt2)?;

        if pt1_in_slice && pt2_in_slice {
            let d = pt1.squared_distance(pt2)?;

            if d < *dist_sq {
                *dist_sq = d;
                *pt_a = pt1;
                *pt_b = pt2;
            }

            adjust_for_arc_widths(pt_a, pt_b, dist_sq)?;
            return Ok(true);
        }

        // Check the endpoints of arc 1 against the nearest point on arc 2
        if pt2_in_slice {
            for pt in pts1 {
                let d = pt.squared_distance(pt2)?;

                if d < *dist_sq {
                    *dist_sq = d;
                    *pt_a = pt;
                    *pt_b = pt2;
                }
            }
        }

        // Check the endpoints of arc 2 against the nearest point on arc 1
        if pt1_in_slice {
            for pt in pts2 {
                let d = pt.squared_distance(pt1)?;

                if d < *dist_sq {
                    *dist_sq = d;
                    *pt_a = pt1;
                    *pt_b = pt;
                }
            }
        }

        adjust_for_arc_widths(pt_a, pt_b, dist_sq)?;
        Ok(true)
    }

    /// `Collide( const VECTOR2I& aP, int aClearance, int* aActual, VECTOR2I* aLocation )`.
    pub fn collide_point_impl(
        &self,
        p: Vector2I,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        let min_dist = checked(clearance.checked_add(self.width / 2))?;
        let bbox = self.bbox_impl(min_dist)?;

        // Fast check using bounding box:
        if !bbox.contains(p)? {
            return Ok(false);
        }

        let center = lvec(self.get_center());
        let radius = ltod(lsub(center, lvec(self.start))).euclidean_norm()?;

        // CIRCLE stores radius as int.  When the radius exceeds representable range the arc is
        // nearly straight, so approximate it as two segments through the midpoint.
        if radius >= HALF_INT_MAX {
            let seg1 = Seg::new(self.start, self.mid);
            let seg2 = Seg::new(self.mid, self.end);
            let dist1 = seg1.distance_point(p)?;
            let dist2 = seg2.distance_point(p)?;
            let dist = util::min(dist1, dist2);

            if dist <= min_dist {
                if let Some(actual) = actual {
                    *actual = util::max(0, checked(dist.checked_sub(self.width / 2))?);
                }

                if let Some(location) = location {
                    *location = if dist1 <= dist2 {
                        seg1.nearest_point_point(p)?
                    } else {
                        seg2.nearest_point_point(p)?
                    };
                }

                return Ok(true);
            }

            return Ok(false);
        }

        // `CIRCLE fullCircle( center, radius )`: the clamping VECTOR2L -> VECTOR2I conversion
        // (the centre is an int point) and the implicit double -> int radius.
        let full_circle = circle_of(center.try_cast::<i32>()?, radius)?;
        let mut nearest_pt = full_circle.nearest_point_d(dvec(p))?;
        let mut dist = round(nearest_pt.distance(dvec(p))?)?;
        let mut angle_to_pt = angle_of(p.try_sub(full_circle.center)?)?; // Angle from center to the point

        if dist == 0 {
            // Be sure to keep the sqrt of the squared distance instead of allowing a EuclideanNorm
            // because this trucates the distance to an integer before subtracting
            let squared = lsub(lvec(p), center).squared_euclidean_norm()?;
            dist = round(fp::sub(radius, (squared as f64).sqrt()))?;
            // `center + VECTOR2I( radius, 0 )`: the implicit double -> int radius, then an
            // int64_t sum, converted to VECTOR2D.
            let shifted = Vector2::new(center.x + i64::from(double_to_int(radius)?), center.y);
            nearest_pt = ltod(shifted);
            trigo_header::rotate_point_d_about(&mut nearest_pt, ltod(center), -angle_to_pt);
        }

        // If not a 360 degree arc, need to use arc angles to decide if point collides
        if self.start != self.end {
            let ccw = self.get_central_angle()? > ANGLE_0;
            let rotated_pt_angle = (angle_to_pt.normalize() - self.get_start_angle()?).normalize();
            let rotated_end_angle = (self.get_end_angle()? - self.get_start_angle()?).normalize();

            if (ccw && rotated_pt_angle > rotated_end_angle)
                || (!ccw && rotated_pt_angle < rotated_end_angle)
            {
                let dist_startpt = p.try_sub(self.start)?.euclidean_norm()?;
                let dist_endpt = p.try_sub(self.end)?.euclidean_norm()?;

                if dist_startpt < dist_endpt {
                    dist = dist_startpt;
                    nearest_pt = dvec(self.start);
                } else {
                    dist = dist_endpt;
                    nearest_pt = dvec(self.end);
                }
            }
        }

        if dist <= min_dist {
            if let Some(location) = location {
                // The VECTOR2D -> VECTOR2I conversion clamps and truncates.
                *location = Vector2I::try_from(nearest_pt)?;
            }

            if let Some(actual) = actual {
                *actual = util::max(0, checked(dist.checked_sub(self.width / 2))?);
            }

            return Ok(true);
        }

        Ok(false)
    }

    /// `GetStartAngle`: the normalised angle of `m_start - center`.
    pub fn get_start_angle(&self) -> ShapeResult<EdaAngle> {
        let center = lvec(self.get_center());
        let mut angle = angle_of_l(lsub(lvec(self.start), center))?;
        Ok(angle.normalize())
    }

    /// `GetEndAngle`: the normalised angle of `m_end - center`.
    pub fn get_end_angle(&self) -> ShapeResult<EdaAngle> {
        let center = lvec(self.get_center());
        let mut angle = angle_of_l(lsub(lvec(self.end), center))?;
        Ok(angle.normalize())
    }

    /// `GetCenter`: `m_center`.
    pub const fn get_center(&self) -> Vector2I {
        self.center
    }

    /// `GetLength`: the chord of a straight arc, otherwise `|radius * central angle|`.
    pub fn get_length(&self) -> ShapeResult<f64> {
        let included_angle = self.get_central_angle()?;

        // A straight arc sweeps nothing, so radius times angle would report zero for a run of
        // real length.  The chord is all the length it has
        if included_angle == ANGLE_0 {
            return Ok(f64::from(self.get_chord().length()?));
        }

        Ok(fp::mul(self.get_radius(), included_angle.as_radians()).abs())
    }

    /// `GetCentralAngle`: 360 degrees for a closed arc, 0 for a straight one, otherwise the
    /// signed sweep from start to end in the arc's direction.
    pub fn get_central_angle(&self) -> ShapeResult<EdaAngle> {
        // Arcs with same start and end points can be 0 deg or 360 deg arcs.
        // However, they are expected to be circles.
        // So return 360 degrees as central arc:
        if self.start == self.end {
            return Ok(ANGLE_360);
        }

        // A straight arc has no circumcircle, so CalcArcCenter() hands back a bounded stand-in and
        // any angle measured about it is fabricated.  The chord midpoint stand-in in particular
        // puts start and end antipodal, which reads as a clean half turn
        if self.is_effective_line()? {
            return Ok(ANGLE_0);
        }

        let center = lvec(self.get_center());
        let mut angle =
            angle_of_l(lsub(lvec(self.end), center))? - angle_of_l(lsub(lvec(self.start), center))?;

        // Using only m_start and m_end arc points to calculate the central arc is not enough
        // there are 2 arcs having the same center and end points.
        // Using the middle point is mandatory to know what arc is the right one.
        // IsCCW() uses m_start, m_middle and m_end arc points to know the arc orientation
        if self.is_ccw()? {
            if angle < ANGLE_0 {
                angle += ANGLE_360;
            }
        } else if angle > ANGLE_0 {
            angle -= ANGLE_360;
        }

        Ok(angle)
    }

    /// The private `m_bbox` (the box `update_values` computed), for the difference-test harness:
    /// the C++ adapter reads it through a member pointer. No C++ member returns it unchanged.
    #[doc(hidden)]
    pub const fn harness_bbox_member(&self) -> Box2I {
        self.bbox
    }

    /// The private `sliceContainsPoint`, for the difference-test harness (the C++ adapter calls it
    /// through a member function pointer).
    #[doc(hidden)]
    pub fn harness_slice_contains_point(&self, p: Vector2I) -> ShapeResult<bool> {
        self.slice_contains_point(p)
    }

    /// `GetRadius`: `m_radius`.
    pub const fn get_radius(&self) -> f64 {
        self.radius
    }

    /// `ConvertToPolyline( int aMaxError = DefaultAccuracyForPCB(), int* aActualError = nullptr )`.
    pub fn convert_to_polyline(
        &self,
        max_error: i32,
        actual_error: Option<&mut i32>,
    ) -> ShapeResult<ShapeLineChain> {
        let mut rv = ShapeLineChain::new();
        let mut r = self.get_radius();
        let sa = self.get_start_angle()?;
        let c = self.get_center();
        let ca = self.get_central_angle()?;

        let start_to_end = Seg::new(self.get_p0(), self.get_p1());
        let half_max_error = util::max(1.0, f64::from(max_error) / 2.0);

        let mut n: i32;

        // To calculate the arc to segment count, use the external radius instead of the radius.
        // for a arc with small radius and large width, the difference can be significant
        let external_radius = fp::add(r, f64::from(self.width) / 2.0);
        let effective_error: f64;

        // A zero sweep would divide by zero below, and there is no curve left to approximate anyway
        if external_radius < half_max_error
            || ca == ANGLE_0
            || f64::from(start_to_end.distance_point(self.get_arc_mid())?) < half_max_error
        // Should be a very rare case
        {
            // In this case, the arc is approximated by one segment, with a effective error
            // between -aMaxError/2 and +aMaxError/2, as expected.
            n = 0;
            effective_error = external_radius;
        } else {
            // The implicit `double -> int` conversion of the radius argument is evaluated, and
            // is undefined for a value outside `int`, before the call.
            n = get_arc_to_segment_count(double_to_int(external_radius)?, max_error, ca)?;

            // Recalculate the effective error of approximation, that can be < aMaxError
            let seg360 =
                double_to_int(eda_div(fp::mul(f64::from(n), 360.0), ca.as_degrees().abs()))?;
            effective_error =
                circle_to_end_segment_delta_radius(double_to_int(external_radius)?, seg360)?;
        }

        // Split the error on either side of the arc.  Since we want the start and end points
        // to be exactly on the arc, the first and last segments need to be shorter to stay within
        // the error band (since segments normally start 1/2 the error band outside the arc).
        r = fp::add(r, eda_div(effective_error, 2.0));
        n = checked(n.checked_mul(2))?;

        rv.append(self.start, false)?;

        let mut i: i32 = 1;
        while i < n {
            let mut a = sa;

            if n != 0 {
                a += (ca * f64::from(i)) / f64::from(n);
            }

            let x = fp::add(f64::from(c.x), fp::mul(r, a.cos()));
            let y = fp::add(f64::from(c.y), fp::mul(r, a.sin()));

            rv.append_xy(round(x)?, round(y)?, false)?;
            i = checked(i.checked_add(2))?;
        }

        rv.append(self.end, false)?;

        if let Some(actual_error) = actual_error {
            *actual_error = round(effective_error)?;
        }

        Ok(rv)
    }

    /// `Move( const VECTOR2I& aVector )`.
    pub fn move_impl(&mut self, vector: Vector2I) -> ShapeResult<()> {
        self.start.add_assign(vector)?;
        self.end.add_assign(vector)?;
        self.mid.add_assign(vector)?;
        self.update_values()
    }

    /// `Rotate( const EDA_ANGLE& aAngle, const VECTOR2I& aCenter )`.
    pub fn rotate_impl(&mut self, angle: EdaAngle, center: Vector2I) -> ShapeResult<()> {
        trigo_header::rotate_point_about(&mut self.start, center, angle)?;
        trigo_header::rotate_point_about(&mut self.end, center, angle)?;
        trigo_header::rotate_point_about(&mut self.mid, center, angle)?;

        self.update_values()
    }

    /// `Mirror( const VECTOR2I& aVector, FLIP_DIRECTION aFlipDirection )`.
    pub fn mirror(&mut self, vector: Vector2I, direction: FlipDirection) -> ShapeResult<()> {
        // `-c + 2 * v`: the negation, the product, then the sum.
        let reflect = |c: i32, v: i32| -> ShapeResult<i32> {
            let negated = checked(c.checked_neg())?;
            checked(negated.checked_add(checked(v.checked_mul(2))?))
        };

        if direction == FlipDirection::LeftRight {
            self.start.x = reflect(self.start.x, vector.x)?;
            self.end.x = reflect(self.end.x, vector.x)?;
            self.mid.x = reflect(self.mid.x, vector.x)?;
        } else {
            self.start.y = reflect(self.start.y, vector.y)?;
            self.end.y = reflect(self.end.y, vector.y)?;
            self.mid.y = reflect(self.mid.y, vector.y)?;
        }

        self.update_values()
    }

    /// `Mirror( const SEG& axis )`.
    pub fn mirror_seg(&mut self, axis: &Seg) -> ShapeResult<()> {
        self.start = axis.reflect_point(self.start)?;
        self.end = axis.reflect_point(self.end)?;
        self.mid = axis.reflect_point(self.mid)?;

        self.update_values()
    }

    /// `Reverse`: swaps the end points; the calculated members are not updated.
    pub fn reverse(&mut self) {
        core::mem::swap(&mut self.start, &mut self.end);
    }

    /// `Reversed`: `SHAPE_ARC( m_end, m_mid, m_start, m_width )`.
    pub fn reversed(&self) -> ShapeResult<ShapeArc> {
        Self::from_three_points_impl(self.end, self.mid, self.start, self.width)
    }

    /// `sliceContainsPoint( const VECTOR2I& p )`: whether the direction of `p` from the centre is
    /// within the arc's sweep.
    pub(crate) fn slice_contains_point(&self, p: Vector2I) -> ShapeResult<bool> {
        let sa = self.get_start_angle()?.normalize();
        let ca = self.get_central_angle()?;
        let ea = sa + ca;

        let mut phi = angle_of(p.try_sub(self.get_center())?)?; // Angle from center to the point
        phi.normalize();

        // phi and sa are normalised to [0, 360), so each loop runs at most once.
        if ca >= ANGLE_0 {
            while phi < sa {
                phi += ANGLE_360;
            }

            Ok(phi >= sa && phi <= ea)
        } else {
            while phi > sa {
                phi -= ANGLE_360;
            }

            Ok(phi <= sa && phi >= ea)
        }
    }

    /// `TransformToPolygon( SHAPE_POLY_SET& aBuffer, int aMaxError, ERROR_LOC aErrorLoc )`: the
    /// whole body is `TransformArcToPolygon( aBuffer, m_start, m_mid, m_end, m_width, aError,
    /// aErrorLoc )` (convert_basic_shapes_to_polygon.cpp). `SHAPE_POLY_SET` has no Rust type yet.
    pub fn transform_to_polygon(
        &self,
        _max_error: i32,
        _error_loc: crate::approximation::ErrorLoc,
    ) -> ShapeResult<()> {
        // UNPORTED(libs.kimath.src.convert_basic_shapes_to_polygon.application.ui.p001): TransformArcToPolygon
        unported(
            "TransformArcToPolygon(SHAPE_POLY_SET&, const VECTOR2I&, const VECTOR2I&, const VECTOR2I&, int, int, ERROR_LOC)",
            CONVERT_UNIT,
        )
    }
}

/// `double / double` with the reference's NaN rules.
fn eda_div(a: f64, b: f64) -> f64 {
    crate::eda_angle::div(a, b)
}

/// `aIpsBuffer->size() - originalSize` converted to the `int` return: at most two points are
/// appended, so the conversion is exact.
fn size_difference(size: usize, original: usize) -> ShapeResult<i32> {
    i32::try_from(size - original).map_err(|_| ShapeError::Undefined)
}

#[cfg(test)]
#[path = "shape_arc_source_tests.rs"]
mod tests;
