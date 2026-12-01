// SPDX-License-Identifier: GPL-3.0-or-later
//! The host `nlohmann::json` of the shim: the vendored library's value model (null, booleans,
//! signed and unsigned integers, strings, arrays, objects ordered by key as `std::map`) and the
//! operations `JSON_SETTINGS_INTERNALS` calls, modelled from the pinned
//! `thirdparty/nlohmann_json/nlohmann/json.hpp` (v3.11.3, `JSON_DIAGNOSTICS` 0):
//! `json_pointer::split`, `get_unchecked`, `get_checked` and `array_index`, with their exception
//! ids and `what()` texts.

use std::collections::BTreeMap;

use kicad_include_settings::json_settings_internals::{JsonFrom, JsonGet, NlohmannJson};
use kicad_include_settings::{Error, Result};
use serde_json::{Map, Value};

/// An `nlohmann::json` value without floating-point numbers (requests never carry them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    /// `number_integer` (a negative request integer).
    Int(i64),
    /// `number_unsigned` (a non-negative request integer).
    UInt(u64),
    Str(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

/// `json_pointer`: its unescaped reference tokens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointer(pub Vec<String>);

impl Pointer {
    /// `json_pointer( s )` of a string already checked by the shim (empty, or starting with '/'
    /// with every '~' followed by '0' or '1'): `split` and `unescape` (`~1` then `~0`).
    pub fn parse(text: &str) -> Self {
        if text.is_empty() {
            return Self(Vec::new());
        }
        Self(
            text.get(1..)
                .unwrap_or_default()
                .split('/')
                .map(|token| token.replace("~1", "/").replace("~0", "~"))
                .collect(),
        )
    }
}

fn parse_error(id: i32, message: &str) -> Error {
    Error::Json {
        id,
        what: format!("[json.exception.parse_error.{id}] parse error: {message}"),
    }
}

fn out_of_range(id: i32, message: &str) -> Error {
    Error::Json {
        id,
        what: format!("[json.exception.out_of_range.{id}] {message}"),
    }
}

fn unresolved(token: &str) -> Error {
    out_of_range(404, &format!("unresolved reference token '{token}'"))
}

/// `json_pointer::array_index( s )`. `strtoull` accepts only a whole run of decimal digits here:
/// a longer token starts with 1 to 9, so no sign or space precedes its digits; tokens of three or
/// more digits never reach the library (the shim's limit), so the value cannot overflow.
fn array_index(token: &str) -> Result<usize> {
    let bytes = token.as_bytes();
    if bytes.len() > 1 && bytes.first() == Some(&b'0') {
        return Err(parse_error(
            106,
            &format!("array index '{token}' must not begin with '0'"),
        ));
    }
    if bytes.len() > 1 && !matches!(bytes.first(), Some(b'1'..=b'9')) {
        return Err(parse_error(
            109,
            &format!("array index '{token}' is not a number"),
        ));
    }
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(unresolved(token));
    }
    token.parse::<usize>().map_err(|_| unresolved(token))
}

impl NlohmannJson for Json {
    type Pointer = Pointer;

    fn null() -> Self {
        Json::Null
    }

    fn root_pointer() -> Pointer {
        Pointer(Vec::new())
    }

    /// `get_unchecked`: `null` becomes an array for an all-digit token (or `-`) and an object
    /// otherwise; objects gain missing members, arrays grow with `null`s; any other value throws
    /// `out_of_range.404`. Changes made before a throw stay.
    fn index_pointer_mut(&mut self, pointer: &Pointer) -> Result<&mut Self> {
        let mut current = self;
        for token in &pointer.0 {
            if matches!(current, Json::Null) {
                let digits = token.bytes().all(|b| b.is_ascii_digit());
                *current = if digits || token == "-" {
                    Json::Array(Vec::new())
                } else {
                    Json::Object(BTreeMap::new())
                };
            }
            current = match current {
                Json::Object(members) => members.entry(token.clone()).or_insert(Json::Null),
                Json::Array(items) => {
                    let index = if token == "-" {
                        items.len()
                    } else {
                        array_index(token)?
                    };
                    if index >= items.len() {
                        let grow = index + 1 - items.len();
                        items.try_reserve_exact(grow).map_err(|_| Error::Alloc)?;
                        items.resize(index + 1, Json::Null);
                    }
                    items.get_mut(index).ok_or(Error::Alloc)?
                }
                _ => return Err(unresolved(token)),
            };
        }
        Ok(current)
    }

    /// The const `get_unchecked`. Only the empty pointer reaches it in this unit; a missing
    /// member or element would be a failed `JSON_ASSERT` (undefined), refused here.
    fn index_pointer(&self, pointer: &Pointer) -> Result<&Self> {
        let mut current = self;
        for token in &pointer.0 {
            current = match current {
                Json::Object(members) => members
                    .get(token)
                    .ok_or(Error::Undefined("const subscript of a missing member"))?,
                Json::Array(items) => {
                    if token == "-" {
                        return Err(out_of_range(
                            402,
                            &format!("array index '-' ({}) is out of range", items.len()),
                        ));
                    }
                    let index = array_index(token)?;
                    items
                        .get(index)
                        .ok_or(Error::Undefined("const subscript past the end"))?
                }
                _ => return Err(unresolved(token)),
            };
        }
        Ok(current)
    }

    fn at_pointer_mut(&mut self, pointer: &Pointer) -> Result<&mut Self> {
        let mut current = self;
        for token in &pointer.0 {
            current = match current {
                Json::Object(members) => members
                    .get_mut(token)
                    .ok_or_else(|| out_of_range(403, &format!("key '{token}' not found")))?,
                Json::Array(items) => {
                    if token == "-" {
                        return Err(out_of_range(
                            402,
                            &format!("array index '-' ({}) is out of range", items.len()),
                        ));
                    }
                    let index = array_index(token)?;
                    items.get_mut(index).ok_or_else(|| {
                        out_of_range(401, &format!("array index {index} is out of range"))
                    })?
                }
                _ => return Err(unresolved(token)),
            };
        }
        Ok(current)
    }

    fn at_pointer(&self, pointer: &Pointer) -> Result<&Self> {
        let mut current = self;
        for token in &pointer.0 {
            current = match current {
                Json::Object(members) => members
                    .get(token)
                    .ok_or_else(|| out_of_range(403, &format!("key '{token}' not found")))?,
                Json::Array(items) => {
                    if token == "-" {
                        return Err(out_of_range(
                            402,
                            &format!("array index '-' ({}) is out of range", items.len()),
                        ));
                    }
                    let index = array_index(token)?;
                    items.get(index).ok_or_else(|| {
                        out_of_range(401, &format!("array index {index} is out of range"))
                    })?
                }
                _ => return Err(unresolved(token)),
            };
        }
        Ok(current)
    }

    fn try_clone(&self) -> Result<Self> {
        Ok(self.clone())
    }
}

impl JsonFrom<i32> for Json {
    fn json_from(value: i32) -> Result<Self> {
        Ok(match u64::try_from(value) {
            Ok(unsigned) => Json::UInt(unsigned),
            Err(_) => Json::Int(i64::from(value)),
        })
    }
}

impl JsonFrom<bool> for Json {
    fn json_from(value: bool) -> Result<Self> {
        Ok(Json::Bool(value))
    }
}

impl JsonFrom<String> for Json {
    fn json_from(value: String) -> Result<Self> {
        Ok(Json::Str(value))
    }
}

impl Json {
    /// `basic_json::type_name()`: the name the library's exception texts give a value's type.
    pub fn type_name(&self) -> &'static str {
        match self {
            Json::Null => "null",
            Json::Bool(_) => "boolean",
            Json::Int(_) | Json::UInt(_) => "number",
            Json::Str(_) => "string",
            Json::Array(_) => "array",
            Json::Object(_) => "object",
        }
    }
}

/// `JSON_THROW( type_error::create( 302, concat( "type must be ", name, ", but is ",
/// j.type_name() ), &j ) )`: the complete `what()` text, source type included.
fn type_error(name: &str, json: &Json) -> Error {
    Error::Json {
        id: 302,
        what: format!(
            "[json.exception.type_error.302] type must be {name}, but is {}",
            json.type_name()
        ),
    }
}

impl JsonGet<i32> for Json {
    fn json_get(&self) -> Result<i32> {
        // get<int>() is static_cast<int> of the stored number_integer, number_unsigned or
        // boolean: an integral conversion, modular (mod 2^32) since C++20, applied directly to
        // the stored type with no intermediate.
        Ok(match self {
            Json::Int(v) => *v as i32,
            Json::UInt(v) => *v as i32,
            Json::Bool(v) => i32::from(*v),
            _ => return Err(type_error("number", self)),
        })
    }
}

impl JsonGet<bool> for Json {
    fn json_get(&self) -> Result<bool> {
        match self {
            Json::Bool(v) => Ok(*v),
            _ => Err(type_error("boolean", self)),
        }
    }
}

impl JsonGet<String> for Json {
    fn json_get(&self) -> Result<String> {
        match self {
            Json::Str(v) => Ok(v.clone()),
            _ => Err(type_error("string", self)),
        }
    }
}

/// Request bounds, identical in the C++ adapter.
const MAX_JSON_DEPTH: usize = 8;
const MAX_JSON_VALUES: usize = 64;
const MAX_JSON_TEXT: usize = 64;

/// A request document: no floating-point numbers, at most depth 8, 64 values and 64-byte texts.
pub fn read_json(value: &Value) -> std::result::Result<Json, String> {
    let mut count = 0;
    convert(value, 0, &mut count)
}

fn convert(value: &Value, depth: usize, count: &mut usize) -> std::result::Result<Json, String> {
    let message = || "expected json".to_string();
    *count += 1;
    if depth > MAX_JSON_DEPTH || *count > MAX_JSON_VALUES {
        return Err(message());
    }
    Ok(match value {
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(*b),
        Value::Number(n) => {
            if let Some(u) = n.as_u64() {
                Json::UInt(u)
            } else if let Some(i) = n.as_i64() {
                if i >= 0 {
                    Json::UInt(i.unsigned_abs())
                } else {
                    Json::Int(i)
                }
            } else {
                return Err(message());
            }
        }
        Value::String(s) => {
            if s.len() > MAX_JSON_TEXT {
                return Err(message());
            }
            Json::Str(s.clone())
        }
        Value::Array(items) => {
            let mut out = Vec::new();
            for item in items {
                out.push(convert(item, depth + 1, count)?);
            }
            Json::Array(out)
        }
        Value::Object(members) => {
            let mut out = BTreeMap::new();
            for (key, item) in members {
                if key.len() > MAX_JSON_TEXT {
                    return Err(message());
                }
                out.insert(key.clone(), convert(item, depth + 1, count)?);
            }
            Json::Object(out)
        }
    })
}

/// The protocol value of a document (objects in key order, as `std::map` dumps them).
pub fn json_value(value: &Json) -> Value {
    match value {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::Int(i) => Value::from(*i),
        Json::UInt(u) => Value::from(*u),
        Json::Str(s) => Value::String(s.clone()),
        Json::Array(items) => Value::Array(items.iter().map(json_value).collect()),
        Json::Object(members) => {
            let mut out = Map::new();
            for (key, item) in members {
                out.insert(key.clone(), json_value(item));
            }
            Value::Object(out)
        }
    }
}
