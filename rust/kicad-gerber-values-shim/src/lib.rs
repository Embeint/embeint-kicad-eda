// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_gerber_values::*;
use serde_json::{json, Value};
const INVALID: &str = "invalid gerber value input";
type Result<T> = core::result::Result<T, &'static str>;
fn fields(v: &Value, names: &[&str]) -> Result<()> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|s| !o.contains_key(*s)))
    {
        Err(INVALID)
    } else {
        Ok(())
    }
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or(INVALID)
}
fn int(v: &Value) -> Result<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or(INVALID)
}
fn scalar(v: &Value) -> Result<f64> {
    let s = text(v)?;
    if s.len() != 16
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(INVALID);
    }
    Ok(f64::from_bits(
        u64::from_str_radix(s, 16).map_err(|_| INVALID)?,
    ))
}
fn bits(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn list(v: &Value) -> Result<&[Value]> {
    v.as_array()
        .filter(|a| a.len() <= 128)
        .map(Vec::as_slice)
        .ok_or(INVALID)
}
fn kind(v: &Value) -> Result<ParmType> {
    ParmType::try_from(int(v)?).map_err(|_| INVALID)
}
fn eval(v: &AmParamEval) -> Value {
    json!({"type":v.kind().value(),"value":bits(v.value()),"operator":v.operator_type().value(),"is_operator":v.is_operator(),"priority":v.priority()})
}
fn item(v: &AmParamItem) -> Value {
    json!({"type":v.kind().value(),"value":bits(v.value()),"index":v.index(),"operator":v.is_operator(),"operand":v.is_operand(),"deferred":v.is_deferred()})
}
fn defaults(v: &ExcellonDefaults) -> Value {
    json!([
        v.units_mm,
        v.leading_zero,
        v.mm_integer,
        v.mm_mantissa,
        v.inch_integer,
        v.inch_mantissa
    ])
}
fn run(input: &Value) -> Result<Value> {
    match text(&input["action"])? {
        "eval_type" => {
            fields(input, &["action", "type"])?;
            let k = kind(&input["type"])?;
            Ok(
                json!({"entry":eval(&AmParamEval::operator(k)),"static_priority":AmParamEval::priority_of(k)}),
            )
        }
        "eval_value" => {
            fields(input, &["action", "value"])?;
            Ok(eval(&AmParamEval::number(scalar(&input["value"])?)))
        }
        "item" => {
            fields(input, &["action", "constructor", "type", "value", "set"])?;
            let k = kind(&input["type"])?;
            let mut v = match text(&input["constructor"])? {
                "double" => AmParamItem::number(k, scalar(&input["value"])?),
                "int" => AmParamItem::indexed(k, int(&input["value"])?),
                _ => return Err(INVALID),
            };
            let mut steps = vec![item(&v)];
            for x in list(&input["set"])? {
                v.set_value(scalar(x)?);
                steps.push(item(&v));
            }
            Ok(json!(steps))
        }
        "param" => {
            fields(input, &["action", "indices"])?;
            let mut v = AmParam::new();
            let mut steps = vec![v.index()];
            for x in list(&input["indices"])? {
                v.set_index(int(x)?);
                steps.push(v.index());
            }
            Ok(json!(steps))
        }
        "primitive" => {
            fields(input, &["action", "metric", "id", "indices", "level"])?;
            let metric = input["metric"].as_bool().ok_or(INVALID)?;
            let mut v = if input["id"].is_null() {
                AmPrimitive::with_default_id(metric)
            } else {
                AmPrimitive::new(
                    metric,
                    PrimitiveId::try_from(int(&input["id"])?).map_err(|_| INVALID)?,
                )
            };
            let initial = json!([v.id.value(), v.metric, v.local_param_level, v.params.len()]);
            for x in list(&input["indices"])? {
                let mut p = AmParam::new();
                p.set_index(int(x)?);
                v.params.push(p);
            }
            v.local_param_level = int(&input["level"])?;
            let populated = json!({"id":v.id.value(),"metric":v.metric,"level":v.local_param_level,"params":v.params.iter().map(AmParam::index).collect::<Vec<_>>()});
            drop(v);
            Ok(json!({"initial":initial,"populated":populated}))
        }
        "defaults" => {
            fields(input, &["action", "dirty"])?;
            let mut v = ExcellonDefaults::default();
            let initial = defaults(&v);
            let a = input["dirty"]
                .as_array()
                .filter(|a| a.len() == 6)
                .ok_or(INVALID)?;
            v.units_mm = a[0].as_bool().ok_or(INVALID)?;
            v.leading_zero = a[1].as_bool().ok_or(INVALID)?;
            v.mm_integer = int(&a[2])?;
            v.mm_mantissa = int(&a[3])?;
            v.inch_integer = int(&a[4])?;
            v.inch_mantissa = int(&a[5])?;
            let dirty = defaults(&v);
            v.reset();
            let reset = defaults(&v);
            v.reset();
            Ok(json!({"initial":initial,"dirty":dirty,"reset":reset,"again":defaults(&v)}))
        }
        "diff" => {
            fields(input, &["action"])?;
            let v = GerberDiffResult::default();
            Ok(
                json!({"areas":([v.reference_area,v.comparison_area,v.overlap_area,v.additions_area,v.removals_area,v.additions_percent,v.removals_percent,v.net_change_percent].map(bits)),"outlines":[v.overlap.outline_count(),v.additions.outline_count(),v.removals.outline_count()]}),
            )
        }
        _ => Err(INVALID),
    }
}
pub fn dispatch(line: &str) -> Value {
    let error = |u: Value, c: Value, k: &str, m: &str| json!({"unit":u,"case":c,"error":{"kind":k,"message":m}});
    let req = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return error(
                Value::Null,
                Value::Null,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    let unit = req["unit"].as_str().map_or(Value::Null, |s| json!(s));
    let case = req["case"].as_str().map_or(Value::Null, |s| json!(s));
    if fields(&req, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !req["input"].is_object()
    {
        return error(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return error(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&req["input"]) {
        Ok(v) => json!({"unit":unit,"case":case,"result":v}),
        Err(_) => error(unit, case, "invalid_input", INVALID),
    }
}
