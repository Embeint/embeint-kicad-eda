// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `common.application.pure.p001` (`common/dpi_scaling.cpp`,
//! `common/executable_names.cpp`, `common/locale_io.cpp`, `common/lseq.cpp`). It mirrors
//! `port/oracle/shims/common_pure_p001.cpp`: one operation per request, the same request
//! bounds, field checks in the same order and the same refusal messages.
//!
//! - `dpi_scaling`: one static `DPI_SCALING` limit, as the 16 lower-case hex digits of its
//!   IEEE bits.
//! - `executable_names`: the six constants of one configuration (`windows` is
//!   `__WINDOWS__` defined, `other` is not), each as its `wchar_t` units.
//! - `test_layers`: `LSEQ( layers ).TestLayers( rhs, lhs )`.
//! - `locale_io`: a sequence of `LOCALE_IO` constructions and destructions in one
//!   configuration (`setlocale` or `wxlocale`), from an injected initial state of the
//!   source's statics and `live` objects already constructed in that history; each
//!   destruction destroys the most recent live object, and one with none is refused. `setlocale` replies come from the request's script, in call order
//!   (`null` is a null result); `wxLocale` objects are numbered, 0 for an injected live
//!   object and from 1 for those the steps create. The reply lists every host call with
//!   its arguments, the statics after every step and the replies left unused.
//!
//! Byte strings (locale names) travel as lower-case hex so every byte is exact. A
//! `setlocale` reply or an injected user locale holding a NUL byte is refused: neither a C
//! string nor a `std::string` assigned from one can hold it. A null reply to the query
//! `setlocale( LC_NUMERIC, nullptr )` makes the constructor's `std::string` assignment
//! undefined, and the request is refused as `undefined locale_io operation`; a script too
//! short for the calls made is refused as `setlocale reply script exhausted`. After each
//! step the undefined refusal takes precedence.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use core::ffi::CStr;
use kicad_common::dpi_scaling;
use kicad_common::executable_names::{Executable, ExecutableConfig, ExecutableNames};
use kicad_common::layer_ids::PcbLayerId;
use kicad_common::locale_io::{
    LocaleCategory, LocaleIoConfig, LocaleIoError, LocaleIoGlobals, LocaleIoHost,
};
use kicad_common::lseq::Lseq;
use kicad_common::UNIT;
use serde_json::{json, Map, Value};
use std::collections::VecDeque;
use std::ffi::CString;

/// Request bounds, identical in the C++ adapter.
const MAX_LAYERS: usize = 4096;
const MAX_STEPS: usize = 64;
const MAX_REPLIES: usize = 64;
const MAX_TEXT_BYTES: usize = 4096;

const UNDEFINED: &str = "undefined locale_io operation";
const EXHAUSTED: &str = "setlocale reply script exhausted";

fn keys(v: &Map<String, Value>, fields: &[&str], what: &str) -> Result<(), String> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err(if what.is_empty() {
            "unexpected or missing field".into()
        } else {
            format!("unexpected or missing field: {what}")
        });
    }
    Ok(())
}
fn text<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a str, String> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}"))
}
fn get<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a Value, String> {
    v.get(name).ok_or_else(|| format!("missing: {name}"))
}
/// A JSON integer in `int` range (nlohmann's signed zero `-0` included).
fn read_int(v: &Value, name: &str) -> Result<i32, String> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| format!("integer out of range: {name}"))
}
/// A JSON integer in `unsigned int` range.
fn read_u32(v: &Value, name: &str) -> Result<u32, String> {
    v.as_u64()
        .or_else(|| v.as_i64().filter(|n| *n == 0).map(|_| 0))
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| format!("integer out of range: {name}"))
}
fn array<'a>(v: &'a Value, name: &str, max: usize) -> Result<&'a Vec<Value>, String> {
    let items = v
        .as_array()
        .ok_or_else(|| format!("expected array: {name}"))?;
    if items.len() > max {
        return Err(format!("too many entries: {name}"));
    }
    Ok(items)
}
/// Lower-case hex bytes, at most [`MAX_TEXT_BYTES`].
fn read_bytes(v: &Value, name: &str) -> Result<Vec<u8>, String> {
    let invalid = || format!("invalid hex: {name}");
    let s = v
        .as_str()
        .ok_or_else(|| format!("expected string: {name}"))?;
    if s.len() % 2 != 0
        || s.len() > 2 * MAX_TEXT_BYTES
        || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(invalid());
    }
    (0..s.len() / 2)
        .map(|i| {
            s.get(2 * i..2 * i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(invalid)
        })
        .collect()
}
/// A C string: hex bytes without NUL.
fn read_c_string(v: &Value, name: &str) -> Result<CString, String> {
    CString::new(read_bytes(v, name)?).map_err(|_| format!("NUL byte: {name}"))
}
fn hex(bytes: &[u8]) -> Value {
    Value::String(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
fn bits(value: f64) -> Value {
    json!(format!("{:016x}", value.to_bits()))
}

fn dpi(v: &Map<String, Value>) -> Result<Value, String> {
    keys(v, &["op", "function"], "")?;
    let value = match text(v, "function")? {
        "GetMaxScaleFactor" => dpi_scaling::get_max_scale_factor(),
        "GetMinScaleFactor" => dpi_scaling::get_min_scale_factor(),
        "GetDefaultScaleFactor" => dpi_scaling::get_default_scale_factor(),
        _ => return Err("unknown function".into()),
    };
    Ok(json!({ "value": bits(value) }))
}

fn executable_names(v: &Map<String, Value>) -> Result<Value, String> {
    keys(v, &["op", "config"], "")?;
    let config = match text(v, "config")? {
        "windows" => ExecutableConfig::Windows,
        "other" => ExecutableConfig::Other,
        _ => return Err("unknown configuration".into()),
    };
    let names = ExecutableNames::new(config).map_err(|e| format!("allocation refused: {e:?}"))?;
    let entries: Vec<Value> = Executable::ALL
        .iter()
        .map(|exe| json!({"symbol": exe.symbol(), "units": names.get(*exe).units()}))
        .collect();
    Ok(json!({ "names": entries }))
}

fn test_layers(v: &Map<String, Value>) -> Result<Value, String> {
    keys(v, &["op", "layers", "rhs", "lhs"], "")?;
    let layers = array(get(v, "layers")?, "layers", MAX_LAYERS)?
        .iter()
        .map(|layer| read_int(layer, "layers").map(PcbLayerId))
        .collect::<Result<Vec<_>, _>>()?;
    let rhs = PcbLayerId(read_int(get(v, "rhs")?, "rhs")?);
    let lhs = PcbLayerId(read_int(get(v, "lhs")?, "lhs")?);
    let seq = Lseq::from_layers(&layers).map_err(|_| "allocation refused".to_string())?;
    Ok(json!({ "value": seq.test_layers(rhs, lhs) }))
}

/// The scripted host: `setlocale` replies in order, numbered `wxLocale` objects, and a
/// record of every call.
struct Host {
    replies: VecDeque<Option<CString>>,
    exhausted: bool,
    next_id: u32,
    calls: Vec<Value>,
}

impl LocaleIoHost for Host {
    type WxLocale = u32;

    fn setlocale(&mut self, category: LocaleCategory, locale: Option<&CStr>) -> Option<CString> {
        let LocaleCategory::Numeric = category;
        let reply = match self.replies.pop_front() {
            Some(reply) => reply,
            None => {
                // The C++ adapter's wrapper answers an exhausted script with a non-null
                // empty name for a query and null otherwise, and refuses the request
                // after the step; this host does the same.
                self.exhausted = true;
                locale.is_none().then(CString::default)
            }
        };
        self.calls.push(json!({
            "fn": "setlocale",
            "category": "LC_NUMERIC",
            "locale": locale.map_or(Value::Null, |l| hex(l.to_bytes())),
            "reply": reply.as_ref().map_or(Value::Null, |r| hex(r.to_bytes())),
        }));
        reply
    }

    fn new_wx_locale(
        &mut self,
        name: &CStr,
        short_name: &CStr,
        locale: &CStr,
        load_default: bool,
    ) -> u32 {
        // wxString( const char* ) of an ASCII name: one unit per byte (wxConvLibc maps
        // ASCII to itself in every locale the reference supports).
        let units = |s: &CStr| -> Vec<i32> { s.to_bytes().iter().map(|b| i32::from(*b)).collect() };
        self.next_id += 1;
        self.calls.push(json!({
            "fn": "wxLocale",
            "id": self.next_id,
            "name": units(name),
            "short_name": units(short_name),
            "locale": units(locale),
            "load_default": load_default,
        }));
        self.next_id
    }

    fn delete_wx_locale(&mut self, locale: u32) {
        self.calls.push(json!({ "fn": "~wxLocale", "id": locale }));
    }
}

fn state(globals: &LocaleIoGlobals<u32>) -> Value {
    let mut state = json!({
        "count": globals.count,
        "user_locale": hex(globals.user_locale.as_bytes()),
    });
    if globals.config == LocaleIoConfig::WxLocale {
        state["wx_locale"] = globals.wx_locale.map_or(Value::Null, Value::from);
    }
    state
}

fn locale_io(v: &Map<String, Value>) -> Result<Value, String> {
    keys(
        v,
        &["op", "config", "state", "live", "replies", "steps"],
        "",
    )?;
    let config = match text(v, "config")? {
        "setlocale" => LocaleIoConfig::SetLocale,
        "wxlocale" => LocaleIoConfig::WxLocale,
        _ => return Err("unknown configuration".into()),
    };
    let initial = get(v, "state")?
        .as_object()
        .ok_or_else(|| "expected object: state".to_string())?;
    let mut globals = LocaleIoGlobals::<u32>::new(config);
    if config == LocaleIoConfig::WxLocale {
        keys(initial, &["count", "user_locale", "wx_locale"], "state")?;
    } else {
        keys(initial, &["count", "user_locale"], "state")?;
    }
    globals.count = read_u32(get(initial, "count")?, "state.count")?;
    globals.user_locale = read_c_string(get(initial, "user_locale")?, "state.user_locale")?;
    if config == LocaleIoConfig::WxLocale {
        let live = get(initial, "wx_locale")?
            .as_bool()
            .ok_or_else(|| "expected boolean: state.wx_locale".to_string())?;
        globals.wx_locale = live.then_some(0);
    }
    let live = read_u32(get(v, "live")?, "live")
        .ok()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n <= MAX_STEPS)
        .ok_or_else(|| "integer out of range: live".to_string())?;
    let replies = array(get(v, "replies")?, "replies", MAX_REPLIES)?
        .iter()
        .map(|reply| match reply {
            Value::Null => Ok(None),
            _ => read_c_string(reply, "replies").map(Some),
        })
        .collect::<Result<VecDeque<_>, _>>()?;
    let mut steps = Vec::new();
    for step in array(get(v, "steps")?, "steps", MAX_STEPS)? {
        steps.push(match step.as_str() {
            Some("construct") => true,
            Some("destruct") => false,
            _ => return Err("unknown step".into()),
        });
    }
    // Every destruction needs a live object: one of the injected history's or a construction's.
    let mut alive = live;
    for construct in &steps {
        if *construct {
            alive += 1;
        } else {
            alive = alive
                .checked_sub(1)
                .ok_or_else(|| "no live LOCALE_IO object".to_string())?;
        }
    }

    let mut host = Host {
        replies,
        exhausted: false,
        next_id: 0,
        calls: Vec::new(),
    };
    let mut states = Vec::new();
    for construct in steps {
        if construct {
            if let Err(LocaleIoError::NullLocaleName) = globals.construct(&mut host) {
                return Err(UNDEFINED.into());
            }
        } else {
            globals.destruct(&mut host);
        }
        if host.exhausted {
            return Err(EXHAUSTED.into());
        }
        states.push(state(&globals));
    }
    Ok(json!({
        "calls": host.calls,
        "states": states,
        "unused_replies": host.replies.len(),
    }))
}

fn run(input: &Value) -> Result<Value, String> {
    let v = input
        .as_object()
        .ok_or_else(|| "expected object".to_string())?;
    match text(v, "op")? {
        "dpi_scaling" => dpi(v),
        "executable_names" => executable_names(v),
        "test_layers" => test_layers(v),
        "locale_io" => locale_io(v),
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
        .is_some_and(|o| keys(o, &["unit", "case", "input"], "").is_ok());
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
        Err(message) => failure(unit, case, "invalid_input", &message),
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
