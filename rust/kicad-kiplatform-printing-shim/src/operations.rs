// SPDX-License-Identifier: GPL-3.0-or-later
//! Operation decoding for the shim. Validation order and messages match the C++ adapter
//! exactly; only validation, conversion and calls into the port live here.

use kicad_kiplatform::printing::{
    print_result_to_string, PrintResult, PrintingPlatform, Untranslated, PRINTING_TRACE,
};
use kicad_map_helpers::{WChar, WxString};
use serde_json::{json, Value};

use crate::host::{RecordingPrinting, RecordingTranslations};

/// Largest number of `wchar_t` units in one string.
pub const MAX_UNITS: usize = 4096;
/// Largest number of bytes in one byte field.
pub const MAX_BYTES: usize = 4096;

/// Why a request produced no result: a refused input (`invalid_input`) or a failure of the
/// adapter itself (`execution_error`, the C++ adapter's `std::logic_error`).
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Input(String),
    Execution(String),
}

pub type Result<T> = core::result::Result<T, Refusal>;

fn refuse<T>(message: impl Into<String>) -> Result<T> {
    Err(Refusal::Input(message.into()))
}

fn execution(message: impl core::fmt::Debug) -> Refusal {
    Refusal::Execution(format!("{message:?}"))
}

fn check_keys(input: &Value, fields: &[&str]) -> Result<()> {
    let ok = input.as_object().is_some_and(|object| {
        object.len() == fields.len() && fields.iter().all(|f| object.contains_key(*f))
    });
    if ok {
        Ok(())
    } else {
        refuse("unexpected or missing field")
    }
}

/// A member whose presence `check_keys` has established.
fn member<'a>(input: &'a Value, name: &str) -> Result<&'a Value> {
    input
        .get(name)
        .ok_or_else(|| Refusal::Input("unexpected or missing field".into()))
}

fn read_text<'a>(input: &'a Value, name: &str) -> Result<&'a str> {
    input
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| Refusal::Input(format!("expected string: {name}")))
}

/// An int32; like nlohmann, `-0` is a signed zero and accepted.
fn read_i32(value: &Value, name: &str) -> Result<i32> {
    let refused = || Refusal::Input(format!("integer out of range: {name}"));
    if let Some(number) = value.as_u64() {
        return i32::try_from(number).map_err(|_| refused());
    }
    value
        .as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(refused)
}

fn read_units(value: &Value, name: &str) -> Result<Vec<WChar>> {
    let array = value
        .as_array()
        .ok_or_else(|| Refusal::Input(format!("expected array: {name}")))?;
    if array.len() > MAX_UNITS {
        return refuse(format!("too many entries: {name}"));
    }
    array.iter().map(|unit| read_i32(unit, name)).collect()
}

fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// Bytes as lower-case, even-length hex.
fn read_bytes(value: &Value, name: &str) -> Result<Vec<u8>> {
    let invalid = || Refusal::Input(format!("invalid hex: {name}"));
    let text = value.as_str().ok_or_else(invalid)?.as_bytes();
    if text.len() % 2 != 0 || text.len() > 2 * MAX_BYTES || text.iter().any(|c| digit(*c).is_none())
    {
        return Err(invalid());
    }
    text.chunks_exact(2)
        .map(|pair| match pair {
            [high, low] => Some((digit(*high)? << 4) | digit(*low)?),
            _ => None,
        })
        .collect::<Option<Vec<u8>>>()
        .ok_or_else(invalid)
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}

fn units(text: &WxString) -> Value {
    Value::from(text.units().to_vec())
}

fn constants() -> Value {
    let results: Vec<Value> = PrintResult::ENUMERATORS
        .iter()
        .map(|(name, value)| json!([name, value.value()]))
        .collect();
    json!({"print_result": results, "printing_trace": PRINTING_TRACE})
}

fn to_string(input: &Value) -> Result<Value> {
    check_keys(input, &["op", "result"])?;
    let result = read_i32(member(input, "result")?, "result")?;
    let value = print_result_to_string(PrintResult::from_value(result), &mut Untranslated)
        .map_err(execution)?;
    Ok(json!({"value": units(&value)}))
}

fn to_string_translated(input: &Value) -> Result<Value> {
    check_keys(input, &["op", "result", "translation"])?;
    let result = read_i32(member(input, "result")?, "result")?;
    let translation = read_units(member(input, "translation")?, "translation")?;
    let mut host =
        RecordingTranslations::new(WxString::from_units(&translation).map_err(execution)?);
    let value =
        print_result_to_string(PrintResult::from_value(result), &mut host).map_err(execution)?;
    Ok(json!({"msgids": host.msgids, "value": units(&value)}))
}

fn print_pdf(input: &Value) -> Result<Value> {
    let explicit = input.get("current_page").is_some();
    if explicit {
        check_keys(input, &["op", "file", "current_page", "returned"])?;
    } else {
        check_keys(input, &["op", "file", "returned"])?;
    }
    let file = read_bytes(member(input, "file")?, "file")?;
    let current_page = if explicit {
        read_i32(member(input, "current_page")?, "current_page")?
    } else {
        0
    };
    let returned = read_i32(member(input, "returned")?, "returned")?;
    let mut host = RecordingPrinting::new(PrintResult::from_value(returned));
    let result = if explicit {
        host.print_pdf(&file, current_page)
    } else {
        host.print_pdf_without_current_page(&file)
    }
    .map_err(execution)?;
    Ok(json!({
        "calls": host.calls,
        "current_page": host.current_page,
        "file": hex(&host.file),
        "returned": result.value(),
    }))
}

/// Run one request's `input`.
pub fn run(input: &Value) -> Result<Value> {
    match read_text(input, "op")? {
        "constants" => {
            check_keys(input, &["op"])?;
            Ok(constants())
        }
        "to_string" => to_string(input),
        "to_string_translated" => to_string_translated(input),
        "print_pdf" => print_pdf(input),
        _ => refuse("unknown operation"),
    }
}
