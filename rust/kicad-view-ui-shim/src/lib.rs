// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.view.application.ui.p001` (the header bodies of
//! `include/view/view.h` and `include/view/view_controls.h`). It mirrors
//! `port/oracle/shims/view_p001.cpp` request for request, with the same validation order and
//! messages:
//!
//! - `constants`: `VIEW_MAX_LAYERS`, `TOP_LAYER_MODIFIER`, `MAX_LAYERS_FOR_VIEW`, the
//!   `RENDER_TARGET` values and the `SCALE_USE` member defaults;
//! - `construct`: `VIEW()`, which defers (`common.view.application.ui.p001`);
//! - `view`: the state a genuine `VIEW()` leaves ([`view_fixture`]), the protected-member
//!   assignments of `state`, then a program of member calls; each step's value, every
//!   `wxOnAssert` call and the final snapshot;
//! - `vc_settings`: `VC_SETTINGS()`, which defers at `Reset()`;
//! - `controls`: a `VIEW_CONTROLS` subclass implementing only the pure virtuals, on a null or
//!   non-null view, with every setting assigned from `settings` (or, when that is null, the
//!   default-constructed settings, which defer);
//!
//! A program stops at the first step that defers. Undefined evaluations are refused with
//! `invalid_input` "undefined view operation" when the step reaching them is read. Doubles are
//! their IEEE bits as 16 lower-case hex digits, floats as 8.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use core::cell::{Cell, RefCell};
use kicad_math::{Box2D, Box2I, Vector2D};
use kicad_view::view::{
    compare_rendering_order, BaseSet, GalId, PainterId, RenderTarget, ScaleUse, View, ViewId,
    ViewLayer, MAX_LAYERS_FOR_VIEW, TARGETS_NUMBER, TOP_LAYER_MODIFIER, VIEW_MAX_LAYERS,
};
use kicad_view::view_controls::{
    MouseDragAction, VcSettings, ViewControls, ViewControlsBase, DEFAULT_FORCED_POSITION,
};
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::view_rtree::ViewRtree;
use kicad_view::{ViewError, ViewItemId, WxAssert, WxString, VIEW_HEADER_UNIT};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// Most steps in one program, layers in one report and distinct stand-in pointers (shared with
/// the C++ adapter).
pub const LIMIT: usize = 4096;
const UNDEFINED: &str = "undefined view operation";
/// The `VIEW_RTREE` budgets of the fixture's layer trees (no request inserts into them).
const RTREE_BUDGET: usize = 65536;
/// The identity this adapter gives every view it builds.
const THIS: ViewId = ViewId(1);
/// The item identity standing for `VIEW()`'s preview group in its item lists.
const PREVIEW: ViewItemId = ViewItemId(0);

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
            ViewError::Box(_) | ViewError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
            // No header body here touches an R-tree; reported verbatim so that it can never
            // pass for a reference result.
            ViewError::Rtree(e) => Self::Invalid(format!("view R-tree: {e}")),
            ViewError::ResourceLimit { .. } => Self::Invalid(format!("{e}")),
        }
    }
}

fn keys(v: &Map<String, Value>, fields: &[&str]) -> Result<(), String> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn allow_keys(v: &Map<String, Value>, allowed: &[&str]) -> Result<(), String> {
    if v.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn object(v: &Value) -> Result<&Map<String, Value>, String> {
    v.as_object().ok_or_else(|| "expected object".to_string())
}
fn array(v: &Value) -> Result<&Vec<Value>, String> {
    v.as_array().ok_or_else(|| "expected array".into())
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
fn int64(v: &Value) -> Result<i64, String> {
    v.as_i64().ok_or_else(|| "integer out of range".into())
}
fn int(v: &Value) -> Result<i32, String> {
    i32::try_from(int64(v)?).map_err(|_| "integer out of range".into())
}
fn boolean(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
fn hex(v: &Value, digits: usize) -> Result<u64, String> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != digits || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16).map_err(|_| "invalid hex".into())
}
fn decode_bits(v: &Value) -> Result<f64, String> {
    hex(v, 16).map(f64::from_bits)
}
fn decode_bits32(v: &Value) -> Result<f32, String> {
    let n = u32::try_from(hex(v, 8)?).map_err(|_| "invalid hex".to_string())?;
    Ok(f32::from_bits(n))
}
fn bits(v: f64) -> Value {
    json!(format!("{:016x}", v.to_bits()))
}
fn bits32(v: f32) -> Value {
    json!(format!("{:08x}", v.to_bits()))
}
fn read_vector(v: &Value) -> Result<Vector2D, String> {
    match array(v)
        .map_err(|_| "expected vector".to_string())?
        .as_slice()
    {
        [x, y] => Ok(Vector2D::new(decode_bits(x)?, decode_bits(y)?)),
        _ => Err("expected vector".into()),
    }
}
fn vector(v: Vector2D) -> Value {
    json!([bits(v.x), bits(v.y)])
}
/// `{"pos": vector, "size": vector}`: `BOX2D()`, `SetOrigin( pos )`, `SetSize( size )`.
fn read_box_d(v: &Value) -> Result<Box2D, String> {
    let b = object(v)?;
    keys(b, &["pos", "size"])?;
    let mut out = Box2D::default();
    out.set_origin(read_vector(get(b, "pos")?)?);
    out.set_size(read_vector(get(b, "size")?)?);
    Ok(out)
}
fn box_d(b: &Box2D) -> Value {
    json!({"pos": vector(b.origin()), "size": vector(b.size())})
}
/// `[x, y, w, h]`: `BOX2I()`, `SetOrigin( x, y )`, `SetSize( w, h )`.
fn read_box_i(v: &Value) -> Result<Box2I, String> {
    let a = match v.as_array() {
        Some(a) if a.len() == 4 => a,
        _ => return Err("expected box".into()),
    };
    let (Some(x), Some(y), Some(w), Some(h)) = (a.first(), a.get(1), a.get(2), a.get(3)) else {
        return Err("expected box".into());
    };
    let (x, y, w, h) = (int(x)?, int(y)?, int64(w)?, int64(h)?);
    let mut b = Box2I::default();
    b.set_origin_xy(x, y);
    b.set_size_xy(w, h);
    Ok(b)
}
/// `ecoord_type( coord ) + size`, as `GetRight()`/`GetBottom()` evaluate it.
fn guard_sum(coord: i32, size: i64) -> Result<(), String> {
    i64::from(coord)
        .checked_add(size)
        .map(|_| ())
        .ok_or_else(|| UNDEFINED.into())
}
fn steps(v: &Value) -> Result<&Vec<Value>, String> {
    let steps = array(v)?;
    if steps.len() > LIMIT {
        return Err("too many steps".into());
    }
    Ok(steps)
}
fn read_report(v: &Value) -> Result<Vec<i32>, String> {
    let report = array(v)?;
    if report.len() > LIMIT {
        return Err("too many layers".into());
    }
    report.iter().map(int).collect()
}
fn stand_in(v: &Value) -> Result<Option<u64>, String> {
    if v.is_null() {
        return Ok(None);
    }
    match v.as_u64() {
        Some(n) if n < LIMIT as u64 => Ok(Some(n)),
        _ => Err("invalid pointer".into()),
    }
}
fn read_target(v: &Value) -> Result<RenderTarget, String> {
    RenderTarget::new(int(v)?).map_err(|_| UNDEFINED.into())
}

/// The state a genuine `VIEW()` (common/view/view.cpp) leaves, as far as the header bodies read
/// it, rebuilt because
/// the port's `View::new` defers: 2048 layers with ids and rendering orders `0..2048`, visible,
/// cached and empty-flagged, ordered by descending rendering order; `MarkDirty()`; and the
/// preview group added on its layer (`m_nextDrawPriority` 1, one pending update). Every `view`
/// reply's snapshot compares these values with the oracle's genuine view. The layer R-trees
/// are empty (the oracle's preview layer holds the group; no body here queries a tree).
pub fn view_fixture() -> Result<View, ViewError> {
    let mut layers = BTreeMap::new();
    for ii in 0..VIEW_MAX_LAYERS {
        layers.insert(
            ii,
            ViewLayer {
                visible: true,
                display_only: false,
                diff_layer: false,
                has_negatives: false,
                items: Some(Rc::new(RefCell::new(ViewRtree::new(
                    RTREE_BUDGET,
                    RTREE_BUDGET,
                )?))),
                rendering_order: ii,
                id: ii,
                target: RenderTarget::CACHED,
                required_layers: BTreeSet::new(),
            },
        );
    }
    let mut ordered_layers: Vec<i32> = layers.keys().copied().collect();
    ordered_layers.reverse();
    let mut boundary = Box2D::default();
    // lowest() / 2 + epsilon() and max() - epsilon() in int (epsilon() is 0).
    let pos = f64::from(i32::MIN / 2);
    let size = f64::from(i32::MAX);
    boundary.set_origin_xy(pos, pos);
    boundary.set_size_xy(size, size);
    Ok(View {
        this: THIS,
        preview: None,
        owned_items: Vec::new(),
        enable_order_modifier: true,
        layers,
        ordered_layers,
        all_items: Rc::new(RefCell::new(vec![Some(PREVIEW)])),
        top_layers: BTreeSet::new(),
        center: Vector2D::new(0.0, 0.0),
        scale: 4.0,
        boundary,
        min_scale: 0.2,
        max_scale: 50000.0,
        mirror_x: false,
        mirror_y: false,
        layer_visibility_cache: BaseSet::new(2048).map_err(ViewError::from)?,
        layer_cached_flag_cache: BaseSet::new(2048).map_err(ViewError::from)?,
        layer_caches_stale: true,
        painter: None,
        gal: None,
        dirty_targets: [true; 4],
        target_edited: [true; 4],
        use_draw_priority: false,
        next_draw_priority: 1,
        reverse_draw_order: false,
        has_pending_item_updates: Cell::new(true),
        pending_items: RefCell::new(vec![Some(PREVIEW)]),
        defer_retained_placement: false,
        deferred_retained_placements: Vec::new(),
        replaced_retained_groups: BTreeMap::new(),
        pending_list_incomplete: Cell::new(false),
        scene_layers_stale: true,
        scale_use: [ScaleUse::default(); 4],
        scale_read: Cell::new(false),
        kept_scale_use: None,
        lod_refresh_layers: Vec::new(),
        lod_probe_layer: Cell::new(-1),
        lod_reads: RefCell::new(BTreeMap::new()),
        camera_dirty_only: false,
    })
}

fn read_flags(v: &Value) -> Result<[bool; 4], String> {
    match array(v)?.as_slice() {
        [a, b, c, d] => Ok([boolean(a)?, boolean(b)?, boolean(c)?, boolean(d)?]),
        _ => Err("expected four flags".into()),
    }
}

/// The protected-member assignments of a request's `state`, in the C++ adapter's order.
fn apply_state(view: &mut View, state: &Value) -> Result<(), String> {
    let state = object(state)?;
    allow_keys(
        state,
        &[
            "dirty_targets",
            "target_edited",
            "camera_dirty_only",
            "scale",
            "scale_read",
            "center",
            "boundary",
            "min_scale",
            "max_scale",
            "mirror_x",
            "mirror_y",
            "painter",
            "gal",
            "use_draw_priority",
            "reverse_draw_order",
            "next_draw_priority",
            "has_pending_item_updates",
            "layer_caches_stale",
            "scene_layers_stale",
            "lod_probe_layer",
            "enable_order_modifier",
            "layer_visibility_cache",
            "layers",
        ],
    )?;
    if let Some(v) = state.get("dirty_targets") {
        view.dirty_targets = read_flags(v)?;
    }
    if let Some(v) = state.get("target_edited") {
        view.target_edited = read_flags(v)?;
    }
    if let Some(v) = state.get("camera_dirty_only") {
        view.camera_dirty_only = boolean(v)?;
    }
    if let Some(v) = state.get("scale") {
        view.scale = decode_bits(v)?;
    }
    if let Some(v) = state.get("scale_read") {
        view.scale_read.set(boolean(v)?);
    }
    if let Some(v) = state.get("center") {
        view.center = read_vector(v)?;
    }
    if let Some(v) = state.get("boundary") {
        view.boundary = read_box_d(v)?;
    }
    if let Some(v) = state.get("min_scale") {
        view.min_scale = decode_bits(v)?;
    }
    if let Some(v) = state.get("max_scale") {
        view.max_scale = decode_bits(v)?;
    }
    if let Some(v) = state.get("mirror_x") {
        view.mirror_x = boolean(v)?;
    }
    if let Some(v) = state.get("mirror_y") {
        view.mirror_y = boolean(v)?;
    }
    if let Some(v) = state.get("painter") {
        view.painter = stand_in(v)?.map(PainterId);
    }
    if let Some(v) = state.get("gal") {
        view.gal = stand_in(v)?.map(GalId);
    }
    if let Some(v) = state.get("use_draw_priority") {
        view.use_draw_priority = boolean(v)?;
    }
    if let Some(v) = state.get("reverse_draw_order") {
        view.reverse_draw_order = boolean(v)?;
    }
    if let Some(v) = state.get("next_draw_priority") {
        view.next_draw_priority = int(v)?;
    }
    if let Some(v) = state.get("has_pending_item_updates") {
        view.has_pending_item_updates.set(boolean(v)?);
    }
    if let Some(v) = state.get("layer_caches_stale") {
        view.layer_caches_stale = boolean(v)?;
    }
    if let Some(v) = state.get("scene_layers_stale") {
        view.scene_layers_stale = boolean(v)?;
    }
    if let Some(v) = state.get("lod_probe_layer") {
        view.lod_probe_layer.set(int(v)?);
    }
    if let Some(v) = state.get("enable_order_modifier") {
        view.enable_order_modifier = boolean(v)?;
    }
    if let Some(v) = state.get("layer_visibility_cache") {
        let set = array(v)?;
        if set.len() > 2048 {
            return Err("too many layers".into());
        }
        view.layer_visibility_cache = BaseSet::new(2048).map_err(|e| e.to_string())?;
        for raw in set {
            let pos = int(raw)?;
            let pos = usize::try_from(pos)
                .ok()
                .filter(|&p| p < 2048)
                .ok_or("invalid layer")?;
            view.layer_visibility_cache
                .assign(pos as u64, true)
                .map_err(|_| "invalid layer")?;
        }
    }
    if let Some(v) = state.get("layers") {
        let layers = array(v)?;
        if layers.len() > 2048 {
            return Err("too many layers".into());
        }
        for raw in layers {
            let spec = object(raw)?;
            allow_keys(
                spec,
                &[
                    "key",
                    "visible",
                    "display_only",
                    "diff_layer",
                    "has_negatives",
                    "rendering_order",
                    "id",
                    "target",
                ],
            )?;
            let key = int(get(spec, "key")?)?;
            let l = view.layers.get_mut(&key).ok_or("invalid layer")?;
            if let Some(v) = spec.get("visible") {
                l.visible = boolean(v)?;
            }
            if let Some(v) = spec.get("display_only") {
                l.display_only = boolean(v)?;
            }
            if let Some(v) = spec.get("diff_layer") {
                l.diff_layer = boolean(v)?;
            }
            if let Some(v) = spec.get("has_negatives") {
                l.has_negatives = boolean(v)?;
            }
            if let Some(v) = spec.get("rendering_order") {
                l.rendering_order = int(v)?;
            }
            if let Some(v) = spec.get("id") {
                l.id = int(v)?;
            }
            if let Some(v) = spec.get("target") {
                l.target = read_target(v)?;
            }
        }
    }
    Ok(())
}

fn snapshot(view: &View, report: &[i32]) -> Value {
    let layers: Vec<Value> = report
        .iter()
        .map(|key| match view.layers.get(key) {
            None => Value::Null,
            Some(l) => json!({
                "visible": l.visible,
                "display_only": l.display_only,
                "diff_layer": l.diff_layer,
                "has_negatives": l.has_negatives,
                "items": l.items.is_some(),
                "rendering_order": l.rendering_order,
                "id": l.id,
                "target": l.target.value(),
                "required_layers": l.required_layers.iter().collect::<Vec<_>>(),
            }),
        })
        .collect();
    let cache: Vec<u64> = (0..view.layer_visibility_cache.size())
        .filter(|&i| view.layer_visibility_cache.get(i).unwrap_or(false))
        .collect();
    let ordered_id = |key: Option<&i32>| match key.and_then(|k| view.layers.get(k)) {
        Some(l) => json!(l.id),
        None => Value::Null,
    };
    json!({
        "dirty_targets": view.dirty_targets,
        "target_edited": view.target_edited,
        "camera_dirty_only": view.camera_dirty_only,
        "scale": bits(view.scale),
        "scale_read": view.scale_read.get(),
        "center": vector(view.center),
        "boundary": box_d(&view.boundary),
        "min_scale": bits(view.min_scale),
        "max_scale": bits(view.max_scale),
        "mirror_x": view.mirror_x,
        "mirror_y": view.mirror_y,
        "painter": view.painter.map(|p| p.0),
        "gal": view.gal.map(|g| g.0),
        "use_draw_priority": view.use_draw_priority,
        "reverse_draw_order": view.reverse_draw_order,
        "next_draw_priority": view.next_draw_priority,
        "has_pending_item_updates": view.has_pending_item_updates.get(),
        "layer_caches_stale": view.layer_caches_stale,
        "scene_layers_stale": view.scene_layers_stale,
        "lod_probe_layer": view.lod_probe_layer.get(),
        "enable_order_modifier": view.enable_order_modifier,
        "layer_count": view.layers.len(),
        "ordered_layer_count": view.ordered_layers.len(),
        "ordered_first": ordered_id(view.ordered_layers.first()),
        "ordered_last": ordered_id(view.ordered_layers.last()),
        "top_layers": view.top_layers.len(),
        "layer_visibility_cache_size": view.layer_visibility_cache.size(),
        "layer_visibility_cache": cache,
        "layers": layers,
    })
}

/// A `VIEW_ITEM` subclass that only implements the pure virtuals, for the default `ViewGetLOD`
/// and `ViewDraw` bodies with a non-null view.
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

/// The recording `wxOnAssert` host of a program: it returns, as wx's default handler does.
struct Recorder {
    calls: Vec<Value>,
    step: usize,
}
impl Recorder {
    fn record(&mut self, a: &WxAssert) -> Result<(), ViewError> {
        self.calls.push(json!({
            "step": self.step,
            "line": a.line,
            "function": a.function,
            "condition": a.condition,
            "message": a.message,
        }));
        Ok(())
    }
}

/// A step whose C++ evaluation dereferences the stand-in GAL is undefined.
fn guard_gal(view: &View) -> Result<(), String> {
    if view.gal.is_some() {
        return Err(UNDEFINED.into());
    }
    Ok(())
}

/// `noteLodRead( aLayer )` indexes its vector of `VIEW_MAX_LAYERS` flags with
/// `m_lodProbeLayer`.
fn guard_lod_read(view: &View, layer: i32) -> Result<(), String> {
    let probe = view.lod_probe_layer.get();
    if probe >= 0 && (0..VIEW_MAX_LAYERS).contains(&layer) && probe >= VIEW_MAX_LAYERS {
        return Err(UNDEFINED.into());
    }
    Ok(())
}

fn view_step(view: &mut View, step: &Value, rec: &mut Recorder) -> Result<Value, Error> {
    let step = object(step)?;
    let name = op(step)?;
    let mut host = |a: &WxAssert| rec.record(a);
    Ok(match name {
        "get_gal" => {
            keys(step, &["op"])?;
            json!(view.get_gal().map(|g| g.0))
        }
        "set_painter" => {
            keys(step, &["op", "painter"])?;
            view.set_painter(stand_in(get(step, "painter")?)?.map(PainterId));
            Value::Null
        }
        "get_painter" => {
            keys(step, &["op"])?;
            json!(view.get_painter().map(|p| p.0))
        }
        "is_mirrored_x" => {
            keys(step, &["op"])?;
            json!(view.is_mirrored_x())
        }
        "is_mirrored_y" => {
            keys(step, &["op"])?;
            json!(view.is_mirrored_y())
        }
        "get_scale" => {
            keys(step, &["op"])?;
            bits(view.get_scale())
        }
        "set_boundary_d" => {
            keys(step, &["op", "box"])?;
            view.set_boundary_d(&read_box_d(get(step, "box")?)?);
            Value::Null
        }
        "set_boundary_i" => {
            keys(step, &["op", "box"])?;
            let b = read_box_i(get(step, "box")?)?;
            guard_sum(b.x(), b.width())?;
            guard_sum(b.y(), b.height())?;
            view.set_boundary_i(&b)?;
            Value::Null
        }
        "get_boundary" => {
            keys(step, &["op"])?;
            box_d(view.get_boundary())
        }
        "set_scale_limits" => {
            keys(step, &["op", "maximum", "minimum"])?;
            let maximum = decode_bits(get(step, "maximum")?)?;
            let minimum = decode_bits(get(step, "minimum")?)?;
            view.set_scale_limits_with(maximum, minimum, &mut host)?;
            Value::Null
        }
        "get_center" => {
            keys(step, &["op"])?;
            vector(view.get_center())
        }
        "set_layer_visible"
        | "set_layer_diff"
        | "set_layer_has_negatives"
        | "set_layer_display_only" => {
            // The boolean argument is optional: its absence is the default argument.
            allow_keys(step, &["op", "layer", "value"])?;
            let key = int(get(step, "layer")?)?;
            let value = match step.get("value") {
                Some(v) => boolean(v)?,
                None => default_of(name),
            };
            let l = view.layers.get(&key);
            match name {
                "set_layer_visible" => {
                    if l.is_some_and(|l| l.visible != value) {
                        guard_gal(view)?;
                    }
                    view.set_layer_visible_with(key, value, &mut host)?;
                }
                "set_layer_diff" => {
                    if l.is_some_and(|l| l.diff_layer != value && l.target == RenderTarget::CACHED)
                    {
                        guard_gal(view)?;
                    }
                    view.set_layer_diff_with(key, value, &mut host)?;
                }
                "set_layer_has_negatives" => {
                    if l.is_some_and(|l| l.has_negatives != value) {
                        guard_gal(view)?;
                    }
                    view.set_layer_has_negatives_with(key, value, &mut host)?;
                }
                _ => view.set_layer_display_only(key, value),
            }
            Value::Null
        }
        "set_layer_target" => {
            keys(step, &["op", "layer", "target"])?;
            let key = int(get(step, "layer")?)?;
            let target = read_target(get(step, "target")?)?;
            if view.layers.get(&key).is_some_and(|l| l.target != target) {
                guard_gal(view)?;
            }
            view.set_layer_target_with(key, target, &mut host)?;
            Value::Null
        }
        "is_layer_visible" | "is_layer_visible_cached" => {
            keys(step, &["op", "layer"])?;
            let key = int(get(step, "layer")?)?;
            guard_lod_read(view, key)?;
            if name == "is_layer_visible" {
                json!(view.is_layer_visible(key)?)
            } else {
                if u64::try_from(key).map_or(true, |k| k >= view.layer_visibility_cache.size()) {
                    return Err(UNDEFINED.into());
                }
                json!(view.is_layer_visible_cached(key)?)
            }
        }
        "is_dirty" => {
            keys(step, &["op"])?;
            json!(view.is_dirty())
        }
        "is_target_dirty" | "mark_target_dirty" | "mark_target_clean" => {
            keys(step, &["op", "target"])?;
            let target = int(get(step, "target")?)?;
            if target < 0 {
                return Err(UNDEFINED.into());
            }
            match name {
                "is_target_dirty" => json!(view.is_target_dirty_with(target, &mut host)?),
                "mark_target_dirty" => {
                    view.mark_target_dirty_with(target, &mut host)?;
                    Value::Null
                }
                _ => {
                    view.mark_target_clean_with(target, &mut host)?;
                    Value::Null
                }
            }
        }
        "mark_geometry_dirty" => {
            keys(step, &["op"])?;
            guard_gal(view)?;
            view.mark_geometry_dirty()?;
            Value::Null
        }
        "is_cached" => {
            keys(step, &["op", "layer"])?;
            json!(view.is_cached(int(get(step, "layer")?)?))
        }
        "mark_dirty" => {
            keys(step, &["op"])?;
            view.mark_dirty();
            Value::Null
        }
        "mark_viewport_dirty" => {
            keys(step, &["op"])?;
            view.mark_viewport_dirty();
            Value::Null
        }
        "mark_clean" => {
            keys(step, &["op"])?;
            view.mark_clean();
            Value::Null
        }
        "is_camera_dirty_only" => {
            keys(step, &["op"])?;
            json!(view.is_camera_dirty_only())
        }
        "has_pending_item_updates" => {
            keys(step, &["op"])?;
            json!(view.has_pending_item_updates())
        }
        "is_using_draw_priority" => {
            keys(step, &["op"])?;
            json!(view.is_using_draw_priority())
        }
        "use_draw_priority" | "reverse_draw_order" => {
            keys(step, &["op", "flag"])?;
            let flag = boolean(get(step, "flag")?)?;
            if name == "use_draw_priority" {
                view.use_draw_priority(flag);
            } else {
                view.reverse_draw_order(flag);
            }
            Value::Null
        }
        "compare_rendering_order" | "layer_less" => {
            keys(step, &["op", "i", "j"])?;
            let i = int(get(step, "i")?)?;
            let j = int(get(step, "j")?)?;
            let (Some(i), Some(j)) = (view.layers.get(&i), view.layers.get(&j)) else {
                return Err("invalid layer".into());
            };
            if name == "compare_rendering_order" {
                json!(compare_rendering_order(i, j))
            } else {
                json!(i.lt(j))
            }
        }
        "item_view_get_lod" | "item_view_draw" => {
            keys(step, &["op", "layer"])?;
            let key = int(get(step, "layer")?)?;
            let item = TestItem {
                base: ViewItemBase::default(),
            };
            let base: &dyn ViewItem = &item;
            if name == "item_view_get_lod" {
                bits(base.view_get_lod(key, Some(view))?)
            } else {
                base.view_draw(key, Some(view))?;
                Value::Null
            }
        }
        _ => return Err("unknown operation".into()),
    })
}

fn default_of(name: &str) -> bool {
    use kicad_view::view::{
        DEFAULT_LAYER_DIFF, DEFAULT_LAYER_DISPLAY_ONLY, DEFAULT_LAYER_NEGATIVES,
        DEFAULT_LAYER_VISIBLE,
    };
    match name {
        "set_layer_visible" => DEFAULT_LAYER_VISIBLE,
        "set_layer_diff" => DEFAULT_LAYER_DIFF,
        "set_layer_has_negatives" => DEFAULT_LAYER_NEGATIVES,
        _ => DEFAULT_LAYER_DISPLAY_ONLY,
    }
}

fn run_view(input: &Map<String, Value>) -> Result<Value, Error> {
    keys(input, &["op", "state", "steps", "report"])?;
    let report = read_report(get(input, "report")?)?;
    let mut view = view_fixture()?;
    apply_state(&mut view, get(input, "state")?)?;
    let mut rec = Recorder {
        calls: Vec::new(),
        step: 0,
    };
    let mut out = Vec::new();
    for (index, step) in steps(get(input, "steps")?)?.iter().enumerate() {
        rec.step = index;
        out.push(view_step(&mut view, step, &mut rec)?);
    }
    Ok(json!({"steps": out, "assertions": rec.calls, "view": snapshot(&view, &report)}))
}

// ---------------------------------------------------------------------------------------------
// VC_SETTINGS and VIEW_CONTROLS.

const DRAGS: [(MouseDragAction, &str); 6] = [
    (MouseDragAction::DragAny, "DRAG_ANY"),
    (MouseDragAction::DragSelected, "DRAG_SELECTED"),
    (MouseDragAction::Select, "SELECT"),
    (MouseDragAction::Zoom, "ZOOM"),
    (MouseDragAction::Pan, "PAN"),
    (MouseDragAction::None, "NONE"),
];

fn drag_name(a: MouseDragAction) -> &'static str {
    DRAGS
        .iter()
        .find(|(d, _)| *d == a)
        .map_or("", |(_, name)| name)
}

fn read_drag(v: &Value) -> Result<MouseDragAction, String> {
    let name = v.as_str().ok_or("expected drag action")?;
    DRAGS
        .iter()
        .find(|(_, n)| *n == name)
        .map(|(d, _)| *d)
        .ok_or_else(|| "expected drag action".into())
}

fn settings(s: &VcSettings) -> Value {
    json!({
        "show_cursor": s.show_cursor,
        "forced_position": vector(s.forced_position),
        "force_cursor_position": s.force_cursor_position,
        "cursor_captured": s.cursor_captured,
        "snapping_enabled": s.snapping_enabled,
        "grab_mouse": s.grab_mouse,
        "focus_follow_sch_pcb": s.focus_follow_sch_pcb,
        "auto_pan_enabled": s.auto_pan_enabled,
        "auto_pan_setting_enabled": s.auto_pan_setting_enabled,
        "auto_pan_margin": bits32(s.auto_pan_margin),
        "auto_pan_speed": bits32(s.auto_pan_speed),
        "auto_pan_acceleration": bits32(s.auto_pan_acceleration),
        "warp_cursor": s.warp_cursor,
        "horizontal_pan": s.horizontal_pan,
        "zoom_acceleration": s.zoom_acceleration,
        "zoom_speed": s.zoom_speed,
        "zoom_speed_auto": s.zoom_speed_auto,
        "scroll_modifier_zoom": s.scroll_modifier_zoom,
        "scroll_modifier_pan_h": s.scroll_modifier_pan_h,
        "scroll_modifier_pan_v": s.scroll_modifier_pan_v,
        "motion_pan_modifier": s.motion_pan_modifier,
        "drag_left": drag_name(s.drag_left),
        "drag_middle": drag_name(s.drag_middle),
        "drag_right": drag_name(s.drag_right),
        "last_keyboard_cursor_position_valid": s.last_keyboard_cursor_position_valid,
        "last_keyboard_cursor_command": s.last_keyboard_cursor_command,
        "last_keyboard_cursor_position": vector(s.last_keyboard_cursor_position),
        "scroll_reverse_zoom": s.scroll_reverse_zoom,
        "scroll_reverse_pan_h": s.scroll_reverse_pan_h,
    })
}

/// Every public member, in declaration order (the C++ adapter's assignment order).
fn read_settings(v: &Value) -> Result<VcSettings, String> {
    let v = object(v)?;
    keys(
        v,
        &[
            "show_cursor",
            "forced_position",
            "force_cursor_position",
            "cursor_captured",
            "snapping_enabled",
            "grab_mouse",
            "focus_follow_sch_pcb",
            "auto_pan_enabled",
            "auto_pan_setting_enabled",
            "auto_pan_margin",
            "auto_pan_speed",
            "auto_pan_acceleration",
            "warp_cursor",
            "horizontal_pan",
            "zoom_acceleration",
            "zoom_speed",
            "zoom_speed_auto",
            "scroll_modifier_zoom",
            "scroll_modifier_pan_h",
            "scroll_modifier_pan_v",
            "motion_pan_modifier",
            "drag_left",
            "drag_middle",
            "drag_right",
            "last_keyboard_cursor_position_valid",
            "last_keyboard_cursor_command",
            "last_keyboard_cursor_position",
            "scroll_reverse_zoom",
            "scroll_reverse_pan_h",
        ],
    )?;
    Ok(VcSettings {
        show_cursor: boolean(get(v, "show_cursor")?)?,
        forced_position: read_vector(get(v, "forced_position")?)?,
        force_cursor_position: boolean(get(v, "force_cursor_position")?)?,
        cursor_captured: boolean(get(v, "cursor_captured")?)?,
        snapping_enabled: boolean(get(v, "snapping_enabled")?)?,
        grab_mouse: boolean(get(v, "grab_mouse")?)?,
        focus_follow_sch_pcb: boolean(get(v, "focus_follow_sch_pcb")?)?,
        auto_pan_enabled: boolean(get(v, "auto_pan_enabled")?)?,
        auto_pan_setting_enabled: boolean(get(v, "auto_pan_setting_enabled")?)?,
        auto_pan_margin: decode_bits32(get(v, "auto_pan_margin")?)?,
        auto_pan_speed: decode_bits32(get(v, "auto_pan_speed")?)?,
        auto_pan_acceleration: decode_bits32(get(v, "auto_pan_acceleration")?)?,
        warp_cursor: boolean(get(v, "warp_cursor")?)?,
        horizontal_pan: boolean(get(v, "horizontal_pan")?)?,
        zoom_acceleration: boolean(get(v, "zoom_acceleration")?)?,
        zoom_speed: int(get(v, "zoom_speed")?)?,
        zoom_speed_auto: boolean(get(v, "zoom_speed_auto")?)?,
        scroll_modifier_zoom: int(get(v, "scroll_modifier_zoom")?)?,
        scroll_modifier_pan_h: int(get(v, "scroll_modifier_pan_h")?)?,
        scroll_modifier_pan_v: int(get(v, "scroll_modifier_pan_v")?)?,
        motion_pan_modifier: int(get(v, "motion_pan_modifier")?)?,
        drag_left: read_drag(get(v, "drag_left")?)?,
        drag_middle: read_drag(get(v, "drag_middle")?)?,
        drag_right: read_drag(get(v, "drag_right")?)?,
        last_keyboard_cursor_position_valid: boolean(get(
            v,
            "last_keyboard_cursor_position_valid",
        )?)?,
        last_keyboard_cursor_command: int64(get(v, "last_keyboard_cursor_command")?)?,
        last_keyboard_cursor_position: read_vector(get(v, "last_keyboard_cursor_position")?)?,
        scroll_reverse_zoom: boolean(get(v, "scroll_reverse_zoom")?)?,
        scroll_reverse_pan_h: boolean(get(v, "scroll_reverse_pan_h")?)?,
    })
}

/// A `VIEW_CONTROLS` subclass that implements only the pure virtuals. Its
/// `GetCursorPosition( bool )` reports the argument (`+1` or `-1` in x); the others are never
/// called by a request.
struct TestControls {
    base: ViewControlsBase,
}
impl TestControls {
    fn unexpected<T>() -> Result<T, ViewError> {
        Err(ViewError::Undefined {
            operation: "unexpected VIEW_CONTROLS pure virtual call",
        })
    }
}
impl ViewControls for TestControls {
    fn view_controls(&self) -> &ViewControlsBase {
        &self.base
    }
    fn view_controls_mut(&mut self) -> &mut ViewControlsBase {
        &mut self.base
    }
    fn pin_cursor_inside_non_autoscroll_area(&mut self, _: bool) -> Result<(), ViewError> {
        Self::unexpected()
    }
    fn get_mouse_position(&self, _: bool) -> Result<Vector2D, ViewError> {
        Self::unexpected()
    }
    fn get_raw_cursor_position(&self, _: bool) -> Result<Vector2D, ViewError> {
        Self::unexpected()
    }
    fn get_cursor_position_snapped(&self, enable_snapping: bool) -> Result<Vector2D, ViewError> {
        Ok(Vector2D::new(if enable_snapping { 1.0 } else { -1.0 }, 0.0))
    }
    fn set_cursor_position(
        &mut self,
        _: Vector2D,
        _: bool,
        _: bool,
        _: i64,
    ) -> Result<(), ViewError> {
        Self::unexpected()
    }
    fn set_cross_hair_cursor_position(&mut self, _: Vector2D, _: bool) -> Result<(), ViewError> {
        Self::unexpected()
    }
    fn warp_mouse_cursor(&mut self, _: Vector2D, _: bool, _: bool) -> Result<(), ViewError> {
        Self::unexpected()
    }
    fn center_on_cursor(&mut self) -> Result<(), ViewError> {
        Self::unexpected()
    }
}

fn controls_state(c: &TestControls) -> Value {
    json!({
        "view": c.base.view.map(|_| "non-null"),
        "cursor_warped": c.base.cursor_warped,
        "settings": settings(&c.base.settings),
    })
}

fn run_controls(input: &Map<String, Value>) -> Result<Value, Error> {
    keys(input, &["op", "view", "settings", "steps"])?;
    let view = boolean(get(input, "view")?)?.then_some(THIS);
    let raw = get(input, "settings")?;
    let base = if raw.is_null() {
        ViewControlsBase::new(view)?
    } else {
        ViewControlsBase::with_settings(view, read_settings(raw)?)
    };
    let mut controls = Some(Box::new(TestControls { base }));
    let mut out = Vec::new();
    for step in steps(get(input, "steps")?)? {
        let step = object(step)?;
        let name = op(step)?;
        let Some(c) = controls.as_deref_mut() else {
            return Err("controls destroyed".into());
        };
        let c: &mut dyn ViewControls = c;
        out.push(match name {
            "set_grab_mouse"
            | "set_auto_pan"
            | "enable_auto_pan"
            | "capture_cursor"
            | "enable_cursor_warping" => {
                keys(step, &["op", "enabled"])?;
                let enabled = boolean(get(step, "enabled")?)?;
                match name {
                    "set_grab_mouse" => c.set_grab_mouse(enabled)?,
                    "set_auto_pan" => c.set_auto_pan(enabled)?,
                    "enable_auto_pan" => c.enable_auto_pan(enabled)?,
                    "capture_cursor" => c.capture_cursor(enabled)?,
                    _ => c.view_controls_mut().enable_cursor_warping(enabled),
                }
                Value::Null
            }
            "set_auto_pan_speed" | "set_auto_pan_acceleration" | "set_auto_pan_margin" => {
                keys(step, &["op", "value"])?;
                let value = decode_bits32(get(step, "value")?)?;
                match name {
                    "set_auto_pan_speed" => c.set_auto_pan_speed(value)?,
                    "set_auto_pan_acceleration" => c.set_auto_pan_acceleration(value)?,
                    _ => c.set_auto_pan_margin(value)?,
                }
                Value::Null
            }
            "force_cursor_position" => {
                // The position is optional: its absence is the default argument.
                allow_keys(step, &["op", "enabled", "position"])?;
                let enabled = boolean(get(step, "enabled")?)?;
                let position = match step.get("position") {
                    Some(p) => read_vector(p)?,
                    None => DEFAULT_FORCED_POSITION,
                };
                c.force_cursor_position(enabled, position)?;
                Value::Null
            }
            "get_cursor_position" => {
                keys(step, &["op"])?;
                vector(c.get_cursor_position()?)
            }
            "is_cursor_warping_enabled" => {
                keys(step, &["op"])?;
                json!(c.view_controls().is_cursor_warping_enabled())
            }
            "get_settings" => {
                keys(step, &["op"])?;
                settings(c.view_controls().get_settings())
            }
            "load_settings" => {
                keys(step, &["op"])?;
                c.load_settings()?;
                Value::Null
            }
            "destroy" => {
                keys(step, &["op"])?;
                // ~VIEW_CONTROLS() is empty: the subclass is dropped.
                controls = None;
                Value::Null
            }
            _ => return Err("unknown operation".into()),
        });
    }
    let state = controls.as_deref().map_or(Value::Null, controls_state);
    Ok(json!({"steps": out, "controls": state}))
}

fn constants() -> Value {
    let s = ScaleUse::default();
    json!({
        "view_max_layers": VIEW_MAX_LAYERS,
        "top_layer_modifier": TOP_LAYER_MODIFIER,
        "max_layers_for_view": MAX_LAYERS_FOR_VIEW,
        "targets": [
            RenderTarget::CACHED.value(),
            RenderTarget::NONCACHED.value(),
            RenderTarget::OVERLAY.value(),
            RenderTarget::TEMP.value(),
            TARGETS_NUMBER,
        ],
        "scale_use": {"read": s.read, "lod_below": bits(s.lod_below), "lod_above": bits(s.lod_above)},
    })
}

fn run(input: &Value) -> Result<Value, Error> {
    let input = object(input)?;
    match op(input)? {
        "constants" => {
            keys(input, &["op"])?;
            Ok(constants())
        }
        "construct" => {
            keys(input, &["op", "report"])?;
            let report = read_report(get(input, "report")?)?;
            let view = View::new(THIS)?;
            Ok(json!({"view": snapshot(&view, &report)}))
        }
        "view" => run_view(input),
        "vc_settings" => {
            keys(input, &["op"])?;
            Ok(json!({"settings": settings(&VcSettings::new()?)}))
        }
        "controls" => run_controls(input),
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
    if unit != VIEW_HEADER_UNIT {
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

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
