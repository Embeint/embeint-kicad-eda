// SPDX-License-Identifier: GPL-3.0-or-later AND BSD-3-Clause
// Derived from rapidcsv 8.87, Copyright (C) 2017-2025 Kristofer Berggren.
// See RAPIDCSV-LICENSE.BSD3 for the complete retained notice and disclaimer.
//! The exact rapidcsv option subset reached by AutoDecodeCSV: labels (-1,-1),
//! trim=true, autoquote=true, quoted line breaks=true, skip empty/comment lines,
//! comment '#', and a comma or tab separator. This is a compatibility port of
//! ParseCsv/Trim/Unquote; it is not the behavior of an unrelated CSV parser.
//! HAS_CODECVT is not defined by csv.cpp or the pinned rapidcsv CMake target.
use crate::common_io::{reserve, Result};
use alloc::vec::Vec;

fn whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 11 | 12)
}
fn finish_cell(cell: &[u8]) -> Result<Vec<u8>> {
    let start = cell
        .iter()
        .position(|&b| !whitespace(b))
        .unwrap_or(cell.len());
    let end = cell
        .iter()
        .rposition(|&b| !whitespace(b))
        .map_or(start, |i| i + 1);
    let trimmed = cell.get(start..end).unwrap_or_default();
    let quoted =
        trimmed.len() >= 2 && trimmed.first() == Some(&b'"') && trimmed.last() == Some(&b'"');
    let trimmed = if quoted {
        trimmed.get(1..trimmed.len() - 1).unwrap_or_default()
    } else {
        trimmed
    };
    let mut out = Vec::new();
    reserve(&mut out, trimmed.len())?;
    let mut i = 0;
    while let Some(&byte) = trimmed.get(i) {
        out.push(byte);
        i += 1;
        if quoted && byte == b'"' && trimmed.get(i) == Some(&b'"') {
            i += 1;
        }
    }
    Ok(out)
}
fn cell(row: &mut Vec<Vec<u8>>, text: &mut Vec<u8>) -> Result<()> {
    let value = finish_cell(text)?;
    reserve(row, 1)?;
    row.push(value);
    text.clear();
    Ok(())
}
fn row(rows: &mut Vec<Vec<Vec<u8>>>, row: &mut Vec<Vec<u8>>, text: &mut Vec<u8>) -> Result<()> {
    cell(row, text)?;
    if row.first().and_then(|c| c.first()) != Some(&b'#') {
        reserve(rows, 1)?;
        rows.push(core::mem::take(row));
    } else {
        row.clear();
    }
    Ok(())
}
pub(crate) fn parse(bytes: &[u8], delimiter: u8) -> Result<Vec<Vec<Vec<u8>>>> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let mut rows = Vec::new();
    let mut current = Vec::new();
    let mut text = Vec::new();
    let mut quoted = false;
    for &byte in bytes {
        if byte == b'"' {
            // rapidcsv toggles on any quote if the cell starts with a quote,
            // or if everything before its first quote is whitespace.
            let first_quote = text.iter().position(|&b| b == b'"').unwrap_or(text.len());
            if text.is_empty()
                || text.first() == Some(&b'"')
                || text
                    .get(..first_quote)
                    .unwrap_or_default()
                    .iter()
                    .all(|&b| whitespace(b))
            {
                quoted = !quoted;
            }
            reserve(&mut text, 1)?;
            text.push(byte);
        } else if byte == delimiter && !quoted {
            cell(&mut current, &mut text)?;
        } else if byte == b'\r' && !quoted {
            // Bare CR is discarded, not a row terminator.
        } else if byte == b'\n' && !quoted {
            if !current.is_empty() || !text.is_empty() {
                row(&mut rows, &mut current, &mut text)?;
                quoted = false;
            }
        } else {
            reserve(&mut text, 1)?;
            text.push(byte);
        }
    }
    if !current.is_empty() || !text.is_empty() {
        row(&mut rows, &mut current, &mut text)?;
    }
    Ok(rows)
}
