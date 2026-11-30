// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.view.application.thin.replacement.p001` (the header bodies of
//! `include/view/view_item.h`, `view_group.h`, `view_overlay.h` and `view_rtree.h`). It mirrors
//! `port/oracle/shims/view_headers_p001.cpp` request for request, with the same validation
//! order and messages:
//!
//! - `constants`: the `VIEW_UPDATE_FLAGS` and `VIEW_VISIBILITY_FLAGS` enumerators and the
//!   `LOD_HIDE` / `LOD_SHOW` bits;
//! - `item`: constructs one `VIEW_ITEM` (zero, one or two constructor arguments, the rest
//!   defaulted) of a subclass that only implements the pure virtuals, then runs a program of
//!   member calls on it, the virtual ones through the base;
//! - `rtree`: runs a program of `VIEW_RTREE` member calls on one tree, items being indices of
//!   distinct items (or null) and boxes `[x, y, w, h]` (`BOX2I()`, `SetOrigin( x, y )`,
//!   `SetSize( w, h )`), `"max"` (`SetMaximum()`) or `"default"` (`BOX2I()`);
//! - `group`: constructs one `VIEW_GROUP( nullptr )` and runs `SetLayer` and `ViewGetLayers`;
//! - `overlay`: constructs one `VIEW_OVERLAY` and runs its colour getters and setters, a colour
//!   being the bits of `r`, `g`, `b`, `a`.
//!
//! Both constructors are defined in `common/view/view_group.cpp` and `view_overlay.cpp` (unit
//! `common.view.application.ui.p002`), so every `group` and `overlay` request defers there;
//! the continuation after the constructor is the one the oracle runs.
//!
//! A program whose evaluation reaches undefined signed arithmetic (a `BOX2I` getter or
//! `Normalize` overflowing `ecoord_type`) is refused with `invalid_input`
//! "undefined view operation" when it reaches that call. Doubles are their IEEE bits as 16
//! lower-case hex digits.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::Box2I;
use kicad_rtree::Branches;
use kicad_view::view_group::ViewGroup;
use kicad_view::view_item::{
    view_update_flags as u, view_visibility_flags as v, ViewItem, ViewItemBase, LOD_HIDE, LOD_SHOW,
};
use kicad_view::view_overlay::{Color4D, ViewOverlay};
use kicad_view::view_rtree::ViewRtree;
use kicad_view::{ViewError, ViewItemId, WxString, UNIT};
use serde_json::{json, Map, Value};

/// Most steps in one program, entries in one bulk load and distinct items one tree program
/// names (shared with the C++ adapter).
pub const LIMIT: usize = 4096;
const UNDEFINED: &str = "undefined view operation";

enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
impl From<String> for Error {
    fn from(v: String) -> Self {
        Self::Invalid(v)
    }
}
impl From<&str> for Error {
    fn from(v: &str) -> Self {
        Self::Invalid(v.into())
    }
}
impl From<ViewError> for Error {
    fn from(e: ViewError) -> Self {
        match e {
            ViewError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            ViewError::Box(_) => Self::Invalid(UNDEFINED.into()),
            // The program's bounds keep every tree inside its budgets; any other refusal is
            // reported verbatim so that it can never pass for a reference result.
            ViewError::Rtree(e) => Self::Invalid(format!("view R-tree: {e}")),
            ViewError::ResourceLimit { .. } => Self::Invalid(format!("{e}")),
            // No header body this adapter runs reaches an undefined index.
            ViewError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
        }
    }
}

fn keys(v: &Map<String, Value>, fields: &[&str]) -> Result<(), String> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn object(v: &Value) -> Result<&Map<String, Value>, String> {
    v.as_object().ok_or_else(|| "expected object".to_string())
}
fn get<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a Value, String> {
    v.get(name)
        .ok_or_else(|| "unexpected or missing field".to_string())
}
fn op(v: &Map<String, Value>) -> Result<&str, String> {
    v.get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "expected op string".to_string())
}
fn int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn int64(v: &Value) -> Result<i64, String> {
    v.as_i64().ok_or_else(|| "integer out of range".into())
}
fn boolean(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
fn array(v: &Value) -> Result<&Vec<Value>, String> {
    v.as_array().ok_or_else(|| "expected array".into())
}
fn decode_bits(v: &Value) -> Result<f64, String> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| "invalid hex".into())
}
fn bits(v: f64) -> Value {
    json!(format!("{:016x}", v.to_bits()))
}
fn steps(v: &Value) -> Result<&Vec<Value>, String> {
    let steps = array(v)?;
    if steps.len() > LIMIT {
        return Err("too many steps".into());
    }
    Ok(steps)
}

/// A `VIEW_ITEM` subclass that only implements the pure virtuals, so that every other member
/// keeps the header's body. Its own bodies are never observed.
struct TestItem {
    base: ViewItemBase,
}
impl ViewItem for TestItem {
    fn view_item(&self) -> &ViewItemBase {
        &self.base
    }
    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.base
    }
    fn get_class(&self) -> Result<WxString, ViewError> {
        Ok(WxString::default())
    }
    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        Ok(Box2I::default())
    }
    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        Ok(Vec::new())
    }
}

fn constants() -> Value {
    json!({
        "update_flags": [u::NONE, u::APPEARANCE, u::COLOR, u::GEOMETRY, u::LAYERS,
                         u::INITIAL_ADD, u::REPAINT, u::ALL],
        "visibility_flags": [v::VISIBLE, v::HIDDEN, v::OVERLAY_HIDDEN],
        "lod_hide": bits(LOD_HIDE),
        "lod_show": bits(LOD_SHOW),
    })
}

fn item(input: &Map<String, Value>) -> Result<Value, Error> {
    keys(input, &["op", "args", "steps"])?;
    let args = array(get(input, "args")?)?;
    let base = match args.as_slice() {
        [] => ViewItemBase::default(),
        [sch] => ViewItemBase::new_sch(boolean(sch)?),
        [sch, board] => ViewItemBase::new(boolean(sch)?, boolean(board)?),
        _ => return Err("too many arguments".into()),
    };
    let mut item = TestItem { base };
    let mut out = Vec::new();
    for step in steps(get(input, "steps")?)? {
        let step = object(step)?;
        let value = match op(step)? {
            "is_sch_item" => {
                keys(step, &["op"])?;
                json!(item.view_item().is_sch_item())
            }
            "is_board_item" => {
                keys(step, &["op"])?;
                json!(item.view_item().is_board_item())
            }
            "view_priv_data" => {
                keys(step, &["op"])?;
                match item.view_item().view_priv_data() {
                    None => Value::Null,
                    Some(_) => json!("non-null"),
                }
            }
            "set_forced_transparency" => {
                keys(step, &["op", "value"])?;
                let value = decode_bits(get(step, "value")?)?;
                item.view_item_mut().set_forced_transparency(value);
                Value::Null
            }
            "get_forced_transparency" => {
                keys(step, &["op"])?;
                bits(item.view_item().forced_transparency())
            }
            "view_get_lod" => {
                keys(step, &["op", "layer"])?;
                let layer = int(get(step, "layer")?)?;
                let dynamic: &dyn ViewItem = &item;
                bits(dynamic.view_get_lod(layer, None)?)
            }
            "view_draw" => {
                keys(step, &["op", "layer"])?;
                let layer = int(get(step, "layer")?)?;
                let dynamic: &dyn ViewItem = &item;
                dynamic.view_draw(layer, None)?;
                Value::Null
            }
            _ => return Err("unknown operation".into()),
        };
        out.push(value);
    }
    Ok(json!({ "steps": out }))
}

fn read_item(v: &Value) -> Result<Option<ViewItemId>, String> {
    if v.is_null() {
        return Ok(None);
    }
    match v.as_u64() {
        Some(n) if n < LIMIT as u64 => Ok(Some(ViewItemId(n))),
        _ => Err("invalid item".into()),
    }
}
fn write_item(item: Option<ViewItemId>) -> Value {
    item.map_or(Value::Null, |i| json!(i.0))
}

/// `[x, y, w, h]`, `"max"` or `"default"`.
fn read_box(v: &Value) -> Result<Box2I, String> {
    let mut b = Box2I::default();
    match v {
        Value::String(s) if s == "default" => {}
        Value::String(s) if s == "max" => b.set_maximum(),
        Value::Array(a) => match a.as_slice() {
            [x, y, w, h] => {
                let (x, y) = (int(x)?, int(y)?);
                let (w, h) = (int64(w)?, int64(h)?);
                b.set_origin_xy(x, y);
                b.set_size_xy(w, h);
            }
            _ => return Err("expected box".into()),
        },
        _ => return Err("expected box".into()),
    }
    Ok(b)
}

/// Generous host budgets: a program never stores more than `LIMIT` entries.
const MAX_ENTRIES: usize = 1 << 16;
const MAX_NODES: usize = 1 << 16;

/// Runs an rtree program; `branches` receives the tree's branch diagnostics when it succeeds.
fn rtree(input: &Map<String, Value>, branches: &mut Option<Branches>) -> Result<Value, Error> {
    keys(input, &["op", "steps"])?;
    let mut tree = ViewRtree::new(MAX_ENTRIES, MAX_NODES)?;
    let mut out = Vec::new();
    for step in steps(get(input, "steps")?)? {
        let step = object(step)?;
        let value = match op(step)? {
            "insert" => {
                keys(step, &["op", "item", "box"])?;
                let item = read_item(get(step, "item")?)?;
                let b = read_box(get(step, "box")?)?;
                tree.insert(item, &b)?;
                Value::Null
            }
            "remove" => {
                keys(step, &["op", "item", "box"])?;
                let item = read_item(get(step, "item")?)?;
                let b = get(step, "box")?;
                let b = if b.is_null() {
                    None
                } else {
                    Some(read_box(b)?)
                };
                tree.remove(item, b.as_ref())?;
                Value::Null
            }
            "query" => {
                keys(step, &["op", "box", "stop"])?;
                let b = read_box(get(step, "box")?)?;
                let stop = get(step, "stop")?
                    .as_u64()
                    .filter(|n| *n <= LIMIT as u64)
                    .ok_or("integer out of range")?;
                let mut hits = Vec::new();
                let mut visitor = |item: Option<ViewItemId>| {
                    hits.push(write_item(item));
                    stop == 0 || (hits.len() as u64) < stop
                };
                tree.query(&b, &mut visitor)?;
                Value::Array(hits)
            }
            "remove_all" => {
                keys(step, &["op"])?;
                tree.remove_all()?;
                Value::Null
            }
            "bulk_load" => {
                keys(step, &["op", "entries"])?;
                let entries = array(get(step, "entries")?)?;
                if entries.len() > LIMIT {
                    return Err("too many entries".into());
                }
                let mut items = Vec::new();
                for entry in entries {
                    match array(entry)?.as_slice() {
                        [item, b] => items.push((read_item(item)?, read_box(b)?)),
                        _ => return Err("expected entry".into()),
                    }
                }
                tree.bulk_load(&items)?;
                Value::Null
            }
            "is_empty" => {
                keys(step, &["op"])?;
                json!(tree.is_empty())
            }
            _ => return Err("unknown operation".into()),
        };
        out.push(value);
    }
    *branches = Some(tree.tree().branches().clone());
    Ok(json!({ "steps": out }))
}

fn read_color(v: &Value) -> Result<Color4D, String> {
    match v.as_array().map(Vec::as_slice) {
        Some([r, g, b, a]) => Ok(Color4D {
            r: decode_bits(r)?,
            g: decode_bits(g)?,
            b: decode_bits(b)?,
            a: decode_bits(a)?,
        }),
        _ => Err("expected color".into()),
    }
}
fn color(c: &Color4D) -> Value {
    json!([bits(c.r), bits(c.g), bits(c.b), bits(c.a)])
}

fn group(input: &Map<String, Value>) -> Result<Value, Error> {
    keys(input, &["op", "steps"])?;
    let mut group = ViewGroup::new(None)?;
    let mut out = Vec::new();
    for step in steps(get(input, "steps")?)? {
        let step = object(step)?;
        let value = match op(step)? {
            "set_layer" => {
                keys(step, &["op", "layer"])?;
                group.set_layer(int(get(step, "layer")?)?);
                Value::Null
            }
            "view_get_layers" => {
                keys(step, &["op"])?;
                json!(group.view_get_layers()?)
            }
            _ => return Err("unknown operation".into()),
        };
        out.push(value);
    }
    Ok(json!({ "steps": out }))
}

fn overlay(input: &Map<String, Value>) -> Result<Value, Error> {
    keys(input, &["op", "steps"])?;
    let mut overlay = ViewOverlay::new()?;
    let mut out = Vec::new();
    for step in steps(get(input, "steps")?)? {
        let step = object(step)?;
        let value = match op(step)? {
            "get_stroke_color" => {
                keys(step, &["op"])?;
                color(overlay.get_stroke_color())
            }
            "get_fill_color" => {
                keys(step, &["op"])?;
                color(overlay.get_fill_color())
            }
            name @ ("set_stroke_color" | "set_fill_color") => {
                keys(step, &["op", "color"])?;
                let c = read_color(get(step, "color")?)?;
                if name == "set_stroke_color" {
                    overlay.set_stroke_color(&c)?;
                } else {
                    overlay.set_fill_color(&c)?;
                }
                Value::Null
            }
            _ => return Err("unknown operation".into()),
        };
        out.push(value);
    }
    Ok(json!({ "steps": out }))
}

fn run(input: &Value) -> Result<Value, Error> {
    let v = object(input)?;
    match op(v)? {
        "constants" => {
            keys(v, &["op"])?;
            Ok(constants())
        }
        "item" => item(v),
        "rtree" => rtree(v, &mut None),
        "group" => group(v),
        "overlay" => overlay(v),
        _ => Err("unknown operation".into()),
    }
}

/// One request line to one reply value, in the shared shim protocol.
pub fn dispatch(line: &str) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"case":case,"error":{"kind":kind,"message":message},"unit":unit});
    let request = match kicad_difftest::request::parse(line) {
        Ok(request) => request,
        Err(_) => {
            return failure(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    if let Some(value) = request.get("unit").filter(|v| v.is_string()) {
        unit = value.clone();
    }
    if let Some(value) = request.get("case").filter(|v| v.is_string()) {
        case = value.clone();
    }
    let shaped = request
        .as_object()
        .is_some_and(|o| keys(o, &["unit", "case", "input"]).is_ok());
    if !shaped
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
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
        Err(Error::Invalid(message)) => failure(unit, case, "invalid_input", &message),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream},"unit":unit})
        }
    }
}

/// The R-tree branch diagnostics a successful `rtree` request reached (corpus coverage
/// evidence only; never part of a reply).
pub fn rtree_branches(line: &str) -> Option<Branches> {
    let request = kicad_difftest::request::parse(line).ok()?;
    let input = request.get("input")?.as_object()?;
    if input.get("op")?.as_str()? != "rtree" {
        return None;
    }
    let mut branches = None;
    rtree(input, &mut branches).ok()?;
    branches
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
