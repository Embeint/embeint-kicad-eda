// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{ascii, host::Host, push, text::trim, wide, Error, Result, WxString};
use alloc::vec::Vec;
pub const MAX_PINS: usize = 16384;
pub fn special(c: i32) -> bool {
    [91, 93, 44, 45, 92].contains(&c)
}
pub fn escape_at(text: &WxString, index: usize) -> Result<bool> {
    let units = text.units();
    Ok(*units
        .get(index)
        .ok_or(Error::Undefined("pin escape bounds"))?
        == 92
        && units.get(index + 1).copied().is_some_and(special))
}
pub fn split_items(text: &WxString) -> Result<Vec<WxString>> {
    let src = text.units();
    let mut parts = Vec::new();
    let mut current = Vec::new();
    let mut i = 0;
    while i < src.len() {
        if escape_at(text, i)? {
            push(&mut current, &src[i..i + 2])?;
            i += 2;
            continue;
        } else if src[i] == 44 {
            parts.push(wide(&current)?);
            current.clear();
        } else {
            push(&mut current, &[src[i]])?;
        }
        i += 1;
    }
    parts.push(wide(&current)?);
    Ok(parts)
}
pub fn find_unescaped(text: &WxString, c: i32) -> Result<i32> {
    let mut i = 0;
    while i < text.len() {
        if escape_at(text, i)? {
            i += 1;
        } else if text.units()[i] == c {
            return i32::try_from(i).map_err(|_| Error::Limit("pin index limit"));
        }
        i += 1;
    }
    Ok(-1)
}
pub fn unescape_item(text: &WxString) -> Result<WxString> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if escape_at(text, i)? {
            i += 1;
        }
        push(&mut out, &[text.units()[i]])?;
        i += 1;
    }
    wide(&out)
}
pub fn parse_alpha_numeric(text: &WxString, host: &mut dyn Host) -> Result<(WxString, i64)> {
    let mut num_start = text.len();
    for i in (0..text.len()).rev() {
        if !host.digit(text.units()[i] as u32)? {
            num_start = i + 1;
            break;
        }
        if i == 0 {
            num_start = 0;
        }
    }
    if num_start < text.len() {
        let prefix = wide(&text.units()[..num_start])?;
        let number = host.to_long(&wide(&text.units()[num_start..])?)?;
        Ok((prefix, number))
    } else {
        Ok((WxString::new(), -1))
    }
}
pub fn escape_item(text: &WxString) -> Result<WxString> {
    let mut out = Vec::new();
    for &c in text.units() {
        if special(c) {
            push(&mut out, &[92])?;
        }
        push(&mut out, &[c])?;
    }
    wide(&out)
}
pub fn display_items(text: &WxString) -> Result<Vec<WxString>> {
    split_items(text)?.iter().map(unescape_item).collect()
}
pub fn expand(
    text: &WxString,
    valid: Option<&mut bool>,
    host: &mut dyn Host,
) -> Result<Vec<WxString>> {
    let mut valid = valid;
    if let Some(v) = valid.as_deref_mut() {
        *v = true;
    }
    let src = text.units();
    let open = src.contains(&91);
    let close = src.contains(&93);
    let wrapped = src.first() == Some(&91) && src.last() == Some(&93);
    if (open || close) && !wrapped {
        if let Some(v) = valid.as_deref_mut() {
            *v = false;
        }
        return Ok(alloc::vec![text.try_clone()?]);
    }
    if !wrapped {
        return Ok(alloc::vec![text.try_clone()?]);
    }
    let inner = wide(
        src.get(1..src.len() - 1)
            .ok_or(Error::Undefined("pin brackets bounds"))?,
    )?;
    let mut out = Vec::new();
    for part in split_items(&inner)? {
        let part = wide(&trim(part.units(), true, true, host)?)?;
        if part.is_empty() {
            continue;
        }
        let dash = find_unescaped(&part, 45)?;
        if dash >= 0 {
            let dash = dash as usize;
            let first = unescape_item(&wide(&part.units()[..dash])?)?;
            let last = unescape_item(&wide(&part.units()[dash + 1..])?)?;
            let first = wide(&trim(first.units(), true, true, host)?)?;
            let last = wide(&trim(last.units(), true, true, host)?)?;
            let (prefix, start) = parse_alpha_numeric(&first, host)?;
            let (end_prefix, end) = parse_alpha_numeric(&last, host)?;
            if prefix != end_prefix || start == -1 || end == -1 || start > end {
                if let Some(v) = valid.as_deref_mut() {
                    *v = false;
                }
                return Ok(alloc::vec![text.try_clone()?]);
            }
            if end == i64::MAX {
                return Err(Error::Undefined("pin range increment overflow"));
            }
            let count = usize::try_from(i128::from(end) - i128::from(start) + 1)
                .map_err(|_| Error::Limit("pin expansion limit"))?;
            if count > MAX_PINS.saturating_sub(out.len()) {
                return Err(Error::Limit("pin expansion limit"));
            }
            for n in start..=end {
                let mut units = crate::zero_end(prefix.units()).to_vec();
                push(&mut units, &ascii(&alloc::format!("{n}")))?;
                out.push(wide(&units)?);
            }
        } else {
            if out.len() == MAX_PINS {
                return Err(Error::Limit("pin expansion limit"));
            }
            out.push(unescape_item(&part)?);
        }
    }
    if out.is_empty() {
        out.push(text.try_clone()?);
        if let Some(v) = valid {
            *v = false;
        }
    }
    Ok(out)
}

pub fn expand_default(text: &WxString, host: &mut dyn Host) -> Result<Vec<WxString>> {
    expand(text, None, host)
}
