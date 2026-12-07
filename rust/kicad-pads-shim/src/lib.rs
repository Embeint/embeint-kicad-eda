// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_io::pads::{AttributeMapper, UnitConverter, UnitType, UNIT};
use serde_json::{json, Value};

fn fields(value: &Value, names: &[&str]) -> Result<(), String> {
    if value
        .as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        return Err("unexpected fields".into());
    }
    Ok(())
}
fn bytes(value: &Value) -> Result<Vec<u8>, String> {
    let a = value
        .as_array()
        .filter(|a| a.len() <= 16384)
        .ok_or("expected byte array of at most 16384")?;
    a.iter()
        .map(|n| {
            n.as_u64()
                .and_then(|n| u8::try_from(n).ok())
                // The shared parser preserves integer -0: signed zero is a byte,
                // while floating spellings such as -0.0 remain invalid here.
                .or_else(|| n.as_i64().and_then(|n| u8::try_from(n).ok()))
                .ok_or_else(|| "byte outside uint8".into())
        })
        .collect()
}
fn double(value: &Value) -> Result<f64, String> {
    let s = value
        .as_str()
        .filter(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("expected 16 hex float bits")?;
    Ok(f64::from_bits(
        u64::from_str_radix(s, 16).map_err(|_| "expected 16 hex float bits")?,
    ))
}
fn error(e: kicad_io::pads::Error) -> String {
    match e {
        kicad_io::pads::Error::Alloc => "allocation failed".into(),
        kicad_io::pads::Error::ConversionOutsideInt64 => "rounded conversion outside int64".into(),
    }
}
fn run(input: &Value) -> Result<Value, String> {
    fields(input, &["ops"])?;
    let ops = input["ops"]
        .as_array()
        .filter(|a| a.len() <= 1024)
        .ok_or("expected at most 1024 operations")?;
    let mut mapper = AttributeMapper::new();
    let mut converter = UnitConverter::new();
    let mut steps = Vec::new();
    for op in ops {
        let tag = op
            .get("op")
            .and_then(Value::as_str)
            .ok_or("expected operation")?;
        let mut out = json!({});
        match tag {
            "add" => {
                fields(op, &["op", "name", "field"])?;
                mapper
                    .add_mapping(&bytes(&op["name"])?, &bytes(&op["field"])?)
                    .map_err(error)?;
            }
            "map" => {
                fields(op, &["op", "name"])?;
                let name = bytes(&op["name"])?;
                out = json!({"field":mapper.get_kicad_field_name(&name).map_err(error)?,
                    "reference":mapper.is_reference_field(&name).map_err(error)?, "value":mapper.is_value_field(&name).map_err(error)?,
                    "footprint":mapper.is_footprint_field(&name).map_err(error)?, "standard":mapper.is_standard_field(&name).map_err(error)?});
            }
            "mappings" => {
                fields(op, &["op"])?;
                out["mappings"] = json!(mapper.get_mappings());
            }
            "base" => {
                fields(op, &["op", "unit"])?;
                let unit = op["unit"]
                    .as_i64()
                    .and_then(|n| i32::try_from(n).ok())
                    .ok_or("unit outside int32")?;
                converter.set_base_units(UnitType(unit));
            }
            "basic" => {
                fields(op, &["op", "enabled"])?;
                converter.set_basic_units_mode(op["enabled"].as_bool().ok_or("expected boolean")?);
            }
            "scale" => {
                fields(op, &["op", "bits"])?;
                converter.set_basic_units_scale(double(&op["bits"])?);
            }
            "header" => {
                fields(op, &["op", "text"])?;
                out["recognized"] = json!(converter.parse_file_header(&bytes(&op["text"])?));
            }
            "code" => {
                fields(op, &["op", "text"])?;
                out["parsed"] =
                    json!(UnitConverter::parse_unit_code(&bytes(&op["text"])?).map(|u| u.0));
            }
            "push" => {
                fields(op, &["op", "text"])?;
                out["pushed"] = json!(converter
                    .push_unit_override(&bytes(&op["text"])?)
                    .map_err(error)?);
            }
            "pop" => {
                fields(op, &["op"])?;
                converter.pop_unit_override();
            }
            "convert" => {
                fields(op, &["op", "bits"])?;
                let n = double(&op["bits"])?;
                out["coordinate"] = json!(converter.to_nanometers(n).map_err(error)?);
                out["size"] = json!(converter.to_nanometers_size(n).map_err(error)?);
            }
            "state" => fields(op, &["op"])?,
            _ => return Err("unknown operation".into()),
        }
        out["state"] = json!({"unit":converter.get_unit_type().0,"basic":converter.is_basic_units_mode(),
            "basic_scale":format!("{:016x}", converter.get_basic_units_scale().to_bits()),
            "depth":converter.get_override_depth(),"override":converter.has_unit_override()});
        steps.push(out);
    }
    Ok(json!({"steps":steps}))
}
pub fn dispatch(line: &str) -> Value {
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return failure(
                Value::Null,
                Value::Null,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    let unit = request
        .get("unit")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    let case = request
        .get("case")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    if request.as_object().is_none_or(|o| o.len() != 3)
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !request.get("input").is_some_and(Value::is_object)
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&request["input"]) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(message) => failure(unit, case, "invalid_input", &message),
    }
}
