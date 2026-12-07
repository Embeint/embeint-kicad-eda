// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/geometry_utils.cpp.
// Copyright (C) 2018 Jean-Pierre Charras, jp.charras at wanadoo.fr.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Complete source utilities at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//! Global correction state is explicit request-owned state; clipping references
//! have stable identities, including aliases into the clip box's origin.
use core::cell::Cell;

use crate::box2::Box2I;
use crate::eda_angle::EdaAngle;
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::shape::{Shape, ShapeError, ShapeLineChainBase, ShapeResult};
use crate::shape_compound::ShapeCompound;
use crate::shape_header_alloc::ShapeAllocator;
use crate::shape_line_chain::ShapeLineChain;
use crate::shape_rect::ShapeRect;
use crate::shape_simple::ShapeSimple;
use crate::{fp, reference_libm, util, Vector2, Vector2I};

pub const UNIT: &str = "libs.kimath.src.geometry.geometry_utils.application.ui.p001";

/// `GetArcToSegmentCount`, including the clamp before `acos`, source operand
/// order in `std::min(45, increment)`, and the production KiROUND host.
pub fn get_arc_to_segment_count(
    radius: i32,
    error_max: i32,
    arc_angle: EdaAngle,
) -> ShapeResult<i32> {
    get_arc_to_segment_count_with(radius, error_max, arc_angle, &PINNED_LOG)
}

pub fn get_arc_to_segment_count_with(
    radius: i32,
    error_max: i32,
    arc_angle: EdaAngle,
    log: &dyn KimathLog,
) -> ShapeResult<i32> {
    let radius = radius.max(1);
    let error_max = error_max.max(1);
    let relative_error = f64::from(error_max) / f64::from(radius);
    let increment = fp::mul(
        fp::mul(
            180.0 / core::f64::consts::PI,
            reference_libm::acos(fp::sub(1.0, relative_error)),
        ),
        2.0,
    );
    // A NaN increment (error/radius > 2) leaves the first operand, 45.
    let increment = util::min(360.0 / 8.0, increment);
    let count = util::ki_round_default_with(arc_angle.as_degrees().abs() / increment, log)?;
    Ok(count.max(2))
}

/// `CircleToEndSegmentDeltaRadius`: the segment count is clamped before the
/// division; radius stays signed until the complete double product is formed.
pub fn circle_to_end_segment_delta_radius(radius: i32, count: i32) -> ShapeResult<i32> {
    circle_to_end_segment_delta_radius_with(radius, count, &PINNED_LOG)
}

pub fn circle_to_end_segment_delta_radius_with(
    radius: i32,
    count: i32,
    log: &dyn KimathLog,
) -> ShapeResult<i32> {
    let count = if count <= 2 { 3 } else { count };
    let alpha = core::f64::consts::PI / f64::from(count);
    let difference = fp::sub(1.0, 1.0 / reference_libm::cos(alpha));
    Ok(util::ki_round_default_with(
        fp::mul(f64::from(radius), difference).abs(),
        log,
    )?)
}

/// The one source boolean, owned by a request rather than the process. A guard
/// destructor writes false even when another guard is still alive: this is not
/// a nesting counter and does not restore the value before its construction.
#[derive(Debug, Default)]
pub struct ArcRadiusCorrectionState {
    disabled: Cell<bool>,
}

impl ArcRadiusCorrectionState {
    pub const fn new() -> Self {
        Self {
            disabled: Cell::new(false),
        }
    }
    /// `GetCircleToPolyCorrection(int)`.
    pub fn get_circle_to_poly_correction(&self, max_error: i32) -> i32 {
        if self.disabled.get() {
            0
        } else {
            max_error
        }
    }
    pub fn disable(&self) -> DisableArcRadiusCorrection<'_> {
        DisableArcRadiusCorrection::new(self)
    }
}

/// The actual constructor/destructor effects of DISABLE_ARC_RADIUS_CORRECTION.
pub struct DisableArcRadiusCorrection<'a> {
    state: &'a ArcRadiusCorrectionState,
}
impl Clone for DisableArcRadiusCorrection<'_> {
    /// The implicit C++ empty-class copy does not run the default constructor.
    fn clone(&self) -> Self {
        Self { state: self.state }
    }
    /// Empty-class copy assignment has no destructor or flag side effects.
    fn clone_from(&mut self, _source: &Self) {}
}
impl<'a> DisableArcRadiusCorrection<'a> {
    pub fn new(state: &'a ArcRadiusCorrectionState) -> Self {
        state.disabled.set(true);
        Self { state }
    }
}
impl Drop for DisableArcRadiusCorrection<'_> {
    fn drop(&mut self) {
        self.state.disabled.set(false);
    }
}

/// `clipOutCode`: bottom/top precedes left/right, and far bounds are read only
/// when their corresponding near-bound comparison failed.
pub fn clip_out_code(clip_box: &Box2I, x: i32, y: i32) -> ShapeResult<i32> {
    let mut code = if y < clip_box.y() {
        2
    } else if y > clip_box.bottom()? {
        1
    } else {
        0
    };
    if x < clip_box.x() {
        code |= 4;
    } else if x > clip_box.right()? {
        code |= 8;
    }
    Ok(code)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipScalarRef {
    /// An independent caller integer; several parameters may name the same one.
    Value(usize),
    /// A legal const_cast reference into a non-const clip box's origin.
    OriginX,
    OriginY,
}

/// Request-owned memory for ClipLine's four int references. Box size is int64,
/// so it cannot alias an int reference without violating C++'s object type rules.
#[derive(Clone, Debug)]
pub struct ClipLineFrame {
    clip_box: Cell<Box2I>,
    values: [Cell<i32>; 4],
    references: [ClipScalarRef; 4],
}

impl ClipLineFrame {
    pub fn new(
        clip_box: Box2I,
        values: [i32; 4],
        references: [ClipScalarRef; 4],
    ) -> ShapeResult<Self> {
        if references
            .iter()
            .any(|r| matches!(r, ClipScalarRef::Value(i) if *i >= 4))
        {
            return Err(ShapeError::Undefined);
        }
        Ok(Self {
            clip_box: Cell::new(clip_box),
            values: values.map(Cell::new),
            references,
        })
    }
    pub fn clip_box(&self) -> Box2I {
        self.clip_box.get()
    }
    pub fn values(&self) -> [i32; 4] {
        core::array::from_fn(|i| self.values[i].get())
    }
    pub fn coordinates(&self) -> ShapeResult<[i32; 4]> {
        Ok([self.read(0)?, self.read(1)?, self.read(2)?, self.read(3)?])
    }
    fn read(&self, parameter: usize) -> ShapeResult<i32> {
        match self
            .references
            .get(parameter)
            .ok_or(ShapeError::Undefined)?
        {
            ClipScalarRef::Value(i) => self
                .values
                .get(*i)
                .map(Cell::get)
                .ok_or(ShapeError::Undefined),
            ClipScalarRef::OriginX => Ok(self.clip_box.get().x()),
            ClipScalarRef::OriginY => Ok(self.clip_box.get().y()),
        }
    }
    fn write(&self, parameter: usize, value: i32) -> ShapeResult<()> {
        match self
            .references
            .get(parameter)
            .ok_or(ShapeError::Undefined)?
        {
            ClipScalarRef::Value(i) => self.values.get(*i).ok_or(ShapeError::Undefined)?.set(value),
            ClipScalarRef::OriginX | ClipScalarRef::OriginY => {
                let mut b = self.clip_box.get();
                let mut origin = b.origin();
                if self.references.get(parameter) == Some(&ClipScalarRef::OriginX) {
                    origin.x = value;
                } else {
                    origin.y = value;
                }
                b.assign_alias_origin(origin);
                self.clip_box.set(b);
            }
        }
        Ok(())
    }
    fn key(&self, codes: [i32; 2]) -> ShapeResult<[i128; 10]> {
        let c = self.coordinates()?;
        let b = self.clip_box.get();
        Ok([
            i128::from(c[0]),
            i128::from(c[1]),
            i128::from(c[2]),
            i128::from(c[3]),
            i128::from(b.x()),
            i128::from(b.y()),
            i128::from(b.width()),
            i128::from(b.height()),
            i128::from(codes[0]),
            i128::from(codes[1]),
        ])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipLineError {
    Domain(ShapeError),
    /// The exact integer/reference state repeats; the C++ loop cannot terminate.
    NonTerminating,
}
impl From<ShapeError> for ClipLineError {
    fn from(error: ShapeError) -> Self {
        Self::Domain(error)
    }
}

fn difference(a: i32, b: i32) -> ShapeResult<i32> {
    a.checked_sub(b).ok_or(ShapeError::Undefined)
}

/// One source loop iteration. All integer differences occur before widening;
/// the final int64-to-int assignment follows the reference GCC narrowing.
fn clip_step(frame: &ClipLineFrame, codes: &mut [i32; 2]) -> ShapeResult<Option<bool>> {
    let [out1, out2] = *codes;
    if out1 == 0 && out2 == 0 {
        return Ok(Some(false));
    }
    if out1 & out2 != 0 {
        return Ok(Some(true));
    }
    let selected = if out1 != 0 { out1 } else { out2 };
    let [x1, y1, x2, y2] = frame.coordinates()?;
    let b = frame.clip_box.get();
    let (x, y);
    if selected & 1 != 0 || selected & 2 != 0 {
        y = if selected & 1 != 0 {
            b.bottom()?
        } else {
            b.y()
        };
        let dx = i64::from(difference(x2, x1)?);
        let dy_clip = i64::from(difference(y, y1)?);
        let dy = i64::from(difference(y2, y1)?);
        let quotient = dx
            .checked_mul(dy_clip)
            .and_then(|v| v.checked_div(dy))
            .ok_or(ShapeError::Undefined)?;
        x = i64::from(x1)
            .checked_add(quotient)
            .ok_or(ShapeError::Undefined)? as i32;
    } else {
        x = if selected & 8 != 0 { b.right()? } else { b.x() };
        let dy = i64::from(difference(y2, y1)?);
        let dx_clip = i64::from(difference(x, x1)?);
        let dx = i64::from(difference(x2, x1)?);
        let quotient = dy
            .checked_mul(dx_clip)
            .and_then(|v| v.checked_div(dx))
            .ok_or(ShapeError::Undefined)?;
        y = i64::from(y1)
            .checked_add(quotient)
            .ok_or(ShapeError::Undefined)? as i32;
    }
    // Preserve each assignment, then reread both references and the possibly
    // aliased box before calculating the new outcode.
    let endpoint = if selected == out1 { 0 } else { 2 };
    frame.write(endpoint, x)?;
    frame.write(endpoint + 1, y)?;
    let next = clip_out_code(
        &frame.clip_box.get(),
        frame.read(endpoint)?,
        frame.read(endpoint + 1)?,
    )?;
    if endpoint == 0 {
        codes[0] = next;
    } else {
        codes[1] = next;
    }
    Ok(None)
}

/// `ClipLine` with explicit reference identities. Floyd detection uses a private
/// value copy and constant memory, never rejects a terminating path for taking
/// many iterations, and never supplies a numerical result. An ahead-of-caller
/// error/completion merely disables that probe; actual writes/errors stay ordered.
pub fn clip_line_frame(frame: &ClipLineFrame) -> Result<bool, ClipLineError> {
    let mut codes = [
        clip_out_code(&frame.clip_box.get(), frame.read(0)?, frame.read(1)?)?,
        clip_out_code(&frame.clip_box.get(), frame.read(2)?, frame.read(3)?)?,
    ];
    let probe = frame.clone();
    let mut probe_codes = codes;
    let mut probing = true;
    loop {
        if let Some(result) = clip_step(frame, &mut codes)? {
            return Ok(result);
        }
        if probing {
            for _ in 0..2 {
                if !matches!(clip_step(&probe, &mut probe_codes), Ok(None)) {
                    probing = false;
                    break;
                }
            }
            if probing && frame.key(codes)? == probe.key(probe_codes)? {
                return Err(ClipLineError::NonTerminating);
            }
        }
    }
}

/// Ordinary distinct-reference entry point. The return is the source's rejection
/// flag: true means outside; false means accepted (possibly with clipped ends).
pub fn clip_line(
    clip_box: &Box2I,
    x1: &mut i32,
    y1: &mut i32,
    x2: &mut i32,
    y2: &mut i32,
) -> Result<bool, ClipLineError> {
    let frame = ClipLineFrame::new(
        *clip_box,
        [*x1, *y1, *x2, *y2],
        [
            ClipScalarRef::Value(0),
            ClipScalarRef::Value(1),
            ClipScalarRef::Value(2),
            ClipScalarRef::Value(3),
        ],
    )?;
    let result = clip_line_frame(&frame);
    let [a, b, c, d] = frame.values();
    *x1 = a;
    *y1 = b;
    *x2 = c;
    *y2 = d;
    result
}

pub fn box_hit_test_point(hitter: Vector2I, hittee: &Box2I, accuracy: i32) -> ShapeResult<bool> {
    Ok(hittee.inflated_uniform(accuracy)?.contains(hitter)?)
}

pub fn box_hit_test_box(
    hitter: &Box2I,
    hittee: &Box2I,
    contained: bool,
    accuracy: i32,
) -> ShapeResult<bool> {
    let hitter = hitter.inflated_uniform(accuracy)?;
    Ok(if contained {
        hitter.contains_box(hittee)?
    } else {
        hitter.intersects(hittee)?
    })
}

/// Stack construction uses the accepted shape's explicitly supplied clone
/// allocator backend; constructing the temporary itself does not allocate it.
pub fn box_hit_test_chain(
    hitter: &ShapeLineChain,
    hittee: &Box2I,
    contained: bool,
    rect_allocator: ShapeAllocator<ShapeRect>,
) -> ShapeResult<bool> {
    let bbox = ShapeRect::from_box(hittee, rect_allocator);
    shape_hit_test(hitter, &bbox, contained)
}

pub fn box_hit_test_chain_rotated(
    hitter: &ShapeLineChain,
    hittee: &Box2I,
    rotation: EdaAngle,
    center: Vector2I,
    contained: bool,
    rect_allocator: ShapeAllocator<ShapeRect>,
    simple_allocator: ShapeAllocator<ShapeSimple>,
) -> ShapeResult<bool> {
    if rotation.is_zero() {
        return box_hit_test_chain(hitter, hittee, contained, rect_allocator);
    } else if rotation.is_cardinal() {
        let bbox = hittee.bounding_box_rotated(center, rotation)?;
        return box_hit_test_chain(hitter, &bbox, contained, rect_allocator);
    }
    let corners = [
        hittee.origin(),
        Vector2::new(hittee.right()?, hittee.top()),
        hittee.end()?,
        Vector2::new(hittee.left(), hittee.bottom()?),
    ];
    // The vector implicitly constructs SHAPE_LINE_CHAIN before SHAPE_SIMPLE's
    // copy-and-close constructor. Both are genuine accepted dependency bodies.
    let chain = ShapeLineChain::from_points(&corners, false)?;
    let mut shape = ShapeSimple::from_chain(&chain, simple_allocator)?;
    shape.rotate(rotation, center)?;
    shape_hit_test(hitter, &shape, contained)
}

/// `KIGEOM::ShapeHitTest` retains dynamic compound dispatch, short circuiting,
/// null-child behavior and segment visitation order, including after deferrals.
pub fn shape_hit_test(
    hitter: &ShapeLineChain,
    hittee: &dyn Shape,
    contained: bool,
) -> ShapeResult<bool> {
    let collides_any = || hittee.collide_shape(hitter, 0, None, None);
    let collides_all = || -> ShapeResult<bool> {
        if let Some(compound) = hittee.as_any().downcast_ref::<ShapeCompound>() {
            for subshape in compound.shapes() {
                let Some(subshape) = subshape else {
                    return Ok(false);
                };
                if !subshape.collide_shape(hitter, 0, None, None)? {
                    return Ok(false);
                }
            }
            Ok(true)
        } else {
            hittee.collide_shape(hitter, 0, None, None)
        }
    };
    let intersects_any = || -> ShapeResult<bool> {
        let count = hitter.segment_count();
        for i in 0..count {
            if hittee.collide_seg(&hitter.csegment(i)?, 0, None, None)? {
                return Ok(true);
            }
        }
        Ok(false)
    };
    if hitter.is_closed() {
        if contained {
            Ok(collides_all()? && !intersects_any()?)
        } else {
            collides_any()
        }
    } else {
        intersects_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approximation_clamps_and_nan_increment_keep_the_source_first_operand() -> ShapeResult<()> {
        assert_eq!(
            get_arc_to_segment_count(1, 10, EdaAngle::degrees(360.0))?,
            8
        );
        assert_eq!(
            get_arc_to_segment_count(-1, -1, EdaAngle::degrees(-90.0))?,
            2
        );
        assert_eq!(
            get_arc_to_segment_count(1000, 1, EdaAngle::degrees(360.0))?,
            70
        );
        assert_eq!(circle_to_end_segment_delta_radius(1000, 8)?, 82);
        assert_eq!(circle_to_end_segment_delta_radius(-1000, 8)?, 82);
        assert_eq!(circle_to_end_segment_delta_radius(0, i32::MIN)?, 0);
        assert_eq!(
            get_arc_to_segment_count(1, 1, EdaAngle::degrees(f64::NAN)),
            Err(ShapeError::Unported {
                upstream: "wxOnAssert",
                unit: "libs.kimath.src.math.util.application.ui.p001",
            })
        );
        Ok(())
    }

    #[test]
    fn scope_destructors_clear_instead_of_restoring_or_counting_nesting() {
        let state = ArcRadiusCorrectionState::new();
        assert_eq!(state.get_circle_to_poly_correction(-17), -17);
        let outer = state.disable();
        assert_eq!(state.get_circle_to_poly_correction(17), 0);
        let inner = state.disable();
        drop(inner);
        assert_eq!(state.get_circle_to_poly_correction(17), 17);
        let copy = outer.clone();
        assert_eq!(state.get_circle_to_poly_correction(17), 17);
        let mut another = state.disable();
        another.clone_from(&copy);
        assert_eq!(state.get_circle_to_poly_correction(17), 0);
        drop(copy);
        assert_eq!(state.get_circle_to_poly_correction(17), 17);
        drop(outer);
        drop(another);
    }

    #[test]
    fn empty_class_assignment_keeps_the_destination_request_host() {
        let left = ArcRadiusCorrectionState::new();
        let right = ArcRadiusCorrectionState::new();
        let mut destination = left.disable();
        let source = right.disable();
        destination.clone_from(&source);
        // Request ownership is host metadata, not a field of the C++ empty
        // class. Its default assignment cannot retarget a destructor effect.
        drop(destination);
        assert_eq!(left.get_circle_to_poly_correction(17), 17);
        assert_eq!(right.get_circle_to_poly_correction(17), 0);
        drop(source);
    }

    #[test]
    fn clipping_writes_aliases_in_source_assignment_order() -> Result<(), ClipLineError> {
        let clip_box =
            Box2I::new(Vector2::new(0, 0), Vector2::new(10, 10)).map_err(ShapeError::from)?;
        let (mut x1, mut y1, mut x2, mut y2) = (-5, 5, 15, 5);
        assert!(!clip_line(&clip_box, &mut x1, &mut y1, &mut x2, &mut y2)?);
        assert_eq!([x1, y1, x2, y2], [0, 5, 10, 5]);
        let frame = ClipLineFrame::new(
            clip_box,
            [-5, 100, 15, 5],
            [
                ClipScalarRef::Value(0),
                ClipScalarRef::Value(0),
                ClipScalarRef::Value(2),
                ClipScalarRef::Value(3),
            ],
        )?;
        assert!(!clip_line_frame(&frame)?);
        assert_eq!(frame.coordinates()?, [0, 0, 10, 3]);
        assert_eq!(frame.values(), [0, 100, 10, 3]);
        Ok(())
    }

    #[test]
    fn origin_reference_assignment_keeps_the_box_initialization_flag() -> ShapeResult<()> {
        let frame = ClipLineFrame::new(Box2I::default(), [0; 4], [ClipScalarRef::OriginX; 4])?;
        frame.write(0, 7)?;
        assert_eq!(frame.clip_box().x(), 7);
        assert!(!frame.clip_box().is_valid());
        Ok(())
    }

    #[test]
    fn empty_closed_selection_still_dispatches_compound_containment() -> ShapeResult<()> {
        let mut compound = ShapeCompound::new();
        let closed = ShapeLineChain::from_members(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            true,
            0,
            Box2I::default(),
        );
        // The source tests IsClosed, without a three-point condition. All-of
        // on an empty compound is true; the empty outline cannot intersect it.
        assert!(shape_hit_test(&closed, &compound, true)?);
        assert!(!shape_hit_test(&ShapeLineChain::new(), &compound, true)?);
        compound.add_shape(None)?;
        assert!(!shape_hit_test(&closed, &compound, true)?);
        Ok(())
    }
}
