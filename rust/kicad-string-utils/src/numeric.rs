// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{
    ascii,
    escaping::unescape_string,
    host::{Format, Host},
    text::trim,
    wide, Error, Result, WxString,
};
use alloc::vec::Vec;

fn multiply(value: f64, factor: f64) -> f64 {
    if value.is_nan() {
        f64::from_bits(value.to_bits() | 0x0008_0000_0000_0000)
    } else {
        value * factor
    }
}
fn same_ascii(text: &[i32], literal: &[i32], host: &mut dyn Host) -> Result<bool> {
    Ok(host.cmp_no_case(&wide(text)?, &wide(literal)?)? == 0)
}
pub fn apply_modifier(value: &mut f64, text: &WxString, host: &mut dyn Host) -> Result<bool> {
    let src = text.units();
    if src.is_empty() {
        return Ok(false);
    }
    // wxString::Strip() defaults to trailing, unlike Strip(both).
    let stripped = trim(src, true, false, host)?;
    if stripped == ascii("m") {
        return Ok(true);
    } else if stripped == ascii("mils") {
        *value = multiply(*value, 0.0000254);
        return Ok(true);
    } else if stripped == ascii("in") {
        *value = multiply(*value, 0.0254);
        return Ok(true);
    }
    let modifiers = [
        97, 102, 112, 110, 117, 0xb5, 0x3bc, 109, 76, 82, 70, 107, 75, 77, 71, 84, 80, 69,
    ];
    let (modifier, start) = if modifiers.contains(&src[0]) {
        (src[0], 1)
    } else {
        (32, 0)
    };
    let units = trim(
        src.get(start..)
            .ok_or(Error::Undefined("modifier bounds"))?,
        true,
        false,
        host,
    )?;
    if !units.is_empty() {
        let mut accepted = false;
        for name in [
            ascii("F"),
            ascii("hz"),
            alloc::vec![0x3a9],
            ascii("W"),
            ascii("V"),
            ascii("A"),
            ascii("H"),
            ascii("s"),
            ascii("m"),
        ] {
            if same_ascii(&units, &name, host)? {
                accepted = true;
                break;
            }
        }
        if !accepted {
            return Ok(false);
        }
    }
    // The original has independent ifs before the final else-if chain.
    let factor = match modifier {
        97 => 1e-18,
        102 => 1e-15,
        112 => 1e-12,
        110 => 1e-9,
        117 | 0xb5 | 0x3bc => 1e-6,
        109 | 76 => 1e-3,
        99 => 1e2,
        107 | 75 => 1e3,
        77 => 1e6,
        71 => 1e9,
        84 => 1e12,
        80 => 1e15,
        69 => 1e18,
        _ => 1.0,
    };
    if !matches!(modifier, 32 | 82 | 70) {
        *value = multiply(*value, factor);
    }
    Ok(true)
}
/// On a false return only the initial removal of spaces has happened. Delay
/// separator replacements until after the entire right-to-left validation.
pub fn convert_separators(value: &mut WxString, host: &mut dyn Host) -> Result<bool> {
    let mut text = value
        .units()
        .iter()
        .copied()
        .filter(|&c| c != 32)
        .collect::<Vec<_>>();
    *value = wide(&text)?;
    let (mut ambiguous, mut thousands, mut decimal) = (63, 63, 63);
    let (mut thousands_found, mut decimal_found) = (false, false);
    let mut digits = 0;
    for i in (0..text.len()).rev() {
        let c = text[i];
        if (48..=57).contains(&c) {
            digits += 1;
        } else if c == 46 || c == 44 {
            if decimal != 63 || thousands != 63 {
                if c == decimal {
                    if thousands_found || decimal_found {
                        return Ok(false);
                    }
                    decimal_found = true;
                } else if c == thousands {
                    if digits != 3 {
                        return Ok(false);
                    }
                    thousands_found = true;
                }
            } else if ambiguous != 63 {
                if c == ambiguous {
                    thousands = ambiguous;
                    thousands_found = true;
                    decimal = if c == 46 { 44 } else { 46 };
                } else {
                    decimal = ambiguous;
                    decimal_found = true;
                    thousands = c;
                    thousands_found = true;
                }
            } else if (i == 1 && text[0] == 48) || digits != 3 {
                decimal = c;
                decimal_found = true;
                thousands = if c == 46 { 44 } else { 46 };
            } else {
                ambiguous = c;
            }
            digits = 0;
        } else {
            digits = 0;
        }
    }
    if decimal == 63 && thousands == 63 {
        decimal = host.decimal_separator()?;
        thousands = if decimal == 46 { 44 } else { 46 };
    }
    text.retain(|&c| c != thousands);
    for c in &mut text {
        if *c == decimal {
            *c = 46;
        }
    }
    *value = wide(&text)?;
    Ok(true)
}
/// Shared slots preserve legal C++ identity/aliasing between the source and the
/// three output pointers, including partial mutations before an unavailable host.
pub fn split_string_shared(
    slots: &mut [WxString],
    source: usize,
    begin: usize,
    digits: usize,
    end: usize,
    host: &mut dyn Host,
) -> Result<i32> {
    if [source, begin, digits, end]
        .iter()
        .any(|&i| i >= slots.len())
    {
        return Err(Error::Undefined("split slot bounds"));
    }
    for i in [begin, digits, end] {
        slots[i] = WxString::new();
    }
    if slots[source].is_empty() {
        return Ok(0);
    }
    // If source aliases any destination it was just cleared and returned above.
    // Otherwise it is stable throughout all subsequent destination assignments.
    let original = slots[source].try_clone()?;
    let src = original.units();
    let mut stop = src.len();
    while stop > 0 {
        if host.digit(src[stop - 1] as u32)? {
            break;
        }
        stop -= 1;
    }
    if stop == 0 {
        slots[begin] = original;
        return Ok(0);
    }
    slots[end] = wide(&src[stop..])?;
    let mut pos = stop;
    let mut infix = 0;
    while pos > 0 {
        let i = pos - 1;
        let c = src[i];
        if host.digit(c as u32)? {
            pos -= 1;
            continue;
        }
        let mut accepted = false;
        if infix == 0 && (i > 0 || slots[end].is_empty()) {
            if let Some(mut factor) = kicad_numeric_evaluator::old_school_wide(c as u32) {
                let mut units = alloc::vec![c];
                units.extend_from_slice(slots[end].units());
                if apply_modifier(&mut factor, &wide(&units)?, host)? {
                    infix = c;
                    accepted = true;
                }
            }
        }
        if accepted || c == 46 || c == 44 {
            pos -= 1;
        } else {
            break;
        }
    }
    slots[digits] = wide(&src[pos..stop])?;
    if pos > 0 {
        slots[begin] = wide(&src[..pos])?;
    }
    if (infix as u32) > 0 {
        let mut converted = slots[digits].units().to_vec();
        for c in &mut converted {
            if *c == infix {
                *c = 46;
            }
        }
        slots[digits] = wide(&converted)?;
        let mut suffix = alloc::vec![infix];
        suffix.extend_from_slice(slots[end].units());
        slots[end] = wide(&suffix)?;
    }
    Ok(0)
}
pub fn split_string(
    text: &WxString,
    host: &mut dyn Host,
) -> Result<(WxString, WxString, WxString)> {
    let mut slots = alloc::vec![
        text.try_clone()?,
        WxString::new(),
        WxString::new(),
        WxString::new()
    ];
    split_string_shared(&mut slots, 0, 1, 2, 3, host)?;
    Ok((
        slots[1].try_clone()?,
        slots[2].try_clone()?,
        slots[3].try_clone()?,
    ))
}
pub fn quacks_like_a_duck(
    text: &WxString,
    value: Option<&mut f64>,
    host: &mut dyn Host,
) -> Result<bool> {
    let mut output = value;
    if let Some(out) = output.as_deref_mut() {
        *out = f64::NAN;
    }
    let source = unescape_string(text)?;
    let (before, mut digits, after) = split_string(&source, host)?;
    if !trim(before.units(), true, true, host)?.is_empty() {
        return Ok(false);
    }
    let mut number = 0.0;
    let _ = convert_separators(&mut digits, host)?;
    if !host.to_c_double(&digits, &mut number)? {
        return Ok(false);
    }
    if !after.is_empty() && !apply_modifier(&mut number, &after, host)? {
        return Ok(false);
    }
    if let Some(out) = output {
        *out = number;
    }
    Ok(true)
}
pub fn value_string_compare(
    first: &WxString,
    second: &WxString,
    host: &mut dyn Host,
) -> Result<i32> {
    let first = unescape_string(first)?;
    let second = unescape_string(second)?;
    let (a, mut x, ae) = split_string(&first, host)?;
    let (b, mut y, be) = split_string(&second, host)?;
    let beginning = host.cmp_no_case(&a, &b)?;
    if beginning != 0 {
        return Ok(if beginning > 0 { 1 } else { -1 });
    }
    let (mut n1, mut n2) = (0.0, 0.0);
    let _ = convert_separators(&mut x, host)?;
    let _ = convert_separators(&mut y, host)?;
    let _ = host.to_c_double(&x, &mut n1)?;
    let _ = host.to_c_double(&y, &mut n2)?;
    let mut modifier = false;
    modifier |= apply_modifier(&mut n1, &ae, host)?;
    modifier |= apply_modifier(&mut n2, &be, host)?;
    if n1 > n2 {
        Ok(1)
    } else if n1 < n2 {
        Ok(-1)
    } else if !modifier {
        host.cmp_no_case(&ae, &be)
    } else {
        Ok(0)
    }
}
pub fn strip_trailing_zeros(text: &mut WxString, allowed: u32, host: &mut dyn Host) -> Result<()> {
    let separator = host.decimal_separator()?;
    let position = text
        .units()
        .iter()
        .position(|&c| c == separator)
        .map(|n| n as u32)
        .unwrap_or(u32::MAX);
    if position > 0 {
        // Find returns -1 when missing; its unsigned conversion and subsequent
        // modulo arithmetic are observable even without any decimal separator.
        let minimum = position.wrapping_add(allowed).wrapping_add(1) as usize;
        let mut out = text.units().to_vec();
        while out.len() > minimum && out.last() == Some(&48) {
            out.pop();
        }
        *text = wide(&out)?;
    }
    Ok(())
}
pub fn format_double(value: f64, host: &mut dyn Host) -> Result<Vec<u8>> {
    let small = value != 0.0 && value.abs() <= 0.0001;
    let formatted = host.format(
        if small {
            Format::FmtFixed16
        } else {
            Format::FmtGeneral10
        },
        value,
    )?;
    let mut bytes = formatted
        .units()
        .iter()
        .map(|&c| u8::try_from(c).map_err(|_| Error::Undefined("non-ASCII fmt number")))
        .collect::<Result<Vec<_>>>()?;
    if small {
        while bytes.last() == Some(&48) {
            bytes.pop();
        }
        if bytes.last() == Some(&46) {
            bytes.pop();
        }
    }
    Ok(bytes)
}
pub fn format_trimmed_decimal(value: f64, precision: i32, host: &mut dyn Host) -> Result<WxString> {
    let formatted = host.format(Format::WxCDecimal(precision), value)?;
    let mut out = formatted.units().to_vec();
    if let Some(dot) = out.iter().position(|&c| c == 46) {
        while out.len() - dot > 2 && out.ends_with(&[48, 48]) {
            out.pop();
        }
    }
    if out.first() == Some(&45)
        && out
            .get(1..)
            .is_some_and(|s| s.iter().all(|&c| c == 48 || c == 46))
    {
        out.remove(0);
    }
    wide(&out)
}
pub use kicad_common::numeric_format::ui_double_to_string;

pub fn strip_trailing_zeros_default(text: &mut WxString, host: &mut dyn Host) -> Result<()> {
    strip_trailing_zeros(text, 1, host)
}
