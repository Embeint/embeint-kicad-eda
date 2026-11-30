// SPDX-License-Identifier: GPL-3.0-or-later
//! The `json_serializers.h` requests over a model of the `nlohmann::json` values they touch.
//!
//! [`Nj`] is the harness's model of an `nlohmann::json` (its `value_t` kinds, an object as the
//! `std::map` it is, keyed by bytes in `std::string` order) and of the library operations the
//! serializers call: `is_null`, `get<std::string>` (with nlohmann 3.11.3's `type_error.302`),
//! assignment from `nullptr`, from a C string, from a `std::string` and from a `bool`, and
//! `get<bool>`. Those are the library's, so the shim supplies them as the host; the header's own
//! bodies are `kicad_core_json`'s.

use std::collections::BTreeMap;

use kicad_core_json::{char_traits, AdlSerializer, NlohmannJson, SerializerError, WxUniChar};
use kicad_font::wx_conv::OnAssert;
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Value};

use crate::utf8_ops::wide_of;
use crate::{
    bits, check_keys, field, hex_bytes, integer_in, narrow, read_double, read_hex, read_int,
    read_text, read_u64, Assertions, Error, Res,
};

/// An `nlohmann::json` value.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Nj {
    #[default]
    Null,
    Boolean(bool),
    Integer(i64),
    Unsigned(u64),
    Float(f64),
    Str(Vec<u8>),
    Binary(Vec<u8>),
    Array(Vec<Nj>),
    Object(BTreeMap<Vec<u8>, Nj>),
}

/// An nlohmann exception: its id and `what()`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NjError {
    id: i32,
    what: String,
}

impl Nj {
    /// `type_name()`.
    fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Object(_) => "object",
            Self::Array(_) => "array",
            Self::Str(_) => "string",
            Self::Boolean(_) => "boolean",
            Self::Binary(_) => "binary",
            Self::Integer(_) | Self::Unsigned(_) | Self::Float(_) => "number",
        }
    }

    fn type_error(&self, expected: &str) -> NjError {
        NjError {
            id: 302,
            what: format!(
                "[json.exception.type_error.302] type must be {expected}, but is {}",
                self.type_name()
            ),
        }
    }
}

impl NlohmannJson for Nj {
    type Error = NjError;

    fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    fn assign_null(&mut self) {
        *self = Self::Null;
    }

    fn get_string(&self) -> Result<Vec<u8>, NjError> {
        match self {
            Self::Str(bytes) => Ok(bytes.clone()),
            other => Err(other.type_error("string")),
        }
    }

    fn assign_c_string(&mut self, bytes: &[u8]) -> Result<(), NjError> {
        *self = Self::Str(bytes.to_vec());
        Ok(())
    }
}

/// nlohmann's own serializer for `std::string`.
impl AdlSerializer<Nj> for Vec<u8> {
    fn to_json(
        j: &mut Nj,
        value: &Self,
        _: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<NjError>> {
        *j = Nj::Str(value.clone());
        Ok(())
    }

    fn from_json(j: &Nj, value: &mut Self) -> Result<(), SerializerError<NjError>> {
        *value = j.get_string().map_err(SerializerError::Json)?;
        Ok(())
    }
}

/// nlohmann's own serializer for `bool`.
impl AdlSerializer<Nj> for bool {
    fn to_json(
        j: &mut Nj,
        value: &Self,
        _: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<NjError>> {
        *j = Nj::Boolean(*value);
        Ok(())
    }

    fn from_json(j: &Nj, value: &mut Self) -> Result<(), SerializerError<NjError>> {
        match j {
            Nj::Boolean(b) => {
                *value = *b;
                Ok(())
            }
            other => Err(SerializerError::Json(other.type_error("boolean"))),
        }
    }
}

/// The typed tree of the C++ adapter's `readTree`.
fn read_tree(node: &Value, depth: u32) -> Res<Nj> {
    if depth > 32 {
        return Err("JSON tree too deep".into());
    }
    let invalid = || Error::from("invalid JSON tree");
    let array = node
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or_else(invalid)?;
    let tag = array.first().and_then(Value::as_str).ok_or_else(invalid)?;
    if tag == "null" && array.len() == 1 {
        return Ok(Nj::Null);
    }
    let [_, value] = &array[..] else {
        return Err(invalid());
    };
    match tag {
        "boolean" if value.is_boolean() => Ok(Nj::Boolean(value.as_bool().unwrap_or(false))),
        "integer" => Ok(Nj::Integer(narrow(integer_in(
            value,
            i64::MIN.into(),
            i64::MAX.into(),
            "integer",
        )?)?)),
        "unsigned" => Ok(Nj::Unsigned(read_u64(value, "unsigned")?)),
        "float" => Ok(Nj::Float(read_double(value, "float")?)),
        "string" => Ok(Nj::Str(read_hex(value, "string")?)),
        "binary" => Ok(Nj::Binary(read_hex(value, "binary")?)),
        "array" => match value.as_array().filter(|a| a.len() <= 64) {
            Some(elements) => Ok(Nj::Array(
                elements
                    .iter()
                    .map(|e| read_tree(e, depth + 1))
                    .collect::<Res<_>>()?,
            )),
            None => Err(invalid()),
        },
        "object" => match value.as_array().filter(|a| a.len() <= 64) {
            Some(members) => {
                let mut out = BTreeMap::new();
                for member in members {
                    let [key, element] = member.as_array().map(Vec::as_slice).unwrap_or_default()
                    else {
                        return Err(invalid());
                    };
                    let key = read_hex(key, "key")?;
                    if out.contains_key(&key) {
                        return Err("duplicate key".into());
                    }
                    out.insert(key, read_tree(element, depth + 1)?);
                }
                Ok(Nj::Object(out))
            }
            None => Err(invalid()),
        },
        _ => Err(invalid()),
    }
}

fn write_tree(value: &Nj) -> Value {
    match value {
        Nj::Null => json!(["null"]),
        Nj::Boolean(b) => json!(["boolean", b]),
        Nj::Integer(i) => json!(["integer", i]),
        Nj::Unsigned(u) => json!(["unsigned", u]),
        Nj::Float(f) => json!(["float", bits(*f)]),
        Nj::Str(bytes) => json!(["string", hex_bytes(bytes)]),
        Nj::Binary(bytes) => json!(["binary", hex_bytes(bytes)]),
        Nj::Array(elements) => {
            json!(["array", elements.iter().map(write_tree).collect::<Vec<_>>()])
        }
        Nj::Object(members) => json!([
            "object",
            members
                .iter()
                .map(|(k, v)| json!([hex_bytes(k), write_tree(v)]))
                .collect::<Vec<_>>()
        ]),
    }
}

fn wx_of(units: &Value) -> Res<WxString> {
    WxString::from_units(&wide_of(units)?).map_err(|_| "allocation failed".into())
}

fn units_of(text: &WxString) -> Value {
    json!(text.units())
}

fn serializer_error(error: SerializerError<NjError>) -> Result<NjError, Error> {
    match error {
        SerializerError::Json(e) => Ok(e),
        SerializerError::Unported { upstream, unit } => Err(Error::Unported { upstream, unit }),
        SerializerError::Undefined { reason, .. } => {
            Err(Error::Invalid(format!("undefined: {reason}")))
        }
        SerializerError::Alloc { upstream } => {
            Err(Error::Invalid(format!("allocation failed: {upstream}")))
        }
    }
}

/// A value type of the optional cases, with the adapter's request/reply encoding.
trait Typed: AdlSerializer<Nj> + Default {
    fn decode(value: &Value) -> Res<Self>;
    fn encode(&self) -> Value;
}

impl Typed for Option<WxString> {
    fn decode(value: &Value) -> Res<Self> {
        Ok(if value.is_null() {
            None
        } else {
            Some(wx_of(value)?)
        })
    }
    fn encode(&self) -> Value {
        self.as_ref().map_or(Value::Null, units_of)
    }
}

impl Typed for Option<Vec<u8>> {
    fn decode(value: &Value) -> Res<Self> {
        Ok(if value.is_null() {
            None
        } else {
            Some(read_hex(value, "value")?)
        })
    }
    fn encode(&self) -> Value {
        self.as_ref().map_or(Value::Null, |b| json!(hex_bytes(b)))
    }
}

impl Typed for Option<bool> {
    fn decode(value: &Value) -> Res<Self> {
        if !value.is_null() && !value.is_boolean() {
            return Err("expected boolean: value".into());
        }
        Ok(value.as_bool())
    }
    fn encode(&self) -> Value {
        self.map_or(Value::Null, Value::Bool)
    }
}

impl Typed for Option<Option<WxString>> {
    fn decode(value: &Value) -> Res<Self> {
        if value.is_null() {
            return Ok(None);
        }
        check_keys(value, &["inner"])?;
        Ok(Some(<Option<WxString>>::decode(field(value, "inner")?)?))
    }
    fn encode(&self) -> Value {
        match self {
            None => Value::Null,
            Some(inner) => json!({"inner": inner.encode()}),
        }
    }
}

fn optional_to_json<T: Typed>(input: &Value, host: &Assertions) -> Res<Value> {
    let value = T::decode(field(input, "value")?)?;
    let mut j = read_tree(field(input, "initial")?, 0)?;
    let mut on_assert = |at: &kicad_font::wx_conv::WxAssert| host.on_font_assert(at);
    if let Err(error) = T::to_json(&mut j, &value, &mut on_assert) {
        let thrown = serializer_error(error)?;
        return Err(Error::Invalid(format!(
            "unexpected exception: {}",
            thrown.what
        )));
    }
    Ok(json!({"json": write_tree(&j)}))
}

fn optional_from_json<T: Typed>(input: &Value) -> Res<Value> {
    let mut value = T::decode(field(input, "initial")?)?;
    let j = read_tree(field(input, "json")?, 0)?;
    let mut result = serde_json::Map::new();
    if let Err(error) = T::from_json(&j, &mut value) {
        let thrown = serializer_error(error)?;
        result.insert(
            "exception".into(),
            json!({"id": thrown.id, "what": thrown.what}),
        );
    }
    result.insert("value".into(), value.encode());
    Ok(Value::Object(result))
}

pub(crate) fn run(op: &str, input: &Value, host: &Assertions) -> Res<Value> {
    match op {
        "char_traits" => {
            let function = read_text(input, "fn")?;
            if function == "eof" {
                check_keys(input, &["op", "fn"])?;
                return Ok(json!({"result": char_traits::eof()}));
            }
            check_keys(input, &["op", "fn", "value"])?;
            let value: u32 = narrow(read_int(input, "value", 0, u32::MAX.into())?)?;
            match function {
                "to_int_type" => Ok(json!({"result": char_traits::to_int_type(WxUniChar(value))})),
                "to_char_type" => Ok(json!({"result": char_traits::to_char_type(value).0})),
                _ => Err("unknown function".into()),
            }
        }
        "wxstring_to_json" => {
            check_keys(input, &["op", "units", "initial"])?;
            let s = wx_of(field(input, "units")?)?;
            let mut j = read_tree(field(input, "initial")?, 0)?;
            let mut on_assert = |at: &kicad_font::wx_conv::WxAssert| host.on_font_assert(at);
            if let Err(error) = WxString::to_json(&mut j, &s, &mut on_assert) {
                let thrown = serializer_error(error)?;
                return Err(Error::Invalid(format!(
                    "unexpected exception: {}",
                    thrown.what
                )));
            }
            Ok(json!({"json": write_tree(&j)}))
        }
        "wxstring_from_json" => {
            check_keys(input, &["op", "json", "initial"])?;
            let mut s = wx_of(field(input, "initial")?)?;
            let j = read_tree(field(input, "json")?, 0)?;
            let mut result = serde_json::Map::new();
            if let Err(error) = WxString::from_json(&j, &mut s) {
                let thrown = serializer_error(error)?;
                result.insert(
                    "exception".into(),
                    json!({"id": thrown.id, "what": thrown.what}),
                );
            }
            result.insert("units".into(), units_of(&s));
            Ok(Value::Object(result))
        }
        "optional_to_json" => {
            check_keys(input, &["op", "t", "value", "initial"])?;
            match read_text(input, "t")? {
                "wxstring" => optional_to_json::<Option<WxString>>(input, host),
                "string" => optional_to_json::<Option<Vec<u8>>>(input, host),
                "bool" => optional_to_json::<Option<bool>>(input, host),
                "optional_wxstring" => optional_to_json::<Option<Option<WxString>>>(input, host),
                _ => Err("unknown type".into()),
            }
        }
        _ => {
            check_keys(input, &["op", "t", "json", "initial"])?;
            match read_text(input, "t")? {
                "wxstring" => optional_from_json::<Option<WxString>>(input),
                "string" => optional_from_json::<Option<Vec<u8>>>(input),
                "bool" => optional_from_json::<Option<bool>>(input),
                "optional_wxstring" => optional_from_json::<Option<Option<WxString>>>(input),
                _ => Err("unknown type".into()),
            }
        }
    }
}
