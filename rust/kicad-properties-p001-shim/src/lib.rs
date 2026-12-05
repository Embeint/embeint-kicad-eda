// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.properties.application.ui.p001` (the inline bodies of
//! `include/properties/property.h`, `color4d_variant.h` and `eda_angle_variant.h`). It mirrors
//! `port/oracle/shims/properties_p001.cpp` request for request, with the same validation order
//! and messages. Every request is read completely, and checked for an undefined evaluation,
//! before anything runs.
//!
//! - `type_name`: the type-info name and `hash_code()` (`TYPE_HASH`) of one of [`TYPES`];
//! - `choices`: a program of `wxPGChoices` calls (the wx model the property bodies use);
//! - `any_convert`: `wxAny::GetAs<T>` of one value (wx 3.2.4's `ConvertValue`, and the
//!   `ENUM_TO_WXANY` conversion of the two harness enums);
//! - `enum_map`: a program on `ENUM_MAP<T>::Instance()` of a harness enum or `int`;
//! - `property`: constructs one `PROPERTY`, `PROPERTY_ENUM` or `DUMMY_PROPERTY` over a field of
//!   the harness class `PROPS_P001_ITEM` and runs a program of `PROPERTY_BASE` calls on it
//!   (with `set<T>`, `get<T>`, the private `getter` and `setter`), reporting every
//!   `wxOnAssert` call;
//! - `variant_data`: constructs one `COLOR4D_VARIANT_DATA` or `EDA_ANGLE_VARIANT_DATA` and runs
//!   its inline members (Rust stands in for the deferred constructor only with `fixture`);
//! - `type_cast`: `TYPE_CAST<Base, PROPS_P001_ITEM>` on a null or a non-null pointer.
//!
//! Members defined outside the headers defer (the variant data constructors and `GetAsAny`,
//! the `STD_OPTIONAL_*_VARIANT_DATA` constructors, and the wx string conversions no unit
//! ports). A request whose evaluation is undefined is refused with `invalid_input`
//! "undefined property operation". Doubles are their IEEE bits as 16 lower-case hex digits,
//! hashes as 16.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use kicad_gal::color4d::Color4D;
use kicad_math::eda_angle::EdaAngle;
use kicad_properties::pg_choices::{PgChoices, PG_INVALID_VALUE};
use kicad_properties::property::{
    get, set, Assertion, ChoicesFn, CoordType, DerivedFrom, DummyProperty, EnumMap, EnumMapSlot,
    EnumProperty, EnumValue, GetterFn, Property, PropertyContext, PropertyDisplay, PropertyError,
    PropertyResult, PropertyValue, SetValue, SetterFn, TypeCast, TypedProperty, Untranslated,
    ValidatorSlot,
};
use kicad_properties::property_mgr::{InspectableId, InspectablePredicate, ObjectRef};
use kicad_properties::property_validators::{
    positive_int_validator_with, positive_ratio_validator_with, range_int_validator_with,
    ValidationError, ValidationErrorMsg, ValidationErrorTooLarge, ValidationErrorTooSmall,
};
use kicad_properties::std_optional_variants::{
    StdOptionalDoubleVariantData, StdOptionalIntVariantData,
};
use kicad_properties::type_id::{hash_code, type_hash, type_info_name, KicadType};
use kicad_properties::variant_data::{Color4dVariantData, EdaAngleVariantData, WxVariant};
use kicad_properties::wx_any::{AnyColor4D, EnumAny, EnumMaps, ErasedEnumMap, ValueClass, WxAny};
use kicad_properties::{enum_property_value, EdaItemId, PropertiesError, WxString, P001_UNIT};
use serde_json::{json, Map, Value};

/// Most steps in one program (shared with the C++ adapter).
pub const LIMIT: usize = 64;
/// Most units of one string.
pub const MAX_UNITS: usize = 256;
/// Most entries of one choices list in a request.
pub const MAX_CHOICES: usize = 16;
const UNDEFINED: &str = "undefined property operation";
/// Distinct `INSPECTABLE*` and `EDA_ITEM*` handles a request may name.
const HANDLES: u64 = 4;
/// The address standing for a non-null pointer in a `type_cast` request.
const CAST_ADDRESS: u64 = 0x1000;

// ---------------------------------------------------------------------------------------------
// The harness classes (mirrored by the C++ adapter).

/// `PROPS_P001_BASE_A`: a polymorphic base holding an `int`.
pub struct BaseA;
/// `PROPS_P001_BASE_B`: a polymorphic base holding a `wxString`.
pub struct BaseB;

impl KicadType for BaseA {
    const TYPE_INFO_NAME: &'static str = "17PROPS_P001_BASE_A";
}
impl KicadType for BaseB {
    const TYPE_INFO_NAME: &'static str = "17PROPS_P001_BASE_B";
}

/// `PROPS_P001_ENUM_A : int`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumA(pub i32);
/// `enum class PROPS_P001_ENUM_B : uint8_t`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumB(pub u8);

impl KicadType for EnumA {
    const TYPE_INFO_NAME: &'static str = "17PROPS_P001_ENUM_A";
}
impl KicadType for EnumB {
    const TYPE_INFO_NAME: &'static str = "17PROPS_P001_ENUM_B";
}

impl EnumValue for EnumA {
    const IS_ENUM: bool = true;
    fn to_int(self) -> i32 {
        self.0
    }
    fn from_int(value: i32) -> Self {
        Self(value)
    }
    fn to_i64(self) -> i64 {
        i64::from(self.0)
    }
    fn from_i64(value: i64) -> Option<Self> {
        i32::try_from(value).ok().map(Self)
    }
    fn zero() -> Self {
        Self(0)
    }
}

impl EnumValue for EnumB {
    const IS_ENUM: bool = true;
    fn to_int(self) -> i32 {
        i32::from(self.0)
    }
    /// The `int` converted to `uint8_t` (modulo 256), then to the enum.
    fn from_int(value: i32) -> Self {
        Self(value as u8)
    }
    fn to_i64(self) -> i64 {
        i64::from(self.0)
    }
    fn from_i64(value: i64) -> Option<Self> {
        u8::try_from(value).ok().map(Self)
    }
    fn zero() -> Self {
        Self(0)
    }
}

enum_property_value!(EnumA);
enum_property_value!(EnumB);

/// `PROPS_P001_ITEM : PROPS_P001_BASE_A, PROPS_P001_BASE_B`, every field default-initialised as
/// in the C++ class.
pub struct Item {
    pub int: i32,
    pub uint: u32,
    pub long_long: i64,
    pub double: f64,
    pub boolean: bool,
    pub string: WxString,
    pub angle: EdaAngle,
    pub color: AnyColor4D,
    pub opt_int: Option<i32>,
    pub opt_double: Option<f64>,
    pub enum_a: EnumA,
    pub enum_b: EnumB,
    /// `PROPS_P001_BASE_A::m_aInt`.
    pub a_int: i32,
    /// `PROPS_P001_BASE_B::m_bString`.
    pub b_string: WxString,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            int: 0,
            uint: 0,
            long_long: 0,
            double: 0.0,
            boolean: false,
            string: WxString::new(),
            angle: EdaAngle::degrees(0.0),
            color: AnyColor4D(Color4D::new()),
            opt_int: None,
            opt_double: None,
            enum_a: EnumA(0),
            enum_b: EnumB(0),
            a_int: 0,
            b_string: WxString::new(),
        }
    }
}

impl KicadType for Item {
    const TYPE_INFO_NAME: &'static str = "15PROPS_P001_ITEM";
}
impl DerivedFrom<Item> for Item {
    const BASE_OFFSET: u64 = 0;
}
impl DerivedFrom<BaseA> for Item {
    const BASE_OFFSET: u64 = 0;
}
/// `PROPS_P001_BASE_A` is a vtable pointer and an `int` (16 bytes); `PROPS_P001_BASE_B`
/// follows it.
impl DerivedFrom<BaseB> for Item {
    const BASE_OFFSET: u64 = 16;
}

/// The `type_name` keys and the type-info names the reference stores for them.
pub const TYPES: [(&str, &str); 22] = [
    ("PROPS_P001_ITEM", "15PROPS_P001_ITEM"),
    ("PROPS_P001_BASE_A", "17PROPS_P001_BASE_A"),
    ("PROPS_P001_BASE_B", "17PROPS_P001_BASE_B"),
    ("PROPS_P001_ENUM_A", "17PROPS_P001_ENUM_A"),
    ("PROPS_P001_ENUM_B", "17PROPS_P001_ENUM_B"),
    ("PROPERTY_BASE", "13PROPERTY_BASE"),
    ("TYPE_CAST_BASE", "14TYPE_CAST_BASE"),
    ("PROPERTY_DISPLAY", "16PROPERTY_DISPLAY"),
    (
        "ORIGIN_TRANSFORMS::COORD_TYPES_T",
        "N17ORIGIN_TRANSFORMS13COORD_TYPES_TE",
    ),
    ("COLOR4D_VARIANT_DATA", "20COLOR4D_VARIANT_DATA"),
    ("EDA_ANGLE_VARIANT_DATA", "22EDA_ANGLE_VARIANT_DATA"),
    ("INSPECTABLE", "11INSPECTABLE"),
    ("int", "i"),
    ("unsigned", "j"),
    ("long long", "x"),
    ("double", "d"),
    ("bool", "b"),
    ("wxString", "8wxString"),
    ("EDA_ANGLE", "9EDA_ANGLE"),
    ("KIGFX::COLOR4D", "N5KIGFX7COLOR4DE"),
    ("std::optional<int>", "St8optionalIiE"),
    ("std::optional<double>", "St8optionalIdE"),
];

// ---------------------------------------------------------------------------------------------
// Errors.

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
            // The classifier refuses every undefined request before it runs; one reaching here
            // is reported verbatim so that it can never pass for a reference result.
            PropertiesError::Undefined { upstream } => {
                Self::Invalid(format!("unclassified undefined operation: {upstream}"))
            }
            PropertiesError::Alloc { upstream } => {
                Self::Invalid(format!("{upstream} could not allocate"))
            }
        }
    }
}

/// A step's outcome: a value, a thrown exception (recorded), or a stop.
fn outcome(result: PropertyResult<Value>) -> Result<Value, Error> {
    match result {
        Ok(value) => Ok(json!({"ok": value})),
        Err(PropertyError::InvalidArgument(what)) => {
            Ok(json!({"throw": "invalid_argument", "what": what}))
        }
        Err(PropertyError::BadFunctionCall) => Ok(json!({"throw": "bad_function_call"})),
        Err(PropertyError::Properties(e)) => Err(e.into()),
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
fn get_field<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a Value, String> {
    v.get(name)
        .ok_or_else(|| "unexpected or missing field".to_string())
}
fn text<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a str, String> {
    get_field(v, name)?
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
fn hex64(v: &Value) -> Result<u64, String> {
    let s = v.as_str().ok_or("invalid hex")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16).map_err(|_| "invalid hex".into())
}
fn double(v: &Value) -> Result<f64, String> {
    Ok(f64::from_bits(hex64(v)?))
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
fn step_object(v: &Value) -> Result<(&Map<String, Value>, &str), String> {
    let o = object(v)?;
    Ok((o, text(o, "do")?))
}
fn opt_units(v: &Value) -> Result<Option<WxString>, String> {
    if v.is_null() {
        Ok(None)
    } else {
        units(v).map(Some)
    }
}

/// A `KIGFX::COLOR4D` built member by member: `{"r", "g", "b", "a", "text"}`.
fn color(v: &Value) -> Result<Color4D, String> {
    let o = object(v)?;
    keys(o, &["r", "g", "b", "a", "text"])?;
    let mut c = Color4D::new();
    c.r = double(get_field(o, "r")?)?;
    c.g = double(get_field(o, "g")?)?;
    c.b = double(get_field(o, "b")?)?;
    c.a = double(get_field(o, "a")?)?;
    c.m_text = opt_units(get_field(o, "text")?)?.map(Rc::new);
    Ok(c)
}

/// A `wxAny` request.
fn any(v: &Value) -> Result<WxAny, String> {
    let v = object(v)?;
    let ty = text(v, "type")?;
    let scalar = |v: &Map<String, Value>| -> Result<Value, String> {
        keys(v, &["type", "value"])?;
        Ok(get_field(v, "value")?.clone())
    };
    let bits = |v: &Map<String, Value>| -> Result<Value, String> {
        keys(v, &["type", "bits"])?;
        Ok(get_field(v, "bits")?.clone())
    };
    Ok(match ty {
        "null" => {
            keys(v, &["type"])?;
            WxAny::Null
        }
        "int" => WxAny::Int(signed(&scalar(v)?, i32::MIN.into(), i32::MAX.into())?),
        "long_long" => WxAny::Int(signed(&scalar(v)?, i64::MIN, i64::MAX)?),
        "unsigned" => WxAny::Uint(unsigned(&scalar(v)?, u32::MAX.into())?),
        "unsigned_long_long" => WxAny::Uint(unsigned(&scalar(v)?, u64::MAX)?),
        "bool" => WxAny::Bool(boolean(&scalar(v)?)?),
        "double" => WxAny::Double(double(&bits(v)?)?),
        "string" => {
            keys(v, &["type", "units"])?;
            WxAny::String(units(get_field(v, "units")?)?)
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
            let b = bits(v)?;
            WxAny::OptionalDouble(if b.is_null() { None } else { Some(double(&b)?) })
        }
        "angle" => WxAny::EdaAngle(EdaAngle::degrees(double(&bits(v)?)?)),
        "color" => {
            keys(v, &["type", "color"])?;
            WxAny::Color4D(AnyColor4D(color(get_field(v, "color")?)?))
        }
        "enum_a" => WxAny::Enum(EnumAny {
            type_name: EnumA::TYPE_INFO_NAME,
            value: signed(&scalar(v)?, i32::MIN.into(), i32::MAX.into())?,
        }),
        "enum_b" => WxAny::Enum(EnumAny {
            type_name: EnumB::TYPE_INFO_NAME,
            value: signed(&scalar(v)?, 0, 255)?,
        }),
        _ => return Err("unknown type".into()),
    })
}

/// A choices list `[[units, value], ...]` built with `Add`.
fn choice_list(v: &Value) -> Result<Vec<(WxString, i32)>, String> {
    let list = array(v)?;
    if list.len() > MAX_CHOICES {
        return Err("too many choices".into());
    }
    list.iter()
        .map(|entry| {
            let pair = array(entry)?;
            if pair.len() != 2 {
                return Err("expected label and value".to_string());
            }
            Ok((units(&pair[0])?, int32(&pair[1])?))
        })
        .collect()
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
fn color_json(c: &Color4D) -> Value {
    json!({"r": bits(c.r), "g": bits(c.g), "b": bits(c.b), "a": bits(c.a),
           "text": c.m_text.as_deref().map(units_json)})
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
        WxAny::EdaAngle(v) => json!({"type": "angle", "bits": bits(v.as_degrees())}),
        WxAny::Color4D(v) => json!({"type": "color", "color": color_json(&v.0)}),
        WxAny::Enum(e) if e.type_name == EnumA::TYPE_INFO_NAME => {
            json!({"type": "enum_a", "value": e.value})
        }
        WxAny::Enum(e) => json!({"type": "enum_b", "value": e.value}),
    }
}
fn choices_json(c: &PgChoices) -> Value {
    Value::Array(
        c.entries()
            .iter()
            .map(|(label, value)| json!([units_json(label), value]))
            .collect(),
    )
}
fn assertion_json(a: &Assertion) -> Value {
    json!({"file": a.file, "line": a.line, "function": a.function, "condition": a.condition,
           "message": a.message})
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

// ---------------------------------------------------------------------------------------------
// Host state: ENUM_MAP statics, wxOnAssert.

#[derive(Default)]
struct Enums {
    a: EnumMapSlot<EnumA>,
    b: EnumMapSlot<EnumB>,
    int: EnumMapSlot<i32>,
}

impl EnumMaps for Enums {
    fn instance(&mut self, type_name: &'static str) -> Option<&dyn ErasedEnumMap> {
        match type_name {
            n if n == EnumA::TYPE_INFO_NAME => Some(self.a.instance()),
            n if n == EnumB::TYPE_INFO_NAME => Some(self.b.instance()),
            "i" => Some(self.int.instance()),
            _ => None,
        }
    }
    fn converts(&self, type_name: &'static str) -> bool {
        type_name == EnumA::TYPE_INFO_NAME || type_name == EnumB::TYPE_INFO_NAME
    }
}

/// Runs `body` with a context whose `wxOnAssert` records into a log the body can drain.
fn with_context<R>(
    enums: &mut Enums,
    body: impl FnOnce(&mut PropertyContext<'_>, &RefCell<Vec<Assertion>>) -> Result<R, Error>,
) -> Result<R, Error> {
    let log = RefCell::new(Vec::new());
    let mut record = |a: &Assertion| -> Result<(), PropertiesError> {
        log.borrow_mut().push(*a);
        Ok(())
    };
    let mut translate = Untranslated;
    let mut ctx = PropertyContext {
        enums,
        on_assert: &mut record,
        translate: &mut translate,
    };
    body(&mut ctx, &log)
}

fn drain(log: &RefCell<Vec<Assertion>>) -> Value {
    Value::Array(
        log.borrow_mut()
            .drain(..)
            .map(|a| assertion_json(&a))
            .collect(),
    )
}

// ---------------------------------------------------------------------------------------------
// type_name.

fn type_name(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "type"])?;
    let key = text(v, "type")?;
    let raw = TYPES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, name)| *name)
        .ok_or("unknown type")?;
    Ok(json!({"name": type_info_name(raw), "hash": hex16(hash_code(raw))}))
}

// ---------------------------------------------------------------------------------------------
// choices.

enum ChoiceStep {
    Add(WxString, i32),
    Clear,
    Count,
    Index(i32),
    Label(u32),
    Value(u32),
}

fn choices_op(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "steps"])?;
    let mut program = Vec::new();
    for s in steps(get_field(v, "steps")?)? {
        let (o, op) = step_object(s)?;
        program.push(match op {
            "add" => {
                keys(o, &["do", "label", "value"])?;
                ChoiceStep::Add(
                    units(get_field(o, "label")?)?,
                    int32(get_field(o, "value")?)?,
                )
            }
            "add_default" => {
                keys(o, &["do", "label"])?;
                ChoiceStep::Add(units(get_field(o, "label")?)?, PG_INVALID_VALUE)
            }
            "clear" => {
                keys(o, &["do"])?;
                ChoiceStep::Clear
            }
            "count" => {
                keys(o, &["do"])?;
                ChoiceStep::Count
            }
            "index" => {
                keys(o, &["do", "value"])?;
                ChoiceStep::Index(int32(get_field(o, "value")?)?)
            }
            "label" | "value" => {
                keys(o, &["do", "index"])?;
                let i = u32::try_from(unsigned(get_field(o, "index")?, u32::MAX.into())?)
                    .map_err(|e| e.to_string())?;
                if op == "label" {
                    ChoiceStep::Label(i)
                } else {
                    ChoiceStep::Value(i)
                }
            }
            _ => return Err("unknown step".into()),
        });
    }
    // GetLabel and GetValue past the end assert and then read past the vector.
    let mut count: u64 = 0;
    for step in &program {
        match step {
            ChoiceStep::Add(..) => count += 1,
            ChoiceStep::Clear => count = 0,
            ChoiceStep::Label(i) | ChoiceStep::Value(i) if u64::from(*i) >= count => {
                return Err(UNDEFINED.into())
            }
            _ => {}
        }
    }
    let mut choices = PgChoices::new();
    let mut results = Vec::new();
    for step in &program {
        results.push(match step {
            ChoiceStep::Add(label, value) => {
                choices.add(label, *value)?;
                Value::Null
            }
            ChoiceStep::Clear => {
                choices.clear();
                Value::Null
            }
            ChoiceStep::Count => json!(choices.count()),
            ChoiceStep::Index(value) => json!(choices.index(*value)),
            ChoiceStep::Label(i) => units_json(choices.label(*i).ok_or(UNDEFINED)?),
            ChoiceStep::Value(i) => json!(choices.value(*i).ok_or(UNDEFINED)?),
        });
    }
    Ok(json!({"results": results, "choices": choices_json(&choices)}))
}

// ---------------------------------------------------------------------------------------------
// any_convert.

/// The `GetAs<T>` / `get<T>` target types.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Int,
    Unsigned,
    LongLong,
    UnsignedLongLong,
    Double,
    Bool,
    String,
    Angle,
    Color,
    OptionalInt,
    OptionalDouble,
    EnumA,
    EnumB,
}

fn target(name: &str) -> Result<Target, String> {
    Ok(match name {
        "int" => Target::Int,
        "unsigned" => Target::Unsigned,
        "long_long" => Target::LongLong,
        "unsigned_long_long" => Target::UnsignedLongLong,
        "double" => Target::Double,
        "bool" => Target::Bool,
        "string" => Target::String,
        "angle" => Target::Angle,
        "color" => Target::Color,
        "optional_int" => Target::OptionalInt,
        "optional_double" => Target::OptionalDouble,
        "enum_a" => Target::EnumA,
        "enum_b" => Target::EnumB,
        _ => return Err("unknown type".into()),
    })
}

fn target_class(t: Target) -> ValueClass {
    match t {
        Target::Int | Target::LongLong => ValueClass::Int,
        Target::Unsigned | Target::UnsignedLongLong => ValueClass::Uint,
        Target::Double => ValueClass::Double,
        Target::Bool => ValueClass::Bool,
        Target::String => ValueClass::String,
        Target::Angle => ValueClass::EdaAngle,
        Target::Color => ValueClass::Color4D,
        Target::OptionalInt => ValueClass::OptionalInt,
        Target::OptionalDouble => ValueClass::OptionalDouble,
        Target::EnumA => ValueClass::Enum(EnumA::TYPE_INFO_NAME),
        Target::EnumB => ValueClass::Enum(EnumB::TYPE_INFO_NAME),
    }
}

/// Whether `GetAs` of `value` into the value type `dst` is undefined: a double converted to
/// an integer type outside `static_cast<unsigned long long>`'s domain after wx's range tests.
fn conversion_undefined(value: &WxAny, dst: ValueClass) -> bool {
    let WxAny::Double(v) = value else {
        return false;
    };
    let v = *v;
    let in_cast_domain = v > -1.0 && v < 18_446_744_073_709_551_616.0;
    match dst {
        ValueClass::Int => {
            let rejected = v < -9_223_372_036_854_775_808.0 || v > 9_223_372_036_854_775_808.0;
            !rejected && !in_cast_domain
        }
        ValueClass::Uint => {
            let rejected = v < 0.0 || v > 18_446_744_073_709_551_616.0;
            !rejected && !in_cast_domain
        }
        _ => false,
    }
}

/// The converted value cast to the target C++ type, described with that type.
fn typed_json(t: Target, converted: &WxAny) -> Result<Value, Error> {
    let bad = || Error::Invalid("conversion to an unexpected value type".into());
    Ok(match (t, converted) {
        (Target::Int, WxAny::Int(v)) => json!({"type": "int", "value": *v as i32}),
        (Target::LongLong, WxAny::Int(v)) => json!({"type": "long_long", "value": v}),
        (Target::Unsigned, WxAny::Uint(v)) => json!({"type": "unsigned", "value": *v as u32}),
        (Target::UnsignedLongLong, WxAny::Uint(v)) => {
            json!({"type": "unsigned_long_long", "value": v})
        }
        (Target::Double, WxAny::Double(v)) => json!({"type": "double", "bits": bits(*v)}),
        (Target::Bool, WxAny::Bool(v)) => json!({"type": "bool", "value": v}),
        (Target::String, WxAny::String(v)) => json!({"type": "string", "units": units_json(v)}),
        (Target::Angle, WxAny::EdaAngle(v)) => {
            json!({"type": "angle", "bits": bits(v.as_degrees())})
        }
        (Target::Color, WxAny::Color4D(v)) => json!({"type": "color", "color": color_json(&v.0)}),
        (Target::OptionalInt, WxAny::OptionalInt(v)) => json!({"type": "optional_int", "value": v}),
        (Target::OptionalDouble, WxAny::OptionalDouble(v)) => {
            json!({"type": "optional_double", "bits": v.map(bits)})
        }
        (Target::EnumA, WxAny::Enum(e)) => json!({"type": "enum_a", "value": e.value}),
        (Target::EnumB, WxAny::Enum(e)) => json!({"type": "enum_b", "value": e.value}),
        _ => return Err(bad()),
    })
}

fn any_convert(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "value", "to"])?;
    let value = any(get_field(v, "value")?)?;
    let to = target(text(v, "to")?)?;
    if conversion_undefined(&value, target_class(to)) {
        return Err(UNDEFINED.into());
    }
    let mut enums = Enums::default();
    match value.get_as(target_class(to), &mut enums)? {
        Some(converted) => Ok(json!({"ok": true, "value": typed_json(to, &converted)?})),
        None => Ok(json!({"ok": false, "value": null})),
    }
}

// ---------------------------------------------------------------------------------------------
// enum_map.

#[derive(Clone, Copy, PartialEq, Eq)]
enum WhichEnum {
    A,
    B,
    Int,
}

fn which_enum(name: &str) -> Result<WhichEnum, String> {
    Ok(match name {
        "enum_a" => WhichEnum::A,
        "enum_b" => WhichEnum::B,
        "int" => WhichEnum::Int,
        _ => return Err("unknown enum".into()),
    })
}

/// A value of the enum's underlying type.
fn enum_value(which: WhichEnum, v: &Value) -> Result<i64, String> {
    match which {
        WhichEnum::A | WhichEnum::Int => signed(v, i32::MIN.into(), i32::MAX.into()),
        WhichEnum::B => signed(v, 0, 255),
    }
}

enum EnumStep {
    Map(i64, WxString),
    Undefined(i64),
    GetUndefined,
    ToString(i64),
    IsValueDefined(i64),
    ToEnum(WxString),
    Choices,
    Convert(i64, Target),
}

fn enum_steps(which: WhichEnum, list: &Value) -> Result<Vec<EnumStep>, Error> {
    let mut program = Vec::new();
    for s in steps(list)? {
        let (o, op) = step_object(s)?;
        program.push(match op {
            "map" => {
                keys(o, &["do", "value", "name"])?;
                EnumStep::Map(
                    enum_value(which, get_field(o, "value")?)?,
                    units(get_field(o, "name")?)?,
                )
            }
            "undefined" => {
                keys(o, &["do", "value"])?;
                EnumStep::Undefined(enum_value(which, get_field(o, "value")?)?)
            }
            "get_undefined" => {
                keys(o, &["do"])?;
                EnumStep::GetUndefined
            }
            "to_string" => {
                keys(o, &["do", "value"])?;
                EnumStep::ToString(enum_value(which, get_field(o, "value")?)?)
            }
            "is_value_defined" => {
                keys(o, &["do", "value"])?;
                EnumStep::IsValueDefined(enum_value(which, get_field(o, "value")?)?)
            }
            "to_enum" => {
                keys(o, &["do", "name"])?;
                EnumStep::ToEnum(units(get_field(o, "name")?)?)
            }
            "choices" => {
                keys(o, &["do"])?;
                EnumStep::Choices
            }
            "convert" => {
                keys(o, &["do", "value", "to"])?;
                if which == WhichEnum::Int {
                    return Err("unknown step".into());
                }
                EnumStep::Convert(
                    enum_value(which, get_field(o, "value")?)?,
                    target(text(o, "to")?)?,
                )
            }
            _ => return Err("unknown step".into()),
        });
    }
    Ok(program)
}

fn run_enum_steps<T: EnumValue>(
    map_of: fn(&mut Enums) -> &mut EnumMap<T>,
    enums: &mut Enums,
    program: &[EnumStep],
) -> Result<Vec<Value>, Error> {
    let lift = |v: i64| T::from_i64(v).ok_or_else(|| Error::Invalid("integer out of range".into()));
    let mut results = Vec::new();
    for step in program {
        results.push(match step {
            EnumStep::Map(value, name) => {
                map_of(enums)
                    .map(lift(*value)?, name)
                    .map_err(|e| match e {
                        PropertyError::Properties(p) => Error::from(p),
                        _ => Error::Invalid("unexpected exception".into()),
                    })?;
                Value::Null
            }
            EnumStep::Undefined(value) => {
                map_of(enums).set_undefined(lift(*value)?);
                Value::Null
            }
            EnumStep::GetUndefined => json!(map_of(enums).get_undefined().to_i64()),
            EnumStep::ToString(value) => units_json(&map_of(enums).to_string(lift(*value)?)?),
            EnumStep::IsValueDefined(value) => json!(map_of(enums).is_value_defined(lift(*value)?)),
            EnumStep::ToEnum(name) => json!(map_of(enums).to_enum(name).to_i64()),
            EnumStep::Choices => choices_json(map_of(enums).choices()),
            EnumStep::Convert(value, to) => {
                let any = WxAny::Enum(EnumAny {
                    type_name: T::TYPE_INFO_NAME,
                    value: *value,
                });
                match any.get_as(target_class(*to), enums)? {
                    Some(converted) => json!({"ok": true, "value": typed_json(*to, &converted)?}),
                    None => json!({"ok": false, "value": null}),
                }
            }
        });
    }
    Ok(results)
}

fn enum_map_op(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "enum", "steps"])?;
    let which = which_enum(text(v, "enum")?)?;
    let program = enum_steps(which, get_field(v, "steps")?)?;
    let mut enums = Enums::default();
    let results = match which {
        WhichEnum::A => run_enum_steps::<EnumA>(|e| e.a.instance(), &mut enums, &program)?,
        WhichEnum::B => run_enum_steps::<EnumB>(|e| e.b.instance(), &mut enums, &program)?,
        WhichEnum::Int => run_enum_steps::<i32>(|e| e.int.instance(), &mut enums, &program)?,
    };
    Ok(json!({"results": results}))
}

// ---------------------------------------------------------------------------------------------
// property.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Int,
    Uint,
    LongLong,
    Double,
    Bool,
    String,
    Angle,
    Color,
    OptInt,
    OptDouble,
    EnumA,
    EnumB,
    AInt,
    BString,
}

const FIELDS: [(&str, Field); 14] = [
    ("int", Field::Int),
    ("uint", Field::Uint),
    ("long_long", Field::LongLong),
    ("double", Field::Double),
    ("bool", Field::Bool),
    ("string", Field::String),
    ("angle", Field::Angle),
    ("color", Field::Color),
    ("opt_int", Field::OptInt),
    ("opt_double", Field::OptDouble),
    ("enum_a", Field::EnumA),
    ("enum_b", Field::EnumB),
    ("a_int", Field::AInt),
    ("b_string", Field::BString),
];

fn field(name: &str) -> Result<Field, String> {
    FIELDS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
        .ok_or_else(|| "unknown field".into())
}

fn field_class(f: Field) -> ValueClass {
    match f {
        Field::Int | Field::LongLong | Field::AInt => ValueClass::Int,
        Field::Uint => ValueClass::Uint,
        Field::Double => ValueClass::Double,
        Field::Bool => ValueClass::Bool,
        Field::String | Field::BString => ValueClass::String,
        Field::Angle => ValueClass::EdaAngle,
        Field::Color => ValueClass::Color4D,
        Field::OptInt => ValueClass::OptionalInt,
        Field::OptDouble => ValueClass::OptionalDouble,
        Field::EnumA => ValueClass::Enum(EnumA::TYPE_INFO_NAME),
        Field::EnumB => ValueClass::Enum(EnumB::TYPE_INFO_NAME),
    }
}

/// Sets one field of the object from its JSON encoding.
fn set_field(item: &mut Item, f: Field, v: &Value) -> Result<(), String> {
    match f {
        Field::Int => item.int = int32(v)?,
        Field::Uint => {
            item.uint = u32::try_from(unsigned(v, u32::MAX.into())?).map_err(|e| e.to_string())?
        }
        Field::LongLong => item.long_long = signed(v, i64::MIN, i64::MAX)?,
        Field::Double => item.double = double(v)?,
        Field::Bool => item.boolean = boolean(v)?,
        Field::String => item.string = units(v)?,
        Field::Angle => item.angle = EdaAngle::degrees(double(v)?),
        Field::Color => item.color = AnyColor4D(color(v)?),
        Field::OptInt => item.opt_int = if v.is_null() { None } else { Some(int32(v)?) },
        Field::OptDouble => item.opt_double = if v.is_null() { None } else { Some(double(v)?) },
        Field::EnumA => item.enum_a = EnumA(int32(v)?),
        Field::EnumB => {
            item.enum_b = EnumB(u8::try_from(unsigned(v, 255)?).map_err(|e| e.to_string())?)
        }
        Field::AInt => item.a_int = int32(v)?,
        Field::BString => item.b_string = units(v)?,
    }
    Ok(())
}

fn object_json(item: &Item) -> Value {
    json!({
        "int": item.int, "uint": item.uint, "long_long": item.long_long,
        "double": bits(item.double), "bool": item.boolean, "string": units_json(&item.string),
        "angle": bits(item.angle.as_degrees()), "color": color_json(&item.color.0),
        "opt_int": item.opt_int, "opt_double": item.opt_double.map(bits),
        "enum_a": item.enum_a.0, "enum_b": item.enum_b.0, "a_int": item.a_int,
        "b_string": units_json(&item.b_string),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Property,
    /// `PROPERTY_ENUM` (its constructor taking a const getter; the other is ill-formed).
    Enum,
    Dummy,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Predicate {
    True,
    False,
    IsNull,
    Even,
    Empty,
}

fn predicate(name: &str) -> Result<Predicate, String> {
    Ok(match name {
        "true" => Predicate::True,
        "false" => Predicate::False,
        "is_null" => Predicate::IsNull,
        "even" => Predicate::Even,
        "empty" => Predicate::Empty,
        _ => return Err("unknown function".into()),
    })
}

fn predicate_fn(p: Predicate) -> Option<InspectablePredicate> {
    match p {
        Predicate::True => Some(Box::new(|_| true)),
        Predicate::False => Some(Box::new(|_| false)),
        Predicate::IsNull => Some(Box::new(|o: Option<InspectableId>| o.is_none())),
        Predicate::Even => Some(Box::new(|o: Option<InspectableId>| {
            o.is_some_and(|InspectableId(i)| i % 2 == 0)
        })),
        Predicate::Empty => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChoicesFunc {
    Empty,
    Fixed,
    ByObject,
}

fn choices_fn(c: ChoicesFunc) -> Option<ChoicesFn> {
    match c {
        ChoicesFunc::Empty => None,
        // { "A", 1 }, { "B", 2 }.
        ChoicesFunc::Fixed => Some(Box::new(|_| {
            let mut choices = PgChoices::new();
            choices.add(&WxString::from_units(&[0x41]).map_err(|_| alloc_err())?, 1)?;
            choices.add(&WxString::from_units(&[0x42]).map_err(|_| alloc_err())?, 2)?;
            Ok(choices)
        })),
        // "C0", "C1", ... with default values, one per handle index plus one (none for null).
        ChoicesFunc::ByObject => Some(Box::new(|o: Option<InspectableId>| {
            let mut choices = PgChoices::new();
            let count = o.map_or(0, |InspectableId(i)| i + 1);
            for i in 0..count {
                let label =
                    WxString::from_units(&[0x43, 0x30 + i as i32]).map_err(|_| alloc_err())?;
                choices.add(&label, PG_INVALID_VALUE)?;
            }
            Ok(choices)
        })),
    }
}

fn alloc_err() -> PropertiesError {
    PropertiesError::Alloc {
        upstream: "harness choices",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Validator {
    Null,
    Empty,
    PositiveInt,
    PositiveRatio,
    /// `RangeIntValidator<0, 100000000>`.
    RangeInt,
}

fn validator_slot(v: Validator) -> ValidatorSlot {
    match v {
        Validator::Null => ValidatorSlot::Null,
        Validator::Empty => ValidatorSlot::Empty,
        Validator::PositiveInt => ValidatorSlot::Function(Box::new(positive_int_validator_with)),
        Validator::PositiveRatio => {
            ValidatorSlot::Function(Box::new(positive_ratio_validator_with))
        }
        Validator::RangeInt => {
            ValidatorSlot::Function(Box::new(range_int_validator_with::<0, 100_000_000>))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flag {
    PropertiesManager,
    RulesEditor,
    LibraryEditors,
    DesignEditors,
    Copyable,
}

/// A `wxVariant` request.
enum VariantReq {
    Null,
    Long(i64),
    Double(f64),
    Bool(bool),
    String(WxString),
    OptionalInt(Option<i32>),
    OptionalDouble(Option<f64>),
    Angle(f64),
    Color(Color4D),
}

enum SetReq {
    Int(i32),
    Double(f64),
    Bool(bool),
    String(WxString),
    Variant(VariantReq),
}

enum Step {
    Name,
    Help,
    SetHelp(WxString),
    Available(Option<u64>),
    SetAvailable(Predicate),
    Writeable(Option<u64>),
    SetWriteable(Predicate),
    Indeterminate(Option<u64>),
    SetIndeterminate(Predicate),
    Choices,
    HasChoices,
    SetChoices(Vec<(WxString, i32)>),
    TranslateChoices,
    GetChoices(Option<u64>),
    SetChoicesFunc(ChoicesFunc),
    IgnoreValue,
    Hashes,
    Display,
    SetDisplay(PropertyDisplay),
    Coord,
    SetCoord(CoordType),
    Flags,
    SetFlag(Flag, Option<bool>),
    Group,
    SetGroup(WxString),
    SetValidator(Validator),
    Validate(WxAny, Option<u64>),
    Set(SetReq),
    Get(Target),
    Getter,
    Setter(WxAny),
    Object,
}

fn variant_req(v: &Value) -> Result<VariantReq, String> {
    let o = object(v)?;
    let ty = text(o, "type")?;
    let scalar = |o: &Map<String, Value>| -> Result<Value, String> {
        keys(o, &["type", "value"])?;
        Ok(get_field(o, "value")?.clone())
    };
    let bits = |o: &Map<String, Value>| -> Result<Value, String> {
        keys(o, &["type", "bits"])?;
        Ok(get_field(o, "bits")?.clone())
    };
    Ok(match ty {
        "null" => {
            keys(o, &["type"])?;
            VariantReq::Null
        }
        "long" => VariantReq::Long(signed(&scalar(o)?, i64::MIN, i64::MAX)?),
        "double" => VariantReq::Double(double(&bits(o)?)?),
        "bool" => VariantReq::Bool(boolean(&scalar(o)?)?),
        "string" => {
            keys(o, &["type", "units"])?;
            VariantReq::String(units(get_field(o, "units")?)?)
        }
        "optional_int" => {
            let value = scalar(o)?;
            VariantReq::OptionalInt(if value.is_null() {
                None
            } else {
                Some(int32(&value)?)
            })
        }
        "optional_double" => {
            let b = bits(o)?;
            VariantReq::OptionalDouble(if b.is_null() { None } else { Some(double(&b)?) })
        }
        "angle" => VariantReq::Angle(double(&bits(o)?)?),
        "color" => {
            keys(o, &["type", "color"])?;
            VariantReq::Color(color(get_field(o, "color")?)?)
        }
        _ => return Err("unknown type".into()),
    })
}

fn set_req(v: &Value) -> Result<SetReq, String> {
    let o = object(v)?;
    let ty = text(o, "type")?;
    let scalar = |o: &Map<String, Value>| -> Result<Value, String> {
        keys(o, &["type", "value"])?;
        Ok(get_field(o, "value")?.clone())
    };
    Ok(match ty {
        "int" => SetReq::Int(int32(&scalar(o)?)?),
        "double" => {
            keys(o, &["type", "bits"])?;
            SetReq::Double(double(get_field(o, "bits")?)?)
        }
        "bool" => SetReq::Bool(boolean(&scalar(o)?)?),
        "string" => {
            keys(o, &["type", "units"])?;
            SetReq::String(units(get_field(o, "units")?)?)
        }
        "variant" => {
            keys(o, &["type", "variant"])?;
            SetReq::Variant(variant_req(get_field(o, "variant")?)?)
        }
        _ => return Err("unknown type".into()),
    })
}

fn property_step(v: &Value) -> Result<Step, String> {
    let (o, op) = step_object(v)?;
    let only = |o: &Map<String, Value>| keys(o, &["do"]);
    let with = |o: &Map<String, Value>, name: &str| -> Result<Value, String> {
        keys(o, &["do", name])?;
        Ok(get_field(o, name)?.clone())
    };
    Ok(match op {
        "name" => {
            only(o)?;
            Step::Name
        }
        "help" => {
            only(o)?;
            Step::Help
        }
        "set_help" => Step::SetHelp(units(&with(o, "text")?)?),
        "available" => Step::Available(handle(&with(o, "object")?)?),
        "set_available" => Step::SetAvailable(predicate(
            with(o, "func")?.as_str().ok_or("expected string")?,
        )?),
        "writeable" => Step::Writeable(handle(&with(o, "object")?)?),
        "set_writeable" => Step::SetWriteable(predicate(
            with(o, "func")?.as_str().ok_or("expected string")?,
        )?),
        "indeterminate" => Step::Indeterminate(handle(&with(o, "object")?)?),
        "set_indeterminate" => Step::SetIndeterminate(predicate(
            with(o, "func")?.as_str().ok_or("expected string")?,
        )?),
        "choices" => {
            only(o)?;
            Step::Choices
        }
        "has_choices" => {
            only(o)?;
            Step::HasChoices
        }
        "set_choices" => Step::SetChoices(choice_list(&with(o, "choices")?)?),
        "translate_choices" => {
            only(o)?;
            Step::TranslateChoices
        }
        "get_choices" => Step::GetChoices(handle(&with(o, "object")?)?),
        "set_choices_func" => Step::SetChoicesFunc(match with(o, "func")?.as_str() {
            Some("empty") => ChoicesFunc::Empty,
            Some("fixed") => ChoicesFunc::Fixed,
            Some("by_object") => ChoicesFunc::ByObject,
            _ => return Err("unknown function".into()),
        }),
        "ignore_value" => {
            only(o)?;
            Step::IgnoreValue
        }
        "hashes" => {
            only(o)?;
            Step::Hashes
        }
        "display" => {
            only(o)?;
            Step::Display
        }
        "set_display" => Step::SetDisplay(
            PropertyDisplay::new(unsigned(&with(o, "value")?, 15)? as u8)
                .ok_or("integer out of range")?,
        ),
        "coord" => {
            only(o)?;
            Step::Coord
        }
        "set_coord" => Step::SetCoord(
            CoordType::try_new(unsigned(&with(o, "value")?, 7)? as i32)
                .map_err(|_| "integer out of range")?,
        ),
        "flags" => {
            only(o)?;
            Step::Flags
        }
        "set_flag" => {
            keys(o, &["do", "flag", "value"])?;
            let flag = match text(o, "flag")? {
                "properties_manager" => Flag::PropertiesManager,
                "rules_editor" => Flag::RulesEditor,
                "library_editors" => Flag::LibraryEditors,
                "design_editors" => Flag::DesignEditors,
                "copyable" => Flag::Copyable,
                _ => return Err("unknown flag".into()),
            };
            let value = get_field(o, "value")?;
            Step::SetFlag(
                flag,
                if value.is_null() {
                    None
                } else {
                    Some(boolean(value)?)
                },
            )
        }
        "group" => {
            only(o)?;
            Step::Group
        }
        "set_group" => Step::SetGroup(units(&with(o, "text")?)?),
        "set_validator" => Step::SetValidator(match with(o, "validator")?.as_str() {
            Some("null") => Validator::Null,
            Some("empty") => Validator::Empty,
            Some("positive_int") => Validator::PositiveInt,
            Some("positive_ratio") => Validator::PositiveRatio,
            Some("range_int") => Validator::RangeInt,
            _ => return Err("unknown validator".into()),
        }),
        "validate" => {
            keys(o, &["do", "value", "item"])?;
            Step::Validate(any(get_field(o, "value")?)?, handle(get_field(o, "item")?)?)
        }
        "set" => Step::Set(set_req(&with(o, "value")?)?),
        "get" => match target(with(o, "type")?.as_str().ok_or("expected string")?)? {
            // get<unsigned long long> is not instantiated.
            Target::UnsignedLongLong => return Err("unknown type".into()),
            t => Step::Get(t),
        },
        "getter" => {
            only(o)?;
            Step::Getter
        }
        "setter" => Step::Setter(any(&with(o, "value")?)?),
        "object" => {
            only(o)?;
            Step::Object
        }
        _ => return Err("unknown step".into()),
    })
}

/// One `ENUM_MAP` filled before the property is built: its `Map` calls, then `Undefined`.
type EnumInit = (WhichEnum, Vec<(i64, WxString)>, Option<i64>);

struct PropertyReq {
    kind: Kind,
    field: Field,
    setter: bool,
    getter: bool,
    display: PropertyDisplay,
    coord: CoordType,
    name: WxString,
    object: Vec<(Field, Value)>,
    enums: Vec<EnumInit>,
    steps: Vec<Step>,
}

fn property_req(v: &Map<String, Value>) -> Result<PropertyReq, String> {
    keys(
        v,
        &[
            "op", "kind", "field", "setter", "getter", "display", "coord", "name", "object",
            "enums", "steps",
        ],
    )?;
    let f = field(text(v, "field")?)?;
    let kind = match text(v, "kind")? {
        "property" => Kind::Property,
        "enum" => Kind::Enum,
        "dummy" => Kind::Dummy,
        _ => return Err("unknown kind".into()),
    };
    if kind == Kind::Enum && !matches!(f, Field::EnumA | Field::EnumB | Field::Int) {
        return Err("no such property".into());
    }
    let display = PropertyDisplay::new(unsigned(get_field(v, "display")?, 15)? as u8)
        .ok_or("integer out of range")?;
    let coord = CoordType::try_new(unsigned(get_field(v, "coord")?, 7)? as i32)
        .map_err(|_| "integer out of range")?;
    // DUMMY_PROPERTY's constructor takes only the name.
    if kind == Kind::Dummy
        && (coord != CoordType::NOT_A_COORD || display != PropertyDisplay::PT_DEFAULT)
    {
        return Err("no such constructor".into());
    }
    let mut fields = Vec::new();
    let init = object_of(get_field(v, "object")?)?;
    for (name, value) in init {
        fields.push((field(name)?, value.clone()));
    }
    let mut enums = Vec::new();
    for (name, spec) in object_of(get_field(v, "enums")?)? {
        let which = which_enum(name)?;
        let spec = object(spec)?;
        keys(spec, &["map", "undefined"])?;
        let list = array(get_field(spec, "map")?)?;
        if list.len() > MAX_CHOICES {
            return Err("too many choices".into());
        }
        let mut map = Vec::new();
        for entry in list {
            let pair = array(entry)?;
            if pair.len() != 2 {
                return Err("expected value and name".into());
            }
            map.push((enum_value(which, &pair[0])?, units(&pair[1])?));
        }
        let undefined = get_field(spec, "undefined")?;
        let undefined = if undefined.is_null() {
            None
        } else {
            Some(enum_value(which, undefined)?)
        };
        enums.push((which, map, undefined));
    }
    let mut program = Vec::new();
    for s in steps(get_field(v, "steps")?)? {
        program.push(property_step(s)?);
    }
    Ok(PropertyReq {
        kind,
        field: f,
        setter: boolean(get_field(v, "setter")?)?,
        getter: boolean(get_field(v, "getter")?)?,
        display,
        coord,
        name: units(get_field(v, "name")?)?,
        object: fields,
        enums,
        steps: program,
    })
}

fn object_of(v: &Value) -> Result<&Map<String, Value>, String> {
    object(v)
}

/// The value type `getter` returns for the property.
fn getter_class(req: &PropertyReq) -> ValueClass {
    match req.kind {
        Kind::Dummy => ValueClass::Null,
        _ => field_class(req.field),
    }
}

/// Whether the program reaches an undefined evaluation (checked before anything runs; every
/// step runs, since exceptions and assertions do not stop the program).
fn property_undefined(req: &PropertyReq) -> bool {
    let calls_getter_null = req.kind != Kind::Dummy && !req.getter;
    let setter_undefined = |value: &WxAny| -> bool {
        match req.kind {
            Kind::Property => req.setter && conversion_undefined(value, field_class(req.field)),
            _ => false,
        }
    };
    let mut validator = Validator::Null;
    for step in &req.steps {
        match step {
            Step::Getter if calls_getter_null => return true,
            Step::Get(t) => {
                if calls_getter_null {
                    return true;
                }
                let mut class = getter_class(req);
                if class == ValueClass::Bool && *t != Target::Bool {
                    class = ValueClass::Int;
                }
                if matches!(t, Target::EnumA | Target::EnumB) && class == ValueClass::Int {
                    return true;
                }
            }
            Step::Setter(value) if setter_undefined(value) => return true,
            Step::Set(value) => {
                let a = match value {
                    SetReq::Int(v) => WxAny::Int(i64::from(*v)),
                    SetReq::Double(v) => WxAny::Double(*v),
                    SetReq::Bool(v) => WxAny::Bool(*v),
                    SetReq::String(_) => WxAny::Null,
                    SetReq::Variant(var) => {
                        if req.kind == Kind::Dummy {
                            continue;
                        }
                        if calls_getter_null {
                            return true;
                        }
                        match (getter_class(req), var) {
                            (ValueClass::Uint, VariantReq::Double(d)) => {
                                if !(*d >= -9_223_372_036_854_775_808.0
                                    && *d < 9_223_372_036_854_775_808.0)
                                {
                                    return true;
                                }
                                continue;
                            }
                            (ValueClass::Uint, _) => continue,
                            (ValueClass::OptionalInt, VariantReq::Null)
                            | (ValueClass::OptionalDouble, VariantReq::Null) => continue,
                            (ValueClass::OptionalInt, VariantReq::OptionalInt(_))
                            | (ValueClass::OptionalDouble, VariantReq::OptionalDouble(_))
                            | (ValueClass::EdaAngle, VariantReq::Angle(_))
                            | (ValueClass::Color4D, VariantReq::Color(_)) => continue,
                            (
                                ValueClass::OptionalInt
                                | ValueClass::OptionalDouble
                                | ValueClass::EdaAngle
                                | ValueClass::Color4D,
                                _,
                            ) => return true,
                            (_, VariantReq::Double(d)) => WxAny::Double(*d),
                            _ => continue,
                        }
                    }
                };
                if setter_undefined(&a) {
                    return true;
                }
            }
            Step::SetValidator(v) => validator = *v,
            Step::Validate(value, _)
                if validator == Validator::PositiveRatio && value.class() != ValueClass::Double =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

fn item_handle(h: Option<u64>) -> Option<EdaItemId> {
    h.map(EdaItemId)
}
fn inspectable(h: Option<u64>) -> Option<InspectableId> {
    h.map(InspectableId)
}

fn make_variant(v: &VariantReq) -> Result<WxVariant, Error> {
    Ok(match v {
        VariantReq::Null => WxVariant::Null,
        VariantReq::Long(l) => WxVariant::Long(*l),
        VariantReq::Double(d) => WxVariant::Double(*d),
        VariantReq::Bool(b) => WxVariant::Bool(*b),
        VariantReq::String(s) => WxVariant::String(s.try_clone().map_err(|e| format!("{e:?}"))?),
        VariantReq::OptionalInt(v) => {
            WxVariant::OptionalInt(StdOptionalIntVariantData::with_value(*v)?)
        }
        VariantReq::OptionalDouble(v) => {
            WxVariant::OptionalDouble(StdOptionalDoubleVariantData::with_value(*v)?)
        }
        VariantReq::Angle(d) => {
            WxVariant::EdaAngle(EdaAngleVariantData::from_angle(EdaAngle::degrees(*d))?)
        }
        VariantReq::Color(c) => WxVariant::Color4D(Color4dVariantData::from_color(c)?),
    })
}

fn typed_get_json(
    property: &dyn Property,
    object: &dyn Any,
    t: Target,
    ctx: &mut PropertyContext<'_>,
) -> PropertyResult<Value> {
    Ok(match t {
        Target::Int => json!({"type": "int", "value": get::<i32>(property, object, ctx)?}),
        Target::Unsigned => {
            json!({"type": "unsigned", "value": get::<u32>(property, object, ctx)?})
        }
        Target::LongLong => {
            json!({"type": "long_long", "value": get::<i64>(property, object, ctx)?})
        }
        Target::UnsignedLongLong => {
            return Err(PropertyError::Properties(PropertiesError::Undefined {
                upstream: "get<unsigned long long> is not requested",
            }))
        }
        Target::Double => {
            json!({"type": "double", "bits": bits(get::<f64>(property, object, ctx)?)})
        }
        Target::Bool => json!({"type": "bool", "value": get::<bool>(property, object, ctx)?}),
        Target::String => {
            json!({"type": "string", "units": units_json(&get::<WxString>(property, object, ctx)?)})
        }
        Target::Angle => {
            json!({"type": "angle", "bits": bits(get::<EdaAngle>(property, object, ctx)?.as_degrees())})
        }
        Target::Color => {
            json!({"type": "color", "color": color_json(&get::<AnyColor4D>(property, object, ctx)?.0)})
        }
        Target::OptionalInt => {
            json!({"type": "optional_int", "value": get::<Option<i32>>(property, object, ctx)?})
        }
        Target::OptionalDouble => {
            json!({"type": "optional_double", "bits": get::<Option<f64>>(property, object, ctx)?.map(bits)})
        }
        Target::EnumA => json!({"type": "enum_a", "value": get::<EnumA>(property, object, ctx)?.0}),
        Target::EnumB => json!({"type": "enum_b", "value": get::<EnumB>(property, object, ctx)?.0}),
    })
}

/// `PROPERTY`, `PROPERTY_ENUM` or `DUMMY_PROPERTY` over one field.
fn make_property<T: PropertyValue, B: KicadType + 'static>(
    req: &PropertyReq,
    getter: GetterFn<Item, T>,
    setter: SetterFn<Item, T>,
    ctx: &mut PropertyContext<'_>,
) -> PropertyResult<Box<dyn Property>> {
    let g = req.getter.then_some(getter);
    let s = req.setter.then_some(setter);
    Ok(match req.kind {
        Kind::Property => Box::new(TypedProperty::<Item, T, B>::new(
            &req.name,
            s,
            g,
            req.display,
            req.coord,
            ctx,
        )?),
        Kind::Enum => Box::new(EnumProperty::<Item, T, B>::new(
            &req.name,
            s,
            g,
            req.display,
            req.coord,
            ctx,
        )?),
        Kind::Dummy => Box::new(DummyProperty::<Item, T, B>::new(&req.name)?),
    })
}

fn build(req: &PropertyReq, ctx: &mut PropertyContext<'_>) -> PropertyResult<Box<dyn Property>> {
    match req.field {
        Field::Int => make_property::<i32, Item>(req, |o| o.int, |o, v| o.int = v, ctx),
        Field::Uint => make_property::<u32, Item>(req, |o| o.uint, |o, v| o.uint = v, ctx),
        Field::LongLong => {
            make_property::<i64, Item>(req, |o| o.long_long, |o, v| o.long_long = v, ctx)
        }
        Field::Double => make_property::<f64, Item>(req, |o| o.double, |o, v| o.double = v, ctx),
        Field::Bool => make_property::<bool, Item>(req, |o| o.boolean, |o, v| o.boolean = v, ctx),
        Field::String => make_property::<WxString, Item>(
            req,
            |o| o.string.try_clone().unwrap_or_default(),
            |o, v| o.string = v,
            ctx,
        ),
        Field::Angle => make_property::<EdaAngle, Item>(req, |o| o.angle, |o, v| o.angle = v, ctx),
        Field::Color => {
            make_property::<AnyColor4D, Item>(req, |o| o.color.clone(), |o, v| o.color = v, ctx)
        }
        Field::OptInt => {
            make_property::<Option<i32>, Item>(req, |o| o.opt_int, |o, v| o.opt_int = v, ctx)
        }
        Field::OptDouble => {
            make_property::<Option<f64>, Item>(req, |o| o.opt_double, |o, v| o.opt_double = v, ctx)
        }
        Field::EnumA => make_property::<EnumA, Item>(req, |o| o.enum_a, |o, v| o.enum_a = v, ctx),
        Field::EnumB => make_property::<EnumB, Item>(req, |o| o.enum_b, |o, v| o.enum_b = v, ctx),
        Field::AInt => make_property::<i32, BaseA>(req, |o| o.a_int, |o, v| o.a_int = v, ctx),
        Field::BString => make_property::<WxString, BaseB>(
            req,
            |o| o.b_string.try_clone().unwrap_or_default(),
            |o, v| o.b_string = v,
            ctx,
        ),
    }
}

fn prepopulate(enums: &mut Enums, req: &PropertyReq) -> Result<(), Error> {
    let lift = |e: PropertyError| match e {
        PropertyError::Properties(p) => Error::from(p),
        _ => Error::Invalid("unexpected exception".into()),
    };
    for (which, map, undefined) in &req.enums {
        for (value, name) in map {
            match which {
                WhichEnum::A => {
                    enums
                        .a
                        .instance()
                        .map(EnumA(*value as i32), name)
                        .map_err(lift)?;
                }
                WhichEnum::B => {
                    enums
                        .b
                        .instance()
                        .map(EnumB(*value as u8), name)
                        .map_err(lift)?;
                }
                WhichEnum::Int => {
                    enums
                        .int
                        .instance()
                        .map(*value as i32, name)
                        .map_err(lift)?;
                }
            }
        }
        if let Some(u) = undefined {
            match which {
                WhichEnum::A => {
                    enums.a.instance().set_undefined(EnumA(*u as i32));
                }
                WhichEnum::B => {
                    enums.b.instance().set_undefined(EnumB(*u as u8));
                }
                WhichEnum::Int => {
                    enums.int.instance().set_undefined(*u as i32);
                }
            }
        }
    }
    Ok(())
}

fn run_step(
    property: &mut dyn Property,
    item: &mut Item,
    step: &Step,
    ctx: &mut PropertyContext<'_>,
) -> Result<PropertyResult<Value>, Error> {
    let lift_wx = |r: Result<WxString, PropertyError>| r.map(|s| units_json(&s));
    Ok(match step {
        Step::Name => Ok(units_json(property.base().name())),
        Step::Help => Ok(units_json(property.base().help_string())),
        Step::SetHelp(text) => property
            .base_mut()
            .set_help_string(text)
            .map(|_| Value::Null),
        Step::Available(h) => property.base().available(inspectable(*h)).map(|b| json!(b)),
        Step::SetAvailable(p) => {
            property.base_mut().set_available_func(predicate_fn(*p));
            Ok(Value::Null)
        }
        Step::Writeable(h) => property.writeable(inspectable(*h)).map(|b| json!(b)),
        Step::SetWriteable(p) => {
            property.base_mut().set_writeable_func(predicate_fn(*p));
            Ok(Value::Null)
        }
        Step::Indeterminate(h) => Ok(json!(property.base().is_indeterminate(inspectable(*h)))),
        Step::SetIndeterminate(p) => {
            property.base_mut().set_indeterminate_func(predicate_fn(*p));
            Ok(Value::Null)
        }
        Step::Choices => property.choices(ctx).map(|c| choices_json(&c)),
        Step::HasChoices => property.has_choices(ctx).map(|b| json!(b)),
        Step::SetChoices(list) => {
            let mut choices = PgChoices::new();
            for (label, value) in list {
                choices.add(label, *value)?;
            }
            property.set_choices(&choices, ctx).map(|_| Value::Null)
        }
        Step::TranslateChoices => property.translate_choices(ctx).map(|_| Value::Null),
        Step::GetChoices(h) => property
            .base()
            .get_choices(inspectable(*h))
            .map(|c| choices_json(&c)),
        Step::SetChoicesFunc(c) => {
            property.base_mut().set_choices_func(choices_fn(*c));
            Ok(Value::Null)
        }
        Step::IgnoreValue => Ok(json!(property.ignore_value())),
        Step::Hashes => Ok(json!({"owner": hex16(property.owner_hash()),
                                  "base": hex16(property.base_hash()),
                                  "type": hex16(property.type_hash())})),
        Step::Display => Ok(json!(property.base().display().value())),
        Step::SetDisplay(d) => {
            property.base_mut().set_display(*d);
            Ok(Value::Null)
        }
        Step::Coord => Ok(json!(property.base().coord_type().value())),
        Step::SetCoord(c) => {
            property.base_mut().set_coord_type(*c);
            Ok(Value::Null)
        }
        Step::Flags => {
            let b = property.base();
            Ok(json!({
                "properties_manager": b.is_hidden_from_properties_manager(),
                "rules_editor": b.is_hidden_from_rules_editor(),
                "library_editors": b.is_hidden_from_library_editors(),
                "design_editors": b.is_hidden_from_design_editors(),
                "copyable": b.is_copyable(),
            }))
        }
        Step::SetFlag(flag, value) => {
            // The default argument is true.
            let value = value.unwrap_or(true);
            let b = property.base_mut();
            match flag {
                Flag::PropertiesManager => b.set_is_hidden_from_properties_manager(value),
                Flag::RulesEditor => b.set_is_hidden_from_rules_editor(value),
                Flag::LibraryEditors => b.set_is_hidden_from_library_editors(value),
                Flag::DesignEditors => b.set_is_hidden_from_design_editors(value),
                Flag::Copyable => b.set_is_copyable(value),
            };
            Ok(Value::Null)
        }
        Step::Group => lift_wx(property.base().group()),
        Step::SetGroup(text) => property.base_mut().set_group(text).map(|_| Value::Null),
        Step::SetValidator(v) => {
            property.base_mut().set_validator(validator_slot(*v));
            Ok(Value::Null)
        }
        Step::Validate(value, h) => match property.base().validate(value, item_handle(*h), ctx) {
            Ok(None) => Ok(Value::Null),
            Ok(Some(error)) => Ok(describe_error(error.as_ref())?),
            Err(e) => Err(e),
        },
        Step::Set(value) => {
            let arg = match value {
                SetReq::Int(v) => SetValue::Int(*v),
                SetReq::Double(v) => SetValue::Double(*v),
                SetReq::Bool(v) => SetValue::Bool(*v),
                SetReq::String(s) => SetValue::String(s.try_clone().map_err(|e| format!("{e:?}"))?),
                SetReq::Variant(v) => SetValue::Variant(make_variant(v)?),
            };
            set(property, item, &arg, ctx).map(|_| Value::Null)
        }
        Step::Get(t) => typed_get_json(property, &*item, *t, ctx),
        Step::Getter => property.getter(&*item, ctx).map(|a| describe_any(&a)),
        Step::Setter(value) => {
            let mut a = value.try_clone()?;
            property.setter(item, &mut a, ctx).map(|_| Value::Null)
        }
        Step::Object => Ok(object_json(item)),
    })
}

fn property_op(v: &Map<String, Value>) -> Result<Value, Error> {
    let req = property_req(v)?;
    if property_undefined(&req) {
        return Err(UNDEFINED.into());
    }
    let mut item = Item::default();
    for (f, value) in &req.object {
        set_field(&mut item, *f, value)?;
    }
    let mut enums = Enums::default();
    prepopulate(&mut enums, &req)?;
    with_context(&mut enums, |ctx, log| {
        let mut property = match build(&req, ctx) {
            Ok(p) => p,
            Err(PropertyError::Properties(e)) => return Err(e.into()),
            Err(_) => return Err("unexpected exception".into()),
        };
        let construct = drain(log);
        let mut results = Vec::new();
        for step in &req.steps {
            let result = outcome(run_step(property.as_mut(), &mut item, step, ctx)?)?;
            results.push(json!({"result": result, "assertions": drain(log)}));
        }
        Ok(json!({"construct": construct, "results": results, "object": object_json(&item)}))
    })
}

// ---------------------------------------------------------------------------------------------
// variant_data.

fn variant_data_op(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "class", "ctor", "fixture", "steps"])?;
    let class = text(v, "class")?;
    let fixture = boolean(get_field(v, "fixture")?)?;
    let ctor = object(get_field(v, "ctor")?)?;
    let kind = text(ctor, "kind")?;
    match class {
        "color4d" => {
            enum Ctor {
                Default,
                Color(Color4D),
                String(WxString),
            }
            let c = match kind {
                "default" => {
                    keys(ctor, &["kind"])?;
                    Ctor::Default
                }
                "color" => {
                    keys(ctor, &["kind", "color"])?;
                    Ctor::Color(color(get_field(ctor, "color")?)?)
                }
                "string" => {
                    keys(ctor, &["kind", "units"])?;
                    Ctor::String(units(get_field(ctor, "units")?)?)
                }
                _ => return Err("unknown constructor".into()),
            };
            enum S {
                Type,
                Value,
                Set(Color4D),
            }
            let mut program = Vec::new();
            for s in steps(get_field(v, "steps")?)? {
                let (o, op) = step_object(s)?;
                program.push(match op {
                    "get_type" => {
                        keys(o, &["do"])?;
                        S::Type
                    }
                    "value" => {
                        keys(o, &["do"])?;
                        S::Value
                    }
                    "set" => {
                        keys(o, &["do", "value"])?;
                        S::Set(color(get_field(o, "value")?)?)
                    }
                    _ => return Err("unknown step".into()),
                });
            }
            if fixture && matches!(c, Ctor::String(_)) {
                return Err("no fixture for this constructor".into());
            }
            let mut data = match (fixture, c) {
                (true, Ctor::Default) => Color4dVariantData::from_fixture(Color4D::new()),
                (true, Ctor::Color(color)) => Color4dVariantData::from_fixture(color),
                (_, Ctor::Default) => Color4dVariantData::new()?,
                (_, Ctor::Color(color)) => Color4dVariantData::from_color(&color)?,
                (_, Ctor::String(s)) => Color4dVariantData::from_string(&s)?,
            };
            let state = color_json(data.color());
            let mut results = Vec::new();
            for step in &program {
                results.push(match step {
                    S::Type => units_json(&data.get_type()?),
                    S::Value => color_json(data.color()),
                    S::Set(c) => {
                        data.set_color(c);
                        Value::Null
                    }
                });
            }
            Ok(json!({"state": state, "results": results}))
        }
        "eda_angle" => {
            enum Ctor {
                Default,
                Angle(f64),
                Degrees(f64),
            }
            let c = match kind {
                "default" => {
                    keys(ctor, &["kind"])?;
                    Ctor::Default
                }
                "angle" | "degrees" => {
                    keys(ctor, &["kind", "bits"])?;
                    let d = double(get_field(ctor, "bits")?)?;
                    if kind == "angle" {
                        Ctor::Angle(d)
                    } else {
                        Ctor::Degrees(d)
                    }
                }
                _ => return Err("unknown constructor".into()),
            };
            enum S {
                Type,
                Value,
                Set(f64),
            }
            let mut program = Vec::new();
            for s in steps(get_field(v, "steps")?)? {
                let (o, op) = step_object(s)?;
                program.push(match op {
                    "get_type" => {
                        keys(o, &["do"])?;
                        S::Type
                    }
                    "value" => {
                        keys(o, &["do"])?;
                        S::Value
                    }
                    "set" => {
                        keys(o, &["do", "value"])?;
                        S::Set(double(get_field(o, "value")?)?)
                    }
                    _ => return Err("unknown step".into()),
                });
            }
            if fixture && matches!(c, Ctor::Degrees(_)) {
                return Err("no fixture for this constructor".into());
            }
            let mut data = match (fixture, c) {
                (true, Ctor::Default) => EdaAngleVariantData::from_fixture(EdaAngle::degrees(0.0)),
                (true, Ctor::Angle(d)) => EdaAngleVariantData::from_fixture(EdaAngle::degrees(d)),
                (_, Ctor::Default) => EdaAngleVariantData::new()?,
                (_, Ctor::Angle(d)) => EdaAngleVariantData::from_angle(EdaAngle::degrees(d))?,
                (_, Ctor::Degrees(d)) => EdaAngleVariantData::from_degrees(d)?,
            };
            let state = bits(data.angle().as_degrees());
            let mut results = Vec::new();
            for step in &program {
                results.push(match step {
                    S::Type => units_json(&data.get_type()?),
                    S::Value => bits(data.angle().as_degrees()),
                    S::Set(d) => {
                        data.set_angle(EdaAngle::degrees(*d));
                        Value::Null
                    }
                });
            }
            Ok(json!({"state": state, "results": results}))
        }
        _ => Err("unknown class".into()),
    }
}

// ---------------------------------------------------------------------------------------------
// type_cast.

fn cast_json(
    cast: &dyn Fn(Option<ObjectRef>) -> Result<Option<ObjectRef>, PropertiesError>,
    null: bool,
    base: u64,
    derived: u64,
) -> Result<Value, Error> {
    let input = if null {
        None
    } else {
        Some(ObjectRef(CAST_ADDRESS))
    };
    let out = cast(input)?;
    let delta = match (input, out) {
        (Some(ObjectRef(i)), Some(ObjectRef(o))) => json!(o as i64 - i as i64),
        _ => Value::Null,
    };
    Ok(
        json!({"null": out.is_none(), "delta": delta, "base_hash": hex16(base),
              "derived_hash": hex16(derived)}),
    )
}

fn type_cast_op(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "base", "const", "null"])?;
    let constant = boolean(get_field(v, "const")?)?;
    let null = boolean(get_field(v, "null")?)?;
    macro_rules! run_cast {
        ($b:ty) => {{
            let cast = TypeCast::<$b, Item>::new();
            let f = |p| {
                if constant {
                    cast.cast_const(p)
                } else {
                    cast.cast(p)
                }
            };
            cast_json(&f, null, cast.base_hash(), cast.derived_hash())
        }};
    }
    match text(v, "base")? {
        "item" => run_cast!(Item),
        "base_a" => run_cast!(BaseA),
        "base_b" => run_cast!(BaseB),
        _ => Err("unknown class".into()),
    }
}

// ---------------------------------------------------------------------------------------------
// Dispatch.

fn run(input: &Value) -> Result<Value, Error> {
    let v = object(input)?;
    let op = v
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected op string")?;
    match op {
        "type_name" => type_name(v),
        "choices" => choices_op(v),
        "any_convert" => any_convert(v),
        "enum_map" => enum_map_op(v),
        "property" => property_op(v),
        "variant_data" => variant_data_op(v),
        "type_cast" => type_cast_op(v),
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
    if unit != P001_UNIT {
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

/// `TYPE_HASH( PROPS_P001_ITEM )`, for the tests.
pub fn item_hash() -> u64 {
    type_hash::<Item>()
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
