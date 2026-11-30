// SPDX-License-Identifier: GPL-3.0-or-later
//! Operation decoding for the shim. Validation order and messages match the C++ adapter
//! exactly; only validation, conversion and calls into the port live here.

use kicad_kiplatform::policy::{
    get_policy_enum, FromPolicyUInt, PBool, PolicyCurlSslRevoke, PolicyPlatform, UnixPolicy,
};
use kicad_map_helpers::{WChar, WxString};
use serde_json::{json, Value};

use crate::host::{Int8Enum, RecordingPolicy};

/// Largest number of `wchar_t` units in one key.
pub const MAX_UNITS: usize = 4096;

/// The `T` names `GetPolicyEnum<T>` is instantiated with, as the C++ adapter's `VisitType`.
pub const TYPES: [&str; 11] = [
    "uint32_t",
    "int32_t",
    "uint16_t",
    "int16_t",
    "uint8_t",
    "int8_t",
    "uint64_t",
    "int64_t",
    "bool",
    "POLICY_CURL_SSL_REVOKE",
    "INT8_ENUM",
];

/// Why a request produced no result: a refused input (`invalid_input`) or a failure of the
/// adapter itself (`execution_error`, the C++ adapter's `std::logic_error`).
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Input(String),
    Execution(String),
}

pub type Result<T> = core::result::Result<T, Refusal>;

fn refuse<T>(message: impl Into<String>) -> Result<T> {
    Err(Refusal::Input(message.into()))
}

fn check_keys(input: &Value, fields: &[&str]) -> Result<()> {
    let ok = input.as_object().is_some_and(|object| {
        object.len() == fields.len() && fields.iter().all(|f| object.contains_key(*f))
    });
    if ok {
        Ok(())
    } else {
        refuse("unexpected or missing field")
    }
}

/// A member whose presence `check_keys` has established.
fn member<'a>(input: &'a Value, name: &str) -> Result<&'a Value> {
    input
        .get(name)
        .ok_or_else(|| Refusal::Input("unexpected or missing field".into()))
}

fn read_text<'a>(input: &'a Value, name: &str) -> Result<&'a str> {
    input
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| Refusal::Input(format!("expected string: {name}")))
}

/// Integer in `[min, max]`; like nlohmann, `-0` is a signed zero and accepted.
fn read_integer(value: &Value, name: &str, min: i64, max: i64) -> Result<i64> {
    let refused = || Refusal::Input(format!("integer out of range: {name}"));
    if let Some(number) = value.as_u64() {
        return i64::try_from(number)
            .ok()
            .filter(|n| *n <= max)
            .ok_or_else(refused);
    }
    value
        .as_i64()
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(refused)
}

fn read_units(value: &Value, name: &str) -> Result<Vec<WChar>> {
    let array = value
        .as_array()
        .ok_or_else(|| Refusal::Input(format!("expected array: {name}")))?;
    if array.len() > MAX_UNITS {
        return refuse(format!("too many entries: {name}"));
    }
    array
        .iter()
        .map(|unit| {
            read_integer(unit, name, i64::from(i32::MIN), i64::from(i32::MAX))
                .and_then(|n| WChar::try_from(n).map_err(|_| Refusal::Input(name.into())))
        })
        .collect()
}

fn read_type(input: &Value) -> Result<&str> {
    let name = read_text(input, "type")?;
    if TYPES.contains(&name) {
        Ok(name)
    } else {
        refuse("unknown type")
    }
}

/// The reply value of an `std::optional<T>`: null, a boolean, or the (underlying) integer.
trait Encode {
    fn encode(self) -> Value;
}

macro_rules! encode_integral {
    ($($t:ty),*) => {
        $(impl Encode for $t {
            fn encode(self) -> Value {
                Value::from(self)
            }
        })*
    };
}

encode_integral!(u8, i8, u16, i16, u32, i32, u64, i64);

impl Encode for bool {
    fn encode(self) -> Value {
        Value::Bool(self)
    }
}

impl Encode for PolicyCurlSslRevoke {
    fn encode(self) -> Value {
        Value::from(self.value())
    }
}

impl Encode for Int8Enum {
    fn encode(self) -> Value {
        Value::from(self.0)
    }
}

fn evaluate<T: FromPolicyUInt + Encode, P: PolicyPlatform>(
    platform: &mut P,
    key: &WxString,
) -> Value {
    get_policy_enum::<T, P>(platform, key).map_or(Value::Null, Encode::encode)
}

/// `Encode( GetPolicyEnum<T>( aKey ) )` for the `T` named `name` (one of [`TYPES`]).
fn get_policy_enum_named<P: PolicyPlatform>(
    name: &str,
    platform: &mut P,
    key: &WxString,
) -> Result<Value> {
    Ok(match name {
        "uint32_t" => evaluate::<u32, P>(platform, key),
        "int32_t" => evaluate::<i32, P>(platform, key),
        "uint16_t" => evaluate::<u16, P>(platform, key),
        "int16_t" => evaluate::<i16, P>(platform, key),
        "uint8_t" => evaluate::<u8, P>(platform, key),
        "int8_t" => evaluate::<i8, P>(platform, key),
        "uint64_t" => evaluate::<u64, P>(platform, key),
        "int64_t" => evaluate::<i64, P>(platform, key),
        "bool" => evaluate::<bool, P>(platform, key),
        "POLICY_CURL_SSL_REVOKE" => evaluate::<PolicyCurlSslRevoke, P>(platform, key),
        "INT8_ENUM" => evaluate::<Int8Enum, P>(platform, key),
        _ => return Err(Refusal::Execution("unknown type reached the call".into())),
    })
}

fn constants() -> Value {
    let values: Vec<Value> = PBool::ENUMERATORS
        .iter()
        .map(|(name, value)| json!([name, value.value()]))
        .collect();
    json!({"pbool": values})
}

fn genuine(input: &Value) -> Result<Value> {
    check_keys(input, &["op", "type", "key"])?;
    let name = read_type(input)?;
    let units = read_units(member(input, "key")?, "key")?;
    let key = WxString::from_units(&units).map_err(|e| Refusal::Execution(format!("{e:?}")))?;
    let value = get_policy_enum_named(name, &mut UnixPolicy, &key)?;
    Ok(json!({"key_length": key.len(), "value": value}))
}

fn probe(input: &Value) -> Result<Value> {
    check_keys(input, &["op", "type", "key", "stored"])?;
    let name = read_type(input)?;
    let units = read_units(member(input, "key")?, "key")?;
    let stored_value = member(input, "stored")?;
    let stored = if stored_value.is_null() {
        None
    } else {
        let number = read_integer(stored_value, "stored", 0, i64::from(u32::MAX))?;
        Some(
            u32::try_from(number)
                .map_err(|_| Refusal::Input("integer out of range: stored".into()))?,
        )
    };
    let key = WxString::from_units(&units).map_err(|e| Refusal::Execution(format!("{e:?}")))?;
    let mut host = RecordingPolicy::new(stored);
    let value = get_policy_enum_named(name, &mut host, &key)?;
    Ok(json!({"calls": host.calls, "key": host.key, "value": value}))
}

/// Run one request's `input`.
pub fn run(input: &Value) -> Result<Value> {
    match read_text(input, "op")? {
        "constants" => {
            check_keys(input, &["op"])?;
            Ok(constants())
        }
        "get_policy_enum" => genuine(input),
        "get_policy_enum_probe" => probe(input),
        _ => refuse("unknown operation"),
    }
}
