// SPDX-License-Identifier: GPL-3.0-or-later
//! Minimal `UIDouble2Str` co-port, owned by common.application.ui.p035.
use alloc::string::String;
use alloc::vec::Vec;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintFormat {
    Fixed16,
    General10,
}
pub trait NumericFormatHost {
    type Error;
    /// snprintf into the actual 50-byte buffer; bytes before its terminator and
    /// the successful return length. Its two fixed formats cannot exceed 49
    /// bytes for doubles in the initial C locale.
    fn snprintf50(&mut self, format: PrintFormat, value: f64) -> Result<Vec<u8>, Self::Error>;
}
/// Preserve the original format branch and trimming order. Locale services stay
/// with the C-library host; both period and comma are accepted at the final trim.
pub fn ui_double_to_string<H: NumericFormatHost + ?Sized>(
    value: f64,
    host: &mut H,
) -> Result<Vec<u8>, H::Error> {
    if value != 0.0 && value.abs() <= 0.0001 {
        let mut out = host.snprintf50(PrintFormat::Fixed16, value)?;
        while out.len() > 1 && out.last() == Some(&b'0') {
            out.pop();
        }
        if out.last().is_some_and(|c| *c == b'.' || *c == b',') {
            out.pop();
        }
        Ok(out)
    } else {
        host.snprintf50(PrintFormat::General10, value)
    }
}
/// RNE initial-C-locale diagnostic snprintf host. Both branches use exact decimal
/// formatting of the binary value; `%g` chooses its style after rounding.
pub fn c_locale_snprintf50(format: PrintFormat, value: f64) -> String {
    if value.is_nan() {
        return String::from(if value.is_sign_negative() {
            "-nan"
        } else {
            "nan"
        });
    }
    if value.is_infinite() {
        return String::from(if value.is_sign_negative() {
            "-inf"
        } else {
            "inf"
        });
    }
    if format == PrintFormat::Fixed16 {
        return alloc::format!("{value:.16}");
    }
    if value == 0.0 {
        return String::from(if value.is_sign_negative() { "-0" } else { "0" });
    }
    let scientific = alloc::format!("{value:.9e}");
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return scientific;
    };
    let Ok(exponent) = exponent.parse::<i32>() else {
        return scientific;
    };
    let trim = |s: &str| -> String { String::from(s.trim_end_matches('0').trim_end_matches('.')) };
    if !(-4..10).contains(&exponent) {
        alloc::format!(
            "{}e{}{:02}",
            trim(mantissa),
            if exponent < 0 { '-' } else { '+' },
            exponent.unsigned_abs()
        )
    } else {
        let precision = usize::try_from(9 - exponent).unwrap_or(0);
        let fixed = alloc::format!("{value:.precision$}");
        if fixed.contains('.') {
            trim(&fixed)
        } else {
            fixed
        }
    }
}
