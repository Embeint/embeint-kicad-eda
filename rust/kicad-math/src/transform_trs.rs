// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/transform_trs.cpp and
// libs/kimath/include/geometry/transform_trs.h.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `TRANSFORM_TRS` (libs/kimath/src/geometry/transform_trs.cpp) at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7: translate, rotate and scale, applied in the order
//! scale, rotate, translate.
//!
//! Unit `libs.kimath.src.geometry.transform_trs.application.ui.p001` owns every out-of-line body:
//! both `Apply` and both `InverseApply` overloads, `RescaleAround`, `IsIdentity`,
//! `IsUniformScale`, `HasUnitScale`, `ApplyLinearScale`, `InverseApplyLinearScale`,
//! `operator==` and the file-local `sameScale`.
//!
//! Minimum co-port, ownership unchanged: the four members, both constructors and the four getters
//! of [`TransformTrs`] come from `geometry/transform_trs.h`, owned by [`HEADER_UNIT`] (todo; no
//! claim). The header's `SetTranslate`, `SetRotate`, `SetScale` are not needed by these bodies and
//! stay with it; Rust derives `!=` from the ported `operator==`, as the header's inline
//! `operator!=` (`!( *this == aOther )`) does.
//!
//! `RotatePoint( VECTOR2D&, ... )` is the trigo.h port over trigo.cpp ([`crate::trigo_header`]);
//! `KiROUND` the util.h port, whose saturating overflow logs through the math util unit's
//! `kimathLogOverflow` on the wx host the `_with` members take ([`KimathLog`]): the production
//! [`PINNED_LOG`] defers at its `wxOnAssert`, a returning host (the reference process's) lets the
//! saturated value continue. The only undefined operation is the `int` difference
//! `m_translate - aFixedPoint` of `RescaleAround`, refused with [`TrsError::Undefined`].
//!
//! `double` results follow the GCC 13.3 compilation of transform_trs.cpp in the oracle (the
//! instruction's destination operand keeps its NaN): `aPoint * scale` and `m_scale * aS` have the
//! left operand as destination, but `offset *= aS` in `RescaleAround` and `aLength * scale` in
//! `ApplyLinearScale` have `aS` and `scale` as destination; the translation is added as
//! `translate + v`. `KiROUND` of the `y` component is evaluated before `x` (GCC evaluates the
//! `VECTOR2I` constructor's arguments right to left).
use crate::eda_angle::{self, EdaAngle, ANGLE_0};
use crate::fp;
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::trigo_header::rotate_point_d;
use crate::util::round_i32_with;
use crate::vector::{Vector2, Vector2D, Vector2I, VectorDomainError};

/// This unit.
pub const UNIT: &str = "libs.kimath.src.geometry.transform_trs.application.ui.p001";
/// Owner of `geometry/transform_trs.h` (the type co-port).
pub const HEADER_UNIT: &str = "libs.kimath.include.geometry.application.pure.p002";

/// Why a `TRANSFORM_TRS` operation produced no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrsError {
    /// The pinned C++ evaluation is undefined for this input.
    Undefined,
    /// A dependency call that is not yet ported.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

pub type TrsResult<T> = Result<T, TrsError>;

impl From<VectorDomainError> for TrsError {
    fn from(error: VectorDomainError) -> Self {
        match error {
            VectorDomainError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            _ => Self::Undefined,
        }
    }
}

/// `TRANSFORM_TRS`: `m_translate`, `m_rotate`, `m_scaleX`, `m_scaleY`.
#[derive(Clone, Copy, Debug)]
pub struct TransformTrs {
    translate: Vector2I,
    rotate: EdaAngle,
    scale_x: f64,
    scale_y: f64,
}

impl Default for TransformTrs {
    /// `TRANSFORM_TRS()`: no translation, `ANGLE_0`, unit scales.
    fn default() -> Self {
        Self::new(Vector2::new(0, 0), ANGLE_0, 1.0, 1.0)
    }
}

impl PartialEq for TransformTrs {
    /// `TRANSFORM_TRS::operator==`: every member compared with `==` (so a NaN scale or angle is
    /// unequal to itself and `-0.0 == 0.0`).
    fn eq(&self, other: &Self) -> bool {
        self.translate == other.translate
            && self.rotate == other.rotate
            && self.scale_x == other.scale_x
            && self.scale_y == other.scale_y
    }
}

/// `sameScale` (file-local): composing and decomposing a rotation can leave a scale one unit in
/// the last place off.
fn same_scale(a: f64, b: f64) -> bool {
    // std::max( |a|, |b| ) is ( |a| < |b| ) ? |b| : |a|; only the comparison is observable.
    let (fa, fb) = (a.abs(), b.abs());
    let max = if fa < fb { fb } else { fa };
    (a - b).abs() <= 1e-9 * max
}

/// `KiROUND( r.x ), KiROUND( r.y )`, `y` first as compiled, so a host sees `y`'s overflow log
/// before `x`'s.
fn round_xy(r: Vector2D, log: &dyn KimathLog) -> TrsResult<Vector2I> {
    let y = round_i32_with(r.y, log)?;
    let x = round_i32_with(r.x, log)?;
    Ok(Vector2::new(x, y))
}

fn to_d(p: Vector2I) -> Vector2D {
    Vector2::new(f64::from(p.x), f64::from(p.y))
}

impl TransformTrs {
    /// `TRANSFORM_TRS( aTranslate, aRotate, aScaleX, aScaleY )`.
    pub const fn new(translate: Vector2I, rotate: EdaAngle, scale_x: f64, scale_y: f64) -> Self {
        Self {
            translate,
            rotate,
            scale_x,
            scale_y,
        }
    }

    /// `GetTranslate`.
    pub const fn translate(&self) -> Vector2I {
        self.translate
    }

    /// `GetRotate`.
    pub const fn rotate(&self) -> EdaAngle {
        self.rotate
    }

    /// `GetScaleX`.
    pub const fn scale_x(&self) -> f64 {
        self.scale_x
    }

    /// `GetScaleY`.
    pub const fn scale_y(&self) -> f64 {
        self.scale_y
    }

    /// Header-owned `SetTranslate` (`libs.kimath.include.geometry.application.pure.p002`).
    pub fn set_translate(&mut self, value: Vector2I) {
        self.translate = value;
    }

    /// Header-owned `SetRotate`; assignment preserves the angle's actual bits.
    pub fn set_rotate(&mut self, value: EdaAngle) {
        self.rotate = value;
    }

    /// Header-owned `SetScale`, X assigned before Y, with no normalization.
    pub fn set_scale(&mut self, x: f64, y: f64) {
        self.scale_x = x;
        self.scale_y = y;
    }

    /// `Apply( const VECTOR2D& )`: scale, rotate, then translate.
    pub fn apply_d(&self, point: Vector2D) -> Vector2D {
        let mut scaled = Vector2::new(
            fp::mul(point.x, self.scale_x),
            fp::mul(point.y, self.scale_y),
        );
        rotate_point_d(&mut scaled, self.rotate);
        let t = to_d(self.translate);
        Vector2::new(fp::add(t.x, scaled.x), fp::add(t.y, scaled.y))
    }

    /// `Apply( const VECTOR2I& )`: the `double` result rounded with `KiROUND`.
    pub fn apply_i(&self, point: Vector2I) -> TrsResult<Vector2I> {
        self.apply_i_with(point, &PINNED_LOG)
    }

    /// [`Self::apply_i`] with `log` as the wx host of its `KiROUND` overflow logs.
    pub fn apply_i_with(&self, point: Vector2I, log: &dyn KimathLog) -> TrsResult<Vector2I> {
        round_xy(self.apply_d(to_d(point)), log)
    }

    /// `InverseApply( const VECTOR2D& )`: untranslate, unrotate, then unscale.
    pub fn inverse_apply_d(&self, point: Vector2D) -> Vector2D {
        let t = to_d(self.translate);
        let mut shifted = Vector2::new(fp::sub(point.x, t.x), fp::sub(point.y, t.y));
        rotate_point_d(&mut shifted, -self.rotate);
        Vector2::new(
            eda_angle::div(shifted.x, self.scale_x),
            eda_angle::div(shifted.y, self.scale_y),
        )
    }

    /// `InverseApply( const VECTOR2I& )`: the `double` result rounded with `KiROUND`.
    pub fn inverse_apply_i(&self, point: Vector2I) -> TrsResult<Vector2I> {
        self.inverse_apply_i_with(point, &PINNED_LOG)
    }

    /// [`Self::inverse_apply_i`] with `log` as the wx host of its `KiROUND` overflow logs.
    pub fn inverse_apply_i_with(
        &self,
        point: Vector2I,
        log: &dyn KimathLog,
    ) -> TrsResult<Vector2I> {
        round_xy(self.inverse_apply_d(to_d(point)), log)
    }

    /// `RescaleAround( aFixedPoint, aSx, aSy )`: this transform scaled by `aSx`, `aSy` in its own
    /// frame, with the position moved so that `aFixedPoint` stays put.
    pub fn rescale_around(&self, fixed: Vector2I, sx: f64, sy: f64) -> TrsResult<Self> {
        self.rescale_around_with(fixed, sx, sy, &PINNED_LOG)
    }

    /// [`Self::rescale_around`] with `log` as the wx host of its `KiROUND` overflow logs.
    pub fn rescale_around_with(
        &self,
        fixed: Vector2I,
        sx: f64,
        sy: f64,
        log: &dyn KimathLog,
    ) -> TrsResult<Self> {
        let mut result = *self;

        // aSx/aSy are scale multipliers in the footprint's own frame, so the local
        // scale factors scale directly.
        result.scale_x = fp::mul(self.scale_x, sx);
        result.scale_y = fp::mul(self.scale_y, sy);

        // The offset from the fixed point is in board axes. Rotate it into the
        // footprint frame, scale it there, then rotate back (R D R^-1) so the position
        // move matches the local scaling when the footprint is rotated.
        let dx = self
            .translate
            .x
            .checked_sub(fixed.x)
            .ok_or(TrsError::Undefined)?;
        let dy = self
            .translate
            .y
            .checked_sub(fixed.y)
            .ok_or(TrsError::Undefined)?;
        let mut offset = Vector2::new(f64::from(dx), f64::from(dy));
        rotate_point_d(&mut offset, -self.rotate);
        offset.x = fp::mul(sx, offset.x);
        offset.y = fp::mul(sy, offset.y);
        rotate_point_d(&mut offset, self.rotate);

        let f = to_d(fixed);
        result.translate = round_xy(
            Vector2::new(fp::add(f.x, offset.x), fp::add(f.y, offset.y)),
            log,
        )?;
        Ok(result)
    }

    /// `IsIdentity`.
    pub fn is_identity(&self) -> bool {
        self.translate == Vector2::new(0, 0) && self.rotate.is_zero() && self.has_unit_scale()
    }

    /// `IsUniformScale`: scales that differ only by rounding count as equal.
    pub fn is_uniform_scale(&self) -> bool {
        same_scale(self.scale_x, self.scale_y)
    }

    /// `HasUnitScale`: both scales are 1, ignoring rounding.
    pub fn has_unit_scale(&self) -> bool {
        same_scale(self.scale_x, 1.0) && same_scale(self.scale_y, 1.0)
    }

    /// The scale of a length: `m_scaleX` when uniform, else the mean of both scales. GCC compiles
    /// `/ 2` as `* 0.5`, which has the same result for every operand.
    fn linear_scale(&self) -> f64 {
        if self.is_uniform_scale() {
            self.scale_x
        } else {
            eda_angle::div(fp::add(self.scale_x, self.scale_y), 2.0)
        }
    }

    /// `ApplyLinearScale( aLength )`: `aLength * scale`, compiled with `scale` as destination.
    pub fn apply_linear_scale(&self, length: f64) -> f64 {
        fp::mul(self.linear_scale(), length)
    }

    /// `InverseApplyLinearScale( aLength )`: `aLength / scale`.
    pub fn inverse_apply_linear_scale(&self, length: f64) -> f64 {
        eda_angle::div(length, self.linear_scale())
    }
}

#[cfg(test)]
#[path = "transform_trs_tests.rs"]
mod tests;
