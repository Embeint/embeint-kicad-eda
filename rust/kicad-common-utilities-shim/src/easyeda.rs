// SPDX-License-Identifier: GPL-3.0-or-later
//! The existing raw-byte JSON host plus the primitive operations EasyEDA needs.
//! Production wx numeric/locale services remain an explicit host qualification.
use super::{fields, int, list, Error, Res};
use crate::host_json::{self, Budget, Json, JsonError};
use kicad_core_json::{AdlSerializer, SerializerError};
use kicad_io::easyeda::*;
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Value};
use std::collections::BTreeMap;
type HostResult<T> = core::result::Result<T, SerializerError<JsonError>>;
fn alloc() -> SerializerError<JsonError> {
    SerializerError::Alloc {
        upstream: "std::map",
    }
}
pub(crate) fn bytes_text(bytes: &[u8]) -> HostResult<WxString> {
    // std::map<wxString,...> constructs its key through wxString(std::string),
    // using the process's initial C locale and explicit length (retaining NULs),
    // rather than the JSON value serializer.
    if bytes.iter().any(|&b| b >= 128) {
        return Ok(WxString::new());
    }
    let units = bytes.iter().map(|&b| i32::from(b)).collect::<Vec<_>>();
    WxString::from_units(&units).map_err(|_| alloc())
}
impl EasyedaJson for Json {
    fn find(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(o) => o.get(key.as_bytes()),
            _ => None,
        }
    }
    fn at(&self, key: &str) -> core::result::Result<&Self, JsonError> {
        match self {
            Self::Object(o) => o
                .get(key.as_bytes())
                .ok_or_else(|| self.error(403, format!("key '{key}' not found"))),
            _ => Err(self.error(304, format!("cannot use at() with {}", self.type_name()))),
        }
    }
    fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }
    fn is_string(&self) -> bool {
        matches!(self, Self::Str(_))
    }
    fn is_number(&self) -> bool {
        matches!(self, Self::I64(_) | Self::U64(_) | Self::F64(_))
    }
    fn get_i32(&self) -> core::result::Result<i32, JsonError> {
        match self {
            Self::I64(n) => Ok(*n as i32),
            Self::U64(n) => Ok(*n as i32),
            Self::F64(bits) => {
                let n = f64::from_bits(*bits);
                if !n.is_finite() || n <= i32::MIN as f64 - 1.0 || n >= i32::MAX as f64 + 1.0 {
                    Err(JsonError {
                        id: 0,
                        message: "undefined document type conversion".into(),
                    })
                } else {
                    Ok(n as i32)
                }
            }
            _ => Err(self.type_error("number")),
        }
    }
    fn get_double(&self) -> core::result::Result<f64, JsonError> {
        match self {
            Self::I64(n) => Ok(*n as f64),
            Self::U64(n) => Ok(*n as f64),
            Self::F64(n) => Ok(f64::from_bits(*n)),
            _ => Err(self.type_error("number")),
        }
    }
    fn get_array(&self) -> core::result::Result<&[Self], JsonError> {
        match self {
            Self::Array(a) => Ok(a),
            _ => Err(self.type_error("array")),
        }
    }
    fn get_string_map(&self) -> HostResult<StringMap> {
        let Self::Object(map) = self else {
            return Err(SerializerError::Json(self.type_error("object")));
        };
        let mut out = BTreeMap::new();
        for (key, value) in map {
            let key = bytes_text(key)?;
            let mut text = WxString::new();
            WxString::from_json(value, &mut text)?;
            out.entry(key).or_insert(text);
        }
        Ok(out)
    }
    fn get_json_map(&self) -> HostResult<BTreeMap<WxString, Self>> {
        let Self::Object(map) = self else {
            return Err(SerializerError::Json(self.type_error("object")));
        };
        let mut out = BTreeMap::new();
        for (key, value) in map {
            out.entry(bytes_text(key)?).or_insert_with(|| value.clone());
        }
        Ok(out)
    }
    fn take_member(&mut self, key: &str) -> Self {
        match self {
            Self::Object(o) => o
                .get_mut(key.as_bytes())
                .map(core::mem::take)
                .unwrap_or_default(),
            _ => Self::Null,
        }
    }
    fn copy_value(&self) -> core::result::Result<Self, JsonError> {
        Ok(self.clone())
    }
    fn parse_object_noexcept(bytes: &[u8]) -> core::result::Result<Option<Self>, JsonError> {
        let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
        let bytes = bytes
            .get(..bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len()))
            .unwrap_or_default();
        // Embedded JSON is independently bounded by both adapters. Its wire
        // representation doubles nesting, so this keeps replies inside JSONL's
        // recursion budget and avoids a native/wasm stack exhaustion.
        let mut depth = 0usize;
        let mut quoted = false;
        let mut escaped = false;
        for &ch in bytes {
            if quoted {
                if escaped {
                    escaped = false;
                } else if ch == b'\\' {
                    escaped = true;
                } else if ch == b'"' {
                    quoted = false;
                }
                continue;
            }
            if ch == b'"' {
                quoted = true;
            } else if ch == b'[' || ch == b'{' {
                depth += 1;
                if depth > 32 {
                    return Err(JsonError {
                        id: 0,
                        message: "inner JSON nesting exceeds adapter limit".into(),
                    });
                }
            } else if ch == b']' || ch == b'}' {
                depth = depth.saturating_sub(1);
            }
        }
        let Ok(v) = serde_json::from_slice::<Value>(bytes) else {
            return Ok(None);
        };
        match from_value(v) {
            Some(j) if j.is_object() => Ok(Some(j)),
            _ => Ok(None),
        }
    }
    fn wx_to_int(text: &WxString) -> HostResult<i32> {
        let s = ascii_prefix(text);
        let s = s.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
        let mut end = usize::from(s.starts_with(['+', '-']));
        let begin = end;
        while s.as_bytes().get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if end == begin {
            return Ok(0);
        }
        Ok(s.get(..end)
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0))
    }
    fn wx_to_c_double(text: &WxString) -> HostResult<f64> {
        let s = ascii_prefix(text);
        let s = s.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
        let (negative, body) = if let Some(s) = s.strip_prefix('-') {
            (true, s)
        } else {
            (false, s.strip_prefix('+').unwrap_or(s))
        };
        let lower = body.to_ascii_lowercase();
        if lower.starts_with("0x") || lower.starts_with("nan(") {
            // UNPORTED(common.io.easyeda.application.thin.replacement.p001): wxString::ToCDouble extended native conversion host
            return Err(SerializerError::Unported {
                upstream: "wxString::ToCDouble extended native conversion host",
                unit: UNIT,
            });
        }
        if lower.starts_with("inf") {
            return Ok(if negative {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            });
        }
        if lower.starts_with("nan") {
            return Ok(f64::from_bits(
                0x7ff8000000000000 | if negative { 1 << 63 } else { 0 },
            ));
        }
        let bytes = s.as_bytes();
        let mut end = usize::from(s.starts_with(['+', '-']));
        let mut digits = 0;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
            digits += 1;
        }
        if bytes.get(end) == Some(&b'.') {
            end += 1;
            while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
                digits += 1;
            }
        }
        if digits == 0 {
            return Ok(0.0);
        }
        if bytes.get(end).is_some_and(|b| *b == b'e' || *b == b'E') {
            let exponent = end;
            end += 1;
            if bytes.get(end).is_some_and(|b| *b == b'+' || *b == b'-') {
                end += 1;
            }
            let begin = end;
            while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
            if end == begin {
                end = exponent;
            }
        }
        let result = s
            .get(..end)
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        if !result.is_finite() {
            return Ok(0.0);
        } // ERANGE leaves the initialized output unchanged.
        let nonzero_mantissa = s
            .get(..end)
            .unwrap_or_default()
            .split(['e', 'E'])
            .next()
            .unwrap_or_default()
            .bytes()
            .any(|b| (b'1'..=b'9').contains(&b));
        if result == 0.0 && nonzero_mantissa {
            // A nonzero decimal rounded to zero raises ERANGE. ToCDouble leaves
            // its initialized output untouched, including the positive zero sign.
            return Ok(0.0);
        }
        if result != 0.0 && result.abs() <= f64::MIN_POSITIVE {
            // Tininess before rounding can raise ERANGE even when the result
            // rounds up to MIN_POSITIVE; result.is_subnormal() alone misses it.
            // UNPORTED(common.io.easyeda.application.thin.replacement.p001): wxString::ToCDouble underflow errno host
            return Err(SerializerError::Unported {
                upstream: "wxString::ToCDouble underflow errno host",
                unit: UNIT,
            });
        }
        Ok(result)
    }
}
fn ascii_prefix(text: &WxString) -> String {
    text.units()
        .iter()
        .take_while(|&&c| c > 0 && c < 128)
        .filter_map(|&c| char::from_u32(c as u32))
        .collect()
}
fn from_value(v: Value) -> Option<Json> {
    Some(match v {
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(b),
        Value::String(s) => Json::Str(s.into_bytes()),
        Value::Number(n) => {
            let s = n.to_string();
            if !s.contains(['.', 'e', 'E']) {
                if s.starts_with('-') {
                    if let Ok(n) = s.parse() {
                        return Some(Json::I64(n));
                    }
                } else if let Ok(n) = s.parse() {
                    return Some(Json::U64(n));
                }
            }
            let n = s.parse::<f64>().ok()?;
            if !n.is_finite() {
                return None;
            }
            Json::F64(n.to_bits())
        }
        Value::Array(a) => Json::Array(a.into_iter().map(from_value).collect::<Option<_>>()?),
        Value::Object(o) => Json::Object(
            o.into_iter()
                .map(|(k, v)| Some((k.into_bytes(), from_value(v)?)))
                .collect::<Option<_>>()?,
        ),
    })
}
fn error(e: SerializerError<JsonError>) -> Error {
    match e {
        SerializerError::Unported { upstream, unit } => Error::Unported { upstream, unit },
        SerializerError::Json(e) => e.message.into(),
        _ => "std::bad_alloc".into(),
    }
}
fn map_state<T>(map: &Option<BTreeMap<WxString, T>>, value: impl Fn(&T) -> Value) -> Value {
    map.as_ref().map_or(Value::Null, |m| {
        json!(m
            .iter()
            .map(|(k, v)| json!([k.units(), value(v)]))
            .collect::<Vec<_>>())
    })
}
fn head(d: &Head) -> Value {
    json!({"docType":d.doc_type.0,"editorVersion":d.editor_version.units(),"title":d.title.units(),"description":d.description.units(),"x":format!("{:016x}",d.x.to_bits()),"y":format!("{:016x}",d.y.to_bits()),"c_para":map_state(&d.c_para,|v|json!(v.units()))})
}
fn c_para(d: &CPara) -> Value {
    json!({"package":d.package.units(),"pre":d.pre.units(),"Contributor":d.contributor.units(),"link":d.link.units(),"Model_3D":d.model_3d.units()})
}
fn document(d: &Document<Json>) -> Value {
    json!({"docType":d.doc_type.map(|d|d.0),"head":head(&d.head),"canvas":d.canvas.units(),"title":d.title.units(),"shape":d.shape.iter().map(WxString::units).collect::<Vec<_>>(),"dataStr":d.data_str.as_ref().map(Json::wire)})
}
fn pcb(d: &DocumentPcb<Json>) -> Value {
    json!({"c_para":map_state(&d.c_para,|v|json!(v.units())),"layers":d.layers.iter().map(WxString::units).collect::<Vec<_>>(),"uuid":d.uuid.as_ref().map(WxString::units),"DRCRULE":map_state(&d.drc_rule,Json::wire)})
}
fn sym(d: &DocumentSym) -> Value {
    json!({"c_para":map_state(&d.c_para,|v|json!(v.units()))})
}
fn schematics(d: &DocumentSchematics<Json>) -> Value {
    json!({"schematics":d.schematics.as_ref().map(|docs|docs.iter().map(document).collect::<Vec<_>>())})
}
fn convert<T: Default>(
    values: &[Value],
    read: impl Fn(&Json, &mut T) -> HostResult<()>,
    snapshot: impl Fn(&T) -> Value,
) -> Res<Value> {
    let mut value = T::default();
    let initial = snapshot(&value);
    let mut replies = Vec::new();
    for wire in values {
        let j = host_json::parse(wire, &mut Budget::new(), 0)?;
        let failure = match read(&j, &mut value) {
            Ok(()) => Value::Null,
            Err(SerializerError::Json(e)) if e.id != 0 => json!({"id":e.id,"message":e.message}),
            Err(e) => return Err(error(e)),
        };
        replies.push(json!({"state":snapshot(&value),"error":failure}));
    }
    Ok(json!({"initial":initial,"replies":replies}))
}
pub(super) fn source(v: &Value) -> Res<Value> {
    fields(v, &["target", "values"])?;
    let target = v["target"].as_str().ok_or("expected string")?;
    let values = list(&v["values"], 32)?;
    match target {
        "doc_type" => convert(values, from_json_doc_type, |d| json!(d.0)),
        "head" => convert(values, from_json_head, head),
        "document" => convert(values, from_json_document, document),
        "c_para" => convert(values, from_json_c_para, c_para),
        "pcb" => convert(values, from_json_document_pcb, pcb),
        "sym" => convert(values, from_json_document_sym, sym),
        "schematics" => convert(values, from_json_document_schematics, schematics),
        "unwrap" => {
            let mut out = Vec::new();
            for wire in values {
                let mut j = host_json::parse(wire, &mut Budget::new(), 0)?;
                let changed = unwrap_data_str(&mut j).map_err(error)?;
                out.push(json!({"changed":changed,"state":j.wire()}));
            }
            Ok(json!(out))
        }
        _ => Err("unknown operation".into()),
    }
}
pub(super) fn header(v: &Value) -> Res<Value> {
    fields(v, &["doc_type", "power_flag"])?;
    let doc = DocType(int(&v["doc_type"])?);
    let power = PowerFlagStyle(int(&v["power_flag"])?);
    Ok(
        json!({"doc_type":doc.0,"power_flag":power.0,"head":head(&Head::default()),"document":document(&Document::default()),"pcb":pcb(&DocumentPcb::default()),"sym":sym(&DocumentSym::default()),"schematics":schematics(&DocumentSchematics::default()),"c_para":c_para(&CPara::default())}),
    )
}

#[cfg(test)]
mod errno_tests {
    use super::*;
    fn text(s: &str) -> core::result::Result<WxString, kicad_map_helpers::wx_string::WxError> {
        WxString::from_units(&s.bytes().map(i32::from).collect::<Vec<_>>())
    }
    #[test]
    fn underflow_preserves_initialized_zero_but_exact_negative_zero_is_written(
    ) -> core::result::Result<(), String> {
        for (input, bits) in [
            ("-1e-500", 0),
            ("-1e-500junk", 0),
            ("1e-500", 0),
            ("-0", 1u64 << 63),
            ("-0e-500", 1u64 << 63),
            ("-0.000e500", 1u64 << 63),
        ] {
            let units = text(input).map_err(|e| format!("{e:?}"))?;
            let actual = Json::wx_to_c_double(&units).map_err(|e| format!("{e:?}"))?;
            assert_eq!(actual.to_bits(), bits, "{input}");
        }
        Ok(())
    }
    #[test]
    fn minimum_normal_uses_the_declared_native_errno_boundary() -> core::result::Result<(), String>
    {
        for input in [
            "2.2250738585072012e-308",
            "-2.2250738585072012e-308",
            "2.2250738585072014e-308",
        ] {
            let units = text(input).map_err(|e| format!("{e:?}"))?;
            assert!(matches!(
                Json::wx_to_c_double(&units),
                Err(SerializerError::Unported {
                    upstream: "wxString::ToCDouble underflow errno host",
                    unit: UNIT
                })
            ));
        }
        Ok(())
    }
}
