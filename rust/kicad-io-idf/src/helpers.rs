// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2017  Cirilo Bernardo
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.

//! `idf_helpers.h`: its constants and the `IDF3` parsing and formatting functions, all of
//! which are implemented from `idf_helpers.cpp`.
//!
//! The header's `ERROR_IDF` macro writes `"* " __FILE__ ":" __LINE__ ":" __FUNCTION__ "(): "`
//! to `std::cerr`; it is a host diagnostic used only by out-of-line bodies, whose owners port
//! it with them.

use crate::idf3::{IdfLayer, IdfPlacement, KeyOwner};
use crate::IdfError;

/// `IDF_MIN_DIA_MM`: the minimum drill diameter / slot width represented in IDF output (mm).
pub const IDF_MIN_DIA_MM: f64 = 0.001;

/// `IDF_MIN_DIA_THOU`: the minimum drill diameter / slot width in thou.
pub const IDF_MIN_DIA_THOU: f64 = 0.00039;

/// `IDF_MIN_DIA_TNM`: the minimum drill diameter / slot width in ten-nanometre units (an
/// `int` literal).
pub const IDF_MIN_DIA_TNM: i32 = 100;

/// `IDF_THOU_TO_MM`: conversion from thou to mm.
pub const IDF_THOU_TO_MM: f64 = 0.0254;

/// `IDF_TNM_TO_MM`: conversion from TNM to mm.
pub const IDF_TNM_TO_MM: f64 = 0.00001;

/// Clears the line, records tellg, reads and trims one line, preserving sentry state.
pub fn fetch_idf_line<S: crate::stream::Input + ?Sized>(
    model: &mut S,
    line: &mut Vec<u8>,
    is_comment: &mut bool,
    file_pos: &mut i64,
) -> Result<bool, IdfError> {
    line.clear();
    *file_pos = model.tell();
    if model.fail() {
        return Ok(false);
    }
    model.getline(line);
    *is_comment = false;
    if line.first() == Some(&b'#') {
        *is_comment = true;
        line.remove(0);
    }
    while let Some(c) = line.first() {
        if !space(*c)? {
            break;
        }
        line.remove(0);
    }
    while let Some(c) = line.last() {
        if !space(*c)? {
            break;
        }
        line.pop();
    }
    Ok(!line.is_empty() || *is_comment)
}

pub(crate) fn space(c: u8) -> Result<bool, IdfError> {
    if (128..255).contains(&c) {
        return Err(IdfError::Undefined {
            operation: "IDF signed char ctype",
        });
    }
    Ok(matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 11 | 12))
}

/// Quoted contents use the implicit wxString converter in the reference's C locale,
/// retaining embedded NULs and failing the whole conversion for any non-ASCII byte.
pub fn get_idf_string(
    line: &[u8],
    token: &mut Vec<u8>,
    quoted: &mut bool,
    index: &mut i32,
) -> Result<bool, IdfError> {
    let len = i32::try_from(line.len()).map_err(|_| IdfError::Limit {
        operation: "IDF line length",
    })?;
    let mut idx = *index;
    if idx < 0 || idx >= len {
        return Ok(false);
    }
    while idx < len
        && space(*line.get(idx as usize).ok_or(IdfError::Undefined {
            operation: "IDF token index",
        })?)?
    {
        idx += 1;
    }
    if idx == len {
        *index = idx;
        return Ok(false);
    }
    let mut result = Vec::new();
    if line.get(idx as usize) == Some(&b'"') {
        *quoted = true;
        idx += 1;
        while idx < len && line.get(idx as usize) != Some(&b'"') {
            result.push(*line.get(idx as usize).ok_or(IdfError::Undefined {
                operation: "IDF token index",
            })?);
            idx += 1;
        }
        if idx == len {
            *index = idx;
            return Ok(false);
        }
        idx += 1;
    } else {
        *quoted = false;
        while idx < len {
            let c = *line.get(idx as usize).ok_or(IdfError::Undefined {
                operation: "IDF token index",
            })?;
            if space(c)? {
                break;
            }
            result.push(c);
            idx += 1;
        }
    }
    if *quoted {
        let units: Vec<i32> = if result.iter().any(|c| *c >= 128) {
            Vec::new()
        } else {
            result.iter().map(|c| i32::from(*c)).collect()
        };
        let wide =
            kicad_string_utils::WxString::from_units(&units).map_err(|_| IdfError::Limit {
                operation: "IDF wx string",
            })?;
        let unescaped =
            kicad_string_utils::escaping::unescape_string(&wide).map_err(|e| match e {
                kicad_string_utils::Error::Unported { upstream, unit } => {
                    IdfError::Unported { upstream, unit }
                }
                _ => IdfError::Limit {
                    operation: "IDF unescape",
                },
            })?;
        result = unescaped.units().iter().map(|c| *c as u8).collect();
    }
    *token = result;
    *index = idx;
    Ok(true)
}

/// Case conversion examines every input byte, including bytes after an embedded NUL.
pub fn compare_token(token: &[u8], input: &[u8]) -> Result<bool, IdfError> {
    let mut upper = input.to_vec();
    for c in &mut upper {
        if (128..255).contains(c) {
            return Err(IdfError::Undefined {
                operation: "IDF signed char ctype",
            });
        }
        *c = c.to_ascii_uppercase();
    }
    Ok(crate::stream::c_str(token) == upper)
}

pub fn parse_owner(token: &[u8], owner: &mut KeyOwner) -> Result<bool, IdfError> {
    for (text, value) in [
        (b"UNOWNED".as_slice(), KeyOwner::UNOWNED),
        (b"ECAD", KeyOwner::ECAD),
        (b"MCAD", KeyOwner::MCAD),
    ] {
        if compare_token(text, token)? {
            *owner = value;
            return Ok(true);
        }
    }
    Ok(false)
}
pub fn parse_idf_layer(token: &[u8], layer: &mut IdfLayer) -> Result<bool, IdfError> {
    for (text, value) in [
        (b"TOP".as_slice(), IdfLayer::LYR_TOP),
        (b"BOTTOM", IdfLayer::LYR_BOTTOM),
        (b"BOTH", IdfLayer::LYR_BOTH),
        (b"INNER", IdfLayer::LYR_INNER),
        (b"ALL", IdfLayer::LYR_ALL),
    ] {
        if compare_token(text, token)? {
            *layer = value;
            return Ok(true);
        }
    }
    *layer = IdfLayer::LYR_INVALID;
    Ok(false)
}
pub fn write_layers_text<S: crate::stream::Output + ?Sized>(
    stream: &mut S,
    layer: IdfLayer,
) -> Result<bool, IdfError> {
    let text = match layer {
        IdfLayer::LYR_TOP => b"TOP".as_slice(),
        IdfLayer::LYR_BOTTOM => b"BOTTOM",
        IdfLayer::LYR_BOTH => b"BOTH",
        IdfLayer::LYR_INNER => b"INNER",
        IdfLayer::LYR_ALL => b"ALL",
        _ => {
            return Err(crate::source_sites::error(
                "helpers",
                236,
                Some(format!("invalid IDF layer: {}", layer.0).as_bytes()),
            ))
        }
    };
    stream.bytes(text)?;
    Ok(!stream.fail())
}
pub fn get_placement_string(value: IdfPlacement) -> Result<Vec<u8>, IdfError> {
    Ok(match value {
        IdfPlacement::PS_UNPLACED => b"UNPLACED".to_vec(),
        IdfPlacement::PS_PLACED => b"PLACED".to_vec(),
        IdfPlacement::PS_MCAD => b"MCAD".to_vec(),
        IdfPlacement::PS_ECAD => b"ECAD".to_vec(),
        _ => format!("[INVALID PLACEMENT VALUE]:{}", value.0).into_bytes(),
    })
}
pub fn get_layer_string(value: IdfLayer) -> Result<Vec<u8>, IdfError> {
    Ok(match value {
        IdfLayer::LYR_TOP => b"TOP".to_vec(),
        IdfLayer::LYR_BOTTOM => b"BOTTOM".to_vec(),
        IdfLayer::LYR_BOTH => b"BOTH".to_vec(),
        IdfLayer::LYR_INNER => b"INNER".to_vec(),
        IdfLayer::LYR_ALL => b"ALL".to_vec(),
        _ => format!("[INVALID LAYER VALUE]:{}", value.0).into_bytes(),
    })
}
pub fn get_owner_string(value: KeyOwner) -> Result<Vec<u8>, IdfError> {
    Ok(match value {
        KeyOwner::UNOWNED => b"UNOWNED".to_vec(),
        KeyOwner::MCAD => b"MCAD".to_vec(),
        KeyOwner::ECAD => b"ECAD".to_vec(),
        _ => format!("UNKNOWN: {}", value.0).into_bytes(),
    })
}
