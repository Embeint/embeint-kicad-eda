// SPDX-License-Identifier: GPL-3.0-or-later
//! Request-owned nlohmann primitive host. Raw strings are bytes, never decoded
//! through Rust String; conversion to/from wxString uses the accepted serializer.
use kicad_bom_settings::BomJson;
use kicad_core_json::NlohmannJson;
use serde_json::{json, Value};
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    I64(i64),
    U64(u64),
    F64(u64),
    Str(Vec<u8>),
    Array(Vec<Json>),
    Object(BTreeMap<Vec<u8>, Json>),
}
#[derive(Clone, Debug)]
pub struct JsonError {
    pub id: u32,
    pub message: String,
}
impl Json {
    pub(crate) fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "boolean",
            Self::I64(_) | Self::U64(_) | Self::F64(_) => "number",
            Self::Str(_) => "string",
            Self::Array(_) => "array",
            Self::Object(_) => "object",
        }
    }
    pub(crate) fn error(&self, id: u32, detail: String) -> JsonError {
        JsonError {
            id,
            message: format!(
                "[json.exception.{}.{id}] {detail}",
                if id == 403 {
                    "out_of_range"
                } else {
                    "type_error"
                }
            ),
        }
    }
    pub(crate) fn type_error(&self, expected: &str) -> JsonError {
        self.error(
            302,
            format!("type must be {expected}, but is {}", self.type_name()),
        )
    }
    pub fn wire(&self) -> Value {
        match self {
            Self::Null => json!(["null"]),
            Self::Bool(v) => json!(["bool", v]),
            Self::I64(v) => json!(["i64", v]),
            Self::U64(v) => json!(["u64", v]),
            Self::F64(v) => json!(["f64", format!("{v:016x}")]),
            Self::Str(v) => json!(["str", v]),
            Self::Array(v) => json!(["array", v.iter().map(Self::wire).collect::<Vec<_>>()]),
            Self::Object(v) => json!([
                "object",
                v.iter()
                    .map(|(k, v)| json!([k, v.wire()]))
                    .collect::<Vec<_>>()
            ]),
        }
    }
}
impl NlohmannJson for Json {
    type Error = JsonError;
    fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
    fn assign_null(&mut self) {
        *self = Self::Null;
    }
    fn get_string(&self) -> Result<Vec<u8>, JsonError> {
        match self {
            Self::Str(v) => Ok(v.clone()),
            _ => Err(self.type_error("string")),
        }
    }
    fn assign_c_string(&mut self, bytes: &[u8]) -> Result<(), JsonError> {
        *self = Self::Str(bytes.to_vec());
        Ok(())
    }
}
impl BomJson for Json {
    fn at(&self, key: &str) -> Result<&Self, JsonError> {
        match self {
            Self::Object(o) => o
                .get(key.as_bytes())
                .ok_or_else(|| self.error(403, format!("key '{key}' not found"))),
            _ => Err(self.error(304, format!("cannot use at() with {}", self.type_name()))),
        }
    }
    fn value_member(&self, key: &str) -> Result<Option<&Self>, JsonError> {
        match self {
            Self::Object(o) => Ok(o.get(key.as_bytes())),
            _ => Err(self.error(306, format!("cannot use value() with {}", self.type_name()))),
        }
    }
    fn get_array(&self) -> Result<&[Self], JsonError> {
        match self {
            Self::Array(a) => Ok(a),
            _ => Err(self.type_error("array")),
        }
    }
    fn get_bool(&self) -> Result<bool, JsonError> {
        match self {
            Self::Bool(v) => Ok(*v),
            _ => Err(self.type_error("boolean")),
        }
    }
    fn bool_value(value: bool) -> Self {
        Self::Bool(value)
    }
    fn string_equals(&self, bytes: &[u8]) -> bool {
        matches!(self,Self::Str(v) if v==bytes)
    }
    fn object<const N: usize>(fields: [(&'static str, Self); N]) -> Result<Self, JsonError> {
        Ok(Self::Object(
            fields
                .into_iter()
                .map(|(k, v)| (k.as_bytes().to_vec(), v))
                .collect(),
        ))
    }
    fn array(values: Vec<Self>) -> Result<Self, JsonError> {
        Ok(Self::Array(values))
    }
}

pub struct Budget {
    pub nodes: usize,
    pub bytes: usize,
}
impl Budget {
    pub fn new() -> Self {
        Self {
            nodes: 4096,
            bytes: 32768,
        }
    }
}
fn bytes(v: &Value, max: usize, b: &mut Budget) -> Result<Vec<u8>, String> {
    let a = v
        .as_array()
        .filter(|a| a.len() <= max)
        .ok_or("invalid JSON wire bytes")?;
    b.bytes = b.bytes.checked_sub(a.len()).ok_or("JSON wire budget")?;
    a.iter()
        .map(|v| {
            v.as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .or_else(|| v.as_i64().and_then(|n| u8::try_from(n).ok()))
                .ok_or_else(|| "invalid JSON wire bytes".into())
        })
        .collect()
}
pub fn parse(v: &Value, b: &mut Budget, depth: usize) -> Result<Json, String> {
    if depth > 8 {
        return Err("JSON wire budget".into());
    }
    b.nodes = b.nodes.checked_sub(1).ok_or("JSON wire budget")?;
    let a = v.as_array().ok_or("invalid JSON wire")?;
    let tag = a
        .first()
        .and_then(Value::as_str)
        .ok_or("invalid JSON wire")?;
    if a.len() != if tag == "null" { 1 } else { 2 } {
        return Err("invalid JSON wire".into());
    }
    Ok(match tag {
        "null" => Json::Null,
        "bool" => Json::Bool(a[1].as_bool().ok_or("invalid JSON wire")?),
        "i64" => Json::I64(a[1].as_i64().ok_or("invalid JSON wire")?),
        "u64" => Json::U64(
            a[1].as_u64()
                .or_else(|| a[1].as_i64().and_then(|n| u64::try_from(n).ok()))
                .ok_or("invalid JSON wire")?,
        ),
        "f64" => {
            let s = a[1]
                .as_str()
                .filter(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or("invalid JSON wire")?;
            Json::F64(u64::from_str_radix(s, 16).map_err(|_| "invalid JSON wire")?)
        }
        "str" => Json::Str(bytes(&a[1], 1024, b)?),
        "array" => {
            let values = a[1]
                .as_array()
                .filter(|v| v.len() <= 64)
                .ok_or("invalid JSON wire")?;
            Json::Array(
                values
                    .iter()
                    .map(|v| parse(v, b, depth + 1))
                    .collect::<Result<_, _>>()?,
            )
        }
        "object" => {
            let pairs = a[1]
                .as_array()
                .filter(|v| v.len() <= 64)
                .ok_or("invalid JSON wire")?;
            let mut map = BTreeMap::new();
            for pair in pairs {
                let p = pair
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or("invalid JSON wire")?;
                let key = bytes(&p[0], 128, b)?;
                let value = parse(&p[1], b, depth + 1)?;
                map.insert(key, value);
            }
            Json::Object(map)
        }
        _ => return Err("invalid JSON wire".into()),
    })
}
