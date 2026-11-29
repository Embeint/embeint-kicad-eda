// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/grid_geometry.cpp.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The out-of-line `GRID_GEOMETRY` members (libs/kimath/src/geometry/grid_geometry.cpp) at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `libs.kimath.src.geometry.grid_geometry.application.ui.p001` owns `Snap`
//! ([`GridGeometry::snap`]), `Contains` ([`GridGeometry::contains`]) and `Area`
//! ([`GridGeometry::area`]). The [`GridGeometry`] type, its [`GridKind`] and the inline
//! `TakesPrecedenceOver` belong to the geometry header unit ([`HEADER_UNIT`]); `GetRotated` is the
//! trigo.h port ([`crate::trigo_header`]) over trigo.cpp's `RotatePoint( double*, double*, ... )`,
//! and `std::hypot`, `std::atan2`, `std::cos`/`std::sin` are the glibc 2.39 backends behind
//! [`crate::reference_libm`].
//!
//! `double` results follow the GCC 13.3 compilation of grid_geometry.cpp in the oracle (the
//! operand GCC makes an instruction's destination keeps its NaN over the other operand's):
//! `aPoint - origin` and the final `+ origin` are `subpd`/`addpd` with `aPoint` and `origin` as
//! destinations; the polar candidate is `cos( phiQ ) * rSnapped` and `rSnapped * sin( phiQ )`,
//! from one glibc `sincos` call; `Area` multiplies left to right with the constant first. The
//! `std::round` and `std::abs` calls are exact (`round`, `andpd`).
//!
//! `static_cast<int>` of a NaN or of a value whose truncation leaves the `int` range, the
//! negation of `INT_MIN` and a `std::clamp` whose upper bound is below its lower bound (a
//! violated precondition) are undefined; [`GridGeometry::snap`] refuses them with
//! [`GridError::Undefined`] at the first such operation. `Contains` and `Area` are defined for
//! every input.
//!
//! The `default:` branch of each switch (a `KIND` value other than `CARTESIAN` or `POLAR`, which
//! the `int`-based `enum class` can hold; [`GridKind`] has one representation per value, so the
//! underlying values 0 and 1 always take the named branches) runs `wxFAIL_MSG`: when an assertion handler is set,
//! that calls `wxOnAssert`, a host effect. The `*_with` variants pass the exact arguments of that
//! call ([`WxFail`]) to a caller-supplied host; the production variants have no host and defer
//! with [`WX_ON_ASSERT`]. Only when a host returns does the body continue to its `return`.
use crate::eda_angle::{self, AngleUnit, EdaAngle, GeometryError, GeometryResult};
use crate::fp;
use crate::geometry_headers::{GridGeometry, GridKind};
use crate::reference_libm;
use crate::trigo_header::get_rotated_d;
use crate::vector::{Vector2, Vector2D};

/// This unit.
pub const UNIT: &str = "libs.kimath.src.geometry.grid_geometry.application.ui.p001";
/// Owner of `geometry/grid_geometry.h` (the type, its kinds and `TakesPrecedenceOver`).
pub const HEADER_UNIT: &str = eda_angle::UNIT;
/// The upstream symbol of the host assertion effect of `wxFAIL_MSG`.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// `M_PI` (glibc math.h), which rounds to [`core::f64::consts::PI`]; `2 * M_PI` is exact.
const TWO_PI: f64 = 2.0 * core::f64::consts::PI;

/// One `wxFAIL_MSG( msg )` site, as the arguments its expansion passes to `wxOnAssert`
/// (wx 3.2 `wxFAIL_MSG` -> `wxFAIL_COND_MSG( "Assert failure", msg )` -> `wxFAIL_COND_MSG_AT`)
/// when `wxTheAssertHandler` is set. `__FILE__` is the compiler's spelling of the
/// grid_geometry.cpp path and is left to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxFail {
    /// `__LINE__` in the pinned grid_geometry.cpp.
    pub line: u32,
    /// `__WXFUNCTION__` (`__FUNCTION__`).
    pub function: &'static str,
    /// The condition argument: `#cond` of the literal `"Assert failure"`, so in double quotes.
    pub condition: &'static str,
    /// The `wxT( ... )` message.
    pub message: &'static str,
}

const ASSERT_FAILURE: &str = "\"Assert failure\"";
/// grid_geometry.cpp:86, `Snap`'s `default:`.
pub const WX_FAIL_SNAP: WxFail = WxFail {
    line: 86,
    function: "Snap",
    condition: ASSERT_FAILURE,
    message: "GRID_GEOMETRY::Snap: unhandled KIND",
};
/// grid_geometry.cpp:119, `Contains`' `default:`.
pub const WX_FAIL_CONTAINS: WxFail = WxFail {
    line: 119,
    function: "Contains",
    condition: ASSERT_FAILURE,
    message: "GRID_GEOMETRY::Contains: unhandled KIND",
};
/// grid_geometry.cpp:136, `Area`'s `default:`.
pub const WX_FAIL_AREA: WxFail = WxFail {
    line: 136,
    function: "Area",
    condition: ASSERT_FAILURE,
    message: "GRID_GEOMETRY::Area: unhandled KIND",
};

/// The host's `wxOnAssert`: `Ok` when it returns, as wx's default handler does.
pub type OnAssert<'a> = dyn FnMut(&WxFail) -> GeometryResult<()> + 'a;

/// The production host: none is ported, so the call defers to [`WX_ON_ASSERT`].
pub fn deferred_assert(_fail: &WxFail) -> GeometryResult<()> {
    // UNPORTED(libs.kimath.src.geometry.grid_geometry.application.ui.p001): wxOnAssert
    eda_angle::missing(WX_ON_ASSERT, UNIT)
}

/// Why `Snap` produced no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridError {
    /// The pinned C++ evaluation is undefined for this input.
    Undefined,
    /// A dependency call that is not yet ported.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

pub type GridResult<T> = Result<T, GridError>;

impl From<GeometryError> for GridError {
    fn from(error: GeometryError) -> Self {
        match error {
            GeometryError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            _ => Self::Undefined,
        }
    }
}

/// `static_cast<int>( double )`: truncation, undefined for a NaN or a truncated value outside the
/// `int` range.
fn to_int(value: f64) -> GridResult<i32> {
    if value > -2_147_483_649.0 && value < 2_147_483_648.0 {
        Ok(value as i32)
    } else {
        Err(GridError::Undefined)
    }
}

/// `std::clamp( value, lo, hi )` for `int`; its precondition `!( hi < lo )` is checked.
fn clamp(value: i32, lo: i32, hi: i32) -> GridResult<i32> {
    if hi < lo {
        return Err(GridError::Undefined);
    }
    Ok(value.clamp(lo, hi))
}

/// `GetRotated( aPoint - origin, EDA_ANGLE( -orientation, RADIANS_T ) )`, the point in the
/// grid's own frame.
fn local(grid: &GridGeometry, point: Vector2D) -> Vector2D {
    let shifted = Vector2::new(
        fp::sub(point.x, grid.origin.x),
        fp::sub(point.y, grid.origin.y),
    );
    get_rotated_d(
        shifted,
        EdaAngle::new(-grid.orientation, AngleUnit::Radians),
    )
}

impl GridGeometry {
    /// `GRID_GEOMETRY::Snap`: the nearest on-grid position, `aPoint` unchanged for a
    /// non-positive pitch. Defers at `wxOnAssert` for an unnamed kind.
    pub fn snap(&self, point: Vector2D) -> GridResult<Vector2D> {
        self.snap_with(point, &mut deferred_assert)
    }

    /// [`GridGeometry::snap`] with `on_assert` as the `wxOnAssert` host.
    pub fn snap_with(&self, point: Vector2D, on_assert: &mut OnAssert) -> GridResult<Vector2D> {
        let local = local(self, point);

        let candidate = match self.kind {
            GridKind::POLAR => {
                let dr = self.pitch.x;
                let d_phi = self.pitch.y;
                let r_max = self.extent.x;
                let phi_max = self.extent.y;

                if dr <= 0.0 || d_phi <= 0.0 {
                    return Ok(point);
                }

                let r = reference_libm::hypot(local.x, local.y);
                let max_r_idx = to_int(eda_angle::div(r_max, dr))?;
                let r_idx = clamp(to_int(eda_angle::div(r, dr).round())?, 0, max_r_idx)?;

                // Normalise phi to [0, 2*pi) and clamp to the last drawn spoke; otherwise
                // a cursor just inside the wedge rounds up past the last spoke.
                let mut phi = reference_libm::atan2(local.y, local.x);

                if phi < 0.0 {
                    phi = fp::add(phi, TWO_PI);
                }

                let max_p_idx = to_int(eda_angle::div(phi_max, d_phi))?;
                let p_idx = clamp(to_int(eda_angle::div(phi, d_phi).round())?, 0, max_p_idx)?;

                let phi_q = fp::mul(f64::from(p_idx), d_phi);
                let r_snapped = fp::mul(f64::from(r_idx), dr);

                // GCC evaluates std::cos and std::sin of phiQ with one glibc sincos call.
                let (sin_q, cos_q) = reference_libm::sincos(phi_q);
                Vector2::new(fp::mul(cos_q, r_snapped), fp::mul(r_snapped, sin_q))
            }
            GridKind::CARTESIAN => {
                let dx = self.pitch.x;
                let dy = self.pitch.y;

                if dx <= 0.0 || dy <= 0.0 {
                    return Ok(point);
                }

                // Centred on origin; extent is size/2.  Indices go -N..+N.
                let n_x = to_int(eda_angle::div(self.extent.x, dx))?;
                let n_y = to_int(eda_angle::div(self.extent.y, dy))?;

                let x_idx = clamp(
                    to_int(eda_angle::div(local.x, dx).round())?,
                    n_x.checked_neg().ok_or(GridError::Undefined)?,
                    n_x,
                )?;
                let y_idx = clamp(
                    to_int(eda_angle::div(local.y, dy).round())?,
                    n_y.checked_neg().ok_or(GridError::Undefined)?,
                    n_y,
                )?;

                Vector2::new(fp::mul(f64::from(x_idx), dx), fp::mul(f64::from(y_idx), dy))
            }
            // default: (an unnamed KIND)
            _ => {
                on_assert(&WX_FAIL_SNAP)?;
                return Ok(point);
            }
        };

        let rotated = get_rotated_d(
            candidate,
            EdaAngle::new(self.orientation, AngleUnit::Radians),
        );
        Ok(Vector2::new(
            fp::add(self.origin.x, rotated.x),
            fp::add(self.origin.y, rotated.y),
        ))
    }

    /// `GRID_GEOMETRY::Contains`: whether `point` is within `tolerance` of the coverage (the C++
    /// default tolerance is 0). Defers at `wxOnAssert` for an unnamed kind.
    pub fn contains(&self, point: Vector2D, tolerance: f64) -> GeometryResult<bool> {
        self.contains_with(point, tolerance, &mut deferred_assert)
    }

    /// [`GridGeometry::contains`] with `on_assert` as the `wxOnAssert` host.
    pub fn contains_with(
        &self,
        point: Vector2D,
        tolerance: f64,
        on_assert: &mut OnAssert,
    ) -> GeometryResult<bool> {
        let local = local(self, point);

        match self.kind {
            GridKind::POLAR => {
                let r = reference_libm::hypot(local.x, local.y);

                if r > self.extent.x + tolerance {
                    return Ok(false);
                }

                let phi_max = self.extent.y;
                let mut phi = reference_libm::atan2(local.y, local.x);

                // atan2 is at least -pi, so at most one pass; a NaN never enters.
                while phi < 0.0 {
                    phi = fp::add(phi, TWO_PI);
                }

                Ok(phi <= phi_max.abs())
            }
            GridKind::CARTESIAN => Ok(local.x >= -self.extent.x - tolerance
                && local.x <= self.extent.x + tolerance
                && local.y >= -self.extent.y - tolerance
                && local.y <= self.extent.y + tolerance),
            // default: (an unnamed KIND)
            _ => {
                on_assert(&WX_FAIL_CONTAINS)?;
                Ok(false)
            }
        }
    }

    /// `GRID_GEOMETRY::Area`: the coverage area. Defers at `wxOnAssert` for an unnamed kind.
    pub fn area(&self) -> GeometryResult<f64> {
        self.area_with(&mut deferred_assert)
    }

    /// [`GridGeometry::area`] with `on_assert` as the `wxOnAssert` host.
    pub fn area_with(&self, on_assert: &mut OnAssert) -> GeometryResult<f64> {
        match self.kind {
            // Polar wedge: 0.5 * r^2 * phi.
            GridKind::POLAR => Ok(fp::mul(
                fp::mul(fp::mul(0.5, self.extent.x), self.extent.x),
                self.extent.y.abs(),
            )),
            // Centred rectangle: 4 * (size/2).x * (size/2).y.
            GridKind::CARTESIAN => Ok(fp::mul(fp::mul(4.0, self.extent.x), self.extent.y).abs()),
            // default: (an unnamed KIND)
            _ => {
                on_assert(&WX_FAIL_AREA)?;
                Ok(0.0)
            }
        }
    }
}

#[cfg(test)]
#[path = "grid_geometry_tests.rs"]
mod tests;
