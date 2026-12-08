// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{
    ascii,
    host::{Host, LineReader},
    push, wide, Error, Result, WxString,
};
use alloc::vec::Vec;

pub fn new_overbar(source: &WxString) -> Result<WxString> {
    let src = source.units();
    if src == [126] {
        return Ok(source.try_clone()?);
    }
    let mut out = Vec::new();
    let mut inside = false;
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        if c == 126 {
            if src.get(i + 1) == Some(&126) {
                if src.get(i + 2) == Some(&123) {
                    push(&mut out, &ascii("~~{}"))?;
                    i += 1;
                    continue;
                }
                push(&mut out, &[126])?;
                i += 2;
                continue;
            } else if src.get(i + 1) == Some(&123) {
                return Ok(source.try_clone()?);
            } else {
                push(&mut out, &ascii(if inside { "}" } else { "~{" }))?;
                inside = !inside;
                i += 1;
                continue;
            }
        } else if [32, 125, 41].contains(&c) && inside {
            push(&mut out, &[125])?;
            inside = false;
        }
        push(&mut out, &[c])?;
        i += 1;
    }
    if inside {
        push(&mut out, &[125])?;
    }
    wide(&out)
}
pub fn smart_quotes(source: &mut WxString) -> Result<bool> {
    let mut out = source.units().to_vec();
    let mut changed = false;
    for c in &mut out {
        if let Some(v) = match *c {
            0x2018 | 0x2019 => Some(39),
            0x201c | 0x201d => Some(34),
            0x2013 | 0x2014 => Some(45),
            _ => None,
        } {
            *c = v;
            changed = true;
        }
    }
    *source = wide(&out)?;
    Ok(changed)
}
pub fn code_point_at(text: &WxString, pos: usize) -> Result<(u32, usize)> {
    let high = *text
        .units()
        .get(pos)
        .ok_or(Error::Undefined("code point bounds"))? as u32;
    if (0xd800..=0xdbff).contains(&high) {
        if let Some(&low) = text.units().get(pos + 1) {
            let low = low as u32;
            if (0xdc00..=0xdfff).contains(&low) {
                return Ok((0x10000 + ((high - 0xd800) << 10) + (low - 0xdc00), 2));
            }
        }
    }
    Ok((high, 1))
}
pub fn extends_cluster(c: u32, host: &mut dyn Host) -> Result<bool> {
    if (0xfe00..=0xfe0f).contains(&c) || (0xe0100..=0xe01ef).contains(&c) {
        Ok(true)
    } else {
        host.unicode_extender(c)
    }
}
pub fn is_virama(c: u32, host: &mut dyn Host) -> Result<bool> {
    host.unicode_virama(c)
}
pub fn grapheme_clusters(text: &WxString, host: &mut dyn Host) -> Result<Vec<WxString>> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < text.len() {
        let start = pos;
        let mut join = false;
        pos += code_point_at(text, pos)?.1;
        while pos < text.len() {
            let (next, units) = code_point_at(text, pos)?;
            let extender = extends_cluster(next, host)?;
            if !join && !extender {
                break;
            }
            join = is_virama(next, host)? || (join && extender);
            pos += units;
        }
        out.push(wide(
            text.units()
                .get(start..pos)
                .ok_or(Error::Undefined("cluster bounds"))?,
        )?);
    }
    Ok(out)
}
pub fn split(text: &WxString, strings: &mut Vec<WxString>, splitter: i32) -> Result<()> {
    let mut tmp = Vec::new();
    for &c in text.units() {
        if c == splitter {
            strings.push(wide(&tmp)?);
            tmp.clear();
        } else {
            push(&mut tmp, &[c])?;
        }
    }
    if !tmp.is_empty() {
        strings.push(wide(&tmp)?);
    }
    Ok(())
}
fn caps(text: &WxString, initial_only: bool, host: &mut dyn Host) -> Result<WxString> {
    let mut words = Vec::new();
    split(text, &mut words, 32)?;
    let mut out = Vec::new();
    for word in words {
        let capitalize = !initial_only || out.is_empty();
        if !out.is_empty() {
            push(&mut out, &[32])?;
        }
        for (i, &c) in word.units().iter().enumerate() {
            let v = if capitalize && i == 0 {
                host.upper(c as u32)?
            } else {
                host.lower(c as u32)?
            };
            push(&mut out, &[v as i32])?;
        }
    }
    wide(&out)
}
pub(crate) fn trim(text: &[i32], right: bool, left: bool, host: &mut dyn Host) -> Result<Vec<i32>> {
    let mut end = text.len();
    let mut start = 0;
    if right {
        while end > 0 && host.space(text[end - 1] as u32)? {
            end -= 1;
        }
    }
    if left {
        while start < end && host.space(text[start] as u32)? {
            start += 1;
        }
    }
    Ok(text
        .get(start..end)
        .ok_or(Error::Undefined("trim bounds"))?
        .to_vec())
}
pub fn no_printable_chars(text: &WxString, host: &mut dyn Host) -> Result<bool> {
    Ok(trim(text.units(), true, true, host)?.is_empty())
}
pub fn printable_count(text: &WxString) -> Result<i32> {
    let src = text.units();
    let mut count = 0i32;
    let mut over = -1;
    let mut sub = -1;
    let mut nesting = 0;
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        if c == 9 {
            i += 1;
            continue;
        } else if (c == 94 || c == 95) && sub == -1 {
            if src.get(i + 1) == Some(&123) {
                i += 2;
                sub = nesting;
                nesting += 1;
                continue;
            }
        } else if c == 126 && over == -1 {
            if src.get(i + 1) == Some(&123) {
                i += 2;
                over = nesting;
                nesting += 1;
                continue;
            }
        } else if c == 123 {
            nesting += 1;
        } else if c == 125 {
            if nesting > 0 {
                nesting -= 1;
            }
            if nesting == sub {
                sub = -1;
                i += 1;
                continue;
            }
            if nesting == over {
                over = -1;
                i += 1;
                continue;
            }
        }
        count = count
            .checked_add(1)
            .ok_or(Error::Undefined("printable count overflow"))?;
        i += 1;
    }
    Ok(count)
}
pub fn str_num_cmp(
    first: &WxString,
    second: &WxString,
    ignore_case: bool,
    host: &mut dyn Host,
) -> Result<i32> {
    let a = first.units();
    let b = second.units();
    let mut i = 0;
    let mut j = 0;
    while i < a.len() && j < b.len() {
        let mut c1 = a[i] as u32;
        let mut c2 = b[j] as u32;
        if host.digit(c1)? && host.digit(c2)? {
            let mut n1 = 0i32;
            let mut n2 = 0i32;
            loop {
                c1 = a[i] as u32;
                n1 = n1
                    .checked_mul(10)
                    .and_then(|n| n.checked_add(c1 as i32))
                    .and_then(|n| n.checked_sub(48))
                    .ok_or(Error::Undefined("numeric comparison overflow"))?;
                i += 1;
                if i == a.len() || !host.digit(a[i] as u32)? {
                    break;
                }
            }
            loop {
                c2 = b[j] as u32;
                n2 = n2
                    .checked_mul(10)
                    .and_then(|n| n.checked_add(c2 as i32))
                    .and_then(|n| n.checked_sub(48))
                    .ok_or(Error::Undefined("numeric comparison overflow"))?;
                j += 1;
                if j == b.len() || !host.digit(b[j] as u32)? {
                    break;
                }
            }
            if n1 != n2 {
                return Ok(if n1 < n2 { -1 } else { 1 });
            }
            c1 = a.get(i).copied().unwrap_or(0) as u32;
            c2 = b.get(j).copied().unwrap_or(0) as u32;
        }
        if ignore_case {
            if c1 != c2 {
                let u1 = host.upper(c1)?;
                let u2 = host.upper(c2)?;
                if u1 != u2 {
                    return Ok(if u1 < u2 { -1 } else { 1 });
                }
            }
        } else if c1 != c2 {
            return Ok(if c1 < c2 { -1 } else { 1 });
        }
        if i < a.len() {
            i += 1;
        }
        if j < b.len() {
            j += 1;
        }
    }
    Ok(if i == a.len() && j != b.len() {
        -1
    } else if i != a.len() && j == b.len() {
        1
    } else {
        0
    })
}
pub fn wildcard(
    pattern: &WxString,
    text: &WxString,
    case_sensitive: bool,
    host: &mut dyn Host,
) -> Result<bool> {
    let mut p = pattern.units().to_vec();
    let mut s = text.units().to_vec();
    if !case_sensitive {
        for c in &mut p {
            *c = host.upper(*c as u32)? as i32;
        }
        for c in &mut s {
            *c = host.upper(*c as u32)? as i32;
        }
    }
    let p = crate::zero_end(&p);
    let s = crate::zero_end(&s);
    let mut i = 0;
    let mut j = 0;
    let mut mp = None;
    let mut cp = None;
    let at = |v: &[i32], n: usize| v.get(n).copied().unwrap_or(0);
    while at(s, j) != 0 && at(p, i) != 42 {
        if at(p, i) != at(s, j) && at(p, i) != 63 {
            return Ok(false);
        }
        i += 1;
        j += 1;
    }
    while at(s, j) != 0 {
        if at(p, i) == 42 {
            i += 1;
            if at(p, i) == 0 {
                return Ok(true);
            }
            mp = Some(i);
            cp = Some(j + 1);
        } else if at(p, i) == at(s, j) || at(p, i) == 63 {
            i += 1;
            j += 1;
        } else {
            i = mp.ok_or(Error::Undefined("null wildcard retry"))?;
            j = cp.ok_or(Error::Undefined("null wildcard retry"))?;
            cp = Some(j + 1);
        }
    }
    while at(p, i) == 42 {
        i += 1;
    }
    Ok(at(p, i) == 0)
}
pub const ILLEGAL: &[u8] = b"\\/:\"<>|*?";
pub fn illegal_chars() -> Result<WxString> {
    wide(&ILLEGAL.iter().map(|&c| i32::from(c)).collect::<Vec<_>>())
}
pub fn full_filename_valid(text: &WxString, host: &mut dyn Host) -> Result<bool> {
    let mut filtered = text.units().to_vec();
    if host.windows() {
        for c in &mut filtered {
            if *c == 47 || *c == 92 {
                *c = 95;
            }
        }
        if filtered.get(1) == Some(&58) {
            filtered[1] = 32;
        }
    }
    let forbidden = host.forbidden_filename_chars()?;
    Ok(!filtered.iter().any(|c| forbidden.units().contains(c)))
}
pub fn replace_illegal_bytes(name: &mut Vec<u8>, replacement: i32) -> Result<bool> {
    let Some(start) = name.iter().position(|c| ILLEGAL.contains(c)) else {
        return Ok(false);
    };
    let mut out = name
        .get(..start)
        .ok_or(Error::Undefined("filename bounds"))?
        .to_vec();
    for &c in name
        .get(start..)
        .ok_or(Error::Undefined("filename bounds"))?
    {
        if ILLEGAL.contains(&c) {
            if replacement != 0 {
                out.push(replacement as u8);
            } else {
                out.extend_from_slice(alloc::format!("%{c:02x}").as_bytes());
            }
        } else {
            out.push(c);
        }
    }
    *name = out;
    Ok(true)
}
pub fn replace_illegal_wide(name: &mut WxString, replacement: i32) -> Result<bool> {
    let mut changed = false;
    let mut out = Vec::new();
    let illegal = illegal_chars()?;
    for &c in name.units() {
        if illegal.units().contains(&c) {
            if replacement != 0 {
                push(&mut out, &[replacement])?;
            } else {
                push(&mut out, &ascii(&alloc::format!("%{:02x}", c as u32)))?;
            }
            changed = true;
        } else {
            push(&mut out, &[c])?;
        }
    }
    if changed {
        *name = wide(&out)?;
    }
    Ok(changed)
}
pub fn trailing_int(text: &WxString, host: &mut dyn Host) -> Result<i32> {
    let mut number = 0i32;
    let mut base = 1i32;
    for &c in text.units().iter().rev() {
        let c = host.narrow_char(c as u32)?;
        if !(48..=57).contains(&c) {
            break;
        }
        number = number
            .checked_add(
                i32::from(c - 48)
                    .checked_mul(base)
                    .ok_or(Error::Undefined("trailing integer overflow"))?,
            )
            .ok_or(Error::Undefined("trailing integer overflow"))?;
        base = base
            .checked_mul(10)
            .ok_or(Error::Undefined("trailing integer overflow"))?;
    }
    Ok(number)
}
/// Return the pointer as an offset in the same supplied allocation. A null input
/// stays null; an empty C string at allocation offset zero forms an invalid
/// before-start pointer in the source and is refused precisely there.
pub fn str_purge(buffer: Option<&mut [u8]>, offset: usize) -> Result<Option<usize>> {
    let Some(bytes) = buffer else {
        return Ok(None);
    };
    let ws = b" \t\n\r\x0c\x0b";
    let mut pos = offset;
    while *bytes
        .get(pos)
        .ok_or(Error::Undefined("purge source bounds"))?
        != 0
        && ws.contains(&bytes[pos])
    {
        pos += 1;
    }
    let length = bytes
        .get(pos..)
        .and_then(|s| s.iter().position(|&c| c == 0))
        .ok_or(Error::Undefined("unterminated purge source"))?;
    let mut end = pos
        .checked_add(length)
        .and_then(|n| n.checked_sub(1))
        .ok_or(Error::Undefined("purge before allocation"))?;
    while end >= pos && ws.contains(&bytes[end]) {
        bytes[end] = 0;
        end = end
            .checked_sub(1)
            .ok_or(Error::Undefined("purge before allocation"))?;
    }
    Ok(Some(pos))
}
enum LineCounter<'a> {
    None,
    Separate(&'a mut i32),
    Buffer(usize),
}
fn get_line_core<'a>(
    reader: &'a mut dyn LineReader,
    size: i32,
    mut number: LineCounter<'_>,
) -> Result<Option<&'a mut [u8]>> {
    if size == 1 {
        return Err(Error::Limit("non-advancing fgets size"));
    }
    // At most 65536 input bytes can be skipped; one final fgets must still
    // observe EOF without consuming a byte or incrementing the counter.
    for _ in 0..=65536 {
        if !reader.fgets(size)? {
            return Ok(None);
        }
        match &mut number {
            LineCounter::None => {}
            LineCounter::Separate(n) => {
                **n = n
                    .checked_add(1)
                    .ok_or(Error::Undefined("line number overflow"))?
            }
            LineCounter::Buffer(offset) => {
                let end = offset
                    .checked_add(4)
                    .ok_or(Error::Undefined("line counter bounds"))?;
                let bytes = reader
                    .line_mut()
                    .get_mut(*offset..end)
                    .ok_or(Error::Undefined("line counter bounds"))?;
                let old = i32::from_ne_bytes(
                    bytes
                        .try_into()
                        .map_err(|_| Error::Undefined("line counter bounds"))?,
                );
                let value = old
                    .checked_add(1)
                    .ok_or(Error::Undefined("line number overflow"))?;
                bytes.copy_from_slice(&value.to_ne_bytes());
            }
        }
        let line = reader.line();
        if [35, 10, 13, 0].contains(&line.first().copied().unwrap_or(0)) {
            continue;
        }
        let nul = line
            .iter()
            .position(|&c| c == 0)
            .ok_or(Error::Undefined("unterminated line buffer"))?;
        if let Some(end) = line[..nul].iter().position(|&c| c == 10 || c == 13) {
            reader.line_mut()[end] = 0;
        }
        return Ok(Some(reader.line_mut()));
    }
    Err(Error::Limit("line iteration limit"))
}
pub fn get_line<'a>(
    reader: &'a mut dyn LineReader,
    size: i32,
    line_number: Option<&mut i32>,
) -> Result<Option<&'a mut [u8]>> {
    get_line_core(
        reader,
        size,
        match line_number {
            Some(n) => LineCounter::Separate(n),
            None => LineCounter::None,
        },
    )
}
/// Model the legal C++ character view of the same int allocation used for
/// LineNum. The host exposes native-endian bytes; fgets, increment and strtok
/// observe the same storage in source order without aliased Rust references.
pub fn get_line_buffer_counter(
    reader: &mut dyn LineReader,
    size: i32,
    counter_offset: usize,
) -> Result<Option<&mut [u8]>> {
    get_line_core(reader, size, LineCounter::Buffer(counter_offset))
}
pub fn current_iso_datetime(host: &mut dyn Host) -> Result<WxString> {
    let instant = host.now()?;
    host.format_iso_combined(instant, 84)
}

pub fn title_caps(text: &WxString, host: &mut dyn Host) -> Result<WxString> {
    caps(text, false, host)
}
pub fn initial_caps(text: &WxString, host: &mut dyn Host) -> Result<WxString> {
    caps(text, true, host)
}
pub fn str_num_cmp_default(
    first: &WxString,
    second: &WxString,
    host: &mut dyn Host,
) -> Result<i32> {
    str_num_cmp(first, second, false, host)
}
pub fn wildcard_default(pattern: &WxString, text: &WxString, host: &mut dyn Host) -> Result<bool> {
    wildcard(pattern, text, true, host)
}
pub fn replace_illegal_bytes_default(name: &mut Vec<u8>) -> Result<bool> {
    replace_illegal_bytes(name, 0)
}
pub fn replace_illegal_wide_default(name: &mut WxString) -> Result<bool> {
    replace_illegal_wide(name, 0)
}
