// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::{Box2I, Vector2};
use kicad_view::{view_item::ViewItem, ViewError};
use kicad_zone_manager::{BoardEdgesBoundingItem, UNIT};
use serde_json::{json, Value};

pub fn dispatch(line: &str) -> Value {
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(value) => value,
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
        Err(ViewError::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner}})
        }
        Err(ViewError::ResourceLimit { operation }) => {
            failure(unit, case, "resource_limit", operation)
        }
        Err(_) => failure(unit, case, "invalid_input", "invalid board edge input"),
    }
}
fn invalid() -> ViewError {
    ViewError::Undefined {
        operation: "invalid board edge input",
    }
}
fn fields(v: &Value, names: &[&str]) -> Result<(), ViewError> {
    if v.as_object()
        .is_none_or(|m| m.len() != names.len() || names.iter().any(|n| !m.contains_key(*n)))
    {
        return Err(invalid());
    }
    Ok(())
}
fn pair(v: &Value) -> Result<[i64; 2], ViewError> {
    let a = v.as_array().filter(|a| a.len() == 2).ok_or_else(invalid)?;
    Ok([
        a.first().and_then(Value::as_i64).ok_or_else(invalid)?,
        a.get(1).and_then(Value::as_i64).ok_or_else(invalid)?,
    ])
}
fn dump(b: Box2I) -> Value {
    json!({"position":[b.position().x,b.position().y],"size":[b.size().x,b.size().y],"valid":b.is_valid()})
}
fn run(v: &Value) -> Result<Value, ViewError> {
    fields(v, &["box", "layer", "dispose"])?;
    let layer = i32::try_from(v.get("layer").and_then(Value::as_i64).ok_or_else(invalid)?)
        .map_err(|_| invalid())?;
    let dispose = v
        .get("dispose")
        .and_then(Value::as_bool)
        .ok_or_else(invalid)?;
    let bv = v.get("box").ok_or_else(invalid)?;
    let mut b = Box2I::default();
    if !bv.is_null() {
        fields(bv, &["position", "size"])?;
        let pos = pair(bv.get("position").ok_or_else(invalid)?)?;
        let size = pair(bv.get("size").ok_or_else(invalid)?)?;
        let x = i32::try_from(pos[0]).map_err(|_| invalid())?;
        let y = i32::try_from(pos[1]).map_err(|_| invalid())?;
        b.set_origin(Vector2::new(x, y));
        b.set_size(Vector2::new(size[0], size[1]));
    }
    let mut item = BoardEdgesBoundingItem::new(b);
    // Mutate the original constructor value and a returned value: neither aliases m_box.
    b.set_origin_xy(7, 9);
    b.set_size_xy(11, 13);
    let direct = dump(item.view_bbox()?);
    let mut returned = item.view_bbox()?;
    returned.set_origin_xy(17, 19);
    returned.set_size_xy(23, 29);
    let base: &dyn ViewItem = &item;
    base.view_draw(layer, None)?;
    let result = json!({"direct":direct,"base":dump(base.view_bbox()?),"class":base.get_class()?.units(),"layers":base.view_get_layers()?,"lod_bits":format!("{:016x}",base.view_get_lod(layer,None)?.to_bits()),"sch":base.view_item().is_sch_item(),"board":base.view_item().is_board_item(),"private_null":base.view_item().view_priv_data().is_none(),"transparency_bits":format!("{:016x}",base.view_item().forced_transparency().to_bits())});
    if dispose {
        item.destroy()?;
    }
    Ok(result)
}
