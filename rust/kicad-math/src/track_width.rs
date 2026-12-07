// SPDX-License-Identifier: GPL-3.0-or-later
//! Brooks & Adam IPC-2152 fits from `common/track_width_calculations.cpp`.
//! Inputs/outputs are binary64 mils, amperes and degrees C. errno, exception
//! flags and non-default rounding modes belong to the host.
use crate::reference_libm::pow;
pub const UNIT: &str = "common.application.pure.p035";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefficients {
    pub k: f64,
    pub a: f64,
    pub b: f64,
    pub c: f64,
}
const EXTERNAL: Coefficients = Coefficients {
    k: 215.3,
    a: 2.0,
    b: -1.15,
    c: -1.0,
};
const HALF_OZ: Coefficients = Coefficients {
    k: 120.0,
    a: 2.0,
    b: -1.10,
    c: -1.52,
};
const ONE_OZ: Coefficients = Coefficients {
    k: 200.0,
    a: 1.9,
    b: -1.10,
    c: -1.52,
};
const TWO_OZ: Coefficients = Coefficients {
    k: 300.0,
    a: 2.0,
    b: -1.15,
    c: -1.52,
};
const THREE_OZ: Coefficients = Coefficients {
    k: 262.5,
    a: 1.9,
    b: -1.15,
    c: -1.52,
};

/// Internal thresholds are strict: exact midpoints enter the following fit.
/// NaN thickness reaches the last internal fit. External uses a single fit.
pub fn coefficients(internal: bool, thickness_mils: f64) -> Coefficients {
    if !internal {
        EXTERNAL
    } else if thickness_mils < (0.689 + 1.378) / 2.0 {
        HALF_OZ
    } else if thickness_mils < (1.378 + 2.756) / 2.0 {
        ONE_OZ
    } else if thickness_mils < (2.756 + 4.134) / 2.0 {
        TWO_OZ
    } else {
        THREE_OZ
    }
}

fn div(numerator: f64, denominator: f64) -> f64 {
    if numerator.is_nan() {
        return f64::from_bits(numerator.to_bits() | 0x0008_0000_0000_0000);
    }
    if denominator.is_nan() {
        return f64::from_bits(denominator.to_bits() | 0x0008_0000_0000_0000);
    }
    let result = numerator / denominator;
    if result.is_nan() {
        f64::from_bits(0xfff8_0000_0000_0000)
    } else {
        result
    }
}

/// Maximum current for width/thickness in mils and temperature rise in degrees C.
pub fn current_from_width(
    width_mils: f64,
    thickness_mils: f64,
    delta_t_c: f64,
    internal: bool,
) -> f64 {
    let k = coefficients(internal, thickness_mils);
    // Retain both multiplications and the division in pinned expression order.
    let denom = crate::fp::mul(
        crate::fp::mul(k.k, pow(width_mils, k.b)),
        pow(thickness_mils, k.c),
    );
    pow(div(delta_t_c, denom), div(1.0, k.a))
}

/// Required width in mils for current in amperes and temperature rise in degrees C.
pub fn width_from_current(
    current_a: f64,
    thickness_mils: f64,
    delta_t_c: f64,
    internal: bool,
) -> f64 {
    let k = coefficients(internal, thickness_mils);
    let denom = crate::fp::mul(
        crate::fp::mul(k.k, pow(current_a, k.a)),
        pow(thickness_mils, k.c),
    );
    pow(div(delta_t_c, denom), div(1.0, k.b))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_midpoints_and_nan_keep_source_selection() {
        for (mid, before, at) in [
            ((0.689_f64 + 1.378) / 2.0, HALF_OZ, ONE_OZ),
            ((1.378 + 2.756) / 2.0, ONE_OZ, TWO_OZ),
            ((2.756 + 4.134) / 2.0, TWO_OZ, THREE_OZ),
        ] {
            assert_eq!(
                coefficients(true, f64::from_bits(mid.to_bits() - 1)),
                before
            );
            assert_eq!(coefficients(true, mid), at);
            assert_eq!(coefficients(false, mid), EXTERNAL);
        }
        assert_eq!(coefficients(true, f64::NAN), THREE_OZ);
        assert_eq!(coefficients(true, f64::NEG_INFINITY), HALF_OZ);
    }
}
