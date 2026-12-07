// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_common::{layer_ids::PcbLayerId, pcb_track_types::ViaType};
use kicad_map_helpers::wx_string::WxString;
use kicad_router::sizes_settings::{SizesError, SizesSettings};
use serde_json::{json, Value};
use std::collections::BTreeSet;
pub const UNIT: &str = kicad_router::sizes_settings::UNIT;
enum Error {
    Invalid(String),
    Port(SizesError),
}
impl From<&str> for Error {
    fn from(v: &str) -> Self {
        Self::Invalid(v.into())
    }
}
impl From<SizesError> for Error {
    fn from(v: SizesError) -> Self {
        Self::Port(v)
    }
}
type R<T> = Result<T, Error>;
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
fn int(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|v| i32::try_from(v).ok())
        .ok_or("integer outside int32".into())
}
fn boolean(v: &Value) -> R<bool> {
    v.as_bool().ok_or("expected bool".into())
}
fn string(v: &Value) -> R<WxString> {
    let a = v
        .as_array()
        .filter(|a| a.len() <= 4096)
        .ok_or("expected at most 4096 wide units")?;
    let units = a.iter().map(int).collect::<R<Vec<_>>>()?;
    WxString::from_units(&units).map_err(|e| Error::Port(SizesError::String(e)))
}
fn state(s: &SizesSettings, seen: &BTreeSet<i32>) -> R<Value> {
    Ok(
        json!({"clearance":s.clearance(),"min_clearance":s.min_clearance(),"track_width":s.track_width(),
        "track_width_is_explicit":s.track_width_is_explicit(),"board_min_track_width":s.board_min_track_width(),
        "via_type":s.via_type().0,"via_diameter":s.via_diameter(),"via_drill":s.via_drill(),
        "diff_pair_width":s.diff_pair_width(),"diff_pair_gap":s.diff_pair_gap(),"diff_pair_via_gap":s.diff_pair_via_gap(),
        "diff_pair_via_gap_same_as_trace_gap":s.diff_pair_via_gap_same_as_trace_gap(),
        "hole_to_hole":s.hole_to_hole(),"diff_pair_hole_to_hole":s.diff_pair_hole_to_hole(),"diff_pair_copper_to_hole":s.diff_pair_copper_to_hole(),
        "clearance_source":s.clearance_source()?.units(),"width_source":s.width_source()?.units(),
        "diff_pair_width_source":s.diff_pair_width_source()?.units(),"diff_pair_gap_source":s.diff_pair_gap_source()?.units(),
        "layer_top":s.layer_top(),"layer_bottom":s.layer_bottom(),
        "pairs":seen.iter().map(|i|json!({"layer":i,"paired":s.paired_layer(*i)})).collect::<Vec<_>>()}),
    )
}
fn action(v: &Value, s: &mut SizesSettings, seen: &mut BTreeSet<i32>) -> R<Value> {
    let name = v
        .get("call")
        .and_then(Value::as_str)
        .ok_or("expected string: call")?;
    macro_rules! num {
        ($get:ident,$set:ident) => {
            if name == stringify!($get) {
                keys(v, &["call"], &[])?;
                return Ok(json!(s.$get()));
            }
            if name == stringify!($set) {
                keys(v, &["call", "value"], &[])?;
                s.$set(int(&v["value"])?);
                return Ok(Value::Null);
            }
        };
    }
    macro_rules! flag {
        ($get:ident,$set:ident) => {
            if name == stringify!($get) {
                keys(v, &["call"], &[])?;
                return Ok(json!(s.$get()));
            }
            if name == stringify!($set) {
                keys(v, &["call", "value"], &[])?;
                s.$set(boolean(&v["value"])?);
                return Ok(Value::Null);
            }
        };
    }
    macro_rules! wide {
        ($get:ident,$set:ident) => {
            if name == stringify!($get) {
                keys(v, &["call"], &[])?;
                return Ok(json!(s.$get()?.units()));
            }
            if name == stringify!($set) {
                keys(v, &["call", "value"], &[])?;
                s.$set(&string(&v["value"])?)?;
                return Ok(Value::Null);
            }
        };
    }
    num!(clearance, set_clearance);
    num!(min_clearance, set_min_clearance);
    num!(track_width, set_track_width);
    num!(board_min_track_width, set_board_min_track_width);
    num!(via_diameter, set_via_diameter);
    num!(via_drill, set_via_drill);
    num!(diff_pair_width, set_diff_pair_width);
    num!(diff_pair_gap, set_diff_pair_gap);
    num!(diff_pair_via_gap, set_diff_pair_via_gap);
    num!(hole_to_hole, set_hole_to_hole);
    num!(diff_pair_hole_to_hole, set_diff_pair_hole_to_hole);
    num!(diff_pair_copper_to_hole, set_diff_pair_copper_to_hole);
    flag!(track_width_is_explicit, set_track_width_is_explicit);
    flag!(
        diff_pair_via_gap_same_as_trace_gap,
        set_diff_pair_via_gap_same_as_trace_gap
    );
    wide!(clearance_source, set_clearance_source);
    wide!(width_source, set_width_source);
    wide!(diff_pair_width_source, set_diff_pair_width_source);
    wide!(diff_pair_gap_source, set_diff_pair_gap_source);
    match name {
        "via_type" => {
            keys(v, &["call"], &[])?;
            Ok(json!(s.via_type().0))
        }
        "set_via_type" => {
            keys(v, &["call", "value"], &[])?;
            s.set_via_type(ViaType(int(&v["value"])?));
            Ok(Value::Null)
        }
        "layer_top" => {
            keys(v, &["call"], &[])?;
            Ok(json!(s.layer_top()))
        }
        "layer_bottom" => {
            keys(v, &["call"], &[])?;
            Ok(json!(s.layer_bottom()))
        }
        "effective_gap" => {
            keys(v, &["call"], &[])?;
            Ok(json!(s.effective_diff_pair_via_gap()?))
        }
        "clear_layer_pairs" => {
            keys(v, &["call"], &[])?;
            s.clear_layer_pairs();
            Ok(Value::Null)
        }
        "paired_layer" => {
            keys(v, &["call", "value"], &[])?;
            let layer = int(&v["value"])?;
            seen.insert(layer);
            Ok(json!(s.paired_layer(layer)))
        }
        "add_layer_pair" => {
            keys(v, &["call", "a", "b"], &[])?;
            let a = int(&v["a"])?;
            let b = int(&v["b"])?;
            seen.insert(a);
            seen.insert(b);
            s.add_layer_pair(a, b)?;
            Ok(Value::Null)
        }
        _ => Err("unknown call".into()),
    }
}
fn run(v: &Value) -> R<Value> {
    let op = v
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected string: op")?;
    match op {
        "default_width" => {
            keys(v, &["op"], &[])?;
            Ok(json!({"track_width":SizesSettings::new().track_width()}))
        }
        "constants" => {
            keys(v, &["op"], &[])?;
            Ok(
                json!({"through":ViaType::THROUGH.0,"buried":ViaType::BURIED.0,"blind":ViaType::BLIND.0,"microvia":ViaType::MICROVIA.0,"not_defined":ViaType::NOT_DEFINED.0,"F_Cu":PcbLayerId::F_CU.0,"B_Cu":PcbLayerId::B_CU.0}),
            )
        }
        "run" => {
            keys(v, &["op", "calls"], &["queries"])?;
            let calls = v["calls"]
                .as_array()
                .filter(|c| c.len() <= 128)
                .ok_or("expected at most 128 calls")?;
            let mut seen = BTreeSet::from([0, 2]);
            if let Some(v) = v.get("queries") {
                let a = v
                    .as_array()
                    .filter(|q| q.len() <= 256)
                    .ok_or("expected at most 256 queries")?;
                for q in a {
                    seen.insert(int(q)?);
                }
            }
            let mut s = SizesSettings::new();
            let mut trace = Vec::new();
            for call in calls {
                let value = action(call, &mut s, &mut seen)?;
                trace.push(json!({"value":value,"state":state(&s,&seen)?}));
            }
            Ok(json!({"state":state(&s,&seen)?,"trace":trace}))
        }
        _ => Err("unknown operation".into()),
    }
}
pub fn dispatch(line: &str) -> Value {
    let fail = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return fail(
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
        return fail(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return fail(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&request["input"]) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(Error::Invalid(s)) => fail(unit, case, "invalid_input", &s),
        Err(Error::Port(SizesError::Undefined)) => {
            fail(unit, case, "invalid_input", "undefined effective via gap")
        }
        Err(Error::Port(_)) => fail(unit, case, "internal_error", "allocation failed"),
    }
}
