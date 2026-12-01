// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.core.include.core.application.ui.p001`: the `kicad_algo.h`,
//! `multivector.h`, `raii.h`, `utf8.h` and `json_serializers.h` bodies of `kicad_core` and
//! `kicad_core_json`. It mirrors `port/oracle/shims/core_ui_headers_p001.cpp` request for request:
//! the same fields, the same order of checks and refusal messages, the same reply values.
//!
//! The production `wxOnAssert` is a typed `unported` deferral naming this unit (reached by
//! `within_wrapped_range` with a wrap that is not positive, `MULTIVECTOR::operator[]` with a type
//! out of range, `wxString::ToUTF8` with a code above U+10FFFF, and in the UTF8 scripts by the
//! genuine `utf8.cpp` bodies: `uni_forward` with a result on an invalid sequence and the strict
//! encoder of the wxString and wchar_t conversions); `--assert-host=returning` supplies a
//! recording handler that returns, as wx's default handler does in the reference process, so
//! each continuation is compared too. The members `utf8.cpp` defines are the accepted port of
//! `libs.core.application.ui.p001` (`kicad_core::utf8_source` and `kicad_core_utf8`).
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use std::cell::RefCell;
use std::rc::Rc;

use kicad_core::ui_header::{self, UiHeaderError, WxAssert, UI_HEADER_UNIT};
use serde_json::{json, Map, Value};

mod algo;
mod json_ops;
mod mv;
mod raii_ops;
mod utf8_ops;

/// This unit.
pub const UNIT: &str = UI_HEADER_UNIT;

/// The harness's bounds, as the C++ adapter's.
pub(crate) const MAX_ITEMS: usize = 4096;
pub(crate) const MAX_STEPS: usize = 4096;
pub(crate) const MAX_ID: i64 = 1 << 20;

/// Shim options.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// The `wxOnAssert` callee.
    pub assert_host: AssertHost,
}

/// Which `wxOnAssert` callee the shim supplies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssertHost {
    /// The production callee: a typed `unported` deferral.
    #[default]
    Deferred,
    /// A handler that records the call's arguments and returns, as wx 3.2's default handler does
    /// without a `wxApp`: the C++ continuation follows. Diagnostic comparison only.
    Returning,
}

/// Why a request did not produce a result.
#[derive(Debug)]
pub(crate) enum Error {
    /// A malformed request, a refused undefined input or a harness limit (`invalid_input`).
    Invalid(String),
    /// A deferral.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

pub(crate) type Res<T> = Result<T, Error>;

impl From<&str> for Error {
    fn from(v: &str) -> Self {
        Self::Invalid(v.into())
    }
}

impl From<String> for Error {
    fn from(v: String) -> Self {
        Self::Invalid(v)
    }
}

impl From<UiHeaderError> for Error {
    fn from(e: UiHeaderError) -> Self {
        match e {
            UiHeaderError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            UiHeaderError::Undefined { reason, .. } => {
                Self::Invalid(format!("undefined: {reason}"))
            }
            UiHeaderError::Alloc { upstream } => {
                Self::Invalid(format!("allocation failed: {upstream}"))
            }
            UiHeaderError::IterationLimit { .. } => {
                Self::Invalid("harness limit: a wrap loop exceeds 2^28 iterations".into())
            }
            UiHeaderError::Unspecified { reason, .. } => {
                Self::Invalid(format!("harness limit: {reason} is unspecified"))
            }
        }
    }
}

pub(crate) fn undefined<T>(why: &str) -> Res<T> {
    Err(Error::Invalid(format!("undefined: {why}")))
}

// ---------------------------------------------------------------------------------------------
// Request readers, with the C++ adapter's messages.

pub(crate) fn check_keys<'a>(v: &'a Value, fields: &[&str]) -> Res<&'a Map<String, Value>> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(o)
}

pub(crate) fn read_text<'a>(v: &'a Value, name: &str) -> Res<&'a str> {
    v.as_object()
        .and_then(|o| o.get(name))
        .and_then(Value::as_str)
        .ok_or_else(|| Error::Invalid(format!("expected string: {name}")))
}

pub(crate) fn field<'a>(v: &'a Value, name: &str) -> Res<&'a Value> {
    v.as_object()
        .and_then(|o| o.get(name))
        .ok_or_else(|| "unexpected or missing field".into())
}

pub(crate) fn read_bool(v: &Value, name: &str) -> Res<bool> {
    field(v, name)?
        .as_bool()
        .ok_or_else(|| Error::Invalid(format!("expected boolean: {name}")))
}

/// A JSON integer within `[min, max]` (nlohmann's `is_number_integer`).
pub(crate) fn integer_in(value: &Value, min: i128, max: i128, name: &str) -> Res<i128> {
    let number = value
        .as_i64()
        .map(i128::from)
        .or_else(|| value.as_u64().map(i128::from))
        .ok_or_else(|| Error::Invalid(format!("expected integer: {name}")))?;
    if number < min || number > max {
        return Err(Error::Invalid(format!("integer out of range: {name}")));
    }
    Ok(number)
}

pub(crate) fn read_int(v: &Value, name: &str, min: i128, max: i128) -> Res<i128> {
    integer_in(field(v, name)?, min, max, name)
}

pub(crate) fn read_i32(v: &Value, name: &str) -> Res<i32> {
    narrow(read_int(v, name, i32::MIN.into(), i32::MAX.into())?)
}

pub(crate) fn read_id(v: &Value, name: &str) -> Res<i64> {
    narrow(read_int(v, name, 0, MAX_ID.into())?)
}

pub(crate) fn narrow<T: TryFrom<i128>>(v: i128) -> Res<T> {
    T::try_from(v).map_err(|_| "integer out of range".into())
}

pub(crate) fn read_u64(value: &Value, name: &str) -> Res<u64> {
    value
        .as_u64()
        .ok_or_else(|| Error::Invalid(format!("expected unsigned integer: {name}")))
}

pub(crate) fn read_hex(value: &Value, name: &str) -> Res<Vec<u8>> {
    let text = value
        .as_str()
        .ok_or_else(|| Error::Invalid(format!("expected hex: {name}")))?;
    let invalid = || Error::Invalid(format!("invalid hex: {name}"));
    if text.len() % 2 != 0
        || !text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        || text.len() / 2 > MAX_ITEMS
    {
        return Err(invalid());
    }
    (0..text.len() / 2)
        .map(|i| {
            text.get(2 * i..2 * i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(invalid)
        })
        .collect()
}

pub(crate) fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn read_double(value: &Value, name: &str) -> Res<f64> {
    let text = value
        .as_str()
        .ok_or_else(|| Error::Invalid(format!("expected bits: {name}")))?;
    if text.len() != 16 || !text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(Error::Invalid(format!("invalid bits: {name}")));
    }
    u64::from_str_radix(text, 16)
        .map(f64::from_bits)
        .map_err(|_| Error::Invalid(format!("invalid bits: {name}")))
}

pub(crate) fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}

pub(crate) fn read_array<'a>(v: &'a Value, name: &str, max: usize) -> Res<&'a Vec<Value>> {
    field(v, name)?
        .as_array()
        .filter(|a| a.len() <= max)
        .ok_or_else(|| Error::Invalid(format!("expected array: {name}")))
}

pub(crate) fn read_ints<T: TryFrom<i128>>(
    v: &Value,
    name: &str,
    min: i128,
    max: i128,
) -> Res<Vec<T>> {
    read_array(v, name, MAX_ITEMS)?
        .iter()
        .map(|x| narrow(integer_in(x, min, max, name)?))
        .collect()
}

pub(crate) fn read_doubles(v: &Value, name: &str) -> Res<Vec<f64>> {
    read_array(v, name, MAX_ITEMS)?
        .iter()
        .map(|x| read_double(x, name))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// wxOnAssert.

/// The assertion host of one request: where recorded calls go, and which callee is supplied.
#[derive(Clone)]
pub(crate) struct Assertions {
    host: AssertHost,
    sink: Rc<RefCell<Vec<Value>>>,
}

impl Assertions {
    pub(crate) fn new(host: AssertHost, sink: Rc<RefCell<Vec<Value>>>) -> Self {
        Self { host, sink }
    }

    fn record(&self, file: &str, line: u32, function: &str, condition: &str, message: &str) {
        self.sink
            .borrow_mut()
            .push(json!(["assert", file, line, function, condition, message]));
    }

    /// `wxOnAssert` for the headers of `kicad_core` and the `utf8.cpp` bodies the UTF8 scripts
    /// call (whose assertions name `utf8.cpp` or `strconv.cpp`).
    pub(crate) fn on_assert(&self, at: &WxAssert) -> Result<(), UiHeaderError> {
        match self.host {
            AssertHost::Deferred => ui_header::deferred_assert(at),
            AssertHost::Returning => {
                self.record(at.header, at.line, at.function, at.condition, at.message);
                Ok(())
            }
        }
    }

    /// `wxOnAssert` for `wxString::ToUTF8` (`src/common/strconv.cpp`).
    pub(crate) fn on_font_assert(
        &self,
        at: &kicad_font::wx_conv::WxAssert,
    ) -> Result<(), kicad_font::FontError> {
        match self.host {
            AssertHost::Deferred => kicad_core_json::deferred_assert(at),
            AssertHost::Returning => {
                self.record(
                    "strconv.cpp",
                    at.line,
                    at.function,
                    at.condition,
                    at.message,
                );
                Ok(())
            }
        }
    }
}

fn run(input: &Value, options: Options) -> Res<Value> {
    let op = read_text(input, "op")?;
    let assertions = Rc::new(RefCell::new(Vec::new()));
    let host = Assertions::new(options.assert_host, assertions.clone());
    let mut result = match op {
        "multivector" => mv::run(input, options.assert_host)?,
        "utf8" => utf8_ops::run(input, &host)?,
        "run_on_pair" => algo::run_on_pair(input)?,
        "adjacent_pairs" | "for_all_pairs" => algo::pairs(input, op == "for_all_pairs")?,
        "contains" => algo::contains(input)?,
        "pair_contains" => algo::pair_contains(input)?,
        "within_wrapped_range" => algo::within_wrapped_range(input, &host)?,
        "remove_duplicates" | "remove_duplicates_by" => algo::remove_duplicates(input, op)?,
        "signbit" => algo::signbit(input)?,
        "longest_common_subset" => algo::longest_common_subset(input)?,
        "lexicographical_compare_three_way" => algo::lexicographical(input)?,
        "nuller" => raii_ops::nuller(input)?,
        "window_thawer" => raii_ops::window_thawer(input)?,
        "window_disabler" => raii_ops::window_disabler(input)?,
        "char_traits" | "wxstring_to_json" | "wxstring_from_json" | "optional_to_json"
        | "optional_from_json" => json_ops::run(op, input, &host)?,
        _ => return Err("unknown operation".into()),
    };
    let calls = assertions.borrow().clone();
    if let Some(object) = result.as_object_mut() {
        object.insert("assertions".into(), Value::Array(calls));
    }
    Ok(result)
}

/// One request line to one reply value, with the production (deferring) `wxOnAssert`.
pub fn dispatch(line: &str) -> Value {
    dispatch_with(line, Options::default())
}

/// One request line to one reply value, in the shared shim protocol.
pub fn dispatch_with(line: &str, options: Options) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"case": case, "error": {"kind": kind, "message": message}, "unit": unit});
    let request = match kicad_difftest::request::parse(line) {
        Ok(request) => request,
        Err(_) => {
            return failure(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            );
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
        .is_some_and(|o| o.len() == 3 && o.contains_key("input"));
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
    match run(&request["input"], options) {
        Ok(result) => json!({"case": case, "result": result, "unit": unit}),
        Err(Error::Invalid(message)) => failure(unit, case, "invalid_input", &message),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"case": case, "error": {"kind": "unported", "unit": owner, "upstream": upstream}, "unit": unit})
        }
    }
}

#[cfg(test)]
mod tests;
