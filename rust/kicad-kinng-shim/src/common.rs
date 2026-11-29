// SPDX-License-Identifier: GPL-3.0-or-later
//! Request decoding shared by the operations. Validation order and messages match the C++
//! adapter exactly.

use serde_json::Value;

/// Largest number of bytes in one byte field.
pub const MAX_BYTES: usize = 4096;
/// Largest number of steps in one request.
pub const MAX_STEPS: usize = 64;
/// Callback targets are tagged 0..=MAX_TAG.
pub const MAX_TAG: u64 = 7;

/// Why a request produced no result: a refused input (`invalid_input`) or a failure of the
/// adapter itself (`execution_error`).
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Input(String),
    Execution(String),
}

pub type Result<T> = core::result::Result<T, Refusal>;

pub fn refuse<T>(message: impl Into<String>) -> Result<T> {
    Err(Refusal::Input(message.into()))
}

/// `input` is an object with exactly `fields`.
pub fn check_keys(input: &Value, fields: &[&str]) -> Result<()> {
    let ok = input.as_object().is_some_and(|object| {
        object.len() == fields.len() && fields.iter().all(|f| object.contains_key(*f))
    });
    if ok {
        Ok(())
    } else {
        refuse("unexpected or missing field")
    }
}

/// The member `name`, whose presence `check_keys` established.
pub fn member<'a>(input: &'a Value, name: &str) -> Result<&'a Value> {
    input
        .get(name)
        .ok_or_else(|| Refusal::Input("unexpected or missing field".into()))
}

/// Lower-case, even-length hex of at most `MAX_BYTES` bytes.
pub fn read_bytes(value: &Value, name: &str) -> Result<Vec<u8>> {
    let refused = || Refusal::Input(format!("invalid bytes: {name}"));
    let text = value.as_str().ok_or_else(refused)?;
    if text.len() % 2 != 0 || text.len() > 2 * MAX_BYTES {
        return Err(refused());
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    text.as_bytes()
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => Some((digit(*high)? << 4) | digit(*low)?),
            _ => None,
        })
        .collect::<Option<Vec<u8>>>()
        .ok_or_else(refused)
}

/// Lower-case hex of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}

/// A JSON integer in `[min, max]`; like nlohmann, `-0` is an integer zero.
pub fn read_integer(value: &Value, min: i64, max: i64, message: &str) -> Result<i64> {
    let refused = || Refusal::Input(message.into());
    let number = value.as_number().ok_or_else(refused)?;
    if let Some(n) = number.as_u64() {
        return i64::try_from(n)
            .ok()
            .filter(|n| *n >= min && *n <= max)
            .ok_or_else(refused);
    }
    number
        .as_i64()
        .filter(|n| *n >= min && *n <= max)
        .ok_or_else(refused)
}

/// A JSON integer in `[0, u64::MAX]` (a `size_t` on the reference target); like nlohmann,
/// `-0` is an integer zero.
pub fn read_u64(value: &Value, message: &str) -> Result<u64> {
    let refused = || Refusal::Input(message.into());
    let number = value.as_number().ok_or_else(refused)?;
    if let Some(n) = number.as_u64() {
        return Ok(n);
    }
    match number.as_i64() {
        Some(0) => Ok(0),
        _ => Err(refused()),
    }
}

/// The step list: an array of at most `MAX_STEPS` entries.
pub fn read_steps(value: &Value) -> Result<&Vec<Value>> {
    value
        .as_array()
        .filter(|steps| steps.len() <= MAX_STEPS)
        .ok_or_else(|| Refusal::Input("invalid steps".into()))
}

/// A callback target: `null` (an empty function) or a tag in `0..=MAX_TAG`.
pub fn read_tag(value: &Value) -> Result<Option<u8>> {
    if value.is_null() {
        return Ok(None);
    }
    let tag = read_integer(value, 0, MAX_TAG as i64, "invalid tag")?;
    u8::try_from(tag)
        .map(Some)
        .map_err(|_| Refusal::Input("invalid tag".into()))
}
