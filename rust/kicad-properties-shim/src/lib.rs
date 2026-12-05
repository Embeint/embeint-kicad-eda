// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.properties.application.ui.p002` (the header bodies of
//! `include/properties/property_mgr.h`, `property_validators.h` and
//! `std_optional_variants.h`). It mirrors `port/oracle/shims/properties_p002.cpp` request for
//! request, with the same validation order and messages. Every request is read completely
//! before anything runs.
//!
//! - `type_name`: the type-info name and `hash_code()` (`TYPE_HASH`) of one of [`TYPES`];
//! - `hash_bytes`: `std::_Hash_bytes( bytes, size, seed )`;
//! - `instance`: `PROPERTY_MANAGER::Instance()` called `calls` times: whether every call returned
//!   the same manager, and what the calls changed in it, relative to the state the request
//!   started from (the registry baseline);
//! - `bootstrap_instance`: `Instance()` called `calls` times on a manager never constructed
//!   before, and the state its private constructor left (the properties bootstrap executable,
//!   `port/oracle/properties_baseline/`);
//! - `subscription`: a program of `PROPERTY_LISTENER_SUBSCRIPTION` constructions (default,
//!   value, move), move assignments and `reset()` calls, then every subscription's members;
//! - `type_cast`: `TypeCast` (const, or the non-const forwarder) on `Instance()`, and whether its
//!   base is a registered class;
//! - `validator`: one of the three `PROPERTY_VALIDATORS` (`RangeIntValidator` for the
//!   instantiated [`RANGES`]) on a `wxAny`, with the assertions it makes;
//! - `error`: constructs one validation error and optionally formats it;
//! - `optional_variant`: constructs one `STD_OPTIONAL_*_VARIANT_DATA` and runs its getters;
//! - `variant_factory`: `VariantDataFactory` on a `wxAny`.
//!
//! The manager and optional-variant source bodies are implemented. UNITS_PROVIDER's
//! constructor retains its actual owner deferral; the oracle calls the genuine pinned code. A request whose evaluation is undefined (a call
//! through a null `UNITS_PROVIDER*`, `wxAny::As<T>` of a value of another type) is refused with
//! `invalid_input` "undefined property operation". Doubles are their IEEE bits as 16
//! lower-case hex digits, floats as 8, 64-bit identities and hashes as 16.
//!
//! The registry baseline: the shared oracle keeps KiCad's static initialisers, which register
//! every linked EDA_ITEM-derived class with the singleton, so it observes the registry relative
//! to that initialised state and isolates each registry request. Rust gives each request its own
//! [`PropertyManagerSlot`]; the slot's first `Instance()` call constructs the request's baseline
//! (no class registers at static initialisation in this port yet), and `instance` and
//! `type_cast` report only the request's own effects and the classes the request names, so they
//! agree with the oracle whatever the oracle's baseline holds. `bootstrap_instance` reports the
//! absolute constructed state, compared against the bootstrap executable only.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_properties::property_mgr::{
    CommitId, ObjectRef, PropertyListenerHandle, PropertyListenerSubscription, PropertyManager,
    PropertyManagerSlot,
};
use kicad_properties::property_validators::{
    positive_int_validator_with, positive_ratio_validator_with, range_int_validator_with,
    EdaDataType, UnitsProvider, ValidationError, ValidationErrorMsg, ValidationErrorTooLarge,
    ValidationErrorTooSmall, ValidatorResult, WxAssert,
};
use kicad_properties::std_optional_variants::{
    StdOptionalDoubleVariantData, StdOptionalIntVariantData,
};
use kicad_properties::type_id::{hash_bytes, hash_code, type_info_name};
use kicad_properties::wx_any::WxAny;
use kicad_properties::{EdaItemId, PropertiesError, WxString, UNIT};
use serde_json::{json, Map, Value};
mod source;

/// Most steps in one program (shared with the C++ adapter).
pub const LIMIT: usize = 64;
/// Most units of one string and bytes of one hash input.
pub const MAX_UNITS: usize = 256;
const UNDEFINED: &str = "undefined property operation";
/// Distinct `EDA_ITEM*` and `void*` handles a request may name.
const HANDLES: u64 = 4;

/// The `type_name` keys and the type-info names the reference stores for them.
pub const TYPES: [(&str, &str); 31] = [
    ("PROPERTY_MANAGER", "16PROPERTY_MANAGER"),
    (
        "PROPERTY_MANAGER::CLASS_INFO",
        "N16PROPERTY_MANAGER10CLASS_INFOE",
    ),
    (
        "PROPERTY_LISTENER_SUBSCRIPTION",
        "30PROPERTY_LISTENER_SUBSCRIPTION",
    ),
    ("PROPERTY_COMMIT_HANDLER", "23PROPERTY_COMMIT_HANDLER"),
    ("PROPERTY_VALIDATORS", "19PROPERTY_VALIDATORS"),
    ("VALIDATION_ERROR", "16VALIDATION_ERROR"),
    ("VALIDATION_ERROR_MSG", "20VALIDATION_ERROR_MSG"),
    (
        "VALIDATION_ERROR_TOO_LARGE<int>",
        "26VALIDATION_ERROR_TOO_LARGEIiE",
    ),
    (
        "VALIDATION_ERROR_TOO_LARGE<double>",
        "26VALIDATION_ERROR_TOO_LARGEIdE",
    ),
    (
        "VALIDATION_ERROR_TOO_SMALL<int>",
        "26VALIDATION_ERROR_TOO_SMALLIiE",
    ),
    (
        "VALIDATION_ERROR_TOO_SMALL<double>",
        "26VALIDATION_ERROR_TOO_SMALLIdE",
    ),
    (
        "STD_OPTIONAL_INT_VARIANT_DATA",
        "29STD_OPTIONAL_INT_VARIANT_DATA",
    ),
    (
        "STD_OPTIONAL_DOUBLE_VARIANT_DATA",
        "32STD_OPTIONAL_DOUBLE_VARIANT_DATA",
    ),
    ("EDA_DATA_TYPE", "13EDA_DATA_TYPE"),
    ("PROPERTY_BASE*", "P13PROPERTY_BASE"),
    ("TYPE_CAST_BASE*", "P14TYPE_CAST_BASE"),
    ("INSPECTABLE*", "P11INSPECTABLE"),
    ("COMMIT*", "P6COMMIT"),
    ("EDA_ITEM*", "P8EDA_ITEM"),
    ("UNITS_PROVIDER*", "P14UNITS_PROVIDER"),
    ("ORIGIN_TRANSFORMS*", "P17ORIGIN_TRANSFORMS"),
    ("int", "i"),
    ("double", "d"),
    ("bool", "b"),
    ("size_t", "m"),
    ("std::optional<int>", "St8optionalIiE"),
    ("std::optional<double>", "St8optionalIdE"),
    ("wxString", "8wxString"),
    ("wxAny", "5wxAny"),
    ("wxVariantData", "13wxVariantData"),
    ("anonymous", "*N12_GLOBAL__N_110LOCAL_TYPEE"),
];

/// The `RangeIntValidator<Min, Max>` instantiations the adapters compile: KiCad's own
/// (`zone.cpp`: `<0, maxClearance>` and `<minMinWidth, INT_MAX>`, `pad.cpp`:
/// `<minZoneWidth, INT_MAX>`, with `pcbIUScale.mmToIU` of 100 mm and 0.025 mm) and boundary
/// pairs, `Min > Max` included.
pub const RANGES: [(i32, i32); 10] = [
    (0, 100_000_000),
    (25_000, i32::MAX),
    (i32::MIN, i32::MAX),
    (0, 0),
    (-5, 5),
    (10, -10),
    (i32::MIN, i32::MIN),
    (i32::MAX, i32::MAX),
    (1, 1),
    (-1, 1),
];

/// The `IU scale` names of a `UNITS_PROVIDER` request.
pub const SCALES: [&str; 5] = ["pcb", "sch", "drawing_sheet", "gerb", "unity"];

/// `EDA_UNITS` enumerators.
pub const USER_UNITS: [&str; 13] = [
    "INCH",
    "MM",
    "UNSCALED",
    "DEGREES",
    "PERCENT",
    "MILS",
    "UM",
    "CM",
    "FS",
    "PS",
    "PS_PER_INCH",
    "PS_PER_CM",
    "PS_PER_MM",
];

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
impl From<PropertiesError> for Error {
    fn from(e: PropertiesError) -> Self {
        match e {
            PropertiesError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            PropertiesError::Exception { kind, message } => {
                Self::Invalid(format!("{kind}: {message}"))
            }
            PropertiesError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
            // The request bounds keep every allocation small; report one verbatim so that it
            // can never pass for a reference result.
            PropertiesError::Alloc { upstream } => {
                Self::Invalid(format!("{upstream} could not allocate"))
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Reading.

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
fn text<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a str, String> {
    get(v, name)?
        .as_str()
        .ok_or_else(|| "expected string".to_string())
}
fn signed(v: &Value, min: i64, max: i64) -> Result<i64, String> {
    v.as_i64()
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| "integer out of range".into())
}
fn unsigned(v: &Value, max: u64) -> Result<u64, String> {
    v.as_u64()
        .filter(|n| *n <= max)
        .ok_or_else(|| "integer out of range".into())
}
fn int32(v: &Value) -> Result<i32, String> {
    signed(v, i32::MIN.into(), i32::MAX.into())
        .and_then(|n| i32::try_from(n).map_err(|e| e.to_string()))
}
fn boolean(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
fn array(v: &Value) -> Result<&Vec<Value>, String> {
    v.as_array().ok_or_else(|| "expected array".into())
}
fn hex(v: &Value, digits: usize) -> Result<u64, String> {
    let s = v.as_str().ok_or("invalid hex")?;
    if s.len() != digits || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16).map_err(|_| "invalid hex".into())
}
fn hex64(v: &Value) -> Result<u64, String> {
    hex(v, 16)
}
fn index(v: &Value, count: usize) -> Result<usize, String> {
    v.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n < count)
        .ok_or_else(|| "index out of range".into())
}
/// A null pointer or one of [`HANDLES`] distinct non-null handles.
fn handle(v: &Value) -> Result<Option<u64>, String> {
    if v.is_null() {
        return Ok(None);
    }
    v.as_u64()
        .filter(|n| *n < HANDLES)
        .map(Some)
        .ok_or_else(|| "index out of range".into())
}
fn units(v: &Value) -> Result<WxString, String> {
    let units = array(v)?;
    if units.len() > MAX_UNITS {
        return Err("too many units".into());
    }
    let units = units.iter().map(int32).collect::<Result<Vec<_>, _>>()?;
    WxString::from_units(&units).map_err(|e| format!("{e:?}"))
}
fn steps(v: &Value) -> Result<&Vec<Value>, String> {
    let steps = array(v)?;
    if steps.len() > LIMIT {
        return Err("too many steps".into());
    }
    Ok(steps)
}

/// A `wxAny` request.
fn any(v: &Value) -> Result<WxAny, String> {
    let v = object(v)?;
    let ty = text(v, "type")?;
    let scalar = |v: &Map<String, Value>| -> Result<Value, String> {
        keys(v, &["type", "value"])?;
        Ok(get(v, "value")?.clone())
    };
    Ok(match ty {
        "null" => {
            keys(v, &["type"])?;
            WxAny::Null
        }
        "signed_char" => WxAny::Int(signed(&scalar(v)?, i8::MIN.into(), i8::MAX.into())?),
        "short" => WxAny::Int(signed(&scalar(v)?, i16::MIN.into(), i16::MAX.into())?),
        "int" => WxAny::Int(signed(&scalar(v)?, i32::MIN.into(), i32::MAX.into())?),
        "long" | "long_long" => WxAny::Int(signed(&scalar(v)?, i64::MIN, i64::MAX)?),
        "unsigned_char" => WxAny::Uint(unsigned(&scalar(v)?, u8::MAX.into())?),
        "unsigned_short" => WxAny::Uint(unsigned(&scalar(v)?, u16::MAX.into())?),
        "unsigned_int" => WxAny::Uint(unsigned(&scalar(v)?, u32::MAX.into())?),
        "unsigned_long" | "unsigned_long_long" => WxAny::Uint(unsigned(&scalar(v)?, u64::MAX)?),
        "bool" => WxAny::Bool(boolean(&scalar(v)?)?),
        "double" => {
            keys(v, &["type", "bits"])?;
            WxAny::Double(f64::from_bits(hex64(get(v, "bits")?)?))
        }
        "float" => {
            keys(v, &["type", "bits"])?;
            let bits = u32::try_from(hex(get(v, "bits")?, 8)?).map_err(|e| e.to_string())?;
            WxAny::from_f32(f32::from_bits(bits))
        }
        "string" => {
            keys(v, &["type", "units"])?;
            WxAny::String(units(get(v, "units")?)?)
        }
        "optional_int" => {
            let value = scalar(v)?;
            WxAny::OptionalInt(if value.is_null() {
                None
            } else {
                Some(int32(&value)?)
            })
        }
        "optional_double" => {
            keys(v, &["type", "bits"])?;
            let bits = get(v, "bits")?;
            WxAny::OptionalDouble(if bits.is_null() {
                None
            } else {
                Some(f64::from_bits(hex64(bits)?))
            })
        }
        _ => return Err("unknown type".into()),
    })
}

// ---------------------------------------------------------------------------------------------
// Writing.

fn hex16(v: u64) -> Value {
    json!(format!("{v:016x}"))
}
fn bits(v: f64) -> Value {
    hex16(v.to_bits())
}
fn units_json(s: &WxString) -> Value {
    json!(s.units())
}
fn describe_any(any: &WxAny) -> Value {
    match any {
        WxAny::Null => json!({"type": "null"}),
        WxAny::Int(v) => json!({"type": "signed", "value": v}),
        WxAny::Uint(v) => json!({"type": "unsigned", "value": v}),
        WxAny::Double(v) => json!({"type": "double", "bits": bits(*v)}),
        WxAny::Bool(v) => json!({"type": "bool", "value": v}),
        WxAny::String(v) => json!({"type": "string", "units": units_json(v)}),
        WxAny::OptionalInt(v) => json!({"type": "optional_int", "value": v}),
        WxAny::OptionalDouble(v) => json!({"type": "optional_double", "bits": v.map(bits)}),
        // Value types of unit include.properties.application.ui.p001; no request here makes
        // one.
        WxAny::EdaAngle(_) | WxAny::Color4D(_) | WxAny::Enum(_) => json!({"type": "other"}),
    }
}
fn describe_error(error: &dyn ValidationError) -> Result<Value, Error> {
    let any = error.as_any();
    if let Some(e) = any.downcast_ref::<ValidationErrorTooLarge<i32>>() {
        return Ok(
            json!({"kind": "too_large", "type": "int", "actual": e.actual, "limit": e.maximum, "data_type": e.data_type.name()}),
        );
    }
    if let Some(e) = any.downcast_ref::<ValidationErrorTooLarge<f64>>() {
        return Ok(
            json!({"kind": "too_large", "type": "double", "actual": bits(e.actual), "limit": bits(e.maximum), "data_type": e.data_type.name()}),
        );
    }
    if let Some(e) = any.downcast_ref::<ValidationErrorTooSmall<i32>>() {
        return Ok(
            json!({"kind": "too_small", "type": "int", "actual": e.actual, "limit": e.minimum, "data_type": e.data_type.name()}),
        );
    }
    if let Some(e) = any.downcast_ref::<ValidationErrorTooSmall<f64>>() {
        return Ok(
            json!({"kind": "too_small", "type": "double", "actual": bits(e.actual), "limit": bits(e.minimum), "data_type": e.data_type.name()}),
        );
    }
    if let Some(e) = any.downcast_ref::<ValidationErrorMsg>() {
        return Ok(json!({"kind": "msg", "message": units_json(&e.message)}));
    }
    Err(Error::Invalid("unexpected validation error class".into()))
}
fn assertion(at: &WxAssert) -> Value {
    json!({"line": at.line, "function": at.function, "condition": at.condition, "message": at.message})
}

// ---------------------------------------------------------------------------------------------
// Operations.

fn type_name(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "type"])?;
    let key = text(v, "type")?;
    let (_, raw) = TYPES
        .iter()
        .find(|(name, _)| *name == key)
        .ok_or("unknown type")?;
    Ok(json!({"name": type_info_name(raw), "hash": hex16(hash_code(raw))}))
}

fn hash(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "bytes", "seed"])?;
    let bytes = array(get(v, "bytes")?)?;
    if bytes.len() > MAX_UNITS {
        return Err("too many bytes".into());
    }
    let bytes = bytes
        .iter()
        .map(|b| signed(b, 0, 255).and_then(|n| u8::try_from(n).map_err(|e| e.to_string())))
        .collect::<Result<Vec<_>, _>>()?;
    let seed = hex64(get(v, "seed")?)?;
    Ok(json!({"hash": hex16(hash_bytes(&bytes, seed))}))
}

/// The manager's private members an `Instance()` call could change.
struct Snapshot {
    class_names: usize,
    classes: usize,
    listeners: usize,
    next_listener_handle: PropertyListenerHandle,
    dirty: bool,
    managed_commit: Option<CommitId>,
}

fn snapshot(manager: &PropertyManager) -> Snapshot {
    Snapshot {
        class_names: manager.class_name_count(),
        classes: manager.class_count(),
        listeners: manager.listener_type_count(),
        next_listener_handle: manager.next_listener_handle(),
        dirty: manager.is_dirty(),
        managed_commit: manager.managed_commit(),
    }
}

/// A count's change, as the oracle's `int64_t` difference.
fn change(before: usize, after: usize) -> Result<i64, Error> {
    let before = i64::try_from(before).map_err(|e| e.to_string())?;
    let after = i64::try_from(after).map_err(|e| e.to_string())?;
    Ok(after - before)
}

fn instance(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "calls"])?;
    let calls = signed(get(v, "calls")?, 1, 8)?;
    // The request's own registry: its first `Instance()` call constructs the baseline.
    let mut slot = PropertyManagerSlot::new();
    let first: *const _ = slot.instance();
    let before = snapshot(slot.instance());
    let mut same = true;
    for _ in 1..calls {
        same &= core::ptr::eq(first, slot.instance());
    }
    let after = snapshot(slot.instance());
    Ok(json!({
        "same": same,
        "delta": {
            "class_names": change(before.class_names, after.class_names)?,
            "classes": change(before.classes, after.classes)?,
            "listeners": change(before.listeners, after.listeners)?,
            "next_listener_handle":
                hex16(after.next_listener_handle.wrapping_sub(before.next_listener_handle)),
            "dirty_changed": after.dirty != before.dirty,
            "managed_commit_changed": after.managed_commit != before.managed_commit,
        },
    }))
}

fn bootstrap_instance(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "calls"])?;
    let calls = signed(get(v, "calls")?, 1, 8)?;
    // A manager never constructed before: the private constructor's state.
    let mut slot = PropertyManagerSlot::new();
    let first: *const _ = slot.instance();
    let mut same = true;
    for _ in 1..calls {
        same &= core::ptr::eq(first, slot.instance());
    }
    let manager = slot.instance();
    Ok(json!({
        "same": same,
        "dirty": manager.is_dirty(),
        "managed_commit_null": manager.managed_commit().is_none(),
        "next_listener_handle": hex16(manager.next_listener_handle()),
        "class_names": manager.class_name_count(),
        "classes": manager.class_count(),
        "listeners": manager.listener_type_count(),
    }))
}

enum SubStep {
    Default,
    Value(u64, u64),
    Move(usize),
    MoveAssign(usize, usize),
    Reset(usize),
}

fn subscription(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "steps"])?;
    let mut program = Vec::new();
    let mut count = 0usize;
    for step in steps(get(v, "steps")?)? {
        let step = object(step).map_err(|_| "invalid step")?;
        let parsed = if let Some(make) = step.get("make") {
            match make.as_str() {
                Some("default") => {
                    keys(step, &["make"])?;
                    SubStep::Default
                }
                Some("value") => {
                    keys(step, &["make", "type", "handle"])?;
                    SubStep::Value(hex64(get(step, "type")?)?, hex64(get(step, "handle")?)?)
                }
                Some("move") => {
                    keys(step, &["make", "from"])?;
                    SubStep::Move(index(get(step, "from")?, count)?)
                }
                _ => return Err("invalid step".into()),
            }
        } else if let Some(pair) = step.get("move_assign") {
            keys(step, &["move_assign"])?;
            let pair = array(pair)?;
            let [to, from] = pair.as_slice() else {
                return Err("invalid step".into());
            };
            SubStep::MoveAssign(index(to, count)?, index(from, count)?)
        } else if let Some(at) = step.get("reset") {
            keys(step, &["reset"])?;
            SubStep::Reset(index(at, count)?)
        } else {
            return Err("invalid step".into());
        };
        if matches!(
            parsed,
            SubStep::Default | SubStep::Value(..) | SubStep::Move(_)
        ) {
            count += 1;
        }
        program.push(parsed);
    }
    let mut slot = PropertyManagerSlot::new();
    let mut subs: Vec<PropertyListenerSubscription> = Vec::new();
    for step in program {
        match step {
            SubStep::Default => subs.push(PropertyListenerSubscription::new()),
            SubStep::Value(t, h) => subs.push(PropertyListenerSubscription::with_handle(t, h)),
            SubStep::Move(from) => {
                let source = subs.get_mut(from).ok_or("index out of range")?;
                let moved = PropertyListenerSubscription::move_from(source);
                subs.push(moved);
            }
            SubStep::MoveAssign(to, from) => {
                let manager = slot.instance();
                if to == from {
                    subs.get_mut(to)
                        .ok_or("index out of range")?
                        .move_assign_self(manager)?;
                } else {
                    let (low, high) = (to.min(from), to.max(from));
                    let (head, tail) = subs.split_at_mut(high);
                    let a = head.get_mut(low).ok_or("index out of range")?;
                    let b = tail.first_mut().ok_or("index out of range")?;
                    if to < from {
                        a.move_assign(b, manager)?;
                    } else {
                        b.move_assign(a, manager)?;
                    }
                }
            }
            SubStep::Reset(at) => subs
                .get_mut(at)
                .ok_or("index out of range")?
                .reset(slot.instance())?,
        }
    }
    let out: Vec<Value> = subs
        .iter()
        .map(|s| json!({"type": hex16(s.type_id()), "handle": hex16(s.handle())}))
        .collect();
    // The snapshot precedes destruction. The oracle's subscriptions are destroyed on return, but
    // no program registers a listener, so their destructors' unregistration has no effect to
    // compare; Rust's drop has none (see AUDIT.md).
    Ok(json!({ "subscriptions": out }))
}

fn type_cast(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "const", "source", "base", "target"])?;
    let is_const = boolean(get(v, "const")?)?;
    let source = handle(get(v, "source")?)?;
    let base = hex64(get(v, "base")?)?;
    let target = hex64(get(v, "target")?)?;
    let mut slot = PropertyManagerSlot::new();
    let manager = slot.instance();
    // The lookup `TypeCast` makes first, which the result depends on.
    let base_registered = manager.has_class(base);
    let source = source.map(ObjectRef);
    let result = if is_const {
        manager.type_cast(source, base, target)?
    } else {
        manager.type_cast_mut(source, base, target)?
    };
    Ok(json!({"base_registered": base_registered, "result": result.map(|r| r.0)}))
}

/// Calls `RangeIntValidator<Min, Max>` for an instantiated pair.
macro_rules! range_dispatch {
    ($range:expr, $value:expr, $item:expr, $on_assert:expr, [$(($min:expr, $max:expr)),*]) => {{
        match $range {
            $( r if r == ($min, $max) => range_int_validator_with::<{ $min }, { $max }>($value, $item, $on_assert), )*
            _ => return Err("range not instantiated".into()),
        }
    }};
}

fn validator(v: &Map<String, Value>) -> Result<Value, Error> {
    let which = text(v, "validator")?;
    let range = match which {
        "range_int" => {
            keys(v, &["op", "validator", "range", "value", "item"])?;
            let range = array(get(v, "range")?)?;
            let [min, max] = range.as_slice() else {
                return Err("range not instantiated".into());
            };
            let pair = (int32(min)?, int32(max)?);
            if !RANGES.contains(&pair) {
                return Err("range not instantiated".into());
            }
            Some(pair)
        }
        "positive_int" | "positive_ratio" => {
            keys(v, &["op", "validator", "value", "item"])?;
            None
        }
        _ => return Err("unknown validator".into()),
    };
    let value = any(get(v, "value")?)?;
    let item = handle(get(v, "item")?)?.map(EdaItemId);
    let mut calls = Vec::new();
    let mut on_assert = |at: &WxAssert| {
        calls.push(assertion(at));
        Ok(())
    };
    let result: ValidatorResult = match (which, range) {
        ("range_int", Some(r)) => range_dispatch!(
            r,
            &value,
            item,
            &mut on_assert,
            [
                (0, 100_000_000),
                (25_000, i32::MAX),
                (i32::MIN, i32::MAX),
                (0, 0),
                (-5, 5),
                (10, -10),
                (i32::MIN, i32::MIN),
                (i32::MAX, i32::MAX),
                (1, 1),
                (-1, 1)
            ]
        )?,
        ("positive_int", _) => positive_int_validator_with(&value, item, &mut on_assert)?,
        _ => positive_ratio_validator_with(&value, item, &mut on_assert)?,
    };
    let result = match result.as_deref() {
        Some(error) => describe_error(error)?,
        None => Value::Null,
    };
    Ok(json!({"assertions": calls, "result": result}))
}

fn data_type(v: &Value) -> Result<EdaDataType, String> {
    let name = v.as_str().ok_or("unknown data type")?;
    EdaDataType::ALL
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, t)| *t)
        .ok_or_else(|| "unknown data type".into())
}

/// How to call `Format`: not at all, with a null `UNITS_PROVIDER*`, or with a provider.
enum Format {
    None,
    Null,
    Provider,
}

fn format_request(v: &Value) -> Result<Format, String> {
    if v.is_null() {
        return Ok(Format::None);
    }
    let v = object(v)?;
    keys(v, &["units"])?;
    let units = get(v, "units")?;
    if units.is_null() {
        return Ok(Format::Null);
    }
    let units = object(units)?;
    keys(units, &["scale", "user_units"])?;
    if !SCALES.contains(&text(units, "scale")?) {
        return Err("unknown scale".into());
    }
    if !USER_UNITS.contains(&text(units, "user_units")?) {
        return Err("unknown units".into());
    }
    Ok(Format::Provider)
}

fn error(v: &Map<String, Value>) -> Result<Value, Error> {
    let kind = text(v, "kind")?;
    let error: Box<dyn ValidationError> = match kind {
        "msg" => {
            keys(v, &["op", "kind", "message", "format"])?;
            Box::new(ValidationErrorMsg::new(&units(get(v, "message")?)?)?)
        }
        "too_large" | "too_small" => {
            if v.contains_key("data_type") {
                keys(
                    v,
                    &[
                        "op",
                        "kind",
                        "type",
                        "actual",
                        "limit",
                        "data_type",
                        "format",
                    ],
                )?;
            } else {
                keys(v, &["op", "kind", "type", "actual", "limit", "format"])?;
            }
            let ty = v.get("data_type").map(data_type).transpose()?;
            let large = kind == "too_large";
            match text(v, "type")? {
                "int" => {
                    let (a, l) = (int32(get(v, "actual")?)?, int32(get(v, "limit")?)?);
                    match (large, ty) {
                        (true, None) => Box::new(ValidationErrorTooLarge::new(a, l)),
                        (true, Some(t)) => Box::new(ValidationErrorTooLarge::with_type(a, l, t)),
                        (false, None) => Box::new(ValidationErrorTooSmall::new(a, l)),
                        (false, Some(t)) => Box::new(ValidationErrorTooSmall::with_type(a, l, t)),
                    }
                }
                "double" => {
                    let a = f64::from_bits(hex64(get(v, "actual")?)?);
                    let l = f64::from_bits(hex64(get(v, "limit")?)?);
                    match (large, ty) {
                        (true, None) => Box::new(ValidationErrorTooLarge::new(a, l)),
                        (true, Some(t)) => Box::new(ValidationErrorTooLarge::with_type(a, l, t)),
                        (false, None) => Box::new(ValidationErrorTooSmall::new(a, l)),
                        (false, Some(t)) => Box::new(ValidationErrorTooSmall::with_type(a, l, t)),
                    }
                }
                _ => return Err("unknown type".into()),
            }
        }
        _ => return Err("unknown kind".into()),
    };
    let format = format_request(get(v, "format")?)?;
    let formatted = match format {
        Format::None => Value::Null,
        Format::Null => units_json(&error.format(None)?),
        Format::Provider => {
            let provider = UnitsProvider::new()?;
            units_json(&error.format(Some(&provider))?)
        }
    };
    Ok(json!({"error": describe_error(error.as_ref())?, "formatted": formatted}))
}

enum VariantStep {
    GetType,
    OptValue,
    GetAsAny(WxAny),
}

fn variant_steps(v: &Value) -> Result<Vec<VariantStep>, String> {
    let mut out = Vec::new();
    for step in steps(v)? {
        out.push(match step {
            Value::String(s) if s == "get_type" => VariantStep::GetType,
            Value::String(s) if s == "opt_value" => VariantStep::OptValue,
            Value::Object(o) if o.contains_key("get_as_any") => {
                keys(o, &["get_as_any"])?;
                VariantStep::GetAsAny(any(get(o, "get_as_any")?)?)
            }
            _ => return Err("invalid step".into()),
        });
    }
    Ok(out)
}

/// The constructor of an `optional_variant` request.
enum Construct {
    Default,
    Int(Option<i32>),
    Double(Option<f64>),
}

fn construct(v: &Value, is_int: bool) -> Result<Construct, String> {
    match v {
        Value::String(s) if s == "default" => Ok(Construct::Default),
        Value::Object(o) if is_int => {
            keys(o, &["value"])?;
            let held = get(o, "value")?;
            Ok(Construct::Int(if held.is_null() {
                None
            } else {
                Some(int32(held)?)
            }))
        }
        Value::Object(o) => {
            keys(o, &["bits"])?;
            let held = get(o, "bits")?;
            Ok(Construct::Double(if held.is_null() {
                None
            } else {
                Some(f64::from_bits(hex64(held)?))
            }))
        }
        _ => Err("invalid construct".into()),
    }
}

fn get_as_any_reply(returned: bool, any: &WxAny) -> Value {
    json!({"returned": returned, "any": describe_any(any)})
}

fn optional_variant(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "type", "construct", "steps"])?;
    let is_int = match text(v, "type")? {
        "int" => true,
        "double" => false,
        _ => return Err("unknown type".into()),
    };
    let construct = construct(get(v, "construct")?, is_int)?;
    let program = variant_steps(get(v, "steps")?)?;
    let mut out = Vec::new();
    if is_int {
        let data = match construct {
            Construct::Int(value) => StdOptionalIntVariantData::with_value(value)?,
            _ => StdOptionalIntVariantData::new()?,
        };
        for step in program {
            out.push(match step {
                VariantStep::GetType => json!({"type": units_json(&data.get_type()?)}),
                VariantStep::OptValue => json!({"value": data.opt_value()}),
                VariantStep::GetAsAny(mut any) => {
                    let returned = data.get_as_any(&mut any);
                    get_as_any_reply(returned, &any)
                }
            });
        }
    } else {
        let data = match construct {
            Construct::Double(value) => StdOptionalDoubleVariantData::with_value(value)?,
            _ => StdOptionalDoubleVariantData::new()?,
        };
        for step in program {
            out.push(match step {
                VariantStep::GetType => json!({"type": units_json(&data.get_type()?)}),
                VariantStep::OptValue => json!({"bits": data.opt_value().map(bits)}),
                VariantStep::GetAsAny(mut any) => {
                    let returned = data.get_as_any(&mut any);
                    get_as_any_reply(returned, &any)
                }
            });
        }
    }
    Ok(json!({ "steps": out }))
}

fn variant_factory(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "type", "any"])?;
    let is_int = match text(v, "type")? {
        "int" => true,
        "double" => false,
        _ => return Err("unknown type".into()),
    };
    let held = any(get(v, "any")?)?;
    if is_int {
        let data = StdOptionalIntVariantData::variant_data_factory(&held)?;
        Ok(json!({"type": units_json(&data.get_type()?), "value": data.opt_value()}))
    } else {
        let data = StdOptionalDoubleVariantData::variant_data_factory(&held)?;
        Ok(json!({"type": units_json(&data.get_type()?), "bits": data.opt_value().map(bits)}))
    }
}

fn run(input: &Value) -> Result<Value, Error> {
    let v = object(input)?;
    let op = v
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected op string")?;
    match op {
        "type_name" => type_name(v),
        "hash_bytes" => hash(v),
        "instance" => instance(v),
        "bootstrap_instance" => bootstrap_instance(v),
        "subscription" => subscription(v),
        "type_cast" => type_cast(v),
        "validator" => validator(v),
        "error" => error(v),
        "optional_variant" => optional_variant(v),
        "variant_factory" => variant_factory(v),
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
    if unit != UNIT && unit != source::SOURCE_UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    let result = if unit == source::SOURCE_UNIT {
        object(&request["input"])
            .map_err(Error::from)
            .and_then(source::run)
    } else {
        run(&request["input"])
    };
    match result {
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
