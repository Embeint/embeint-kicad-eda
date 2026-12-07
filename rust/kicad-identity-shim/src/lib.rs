// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_core::kiid::{Kiid, KiidPath};
use kicad_diff::identity::{Config, Error, IdentityReconciler, ItemDescriptor, UNIT};
use kicad_map_helpers::wx_string::WxString;
use kicad_math::{box2::Box2I, Vector2I, Vector2L};
use serde_json::{json, Value};

fn fields(v: &Value, names: &[&str]) -> Result<(), String> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        return Err("unexpected fields".into());
    }
    Ok(())
}
fn array<'a>(v: &'a Value, limit: usize, message: &str) -> Result<&'a [Value], String> {
    v.as_array()
        .filter(|a| a.len() <= limit)
        .map(Vec::as_slice)
        .ok_or_else(|| message.into())
}
fn i32_value(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer outside int32".into())
}
fn i64_value(v: &Value) -> Result<i64, String> {
    v.as_i64().ok_or_else(|| "integer outside int64".into())
}
fn byte(v: &Value) -> Result<u8, String> {
    v.as_u64()
        .and_then(|n| u8::try_from(n).ok())
        .or_else(|| v.as_i64().and_then(|n| u8::try_from(n).ok()))
        .ok_or_else(|| "byte outside uint8".into())
}
fn u32_value(v: &Value) -> Result<u32, String> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| v.as_i64().and_then(|n| u32::try_from(n).ok()))
        .ok_or_else(|| "tolerance outside uint32".into())
}
fn bits(v: &Value) -> Result<f64, String> {
    let s = v
        .as_str()
        .filter(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("expected 16 hex float bits")?;
    Ok(f64::from_bits(
        u64::from_str_radix(s, 16).map_err(|_| "expected 16 hex float bits")?,
    ))
}
fn config(v: &Value) -> Result<Config, String> {
    fields(v, &["threshold", "similarity", "duplicates", "tolerance"])?;
    Ok(Config {
        similarity_threshold: bits(&v["threshold"])?,
        enable_similarity: v["similarity"].as_bool().ok_or("expected boolean")?,
        detect_duplicates: v["duplicates"].as_bool().ok_or("expected boolean")?,
        position_tolerance: u32_value(&v["tolerance"])?,
    })
}
fn config_json(c: &Config) -> Value {
    json!({"threshold":format!("{:016x}",c.similarity_threshold.to_bits()),"similarity":c.enable_similarity,"duplicates":c.detect_duplicates,"tolerance":c.position_tolerance})
}
fn path(v: &Value) -> Result<KiidPath, String> {
    let mut out = KiidPath::new();
    for id in array(v, 64, "expected at most 64 path elements")? {
        let a = array(id, 16, "expected 16 UUID bytes")?;
        if a.len() != 16 {
            return Err("expected 16 UUID bytes".into());
        }
        let mut bytes = [0; 16];
        for (slot, n) in bytes.iter_mut().zip(a) {
            *slot = byte(n)?;
        }
        out.try_push(Kiid::from_bytes(bytes))
            .map_err(|_| "std::bad_alloc")?;
    }
    Ok(out)
}
fn path_json(p: &KiidPath) -> Value {
    json!(p.as_slice().iter().map(Kiid::as_bytes).collect::<Vec<_>>())
}
struct Budget {
    units: usize,
    bytes: usize,
    props: usize,
}
fn spend(remaining: &mut usize, count: usize) -> Result<(), String> {
    *remaining = remaining
        .checked_sub(count)
        .ok_or("descriptor budget exceeded")?;
    Ok(())
}
fn wide(v: &Value, b: &mut Budget) -> Result<WxString, String> {
    let a = array(v, 1024, "expected at most 1024 wide units")?;
    spend(&mut b.units, a.len())?;
    let units = a.iter().map(i32_value).collect::<Result<Vec<_>, _>>()?;
    WxString::from_units(&units).map_err(|_| "std::bad_alloc".into())
}
fn point(v: &Value) -> Result<Vector2I, String> {
    let a = array(v, 2, "expected two coordinates")?;
    if a.len() != 2 {
        return Err("expected two coordinates".into());
    }
    let mut it = a.iter();
    Ok(Vector2I::new(
        i32_value(it.next().ok_or("expected two coordinates")?)?,
        i32_value(it.next().ok_or("expected two coordinates")?)?,
    ))
}
fn bbox(v: &Value) -> Result<Box2I, String> {
    let mut out = Box2I::default();
    if v.is_null() {
        return Ok(out);
    }
    fields(v, &["origin", "size"])?;
    let origin = point(&v["origin"])?;
    let a = array(&v["size"], 2, "expected two sizes")?;
    if a.len() != 2 {
        return Err("expected two sizes".into());
    }
    let mut it = a.iter();
    let size = Vector2L::new(
        i64_value(it.next().ok_or("expected two sizes")?)?,
        i64_value(it.next().ok_or("expected two sizes")?)?,
    );
    out.set_origin(origin);
    out.set_size(size);
    Ok(out)
}
fn items(v: &Value, b: &mut Budget) -> Result<Vec<ItemDescriptor>, String> {
    let mut result = Vec::new();
    for item in array(v, 256, "expected at most 256 descriptors")? {
        fields(item, &["id", "type", "position", "bbox", "props"])?;
        let id = path(&item["id"])?;
        let ty = wide(&item["type"], b)?;
        let position = point(&item["position"])?;
        let bbox = bbox(&item["bbox"])?;
        let props = array(&item["props"], 128, "expected at most 128 properties")?;
        spend(&mut b.props, props.len())?;
        let mut key_props = Vec::new();
        for prop in props {
            fields(prop, &["name", "value"])?;
            let name = wide(&prop["name"], b)?;
            let a = array(&prop["value"], 4096, "expected at most 4096 bytes")?;
            spend(&mut b.bytes, a.len())?;
            let value = a.iter().map(byte).collect::<Result<Vec<_>, _>>()?;
            key_props.push((name, value));
        }
        result.push(ItemDescriptor {
            id,
            ty,
            position,
            bbox,
            key_props,
        });
    }
    Ok(result)
}
fn native_error(e: Error) -> String {
    match e {
        Error::Alloc => "std::bad_alloc".into(),
        Error::Geometry(_) => "undefined bbox arithmetic".into(),
        Error::Invariant => "identity invariant failed".into(),
    }
}
fn run(input: &Value) -> Result<Value, String> {
    fields(input, &["op", "config", "updates", "a", "b"])?;
    let op = input["op"].as_str().ok_or("expected operation")?;
    let mut reconciler = if input["config"].is_null() {
        IdentityReconciler::new()
    } else {
        IdentityReconciler::with_config(config(&input["config"])?)
    };
    let mut configs = vec![config_json(reconciler.get_config())];
    for c in array(&input["updates"], 16, "expected at most 16 config updates")? {
        reconciler.set_config(config(c)?);
        configs.push(config_json(reconciler.get_config()));
    }
    let mut budget = Budget {
        units: 1 << 20,
        bytes: 1 << 20,
        props: 4096,
    };
    let a = items(&input["a"], &mut budget)?;
    let b = items(&input["b"], &mut budget)?;
    match op {
        "score" => {
            if a.len() != 1 || b.len() != 1 {
                return Err("score needs one descriptor on each side".into());
            }
            let score = reconciler
                .score_similarity(
                    a.first().ok_or("score needs one descriptor on each side")?,
                    b.first().ok_or("score needs one descriptor on each side")?,
                )
                .map_err(native_error)?;
            Ok(json!({"configs":configs,"score":format!("{:016x}",score.to_bits())}))
        }
        "reconcile" => {
            let r = reconciler.reconcile(&a, &b).map_err(native_error)?;
            let pairs = |p: &[(KiidPath, KiidPath)]| {
                p.iter()
                    .map(|(a, b)| json!([path_json(a), path_json(b)]))
                    .collect::<Vec<_>>()
            };
            let paths = |p: &[KiidPath]| p.iter().map(path_json).collect::<Vec<_>>();
            Ok(
                json!({"configs":configs,"a_to_b":pairs(r.a_to_b()),"b_to_a":pairs(r.b_to_a()),"a_only":paths(r.a_only()),"b_only":paths(r.b_only()),"duplicates_a":paths(r.duplicates_a()),"duplicates_b":paths(r.duplicates_b()),"similarity_matches":r.similarity_matches()}),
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
        Err(message) => {
            let kind = if message == "std::bad_alloc" || message == "identity invariant failed" {
                "execution_error"
            } else {
                "invalid_input"
            };
            failure(unit, case, kind, &message)
        }
    }
}
