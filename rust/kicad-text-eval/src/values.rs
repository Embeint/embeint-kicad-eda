// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{CalcResult, Value};

pub fn to_double(value: &Value) -> CalcResult<f64> {
    let Value::String(bytes) = value else {
        return match value {
            Value::Number(n) => Ok(*n),
            _ => Err(Vec::new()),
        };
    };
    let error = || {
        let mut e = b"Cannot convert '".to_vec();
        e.extend(bytes);
        e.extend_from_slice(b"' to number");
        e
    };
    let Ok(s) = core::str::from_utf8(bytes) else {
        return Err(error());
    };
    let raw = s.strip_prefix('-').unwrap_or(s);
    if raw.eq_ignore_ascii_case("inf") || raw.eq_ignore_ascii_case("infinity") {
        return Ok(if s.starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        });
    }
    let lower = raw.to_ascii_lowercase();
    if lower == "nan"
        || (lower.starts_with("nan(")
            && lower.ends_with(')')
            && lower
                .get(4..lower.len() - 1)
                .is_some_and(|p| p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')))
    {
        return Ok(f64::from_bits(if s.starts_with('-') {
            0xfff8000000000000
        } else {
            0x7ff8000000000000
        }));
    }
    // fast_float::from_chars admits no leading whitespace/plus, and must consume the entire string.
    let b = raw.as_bytes();
    let mut i = 0;
    let mut digits = 0;
    let mut nonzero = false;
    while b.get(i).is_some_and(u8::is_ascii_digit) {
        nonzero |= b.get(i) != Some(&b'0');
        digits += 1;
        i += 1;
    }
    if b.get(i) == Some(&b'.') {
        i += 1;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            nonzero |= b.get(i) != Some(&b'0');
            digits += 1;
            i += 1;
        }
    }
    if digits == 0 {
        return Err(error());
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let start = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == start {
            return Err(error());
        }
    }
    if i != b.len() {
        return Err(error());
    }
    match s.parse::<f64>() {
        Ok(n) if n.is_finite() && (n != 0.0 || !nonzero) => Ok(n),
        _ => Err(error()),
    }
}

pub fn to_string(value: &Value) -> Vec<u8> {
    let n = match value {
        Value::String(s) => return s.clone(),
        Value::Number(n) => *n,
    };
    if n.is_nan() {
        return if n.is_sign_negative() {
            b"-nan".to_vec()
        } else {
            b"nan".to_vec()
        };
    }
    if n.is_infinite() {
        return if n.is_sign_negative() {
            b"-inf".to_vec()
        } else {
            b"inf".to_vec()
        };
    }
    let rounded = n.round();
    if (n - rounded).abs() < 1e-10 && rounded.abs() < 1e15 {
        return format!("{rounded:.0}").into_bytes();
    }
    // Reuse the already locked nearest-shortest converter. Rust Display selects a
    // different last digit on decimal ties; fmt requires the even digit instead.
    let mut buffer = zmij::Buffer::new();
    let shortest = buffer.format_finite(n.abs());
    let (mantissa, adjustment) = match shortest.split_once('e') {
        Some((m, e)) => (m, e.parse::<i32>().unwrap_or(0)),
        None => (shortest, 0),
    };
    let dot = mantissa.find('.').unwrap_or(mantissa.len());
    let first = mantissa
        .bytes()
        .position(|b| b != b'0' && b != b'.')
        .unwrap_or(0);
    let exponent = adjustment
        + if first < dot {
            dot as i32 - first as i32 - 1
        } else {
            dot as i32 - first as i32
        };
    let raw: String = mantissa.chars().filter(|c| *c != '.').collect();
    let digits = raw.trim_start_matches('0').trim_end_matches('0');
    let mut out = String::new();
    if n.is_sign_negative() {
        out.push('-');
    }
    if (-4..16).contains(&exponent) {
        let position = exponent + 1;
        if position <= 0 {
            out.push_str("0.");
            for _ in position..0 {
                out.push('0');
            }
            out.push_str(digits);
        } else if position as usize >= digits.len() {
            out.push_str(digits);
            for _ in digits.len()..position as usize {
                out.push('0');
            }
        } else {
            let (head, tail) = digits.split_at(position as usize);
            out.push_str(head);
            out.push('.');
            out.push_str(tail);
        }
    } else {
        if let Some(c) = digits.chars().next() {
            out.push(c);
        }
        if let Some(tail) = digits.get(1..).filter(|s| !s.is_empty()) {
            out.push('.');
            out.push_str(tail);
        }
        out.push('e');
        out.push(if exponent < 0 { '-' } else { '+' });
        out.push_str(&format!("{:02}", exponent.unsigned_abs()));
    }
    out.into_bytes()
}

pub fn to_char(value: &Value) -> u8 {
    to_string(value).first().copied().unwrap_or(b' ')
}
pub fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Number(n) => *n != 0.0,
        Value::String(s) => !s.is_empty(),
    }
}
pub(crate) fn arithmetic_result(a: f64, b: f64, n: f64) -> f64 {
    if a.is_nan() {
        f64::from_bits(a.to_bits() | 0x8000000000000)
    } else if b.is_nan() {
        f64::from_bits(b.to_bits() | 0x8000000000000)
    } else if n.is_nan() {
        f64::from_bits(0xfff8000000000000)
    } else {
        n
    }
}
// GCC 13.3 emits x87 FPREM for std::fmod and retains its result even when
// calling libm for errno. FLD quiets signaling NaNs; dual NaNs select the larger
// significand, with positive sign on ties. This differs from SSE2 arithmetic.
fn remainder(a: f64, b: f64) -> f64 {
    if a.is_nan() && b.is_nan() {
        let x = a.to_bits() | 0x8000000000000;
        let y = b.to_bits() | 0x8000000000000;
        let mask = 0x7fffffffffffffff;
        let selected = match (x & mask).cmp(&(y & mask)) {
            core::cmp::Ordering::Greater => x,
            core::cmp::Ordering::Less => y,
            core::cmp::Ordering::Equal => x.min(y),
        };
        f64::from_bits(selected)
    } else {
        arithmetic_result(a, b, a % b)
    }
}
pub fn arithmetic(left: &Value, right: &Value, op: u8) -> CalcResult<Value> {
    // Both conversions precede the left-error check in the source.
    let l = to_double(left);
    let r = to_double(right);
    let a = l?;
    let b = r?;
    let n = match op {
        b'+' => arithmetic_result(a, b, a + b),
        b'-' => arithmetic_result(a, b, a - b),
        b'*' => arithmetic_result(a, b, a * b),
        b'/' | b'%' if b == 0.0 => {
            return Err(if op == b'/' {
                b"Division by zero".to_vec()
            } else {
                b"Modulo by zero".to_vec()
            })
        }
        b'/' => arithmetic_result(a, b, a / b),
        b'%' => remainder(a, b),
        b'^' => kicad_math::reference_libm::pow(a, b),
        b'<' => f64::from(a < b),
        b'>' => f64::from(a > b),
        1 => f64::from(a <= b),
        2 => f64::from(a >= b),
        3 => f64::from(a == b),
        4 => f64::from(a != b),
        _ => return Err(b"Unknown operator".to_vec()),
    };
    Ok(Value::Number(n))
}
pub fn concat_strings(left: &Value, right: &Value) -> Value {
    let mut out = to_string(left);
    out.extend(to_string(right));
    Value::String(out)
}
