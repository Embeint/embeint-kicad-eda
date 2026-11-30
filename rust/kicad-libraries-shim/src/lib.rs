// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.libraries.application.thin.replacement.p001` (the
//! `library_table.h` inline bodies). It mirrors `port/oracle/shims/library_table_p001.cpp`: the
//! same requests, validation order and messages, and the same "undefined library table
//! operation" refusals.
//!
//! Requests (`input` objects):
//!
//! - `{"op": "error", "args": [UNITS] | [UNITS, UNITS]}`: `LIBRARY_ERROR( message )` or
//!   `LIBRARY_ERROR( message, details )`.
//! - `{"op": "table_ok"}`: `LIBRARY_TABLE_OK()`, as its `LIBRARY_ERROR` base.
//! - `{"op": "row", "calls": [ROW_CALL...]}`: a default-constructed `LIBRARY_TABLE_ROW`, then
//!   each call, with the row's state after each.
//! - `{"op": "table", "from_clipboard": BOOL, "buffer": UNITS, "scope": INT, "calls":
//!   [TABLE_CALL...]}`: `LIBRARY_TABLE( from_clipboard, buffer, scope )`, then each call. The
//!   constructor is out-of-line (unit `common.libraries.application.ui.p003`), so after decoding
//!   the whole request the port defers.
//!
//! Texts are arrays of signed 32-bit `wchar_t` units. See `AUDIT.md`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_libraries::library_table::{
    LibraryError, LibraryTable, LibraryTableOk, LibraryTableRow, LibraryTableScope,
};
use kicad_libraries::{LibraryTableError, UNIT};
use kicad_map_helpers::wx_string::{WChar, WxString};
use serde_json::{json, Map, Value};

const MAX_UNITS: usize = 4096;
const MAX_BUFFER: usize = 16384;
const MAX_CALLS: usize = 64;
const MAX_INDEX: i64 = 4095;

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

impl From<LibraryTableError> for Error {
    fn from(e: LibraryTableError) -> Self {
        match e {
            LibraryTableError::Alloc { upstream } => {
                Self::Invalid(format!("allocation refused: {upstream}"))
            }
            LibraryTableError::Unported { upstream, unit } => Self::Unported { upstream, unit },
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

fn int(v: &Value, name: &str) -> Result<i32> {
    let n = integer(
        v,
        i64::from(i32::MIN),
        i64::from(i32::MAX),
        &format!("expected int: {name}"),
    )?;
    Ok(i32::try_from(n).map_err(|_| format!("expected int: {name}"))?)
}

fn units_max(v: &Value, name: &str, max: usize) -> Result<Vec<WChar>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= max)
        .ok_or_else(|| format!("expected units: {name}"))?;
    let message = format!("integer out of range: {name}");
    items
        .iter()
        .map(|unit| {
            integer(unit, i64::from(i32::MIN), i64::from(i32::MAX), &message).map(|n| n as WChar)
        })
        .collect()
}

fn units(v: &Value, name: &str) -> Result<Vec<WChar>> {
    units_max(v, name, MAX_UNITS)
}

fn wx_text(units: &[WChar]) -> Result<WxString> {
    WxString::from_units(units).map_err(|_| Error::Invalid("string allocation refused".into()))
}

fn units_json(text: &WxString) -> Value {
    Value::Array(text.units().iter().map(|&u| json!(u)).collect())
}

fn error_json(error: &LibraryError) -> Value {
    json!({"message": units_json(&error.message), "details": units_json(&error.details)})
}

fn row_json(row: &LibraryTableRow) -> Value {
    json!({
        "nickname": units_json(row.nickname()),
        "uri": units_json(row.uri()),
        "type": units_json(row.type_()),
        "options": units_json(row.options()),
        "description": units_json(row.description()),
        "disabled": row.disabled(),
        "hidden": row.hidden(),
        "ok": row.is_ok(),
        "error_description": units_json(row.error_description()),
        "scope": row.scope().0,
    })
}

// Rows -------------------------------------------------------------------------------------------

/// The row setters taking a text.
#[derive(Clone, Copy)]
enum TextField {
    Nickname,
    Uri,
    Type,
    Options,
    Description,
    ErrorDescription,
}

/// The row getters and argument-free calls.
#[derive(Clone, Copy)]
enum Plain {
    Nickname,
    Uri,
    Type,
    Options,
    Description,
    ErrorDescription,
    Scope,
    Disabled,
    Hidden,
    IsOk,
    SetDisabledDefault,
    SetHiddenDefault,
    SetOkDefault,
    Copy,
}

/// The row setters taking a flag.
#[derive(Clone, Copy)]
enum Flag {
    Disabled,
    Hidden,
    Ok,
}

enum RowCall {
    Plain(Plain),
    SetText(TextField, Vec<WChar>),
    SetScope(i32),
    SetFlag(Flag, bool),
}

struct NamedRowCall {
    name: String,
    call: RowCall,
}

fn row_call(v: &Value) -> Result<NamedRowCall> {
    let o = v.as_object().ok_or("expected object")?;
    let name = text(o, "call")?;
    let plain = match name {
        "nickname" => Some(Plain::Nickname),
        "uri" => Some(Plain::Uri),
        "type" => Some(Plain::Type),
        "options" => Some(Plain::Options),
        "description" => Some(Plain::Description),
        "error_description" => Some(Plain::ErrorDescription),
        "scope" => Some(Plain::Scope),
        "disabled" => Some(Plain::Disabled),
        "hidden" => Some(Plain::Hidden),
        "is_ok" => Some(Plain::IsOk),
        "set_disabled_default" => Some(Plain::SetDisabledDefault),
        "set_hidden_default" => Some(Plain::SetHiddenDefault),
        "set_ok_default" => Some(Plain::SetOkDefault),
        "copy" => Some(Plain::Copy),
        _ => None,
    };
    let text_field = match name {
        "set_nickname" => Some(TextField::Nickname),
        "set_uri" => Some(TextField::Uri),
        "set_type" => Some(TextField::Type),
        "set_options" => Some(TextField::Options),
        "set_description" => Some(TextField::Description),
        "set_error_description" => Some(TextField::ErrorDescription),
        _ => None,
    };
    let flag = match name {
        "set_disabled" => Some(Flag::Disabled),
        "set_hidden" => Some(Flag::Hidden),
        "set_ok" => Some(Flag::Ok),
        _ => None,
    };
    let call = if let Some(plain) = plain {
        keys(v, &["call"])?;
        RowCall::Plain(plain)
    } else if let Some(text_field) = text_field {
        keys(v, &["call", "text"])?;
        RowCall::SetText(text_field, units(field(v, "text")?, "text")?)
    } else if name == "set_scope" {
        keys(v, &["call", "scope"])?;
        RowCall::SetScope(int(field(v, "scope")?, "scope")?)
    } else if let Some(flag) = flag {
        keys(v, &["call", "value"])?;
        RowCall::SetFlag(flag, boolean(field(v, "value")?, "value")?)
    } else {
        return Err("unknown call".into());
    };
    Ok(NamedRowCall {
        name: name.into(),
        call,
    })
}

fn row_calls(v: &Value) -> Result<Vec<NamedRowCall>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or("expected calls")?;
    items.iter().map(row_call).collect()
}

/// One scripted call on a row; returns its observable value.
fn invoke_row(row: &mut LibraryTableRow, call: &RowCall) -> Result<Value> {
    Ok(match call {
        RowCall::SetText(field, units) => {
            let text = wx_text(units)?;
            match field {
                TextField::Nickname => row.set_nickname(&text)?,
                TextField::Uri => row.set_uri(&text)?,
                TextField::Type => row.set_type(&text)?,
                TextField::Options => row.set_options(&text)?,
                TextField::Description => row.set_description(&text)?,
                TextField::ErrorDescription => row.set_error_description(&text)?,
            }
            Value::Null
        }
        RowCall::SetScope(scope) => {
            row.set_scope(LibraryTableScope(*scope));
            Value::Null
        }
        RowCall::SetFlag(flag, value) => {
            match flag {
                Flag::Disabled => row.set_disabled(*value),
                Flag::Hidden => row.set_hidden(*value),
                Flag::Ok => row.set_ok(*value),
            }
            Value::Null
        }
        RowCall::Plain(plain) => match plain {
            Plain::Nickname => units_json(row.nickname()),
            Plain::Uri => units_json(row.uri()),
            Plain::Type => units_json(row.type_()),
            Plain::Options => units_json(row.options()),
            Plain::Description => units_json(row.description()),
            Plain::ErrorDescription => units_json(row.error_description()),
            Plain::Scope => json!(row.scope().0),
            Plain::Disabled => json!(row.disabled()),
            Plain::Hidden => json!(row.hidden()),
            Plain::IsOk => json!(row.is_ok()),
            Plain::SetDisabledDefault => {
                row.set_disabled_default();
                Value::Null
            }
            Plain::SetHiddenDefault => {
                row.set_hidden_default();
                Value::Null
            }
            Plain::SetOkDefault => {
                row.set_ok_default();
                Value::Null
            }
            Plain::Copy => row_json(&row.try_clone()?),
        },
    })
}

// Tables -----------------------------------------------------------------------------------------

/// A decoded table call. The table is never built (its constructor is deferred), so only the
/// decoding, which precedes the constructor in the reference adapter, is mirrored.
fn table_call(v: &Value) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    let name = text(o, "call")?;
    match name {
        "path" | "type" | "scope" | "version" | "is_ok" | "error_description" | "set_ok"
        | "rows" | "rows_push" | "rows_pop" | "rows_clear" | "copy" => keys(v, &["call"]),
        "set_path" => {
            keys(v, &["call", "text"])?;
            units(field(v, "text")?, "text").map(|_| ())
        }
        "set_type" => {
            keys(v, &["call", "type"])?;
            int(field(v, "type")?, "type").map(|_| ())
        }
        "set_scope" => {
            keys(v, &["call", "scope"])?;
            int(field(v, "scope")?, "scope").map(|_| ())
        }
        "set_version" => {
            keys(v, &["call", "version"])?;
            let version = field(v, "version")?;
            if !version.is_null() {
                int(version, "version")?;
            }
            Ok(())
        }
        "row" => {
            keys(v, &["call", "index", "row"])?;
            integer(field(v, "index")?, 0, MAX_INDEX, "expected index")?;
            row_call(field(v, "row")?).map(|_| ())
        }
        _ => Err("unknown call".into()),
    }
}

fn table_calls(v: &Value) -> Result<()> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or("expected calls")?;
    items.iter().try_for_each(table_call)
}

fn run(v: &Value) -> Result<Value> {
    let o = v.as_object().ok_or("expected object")?;
    let op = text(o, "op")?;
    match op {
        "error" => {
            keys(v, &["op", "args"])?;
            let args = field(v, "args")?
                .as_array()
                .filter(|a| (1..=2).contains(&a.len()))
                .ok_or("expected 1 or 2 constructor arguments")?;
            let arg = |i: usize| args.get(i).ok_or("expected 1 or 2 constructor arguments");
            let message = wx_text(&units(arg(0)?, "message")?)?;
            let error = if args.len() == 1 {
                LibraryError::new(&message)?
            } else {
                let details = wx_text(&units(arg(1)?, "details")?)?;
                LibraryError::with_details(&message, &details)?
            };
            Ok(json!({"error": error_json(&error)}))
        }
        "table_ok" => {
            keys(v, &["op"])?;
            let error = LibraryTableOk::new()?.into_error();
            Ok(json!({"error": error_json(&error)}))
        }
        "row" => {
            keys(v, &["op", "calls"])?;
            let calls = row_calls(field(v, "calls")?)?;
            let mut row = LibraryTableRow::new();
            let initial = row_json(&row);
            let mut replies = Vec::new();
            for call in &calls {
                let value = invoke_row(&mut row, &call.call)?;
                replies.push(json!({"call": call.name, "value": value, "state": row_json(&row)}));
            }
            Ok(json!({"initial": initial, "calls": replies}))
        }
        "table" => {
            keys(v, &["op", "from_clipboard", "buffer", "scope", "calls"])?;
            let from_clipboard = boolean(field(v, "from_clipboard")?, "from_clipboard")?;
            let buffer = units_max(field(v, "buffer")?, "buffer", MAX_BUFFER)?;
            let scope = int(field(v, "scope")?, "scope")?;
            table_calls(field(v, "calls")?)?;
            let buffer = wx_text(&buffer)?;
            // UNPORTED(common.libraries.application.ui.p003): the buffer constructor defers,
            // so no scripted call runs.
            LibraryTable::from_buffer(from_clipboard, &buffer, LibraryTableScope(scope))?;
            Err("the deferred table constructor returned a table".into())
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
