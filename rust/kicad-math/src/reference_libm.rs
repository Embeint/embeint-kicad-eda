// SPDX-License-Identifier: GPL-3.0-or-later

//! Public facade over the private `glibc_trig` and `glibc_libm` backends, for ports in other
//! crates whose pinned C++ calls `std::sin`, `std::cos`, `std::acos`, `std::atan2`,
//! `std::pow`, `std::tan`, `std::hypot` or `std::fma` on a `double` (or a `sincos` GCC forms
//! from a `std::sin` and `std::cos`) (first user: the Clipper2 `ClipperOffset` port in
//! `kicad-clipper2`; `pow` is `std::pow(10, precision)` in the Clipper2 `clipper.h` and
//! `clipper.minkowski.h` wrappers; `fma` is the explicit `std::fma` of trigo.cpp's three-point
//! `CalcArcCenter`, which GCC calls in libm on the baseline x86-64 target).
//!
//! Value contract: each function returns exactly the bits of the pinned reference C library,
//! glibc 2.39's baseline SSE2 variant (`__sin_sse2`, `__cos_sse2`, `__ieee754_acos`,
//! `__ieee754_atan2`, `pow@@GLIBC_2.29` over `__ieee754_pow_sse2`, `__tan_sse2`,
//! `hypot@@GLIBC_2.35`, `__sincos_sse2`, `fma@@GLIBC_2.2.5` over `__fma_sse2`), natively and
//! in WebAssembly, without the host libm. It assumes the default round-to-nearest mode with
//! gradual underflow, like the backends. errno, floating point exception flags and other
//! rounding modes are not modelled.
//!
//! Each function only forwards to the accepted private body: no degree conversion, argument
//! reordering or special-casing is added here, so signed zeros, infinities and NaN payloads
//! behave as the backends define them. `atan2` keeps the C argument order `(y, x)`.

/// `std::sin(double)`: glibc 2.39 `__sin_sse2`.
pub fn sin(x: f64) -> f64 {
    crate::glibc_trig::sin(x)
}

/// `std::cos(double)`: glibc 2.39 `__cos_sse2`.
pub fn cos(x: f64) -> f64 {
    crate::glibc_trig::cos(x)
}

/// `std::sin(x)` and `std::cos(x)` of one argument, which GCC merges into one call of glibc
/// 2.39's `sincos` (`__sincos_sse2`): `(sin, cos)`. glibc's `sincos` is its own body, not two
/// calls of `sin` and `cos`.
pub fn sincos(x: f64) -> (f64, f64) {
    crate::glibc_trig::sincos(x)
}

/// `std::hypot(double, double)`: glibc 2.39 `__hypot` (`hypot@@GLIBC_2.35`).
pub fn hypot(x: f64, y: f64) -> f64 {
    crate::hypot::hypot(x, y)
}

/// `std::acos(double)`: glibc 2.39 `__ieee754_acos`.
pub fn acos(x: f64) -> f64 {
    crate::glibc_libm::acos(x)
}

/// `std::asin(double)`: glibc 2.39 `__ieee754_asin`, already used by EDA_ANGLE.
pub fn asin(x: f64) -> f64 {
    crate::glibc_libm::asin(x)
}

/// `std::atan2(double y, double x)`: glibc 2.39 `__ieee754_atan2`, in the C argument order.
pub fn atan2(y: f64, x: f64) -> f64 {
    crate::glibc_libm::atan2(y, x)
}

/// `std::pow(double x, double y)`: glibc 2.39 `pow@@GLIBC_2.29` (`__ieee754_pow_sse2`), the
/// body `EDA_ANGLE::Round` already uses. `std::pow(int, int)` promotes both to `double`.
pub fn pow(x: f64, y: f64) -> f64 {
    crate::glibc_libm::pow(x, y)
}

/// `std::tan(double)`: glibc 2.39 `__tan_sse2`, the body `EDA_ANGLE::Tan` already uses.
pub fn tan(x: f64) -> f64 {
    crate::glibc_libm::tan(x)
}

/// `std::fma(double x, double y, double z)`: glibc 2.39 `fma@@GLIBC_2.2.5` (`__fma_sse2`), in
/// the argument order of the compiled call. GCC treats the two factors as commutative and may
/// pass them swapped; which one a caller passes first decides which NaN survives.
pub fn fma(x: f64, y: f64, z: f64) -> f64 {
    crate::glibc_libm::fma(x, y, z)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The facade returns the private backends' bits unchanged, signed zeros and NaN
    /// payloads included.
    #[test]
    fn facade_forwards_exact_bits() {
        let samples = [
            0.0,
            -0.0,
            1e-300,
            0.5,
            -0.75,
            1.0,
            core::f64::consts::PI,
            -2.5e7,
            f64::INFINITY,
            f64::from_bits(0x7ff8_0000_0000_1234),
        ];
        for &x in &samples {
            assert_eq!(sin(x).to_bits(), crate::glibc_trig::sin(x).to_bits());
            assert_eq!(cos(x).to_bits(), crate::glibc_trig::cos(x).to_bits());
            assert_eq!(acos(x).to_bits(), crate::glibc_libm::acos(x).to_bits());
            assert_eq!(tan(x).to_bits(), crate::glibc_libm::tan(x).to_bits());
            let (s, c) = sincos(x);
            let (rs, rc) = crate::glibc_trig::sincos(x);
            assert_eq!((s.to_bits(), c.to_bits()), (rs.to_bits(), rc.to_bits()));
            for &y in &samples {
                assert_eq!(
                    atan2(y, x).to_bits(),
                    crate::glibc_libm::atan2(y, x).to_bits()
                );
                assert_eq!(pow(x, y).to_bits(), crate::glibc_libm::pow(x, y).to_bits());
                assert_eq!(hypot(x, y).to_bits(), crate::hypot::hypot(x, y).to_bits());
                for &z in &samples {
                    assert_eq!(
                        fma(x, y, z).to_bits(),
                        crate::glibc_libm::fma(x, y, z).to_bits()
                    );
                }
            }
        }
    }
}
