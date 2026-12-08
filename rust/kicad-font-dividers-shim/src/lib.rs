// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_include_pure_p005::{
    newstroke_font::{newstroke_font, newstroke_font_bufsize},
    r_divider_solver::{find_resistor_dividers, RDividerImpedance, RDividerLeg, RDividerTarget},
    Error,
};
use serde_json::{json, Value};

fn keys(v: &Value, names: &[&str]) -> Result<(), &'static str> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|k| !o.contains_key(*k)))
    {
        return Err("unexpected or missing field");
    }
    Ok(())
}
fn integer(v: &Value, min: i32, max: i32, name: &'static str) -> Result<i32, &'static str> {
    v.as_number()
        .and_then(|n| n.to_string().parse::<i32>().ok())
        .filter(|n| *n >= min && *n <= max)
        .ok_or(match name {
            "start" => "integer out of range: start",
            "count" => "integer out of range: count",
            "mode" => "integer out of range: mode",
            _ => "integer out of range: target",
        })
}
fn double(v: &Value) -> Result<f64, &'static str> {
    let s = v.as_str().ok_or("expected 16 lowercase hex digits")?;
    if s.len() != 16
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("expected 16 lowercase hex digits");
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| "expected 16 lowercase hex digits")
}
fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}
fn leg(d: RDividerLeg) -> Value {
    json!([bits(d.value), bits(d.a), bits(d.b), d.parallel])
}
fn core_error(error: Error) -> &'static str {
    match error {
        Error::Undefined { operation } => operation,
        Error::BadAlloc => "allocation failed",
        _ => "core invariant failed",
    }
}
fn run(input: &Value) -> Result<Value, &'static str> {
    match input
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected op string")?
    {
        "font" => {
            keys(input, &["op", "start", "count"])?;
            let size = newstroke_font_bufsize().map_err(core_error)?;
            let start = integer(&input["start"], 0, size, "start")? as usize;
            let count = integer(&input["count"], 0, 512, "count")? as usize;
            let table = newstroke_font().map_err(core_error)?;
            let rows = table
                .get(start..start + count)
                .ok_or("font range outside table")?;
            let glyphs: Result<Vec<_>, _> = rows
                .iter()
                .map(|b| core::str::from_utf8(b).map_err(|_| "core invariant failed"))
                .collect();
            Ok(json!({"size":size,"start":start,"glyphs":glyphs?}))
        }
        "solve" => {
            keys(
                input,
                &["op", "ratio", "impedance", "mode", "target", "resistors"],
            )?;
            let ratio = double(&input["ratio"])?;
            let z = double(&input["impedance"])?;
            let mode = integer(&input["mode"], i32::MIN, i32::MAX, "mode")?;
            let target = integer(&input["target"], i32::MIN, i32::MAX, "target")?;
            let values = input["resistors"]
                .as_array()
                .filter(|a| a.len() <= 128)
                .ok_or("expected at most 128 resistors")?;
            let resistors: Result<Vec<_>, _> = values.iter().map(double).collect();
            let results = find_resistor_dividers(
                ratio,
                z,
                RDividerImpedance::from_value(mode),
                &resistors?,
                RDividerTarget::from_value(target),
            )
            .map_err(core_error)?;
            let dividers: Vec<_> = results.iter().map(|d| json!({"top":leg(d.top),"bottom":leg(d.bottom),"impedance":bits(d.impedance),"target_error":bits(d.target_error),"impedance_error":bits(d.impedance_error)})).collect();
            Ok(json!({"dividers":dividers}))
        }
        _ => Err("unknown op"),
    }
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
    let owner = unit
        .as_str()
        .and_then(|s| s.strip_prefix("common.application.pure.p"))
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|n| (2..=34).contains(n));
    if owner.is_none_or(|n| unit != format!("common.application.pure.p{n:03}")) {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&request["input"]) {
        Ok(value) => json!({"unit":unit,"case":case,"result":value}),
        Err(message) => failure(unit, case, "invalid_input", message),
    }
}
