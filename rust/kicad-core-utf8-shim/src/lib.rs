// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.core.application.ui.p001`: every body of `libs/core/utf8.cpp`
//! (`kicad_core::utf8_source` and `kicad_core_utf8`). It mirrors
//! `port/oracle/shims/core_utf8_p001.cpp` request for request: the same fields, the same order of
//! checks and refusal messages, the same reply values.
//!
//! The wx assertion handler defaults to the production callee, a typed `unported` deferral naming
//! this unit (the unit is partial: `wxOnAssert` is unported). `--assert-host=returning` supplies a
//! handler that records each call and returns, as wx 3.2's default handler does in the reference
//! process (no `wxApp`), so each continuation is compared: diagnostic evidence only.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use std::ffi::CStr;

use kicad_core::ui_header::{UiHeaderError, WxAssert};
use kicad_core::utf8::Utf8;
use kicad_core_utf8::{deferred_assert, insert, is_utf8, Utf8Wx};
use kicad_map_helpers::wx_string::{WChar, WxString};
use kicad_wx_stl_compat::ostream::{
    BadAlloc, CallContext, InsertError, IoState, OStream, StreamBuf, StreamHost,
};
use serde_json::{json, Map, Value};

/// This unit.
pub const UNIT: &str = kicad_core_utf8::UNIT;

/// The harness's bounds, as the C++ adapter's.
const MAX_ITEMS: usize = 4096;
const MAX_WIDTH: i128 = 4096;
const MAX_CAPACITY: i128 = 4096;
/// The adapter's initial `unsigned result`, which `uni_forward` never stores.
const UNSTORED: u32 = u32::MAX;

/// Shim options.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// The `wxOnAssert` callee.
    pub assert_host: AssertHost,
}

/// Which `wxOnAssert` callee the shim supplies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssertHost {
    /// The production callee: a typed `unported` deferral naming this unit.
    #[default]
    Deferred,
    /// A handler that records the call's arguments and returns, as wx 3.2's default handler
    /// does without a `wxApp`: the C++ continuation follows. Diagnostic comparison only.
    Returning,
}

/// Why a request did not produce a result.
#[derive(Debug)]
enum Error {
    /// A malformed request or a harness limit (`invalid_input`).
    Invalid(String),
    /// A deferral.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

type Res<T> = Result<T, Error>;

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
            UiHeaderError::IterationLimit { upstream, .. } => {
                Self::Invalid(format!("harness limit: {upstream}"))
            }
            UiHeaderError::Unspecified { reason, .. } => {
                Self::Invalid(format!("harness limit: {reason} is unspecified"))
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Request readers, with the C++ adapter's messages.

fn keys<'a>(v: &'a Value, fields: &[&str]) -> Res<&'a Map<String, Value>> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(o)
}

fn read_text<'a>(v: &'a Value, name: &str) -> Res<&'a str> {
    v.as_object()
        .and_then(|o| o.get(name))
        .and_then(Value::as_str)
        .ok_or_else(|| Error::Invalid(format!("expected string: {name}")))
}

fn field<'a>(v: &'a Value, name: &str) -> Res<&'a Value> {
    v.as_object()
        .and_then(|o| o.get(name))
        .ok_or_else(|| "unexpected or missing field".into())
}

fn read_bool(v: &Value, name: &str) -> Res<bool> {
    field(v, name)?
        .as_bool()
        .ok_or_else(|| Error::Invalid(format!("expected boolean: {name}")))
}

/// A JSON integer within `[min, max]` (nlohmann's `is_number_integer`).
fn integer(value: &Value, min: i128, max: i128, name: &str) -> Res<i128> {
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

fn narrow<T: TryFrom<i128>>(v: i128, name: &str) -> Res<T> {
    T::try_from(v).map_err(|_| Error::Invalid(format!("integer out of range: {name}")))
}

fn read_hex(value: &Value, name: &str) -> Res<Vec<u8>> {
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

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn read_array<'a>(value: &'a Value, name: &str) -> Res<&'a Vec<Value>> {
    value
        .as_array()
        .filter(|a| a.len() <= MAX_ITEMS)
        .ok_or_else(|| Error::Invalid(format!("expected array: {name}")))
}

fn read_units(value: &Value) -> Res<Vec<WChar>> {
    read_array(value, "units")?
        .iter()
        .map(|u| {
            narrow(
                integer(u, i32::MIN.into(), i32::MAX.into(), "units")?,
                "units",
            )
        })
        .collect()
}

fn wx_string(units: &[WChar]) -> Res<WxString> {
    WxString::from_units(units).map_err(|_| "allocation failed: wxString".into())
}

fn utf8_of(bytes: &[u8]) -> Res<Utf8> {
    Ok(Utf8::from_string(bytes)?)
}

// ---------------------------------------------------------------------------------------------
// wxOnAssert.

/// The assertion host of one request: its recorded calls and the callee it supplies.
struct Assertions {
    host: AssertHost,
    calls: Vec<Value>,
}

impl Assertions {
    fn on_assert(&mut self, at: &WxAssert) -> Result<(), UiHeaderError> {
        match self.host {
            AssertHost::Deferred => deferred_assert(at),
            AssertHost::Returning => {
                self.calls.push(json!({"file": at.header, "line": at.line,
                    "function": at.function, "condition": at.condition, "message": at.message}));
                Ok(())
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Streams.

/// The adapter's `SINK`, or no buffer at all (`std::ostream( nullptr )`).
struct Sink(Option<StreamBuf>);

impl StreamHost for Sink {
    type Exception = BadAlloc;

    fn has_rdbuf(&self) -> bool {
        self.0.is_some()
    }
    fn overflow(&mut self, byte: u8) -> Result<bool, BadAlloc> {
        match &mut self.0 {
            Some(buffer) => buffer.overflow(byte),
            None => Ok(false),
        }
    }
    fn sync(&mut self) -> Result<i32, BadAlloc> {
        match &mut self.0 {
            Some(buffer) => buffer.sync(),
            None => Ok(0),
        }
    }
    fn capacity_left(&self) -> Option<usize> {
        match &self.0 {
            Some(buffer) => buffer.capacity_left(),
            None => Some(0),
        }
    }
}

fn state(v: &Value) -> Res<IoState> {
    keys(v, &["bad", "eof", "fail"])?;
    Ok(IoState {
        bad: read_bool(v, "bad")?,
        eof: read_bool(v, "eof")?,
        fail: read_bool(v, "fail")?,
    })
}

fn state_json(s: IoState) -> Value {
    json!({"bad": s.bad, "eof": s.eof, "fail": s.fail})
}

fn stream(input: &Value) -> Res<Value> {
    keys(input, &["op", "bytes", "stream"])?;
    let text = utf8_of(&read_hex(field(input, "bytes")?, "bytes")?)?;
    let spec = field(input, "stream")?;
    keys(
        spec,
        &["state", "exceptions", "flags", "width", "fill", "buffer"],
    )?;
    let initial = state(field(spec, "state")?)?;
    let mask = state(field(spec, "exceptions")?)?;
    let list = field(spec, "flags")?
        .as_array()
        .filter(|a| a.len() <= 3)
        .ok_or("expected flags")?;
    let mut flags = [false; 3];
    for flag in list {
        let index = match flag.as_str() {
            Some("left") => 0,
            Some("right") => 1,
            Some("internal") => 2,
            _ => return Err("expected flags".into()),
        };
        let slot = flags.get_mut(index).ok_or("expected flags")?;
        if *slot {
            return Err("expected flags".into());
        }
        *slot = true;
    }
    let [left, right, internal] = flags;
    let width: i64 = narrow(
        integer(field(spec, "width")?, -MAX_WIDTH, MAX_WIDTH, "width")?,
        "width",
    )?;
    let fill: u8 = narrow(integer(field(spec, "fill")?, 0, 255, "fill")?, "fill")?;
    let buffer = field(spec, "buffer")?;
    let mut capacity = None;
    if !buffer.is_null() {
        keys(buffer, &["capacity"])?;
        let c = field(buffer, "capacity")?;
        if !c.is_null() {
            capacity = Some(narrow::<usize>(
                integer(c, 0, MAX_CAPACITY, "capacity")?,
                "capacity",
            )?);
        }
    }
    let sink = if buffer.is_null() {
        Sink(None)
    } else {
        Sink(Some(
            StreamBuf::new(capacity, false).map_err(|_| "stream buffer refused")?,
        ))
    };
    let mut out = OStream::new(sink);
    out.flags.left = left;
    out.flags.right = right;
    out.flags.internal = internal;
    out.width = width;
    out.fill = fill;
    // The mask is still empty, so clear() cannot throw.
    let _ = out.clear(initial);
    let setup_threw = out.set_exceptions(mask).is_err();
    let outcome = match insert(&mut out, &text, CallContext::NORMAL) {
        Ok(_) => "returned",
        Err(InsertError::Failure) => "failure",
        Err(other) => return Err(format!("unexpected stream outcome: {other:?}").into()),
    };
    let bytes = match &out.host().0 {
        Some(buffer) => hex_bytes(buffer.bytes()),
        None => String::new(),
    };
    Ok(json!({
        "bytes": bytes,
        "state": state_json(out.rdstate()),
        "width": out.width,
        "outcome": outcome,
        "setup_threw": setup_threw,
        // operator<< returns aStream; the adapter compares the returned reference only when the
        // insertion returns (a propagated failure leaves its flag false).
        "self": outcome == "returned",
    }))
}

fn evaluate(op: &str, input: &Value, host: &mut Assertions) -> Res<Value> {
    let mut on_assert = |at: &WxAssert| host.on_assert(at);
    Ok(match op {
        "uni_forward" => {
            keys(input, &["op", "bytes", "result"])?;
            let mut bytes = read_hex(field(input, "bytes")?, "bytes")?;
            let want = read_bool(input, "result")?;
            // std::string::c_str(): the bytes and their terminator.
            bytes.push(0);
            let (count, result) = if want {
                Utf8::uni_forward(&bytes, Some(&mut on_assert))?
            } else {
                Utf8::uni_forward(&bytes, None)?
            };
            let result = if want {
                json!(result.unwrap_or(UNSTORED))
            } else {
                Value::Null
            };
            json!({"count": count, "result": result})
        }
        "is_utf8" => {
            keys(input, &["op", "bytes"])?;
            let bytes = read_hex(field(input, "bytes")?, "bytes")?;
            // IsUTF8( bytes.c_str() ): the C string up to the first NUL.
            let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
            let mut c_string = bytes.get(..end).unwrap_or_default().to_vec();
            c_string.push(0);
            let c_str = CStr::from_bytes_with_nul(&c_string).map_err(|_| "invalid C string")?;
            json!({"value": is_utf8(c_str)?})
        }
        "from_wxstring" | "from_wchar" => {
            keys(input, &["op", "units"])?;
            let units = read_units(field(input, "units")?)?;
            let made = if op == "from_wxstring" {
                Utf8::from_wx_string(&wx_string(&units)?, &mut on_assert)?
            } else {
                Utf8::from_wchar(&units, &mut on_assert)?
            };
            json!({"bytes": hex_bytes(made.as_string())})
        }
        "assign_wxstring" => {
            keys(input, &["op", "initial", "units"])?;
            let mut text = utf8_of(&read_hex(field(input, "initial")?, "initial")?)?;
            let units = read_units(field(input, "units")?)?;
            let value = wx_string(&units)?;
            text.assign_wx_string(&value, &mut on_assert)?;
            // operator= returns *this.
            json!({"bytes": hex_bytes(text.as_string()), "self": true})
        }
        "append_unicode" => {
            keys(input, &["op", "initial", "ws"])?;
            let mut text = utf8_of(&read_hex(field(input, "initial")?, "initial")?)?;
            let ws = read_array(field(input, "ws")?, "ws")?
                .iter()
                .map(|w| narrow::<u32>(integer(w, 0, u32::MAX.into(), "ws")?, "ws"))
                .collect::<Res<Vec<_>>>()?;
            for w in ws {
                text.append_unicode(w, &mut on_assert)?;
            }
            // operator+= returns *this.
            json!({"bytes": hex_bytes(text.as_string()), "self": true})
        }
        "wx_str" | "to_wxstring" => {
            keys(input, &["op", "bytes"])?;
            let text = utf8_of(&read_hex(field(input, "bytes")?, "bytes")?)?;
            let wide = if op == "wx_str" {
                text.wx_str()?
            } else {
                text.to_wx_string()?
            };
            json!({"units": wide.units()})
        }
        "stream" => stream(input)?,
        _ => return Err("unknown operation".into()),
    })
}

fn run(input: &Value, options: Options) -> Res<Value> {
    let op = read_text(input, "op")?;
    let mut host = Assertions {
        host: options.assert_host,
        calls: Vec::new(),
    };
    let mut result = evaluate(op, input, &mut host)?;
    if let Some(object) = result.as_object_mut() {
        object.insert("assertions".into(), Value::Array(host.calls));
    }
    Ok(result)
}

/// One request line to one reply value, with the default (production, deferred) `wxOnAssert`.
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
