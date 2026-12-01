// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.application.pure.p003` (`include/frame_type.h`,
//! `gal_display_options_common.h`, `gr_basic.h`, `hash_eda.h`, `hashtables.h`,
//! `hotkeys_basic.h`, `i18n_utility.h`, `id.h`, `import_export.h`, `increment.h`,
//! `item_realignment.h`, `json_common.h`, `json_conversions.h`, `json_schema_validator.h` and
//! `ki_any.h`). It mirrors `port/oracle/shims/include_pure_p003.cpp` and its probes
//! (`port/oracle/reference/include_pure_p003_*.cpp`) request for request, with the same
//! validation order and messages:
//!
//! - `constants`: every enumerator, constant and macro expansion;
//! - `enum`: an `int` cast to an unscoped enumeration (refused outside its values);
//! - `drawmode`: `GR_DRAWMODE`'s operators;
//! - `hashtables`: `KiHashCombine`, `fnv_1a`, `iequal_to` and a `KEYWORD_MAP`;
//! - `increment`: `STRING_INCREMENTER`'s defaults, setters and copies;
//! - `realign`: `ITEM_REALIGNER_BASE::TRANSFORM` and a recording realigner;
//! - `defaults`: the default arguments of `gr_basic.h` and `hotkeys_basic.h` on recording hosts;
//! - `char_traits`: `json_common.h`'s libc++ `std::char_traits<wxUniChar>`;
//! - `any`: a `ki::any` program over recording contained types ([`any`]);
//! - `schema_validator`: `JSON_SCHEMA_VALIDATOR`, whose constructor is deferred.
//!
//! Doubles and 64-bit `size_t` values are 16 lower-case hex digits; byte strings are hex.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

mod any;

use kicad_core_json::WxUniChar;
use kicad_gal::Color4D;
use kicad_include_pure::frame_type::FrameT;
use kicad_include_pure::gr_basic::{
    GrBasicApi, GrDrawMode, GrLineStypeType, WxDcId, WxPenStyle, GR_DEFAULT_PEN_STYLE,
};
use kicad_include_pure::hash_eda::HashFlags;
use kicad_include_pure::hashtables::{fnv_1a, iequal_to, ki_hash_combine, KeywordMap};
use kicad_include_pure::hotkeys_basic::{
    FrameId, HotkeyActionType, HotkeyPairMap, HotkeysApi, LegacyHotkeyMap, ToolActionId,
    EESCHEMA_HOTKEY_NAME, PCBNEW_HOTKEY_NAME, PSEUDO_WXK_CLICK, PSEUDO_WXK_DBLCLICK,
    PSEUDO_WXK_WHEEL,
};
use kicad_include_pure::i18n_utility::{hki, hki_expansion};
use kicad_include_pure::id::{
    MainId, DEFAULT_FILE_HISTORY_SIZE, MAX_FILE_HISTORY_SIZE, ROOM_FOR_3D_VIEWER,
    ROOM_FOR_KICADMANAGER, ROOM_FOR_PANEL_PREV_MODEL, WX_ID_HIGHEST,
};
use kicad_include_pure::import_export::{macros, Macros, Target};
use kicad_include_pure::increment::StringIncrementer;
use kicad_include_pure::item_realignment::{ItemRealignerBase, Transform};
use kicad_include_pure::json_common::{
    char_traits, specialisation_compiled, JsonCommonExportStub, ALLOW_EXCEPTIONS, IGNORE_COMMENTS,
};
use kicad_include_pure::json_schema_validator::JsonSchemaValidator;
use kicad_include_pure::{Error as PortError, Result as PortResult, UNIT};
use kicad_map_helpers::wx_string::WxString;
use kicad_math::eda_angle::{AngleUnit, EdaAngle};
use kicad_math::Vector2I;
use serde_json::{json, Map, Value};
use std::cell::RefCell;

/// Most steps (and list elements) in one request (shared with the C++ adapter).
pub const LIMIT: usize = 4096;
const UNDEFINED: &str = "undefined include operation";

pub(crate) enum Error {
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
impl From<PortError> for Error {
    fn from(e: PortError) -> Self {
        match e {
            PortError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            PortError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
        }
    }
}

pub(crate) type Obj = Map<String, Value>;
pub(crate) type Res<T> = Result<T, Error>;

pub(crate) fn keys(v: &Obj, fields: &[&str]) -> Res<()> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
pub(crate) fn object(v: &Value) -> Res<&Obj> {
    v.as_object().ok_or_else(|| "expected object".into())
}
pub(crate) fn get<'a>(v: &'a Obj, name: &str) -> Res<&'a Value> {
    v.get(name)
        .ok_or_else(|| "unexpected or missing field".into())
}
pub(crate) fn op(v: &Obj) -> Res<&str> {
    v.get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "expected op string".into())
}
pub(crate) fn string(v: &Value) -> Res<&str> {
    v.as_str().ok_or_else(|| "expected string".into())
}
pub(crate) fn int(v: &Value) -> Res<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
pub(crate) fn bounded(v: &Value, min: i32, max: i32) -> Res<i32> {
    let n = int(v)?;
    if n < min || n > max {
        return Err("integer out of range".into());
    }
    Ok(n)
}
pub(crate) fn unsigned(v: &Value) -> Res<u32> {
    v.as_i64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
pub(crate) fn boolean(v: &Value) -> Res<bool> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
pub(crate) fn array(v: &Value) -> Res<&Vec<Value>> {
    v.as_array().ok_or_else(|| "expected array".into())
}
pub(crate) fn list(v: &Value) -> Res<&Vec<Value>> {
    let l = array(v)?;
    if l.len() > LIMIT {
        return Err("too many steps".into());
    }
    Ok(l)
}
pub(crate) fn hex64(v: &Value) -> Res<u64> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16).map_err(|_| "invalid hex".into())
}
pub(crate) fn decode_bits(v: &Value) -> Res<f64> {
    hex64(v).map(f64::from_bits)
}
pub(crate) fn hex_out(v: u64) -> Value {
    Value::String(format!("{v:016x}"))
}
pub(crate) fn bits(v: f64) -> Value {
    hex_out(v.to_bits())
}
fn bytes(v: &Value) -> Res<Vec<u8>> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() % 2 != 0
        || s.len() > 2 * LIMIT
        || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err("invalid hex".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| {
            s.get(i..i + 2)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
                .ok_or_else(|| Error::from("invalid hex"))
        })
        .collect()
}
pub(crate) fn ints(v: &Value) -> Res<Vec<i32>> {
    list(v)?.iter().map(int).collect()
}

// ---------------------------------------------------------------------------------------------
// Constants and enumerations.

fn named<T: Copy>(named: &[(&'static str, T)], value: fn(T) -> Value) -> Value {
    Value::Object(
        named
            .iter()
            .map(|&(n, v)| (n.to_string(), value(v)))
            .collect(),
    )
}

fn units_of_str(s: &str) -> Value {
    Value::Array(s.chars().map(|c| json!(u32::from(c))).collect())
}

fn macros_json(m: Macros) -> Value {
    json!({
        "APIEXPORT": m.apiexport,
        "APIIMPORT": m.apiimport,
        "APILOCAL": m.apilocal,
        "APIVISIBLE": m.apivisible,
        "KIFACE_API": m.kiface_api,
        "KIFACE_LOCAL": m.kiface_local,
    })
}

/// A local stand-in for `const std::in_place_type_t<int>` and `std::in_place_t` (neither is
/// `std::in_place_type_t<T>` itself).
struct NotInPlaceType;
impl kicad_include_pure::ki_any::IsInPlaceType for NotInPlaceType {}
impl kicad_include_pure::ki_any::IsInPlaceType for any::Int {}

fn constants() -> Value {
    use kicad_include_pure::ki_any::{
        is_valid_any_cast, BadAnyCast, InPlaceType, IsInPlaceType, TypeInfo,
    };
    let mut m = match macros_json(macros(Target::linux_gcc13(false))) {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    m.insert(
        "_HKI(\"Eeschema\")".into(),
        json!(hki_expansion("\"Eeschema\"")),
    );
    m.insert(
        "EESCHEMA_HOTKEY_NAME".into(),
        json!(hki_expansion(&format!("\"{EESCHEMA_HOTKEY_NAME}\""))),
    );
    m.insert(
        "PCBNEW_HOTKEY_NAME".into(),
        json!(hki_expansion(&format!("\"{PCBNEW_HOTKEY_NAME}\""))),
    );
    // (is_reference, is_copy_constructible) of each listed type.
    let valid = [
        ("int", false, true),
        ("int&", true, true),
        ("const int&", true, true),
        ("int&&", true, true),
        ("SMALL", false, true),
        ("std::unique_ptr<int>", false, false),
        ("std::unique_ptr<int>&", true, false),
        ("const std::unique_ptr<int>&", true, false),
    ];
    let valid: Map<String, Value> = valid
        .iter()
        .map(|&(n, r, c)| (n.to_string(), json!(is_valid_any_cast(r, c))))
        .collect();
    json!({
        "frame_t": named(FrameT::NAMED, |v| json!(v.value())),
        "main_id": named(MainId::NAMED, |v| json!(v.value())),
        "id_macros": {
            "ROOM_FOR_KICADMANAGER": ROOM_FOR_KICADMANAGER,
            "ROOM_FOR_3D_VIEWER": ROOM_FOR_3D_VIEWER,
            "ROOM_FOR_PANEL_PREV_MODEL": ROOM_FOR_PANEL_PREV_MODEL,
            "DEFAULT_FILE_HISTORY_SIZE": DEFAULT_FILE_HISTORY_SIZE,
            "MAX_FILE_HISTORY_SIZE": MAX_FILE_HISTORY_SIZE,
            "wxID_HIGHEST": WX_ID_HIGHEST,
        },
        "hash_flags": named(HashFlags::NAMED, |v| json!(v.value())),
        "gr_drawmode": named(GrDrawMode::NAMED, |v| json!(v.value())),
        "gr_line_style": named(GrLineStypeType::NAMED, |v| json!(v.value())),
        "hotkey_action_type": named(HotkeyActionType::NAMED, |v| json!(v.value())),
        "hotkeys": {
            "EESCHEMA_HOTKEY_NAME": units_of_str(EESCHEMA_HOTKEY_NAME),
            "PCBNEW_HOTKEY_NAME": units_of_str(PCBNEW_HOTKEY_NAME),
            "PSEUDO_WXK_CLICK": PSEUDO_WXK_CLICK,
            "PSEUDO_WXK_DBLCLICK": PSEUDO_WXK_DBLCLICK,
            "PSEUDO_WXK_WHEEL": PSEUDO_WXK_WHEEL,
            "_HKI(\"Eeschema\")": units_of_str(hki("Eeschema")),
            "wxPENSTYLE_SOLID": WxPenStyle::SOLID.value(),
        },
        "macros": Value::Object(m),
        "dll_macros": macros_json(macros(Target::linux_gcc13(true))),
        "json": {
            "ALLOW_EXCEPTIONS": ALLOW_EXCEPTIONS,
            "IGNORE_COMMENTS": IGNORE_COMMENTS,
            "libcpp_char_traits": specialisation_compiled(None),
            "export_stub": JsonCommonExportStub::<Value>::new().0.to_string(),
        },
        "ki_any": {
            "bad_any_cast": BadAnyCast.what(),
            "void_name": TypeInfo::VOID.name(),
            "void_hash": hex_out(TypeInfo::VOID.hash_code()),
            "is_valid_any_cast": Value::Object(valid),
            "is_in_place_type": {
                "int": <any::Int as IsInPlaceType>::VALUE,
                "std::in_place_type_t<int>": <InPlaceType<any::Int> as IsInPlaceType>::VALUE,
                "const std::in_place_type_t<int>": <NotInPlaceType as IsInPlaceType>::VALUE,
                "std::in_place_type_t<SMALL>": <InPlaceType<any::Small> as IsInPlaceType>::VALUE,
                "std::in_place_t": <NotInPlaceType as IsInPlaceType>::VALUE,
            },
        },
    })
}

fn cast_enum<T: Copy + PartialEq>(
    value: i32,
    try_new: fn(i32) -> PortResult<T>,
    named: &[(&'static str, T)],
    as_int: fn(T) -> i32,
) -> Res<Value> {
    let e = try_new(value)?;
    let names: Vec<Value> = named
        .iter()
        .filter(|&&(_, v)| v == e)
        .map(|&(n, _)| json!(n))
        .collect();
    Ok(json!({"value": as_int(e), "names": names}))
}

fn run_enum(input: &Obj) -> Res<Value> {
    keys(input, &["op", "enum", "value"])?;
    let name = string(&input["enum"])?;
    let value = int(&input["value"])?;
    match name {
        "FRAME_T" => cast_enum(value, FrameT::try_new, FrameT::NAMED, FrameT::value),
        "main_id" => cast_enum(value, MainId::try_new, MainId::NAMED, MainId::value),
        "HASH_FLAGS" => cast_enum(
            value,
            HashFlags::try_new,
            HashFlags::NAMED,
            HashFlags::value,
        ),
        "GRLineStypeType" => cast_enum(
            value,
            GrLineStypeType::try_new,
            GrLineStypeType::NAMED,
            GrLineStypeType::value,
        ),
        "HOTKEY_ACTION_TYPE" => cast_enum(
            value,
            HotkeyActionType::try_new,
            HotkeyActionType::NAMED,
            HotkeyActionType::value,
        ),
        _ => Err("unknown enumeration".into()),
    }
}

// ---------------------------------------------------------------------------------------------
// GR_DRAWMODE.

fn run_drawmode(input: &Obj) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    let mut results = Vec::new();
    for raw in list(&input["steps"])? {
        let step = object(raw)?;
        let result = match op(step)? {
            "cast" => {
                keys(step, &["op", "a"])?;
                GrDrawMode::new(unsigned(&step["a"])?).value()
            }
            "not" => {
                keys(step, &["op", "a"])?;
                GrDrawMode::new(unsigned(&step["a"])?).not().value()
            }
            o @ ("or" | "and") => {
                keys(step, &["op", "a", "b"])?;
                let a = GrDrawMode::new(unsigned(&step["a"])?);
                let b = GrDrawMode::new(unsigned(&step["b"])?);
                if o == "or" { a.or(b) } else { a.and(b) }.value()
            }
            _ => return Err("unknown operation".into()),
        };
        results.push(json!(result));
    }
    Ok(Value::Array(results))
}

// ---------------------------------------------------------------------------------------------
// hashtables.h.

fn run_hashtables(input: &Obj) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    let mut map = KeywordMap::new();
    let mut results = Vec::new();
    for raw in list(&input["steps"])? {
        let step = object(raw)?;
        let result = match op(step)? {
            "combine" => {
                keys(step, &["op", "seed", "value"])?;
                let seed = hex64(&step["seed"])?;
                let value = hex64(&step["value"])?;
                hex_out(ki_hash_combine(seed, value))
            }
            "fnv" => {
                keys(step, &["op", "s"])?;
                hex_out(fnv_1a(&bytes(&step["s"])?))
            }
            "equal" => {
                keys(step, &["op", "x", "y"])?;
                let x = bytes(&step["x"])?;
                let y = bytes(&step["y"])?;
                json!(iequal_to(&x, &y))
            }
            "emplace" => {
                keys(step, &["op", "key", "value"])?;
                let key = bytes(get(step, "key")?)?;
                let value = int(&step["value"])?;
                let (inserted, stored) = map.emplace(&key, value);
                json!([inserted, stored])
            }
            "find" => {
                keys(step, &["op", "key"])?;
                json!(map.find(&bytes(get(step, "key")?)?))
            }
            "count" => {
                keys(step, &["op", "key"])?;
                json!(map.count(&bytes(get(step, "key")?)?))
            }
            "erase" => {
                keys(step, &["op", "key"])?;
                json!(map.erase(&bytes(get(step, "key")?)?))
            }
            "size" => {
                keys(step, &["op"])?;
                json!(map.size())
            }
            _ => return Err("unknown operation".into()),
        };
        results.push(result);
    }
    Ok(Value::Array(results))
}

// ---------------------------------------------------------------------------------------------
// increment.h.

fn incrementer(inc: &StringIncrementer) -> Value {
    json!([inc.m_skip_iosqxz, inc.m_alphabetic_max_index])
}

fn run_increment(input: &Obj) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    let mut inc = StringIncrementer::new();
    let value_init = StringIncrementer::default();
    let mut results = Vec::new();
    for raw in list(&input["steps"])? {
        let step = object(raw)?;
        let result = match op(step)? {
            "set_skip" => {
                keys(step, &["op", "value"])?;
                inc.set_skip_iosqxz(boolean(&step["value"])?);
                Value::Null
            }
            "set_max" => {
                keys(step, &["op", "value"])?;
                inc.set_alphabetic_max_index(int(&step["value"])?);
                Value::Null
            }
            "read" => {
                keys(step, &["op"])?;
                incrementer(&inc)
            }
            "copy" => {
                keys(step, &["op"])?;
                let copy = inc;
                incrementer(&copy)
            }
            _ => return Err("unknown operation".into()),
        };
        results.push(result);
    }
    Ok(json!({
        "initial": incrementer(&StringIncrementer::new()),
        "value_init": incrementer(&value_init),
        "steps": results,
    }))
}

// ---------------------------------------------------------------------------------------------
// item_realignment.h.

fn transform(t: &Transform) -> Value {
    json!([
        bits(t.m_rotation.as_degrees()),
        t.m_translation.x,
        t.m_translation.y
    ])
}

fn read_points(v: &Value) -> Res<Vec<Vector2I>> {
    list(v)?
        .iter()
        .map(|p| {
            let xy = array(p)?;
            let [x, y] = xy.as_slice() else {
                return Err("expected two components".into());
            };
            let x = int(x)?;
            let y = int(y)?;
            Ok(Vector2I { x, y })
        })
        .collect()
}

fn read_transform(v: &Value) -> Res<Transform> {
    let t = array(v)?;
    let [d, x, y] = t.as_slice() else {
        return Err("expected three components".into());
    };
    let degrees = decode_bits(d)?;
    let x = int(x)?;
    let y = int(y)?;
    Ok(Transform {
        m_rotation: EdaAngle::new(degrees, AngleUnit::Degrees),
        m_translation: Vector2I { x, y },
    })
}

/// An `ITEM_REALIGNER_BASE` whose `GetTransform` records its arguments and returns the
/// scripted reply.
struct TestRealigner {
    calls: RefCell<Vec<Value>>,
    reply: Option<Transform>,
}

impl ItemRealignerBase for TestRealigner {
    fn get_transform(
        &self,
        pts_a: &[Vector2I],
        pts_b: &[Vector2I],
    ) -> PortResult<Option<Transform>> {
        let pts = |p: &[Vector2I]| -> Value {
            Value::Array(p.iter().map(|v| json!([v.x, v.y])).collect())
        };
        self.calls
            .borrow_mut()
            .push(json!(["GetTransform", pts(pts_a), pts(pts_b)]));
        Ok(self.reply)
    }
}

fn run_realign(input: &Obj) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    let defaulted = Transform::default();
    let value_init = Transform::default();
    let mut t = Transform::default();
    let mut realigner = TestRealigner {
        calls: RefCell::new(Vec::new()),
        reply: None,
    };
    let mut results = Vec::new();
    for raw in list(&input["steps"])? {
        let step = object(raw)?;
        let result = match op(step)? {
            "assign" => {
                keys(step, &["op", "transform"])?;
                t = read_transform(&step["transform"])?;
                Value::Null
            }
            "read" => {
                keys(step, &["op"])?;
                transform(&t)
            }
            "get_transform" => {
                keys(step, &["op", "a", "b", "reply"])?;
                let a = read_points(&step["a"])?;
                let b = read_points(&step["b"])?;
                let reply = &step["reply"];
                realigner.reply = if reply.is_null() {
                    None
                } else {
                    Some(read_transform(reply)?)
                };
                let base: &dyn ItemRealignerBase = &realigner;
                let result = base.get_transform(&a, &b)?;
                if let Some(r) = result {
                    t = r;
                }
                result.as_ref().map_or(Value::Null, transform)
            }
            _ => return Err("unknown operation".into()),
        };
        results.push(result);
    }
    Ok(json!({
        "default": transform(&defaulted),
        "value_init": transform(&value_init),
        "steps": results,
        "calls": realigner.calls.take(),
    }))
}

// ---------------------------------------------------------------------------------------------
// The default arguments of gr_basic.h and hotkeys_basic.h.

#[derive(Default)]
struct Recorder {
    calls: Vec<Value>,
    found_reply: bool,
    reply: WxString,
}

fn dc_json(dc: Option<WxDcId>) -> Value {
    dc.map_or(Value::Null, |d| json!(d.0))
}

fn color_json(c: &Color4D) -> Value {
    json!([bits(c.r), bits(c.g), bits(c.b), bits(c.a)])
}

fn units(s: &WxString) -> Value {
    Value::Array(s.units().iter().map(|&u| json!(u)).collect())
}

fn point_json(p: Vector2I) -> Value {
    json!([p.x, p.y])
}

impl GrBasicApi for Recorder {
    fn gr_reset_pen_and_brush(&mut self, _dc: Option<WxDcId>) -> PortResult<()> {
        Ok(())
    }
    fn gr_set_color_pen(
        &mut self,
        dc: Option<WxDcId>,
        color: &Color4D,
        width: i32,
        stype: WxPenStyle,
    ) -> PortResult<()> {
        self.calls.push(json!([
            "GRSetColorPen",
            dc_json(dc),
            color_json(color),
            width,
            stype.value()
        ]));
        Ok(())
    }
    fn gr_set_brush(&mut self, dc: Option<WxDcId>, color: &Color4D, fill: bool) -> PortResult<()> {
        self.calls
            .push(json!(["GRSetBrush", dc_json(dc), color_json(color), fill]));
        Ok(())
    }
    fn gr_force_black_pen(&mut self, _flagforce: bool) -> PortResult<()> {
        Ok(())
    }
    fn get_gr_force_black_pen_state(&mut self) -> PortResult<bool> {
        Ok(false)
    }
    fn gr_line(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        width: i32,
        color: &Color4D,
        style: WxPenStyle,
    ) -> PortResult<()> {
        self.calls.push(json!([
            "GRLine",
            dc_json(dc),
            point_json(start),
            point_json(end),
            width,
            color_json(color),
            style.value()
        ]));
        Ok(())
    }
    fn gr_line_xy(
        &mut self,
        dc: Option<WxDcId>,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        width: i32,
        color: &Color4D,
        style: WxPenStyle,
    ) -> PortResult<()> {
        self.calls.push(json!([
            "GRLineXY",
            dc_json(dc),
            x1,
            y1,
            x2,
            y2,
            width,
            color_json(color),
            style.value()
        ]));
        Ok(())
    }
    fn gr_move_to(&mut self, _x: i32, _y: i32) -> PortResult<()> {
        Ok(())
    }
    fn gr_line_to(
        &mut self,
        _dc: Option<WxDcId>,
        _x: i32,
        _y: i32,
        _width: i32,
        _color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_poly(
        &mut self,
        _dc: Option<WxDcId>,
        _points: &[Vector2I],
        _fill: bool,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_closed_poly(
        &mut self,
        _dc: Option<WxDcId>,
        _points: &[Vector2I],
        _do_fill: bool,
        _color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_filled_circle(
        &mut self,
        _dc: Option<WxDcId>,
        _pos: Vector2I,
        _radius: i32,
        _width: i32,
        _stroke_color: &Color4D,
        _fill_color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_circle(
        &mut self,
        _dc: Option<WxDcId>,
        _pos: Vector2I,
        _radius: i32,
        _width: i32,
        _color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_arc(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _center: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_filled_arc(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _center: Vector2I,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_filled_segment(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_csegm(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_filled_rect(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_rect(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn gr_sfilled_rect(
        &mut self,
        _dc: Option<WxDcId>,
        _x1: i32,
        _y1: i32,
        _x2: i32,
        _y2: i32,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> PortResult<()> {
        Ok(())
    }
    fn g_xor_mode(&self) -> PortResult<GrDrawMode> {
        Ok(GrDrawMode::GR_NXOR)
    }
}

impl HotkeysApi for Recorder {
    fn key_code_from_key_name(&mut self, _keyname: &WxString) -> PortResult<i32> {
        Ok(0)
    }
    fn key_name_from_key_code(
        &mut self,
        keycode: i32,
        is_found: Option<&mut bool>,
    ) -> PortResult<WxString> {
        self.calls.push(json!([
            "KeyNameFromKeyCode",
            keycode,
            if is_found.is_some() {
                json!("pointer")
            } else {
                Value::Null
            }
        ]));
        if let Some(found) = is_found {
            *found = self.found_reply;
        }
        self.reply.try_clone().map_err(|_| PortError::Undefined {
            operation: "wxString copy",
        })
    }
    fn add_hotkey_name(
        &mut self,
        text: &WxString,
        hot_key: i32,
        style: HotkeyActionType,
    ) -> PortResult<WxString> {
        self.calls.push(json!([
            "AddHotkeyName",
            units(text),
            hot_key,
            style.value()
        ]));
        self.reply.try_clone().map_err(|_| PortError::Undefined {
            operation: "wxString copy",
        })
    }
    fn display_hotkey_list(&mut self, _frame: Option<FrameId>) -> PortResult<()> {
        Ok(())
    }
    fn read_hot_key_config(
        &mut self,
        _file_name: &WxString,
        _hot_keys: &mut HotkeyPairMap,
    ) -> PortResult<()> {
        Ok(())
    }
    fn read_hot_key_config_into_actions(
        &mut self,
        _file_name: &WxString,
        _actions: &mut Vec<ToolActionId>,
    ) -> PortResult<()> {
        Ok(())
    }
    fn write_hot_key_config(&mut self, _actions: &[ToolActionId]) -> PortResult<i32> {
        Ok(0)
    }
    fn read_legacy_hotkey_config_file(
        &mut self,
        _filename: &WxString,
        _map: &mut LegacyHotkeyMap,
    ) -> PortResult<i32> {
        Ok(0)
    }
    fn read_legacy_hotkey_config(
        &mut self,
        _appname: &WxString,
        _map: &mut LegacyHotkeyMap,
    ) -> PortResult<i32> {
        Ok(0)
    }
}

fn read_dc(v: &Value) -> Res<Option<WxDcId>> {
    if v.is_null() {
        return Ok(None);
    }
    Ok(Some(WxDcId(u64::try_from(bounded(v, 0, 3)?).unwrap_or(0))))
}

fn read_color(v: &Value) -> Res<Color4D> {
    let v = array(v)?;
    let [r, g, b, a] = v.as_slice() else {
        return Err("expected four components".into());
    };
    // A default COLOR4D whose public members are then assigned, in the adapter's order.
    let (r, g, b, a) = (
        decode_bits(r)?,
        decode_bits(g)?,
        decode_bits(b)?,
        decode_bits(a)?,
    );
    Ok(Color4D {
        r,
        g,
        b,
        a,
        ..Color4D::default()
    })
}

fn read_point(v: &Value) -> Res<Vector2I> {
    let v = array(v)?;
    let [x, y] = v.as_slice() else {
        return Err("expected two components".into());
    };
    let x = int(x)?;
    let y = int(y)?;
    Ok(Vector2I { x, y })
}

fn read_pen_style(v: &Value) -> Res<WxPenStyle> {
    Ok(WxPenStyle::try_new(int(v)?)?)
}

fn read_action_type(v: &Value) -> Res<HotkeyActionType> {
    Ok(HotkeyActionType::try_new(int(v)?)?)
}

fn read_text(v: &Value) -> Res<WxString> {
    let units = list(v)?.iter().map(int).collect::<Res<Vec<i32>>>()?;
    WxString::from_units(&units).map_err(|_| Error::from("string too long"))
}

fn read_args(call: &Obj, max: usize) -> Res<&Vec<Value>> {
    let args = array(get(call, "args")?)?;
    if args.len() > max {
        return Err("too many arguments".into());
    }
    Ok(args)
}

fn run_defaults(input: &Obj) -> Res<Value> {
    keys(input, &["op", "calls"])?;
    let mut rec = Recorder::default();
    let mut results = Vec::new();
    for raw in list(&input["calls"])? {
        let call = object(raw)?;
        let result = match string(get(call, "fn")?)? {
            "GRSetColorPen" => {
                keys(call, &["fn", "dc", "color", "args"])?;
                let dc = read_dc(&call["dc"])?;
                let c = read_color(&call["color"])?;
                let args = read_args(call, 2)?;
                match args.as_slice() {
                    [] => rec.gr_set_color_pen_default(dc, &c)?,
                    [w] => rec.gr_set_color_pen_width(dc, &c, int(w)?)?,
                    [w, s, ..] => {
                        let width = int(w)?;
                        let style = read_pen_style(s)?;
                        rec.gr_set_color_pen(dc, &c, width, style)?
                    }
                }
                Value::Null
            }
            "GRSetBrush" => {
                keys(call, &["fn", "dc", "color", "args"])?;
                let dc = read_dc(&call["dc"])?;
                let c = read_color(&call["color"])?;
                let args = read_args(call, 1)?;
                match args.first() {
                    None => rec.gr_set_brush_default(dc, &c)?,
                    Some(f) => rec.gr_set_brush(dc, &c, boolean(f)?)?,
                }
                Value::Null
            }
            "GRLine" => {
                keys(
                    call,
                    &["fn", "dc", "start", "end", "width", "color", "args"],
                )?;
                let dc = read_dc(&call["dc"])?;
                let start = read_point(&call["start"])?;
                let end = read_point(&call["end"])?;
                let width = int(&call["width"])?;
                let c = read_color(&call["color"])?;
                let args = read_args(call, 1)?;
                match args.first() {
                    None => rec.gr_line_default(dc, start, end, width, &c)?,
                    Some(s) => {
                        let style = read_pen_style(s)?;
                        rec.gr_line(dc, start, end, width, &c, style)?
                    }
                }
                Value::Null
            }
            "GRLineXY" => {
                keys(
                    call,
                    &["fn", "dc", "x1", "y1", "x2", "y2", "width", "color", "args"],
                )?;
                let dc = read_dc(&call["dc"])?;
                let x1 = int(&call["x1"])?;
                let y1 = int(&call["y1"])?;
                let x2 = int(&call["x2"])?;
                let y2 = int(&call["y2"])?;
                let width = int(&call["width"])?;
                let c = read_color(&call["color"])?;
                let args = read_args(call, 1)?;
                match args.first() {
                    None => rec.gr_line_xy_default(dc, x1, y1, x2, y2, width, &c)?,
                    Some(s) => {
                        let style = read_pen_style(s)?;
                        rec.gr_line_xy(dc, x1, y1, x2, y2, width, &c, style)?
                    }
                }
                Value::Null
            }
            "KeyNameFromKeyCode" => {
                keys(call, &["fn", "code", "args", "found_reply", "reply"])?;
                let code = int(&call["code"])?;
                let args = read_args(call, 1)?;
                rec.found_reply = boolean(&call["found_reply"])?;
                rec.reply = read_text(&call["reply"])?;
                match args.first() {
                    None => {
                        let name = rec.key_name_from_key_code_default(code)?;
                        json!({"name": units(&name), "found": null})
                    }
                    Some(a) if a.is_null() => {
                        let name = rec.key_name_from_key_code(code, None)?;
                        json!({"name": units(&name), "found": null})
                    }
                    Some(a) => {
                        let mut found = boolean(a)?;
                        let name = rec.key_name_from_key_code(code, Some(&mut found))?;
                        json!({"name": units(&name), "found": found})
                    }
                }
            }
            "AddHotkeyName" => {
                keys(call, &["fn", "text", "hotkey", "args", "reply"])?;
                let text = read_text(&call["text"])?;
                let hotkey = int(&call["hotkey"])?;
                let args = read_args(call, 1)?;
                rec.reply = read_text(&call["reply"])?;
                match args.first() {
                    None => units(&rec.add_hotkey_name_default(&text, hotkey)?),
                    Some(s) => {
                        let style = read_action_type(s)?;
                        units(&rec.add_hotkey_name(&text, hotkey, style)?)
                    }
                }
            }
            _ => return Err("unknown operation".into()),
        };
        results.push(result);
    }
    Ok(json!({"results": results, "calls": rec.calls}))
}

// ---------------------------------------------------------------------------------------------
// json_common.h's libc++ std::char_traits<wxUniChar>.

fn read_buffer(v: &Value) -> Res<Vec<WxUniChar>> {
    list(v)?
        .iter()
        .map(|c| unsigned(c).map(WxUniChar))
        .collect()
}

fn buffer_json(b: &[WxUniChar]) -> Value {
    Value::Array(b.iter().map(|c| json!(c.0)).collect())
}

fn read_count(v: &Value) -> Res<usize> {
    usize::try_from(bounded(v, 0, i32::MAX)?).map_err(|_| "integer out of range".into())
}

fn read_index(v: &Value, buffer: &[WxUniChar]) -> Res<usize> {
    let index = read_count(v)?;
    if index > buffer.len() {
        return Err("index out of range".into());
    }
    Ok(index)
}

fn char_traits_step(raw: &Value) -> Res<Value> {
    let s = object(raw)?;
    Ok(match op(s)? {
        "assign1" => {
            keys(s, &["op", "a", "b"])?;
            let mut a = WxUniChar(unsigned(&s["a"])?);
            let b = WxUniChar(unsigned(&s["b"])?);
            char_traits::assign(&mut a, &b);
            json!(a.0)
        }
        o @ ("eq" | "lt") => {
            keys(s, &["op", "a", "b"])?;
            let a = WxUniChar(unsigned(&s["a"])?);
            let b = WxUniChar(unsigned(&s["b"])?);
            json!(if o == "eq" {
                char_traits::eq(a, b)
            } else {
                char_traits::lt(a, b)
            })
        }
        "compare" => {
            keys(s, &["op", "s1", "s2", "n"])?;
            let s1 = read_buffer(&s["s1"])?;
            let s2 = read_buffer(&s["s2"])?;
            let n = read_count(&s["n"])?;
            json!(char_traits::compare(&s1, &s2, n)?)
        }
        "length" => {
            keys(s, &["op", "s"])?;
            let buffer = read_buffer(&s["s"])?;
            json!(char_traits::length(&buffer)?)
        }
        "find" => {
            keys(s, &["op", "s", "n", "a"])?;
            let buffer = read_buffer(&s["s"])?;
            let n = read_count(&s["n"])?;
            let a = WxUniChar(unsigned(&s["a"])?);
            json!(char_traits::find(&buffer, n, &a)?)
        }
        o @ ("move" | "copy") => {
            keys(s, &["op", "buffer", "dest", "src", "n"])?;
            let mut buffer = read_buffer(&s["buffer"])?;
            let dest = read_index(&s["dest"], &buffer)?;
            let src = read_index(&s["src"], &buffer)?;
            let n = read_count(&s["n"])?;
            let r = if o == "move" {
                char_traits::move_(&mut buffer, dest, src, n)?
            } else {
                char_traits::copy(&mut buffer, dest, src, n)?
            };
            json!({"r": r, "buffer": buffer_json(&buffer)})
        }
        "assign" => {
            keys(s, &["op", "buffer", "start", "n", "a"])?;
            let mut buffer = read_buffer(&s["buffer"])?;
            let start = read_index(&s["start"], &buffer)?;
            let n = read_count(&s["n"])?;
            let a = WxUniChar(unsigned(&s["a"])?);
            let r = char_traits::assign_n(&mut buffer, start, n, a)?;
            json!({"r": r, "buffer": buffer_json(&buffer)})
        }
        "not_eof" => {
            keys(s, &["op", "c"])?;
            json!(char_traits::not_eof(int(&s["c"])?))
        }
        "to_char_type" => {
            keys(s, &["op", "c"])?;
            json!(char_traits::to_char_type(int(&s["c"])?).0)
        }
        "to_int_type" => {
            keys(s, &["op", "c"])?;
            json!(char_traits::to_int_type(WxUniChar(unsigned(&s["c"])?)))
        }
        "eq_int_type" => {
            keys(s, &["op", "a", "b"])?;
            let a = int(&s["a"])?;
            let b = int(&s["b"])?;
            json!(char_traits::eq_int_type(a, b))
        }
        "eof" => {
            keys(s, &["op"])?;
            json!(char_traits::eof())
        }
        _ => return Err("unknown operation".into()),
    })
}

fn run_char_traits(input: &Obj) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    Ok(Value::Array(
        list(&input["steps"])?
            .iter()
            .map(char_traits_step)
            .collect::<Res<Vec<_>>>()?,
    ))
}

// ---------------------------------------------------------------------------------------------
// json_schema_validator.h.

/// The host's `nlohmann::json_schema::error_handler` (never reached: the constructor defers).
struct ErrorHandler;
/// The host's `nlohmann::json_schema::json_validator`.
struct JsonValidator;

fn run_schema_validator(input: &Obj) -> Res<Value> {
    keys(input, &["op", "schema", "instance"])?;
    let schema = object(&input["schema"])?;
    let instance = &input["instance"];
    let validator = JsonSchemaValidator::<JsonValidator, Value, ErrorHandler>::from_json(
        &Value::Object(schema.clone()),
    )?;
    let patch = validator.validate_default(instance, &mut ErrorHandler)?;
    Ok(json!({"errors": [], "patch": patch}))
}

fn run(input: &Value) -> Res<Value> {
    let input = object(input)?;
    match op(input)? {
        "constants" => {
            keys(input, &["op"])?;
            Ok(constants())
        }
        "enum" => run_enum(input),
        "drawmode" => run_drawmode(input),
        "hashtables" => run_hashtables(input),
        "increment" => run_increment(input),
        "realign" => run_realign(input),
        "defaults" => run_defaults(input),
        "char_traits" => run_char_traits(input),
        "any" => any::run_any(input),
        "schema_validator" => run_schema_validator(input),
        _ => Err("unknown operation".into()),
    }
}

/// Answer one request line.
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

/// `GR_DEFAULT_PEN_STYLE` is the header's `wxPENSTYLE_SOLID`.
const _: () = assert!(GR_DEFAULT_PEN_STYLE.value() == 100);

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
