// SPDX-License-Identifier: GPL-3.0-or-later
//! C-locale std::stod on the already bounded, NUL-terminated TOKEN_TYPE text.
//! Decimal rounding uses Rust's parser; exact tiny checks and hexadecimal rounding
//! use the GPL-compatible num-bigint library. Invalid and ERANGE both reach the
//! same catch/diagnostic/zero continuation in the original reduction.
use num_bigint::BigUint;
use num_traits::{ToPrimitive, Zero};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConversionError;
fn signed(n: f64, negative: bool) -> f64 {
    f64::from_bits(n.to_bits() | if negative { 1 << 63 } else { 0 })
}
fn exponent(s: &[u8]) -> i64 {
    let negative = s.first() == Some(&b'-');
    let digits = s
        .strip_prefix(b"-")
        .or_else(|| s.strip_prefix(b"+"))
        .unwrap_or(s);
    let mut n = 0i64;
    for b in digits {
        n = (n * 10 + i64::from(b - b'0')).min(10000);
    }
    if negative {
        -n
    } else {
        n
    }
}
fn round_shift(n: &BigUint, shift: i64) -> (BigUint, bool) {
    if shift <= 0 {
        return (n << (-shift as usize), true);
    }
    if shift > n.bits() as i64 + 1 {
        return (BigUint::zero(), false);
    }
    let shift = shift as usize;
    let q = n >> shift;
    let remainder = n - (&q << shift);
    let halfway = BigUint::from(1u8) << (shift - 1);
    let odd = (&q & BigUint::from(1u8)) != BigUint::zero();
    let increment = remainder > halfway || (remainder == halfway && odd);
    (if increment { q + 1u8 } else { q }, remainder.is_zero())
}
fn binary_compare(a: &BigUint, ae: i64, b: u64, be: i64) -> core::cmp::Ordering {
    let e = ae.min(be);
    (a << ((ae - e) as usize)).cmp(&(BigUint::from(b) << ((be - e) as usize)))
}
// glibc 2.39 loses the initial 53-bit rounding bit when it shifts a tiny
// significand again. An otherwise exact subnormal plus only that bit therefore
// returns without ERANGE. Preserve the target behavior, including decimal inputs
// that encode this dyadic value exactly; newer glibc versions fixed this.
fn lost_half_word(bits: u64) -> Option<(u64, i64)> {
    if bits == 0 || bits >= 1 << 52 {
        return None;
    }
    let shift = 53 - (63 - bits.leading_zeros());
    Some(((bits << shift) + 1, -1074 - i64::from(shift)))
}
fn binary(n: BigUint, exp: i64) -> core::result::Result<f64, ConversionError> {
    if n.is_zero() {
        return Ok(0.0);
    }
    let mut top = n.bits() as i64 - 1 + exp;
    if !(-1075..=1023).contains(&top) {
        return Err(ConversionError);
    }
    if top >= -1022 {
        let (mut mantissa, _) = round_shift(&n, n.bits() as i64 - 53);
        if mantissa.bits() > 53 {
            mantissa >>= 1usize;
            top += 1;
        }
        if top > 1023 {
            return Err(ConversionError);
        }
        let m = mantissa.to_u64().ok_or(ConversionError)?;
        Ok(f64::from_bits(
            ((top + 1023) as u64) << 52 | (m & 0xfffffffffffff),
        ))
    } else {
        let (mantissa, exact) = round_shift(&n, -exp - 1074);
        let m = mantissa.to_u64().ok_or(ConversionError)?;
        if m == 0 {
            return Err(ConversionError);
        }
        let lost_half = lost_half_word(m)
            .is_some_and(|(word, power)| binary_compare(&n, exp, word, power).is_eq());
        if !exact
            && !lost_half
            && !(m == 1 << 52
                && binary_compare(&n, exp, (1 << 54) - 1, -1076) != core::cmp::Ordering::Less)
        {
            return Err(ConversionError);
        }
        Ok(f64::from_bits(m))
    }
}
fn hex_value(body: &[u8]) -> Option<core::result::Result<f64, ConversionError>> {
    if !body.get(..2).is_some_and(|s| s.eq_ignore_ascii_case(b"0x")) {
        return None;
    }
    let mut digits = Vec::new();
    let mut i = 2;
    while body.get(i).is_some_and(u8::is_ascii_hexdigit) {
        digits.push(body[i]);
        i += 1;
    }
    let mut fraction = 0i64;
    if body.get(i) == Some(&b'.') {
        i += 1;
        while body.get(i).is_some_and(u8::is_ascii_hexdigit) {
            digits.push(body[i]);
            i += 1;
            fraction += 1;
        }
    }
    if digits.is_empty() {
        return None;
    }
    let mut exp = 0;
    if matches!(body.get(i), Some(b'p' | b'P')) {
        let start = i + 1;
        i = start;
        if matches!(body.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let d = i;
        while body.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i > d {
            exp = exponent(body.get(start..i).unwrap_or_default());
        }
    }
    Some(
        BigUint::parse_bytes(&digits, 16)
            .ok_or(ConversionError)
            .and_then(|n| binary(n, exp - 4 * fraction)),
    )
}
pub fn stod(bytes: &[u8]) -> core::result::Result<f64, ConversionError> {
    // Callers pass GetTokenString: never more than 1,023 bytes.
    if bytes.len() > 1023 {
        return Err(ConversionError);
    }
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    let bytes = bytes.get(..end).unwrap_or_default();
    let begin = bytes
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 11 | 12))
        .unwrap_or(bytes.len());
    let raw = bytes.get(begin..).unwrap_or_default();
    let negative = raw.first() == Some(&b'-');
    let body = raw
        .strip_prefix(b"-")
        .or_else(|| raw.strip_prefix(b"+"))
        .unwrap_or(raw);
    if body
        .get(..3)
        .is_some_and(|s| s.eq_ignore_ascii_case(b"inf"))
    {
        return Ok(signed(f64::INFINITY, negative));
    }
    if body
        .get(..3)
        .is_some_and(|s| s.eq_ignore_ascii_case(b"nan"))
    {
        let mut payload = 0u64;
        if body.get(3) == Some(&b'(') {
            if let Some(close) = body
                .get(4..)
                .and_then(|s| s.iter().position(|b| *b == b')'))
            {
                let p = body.get(4..4 + close).unwrap_or_default();
                if !p.is_empty() && p.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_') {
                    let (p, base) = if p.get(..2).is_some_and(|s| s.eq_ignore_ascii_case(b"0x")) {
                        (p.get(2..).unwrap_or_default(), 16)
                    } else if p.first() == Some(&b'0') {
                        (p, 8)
                    } else {
                        (p, 10)
                    };
                    // glibc accepts the parenthesized identifier, but uses its
                    // payload only when strtoull consumes every byte. BigUint's
                    // parser permits underscores, so validate digits first.
                    let consumed = p
                        .iter()
                        .take_while(|b| match base {
                            16 => b.is_ascii_hexdigit(),
                            8 => matches!(b, b'0'..=b'7'),
                            _ => b.is_ascii_digit(),
                        })
                        .count();
                    if consumed != 0 {
                        let n =
                            BigUint::parse_bytes(p.get(..consumed).ok_or(ConversionError)?, base)
                                .ok_or(ConversionError)?
                                .to_u64()
                                .ok_or(ConversionError)?;
                        // Even an incompletely consumed overflowing prefix leaves
                        // ERANGE on glibc 2.39; std::stod throws in either case.
                        if consumed == p.len() {
                            payload = n;
                        }
                    }
                }
            }
        }
        return Ok(signed(
            f64::from_bits(0x7ff8000000000000 | (payload & 0xfffffffffffff)),
            negative,
        ));
    }
    if let Some(value) = hex_value(body) {
        return value.map(|v| signed(v, negative));
    }
    let mut i = 0;
    let mut digits = Vec::new();
    while body.get(i).is_some_and(u8::is_ascii_digit) {
        digits.push(body[i]);
        i += 1;
    }
    let mut fraction = 0i64;
    if body.get(i) == Some(&b'.') {
        i += 1;
        while body.get(i).is_some_and(u8::is_ascii_digit) {
            digits.push(body[i]);
            i += 1;
            fraction += 1;
        }
    }
    if digits.is_empty() {
        return Err(ConversionError);
    }
    let mut exp = 0;
    if matches!(body.get(i), Some(b'e' | b'E')) {
        let save = i;
        let start = i + 1;
        i = start;
        if matches!(body.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let d = i;
        while body.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i > d {
            exp = exponent(body.get(start..i).unwrap_or_default());
        } else {
            i = save;
        }
    }
    let prefix =
        core::str::from_utf8(body.get(..i).ok_or(ConversionError)?).map_err(|_| ConversionError)?;
    let n = prefix.parse::<f64>().map_err(|_| ConversionError)?;
    if !n.is_finite() {
        return Err(ConversionError);
    }
    let nonzero = digits.iter().any(|b| *b != b'0');
    if n == 0.0 {
        return if nonzero {
            Err(ConversionError)
        } else {
            Ok(signed(n, negative))
        };
    }
    if n <= f64::MIN_POSITIVE {
        let coefficient = BigUint::parse_bytes(&digits, 10).ok_or(ConversionError)?;
        let power = exp - fraction;
        if power.unsigned_abs() > 5000 {
            return Err(ConversionError);
        }
        let (a, b) = if power >= 0 {
            (
                coefficient * BigUint::from(10u8).pow(power as u32),
                BigUint::from(1u8),
            )
        } else {
            (coefficient, BigUint::from(10u8).pow((-power) as u32))
        };
        if n < f64::MIN_POSITIVE {
            let lost_half = lost_half_word(n.to_bits()).is_some_and(|(word, power)| {
                // The decimal reader truncates beyond its 2^-1076 precision
                // budget and sets more_bits. A half bit below that budget is
                // therefore retained as inexact rather than lost by the shift.
                power >= -1076 && (&a << (-power as usize)) == BigUint::from(word) * &b
            });
            if (&a << 1074usize) != BigUint::from(n.to_bits()) * &b && !lost_half {
                return Err(ConversionError);
            }
        } else if (&a << 1076usize) < BigUint::from((1u64 << 54) - 1) * &b {
            return Err(ConversionError);
        }
    }
    Ok(signed(n, negative))
}

#[cfg(test)]
mod tests {
    use super::{stod, ConversionError};

    fn bits(text: &[u8]) -> core::result::Result<u64, ConversionError> {
        stod(text).map(f64::to_bits)
    }

    #[test]
    fn bounded_c_string_prefix_and_incomplete_exponent() {
        for (text, expected) in [
            (&b" \t\r\n\x0b\x0c-12.5suffix"[..], (-12.5_f64).to_bits()),
            (&b"1e+"[..], 1_f64.to_bits()),
            (&b"0x1.8p+1junk"[..], 3_f64.to_bits()),
            (&b"0x1p-"[..], 1_f64.to_bits()),
            (&b"0x.8"[..], 0.5_f64.to_bits()),
            (&b"0x."[..], 0_f64.to_bits()),
            (&b"-0\0e10000"[..], (-0_f64).to_bits()),
            (&b"infjunk"[..], f64::INFINITY.to_bits()),
        ] {
            assert_eq!(bits(text), Ok(expected), "{text:?}");
        }
        for text in [
            &b""[..],
            &b" \t"[..],
            &b"."[..],
            &b"\xff1"[..],
            &b"1e500"[..],
        ] {
            assert_eq!(bits(text), Err(ConversionError), "{text:?}");
        }
        assert_eq!(bits(&[b'0'; 1023]), Ok(0));
        assert_eq!(bits(&[b'0'; 1024]), Err(ConversionError));
    }

    #[test]
    fn nan_payload_requires_complete_c_integer_parse() {
        for (text, expected) in [
            (&b"nan(123)"[..], 0x7ff8_0000_0000_007b),
            (&b"nan(077)"[..], 0x7ff8_0000_0000_003f),
            (&b"nan(0x123)"[..], 0x7ff8_0000_0000_0123),
            (&b"nan(1_2)"[..], 0x7ff8_0000_0000_0000),
            (&b"nan(09)"[..], 0x7ff8_0000_0000_0000),
            (&b"nan(123abc)"[..], 0x7ff8_0000_0000_0000),
            (&b"nan(18446744073709551615)"[..], 0x7fff_ffff_ffff_ffff),
        ] {
            assert_eq!(bits(text), Ok(expected), "{text:?}");
        }
    }

    #[test]
    fn target_nan_overflow_retains_erange_even_with_unconsumed_payload_suffix() {
        for text in [
            b"nan(18446744073709551616)".as_slice(),
            b"-nan(0xfffffffffffffffff)",
            b"nan(18446744073709551616x)",
            b"nan(02000000000000000000000_)",
        ] {
            assert_eq!(bits(text), Err(ConversionError), "{text:?}");
        }
        // A character outside the payload grammar prevents integer conversion.
        assert_eq!(bits(b"nan(18446744073709551616-)"), Ok(0x7ff8000000000000));
    }

    #[test]
    fn target_tiny_rounding_discards_only_the_initial_half_bit() {
        for (text, expected) in [
            (b"0x1.00000000000008p-1074".as_slice(), 1),
            (b"-0x1.00000000000008p-1073", 0x8000000000000002),
            (b"-0x1.00000000000008p-1023", 0x8008000000000000),
        ] {
            assert_eq!(bits(text), Ok(expected), "{text:?}");
        }
        for text in [
            b"0x1.00000000000008001p-1074".as_slice(),
            b"0x1.0000000000001p-1074",
            b"0x1.00000000000007ffp-1074",
        ] {
            assert_eq!(bits(text), Err(ConversionError), "{text:?}");
        }
        // The same value in exact decimal notation must take the same source path.
        let coefficient = ((num_bigint::BigUint::from(1u64) << 53usize) + 1u8)
            * num_bigint::BigUint::from(5u8).pow(1076);
        let decimal = format!("{coefficient}e-1076");
        assert_eq!(bits(decimal.as_bytes()), Ok(0x0008000000000000));
        let below_budget = ((num_bigint::BigUint::from(1u8) << 53usize) + 1u8)
            * num_bigint::BigUint::from(5u8).pow(1127);
        assert_eq!(
            bits(format!("{below_budget}e-1127").as_bytes()),
            Err(ConversionError)
        );
    }

    #[test]
    fn exact_and_inexact_tiny_values_follow_erange() {
        for (text, expected) in [
            (&b"0x1p-1074"[..], 1),
            (&b"0x1p-1022"[..], 0x0010_0000_0000_0000),
            (&b"0x0.fffffffffffffp-1022"[..], 0x000f_ffff_ffff_ffff),
            (&b"0x0.fffffffffffffcp-1022"[..], 0x0010_0000_0000_0000),
            (&b"2.2250738585072013e-308"[..], 0x0010_0000_0000_0000),
        ] {
            assert_eq!(bits(text), Ok(expected), "{text:?}");
        }
        for text in [
            &b"-1e-500"[..],
            &b"4.9406564584124654e-324"[..],
            &b"2.2250738585072012e-308"[..],
            &b"0x1.8p-1074"[..],
            &b"0x0.fffffffffffff8p-1022"[..],
        ] {
            assert_eq!(bits(text), Err(ConversionError), "{text:?}");
        }
        // Decimal spellings of exact subnormals are accepted even though the
        // shorter, correctly rounded spelling usually signals ERANGE.
        let coefficient = num_bigint::BigUint::from(5u8).pow(1074);
        let exact = format!("{coefficient}e-1074");
        assert_eq!(bits(exact.as_bytes()), Ok(1));
        let inexact = format!("{}e-1074", coefficient + 1u8);
        assert_eq!(bits(inexact.as_bytes()), Err(ConversionError));
    }

    #[test]
    fn saturated_exponents_remain_correct_with_bounded_significands() {
        for text in [
            &b"0e999999999999999999999999999999999"[..],
            &b"0x0p-99999999999999999999999999999999"[..],
        ] {
            assert_eq!(bits(text), Ok(0), "{text:?}");
        }
        for text in [
            &b"1e99999999999999999999999999999999"[..],
            &b"1e-99999999999999999999999999999999"[..],
            &b"0x1p9999999999999999999999999999999"[..],
            &b"0x1p-999999999999999999999999999999"[..],
        ] {
            assert_eq!(bits(text), Err(ConversionError), "{text:?}");
        }
    }
}
