// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_pcb::teardrop::{
    self, TargetTd, TeardropError, TeardropParameters, TeardropParametersList, TeardropType,
};
use serde_json::{json, Value};
pub const UNIT: &str = teardrop::UNIT;
type R<T> = Result<T, String>;
fn keys(v: &Value, required: &[&str], optional: &[&str]) -> R<()> {
    let o = v.as_object().ok_or("expected object")?;
    if required.iter().any(|k| !o.contains_key(*k))
        || o.keys()
            .any(|k| !required.contains(&k.as_str()) && !optional.contains(&k.as_str()))
    {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn integer(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or("integer outside int32".into())
}
fn boolean(v: &Value) -> R<bool> {
    v.as_bool().ok_or("expected bool".into())
}
fn target(v: &Value) -> R<TargetTd> {
    TargetTd::from_value(integer(v)?).ok_or("undefined TARGET_TD conversion".into())
}
fn double(v: &Value) -> R<f64> {
    let s = v
        .as_str()
        .filter(|s| {
            s.len() == 16
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .ok_or("expected binary64 hex")?;
    Ok(f64::from_bits(
        u64::from_str_radix(s, 16).map_err(|_| "expected binary64 hex")?,
    ))
}
fn text<'a>(v: &'a Value, name: &str) -> R<&'a str> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or(format!("expected string: {name}"))
}
fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}
fn construct() -> R<TeardropParameters> {
    TeardropParameters::new().map_err(|_| "undefined base-unit conversion".into())
}
fn patch(v: &Value, p: &mut TeardropParameters) -> R<()> {
    keys(
        v,
        &[],
        &[
            "max_len",
            "max_width",
            "best_length_ratio",
            "best_width_ratio",
            "width_to_size_filter_ratio",
            "curved_edges",
            "enabled",
            "allow_use_two_tracks",
            "on_pads_in_zones",
        ],
    )?;
    if let Some(v) = v.get("max_len") {
        p.max_len = integer(v)?;
    }
    if let Some(v) = v.get("max_width") {
        p.max_width = integer(v)?;
    }
    if let Some(v) = v.get("best_length_ratio") {
        p.best_length_ratio = double(v)?;
    }
    if let Some(v) = v.get("best_width_ratio") {
        p.best_width_ratio = double(v)?;
    }
    if let Some(v) = v.get("width_to_size_filter_ratio") {
        p.width_to_size_filter_ratio = double(v)?;
    }
    if let Some(v) = v.get("curved_edges") {
        p.curved_edges = boolean(v)?;
    }
    if let Some(v) = v.get("enabled") {
        p.enabled = boolean(v)?;
    }
    if let Some(v) = v.get("allow_use_two_tracks") {
        p.allow_use_two_tracks = boolean(v)?;
    }
    if let Some(v) = v.get("on_pads_in_zones") {
        p.on_pads_in_zones = boolean(v)?;
    }
    Ok(())
}
fn state(p: &TeardropParameters) -> Value {
    json!({"max_len":p.max_len,"max_width":p.max_width,"best_length_ratio":bits(p.best_length_ratio),
      "best_width_ratio":bits(p.best_width_ratio),"width_to_size_filter_ratio":bits(p.width_to_size_filter_ratio),
      "curved_edges":p.curved_edges,"enabled":p.enabled,"allow_use_two_tracks":p.allow_use_two_tracks,"on_pads_in_zones":p.on_pads_in_zones})
}
fn action(v: &Value, p: &mut TeardropParameters) -> R<()> {
    match text(v, "op")? {
        "get" => keys(v, &["op"], &[])?,
        "set_size" => {
            keys(v, &["op", "length", "height"], &[])?;
            let length = integer(&v["length"])?;
            let height = integer(&v["height"])?;
            p.set_teardrop_max_size(length, height);
        }
        "set_ratio" => {
            keys(v, &["op", "args"], &[])?;
            let a = v["args"]
                .as_array()
                .filter(|a| a.len() <= 2)
                .ok_or("expected at most two ratios")?;
            let length = match a.first() {
                Some(v) => double(v)?,
                None => 0.5,
            };
            let height = match a.get(1) {
                Some(v) => double(v)?,
                None => 1.0,
            };
            p.set_teardrop_size_ratio(length, height);
        }
        "fields" => {
            keys(v, &["op", "values"], &[])?;
            patch(&v["values"], p)?;
        }
        _ => return Err("unknown parameter operation".into()),
    }
    Ok(())
}
fn calls(v: &Value) -> R<&[Value]> {
    match v.get("calls") {
        None => Ok(&[]),
        Some(v) => v
            .as_array()
            .filter(|v| v.len() <= 64)
            .map(Vec::as_slice)
            .ok_or("expected at most 64 calls".into()),
    }
}
fn run(v: &Value) -> R<Value> {
    match text(v, "op")? {
        "target_name" => {
            keys(v, &["op", "target"], &[])?;
            let name = teardrop::get_target_canonical_name(target(&v["target"])?)
                .map_err(|_| "allocation failed")?;
            Ok(json!({"name":name}))
        }
        "target_type" => {
            keys(v, &["op", "name_bytes"], &[])?;
            let a = v["name_bytes"]
                .as_array()
                .filter(|a| a.len() <= 4096)
                .ok_or("expected at most 4096 name bytes")?;
            let mut bytes = Vec::new();
            for v in a {
                bytes.push(
                    v.as_u64()
                        .and_then(|n| u8::try_from(n).ok())
                        .ok_or("name byte outside uint8")?,
                );
            }
            Ok(json!({"target":teardrop::get_target_type_from_canonical_name(&bytes).value()}))
        }
        "type" => {
            keys(v, &["op", "value"], &[])?;
            let kind = TeardropType(integer(&v["value"])?);
            Ok(
                json!({"value":kind.0,"none":TeardropType::NONE.0,"unspecified":TeardropType::UNSPECIFIED.0,"viapad":TeardropType::VIAPAD.0,"trackend":TeardropType::TRACKEND.0}),
            )
        }
        "parameters" => {
            keys(v, &["op"], &["initial", "other", "calls"])?;
            let mut p = construct()?;
            let mut other = construct()?;
            if let Some(v) = v.get("initial") {
                patch(v, &mut p)?;
            }
            if let Some(v) = v.get("other") {
                patch(v, &mut other)?;
            }
            let mut trace = Vec::new();
            for a in calls(v)? {
                action(a, &mut p)?;
                trace.push(state(&p));
            }
            Ok(
                json!({"state":state(&p),"other":state(&other),"equal":p==other,"not_equal":p!=other,"self_equal":PartialEq::eq(&p,&p),"self_not_equal":PartialEq::ne(&p,&p),"trace":trace}),
            )
        }
        "list" => {
            keys(v, &["op"], &["flags", "calls"])?;
            let mut list =
                TeardropParametersList::new().map_err(|_| "undefined base-unit conversion")?;
            if let Some(f) = v.get("flags") {
                keys(
                    f,
                    &[],
                    &[
                        "target_vias",
                        "target_pth_pads",
                        "target_smd_pads",
                        "target_track_to_track",
                        "use_round_shapes_only",
                    ],
                )?;
                if let Some(v) = f.get("target_vias") {
                    list.target_vias = boolean(v)?;
                }
                if let Some(v) = f.get("target_pth_pads") {
                    list.target_pth_pads = boolean(v)?;
                }
                if let Some(v) = f.get("target_smd_pads") {
                    list.target_smd_pads = boolean(v)?;
                }
                if let Some(v) = f.get("target_track_to_track") {
                    list.target_track_to_track = boolean(v)?;
                }
                if let Some(v) = f.get("use_round_shapes_only") {
                    list.use_round_shapes_only = boolean(v)?;
                }
            }
            let mut trace = Vec::new();
            for c in calls(v)? {
                keys(c, &["target", "action"], &[])?;
                let t = target(&c["target"])?;
                match list.get_parameters_mut(t) {
                    Ok(p)=>{action(&c["action"],p)?;let value=state(p);let a=list.get_parameters(t).map_err(|_|"unexpected parameter index")?;let b=list.get_parameters(t).map_err(|_|"unexpected parameter index")?;trace.push(json!({"target":t.value(),"state":value,"same_parameter":core::ptr::eq(a,b)}));},
                    Err(TeardropError::OutOfRange{index,size})=>trace.push(json!({"target":t.value(),"exception":{"kind":"out_of_range","message":format!("vector::_M_range_check: __n (which is {index}) >= this->size() (which is {size})")}})),
                    Err(_)=>return Err("unexpected parameter index".into()),
                }
            }
            let mut params = Vec::new();
            for t in [TargetTd::ROUND, TargetTd::RECT, TargetTd::TRACK] {
                params.push(state(
                    list.get_parameters(t)
                        .map_err(|_| "unexpected parameter index")?,
                ));
            }
            let distinct = !core::ptr::eq(
                list.get_parameters(TargetTd::ROUND)
                    .map_err(|_| "unexpected parameter index")?,
                list.get_parameters(TargetTd::RECT)
                    .map_err(|_| "unexpected parameter index")?,
            );
            Ok(
                json!({"count":list.get_parameters_count(),"parameters":params,"trace":trace,"distinct_parameters":distinct,"flags":{"target_vias":list.target_vias,"target_pth_pads":list.target_pth_pads,"target_smd_pads":list.target_smd_pads,"target_track_to_track":list.target_track_to_track,"use_round_shapes_only":list.use_round_shapes_only}}),
            )
        }
        _ => Err("unknown operation".into()),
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
    if keys(&request, &["unit", "case", "input"], &[]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !request["input"].is_object()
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
