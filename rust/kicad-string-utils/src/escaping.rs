// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{
    ascii,
    host::{Host, Regex},
    push, wide, Error, Result, WxString, MAX_RECURSION,
};
use alloc::vec::Vec;

/// ESCAPE_CONTEXT's unfixed enum has defined values 0..15, including unnamed
/// values. The algorithm's default branch preserves the input for those values.
#[derive(Clone, Copy)]
pub struct EscapeContext(pub u8);
pub fn escape_string(source: &WxString, context: EscapeContext) -> Result<WxString> {
    if context.0 > 15 {
        return Err(Error::Undefined("escape enum domain"));
    }
    let mut out = Vec::new();
    for &c in source.units() {
        let token = match context.0 {
            0 => match c {
                47 => Some("{slash}"),
                10 | 13 => Some(""),
                _ => None,
            },
            1 | 2 => match c {
                47 if context.0 == 2 => Some("{slash}"),
                92 => Some("{backslash}"),
                60 => Some("{lt}"),
                62 => Some("{gt}"),
                58 => Some("{colon}"),
                34 => Some("{dblquote}"),
                10 | 13 => Some(""),
                _ => None,
            },
            3 => match c {
                47 => Some("{slash}"),
                44 => Some("{comma}"),
                34 => Some("{dblquote}"),
                _ => None,
            },
            4 => {
                if c == 34 {
                    Some("{dblquote}")
                } else {
                    None
                }
            }
            6 => {
                if c == 10 || c == 13 {
                    Some("{return}")
                } else {
                    None
                }
            }
            7 => match c {
                44 => Some("{comma}"),
                10 | 13 => Some("{return}"),
                _ => None,
            },
            8 => match c {
                47 => Some("{slash}"),
                92 => Some("{backslash}"),
                34 => Some("{dblquote}"),
                60 => Some("{lt}"),
                62 => Some("{gt}"),
                124 => Some("{bar}"),
                58 => Some("{colon}"),
                9 => Some("{tab}"),
                10 | 13 => Some("{return}"),
                _ => None,
            },
            9 => {
                if c == 32 {
                    Some("{space}")
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(s) = token {
            push(&mut out, &ascii(s))?;
        } else if context.0 == 5 && ((c as u32) >= 127 || [39, 34, 92, 40, 41].contains(&c)) {
            push(&mut out, &ascii(&alloc::format!("\\u{:04X}", c as u32)))?;
        } else {
            if context.0 == 10 && ascii(".^$*+?{}()[]~|\\").contains(&c) {
                push(&mut out, &[92])?;
            }
            push(&mut out, &[c])?;
        }
    }
    wide(&out)
}
pub fn unescape_string(source: &WxString) -> Result<WxString> {
    wide(&unescape(source.units(), 0)?)
}
fn unescape(source: &[i32], depth: usize) -> Result<Vec<i32>> {
    if depth > MAX_RECURSION {
        return Err(Error::Limit("unescape recursion limit"));
    }
    if source.len() <= 2 {
        return Ok(source.to_vec());
    }
    let mut out = Vec::new();
    let mut ch = 0;
    let mut i = 0;
    while i < source.len() {
        let prev = ch;
        ch = source[i];
        if ch == 123 {
            let mut token = Vec::new();
            let mut nest = 1;
            let mut terminated = false;
            i += 1;
            while i < source.len() {
                ch = source[i];
                if ch == 123 {
                    nest += 1;
                } else if ch == 125 {
                    nest -= 1;
                }
                if nest <= 0 {
                    terminated = true;
                    break;
                } else {
                    token.push(ch);
                }
                i += 1;
            }
            let replacement = [
                ("dblquote", 34),
                ("quote", 39),
                ("lt", 60),
                ("gt", 62),
                ("backslash", 92),
                ("slash", 47),
                ("bar", 124),
                ("comma", 44),
                ("colon", 58),
                ("space", 32),
                ("dollar", 36),
                ("tab", 9),
                ("return", 10),
                ("brace", 123),
            ]
            .into_iter()
            .find(|(s, _)| ascii(s) == token);
            if !terminated {
                push(&mut out, &[123])?;
                push(&mut out, &unescape(&token, depth + 1)?)?;
            } else if [36, 126, 94, 95].contains(&prev) {
                push(&mut out, &[123])?;
                push(&mut out, &unescape(&token, depth + 1)?)?;
                push(&mut out, &[125])?;
            } else if let Some((_, c)) = replacement {
                push(&mut out, &[c])?;
            } else {
                push(&mut out, &[123])?;
                push(&mut out, &unescape(&token, depth + 1)?)?;
                push(&mut out, &[125])?;
            }
        } else {
            push(&mut out, &[ch])?;
        }
        i += 1;
    }
    Ok(out)
}
pub fn escape_html(source: &WxString) -> Result<WxString> {
    let mut out = Vec::new();
    for &c in source.units() {
        if let Some(s) = match c {
            34 => Some("&quot;"),
            39 => Some("&apos;"),
            38 => Some("&amp;"),
            60 => Some("&lt;"),
            62 => Some("&gt;"),
            _ => None,
        } {
            push(&mut out, &ascii(s))?;
        } else {
            push(&mut out, &[c])?;
        }
    }
    wide(&out)
}
pub fn unescape_html(source: &WxString, host: &mut dyn Host) -> Result<WxString> {
    let mut out = Vec::new();
    let mut text = source.try_clone()?;
    while let Some(m) = host.regex_match(Regex::HtmlEntity, &text)? {
        if m.len == 0 {
            return Err(Error::Undefined("empty entity match"));
        }
        push(
            &mut out,
            text.units()
                .get(..m.start)
                .ok_or(Error::Undefined("regex match bounds"))?,
        )?;
        let code = m.groups.get(1).ok_or(Error::Undefined("entity groups"))?;
        let dec = m.groups.get(2).ok_or(Error::Undefined("entity groups"))?;
        let hex = m.groups.get(3).ok_or(Error::Undefined("entity groups"))?;
        if !dec.is_empty() || !hex.is_empty() {
            let number = if !dec.is_empty() {
                host.to_c_ulong(dec, 10)?
            } else {
                host.to_c_ulong(hex, 16)?
            };
            if number != 0 {
                push(&mut out, &[number as u32 as i32])?;
            }
        } else if let Some((_, c)) = [
            ("quot", 34),
            ("apos", 39),
            ("amp", 38),
            ("lt", 60),
            ("gt", 62),
        ]
        .into_iter()
        .find(|(s, _)| ascii(s) == code.units())
        {
            push(&mut out, &[c])?;
        }
        let end = m
            .start
            .checked_add(m.len)
            .ok_or(Error::Undefined("regex match bounds"))?;
        text = wide(
            text.units()
                .get(end..)
                .ok_or(Error::Undefined("regex match bounds"))?,
        )?;
    }
    push(&mut out, text.units())?;
    wide(&out)
}
pub fn remove_html_tags(source: &WxString, host: &mut dyn Host) -> Result<WxString> {
    host.regex_replace_all(Regex::HtmlTags, source, &WxString::new())
}
pub fn linkify_html(source: &WxString, host: &mut dyn Host) -> Result<WxString> {
    host.regex_replace_all(
        Regex::Link,
        source,
        &wide(&ascii("<a href=\"\\0\">\\0</a>"))?,
    )
}
pub fn is_url(source: &WxString, host: &mut dyn Host) -> Result<bool> {
    let text = host.regex_replace_all(
        Regex::Url,
        source,
        &wide(&ascii("<a href=\"\\0\">\\0</a>"))?,
    )?;
    Ok(host.regex_match(Regex::Url, &text)?.is_some())
}

pub fn escaped_utf8(source: &WxString) -> Result<Vec<u8>> {
    // The reference normalizes a local copy but then encodes the original.
    // Preserve that observed bug: newlines survive inside the quoted bytes.
    let bytes = kicad_font::wx_conv::utf8_str(source, &mut kicad_font::wx_conv::deferred_assert)
        .map_err(conv)?;
    let mut out = Vec::new();
    out.try_reserve(bytes.len().saturating_mul(2).saturating_add(2))
        .map_err(|_| Error::Alloc)?;
    out.push(34);
    for b in bytes {
        if b == 34 || b == 92 {
            out.push(92);
        }
        out.push(b);
    }
    out.push(34);
    Ok(out)
}
pub(crate) fn conv(e: kicad_font::wx_conv::ConvError) -> Error {
    use kicad_font::{wx_conv::ConvError, FontError};
    match e {
        ConvError::Alloc => Error::Alloc,
        ConvError::Font(FontError::Alloc { .. }) => Error::Alloc,
        ConvError::Font(FontError::Undefined { reason, .. }) => Error::Undefined(reason),
        ConvError::Font(FontError::Unported { unit, upstream }) => {
            Error::Unported { unit, upstream }
        }
    }
}
pub fn from_utf8(bytes: &[u8], explicit_length: bool, host: &mut dyn Host) -> Result<WxString> {
    let bytes_c = crate::zero_end(bytes);
    let mut text = if explicit_length {
        WxString::from_utf8_range(bytes)?
    } else {
        WxString::from_utf8_range(bytes_c)?
    };
    if text.is_empty() {
        text = host.current_decode(bytes_c)?;
        if text.is_empty() {
            text = wide(&bytes_c.iter().map(|&c| i32::from(c)).collect::<Vec<_>>())?;
        }
    }
    Ok(text)
}

pub fn from_utf8_nullable(bytes: Option<&[u8]>, host: &mut dyn Host) -> Result<WxString> {
    if let Some(bytes) = bytes {
        return from_utf8(bytes, false, host);
    }
    let mut line = WxString::from_utf8(None)?;
    if line.is_empty() {
        line = host.current_decode_null()?;
        if line.is_empty() {
            line = WxString::new();
        }
    }
    Ok(line)
}

/// Both native overloads advance over the terminating NUL. The byte-buffer
/// overload also performs its source read before testing output capacity.
pub fn read_delimited_bytes(source: &[u8], size: i32) -> Result<(Vec<u8>, usize)> {
    if size <= 0 {
        return Ok((Vec::new(), 0));
    }
    let limit = usize::try_from(size - 1).map_err(|_| Error::Undefined("delimiter capacity"))?;
    let mut out = Vec::new();
    let mut inside = false;
    let mut pos = 0;
    loop {
        let mut c = *source
            .get(pos)
            .ok_or(Error::Undefined("unterminated delimited source"))?;
        pos += 1;
        if c == 0 || out.len() >= limit {
            break;
        }
        if c == 34 {
            if inside {
                break;
            }
            inside = true;
        } else if inside {
            if c == 92 {
                c = *source
                    .get(pos)
                    .ok_or(Error::Undefined("unterminated delimited source"))?;
                pos += 1;
                if c == 0 {
                    break;
                }
                if c != 34 && c != 92 {
                    out.push(92);
                }
                if out.len() < limit {
                    out.push(c);
                }
            } else {
                out.push(c);
            }
        }
    }
    Ok((out, pos))
}
pub fn read_delimited_wide(source: &[u8], host: &mut dyn Host) -> Result<(WxString, usize)> {
    let mut out = Vec::new();
    let mut inside = false;
    let mut pos = 0;
    loop {
        let mut c = *source
            .get(pos)
            .ok_or(Error::Undefined("unterminated delimited source"))?;
        pos += 1;
        if c == 0 {
            break;
        }
        if c == 34 {
            if inside {
                break;
            }
            inside = true;
        } else if inside {
            if c == 92 {
                c = *source
                    .get(pos)
                    .ok_or(Error::Undefined("unterminated delimited source"))?;
                pos += 1;
                if c == 0 {
                    break;
                }
                if c != 34 && c != 92 {
                    out.push(92);
                }
            }
            out.push(c);
        }
    }
    Ok((from_utf8(&out, false, host)?, pos))
}

/// The two C pointers may legally alias. Model both as offsets in one actual
/// allocation so earlier writes affect subsequent source reads in source order.
pub fn read_delimited_in_buffer(
    buffer: &mut [u8],
    source: usize,
    destination: usize,
    size: i32,
) -> Result<usize> {
    if size <= 0 {
        return Ok(0);
    }
    let end = destination
        .checked_add(size as usize)
        .ok_or(Error::Undefined("delimiter destination bounds"))?;
    if end > buffer.len() {
        return Err(Error::Undefined("delimiter destination bounds"));
    }
    let limit = end - 1;
    let mut src = source;
    let mut dst = destination;
    let mut inside = false;
    loop {
        let mut c = *buffer
            .get(src)
            .ok_or(Error::Undefined("unterminated delimited source"))?;
        src += 1;
        if c == 0 || dst >= limit {
            break;
        }
        if c == 34 {
            if inside {
                break;
            }
            inside = true;
        } else if inside {
            if c == 92 {
                c = *buffer
                    .get(src)
                    .ok_or(Error::Undefined("unterminated delimited source"))?;
                src += 1;
                if c == 0 {
                    break;
                }
                if c != 34 && c != 92 {
                    buffer[dst] = 92;
                    dst += 1;
                }
                if dst < limit {
                    buffer[dst] = c;
                    dst += 1;
                }
            } else {
                buffer[dst] = c;
                dst += 1;
            }
        }
    }
    buffer[dst] = 0;
    Ok(src - source)
}
