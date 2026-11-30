// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.io.generated.ui.p001` (the `io_base.h` inline bodies). It mirrors
//! `port/oracle/shims/include_io_p001.cpp`: the same requests, validation order and messages,
//! and the same "undefined io operation" refusal for a call through a null `IO_BASE*`.
//!
//! Requests (`input` objects):
//!
//! - `{"op": "file_desc", "args": ARGS}`: `IO_FILE_DESC` built from two to six positional
//!   constructor arguments (description units, file extensions, extensions in folder,
//!   `is_file`, `can_read`, `can_write`); omitted trailing arguments take the header defaults.
//! - `{"op": "file_desc_default"}`: `IO_FILE_DESC()`.
//! - `{"op": "plugin", "name": UNITS, "library_desc": ARGS, "calls": [CALL...]}`: a plugin
//!   that overrides only `GetLibraryDesc` (a copy of the descriptor built from `ARGS`),
//!   constructed with `IO_BASE( name )`, then each call through the trait object, with the
//!   protected members after each.
//! - `{"op": "null_plugin", "call": CALL}`: the call through a null `IO_BASE*` (refused).
//!
//! Texts are arrays of signed 32-bit `wchar_t` units, `std::string`s lower-case hex of their
//! bytes, host pointers `null` or handles 0 to 3. See `AUDIT.md`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_io::io_base::{
    FileDescOptions, IoBase, IoBaseState, IoFileDesc, ProgressReporterHandle, ReporterHandle,
    StdString, WindowHandle,
};
use kicad_io::{IoError, UNIT};
use kicad_map_helpers::wx_string::{WChar, WxString};
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined io operation";
const MAX_UNITS: usize = 4096;
const MAX_STRINGS: usize = 64;
const MAX_BYTES: usize = 256;
const MAX_CALLS: usize = 64;
const HANDLES: i64 = 4;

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

impl From<IoError> for Error {
    fn from(e: IoError) -> Self {
        match e {
            IoError::Alloc { upstream } => Self::Invalid(format!("allocation refused: {upstream}")),
            IoError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}

type Result<T> = core::result::Result<T, Error>;

// Decoding ---------------------------------------------------------------------------------------

/// An object with exactly the given fields.
fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}

fn text<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a str> {
    Ok(v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}"))?)
}

fn field<'a>(v: &'a Value, name: &str) -> Result<&'a Value> {
    Ok(v.get(name).ok_or("unexpected or missing field")?)
}

fn boolean(v: &Value, name: &str) -> Result<bool> {
    Ok(v.as_bool()
        .ok_or_else(|| format!("expected bool: {name}"))?)
}

/// A JSON integer token within `[min, max]`, else `message`.
fn integer(v: &Value, min: i64, max: i64, message: &str) -> Result<i64> {
    let value = v
        .as_number()
        .and_then(serde_json::Number::as_i64)
        .filter(|n| (min..=max).contains(n));
    Ok(value.ok_or(message)?)
}

fn units(v: &Value, name: &str) -> Result<Vec<WChar>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_UNITS)
        .ok_or_else(|| format!("expected units: {name}"))?;
    let message = format!("integer out of range: {name}");
    items
        .iter()
        .map(|unit| {
            integer(unit, i64::from(i32::MIN), i64::from(i32::MAX), &message).map(|n| n as WChar)
        })
        .collect()
}

fn wx_text(units: &[WChar]) -> Result<WxString> {
    WxString::from_units(units).map_err(|_| Error::Invalid("string allocation refused".into()))
}

fn units_json(text: &WxString) -> Value {
    Value::Array(text.units().iter().map(|&u| json!(u)).collect())
}

fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

/// A `std::string` as lower-case hex of its bytes.
fn bytes(v: &Value, name: &str) -> Result<StdString> {
    let invalid = || Error::Invalid(format!("invalid hex: {name}"));
    let hex = v.as_str().ok_or_else(invalid)?.as_bytes();
    if hex.len() % 2 != 0 || hex.len() > 2 * MAX_BYTES {
        return Err(invalid());
    }
    hex.chunks_exact(2)
        .map(|pair| match pair {
            [high, low] => match (hex_digit(*high), hex_digit(*low)) {
                (Some(high), Some(low)) => Ok(high * 16 + low),
                _ => Err(invalid()),
            },
            _ => Err(invalid()),
        })
        .collect()
}

fn strings(v: &Value, name: &str) -> Result<Vec<StdString>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_STRINGS)
        .ok_or_else(|| format!("expected strings: {name}"))?;
    items.iter().map(|item| bytes(item, name)).collect()
}

fn strings_json(strings: &[StdString]) -> Value {
    Value::Array(
        strings
            .iter()
            .map(|s| Value::String(s.iter().map(|b| format!("{b:02x}")).collect()))
            .collect(),
    )
}

/// The constructor arguments of one `IO_FILE_DESC`, two to six of them, in order.
struct DescArgs {
    count: usize,
    description: Vec<WChar>,
    file_extensions: Vec<StdString>,
    exts_in_folder: Vec<StdString>,
    is_file: bool,
    can_read: bool,
    can_write: bool,
}

fn args(v: &Value) -> Result<DescArgs> {
    let items = v
        .as_array()
        .filter(|a| (2..=6).contains(&a.len()))
        .ok_or("expected 2 to 6 constructor arguments")?;
    let at = |i: usize| items.get(i).ok_or("expected 2 to 6 constructor arguments");
    let count = items.len();
    let mut args = DescArgs {
        count,
        description: units(at(0)?, "description")?,
        file_extensions: strings(at(1)?, "file_extensions")?,
        exts_in_folder: Vec::new(),
        is_file: false,
        can_read: false,
        can_write: false,
    };
    if count > 2 {
        args.exts_in_folder = strings(at(2)?, "extensions_in_dir")?;
    }
    if count > 3 {
        args.is_file = boolean(at(3)?, "is_file")?;
    }
    if count > 4 {
        args.can_read = boolean(at(4)?, "can_read")?;
    }
    if count > 5 {
        args.can_write = boolean(at(5)?, "can_write")?;
    }
    Ok(args)
}

/// The constructor with exactly the supplied arguments; the rest take the header defaults.
fn make_desc(args: &DescArgs) -> Result<IoFileDesc> {
    let description = wx_text(&args.description)?;
    let defaults = FileDescOptions::DEFAULT;
    let options = FileDescOptions {
        extensions_in_dir: if args.count > 2 {
            &args.exts_in_folder
        } else {
            defaults.extensions_in_dir
        },
        is_file: if args.count > 3 {
            args.is_file
        } else {
            defaults.is_file
        },
        can_read: if args.count > 4 {
            args.can_read
        } else {
            defaults.can_read
        },
        can_write: if args.count > 5 {
            args.can_write
        } else {
            defaults.can_write
        },
    };
    if args.count == 2 {
        return Ok(IoFileDesc::new(&description, &args.file_extensions)?);
    }
    Ok(IoFileDesc::with_options(
        &description,
        &args.file_extensions,
        options,
    )?)
}

fn desc_json(desc: &IoFileDesc) -> Value {
    json!({
        "description": units_json(&desc.description),
        "file_extensions": strings_json(&desc.file_extensions),
        "extensions_in_dir": strings_json(&desc.extensions_in_dir),
        "is_file": desc.is_file,
        "can_read": desc.can_read,
        "can_write": desc.can_write,
        "bool": desc.as_bool(),
    })
}

/// `null` (`None`) or a handle 0 to 3.
fn handle(v: &Value, name: &str) -> Result<Option<u64>> {
    if v.is_null() {
        return Ok(None);
    }
    let index = integer(v, 0, HANDLES - 1, &format!("expected handle: {name}"))?;
    Ok(Some(index.unsigned_abs()))
}

fn handle_json(handle: Option<u64>) -> Value {
    handle.map_or(Value::Null, |h| json!(h))
}

// Plugins ----------------------------------------------------------------------------------------

/// A plugin whose type keeps every default of [`IoBase`] but the required
/// `get_library_desc`, which returns a copy of its descriptor.
struct ShimIo {
    base: IoBaseState,
    desc: IoFileDesc,
}

impl IoBase for ShimIo {
    fn io_base(&self) -> &IoBaseState {
        &self.base
    }
    fn io_base_mut(&mut self) -> &mut IoBaseState {
        &mut self.base
    }
    fn get_library_desc(&self) -> core::result::Result<IoFileDesc, IoError> {
        self.desc.try_clone()
    }
}

fn state(io: &ShimIo) -> Value {
    json!({
        "name": units_json(&io.base.name),
        "reporter": handle_json(io.base.reporter.map(|h| h.0)),
        "progress_reporter": handle_json(io.base.progress_reporter.map(|h| h.0)),
    })
}

enum Call {
    GetName,
    IsPcbIo,
    GetLibraryFileDesc,
    CancelLoad,
    ResumeLoad,
    UsesOtherLibraries,
    LeakCacheAtExit,
    StopBackgroundRefresh,
    SupportsConfigurationDialog,
    SetReporter(Option<u64>),
    SetProgressReporter(Option<u64>),
    CreateConfigurationDialog(Option<u64>, Vec<WChar>),
}

impl Call {
    fn name(&self) -> &'static str {
        match self {
            Self::GetName => "get_name",
            Self::IsPcbIo => "is_pcb_io",
            Self::GetLibraryFileDesc => "get_library_file_desc",
            Self::CancelLoad => "cancel_load",
            Self::ResumeLoad => "resume_load",
            Self::UsesOtherLibraries => "uses_other_libraries",
            Self::LeakCacheAtExit => "leak_cache_at_exit",
            Self::StopBackgroundRefresh => "stop_background_refresh",
            Self::SupportsConfigurationDialog => "supports_configuration_dialog",
            Self::SetReporter(_) => "set_reporter",
            Self::SetProgressReporter(_) => "set_progress_reporter",
            Self::CreateConfigurationDialog(..) => "create_configuration_dialog",
        }
    }
}

fn call(v: &Value) -> Result<Call> {
    let o = v.as_object().ok_or("expected object")?;
    let name = text(o, "call")?;
    let plain = match name {
        "get_name" => Some(Call::GetName),
        "is_pcb_io" => Some(Call::IsPcbIo),
        "get_library_file_desc" => Some(Call::GetLibraryFileDesc),
        "cancel_load" => Some(Call::CancelLoad),
        "resume_load" => Some(Call::ResumeLoad),
        "uses_other_libraries" => Some(Call::UsesOtherLibraries),
        "leak_cache_at_exit" => Some(Call::LeakCacheAtExit),
        "stop_background_refresh" => Some(Call::StopBackgroundRefresh),
        "supports_configuration_dialog" => Some(Call::SupportsConfigurationDialog),
        _ => None,
    };
    if let Some(plain) = plain {
        keys(v, &["call"])?;
        return Ok(plain);
    }
    match name {
        "set_reporter" | "set_progress_reporter" => {
            keys(v, &["call", "reporter"])?;
            let h = handle(field(v, "reporter")?, "reporter")?;
            Ok(if name == "set_reporter" {
                Call::SetReporter(h)
            } else {
                Call::SetProgressReporter(h)
            })
        }
        "create_configuration_dialog" => {
            keys(v, &["call", "parent", "library_path"])?;
            let parent = handle(field(v, "parent")?, "parent")?;
            let path = units(field(v, "library_path")?, "library_path")?;
            Ok(Call::CreateConfigurationDialog(parent, path))
        }
        _ => Err("unknown call".into()),
    }
}

fn calls(v: &Value) -> Result<Vec<Call>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or("expected calls")?;
    items.iter().map(call).collect()
}

/// One scripted call through the trait object; returns its observable value.
fn invoke(io: &mut dyn IoBase, call: &Call) -> Result<Value> {
    Ok(match call {
        Call::GetName => units_json(io.get_name()),
        Call::IsPcbIo => json!(io.is_pcb_io()),
        Call::SetReporter(h) => {
            io.set_reporter(h.map(ReporterHandle));
            Value::Null
        }
        Call::SetProgressReporter(h) => {
            io.set_progress_reporter(h.map(ProgressReporterHandle));
            Value::Null
        }
        Call::GetLibraryFileDesc => desc_json(&io.get_library_file_desc()?),
        Call::CancelLoad => {
            io.cancel_load();
            Value::Null
        }
        Call::ResumeLoad => {
            io.resume_load();
            Value::Null
        }
        Call::UsesOtherLibraries => json!(io.uses_other_libraries()),
        Call::LeakCacheAtExit => {
            io.leak_cache_at_exit();
            Value::Null
        }
        Call::StopBackgroundRefresh => {
            io.stop_background_refresh();
            Value::Null
        }
        Call::SupportsConfigurationDialog => json!(io.supports_configuration_dialog()),
        Call::CreateConfigurationDialog(parent, path) => {
            let path = wx_text(path)?;
            let dialog = io.create_configuration_dialog(parent.map(WindowHandle), &path);
            json!({"dialog": if dialog.is_some() { json!("non-null") } else { Value::Null }})
        }
    })
}

fn run(v: &Value) -> Result<Value> {
    let o = v.as_object().ok_or("expected object")?;
    let op = text(o, "op")?;
    match op {
        "file_desc" => {
            keys(v, &["op", "args"])?;
            let args = args(field(v, "args")?)?;
            Ok(json!({"desc": desc_json(&make_desc(&args)?)}))
        }
        "file_desc_default" => {
            keys(v, &["op"])?;
            Ok(json!({"desc": desc_json(&IoFileDesc::empty())}))
        }
        "plugin" => {
            keys(v, &["op", "name", "library_desc", "calls"])?;
            let name = units(field(v, "name")?, "name")?;
            let desc = args(field(v, "library_desc")?)?;
            let calls = calls(field(v, "calls")?)?;
            let name = wx_text(&name)?;
            let mut plugin = ShimIo {
                base: IoBaseState::new(&name)?,
                desc: make_desc(&desc)?,
            };
            let initial = state(&plugin);
            let mut replies = Vec::new();
            for call in &calls {
                let value = invoke(&mut plugin, call)?;
                replies.push(json!({"call": call.name(), "value": value, "state": state(&plugin)}));
            }
            Ok(json!({"initial": initial, "calls": replies}))
        }
        "null_plugin" => {
            // Every IO_BASE member reached through a null IO_BASE* is undefined, the
            // non-virtual GetName (which reads m_name) included. Rust has no null plugin; the
            // request is decoded and refused as the reference adapter refuses it.
            keys(v, &["op", "call"])?;
            call(field(v, "call")?)?;
            Err(UNDEFINED.into())
        }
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
    if keys(&request, &["unit", "case", "input"]).is_err()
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
