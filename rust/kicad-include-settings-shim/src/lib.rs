// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.settings.application.ui.p001` (the `include/settings` application
//! headers). It mirrors `port/oracle/shims/include_settings_p001.cpp`: texts as their `wchar_t`
//! units, `double` values as exact IEEE bits, objects of the settings classes as fixtures whose
//! members are the request's (standing in for the deferred constructors), scripted calls with
//! the state after each, and the C++ adapter's validation order and messages.
//!
//! Members defined in `common/settings/*.cpp` are typed `unported` deferrals; the oracle reaches
//! renamed stand-ins at the same points. `nlohmann::json` is the [`json`] host model of the
//! vendored library.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

pub mod json;

use std::cell::RefCell;

use kicad_gal::Color4D;
use kicad_include_settings::app_settings::{
    AppGraphics, AppSettingsBase, AppSystem, ArcEditMode, ColorPicker, CrossProbingSettings,
    CursorSettings, FieldsTableSettings, FindReplace, LegacyFrameName, LibTree,
    PanelDesignBlockChooser, Plugins, Printing, SearchPane, SelectionZoom, WindowSettings,
    WindowState,
};
use kicad_include_settings::color_settings::{ColorMap, ColorMapParam, ColorSettings};
use kicad_include_settings::common_settings::{
    Api, AppTheme, Appearance, AutoBackup, BackupFormat, BackupLocation, CommonGraphics,
    CommonSettings, CommonSystem, DoNotShowAgain, EmbedFileDefaults, Environment, Git,
    GitRepository, IconTheme, Input, PackageManager, RelativePathDefaults, Session, SpaceMouse,
    TouchpadMode,
};
use kicad_include_settings::cvpcb_settings::CvpcbSettings;
use kicad_include_settings::environment::{EnvVarItem, DEFAULT_IS_DEFINED_EXTERNALLY};
use kicad_include_settings::foreign::{
    ArcDrawModeValue, BoardOpacityDefaultsSlot, CommonSettingsInternalsSlot, GridSettingsSlot,
    MagneticSettingsSlot, PcbDisplayOptionsSlot, PcbViewersSettingsSlot, TemplatesSlot, WxPoint,
    WxSize,
};
use kicad_include_settings::json_settings::{
    JsonSettings, JsonSettingsHandle, SettingsLoc, SettingsManagerHandle, TRACE_SETTINGS,
};
use kicad_include_settings::json_settings_internals::{JsonSettingsInternals, NlohmannJson};
use kicad_include_settings::kicad_settings::{
    KicadSettings, LibOverride, PCM_DEFAULT_REPOSITORY_URL, TEMPLATE_FILTER_CHOICE_DEFAULT,
};
use kicad_include_settings::nested_settings::NestedSettings;
use kicad_include_settings::{color_settings, environment, Error as PortError, UNIT};
use kicad_map_helpers::wx_string::{WChar, WxString};
use serde_json::{json, Map, Value};

use crate::json::{json_value, read_json, Json, Pointer};

/// Request bounds, identical in the C++ adapter.
const MAX_UNITS: usize = 4096;
const MAX_CALLS: usize = 16;
const MAX_BYTES: usize = 256;
const MAX_ENTRIES: usize = 16;
const HANDLES: i64 = 4;
const MAX_POINTER_TOKENS: usize = 16;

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
impl From<PortError> for Error {
    fn from(e: PortError) -> Self {
        match e {
            PortError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            PortError::Undefined(what) => Self::Invalid(format!("undefined: {what}")),
            PortError::Wx(_) => Self::Invalid("wxString allocation refused".into()),
            PortError::Json { what, .. } => Self::Invalid(format!("json: {what}")),
            PortError::Limit(what) => Self::Invalid(format!("limit: {what}")),
            PortError::Alloc => Self::Invalid("allocation refused".into()),
        }
    }
}
type Result<T> = std::result::Result<T, Error>;

// ---------------------------------------------------------------------------------------------
// Request values.

fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn get<'a>(v: &'a Value, name: &str) -> &'a Value {
    v.get(name).unwrap_or(&Value::Null)
}
fn integer(v: &Value, min: i64, max: i64, name: &str) -> Result<i64> {
    v.as_number()
        .and_then(serde_json::Number::as_i64)
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| format!("expected integer: {name}").into())
}
fn int32(v: &Value, name: &str) -> Result<i32> {
    let n = integer(v, i64::from(i32::MIN), i64::from(i32::MAX), name)?;
    i32::try_from(n).map_err(|_| format!("expected integer: {name}").into())
}
fn boolean(v: &Value, name: &str) -> Result<bool> {
    v.as_bool()
        .ok_or_else(|| format!("expected bool: {name}").into())
}
fn std_string(v: &Value, name: &str) -> Result<String> {
    v.as_str()
        .filter(|s| s.len() <= MAX_BYTES)
        .map(str::to_string)
        .ok_or_else(|| format!("expected string: {name}").into())
}
fn units(v: &Value, name: &str) -> Result<WxString> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_UNITS)
        .ok_or_else(|| format!("expected units: {name}"))?;
    let mut out: Vec<WChar> = Vec::with_capacity(items.len());
    for item in items {
        out.push(int32(item, name)?);
    }
    WxString::from_units(&out).map_err(|_| "wxString allocation refused".into())
}
fn units_of(s: &WxString) -> Value {
    json!(s.units())
}
fn bits(v: &Value, name: &str) -> Result<f64> {
    let message = || -> Error { format!("expected bits: {name}").into() };
    let s = v.as_str().ok_or_else(message)?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(message());
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| message())
}
fn bits_of(v: f64) -> Value {
    json!(format!("{:016x}", v.to_bits()))
}
fn color(v: &Value, name: &str) -> Result<Color4D> {
    if !v.is_object() {
        return Err(format!("expected color: {name}").into());
    }
    keys(v, &["r", "g", "b", "a", "text"])?;
    let mut out = Color4D::new();
    out.r = bits(get(v, "r"), name)?;
    out.g = bits(get(v, "g"), name)?;
    out.b = bits(get(v, "b"), name)?;
    out.a = bits(get(v, "a"), name)?;
    let text = get(v, "text");
    if !text.is_null() {
        out.m_text = Some(std::rc::Rc::new(units(text, name)?));
    }
    Ok(out)
}
fn color_of(c: &Color4D) -> Value {
    json!({"r": bits_of(c.r), "g": bits_of(c.g), "b": bits_of(c.b), "a": bits_of(c.a),
           "text": c.m_text.as_ref().map_or(Value::Null, |t| units_of(t))})
}
fn handle(v: &Value, name: &str) -> Result<Option<u64>> {
    if v.is_null() {
        return Ok(None);
    }
    Ok(Some(integer(v, 0, HANDLES - 1, name)?.unsigned_abs()))
}
fn handle_of(h: Option<u64>) -> Value {
    h.map_or(Value::Null, |h| json!(h))
}
fn bytes_of(s: &[u8]) -> Value {
    json!(String::from_utf8_lossy(s))
}

/// A call's arguments: an array of `min` to `max` values.
fn args(call: &Value, min: usize, max: usize) -> Result<&Vec<Value>> {
    let name = get(call, "call").as_str().unwrap_or_default();
    get(call, "args")
        .as_array()
        .filter(|a| (min..=max).contains(&a.len()))
        .ok_or_else(|| format!("expected args: {name}").into())
}
fn arg(a: &[Value], index: usize) -> &Value {
    a.get(index).unwrap_or(&Value::Null)
}

/// The calls of a request, each `{"call": name, "args": [...]}`; "destroy" may only be last.
fn calls(v: &Value) -> Result<Vec<Value>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or("expected 0 to 16 calls")?;
    let mut out: Vec<Value> = Vec::new();
    for call in items {
        keys(call, &["call", "args"])?;
        let name = get(call, "call").as_str().ok_or("expected string: call")?;
        if !get(call, "args").is_array() {
            return Err(format!("expected args: {name}").into());
        }
        if out.last().is_some_and(|c| get(c, "call") == "destroy") {
            return Err("destroy must be the last call".into());
        }
        out.push(call.clone());
    }
    Ok(out)
}

/// What a scripted call did to its object.
enum Step {
    /// The call returned this value.
    Value(Value),
    /// "destroy" completed without reaching a deferred destructor.
    Destroyed,
}

/// Runs the calls in order, as the C++ `RunCalls`: the state before, each call's value and the
/// state after it. A deferral (an `unported` error) ends the request.
fn run_calls<F, S>(calls: &[Value], mut invoke: F, mut state: S) -> Result<Value>
where
    F: FnMut(&Value, &str) -> Result<Step>,
    S: FnMut() -> Result<Value>,
{
    let initial = state()?;
    let mut replies = Vec::new();
    for call in calls {
        let name = get(call, "call").as_str().unwrap_or_default();
        if name == "destroy" {
            args(call, 0, 0)?;
        }
        match invoke(call, name)? {
            Step::Value(value) => {
                replies.push(json!({"call": name, "value": value, "state": state()?}));
            }
            Step::Destroyed => {
                replies.push(json!({"call": name, "value": null, "state": null}));
                return Ok(json!({"initial": initial, "calls": replies}));
            }
        }
    }
    Ok(json!({"initial": initial, "calls": replies}))
}

// ---------------------------------------------------------------------------------------------
// ENV_VAR_ITEM.

fn env_state(item: &EnvVarItem) -> Result<Value> {
    Ok(json!({
        "key": units_of(&item.get_key()?),
        "value": units_of(item.get_value()),
        "default": units_of(&item.get_default()?),
        "settings_value": units_of(&item.get_settings_value()?),
        "builtin": item.get_builtin(),
        "external": item.get_defined_externally(),
        "in_settings": item.get_defined_in_settings(),
    }))
}

fn run_env(input: &Value) -> Result<Value> {
    keys(input, &["op", "ctor", "calls"])?;
    let ctor = get(input, "ctor");
    keys(ctor, &["kind", "args"])?;
    let kind = get(ctor, "kind").as_str().ok_or("expected string: kind")?;
    let a = get(ctor, "args");
    let item = match kind {
        "value" => {
            let a = a
                .as_array()
                .filter(|a| a.len() <= 2)
                .ok_or("expected args: ctor")?;
            if a.is_empty() {
                EnvVarItem::new(&WxString::new(), DEFAULT_IS_DEFINED_EXTERNALLY)?
            } else {
                let value = units(arg(a, 0), "value")?;
                if a.len() == 1 {
                    EnvVarItem::new(&value, DEFAULT_IS_DEFINED_EXTERNALLY)?
                } else {
                    let external = boolean(arg(a, 1), "external")?;
                    EnvVarItem::new(&value, external)?
                }
            }
        }
        "key" => {
            let a = a
                .as_array()
                .filter(|a| (2..=3).contains(&a.len()))
                .ok_or("expected args: ctor")?;
            let key = units(arg(a, 0), "key")?;
            let value = units(arg(a, 1), "value")?;
            if a.len() == 2 {
                EnvVarItem::with_key(&key, &value, &WxString::new())?
            } else {
                let default = units(arg(a, 2), "default")?;
                EnvVarItem::with_key(&key, &value, &default)?
            }
        }
        _ => return Err("unknown ctor".into()),
    };
    let calls = calls(get(input, "calls"))?;
    let item = RefCell::new(Some(item));
    let invoke = |call: &Value, name: &str| -> Result<Step> {
        let mut slot = item.borrow_mut();
        if name == "destroy" {
            if let Some(owned) = slot.take() {
                owned.destroy();
            }
            return Ok(Step::Destroyed);
        }
        let e = slot.as_mut().ok_or("unknown call")?;
        let value = match name {
            "get_defined_externally" => {
                args(call, 0, 0)?;
                json!(e.get_defined_externally())
            }
            "set_defined_externally" => {
                let a = args(call, 0, 1)?;
                let flag = if a.is_empty() {
                    environment::DEFAULT_SET_DEFINED
                } else {
                    boolean(arg(a, 0), "arg")?
                };
                e.set_defined_externally(flag);
                Value::Null
            }
            "get_defined_in_settings" => {
                args(call, 0, 0)?;
                json!(e.get_defined_in_settings())
            }
            "set_defined_in_settings" => {
                let a = args(call, 0, 1)?;
                let flag = if a.is_empty() {
                    environment::DEFAULT_SET_DEFINED
                } else {
                    boolean(arg(a, 0), "arg")?
                };
                e.set_defined_in_settings(flag);
                Value::Null
            }
            "get_key" => {
                args(call, 0, 0)?;
                units_of(&e.get_key()?)
            }
            "get_value" => {
                args(call, 0, 0)?;
                units_of(e.get_value())
            }
            "set_value" => {
                let a = args(call, 1, 1)?;
                e.set_value(&units(arg(a, 0), "arg")?)?;
                Value::Null
            }
            "get_default" => {
                args(call, 0, 0)?;
                units_of(&e.get_default()?)
            }
            "get_settings_value" => {
                args(call, 0, 0)?;
                units_of(&e.get_settings_value()?)
            }
            "set_settings_value" => {
                let a = args(call, 1, 1)?;
                e.set_settings_value(&units(arg(a, 0), "arg")?)?;
                Value::Null
            }
            "get_builtin" => {
                args(call, 0, 0)?;
                json!(e.get_builtin())
            }
            "is_default" => {
                args(call, 0, 0)?;
                json!(e.is_default())
            }
            "copy" => {
                args(call, 0, 0)?;
                let copy = e.try_clone()?;
                env_state(&copy)?
            }
            _ => return Err("unknown call".into()),
        };
        Ok(Step::Value(value))
    };
    let state = || -> Result<Value> {
        match item.borrow().as_ref() {
            Some(e) => env_state(e),
            None => Ok(Value::Null),
        }
    };
    run_calls(&calls, invoke, state)
}

// ---------------------------------------------------------------------------------------------
// JSON_SETTINGS.

/// A `JsonSettings` whose members are the request's (the C++ `FIXTURE_JSON::Apply`).
fn json_settings_fixture(v: &Value) -> Result<JsonSettings<Json>> {
    keys(
        v,
        &[
            "filename",
            "legacy_filename",
            "location",
            "create_if_missing",
            "create_if_default",
            "write_file",
            "modified",
            "file_synced",
            "last_save_failed",
            "delete_legacy_after_migration",
            "write_implicitly",
            "reset_params_if_missing",
            "schema_version",
            "is_future_format",
            "manager",
        ],
    )?;
    let filename = units(get(v, "filename"), "filename")?;
    let legacy_filename = units(get(v, "legacy_filename"), "legacy_filename")?;
    let location = SettingsLoc::new(int32(get(v, "location"), "location")?);
    let create_if_missing = boolean(get(v, "create_if_missing"), "create_if_missing")?;
    let create_if_default = boolean(get(v, "create_if_default"), "create_if_default")?;
    let write_file = boolean(get(v, "write_file"), "write_file")?;
    let modified = boolean(get(v, "modified"), "modified")?;
    let file_synced = boolean(get(v, "file_synced"), "file_synced")?;
    let last_save_failed = boolean(get(v, "last_save_failed"), "last_save_failed")?;
    let delete_legacy_after_migration = boolean(
        get(v, "delete_legacy_after_migration"),
        "delete_legacy_after_migration",
    )?;
    let write_implicitly = boolean(get(v, "write_implicitly"), "write_implicitly")?;
    let reset_params_if_missing =
        boolean(get(v, "reset_params_if_missing"), "reset_params_if_missing")?;
    let schema_version = int32(get(v, "schema_version"), "schema_version")?;
    let is_future_format = boolean(get(v, "is_future_format"), "is_future_format")?;
    let manager = handle(get(v, "manager"), "manager")?.map(SettingsManagerHandle);
    Ok(JsonSettings {
        filename,
        legacy_filename,
        location,
        params: Vec::new(),
        nested_settings: Vec::new(),
        create_if_missing,
        create_if_default,
        write_file,
        modified,
        file_synced,
        last_save_failed,
        delete_legacy_after_migration,
        write_implicitly,
        reset_params_if_missing,
        schema_version,
        is_future_format,
        manager,
        migrators: Default::default(),
        internals: None,
    })
}

/// A `JsonSettings` for the base of a fixture whose JSON members no request reads.
fn json_settings_base(location: SettingsLoc) -> JsonSettings<Json> {
    JsonSettings {
        filename: WxString::new(),
        legacy_filename: WxString::new(),
        location,
        params: Vec::new(),
        nested_settings: Vec::new(),
        create_if_missing: false,
        create_if_default: false,
        write_file: false,
        modified: false,
        file_synced: false,
        last_save_failed: false,
        delete_legacy_after_migration: false,
        write_implicitly: false,
        reset_params_if_missing: false,
        schema_version: 0,
        is_future_format: false,
        manager: None,
        migrators: Default::default(),
        internals: None,
    }
}

fn json_settings_state(s: &JsonSettings<Json>) -> Value {
    json!({
        "filename": units_of(&s.filename),
        "legacy_filename": units_of(&s.legacy_filename),
        "location": s.location.value(),
        "create_if_missing": s.create_if_missing,
        "create_if_default": s.create_if_default,
        "write_file": s.write_file,
        "modified": s.modified,
        "file_synced": s.file_synced,
        "last_save_failed": s.last_save_failed,
        "delete_legacy_after_migration": s.delete_legacy_after_migration,
        "write_implicitly": s.write_implicitly,
        "reset_params_if_missing": s.reset_params_if_missing,
        "schema_version": s.schema_version,
        "is_future_format": s.is_future_format,
        "manager": handle_of(s.manager.map(|h| h.0)),
    })
}

fn run_json_settings(input: &Value) -> Result<Value> {
    keys(input, &["op", "settings", "calls"])?;
    let fixture = json_settings_fixture(get(input, "settings"))?;
    let calls = calls(get(input, "calls"))?;
    let slot = RefCell::new(Some(fixture));
    let invoke = |call: &Value, name: &str| -> Result<Step> {
        let mut slot = slot.borrow_mut();
        if name == "destroy" {
            if let Some(owned) = slot.take() {
                owned.destroy()?;
            }
            return Ok(Step::Destroyed);
        }
        let f = slot.as_mut().ok_or("unknown call")?;
        let value = match name {
            "get_filename" => {
                args(call, 0, 0)?;
                units_of(&f.get_filename()?)
            }
            "set_filename" => {
                let a = args(call, 1, 1)?;
                f.set_filename(&units(arg(a, 0), "arg")?)?;
                Value::Null
            }
            "set_location" => {
                let a = args(call, 1, 1)?;
                f.set_location(SettingsLoc::new(int32(arg(a, 0), "arg")?));
                Value::Null
            }
            "get_location" => {
                args(call, 0, 0)?;
                json!(f.get_location().value())
            }
            "get_owning_project" => {
                args(call, 0, 0)?;
                handle_of(f.get_owning_project().map(|h| h.0))
            }
            "set_legacy_filename" => {
                let a = args(call, 1, 1)?;
                f.set_legacy_filename(&units(arg(a, 0), "arg")?)?;
                Value::Null
            }
            "is_read_only" => {
                args(call, 0, 0)?;
                json!(f.is_read_only())
            }
            "set_read_only" => {
                let a = args(call, 1, 1)?;
                f.set_read_only(boolean(arg(a, 0), "arg")?);
                Value::Null
            }
            "resets_params_if_missing" => {
                args(call, 0, 0)?;
                json!(f.resets_params_if_missing())
            }
            "is_file_synced" => {
                args(call, 0, 0)?;
                json!(f.is_file_synced())
            }
            "last_save_failed" => {
                args(call, 0, 0)?;
                json!(f.last_save_failed())
            }
            "is_future_format" => {
                args(call, 0, 0)?;
                json!(f.is_future_format())
            }
            "set_manager" => {
                let a = args(call, 1, 1)?;
                f.set_manager(handle(arg(a, 0), "arg")?.map(SettingsManagerHandle));
                Value::Null
            }
            "get_file_ext" => {
                args(call, 0, 0)?;
                units_of(&f.get_file_ext()?)
            }
            "get_legacy_file_ext" => {
                args(call, 0, 0)?;
                units_of(&f.get_legacy_file_ext()?)
            }
            _ => return Err("unknown call".into()),
        };
        Ok(Step::Value(value))
    };
    let state = || -> Result<Value> {
        Ok(slot
            .borrow()
            .as_ref()
            .map_or(Value::Null, json_settings_state))
    };
    run_calls(&calls, invoke, state)
}

fn run_json_settings_construct(input: &Value) -> Result<Value> {
    keys(input, &["op", "filename", "location", "schema_version"])?;
    let filename = units(get(input, "filename"), "filename")?;
    let location = int32(get(input, "location"), "location")?;
    let version = int32(get(input, "schema_version"), "schema_version")?;
    let settings = JsonSettings::<Json>::new(&filename, SettingsLoc::new(location), version)?;
    // Unreachable while the constructor is deferred.
    settings.destroy()?;
    Err("unreachable: JSON_SETTINGS three-argument constructor".into())
}

// ---------------------------------------------------------------------------------------------
// JSON_SETTINGS_INTERNALS.

fn set_document(internals: &mut JsonSettingsInternals<Json>, input: &Value) -> Result<()> {
    internals.json = read_json(get(input, "json"))?;
    internals.original = read_json(get(input, "original"))?;
    Ok(())
}

fn internals_state(internals: &JsonSettingsInternals<Json>) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("json".into(), json_value(&internals.json));
    out.insert("original".into(), json_value(&internals.original));
    out
}

/// A pointer the library accepts, with at most 16 tokens and no token of three or more digits.
fn pointer(v: &Value) -> Result<Pointer> {
    let text = std_string(v, "pointer")?;
    let bytes = text.as_bytes();
    if bytes.first().is_some_and(|&b| b != b'/') {
        return Err("expected pointer: pointer".into());
    }
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'~' && !matches!(bytes.get(i + 1), Some(b'0' | b'1')) {
            return Err("expected pointer: pointer".into());
        }
    }
    if !text.is_empty() {
        for (count, token) in text.get(1..).unwrap_or_default().split('/').enumerate() {
            if count + 1 > MAX_POINTER_TOKENS {
                return Err("expected pointer: pointer".into());
            }
            if token.len() >= 3 && token.bytes().all(|b| b.is_ascii_digit()) {
                return Err("limit: array index token".into());
            }
        }
    }
    Ok(Pointer::parse(&text))
}

fn run_internals(input: &Value) -> Result<Value> {
    let call = input
        .get("call")
        .and_then(Value::as_str)
        .ok_or("expected string: call")?;
    match call {
        "construct" => {
            keys(input, &["op", "call"])?;
            let internals = JsonSettingsInternals::<Json>::new();
            return Ok(Value::Object(internals_state(&internals)));
        }
        "clone_from" => {
            keys(input, &["op", "call", "json", "original", "other"])?;
            let mut internals = JsonSettingsInternals::<Json>::new();
            set_document(&mut internals, input)?;
            let other = get(input, "other");
            if other == "self" {
                internals.clone_from_self()?;
                return Ok(json!({"this": internals_state(&internals), "other": null}));
            }
            keys(other, &["json", "original"])?;
            let mut source = JsonSettingsInternals::<Json>::new();
            set_document(&mut source, other)?;
            internals.clone_from(&source)?;
            return Ok(
                json!({"this": internals_state(&internals), "other": internals_state(&source)}),
            );
        }
        "index_pointer" => {
            keys(
                input,
                &["op", "call", "json", "original", "pointer", "assign"],
            )?;
            let mut internals = JsonSettingsInternals::<Json>::new();
            set_document(&mut internals, input)?;
            let pointer = pointer(get(input, "pointer"))?;
            let assign = get(input, "assign");
            let value = if assign.is_null() {
                None
            } else {
                keys(assign, &["value"])?;
                Some(read_json(get(assign, "value"))?)
            };
            let outcome = match internals.index_pointer(&pointer) {
                Ok(target) => {
                    let found = json_value(target);
                    if let Some(value) = value {
                        *target = value;
                    }
                    Ok(found)
                }
                Err(PortError::Json { id, what }) => Err(json!({"id": id, "what": what})),
                Err(other) => return Err(other.into()),
            };
            let mut out = internals_state(&internals);
            match outcome {
                Ok(found) => out.insert("value".into(), found),
                Err(exception) => out.insert("exception".into(), exception),
            };
            return Ok(Value::Object(out));
        }
        _ => {}
    }
    let setter = matches!(call, "set_int" | "set_bool" | "set_string");
    let getter = matches!(call, "get_int" | "get_bool" | "get_string");
    if !setter && !getter && call != "at" && call != "index_string" {
        return Err("unknown call".into());
    }
    if setter {
        keys(input, &["op", "call", "json", "original", "path", "value"])?;
    } else {
        keys(input, &["op", "call", "json", "original", "path"])?;
    }
    let mut internals = JsonSettingsInternals::<Json>::new();
    set_document(&mut internals, input)?;
    let path = std_string(get(input, "path"), "path")?;
    let path = path.as_bytes();
    match call {
        "at" => {
            internals.at(path)?;
        }
        "index_string" => {
            internals.index_string(path)?;
        }
        "get_int" => {
            internals.get::<i32>(path)?;
        }
        "get_bool" => {
            internals.get::<bool>(path)?;
        }
        "get_string" => {
            internals.get::<String>(path)?;
        }
        "set_int" => {
            let value = int32(get(input, "value"), "value")?;
            internals.set_from_string(path, value)?;
        }
        "set_bool" => {
            let value = boolean(get(input, "value"), "value")?;
            internals.set_from_string(path, value)?;
        }
        _ => {
            let value = std_string(get(input, "value"), "value")?;
            internals.set_from_string(path, value)?;
        }
    }
    Err("unreachable: JSON_SETTINGS_INTERNALS path members".into())
}

// ---------------------------------------------------------------------------------------------
// COLOR_MAP_PARAM.

fn map_of(map: Option<&RefCell<ColorMap>>) -> Value {
    map.map_or(Value::Null, |m| {
        Value::Array(
            m.borrow()
                .iter()
                .map(|(k, c)| json!([k, color_of(c)]))
                .collect(),
        )
    })
}

fn param_state(p: &ColorMapParam<'_>, map: Option<&RefCell<ColorMap>>) -> Value {
    json!({
        "path": bytes_of(&p.base.path),
        "read_only": p.base.read_only,
        "clear_unknown_keys": p.base.clear_unknown_keys,
        "key": p.get_key(),
        "default": color_of(&p.get_default()),
        "map": map_of(map),
    })
}

fn run_color_map_param(input: &Value) -> Result<Value> {
    keys(input, &["op", "ctor", "settings", "calls"])?;
    let ctor = get(input, "ctor");
    let ctor_object = ctor.as_object().ok_or("expected object")?;
    let has_read_only = ctor_object.contains_key("read_only");
    if has_read_only {
        keys(ctor, &["path", "key", "default", "map", "read_only"])?;
    } else {
        keys(ctor, &["path", "key", "default", "map"])?;
    }
    let path = std_string(get(ctor, "path"), "path")?;
    let key = int32(get(ctor, "key"), "key")?;
    let default = color(get(ctor, "default"), "default")?;
    let map_value = get(ctor, "map");
    let map = if map_value.is_null() {
        None
    } else {
        let entries = map_value
            .as_array()
            .filter(|a| a.len() <= MAX_ENTRIES)
            .ok_or("expected map")?;
        let mut map = ColorMap::new();
        for entry in entries {
            let pair = entry
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or("expected map")?;
            let entry_key = int32(arg(pair, 0), "map")?;
            let entry_color = color(arg(pair, 1), "map")?;
            map.insert(entry_key, entry_color);
        }
        Some(RefCell::new(map))
    };
    let read_only = if has_read_only {
        Some(boolean(get(ctor, "read_only"), "read_only")?)
    } else {
        None
    };
    let settings_value = get(input, "settings");
    let mut settings = if settings_value.is_null() {
        None
    } else {
        Some(json_settings_fixture(settings_value)?)
    };
    let calls = calls(get(input, "calls"))?;
    let param = ColorMapParam::new(
        path.as_bytes(),
        key,
        default,
        map.as_ref(),
        read_only.unwrap_or(color_settings::DEFAULT_PARAM_READ_ONLY),
    )?;
    let slot = RefCell::new(Some(param));
    let invoke = |call: &Value, name: &str| -> Result<Step> {
        let mut slot = slot.borrow_mut();
        if name == "destroy" {
            drop(slot.take());
            return Ok(Step::Destroyed);
        }
        let p = slot.as_mut().ok_or("unknown call")?;
        let value = match name {
            "get_key" => {
                args(call, 0, 0)?;
                json!(p.get_key())
            }
            "get_default" => {
                args(call, 0, 0)?;
                color_of(&p.get_default())
            }
            "set_default" => {
                args(call, 0, 0)?;
                p.set_default()?;
                Value::Null
            }
            "load" => {
                let a = args(call, 0, 1)?;
                let reset = if a.is_empty() {
                    color_settings::DEFAULT_RESET_IF_MISSING
                } else {
                    boolean(arg(a, 0), "arg")?
                };
                let s = settings.as_ref().ok_or("expected settings: load")?;
                p.load(s, reset)?;
                Value::Null
            }
            "store" => {
                args(call, 0, 0)?;
                p.store(settings.as_mut())?;
                Value::Null
            }
            "matches_file" => {
                args(call, 0, 0)?;
                let s = settings.as_ref().ok_or("expected settings: matches_file")?;
                json!(p.matches_file(s)?)
            }
            _ => return Err("unknown call".into()),
        };
        Ok(Step::Value(value))
    };
    let state = || -> Result<Value> {
        Ok(slot
            .borrow()
            .as_ref()
            .map_or(Value::Null, |p| param_state(p, map.as_ref())))
    };
    run_calls(&calls, invoke, state)
}

// ---------------------------------------------------------------------------------------------
// APP_SETTINGS_BASE, CVPCB_SETTINGS and KICAD_SETTINGS.

fn window_fixture() -> WindowSettings<Json> {
    WindowSettings {
        state: WindowState::default(),
        mru_path: WxString::new(),
        perspective: WxString::new(),
        aui_state: Json::null(),
        zoom_factors: Vec::new(),
        cursor: CursorSettings::value_init(),
        grid: GridSettingsSlot::stand_in(),
    }
}

/// An `AppSettingsBase` standing in for the deferred constructor; no request reads its members.
fn app_fixture() -> AppSettingsBase<Json> {
    AppSettingsBase {
        base: json_settings_base(SettingsLoc::USER),
        cross_probing: CrossProbingSettings::value_init(),
        find_replace: FindReplace::value_init(),
        design_block_chooser_panel: PanelDesignBlockChooser::value_init(),
        graphics: AppGraphics::value_init(),
        color_picker: ColorPicker::value_init(),
        lib_tree: LibTree::value_init(),
        printing: Printing::value_init(),
        search_pane: SearchPane::value_init(),
        system: AppSystem::value_init(),
        plugins: Plugins::value_init(),
        window: window_fixture(),
        color_theme: WxString::new(),
        custom_toolbars: false,
        arc_draw_mode: ArcDrawModeValue::value_init(),
        app_settings_schema_version: 0,
    }
}

fn kicad_fixture() -> KicadSettings<Json> {
    KicadSettings {
        base: app_fixture(),
        left_win_width: 0,
        show_history_panel: false,
        show_git_commit_panel: false,
        open_projects: Vec::new(),
        last_design_block_lib_dir: WxString::new(),
        pcm_repositories: Vec::new(),
        pcm_last_download_dir: WxString::new(),
        pcm_update_check: false,
        pcm_lib_auto_add: false,
        pcm_lib_auto_remove: false,
        pcm_lib_prefix: WxString::new(),
        pcm_last_selected_repo_id: WxString::new(),
        kicad_update_check: false,
        last_update_check_time: WxString::new(),
        last_received_update: WxString::new(),
        template_window_pos: WxPoint::default(),
        template_window_size: WxSize::default(),
        last_used_template: WxString::new(),
        recent_templates: Vec::new(),
        pinned_templates: Vec::new(),
        template_filter_choice: TEMPLATE_FILTER_CHOICE_DEFAULT,
        browsed_templates_path: WxString::new(),
        lib_overrides: Default::default(),
    }
}

fn cvpcb_fixture() -> CvpcbSettings<Json> {
    CvpcbSettings {
        base: app_fixture(),
        viewers: PcbViewersSettingsSlot::stand_in(),
        footprint_viewer: window_fixture(),
        footprint_viewer_display_options: PcbDisplayOptionsSlot::stand_in(),
        footprint_viewer_magnetic_settings: MagneticSettingsSlot::stand_in(),
        filter_flags: 0,
        filter_string: WxString::new(),
        libraries_width: 0,
        footprints_width: 0,
    }
}

/// An application settings fixture of one of the three kinds.
enum AppFixture {
    Base(AppSettingsBase<Json>),
    Cvpcb(CvpcbSettings<Json>),
    Kicad(KicadSettings<Json>),
}

impl AppFixture {
    fn frame(&self) -> &dyn LegacyFrameName {
        match self {
            AppFixture::Base(s) => s,
            AppFixture::Cvpcb(s) => s,
            AppFixture::Kicad(s) => s,
        }
    }

    fn destroy(self) -> kicad_include_settings::Result<()> {
        match self {
            AppFixture::Base(s) => s.destroy(),
            AppFixture::Cvpcb(s) => s.destroy(),
            AppFixture::Kicad(s) => s.destroy(),
        }
    }
}

fn run_app_settings(input: &Value) -> Result<Value> {
    keys(input, &["op", "kind", "calls"])?;
    let kind = get(input, "kind").as_str().ok_or("expected string: kind")?;
    if !matches!(kind, "app_base" | "cvpcb" | "kicad") {
        return Err("unknown kind".into());
    }
    let calls = calls(get(input, "calls"))?;
    let fixture = match kind {
        "app_base" => AppFixture::Base(app_fixture()),
        "cvpcb" => AppFixture::Cvpcb(cvpcb_fixture()),
        _ => AppFixture::Kicad(kicad_fixture()),
    };
    let slot = RefCell::new(Some(fixture));
    let invoke = |call: &Value, name: &str| -> Result<Step> {
        let mut slot = slot.borrow_mut();
        if name == "destroy" {
            if let Some(owned) = slot.take() {
                owned.destroy()?;
            }
            return Ok(Step::Destroyed);
        }
        let f = slot.as_ref().ok_or("unknown call")?;
        let value = match (name, f) {
            ("get_legacy_frame_name", AppFixture::Base(s)) => {
                args(call, 0, 0)?;
                s.get_legacy_frame_name()?
            }
            ("get_legacy_frame_name", AppFixture::Cvpcb(s)) => {
                args(call, 0, 0)?;
                s.get_legacy_frame_name()?
            }
            ("get_legacy_frame_name", AppFixture::Kicad(s)) => {
                args(call, 0, 0)?;
                s.get_legacy_frame_name()?
            }
            ("get_legacy_frame_name_virtual", _) => {
                args(call, 0, 0)?;
                f.frame().get_legacy_frame_name()?
            }
            _ => return Err("unknown call".into()),
        };
        Ok(Step::Value(bytes_of(&value)))
    };
    let state = || -> Result<Value> {
        Ok(match slot.borrow().as_ref() {
            None => Value::Null,
            Some(AppFixture::Kicad(s)) => {
                json!({"template_filter_choice": s.template_filter_choice})
            }
            Some(_) => json!({}),
        })
    };
    run_calls(&calls, invoke, state)
}

// ---------------------------------------------------------------------------------------------
// COLOR_SETTINGS.

fn run_color_settings(input: &Value) -> Result<Value> {
    keys(input, &["op", "name", "override", "calls"])?;
    let name = units(get(input, "name"), "name")?;
    let override_flag = boolean(get(input, "override"), "override")?;
    let calls = calls(get(input, "calls"))?;
    let fixture = ColorSettings {
        base: json_settings_base(SettingsLoc::COLORS),
        display_name: name,
        override_sch_item_colors: override_flag,
        colors: ColorMap::new(),
        default_colors: ColorMap::new(),
    };
    let slot = RefCell::new(Some(fixture));
    let invoke = |call: &Value, name: &str| -> Result<Step> {
        let mut slot = slot.borrow_mut();
        if name == "destroy" {
            if let Some(owned) = slot.take() {
                owned.destroy()?;
            }
            return Ok(Step::Destroyed);
        }
        let c = slot.as_mut().ok_or("unknown call")?;
        let value = match name {
            "get_name" => {
                args(call, 0, 0)?;
                units_of(c.get_name())
            }
            "set_name" => {
                let a = args(call, 1, 1)?;
                c.set_name(&units(arg(a, 0), "arg")?)?;
                Value::Null
            }
            "get_override_sch_item_colors" => {
                args(call, 0, 0)?;
                json!(c.get_override_sch_item_colors())
            }
            "set_override_sch_item_colors" => {
                let a = args(call, 1, 1)?;
                c.set_override_sch_item_colors(boolean(arg(a, 0), "arg")?);
                Value::Null
            }
            _ => return Err("unknown call".into()),
        };
        Ok(Step::Value(value))
    };
    let state = || -> Result<Value> {
        Ok(slot.borrow().as_ref().map_or(
            Value::Null,
            |c| json!({"name": units_of(&c.display_name), "override": c.override_sch_item_colors}),
        ))
    };
    run_calls(&calls, invoke, state)
}

// ---------------------------------------------------------------------------------------------
// COMMON_SETTINGS.

fn common_fixture(enabled: bool, format: i32, internals: bool) -> CommonSettings<Json> {
    let mut backup = AutoBackup::value_init();
    backup.enabled = enabled;
    backup.format = BackupFormat::new(format);
    CommonSettings {
        base: json_settings_base(SettingsLoc::USER),
        appearance: Appearance::value_init(),
        backup,
        env: Environment::value_init(),
        input: Input::value_init(),
        space_mouse: SpaceMouse::value_init(),
        graphics: CommonGraphics::value_init(),
        session: Session::value_init(),
        system: CommonSystem::value_init(),
        do_not_show_again: DoNotShowAgain::value_init(),
        embed_file_defaults: EmbedFileDefaults::value_init(),
        relative_path_defaults: RelativePathDefaults::value_init(),
        board_opacity_defaults: BoardOpacityDefaultsSlot::stand_in(),
        package_manager: PackageManager::value_init(),
        git: Git::value_init(),
        api: Api::value_init(),
        field_name_templates: TemplatesSlot::stand_in(),
        extra_3d_search_dirs: Vec::new(),
        declined_model_preview_requirements: Vec::new(),
        cs_internals: internals.then(|| Box::new(CommonSettingsInternalsSlot::stand_in())),
    }
}

fn run_common_settings(input: &Value) -> Result<Value> {
    keys(input, &["op", "enabled", "format", "cs_internals", "calls"])?;
    let enabled = boolean(get(input, "enabled"), "enabled")?;
    let format = int32(get(input, "format"), "format")?;
    let internals = boolean(get(input, "cs_internals"), "cs_internals")?;
    let calls = calls(get(input, "calls"))?;
    let slot = RefCell::new(Some(common_fixture(enabled, format, internals)));
    let invoke = |call: &Value, name: &str| -> Result<Step> {
        let mut slot = slot.borrow_mut();
        if name == "destroy" {
            if let Some(owned) = slot.take() {
                owned.destroy()?;
            }
            return Ok(Step::Destroyed);
        }
        let s = slot.as_mut().ok_or("unknown call")?;
        let value = match name {
            "autosave_uses_local_history" => {
                args(call, 0, 0)?;
                json!(s.autosave_uses_local_history())
            }
            "cs_internals" => {
                args(call, 0, 0)?;
                let returned: *const CommonSettingsInternalsSlot = s.cs_internals()?;
                let owned = s
                    .cs_internals
                    .as_deref()
                    .map(|b| b as *const CommonSettingsInternalsSlot);
                json!(owned == Some(returned))
            }
            "cs_internals_const" => {
                args(call, 0, 0)?;
                let returned: *const CommonSettingsInternalsSlot = s.cs_internals_const()?;
                let owned = s
                    .cs_internals
                    .as_deref()
                    .map(|b| b as *const CommonSettingsInternalsSlot);
                json!(owned == Some(returned))
            }
            _ => return Err("unknown call".into()),
        };
        Ok(Step::Value(value))
    };
    let state = || -> Result<Value> {
        Ok(slot.borrow().as_ref().map_or(Value::Null, |s| {
            json!({"enabled": s.backup.enabled, "format": s.backup.format.value(),
                   "cs_internals": s.cs_internals.is_some()})
        }))
    };
    run_calls(&calls, invoke, state)
}

// ---------------------------------------------------------------------------------------------
// NESTED_SETTINGS.

fn run_nested_settings(input: &Value) -> Result<Value> {
    keys(input, &["op", "parent", "calls"])?;
    let parent = handle(get(input, "parent"), "parent")?.map(JsonSettingsHandle);
    let calls = calls(get(input, "calls"))?;
    let fixture = NestedSettings {
        base: json_settings_base(SettingsLoc::NESTED),
        parent,
        path: Vec::new(),
    };
    let slot = RefCell::new(Some(fixture));
    let invoke = |call: &Value, name: &str| -> Result<Step> {
        let mut slot = slot.borrow_mut();
        if name == "destroy" {
            if let Some(owned) = slot.take() {
                owned.destroy()?;
            }
            return Ok(Step::Destroyed);
        }
        let n = slot.as_mut().ok_or("unknown call")?;
        match name {
            "get_parent" => {
                args(call, 0, 0)?;
                Ok(Step::Value(handle_of(n.get_parent().map(|h| h.0))))
            }
            _ => Err("unknown call".into()),
        }
    };
    let state = || -> Result<Value> {
        Ok(slot.borrow().as_ref().map_or(
            Value::Null,
            |n| json!({"parent": handle_of(n.parent.map(|h| h.0))}),
        ))
    };
    run_calls(&calls, invoke, state)
}

// ---------------------------------------------------------------------------------------------
// Constants and value initialisation.

fn named<T: Copy>(values: &[(&str, T)], value: impl Fn(T) -> i32) -> Value {
    Value::Array(
        values
            .iter()
            .map(|(name, v)| json!([name, value(*v)]))
            .collect(),
    )
}

fn texts(items: &[WxString]) -> Value {
    Value::Array(items.iter().map(units_of).collect())
}

fn window_state_of(s: &WindowState) -> Value {
    json!({"maximized": s.maximized, "size_x": s.size_x, "size_y": s.size_y,
           "pos_x": s.pos_x, "pos_y": s.pos_y, "display": s.display})
}

fn lib_override_of(o: &LibOverride) -> Value {
    json!({"disabled": o.disabled, "hidden": o.hidden})
}

fn cursor_of(c: &CursorSettings) -> Value {
    json!({"always_show_cursor": c.always_show_cursor,
           "cross_hair_mode": c.cross_hair_mode.value()})
}

fn lib_tree_of(t: &LibTree) -> Value {
    let widths: Vec<Value> = t
        .column_widths
        .iter()
        .map(|(name, width)| json!([units_of(name), width]))
        .collect();
    json!({"columns": texts(&t.columns), "column_widths": widths,
           "open_libs": texts(&t.open_libs)})
}

fn git_repository_of(r: &GitRepository) -> Value {
    json!({"name": units_of(&r.name), "path": units_of(&r.path),
           "authType": units_of(&r.auth_type), "username": units_of(&r.username),
           "ssh_path": units_of(&r.ssh_path), "active": r.active, "checkValid": r.check_valid})
}

fn run_constants(input: &Value) -> Result<Value> {
    keys(input, &["op"])?;
    Ok(json!({
        "settings_loc": named(SettingsLoc::NAMED, SettingsLoc::value),
        "arc_edit_mode": named(ArcEditMode::NAMED, ArcEditMode::value),
        "selection_zoom": named(SelectionZoom::NAMED, SelectionZoom::value),
        "icon_theme": named(IconTheme::NAMED, IconTheme::value),
        "app_theme": named(AppTheme::NAMED, AppTheme::value),
        "backup_format": named(BackupFormat::NAMED, BackupFormat::value),
        "backup_location": named(BackupLocation::NAMED, BackupLocation::value),
        "touchpad_mode": named(TouchpadMode::NAMED, TouchpadMode::value),
        "trace_settings": json!(TRACE_SETTINGS),
        "pcm_default_repository_url": PCM_DEFAULT_REPOSITORY_URL,
        "unlimited_size": AutoBackup::UNLIMITED_SIZE,
        "window_state": window_state_of(&WindowState::default()),
        "lib_override": lib_override_of(&LibOverride::default()),
    }))
}

fn run_value_init(input: &Value) -> Result<Value> {
    keys(input, &["op", "type"])?;
    let kind = get(input, "type").as_str().ok_or("expected string: type")?;
    Ok(match kind {
        "CROSS_PROBING_SETTINGS" => {
            let v = CrossProbingSettings::value_init();
            json!({"on_selection": v.on_selection, "center_on_items": v.center_on_items,
                   "zoom_to_fit": v.zoom_to_fit, "auto_highlight": v.auto_highlight,
                   "flash_selection": v.flash_selection})
        }
        "CURSOR_SETTINGS" => cursor_of(&CursorSettings::value_init()),
        "WINDOW_STATE" => window_state_of(&WindowState::default()),
        "WINDOW_SETTINGS" => {
            let v = WindowSettings::<Json>::value_init()?;
            let zoom: Vec<Value> = v.zoom_factors.iter().map(|f| bits_of(*f)).collect();
            json!({"state": window_state_of(&v.state), "mru_path": units_of(&v.mru_path),
                   "perspective": units_of(&v.perspective), "aui_state": json_value(&v.aui_state),
                   "zoom_factors": zoom, "cursor": cursor_of(&v.cursor)})
        }
        "FIELDS_TABLE_SETTINGS" => {
            let v = FieldsTableSettings::value_init();
            let widths: Vec<Value> = v
                .field_widths
                .iter()
                .map(|(name, width)| json!([bytes_of(name), width]))
                .collect();
            json!({"field_widths": widths, "selection_mode": v.selection_mode,
                   "sash_pos": v.sash_pos, "sidebar_collapsed": v.sidebar_collapsed,
                   "variant_sash_pos": v.variant_sash_pos})
        }
        "FIND_REPLACE" => {
            let v = FindReplace::value_init();
            json!({"find_string": units_of(&v.find_string),
                   "find_history": texts(&v.find_history),
                   "replace_string": units_of(&v.replace_string),
                   "replace_history": texts(&v.replace_history),
                   "search_and_replace": v.search_and_replace, "match_case": v.match_case,
                   "match_mode": v.match_mode})
        }
        "SEARCH_PANE" => {
            let v = SearchPane::value_init();
            json!({"selection_zoom": v.selection_zoom.value(),
                   "search_hidden_fields": v.search_hidden_fields,
                   "search_metadata": v.search_metadata})
        }
        "APP_GRAPHICS" => {
            let v = AppGraphics::value_init();
            json!({"highlight_factor": bits_of(f64::from(v.highlight_factor)),
                   "select_factor": bits_of(f64::from(v.select_factor))})
        }
        "COLOR_PICKER" => json!({"default_tab": ColorPicker::value_init().default_tab}),
        "LIB_TREE" => lib_tree_of(&LibTree::value_init()),
        "PANEL_DESIGN_BLOCK_CHOOSER" => {
            let v = PanelDesignBlockChooser::value_init();
            json!({"sash_pos_h": v.sash_pos_h, "sash_pos_v": v.sash_pos_v, "width": v.width,
                   "height": v.height, "sort_mode": v.sort_mode,
                   "repeated_placement": v.repeated_placement,
                   "place_as_sheet": v.place_as_sheet, "place_as_group": v.place_as_group,
                   "keep_annotations": v.keep_annotations, "tree": lib_tree_of(&v.tree)})
        }
        "PRINTING" => {
            let v = Printing::value_init();
            json!({"background": v.background, "monochrome": v.monochrome,
                   "scale": bits_of(v.scale), "use_theme": v.use_theme,
                   "color_theme": units_of(&v.color_theme), "title_block": v.title_block,
                   "layers": v.layers, "mirror": v.mirror, "drill_marks": v.drill_marks,
                   "pagination": v.pagination,
                   "edge_cuts_on_all_pages": v.edge_cuts_on_all_pages,
                   "as_item_checkboxes": v.as_item_checkboxes})
        }
        "APP_SYSTEM" => {
            let v = AppSystem::value_init();
            json!({"first_run_shown": v.first_run_shown, "max_undo_items": v.max_undo_items,
                   "file_history": texts(&v.file_history), "units": v.units,
                   "last_metric_units": v.last_metric_units,
                   "last_imperial_units": v.last_imperial_units,
                   "show_import_issues": v.show_import_issues})
        }
        "PLUGINS" => {
            let v = Plugins::value_init();
            let actions: Vec<Value> = v
                .actions
                .iter()
                .map(|(name, shown)| json!([units_of(name), shown]))
                .collect();
            json!({"actions": actions})
        }
        "APPEARANCE" => {
            let v = Appearance::value_init();
            json!({"show_scrollbars": v.show_scrollbars,
                   "canvas_scale": bits_of(v.canvas_scale),
                   "icon_theme": v.icon_theme.value(), "app_theme": v.app_theme.value(),
                   "use_icons_in_menus": v.use_icons_in_menus,
                   "apply_icon_scale_to_fonts": v.apply_icon_scale_to_fonts,
                   "hicontrast_dimming_factor": bits_of(v.hicontrast_dimming_factor),
                   "text_editor_zoom": v.text_editor_zoom,
                   "toolbar_icon_size": v.toolbar_icon_size,
                   "grid_striping": v.grid_striping,
                   "use_custom_cursors": v.use_custom_cursors,
                   "zoom_correction_factor": bits_of(v.zoom_correction_factor)})
        }
        "AUTO_BACKUP" => {
            let v = AutoBackup::value_init();
            json!({"enabled": v.enabled, "format": v.format.value(),
                   "location": v.location.value(), "backup_on_autosave": v.backup_on_autosave,
                   "limit_total_files": v.limit_total_files,
                   "limit_daily_files": v.limit_daily_files, "min_interval": v.min_interval,
                   "limit_total_size": v.limit_total_size})
        }
        "ENVIRONMENT" => {
            let v = Environment::value_init();
            let mut vars = Vec::new();
            for (name, item) in &v.vars {
                vars.push(json!([units_of(name), env_state(item)?]));
            }
            json!({"vars": vars})
        }
        "INPUT" => {
            let v = Input::value_init();
            json!({"focus_follow_sch_pcb": v.focus_follow_sch_pcb, "auto_pan": v.auto_pan,
                   "auto_pan_acceleration": v.auto_pan_acceleration,
                   "center_on_zoom": v.center_on_zoom,
                   "immediate_actions": v.immediate_actions,
                   "warp_mouse_on_move": v.warp_mouse_on_move,
                   "horizontal_pan": v.horizontal_pan, "hotkey_feedback": v.hotkey_feedback,
                   "zoom_acceleration": v.zoom_acceleration, "zoom_speed": v.zoom_speed,
                   "zoom_speed_auto": v.zoom_speed_auto,
                   "touchpad_mode": v.touchpad_mode.value(),
                   "scroll_modifier_zoom": v.scroll_modifier_zoom,
                   "scroll_modifier_pan_h": v.scroll_modifier_pan_h,
                   "scroll_modifier_pan_v": v.scroll_modifier_pan_v,
                   "motion_pan_modifier": v.motion_pan_modifier,
                   "drag_left": v.drag_left.0, "drag_middle": v.drag_middle.0,
                   "drag_right": v.drag_right.0,
                   "reverse_scroll_zoom": v.reverse_scroll_zoom,
                   "reverse_scroll_pan_h": v.reverse_scroll_pan_h})
        }
        "SPACEMOUSE" => {
            let v = SpaceMouse::value_init();
            json!({"rotate_speed": v.rotate_speed, "pan_speed": v.pan_speed,
                   "reverse_rotate": v.reverse_rotate, "reverse_pan_x": v.reverse_pan_x,
                   "reverse_pan_y": v.reverse_pan_y, "reverse_zoom": v.reverse_zoom})
        }
        "COMMON_GRAPHICS" => {
            let v = CommonGraphics::value_init();
            json!({"canvas_type": v.canvas_type, "aa_mode": v.aa_mode})
        }
        "SESSION" => {
            let v = Session::value_init();
            json!({"remember_open_files": v.remember_open_files,
                   "pinned_symbol_libs": texts(&v.pinned_symbol_libs),
                   "pinned_fp_libs": texts(&v.pinned_fp_libs),
                   "pinned_design_block_libs": texts(&v.pinned_design_block_libs)})
        }
        "COMMON_SYSTEM" => {
            let v = CommonSystem::value_init();
            json!({"local_history_debounce": v.local_history_debounce,
                   "text_editor": units_of(&v.text_editor),
                   "file_explorer": units_of(&v.file_explorer),
                   "file_history_size": v.file_history_size,
                   "language": units_of(&v.language),
                   "pdf_viewer_name": units_of(&v.pdf_viewer_name),
                   "use_system_pdf_viewer": v.use_system_pdf_viewer,
                   "working_dir": units_of(&v.working_dir),
                   "clear_3d_cache_interval": v.clear_3d_cache_interval})
        }
        "DO_NOT_SHOW_AGAIN" => {
            let v = DoNotShowAgain::value_init();
            json!({"zone_fill_warning": v.zone_fill_warning,
                   "env_var_overwrite_warning": v.env_var_overwrite_warning,
                   "scaled_3d_models_warning": v.scaled_3d_models_warning,
                   "data_collection_prompt": v.data_collection_prompt,
                   "update_check_prompt": v.update_check_prompt,
                   "migrate_wrl_prompt": v.migrate_wrl_prompt})
        }
        "EMBED_FILE_DEFAULTS" => {
            let v = EmbedFileDefaults::value_init();
            json!({"datasheet": v.datasheet, "drawing_sheet": v.drawing_sheet,
                   "model_3d": v.model_3d, "sim_model": v.sim_model})
        }
        "RELATIVE_PATH_DEFAULTS" => {
            let v = RelativePathDefaults::value_init();
            json!({"drawing_sheet": v.drawing_sheet, "jobset_destination": v.jobset_destination})
        }
        "PACKAGE_MANAGER" => json!({"sash_pos": PackageManager::value_init().sash_pos}),
        "GIT_REPOSITORY" => git_repository_of(&GitRepository::value_init()),
        "GIT" => {
            let v = Git::value_init();
            let repositories: Vec<Value> = v.repositories.iter().map(git_repository_of).collect();
            json!({"repositories": repositories, "enableGit": v.enable_git,
                   "updatInterval": v.updat_interval, "useDefaultAuthor": v.use_default_author,
                   "authorName": units_of(&v.author_name),
                   "authorEmail": units_of(&v.author_email),
                   "showContributorAvatars": v.show_contributor_avatars})
        }
        "API" => {
            let v = Api::value_init();
            json!({"python_interpreter": units_of(&v.python_interpreter),
                   "enable_server": v.enable_server})
        }
        "LIB_OVERRIDE" => lib_override_of(&LibOverride::default()),
        _ => return Err("unknown type".into()),
    })
}

fn run(input: &Value) -> Result<Value> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected string: op")?;
    match op {
        "env_var_item" => run_env(input),
        "json_settings" => run_json_settings(input),
        "json_settings_construct" => run_json_settings_construct(input),
        "internals" => run_internals(input),
        "color_map_param" => run_color_map_param(input),
        "app_settings" => run_app_settings(input),
        "color_settings" => run_color_settings(input),
        "common_settings" => run_common_settings(input),
        "nested_settings" => run_nested_settings(input),
        "constants" => run_constants(input),
        "value_init" => run_value_init(input),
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
    let shaped = request.as_object().is_some_and(|o| {
        o.len() == 3 && o.contains_key("unit") && o.contains_key("case") && o.contains_key("input")
    });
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
