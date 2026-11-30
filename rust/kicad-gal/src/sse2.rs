// SPDX-License-Identifier: GPL-3.0-or-later
//! Private scalar interface: the x86-64 SSE2 two-operand `addsd/subsd/mulsd/divsd` results, with
//! operands in instruction order (`dst = dst OP src`; the packed `addpd/subpd/mulpd/divpd` forms
//! apply the same rule in each lane), and the sign-clearing `andpd` of `std::abs`.
//!
//! The rules and code are those of the accepted crate-private `kicad_math::sse2` and
//! `kicad_hash::sse2` modules; like them, they stay private here, so the operand order belongs to
//! this unit's bound sites (`crate::color4d`) and no compiler-specific arithmetic becomes a public
//! API.
//!
//! Intel SDM vol. 1, table 4-7 ("Rules for handling NaNs", SSE/SSE2 column):
//!
//! 1. `dst` is a NaN: the result is `dst`, quieted (the quiet bit is set; sign and payload are
//!    kept), whatever `src` is;
//! 2. otherwise `src` is a NaN: the result is `src`, quieted;
//! 3. otherwise an invalid operation (`inf - inf`, `0 * inf`) gives the default NaN
//!    `0xfff8_0000_0000_0000`;
//! 4. otherwise the IEEE 754 result (round to nearest even; the reference never changes MXCSR).
//!
//! Rules 1-3 are applied explicitly, never inherited from the host, so native debug, native
//! release and wasm give the same bits. Rule 4 uses the host operation, which IEEE 754 fixes.
//! For `+` and `*` the instruction order is a compiler choice that no non-NaN result shows, so
//! each call site passes the order of the bound reference build. For `-` the encoding forces
//! `dst` to be the left operand.

/// The quiet bit (most significant fraction bit) of a binary64 NaN.
const QUIET_BIT: u64 = 0x0008_0000_0000_0000;

/// The x86 SSE default NaN ("real indefinite") produced by an invalid operation.
pub(crate) const DEFAULT_NAN_BITS: u64 = 0xfff8_0000_0000_0000;

/// `x` with the quiet bit set. Only bit operations: the sign and payload are preserved.
#[inline]
fn quiet(x: f64) -> f64 {
    f64::from_bits(x.to_bits() | QUIET_BIT)
}

/// Applies rules 1-3 to an instruction's operands and its host-computed value.
#[inline]
fn select(dst: f64, src: f64, value: f64) -> f64 {
    if dst.is_nan() {
        quiet(dst)
    } else if src.is_nan() {
        quiet(src)
    } else if value.is_nan() {
        f64::from_bits(DEFAULT_NAN_BITS)
    } else {
        value
    }
}

/// `mulsd src, dst`: `dst * src`.
#[inline]
pub(crate) fn mul(dst: f64, src: f64) -> f64 {
    select(dst, src, dst * src)
}

/// `addsd src, dst`: `dst + src`.
#[inline]
pub(crate) fn add(dst: f64, src: f64) -> f64 {
    select(dst, src, dst + src)
}

/// `subsd src, dst`: `dst - src` (the left operand is always `dst`).
#[inline]
pub(crate) fn sub(dst: f64, src: f64) -> f64 {
    select(dst, src, dst - src)
}

/// `divsd src, dst`: `dst / src` (the left operand is always `dst`; `0 / 0` and `inf / inf` are
/// invalid operations).
#[inline]
pub(crate) fn div(dst: f64, src: f64) -> f64 {
    select(dst, src, dst / src)
}

/// `andpd` with the sign-clearing mask (`std::abs( double )`): clears the sign bit only, so a
/// NaN keeps its payload and its signalling bit.
#[inline]
pub(crate) fn abs(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & !(1 << 63))
}

/// `x` with the quiet bit set (what loading a signalling NaN into an x87 register does).
#[inline]
pub(crate) fn quieted(x: f64) -> f64 {
    quiet(x)
}

#[cfg(test)]
mod tests {
    use super::{abs, add, div, mul, sub, DEFAULT_NAN_BITS};

    #[test]
    fn invalid_operations_give_the_sse2_default_nan() {
        let (inf, zero) = (f64::INFINITY, 0.0_f64);
        for got in [
            sub(inf, inf),
            add(inf, -inf),
            mul(zero, inf),
            mul(-inf, -zero),
            div(zero, -zero),
            div(inf, -inf),
        ] {
            assert_eq!(got.to_bits(), DEFAULT_NAN_BITS);
        }
    }

    #[test]
    fn destination_nan_wins_then_source_nan_quieted() {
        let snan = f64::from_bits(0x7ff0_0000_0000_0005);
        let qnan = f64::from_bits(0xfff8_0000_0000_0009);
        assert_eq!(mul(snan, qnan).to_bits(), 0x7ff8_0000_0000_0005);
        assert_eq!(mul(qnan, snan).to_bits(), 0xfff8_0000_0000_0009);
        assert_eq!(add(1.0, snan).to_bits(), 0x7ff8_0000_0000_0005);
        assert_eq!(sub(snan, 0.0).to_bits(), 0x7ff8_0000_0000_0005);
        assert_eq!(sub(1.0, qnan).to_bits(), 0xfff8_0000_0000_0009);
        assert_eq!(div(snan, qnan).to_bits(), 0x7ff8_0000_0000_0005);
        assert_eq!(div(1.0, snan).to_bits(), 0x7ff8_0000_0000_0005);
        assert_eq!(abs(qnan).to_bits(), 0x7ff8_0000_0000_0009);
        assert_eq!(abs(snan).to_bits(), snan.to_bits());
    }

    #[test]
    fn ordinary_results_are_ieee() {
        assert_eq!(add(-0.0, -0.0).to_bits(), (-0.0_f64).to_bits());
        assert_eq!(sub(1.0, 1.0).to_bits(), 0);
        assert_eq!(mul(0.5, 0.25), 0.125);
        assert_eq!(add(f64::INFINITY, 1.0), f64::INFINITY);
    }
}
