// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/direction_45.cpp.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The complete `DIRECTION_45::BuildInitialTrace` body at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7. Header members remain in `direction45`.
//! All dependency errors retain their actual owner; every continuation after them is present.
use crate::direction45::{CornerMode, Direction45};
use crate::eda_angle::{ANGLE_45, ANGLE_90};
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::shape::{ShapeError, ShapeResult, MIN_PRECISION_IU};
use crate::shape_arc::ShapeArc;
use crate::shape_line_chain::ShapeLineChain;
use crate::shape_line_chain_source_p001::{ProductionHost, SlcHost};
use crate::{fp, reference_libm, trigo_header, util, Vector2, Vector2D, Vector2I};

pub const UNIT: &str = "libs.kimath.src.geometry.direction_45.application.ui.p001";

fn checked<T>(v: Option<T>) -> ShapeResult<T> {
    v.ok_or(ShapeError::Undefined)
}
fn close_component(a: i32, b: i32) -> ShapeResult<bool> {
    Ok(checked(checked(a.checked_sub(b))?.checked_abs())? < MIN_PRECISION_IU)
}

impl Direction45 {
    /// Omitting `aStartDiagonal=false` and `aMode=MITERED_45` in the pinned declaration.
    pub fn build_initial_trace_default(
        &self,
        p0: Vector2I,
        p1: Vector2I,
    ) -> ShapeResult<ShapeLineChain> {
        self.build_initial_trace(p0, p1, false, CornerMode::Mitered45)
    }

    /// The typed declared corner modes, on the canonical production dependency hosts.
    pub fn build_initial_trace(
        &self,
        p0: Vector2I,
        p1: Vector2I,
        start_diagonal: bool,
        mode: CornerMode,
    ) -> ShapeResult<ShapeLineChain> {
        self.build_initial_trace_raw(p0, p1, start_diagonal, mode as i32)
    }

    /// Raw input for the unscoped C++ enum without a fixed underlying type.
    /// Its defined conversion domain is 0..=3, even when a shortcut would return early.
    pub fn build_initial_trace_raw(
        &self,
        p0: Vector2I,
        p1: Vector2I,
        start_diagonal: bool,
        mode: i32,
    ) -> ShapeResult<ShapeLineChain> {
        self.build_initial_trace_with(
            p0,
            p1,
            start_diagonal,
            mode,
            &PINNED_LOG,
            &mut ProductionHost,
        )
    }

    /// The same owned body with explicit hosts for its KiROUND/Resize/Simplify calls and
    /// the line-chain assertion effects. Arc constructors keep their accepted production host.
    pub fn build_initial_trace_with(
        &self,
        p0: Vector2I,
        p1: Vector2I,
        start_diagonal: bool,
        mode: i32,
        log: &dyn KimathLog,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<ShapeLineChain> {
        if !(0..=3).contains(&mode) {
            return Err(ShapeError::Undefined);
        }
        let start_diagonal = if self.dir() == Self::UNDEFINED {
            start_diagonal
        } else {
            self.is_diagonal()
        };
        let dx = checked(p1.x.checked_sub(p0.x))?;
        let w = checked(dx.checked_abs())?;
        let dy = checked(p1.y.checked_sub(p0.y))?;
        let h = checked(dy.checked_abs())?;
        let sw = dx.signum();
        let sh = dy.signum();
        let is_90_mode =
            mode == CornerMode::Rounded90 as i32 || mode == CornerMode::Mitered90 as i32;
        let mut pl = ShapeLineChain::new();

        // A single straight/diagonal segment avoids precision handling for fillets.
        if w == 0 || h == 0 || (!is_90_mode && h == w) {
            pl.append(p0, false)?;
            pl.append(p1, false)?;
            return Ok(pl);
        }
        let mp0;
        let mut mp1 = Vector2::new(0, 0);
        let mut tangent_length = 0;
        if is_90_mode {
            mp0 = if start_diagonal == (h >= w) {
                Vector2::new(checked(w.checked_mul(sw))?, 0) // direction E
            } else {
                Vector2::new(0, checked(sh.checked_mul(h))?) // direction N
            };
        } else if w > h {
            mp0 = Vector2::new(checked(checked(w.checked_sub(h))?.checked_mul(sw))?, 0);
            mp1 = Vector2::new(checked(h.checked_mul(sw))?, checked(h.checked_mul(sh))?);
            tangent_length =
                checked(checked(w.checked_sub(h))?.checked_sub(mp1.euclidean_norm()?))?;
        } else {
            mp0 = Vector2::new(0, checked(sh.checked_mul(checked(h.checked_sub(w))?))?);
            mp1 = Vector2::new(checked(sw.checked_mul(w))?, checked(sh.checked_mul(w))?);
            tangent_length =
                checked(checked(h.checked_sub(w))?.checked_sub(mp1.euclidean_norm()?))?;
        }
        let mut arc = ShapeArc::new();
        match mode {
            m if m == CornerMode::Mitered45 as i32 => {
                // mp0 starts straight; mp1 starts diagonally.
                pl.append(p0, false)?;
                pl.append(p0.try_add(if start_diagonal { mp1 } else { mp0 })?, false)?;
                pl.append(p1, false)?;
            }
            m if m == CornerMode::Rounded45 as i32 => {
                // Tangent length is the straight length less the diagonal length. Its sign
                // selects which end receives the arc, independently of diagonal start.
                if w == h {
                    pl.append(p0, false)?;
                    pl.append(p1, false)?;
                } else {
                    let diag2 = if tangent_length >= 0 {
                        mp1.squared_euclidean_norm()?
                    } else {
                        mp0.squared_euclidean_norm()?
                    } as f64;
                    let cos_135 = reference_libm::cos(fp::mul(3.0, core::f64::consts::FRAC_PI_4));
                    let diag_length =
                        fp::sub(fp::mul(2.0, diag2), fp::mul(fp::mul(2.0, diag2), cos_135)).sqrt();
                    let cos_67_5 = reference_libm::cos(crate::eda_angle::div(
                        fp::mul(67.5, core::f64::consts::PI),
                        180.0,
                    ));
                    let radius = util::round_i32_with(
                        crate::eda_angle::div(diag_length, fp::mul(2.0, cos_67_5)),
                        log,
                    )?;
                    let rotation_sign = if w > h {
                        checked(checked(sw.checked_mul(sh))?.checked_mul(-1))?
                    } else {
                        checked(sw.checked_mul(sh))?
                    };
                    let rotation = f64::from(rotation_sign);
                    if start_diagonal {
                        if tangent_length >= 0 {
                            // Positive tangent, diagonal start: arc at the start.
                            let endpoint = p1.try_sub(mp0.resize_with(tangent_length, log)?)?;
                            arc.construct_from_start_end_angle(
                                p0,
                                endpoint,
                                ANGLE_45 * rotation,
                                0.0,
                            )?;
                            if arc.get_p0() == arc.get_p1() {
                                pl.append(p0, false)?;
                            } else {
                                pl.append_arc_with(&arc, host)?;
                            }
                            pl.append(p1, false)?;
                        } else {
                            // Negative tangent, diagonal start: arc at the end.
                            let endpoint = p0.try_add(
                                mp1.resize_with(checked(tangent_length.checked_abs())?, log)?,
                            )?;
                            arc.construct_from_start_end_angle(
                                endpoint,
                                p1,
                                ANGLE_45 * rotation,
                                0.0,
                            )?;
                            pl.append(p0, false)?;
                            if arc.get_p0() == arc.get_p1() {
                                pl.append(p1, false)?;
                            } else {
                                pl.append_arc_with(&arc, host)?;
                            }
                        }
                    } else {
                        let mut center_dir = Vector2D::new(f64::from(mp0.x), f64::from(mp0.y));
                        trigo_header::rotate_point_d(&mut center_dir, ANGLE_90 * rotation);
                        if tangent_length >= 0 {
                            // Positive tangent, straight start: arc at the end.
                            let endpoint = p0.try_add(mp0.resize_with(tangent_length, log)?)?;
                            arc.construct_from_start_end_angle(
                                endpoint,
                                p1,
                                -ANGLE_45 * rotation,
                                0.0,
                            )?;
                            pl.append(p0, false)?;
                            if arc.get_p0() == arc.get_p1() {
                                pl.append(p1, false)?;
                            } else {
                                pl.append_arc_with(&arc, host)?;
                            }
                        } else {
                            // Mixed VECTOR2I + VECTOR2D adds in double, then clamps/truncates
                            // on assignment to VECTOR2I. Do not truncate the offset first.
                            let center = Vector2I::try_from(
                                Vector2D::new(f64::from(p0.x), f64::from(p0.y))
                                    + center_dir.resize(f64::from(radius))?,
                            )?;
                            let mut ca = ShapeArc::from_center_start_angle(
                                center,
                                p0,
                                -ANGLE_45 * rotation,
                                0,
                            )?;
                            let endpoint = ca.get_p1();
                            // Center construction may give an imprecise end: guarantee tangency.
                            if close_component(endpoint.y, p1.y)? {
                                ca.construct_from_start_end_angle(
                                    ca.get_p0(),
                                    Vector2::new(endpoint.x, p1.y),
                                    ANGLE_45 * rotation,
                                    0.0,
                                )?;
                            } else if close_component(endpoint.x, p1.x)? {
                                ca.construct_from_start_end_angle(
                                    ca.get_p0(),
                                    Vector2::new(p1.x, endpoint.y),
                                    ANGLE_45 * rotation,
                                    0.0,
                                )?;
                            }
                            if ca.get_p0() == ca.get_p1() {
                                pl.append(p0, false)?;
                            } else {
                                pl.append_arc_with(&ca, host)?;
                            }
                            pl.append(p1, false)?;
                        }
                    }
                }
            }
            m if m == CornerMode::Mitered90 as i32 => {
                pl.append(p0, false)?;
                pl.append(p0.try_add(mp0)?, false)?;
                pl.append(p1, false)?;
            }
            m if m == CornerMode::Rounded90 as i32 => {
                if w == h {
                    arc.construct_from_start_end_center(
                        p0,
                        p1,
                        p1.try_sub(mp0)?,
                        (sh == sw) != start_diagonal,
                        0.0,
                    )?;
                    pl.append_arc_with(&arc, host)?;
                    return Ok(pl); // No Simplify on this branch in the reference.
                }
                if start_diagonal {
                    if h > w {
                        let y = checked(p0.y.checked_add(checked(w.checked_mul(sh))?))?;
                        arc.construct_from_start_end_center(
                            p0,
                            Vector2::new(p1.x, y),
                            Vector2::new(p0.x, y),
                            sh != sw,
                            0.0,
                        )?;
                        pl.append_arc_with(&arc, host)?;
                        pl.append(p1, false)?;
                    } else {
                        let x = checked(p0.x.checked_add(checked(h.checked_mul(sw))?))?;
                        arc.construct_from_start_end_center(
                            p0,
                            Vector2::new(x, p1.y),
                            Vector2::new(x, p0.y),
                            sh == sw,
                            0.0,
                        )?;
                        pl.append_arc_with(&arc, host)?;
                        pl.append(p1, false)?;
                    }
                } else if w > h {
                    let x = checked(p1.x.checked_sub(checked(h.checked_mul(sw))?))?;
                    pl.append(p0, false)?;
                    arc.construct_from_start_end_center(
                        Vector2::new(x, p0.y),
                        p1,
                        Vector2::new(x, p1.y),
                        sh != sw,
                        0.0,
                    )?;
                    pl.append_arc_with(&arc, host)?;
                } else {
                    let y = checked(p1.y.checked_sub(checked(w.checked_mul(sh))?))?;
                    pl.append(p0, false)?;
                    arc.construct_from_start_end_center(
                        Vector2::new(p0.x, y),
                        p1,
                        Vector2::new(p1.x, y),
                        sh == sw,
                        0.0,
                    )?;
                    pl.append_arc_with(&arc, host)?;
                }
            }
            _ => return Err(ShapeError::Undefined), // Excluded by the enum conversion domain.
        }
        pl.simplify_with(0, log)?;
        Ok(pl)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undefined_direction_uses_the_omitted_default_start() -> ShapeResult<()> {
        let c = Direction45::default()
            .build_initial_trace_default(Vector2::new(0, 0), Vector2::new(20, 10))?;
        assert_eq!(
            c.cpoints(),
            &[
                Vector2::new(0, 0),
                Vector2::new(10, 0),
                Vector2::new(20, 10)
            ]
        );
        Ok(())
    }
    #[test]
    fn defined_direction_overrides_the_requested_start() -> ShapeResult<()> {
        let c = Direction45::new(Direction45::NE).build_initial_trace(
            Vector2::new(0, 0),
            Vector2::new(20, 10),
            false,
            CornerMode::Mitered45,
        )?;
        assert_eq!(
            c.cpoints(),
            &[
                Vector2::new(0, 0),
                Vector2::new(10, 10),
                Vector2::new(20, 10)
            ]
        );
        Ok(())
    }
    #[test]
    fn invalid_enum_modes_are_refused_before_shortcuts() {
        let d = Direction45::new(i32::MIN);
        for mode in [i32::MIN, -1, 4, 7, i32::MAX] {
            for end in [
                Vector2::new(0, 0),
                Vector2::new(10, 0),
                Vector2::new(20, 10),
            ] {
                assert_eq!(
                    d.build_initial_trace_raw(Vector2::new(0, 0), end, true, mode)
                        .err(),
                    Some(ShapeError::Undefined)
                );
            }
        }
    }
    #[test]
    fn minimum_difference_cannot_be_made_positive() {
        assert_eq!(
            Direction45::default()
                .build_initial_trace_default(Vector2::new(0, 0), Vector2::new(i32::MIN, 0))
                .err(),
            Some(ShapeError::Undefined)
        );
    }
}
