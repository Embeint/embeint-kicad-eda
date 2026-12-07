// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_common::{layer_ids::PcbLayerId, lseq::Lseq};
use kicad_export::fab_model::{backdrill_must_not_cut, Section, SectionBits, SectionSet, UNIT};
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
fn integer(value: &Value) -> Result<i32, String> {
    value
        .as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer outside int32".into())
}
fn run(input: &Value) -> Result<Value, String> {
    fields(input, &["constructor", "ops"])?;
    let c = &input["constructor"];
    let kind = c
        .get("kind")
        .and_then(Value::as_str)
        .ok_or("expected constructor")?;
    let construct = match kind {
        "default" => {
            fields(c, &["kind"])?;
            Ok(SectionSet::new())
        }
        "bits" => {
            fields(c, &["kind", "value"])?;
            let value = &c["value"];
            let n = value
                .as_u64()
                .or_else(|| value.as_i64().and_then(|n| u64::try_from(n).ok()))
                .ok_or("bits outside uint64")?;
            Ok(SectionSet::from_base(SectionBits::from_u64(n)))
        }
        "list" => {
            fields(c, &["kind", "sections"])?;
            let sections = c["sections"]
                .as_array()
                .filter(|a| a.len() <= 64)
                .ok_or("expected at most 64 sections")?;
            let values = sections
                .iter()
                .map(|s| integer(s).map(Section))
                .collect::<Result<Vec<_>, _>>()?;
            SectionSet::from_sections(&values)
        }
        _ => return Err("unknown constructor".into()),
    };
    let mut set = match construct {
        Ok(value) => value,
        Err(e) => return Ok(json!({"constructor_exception":e.to_string()})),
    };
    let ops = input["ops"]
        .as_array()
        .filter(|a| a.len() <= 2048)
        .ok_or("expected at most 2048 operations")?;
    let initial = set.base().to_u64();
    let mut saved = None;
    let mut steps = Vec::new();
    for op in ops {
        let tag = op
            .get("op")
            .and_then(Value::as_str)
            .ok_or("expected operation")?;
        let mut out = json!({});
        match tag {
            "bits" => fields(op, &["op"])?,
            "save" => {
                fields(op, &["op"])?;
                saved = Some(SectionSet::from_base(set.base()));
            }
            "saved" => {
                fields(op, &["op"])?;
                out["saved"] = json!(saved.map(|s| s.base().to_u64()));
            }
            "contains" => {
                fields(op, &["op", "section"])?;
                match set.contains(Section(integer(&op["section"])?)) {
                    Ok(value) => out["value"] = json!(value),
                    Err(e) => out["exception"] = json!(e.to_string()),
                }
            }
            "set" => {
                let has_on = op.get("on").is_some();
                fields(
                    op,
                    if has_on {
                        &["op", "section", "on"]
                    } else {
                        &["op", "section"]
                    },
                )?;
                let section = Section(integer(&op["section"])?);
                let identity = core::ptr::from_ref(&set);
                let result = if has_on {
                    set.set(section, op["on"].as_bool().ok_or("expected boolean")?)
                } else {
                    set.insert(section)
                };
                match result {
                    Ok(value) => out["same"] = json!(core::ptr::eq(identity, value)),
                    Err(e) => out["exception"] = json!(e.to_string()),
                }
            }
            "drill" => {
                fields(op, &["op", "layers", "start", "must_cut"])?;
                let layers = op["layers"]
                    .as_array()
                    .filter(|a| a.len() <= 4096)
                    .ok_or("expected at most 4096 layers")?;
                let values = layers
                    .iter()
                    .map(|v| integer(v).map(PcbLayerId))
                    .collect::<Result<Vec<_>, _>>()?;
                let start = PcbLayerId(integer(&op["start"])?);
                let must_cut = PcbLayerId(integer(&op["must_cut"])?);
                let stack = Lseq::from_layers(&values).map_err(|_| "allocation failed")?;
                out["layer"] = json!(backdrill_must_not_cut(&stack, start, must_cut).0);
            }
            _ => return Err("unknown operation".into()),
        }
        out["bits"] = json!(set.base().to_u64());
        steps.push(out);
    }
    Ok(json!({"initial":initial,"steps":steps}))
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
