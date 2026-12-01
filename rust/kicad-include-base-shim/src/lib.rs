// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.application.pure.p001` (`include/3d_enums.h`, `array_axis.h`,
//! `array_options.h`, `base_set.h`, `base_units.h`, `bitmap_tracing.h`, `bitmaps.h`,
//! `board_design_settings_defaults.h`, `build_version.h`, `clipboard.h`, `column_formatter.h`,
//! `common.h` and `config_map.h`). It mirrors `port/oracle/shims/include_pure_p001.cpp` and its
//! probe (`port/oracle/reference/include_pure_p001_defaults.cpp`) request for request, with the
//! same validation order and messages:
//!
//! - `constants`: every enumerator, macro and constant, the five scales and `BASE_SET()`;
//! - `enum`: an `int` cast to an enumeration (refused outside an unscoped one's values), with
//!   `ARRAY_AXIS::TypeIsNumeric` for `NUMBERING_TYPE`;
//! - `iu_scale`: one `EDA_IU_SCALE` conversion on a named or constructed scale;
//! - `config_map`: `GetConfigForVal`/`GetValFromConfig` lookups on one map;
//! - `array_options`: `ARRAY_OPTIONS`'s constructor and inline members;
//! - `array_grid` / `array_circular`: the constructors (production: deferred `ARRAY_AXIS()`;
//!   fixture: the axes supplied, axis state not compared) and the deferred overrides (the
//!   grid's `GetTransform` on its default axis size 0 refused);
//! - `base_set`: a program over `BASE_SET` slots ([`base_set`]);
//! - `column_formatter`: `COLUMN_FORMATTER`'s constructor;
//! - `clipboard_mime`: `CLIPBOARD_MIME_DATA`'s implicit default constructor;
//! - `defaults`: the default arguments of `build_version.h`, `clipboard.h` and `common.h` on
//!   recording hosts.
//!
//! Doubles and 64-bit `size_t` values that may exceed 2^53 are 16 lower-case hex digits.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

mod base_set;
mod defaults;

use kicad_include_base::array_axis::{ArrayAxis, NumberingType};
use kicad_include_base::array_options::{
    ArrayCircularOptions, ArrayGridOptions, ArrayOptions, ArrayOptionsApi, ArrayTypeT,
};
use kicad_include_base::base_set::BaseSet;
use kicad_include_base::base_units::{
    EdaIuScale, ARC_HIGH_DEF, ARC_HIGH_DEF_MM, ARC_LOW_DEF, ARC_LOW_DEF_MM, DRAW_SHEET_IU_SCALE,
    GERB_IU_PER_MM, GERB_IU_SCALE, PCB_IU_PER_MM, PCB_IU_SCALE, PL_IU_PER_MM, SCH_IU_PER_MM,
    SCH_IU_SCALE, UNITY_SCALE,
};
use kicad_include_base::board_design_settings_defaults::{DOUBLES, INTS};
use kicad_include_base::clipboard::ClipboardMimeData;
use kicad_include_base::column_formatter::{BoolFormat, ColumnFormatter};
use kicad_include_base::common::ResolutionContext;
use kicad_include_base::config_map::{get_config_for_val, get_val_from_config};
use kicad_include_base::three_d_enums::{
    CameraType, Grid3dType, MaterialMode, ProjectionType, RenderEngine, RotationDir, View3dType,
};
use kicad_include_base::{Error as PortError, UNIT};
use kicad_map_helpers::wx_string::WxString;
use kicad_math::Vector2I;
use serde_json::{json, Map, Value};

/// Most steps (and list elements) in one request (shared with the C++ adapter).
pub const LIMIT: usize = 4096;
/// Largest `BASE_SET` size or bit position a request may name (shared with the C++ adapter);
/// `SIZE_MAX` is accepted as a position to reach the reference's wrap of `pos + 1`.
pub const MAX_BITS: u64 = 1 << 16;
pub(crate) const UNDEFINED: &str = "undefined include operation";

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
            PortError::ResourceLimit { .. } => Self::Invalid("resource limit".into()),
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
fn op(v: &Obj) -> Res<&str> {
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
pub(crate) fn int64(v: &Value) -> Res<i64> {
    v.as_i64().ok_or_else(|| "integer out of range".into())
}
/// Any `uint64_t`.
pub(crate) fn uint64(v: &Value) -> Res<u64> {
    v.as_u64().ok_or_else(|| "integer out of range".into())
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
/// Bytes as an even number of lower-case hex digits (at most LIMIT bytes).
pub(crate) fn bytes(v: &Value) -> Res<Vec<u8>> {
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
/// A `wxString` from a JSON (UTF-8) string, as `wxString::FromUTF8` of its bytes.
pub(crate) fn wx(v: &Value) -> Res<WxString> {
    // wchar_t is a 32-bit int on the oracle; every scalar value fits.
    let units: Vec<i32> = string(v)?
        .chars()
        .map(|c| i32::try_from(u32::from(c)).unwrap_or(0))
        .collect();
    WxString::from_units(&units).map_err(|_| "string too long".into())
}
/// A `wxString` as UTF-8 text (every unit of these strings is a scalar value).
pub(crate) fn wx_out(s: &WxString) -> Value {
    Value::String(
        s.units()
            .iter()
            .filter_map(|&u| u32::try_from(u).ok().and_then(char::from_u32))
            .collect(),
    )
}

// ---------------------------------------------------------------------------------------------
// Constants and enumerations.

fn enumerators(named: &[(&'static str, i32)]) -> Value {
    Value::Array(named.iter().map(|&(n, v)| json!([n, v])).collect())
}

macro_rules! enum_table {
    ($t:ty) => {{
        let v: Vec<(&'static str, i32)> =
            <$t>::NAMED.iter().map(|&(n, e)| (n, e.value())).collect();
        enumerators(&v)
    }};
}

fn scale_fields(s: &EdaIuScale) -> Value {
    json!([
        bits(s.iu_per_mm()),
        bits(s.iu_per_mils()),
        bits(s.iu_per_ps()),
        bits(s.iu_per_ps_per_mm()),
        bits(s.mm_per_iu()),
        bits(s.mils_per_iu())
    ])
}

fn constants() -> Res<Value> {
    let default_set = BaseSet::with_default_size()?;
    Ok(json!({
        "enums": {
            "ROTATION_DIR": enum_table!(RotationDir),
            "CAMERA_TYPE": enum_table!(CameraType),
            "PROJECTION_TYPE": enum_table!(ProjectionType),
            "GRID3D_TYPE": enum_table!(Grid3dType),
            "RENDER_ENGINE": enum_table!(RenderEngine),
            "MATERIAL_MODE": enum_table!(MaterialMode),
            "VIEW3D_TYPE": enum_table!(View3dType),
            "NUMBERING_TYPE": enum_table!(NumberingType),
            "ARRAY_TYPE_T": enum_table!(ArrayTypeT),
            "BOOL_FORMAT": enum_table!(BoolFormat),
            "RESOLUTION_CONTEXT": enum_table!(ResolutionContext),
        },
        "iu_per_mm": [bits(GERB_IU_PER_MM), bits(PCB_IU_PER_MM), bits(PL_IU_PER_MM), bits(SCH_IU_PER_MM)],
        "scales": [
            scale_fields(&GERB_IU_SCALE),
            scale_fields(&PCB_IU_SCALE),
            scale_fields(&DRAW_SHEET_IU_SCALE),
            scale_fields(&SCH_IU_SCALE),
            scale_fields(&UNITY_SCALE)
        ],
        "arc": [bits(ARC_LOW_DEF_MM), bits(ARC_HIGH_DEF_MM), ARC_LOW_DEF, ARC_HIGH_DEF],
        "board_doubles": Value::Array(DOUBLES.iter().map(|&(n, v)| json!([n, bits(v)])).collect()),
        "board_ints": Value::Array(INTS.iter().map(|&(n, v)| json!([n, v])).collect()),
        "base_set_default": {"size": default_set.size(), "blocks": default_set.num_blocks()},
    }))
}

fn names_equal(named: &[(&'static str, i32)], value: i32) -> Value {
    Value::Array(
        named
            .iter()
            .filter(|&&(_, v)| v == value)
            .map(|&(n, _)| json!(n))
            .collect(),
    )
}

macro_rules! scoped_cast {
    ($t:ty, $v:expr) => {{
        let e = <$t>::new($v);
        let named: Vec<(&'static str, i32)> = <$t>::NAMED.iter().map(|&(n, e)| (n, e.value())).collect();
        json!({"value": e.value(), "names": names_equal(&named, e.value())})
    }};
}

macro_rules! unscoped_cast {
    ($t:ty, $v:expr) => {{
        let e = <$t>::try_new($v)?;
        let named: Vec<(&'static str, i32)> = <$t>::NAMED.iter().map(|&(n, e)| (n, e.value())).collect();
        json!({"value": e.value(), "names": names_equal(&named, e.value())})
    }};
}

fn run_enum(input: &Obj) -> Res<Value> {
    keys(input, &["op", "type", "value"])?;
    let ty = string(get(input, "type")?)?.to_string();
    let value = int(get(input, "value")?)?;
    Ok(match ty.as_str() {
        "ROTATION_DIR" => scoped_cast!(RotationDir, value),
        "CAMERA_TYPE" => scoped_cast!(CameraType, value),
        "PROJECTION_TYPE" => scoped_cast!(ProjectionType, value),
        "GRID3D_TYPE" => scoped_cast!(Grid3dType, value),
        "RENDER_ENGINE" => scoped_cast!(RenderEngine, value),
        "MATERIAL_MODE" => scoped_cast!(MaterialMode, value),
        "VIEW3D_TYPE" => scoped_cast!(View3dType, value),
        "BOOL_FORMAT" => scoped_cast!(BoolFormat, value),
        "NUMBERING_TYPE" => {
            let mut out = unscoped_cast!(NumberingType, value);
            let numeric = ArrayAxis::type_is_numeric(NumberingType::try_new(value)?);
            if let Some(o) = out.as_object_mut() {
                o.insert("numeric".into(), json!(numeric));
            }
            out
        }
        "ARRAY_TYPE_T" => unscoped_cast!(ArrayTypeT, value),
        "RESOLUTION_CONTEXT" => unscoped_cast!(ResolutionContext, value),
        _ => return Err("unknown type".into()),
    })
}

// ---------------------------------------------------------------------------------------------
// EDA_IU_SCALE.

fn run_iu_scale(input: &Obj) -> Res<Value> {
    keys(input, &["op", "scale", "fn", "arg"])?;
    let scale_value = get(input, "scale")?;
    // A named scale, or {"iu_per_mm": bits} for EDA_IU_SCALE( aIUPerMM ).
    let scale = match scale_value.as_str() {
        Some("gerb") => GERB_IU_SCALE,
        Some("pcb") => PCB_IU_SCALE,
        Some("draw_sheet") => DRAW_SHEET_IU_SCALE,
        Some("sch") => SCH_IU_SCALE,
        Some("unity") => UNITY_SCALE,
        Some(_) => return Err("unknown scale".into()),
        None => {
            let custom = object(scale_value)?;
            keys(custom, &["iu_per_mm"])?;
            EdaIuScale::new(decode_bits(get(custom, "iu_per_mm")?)?)
        }
    };
    let arg = get(input, "arg")?;
    let value = match string(get(input, "fn")?)? {
        "IUTomm" => bits(scale.iu_to_mm(int(arg)?)),
        "mmToIU" => json!(scale.mm_to_iu(decode_bits(arg)?).map_err(PortError::from)?),
        "MilsToIU" => json!(scale.mils_to_iu(int(arg)?).map_err(PortError::from)?),
        "IUToMils" => json!(scale.iu_to_mils(int(arg)?).map_err(PortError::from)?),
        "IUToNm" => json!(scale.iu_to_nm(int(arg)?).map_err(PortError::from)?),
        "NmToIU" => json!(scale.nm_to_iu(int64(arg)?).map_err(PortError::from)?),
        "NmToIUD" => bits(scale.nm_to_iud(int64(arg)?)),
        _ => return Err("unknown function".into()),
    };
    Ok(json!({"fields": scale_fields(&scale), "value": value}))
}

// ---------------------------------------------------------------------------------------------
// UTIL::CFG_MAP.

fn run_config_map(input: &Obj) -> Res<Value> {
    keys(input, &["op", "kind", "map", "lookups"])?;
    let kind = string(get(input, "kind")?)?.to_string();
    if kind != "int" && kind != "rotation_dir" {
        return Err("unknown kind".into());
    }
    let mut map: Vec<(i32, i64)> = Vec::new();
    for entry in list(get(input, "map")?)? {
        let pair = array(entry)?;
        let [native, conf] = pair.as_slice() else {
            return Err("expected pair".into());
        };
        map.push((int(native)?, int64(conf)?));
    }
    let mut out = Vec::new();
    for lookup in list(get(input, "lookups")?)? {
        let lookup = object(lookup)?;
        keys(lookup, &["fn", "arg"])?;
        let arg = get(lookup, "arg")?;
        let fname = string(get(lookup, "fn")?)?;
        if fname != "conf" && fname != "val" {
            return Err("unknown function".into());
        }
        let result = if kind == "int" {
            if fname == "conf" {
                json!(get_config_for_val(&map, &int(arg)?)?)
            } else {
                json!(get_val_from_config(&map, int64(arg)?)?)
            }
        } else {
            let typed: Vec<(RotationDir, i64)> =
                map.iter().map(|&(n, c)| (RotationDir::new(n), c)).collect();
            if fname == "conf" {
                json!(get_config_for_val(&typed, &RotationDir::new(int(arg)?))?)
            } else {
                json!(get_val_from_config(&typed, int64(arg)?)?.value())
            }
        };
        out.push(result);
    }
    Ok(Value::Array(out))
}

// ---------------------------------------------------------------------------------------------
// ARRAY_OPTIONS and its subclasses.

fn options_state(o: &ArrayOptions) -> Value {
    json!([
        o.array_type.value(),
        o.should_number,
        o.arrange_selection,
        o.reannotate_footprints,
        o.numbering_start_is_specified
    ])
}

fn options_steps(o: &mut ArrayOptions, steps: &[Value]) -> Res<Vec<Value>> {
    let mut out = Vec::new();
    for step in steps {
        let step = object(step)?;
        let name = string(get(step, "do")?)?;
        let value = match name {
            "SetShouldNumber"
            | "SetShouldArrangeSelection"
            | "SetSShouldReannotateFootprints"
            | "SetNumberingStartIsSpecified" => {
                keys(step, &["do", "value"])?;
                let v = boolean(get(step, "value")?)?;
                match name {
                    "SetShouldNumber" => o.set_should_number(v),
                    "SetShouldArrangeSelection" => o.set_should_arrange_selection(v),
                    "SetSShouldReannotateFootprints" => o.set_s_should_reannotate_footprints(v),
                    _ => o.set_numbering_start_is_specified(v),
                }
                Value::Null
            }
            "ShouldNumberItems"
            | "ShouldArrangeSelection"
            | "ShouldReannotateFootprints"
            | "GetNumberingStartIsSpecified" => {
                keys(step, &["do"])?;
                json!(match name {
                    "ShouldNumberItems" => o.should_number_items(),
                    "ShouldArrangeSelection" => o.should_arrange_selection(),
                    "ShouldReannotateFootprints" => o.should_reannotate_footprints(),
                    _ => o.get_numbering_start_is_specified(),
                })
            }
            _ => return Err("unknown step".into()),
        };
        out.push(value);
    }
    Ok(out)
}

fn run_array_options(input: &Obj) -> Res<Value> {
    keys(input, &["op", "type", "steps"])?;
    let ty = ArrayTypeT::try_new(int(get(input, "type")?)?)?;
    let steps = list(get(input, "steps")?)?;
    let mut o = ArrayOptions::new(ty);
    let initial = options_state(&o);
    let results = options_steps(&mut o, steps)?;
    Ok(json!({"initial": initial, "results": results, "state": options_state(&o)}))
}

fn vec_out(v: &Vector2I) -> Value {
    json!([v.x, v.y])
}

fn axis_out(a: &ArrayAxis) -> Value {
    let (t, offset, step, lower) = a.state();
    json!([t.value(), offset, step, lower])
}

/// The fixture standing in for the deferred `ARRAY_AXIS()`: the state `common/array_axis.cpp`
/// gives (`NUMBERING_NUMERIC`, 0, 1, false). Fixture results never include axis state.
fn fixture_axis() -> kicad_include_base::Result<ArrayAxis> {
    Ok(ArrayAxis::from_state((
        NumberingType::NUMBERING_NUMERIC,
        0,
        1,
        false,
    )))
}

fn mode(input: &Obj) -> Res<bool> {
    match string(get(input, "mode")?)? {
        "production" => Ok(true),
        "fixture" => Ok(false),
        _ => Err("unknown mode".into()),
    }
}

/// Refusal of `ARRAY_GRID_OPTIONS::GetTransform` (and `getGridCoords`) on an axis of size 0.
pub const GRID_COORDS_UNDEFINED: &str =
    "undefined: ARRAY_GRID_OPTIONS::getGridCoords evaluates n % axisSize with axisSize 0";

/// One deferred override call on the constructed options (`GetArraySize`, `GetItemNumber`,
/// `GetTransform` with its position), or none. `grid_axis` is the grid's `axisSize`
/// (`m_horizontalThenVertical ? m_nx : m_ny`); `None` for circular options.
///
/// No request can change the grid or circular members, so `GetTransform` runs on the default
/// state. The grid body's integer `n % axisSize` with `axisSize == 0` is undefined and refused
/// first. The circular body's `360.0 * n / double( m_nPts )` divides by a `double` 0, which
/// gives NaN or an infinity; `EDA_ANGLE::Normalize` maps non-finite angles to 0, so the
/// default centre and `m_rotateItems == false` give a defined result, and the call defers to
/// `common.application.ui.p001` like the other overrides.
fn virtual_call(o: &dyn ArrayOptionsApi, call: &Value, grid_axis: Option<i32>) -> Res<Value> {
    if call.is_null() {
        return Ok(Value::Null);
    }
    let call = object(call)?;
    let transform = call.get("fn").and_then(Value::as_str) == Some("GetTransform");
    keys(
        call,
        if transform {
            &["fn", "n", "pos"]
        } else {
            &["fn", "n"]
        },
    )?;
    let n = int(get(call, "n")?)?;
    Ok(match string(get(call, "fn")?)? {
        "GetArraySize" => json!(o.get_array_size()?),
        "GetItemNumber" => wx_out(&o.get_item_number(n)?),
        "GetTransform" => {
            let pos = array(get(call, "pos")?)?;
            let [x, y] = pos.as_slice() else {
                return Err("expected pair".into());
            };
            let pos = Vector2I::new(int(x)?, int(y)?);
            if grid_axis == Some(0) || (grid_axis == Some(-1) && n == i32::MIN) {
                return Err(GRID_COORDS_UNDEFINED.into());
            }
            let t = o.get_transform(n, &pos)?;
            json!({"offset": vec_out(&t.offset), "rotation": bits(t.rotation.as_degrees())})
        }
        _ => return Err("unknown function".into()),
    })
}

fn run_array_grid(input: &Obj) -> Res<Value> {
    keys(input, &["op", "mode", "steps", "call"])?;
    let production = mode(input)?;
    let steps = list(get(input, "steps")?)?;
    let call = get(input, "call")?;
    let mut g = if production {
        ArrayGridOptions::new()?
    } else {
        ArrayGridOptions::construct_with(&mut fixture_axis)?
    };
    let results = options_steps(&mut g.base, steps)?;
    let mut state = json!({
        "base": options_state(&g.base),
        "centred": g.centred, "nx": g.nx, "ny": g.ny,
        "horizontal_then_vertical": g.horizontal_then_vertical,
        "reverse_numbering_alternate": g.reverse_numbering_alternate,
        "delta": vec_out(&g.delta), "offset": vec_out(&g.offset),
        "stagger": g.stagger, "stagger_rows": g.stagger_rows,
        "two_d_array_numbering": g.two_d_array_numbering,
    });
    if production {
        if let Some(o) = state.as_object_mut() {
            o.insert(
                "axes".into(),
                json!([axis_out(&g.pri_axis), axis_out(&g.sec_axis)]),
            );
        }
    }
    // const int axisSize = m_horizontalThenVertical ? m_nx : m_ny; (long to int: modular).
    let axis_size = if g.horizontal_then_vertical {
        g.nx
    } else {
        g.ny
    } as i32;
    let called = virtual_call(&g, call, Some(axis_size))?;
    Ok(json!({"results": results, "state": state, "call": called}))
}

fn run_array_circular(input: &Obj) -> Res<Value> {
    keys(input, &["op", "mode", "steps", "call"])?;
    let production = mode(input)?;
    let steps = list(get(input, "steps")?)?;
    let call = get(input, "call")?;
    let mut c = if production {
        ArrayCircularOptions::new()?
    } else {
        ArrayCircularOptions::construct_with(&mut fixture_axis)?
    };
    let results = options_steps(&mut c.base, steps)?;
    let mut state = json!({
        "base": options_state(&c.base),
        "n_pts": c.n_pts,
        "angle": bits(c.angle.as_degrees()),
        "angle_offset": bits(c.angle_offset.as_degrees()),
        "clockwise": c.clockwise,
        "centre": vec_out(&c.centre),
        "rotate_items": c.rotate_items,
    });
    if production {
        if let Some(o) = state.as_object_mut() {
            o.insert("axes".into(), json!([axis_out(&c.axis)]));
        }
    }
    let called = virtual_call(&c, call, None)?;
    Ok(json!({"results": results, "state": state, "call": called}))
}

// ---------------------------------------------------------------------------------------------
// COLUMN_FORMATTER and CLIPBOARD_MIME_DATA.

/// A host `UNITS_PROVIDER` or `REPORTER` (only its identity is observed).
#[derive(Debug)]
struct HostObject(#[allow(dead_code)] u8);

const HOST_OBJECTS: usize = 4;

fn run_column_formatter(input: &Obj) -> Res<Value> {
    keys(
        input,
        &[
            "op",
            "units_provider",
            "include_units",
            "bool_format",
            "reporter",
        ],
    )?;
    let providers = [HostObject(0), HostObject(1), HostObject(2), HostObject(3)];
    let reporters = [HostObject(0), HostObject(1), HostObject(2), HostObject(3)];
    let index = |v: &Value| -> Res<usize> {
        let n = int(v)?;
        usize::try_from(n)
            .ok()
            .filter(|&n| n < HOST_OBJECTS)
            .ok_or_else(|| "integer out of range".into())
    };
    let provider = providers
        .get(index(get(input, "units_provider")?)?)
        .ok_or("integer out of range")?;
    let include_units = boolean(get(input, "include_units")?)?;
    let bool_format = BoolFormat::new(int(get(input, "bool_format")?)?);
    let reporter = reporters
        .get(index(get(input, "reporter")?)?)
        .ok_or("integer out of range")?;
    let f = ColumnFormatter::new(provider, include_units, bool_format, reporter);
    let which = |all: &[HostObject; HOST_OBJECTS], one: &HostObject| {
        all.iter().position(|o| core::ptr::eq(o, one))
    };
    Ok(json!({
        "units_provider": which(&providers, f.units_provider),
        "include_units": f.include_units,
        "bool_format": f.bool_format.value(),
        "reporter": which(&reporters, f.reporter),
    }))
}

fn run_clipboard_mime(input: &Obj) -> Res<Value> {
    keys(input, &["op"])?;
    let d = ClipboardMimeData::new()?;
    Ok(json!({
        "mime_type": wx_out(&d.mime_type),
        "data_len": d.data.get_data_len(),
        "buf_size": d.data.get_buf_size(),
        "image": d.image.is_some(),
    }))
}

fn run(input: &Value) -> Res<Value> {
    let input = object(input)?;
    match op(input)? {
        "constants" => {
            keys(input, &["op"])?;
            constants()
        }
        "enum" => run_enum(input),
        "iu_scale" => run_iu_scale(input),
        "config_map" => run_config_map(input),
        "array_options" => run_array_options(input),
        "array_grid" => run_array_grid(input),
        "array_circular" => run_array_circular(input),
        "base_set" => base_set::run(input),
        "column_formatter" => run_column_formatter(input),
        "clipboard_mime" => run_clipboard_mime(input),
        "defaults" => defaults::run(input),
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

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
