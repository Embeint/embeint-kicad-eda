// SPDX-License-Identifier: GPL-3.0-or-later
//! Additional nlohmann/wx primitives on the existing request-owned raw JSON host.
use crate::host_json::{Json, JsonError};
use kicad_core_json::SerializerError;
use kicad_io::easyeda::EasyedaJson;
use kicad_io::easyedapro::EasyedaProJson;
use kicad_map_helpers::wx_string::WxString;

impl Default for crate::host_json::Budget {
    fn default() -> Self {
        Self::new()
    }
}
fn type_name(v: &Json) -> &'static str {
    match v {
        Json::Null => "null",
        Json::Bool(_) => "boolean",
        Json::I64(_) | Json::U64(_) | Json::F64(_) => "number",
        Json::Str(_) => "string",
        Json::Array(_) => "array",
        Json::Object(_) => "object",
    }
}
fn error(_v: &Json, id: u32, message: String) -> JsonError {
    JsonError {
        id,
        message: format!(
            "[json.exception.{}.{id}] {message}",
            if (400..500).contains(&id) {
                "out_of_range"
            } else {
                "type_error"
            }
        ),
    }
}
impl EasyedaProJson for Json {
    fn locale_string(bytes: &[u8]) -> Result<WxString, SerializerError<JsonError>> {
        crate::easyeda::bytes_text(bytes)
    }
    fn at_index(&self, index: usize) -> Result<&Self, JsonError> {
        match self {
            Self::Array(v) => v
                .get(index)
                .ok_or_else(|| error(self, 401, format!("array index {index} is out of range"))),
            _ => Err(error(
                self,
                304,
                format!("cannot use at() with {}", type_name(self)),
            )),
        }
    }
    fn value_member(&self, key: &str) -> Result<Option<&Self>, JsonError> {
        match self {
            Self::Object(v) => Ok(v.get(key.as_bytes())),
            _ => Err(error(
                self,
                306,
                format!("cannot use value() with {}", type_name(self)),
            )),
        }
    }
    fn is_boolean(&self) -> bool {
        matches!(self, Self::Bool(_))
    }
    fn is_integer(&self) -> bool {
        matches!(self, Self::I64(_) | Self::U64(_))
    }
    fn get_bool(&self) -> Result<bool, JsonError> {
        match self {
            Self::Bool(b) => Ok(*b),
            _ => Err(error(
                self,
                302,
                format!("type must be boolean, but is {}", type_name(self)),
            )),
        }
    }
    fn get_int(&self) -> Result<i32, JsonError> {
        if let Self::Bool(b) = self {
            return Ok(i32::from(*b));
        }
        self.get_i32()
    }
    fn append_i32(text: &mut WxString, value: i32) -> Result<(), SerializerError<JsonError>> {
        let s = value.to_string();
        let mut units = Vec::new();
        units
            .try_reserve(text.units().len() + s.len())
            .map_err(|_| SerializerError::Alloc {
                upstream: "wxString",
            })?;
        units.extend_from_slice(text.units());
        units.extend(s.bytes().map(i32::from));
        *text = WxString::from_units(&units)?;
        Ok(())
    }
}
