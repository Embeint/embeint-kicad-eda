// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.libraries.application.ui.p001` (the `library_manager.h` inline
//! bodies, implicit special members and class layouts). It mirrors
//! `port/oracle/shims/library_manager_p001.cpp`: the same requests, validation order and
//! messages.
//!
//! Requests (`input` objects):
//!
//! - `{"op": "load_status"}`: the four `LOAD_STATUS` values.
//! - `{"op": "lib_status", "calls": [...]}`: a default `LIB_STATUS`, scripted through its
//!   members, copy and move.
//! - `{"op": "lib_source", "a": SOURCE, "b": SOURCE}`: `LIB_SOURCE` aggregates, the defaulted
//!   `operator==` (and rewritten `!=`) both ways and against a default source, copy and move.
//! - `{"op": "lib_data", "calls": [...]}`: up to eight `LIB_DATA` slots (one default to start),
//!   scripted through their members, moves and resets; plugins record their names when destroyed.
//! - `{"op": "manager" | "manager_fixture", "project": BOOL, "calls": [...]}`: a
//!   `LIBRARY_MANAGER` and its inline members. `manager` uses the production constructor, which
//!   defers (unit `common.libraries.application.ui.p002`); `manager_fixture` uses the
//!   constructor stand-in and so compares the inline members on the constructed state.
//! - `{"op": "adapter" | "adapter_fixture", "calls": [...]}`: an adapter whose `load_one`
//!   records the library it receives and returns the scripted status, and the inline
//!   `check_library`, `supports_configuration_dialog` and `show_configuration_dialog`. `adapter`
//!   defers at the manager constructor; `adapter_fixture` uses the stand-ins.
//!
//! Texts are arrays of signed 32-bit `wchar_t` units. See `AUDIT.md`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use kicad_io::io_base::{IoBase, IoBaseState, IoFileDesc};
use kicad_io::IoError;
use kicad_libraries::library_manager::{
    LibData, LibSource, LibStatus, LibraryManager, LibraryManagerAdapter,
    LibraryManagerAdapterHandle, LibraryManagerAdapterState, LibraryManagerHandle,
    LibraryRowHandle, LoadStatus,
};
use kicad_libraries::library_table::{
    LibraryError, LibraryResult, LibraryTableRow, LibraryTableScope, LibraryTableType,
    ProjectHandle,
};
use kicad_libraries::{LibraryTableError, LIBRARY_MANAGER_UNIT};
use kicad_map_helpers::wx_string::{WChar, WxString};
use serde_json::{json, Map, Value};

const MAX_UNITS: usize = 4096;
const MAX_CALLS: usize = 64;
const MAX_SLOTS: usize = 8;
const ROW_COUNT: i64 = 4;
const OWNER_COUNT: i64 = 2;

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

impl From<IoError> for Error {
    fn from(e: IoError) -> Self {
        Self::Invalid(format!("plugin error: {e:?}"))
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
    let message = format!("expected int: {name}");
    let n = integer(v, i64::from(i32::MIN), i64::from(i32::MAX), &message)?;
    Ok(i32::try_from(n).map_err(|_| message)?)
}

fn uint64(v: &Value, name: &str) -> Result<u64> {
    Ok(v.as_u64()
        .ok_or_else(|| format!("expected uint64: {name}"))?)
}

/// An index in `[0, count)`, or `None` for null when `nullable`.
fn index(v: &Value, count: i64, nullable: bool, name: &str) -> Result<Option<i64>> {
    if nullable && v.is_null() {
        return Ok(None);
    }
    integer(v, 0, count - 1, &format!("expected {name}")).map(Some)
}

fn slot_index(v: &Value) -> Result<usize> {
    let n = index(v, MAX_SLOTS as i64, false, "slot")?.ok_or("expected slot")?;
    Ok(usize::try_from(n).map_err(|_| "expected slot")?)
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

/// `[message]` or `[message, details]`.
struct ErrorArgs {
    message: Vec<WChar>,
    details: Option<Vec<WChar>>,
}

fn error_args(v: &Value) -> Result<ErrorArgs> {
    let args = v
        .as_array()
        .filter(|a| (1..=2).contains(&a.len()))
        .ok_or("expected 1 or 2 error arguments")?;
    let arg = |i: usize| args.get(i).ok_or("expected 1 or 2 error arguments");
    let message = units(arg(0)?, "message")?;
    let details = if args.len() == 2 {
        Some(units(arg(1)?, "details")?)
    } else {
        None
    };
    Ok(ErrorArgs { message, details })
}

fn make_error(args: &ErrorArgs) -> Result<LibraryError> {
    let message = wx_text(&args.message)?;
    Ok(match &args.details {
        Some(details) => LibraryError::with_details(&message, &wx_text(details)?)?,
        None => LibraryError::new(&message)?,
    })
}

/// A scripted status.
struct StatusArgs {
    load_status: i32,
    error: Option<ErrorArgs>,
}

fn status_args(v: &Value) -> Result<StatusArgs> {
    keys(v, &["load_status", "error"])?;
    let load_status = int(field(v, "load_status")?, "load_status")?;
    let error = field(v, "error")?;
    let error = if error.is_null() {
        None
    } else {
        Some(error_args(error)?)
    };
    Ok(StatusArgs { load_status, error })
}

fn apply_status(status: &mut LibStatus, args: &StatusArgs) -> Result<()> {
    status.load_status = LoadStatus(args.load_status);
    status.error = match &args.error {
        Some(error) => Some(make_error(error)?),
        None => None,
    };
    Ok(())
}

fn status_json(status: &LibStatus) -> Value {
    let error = match &status.error {
        Some(error) => {
            json!({"message": units_json(&error.message), "details": units_json(&error.details)})
        }
        None => Value::Null,
    };
    json!({"load_status": status.load_status.0, "error": error})
}

/// A `LIB_SOURCE` aggregate.
struct SourceArgs {
    uri: Vec<WChar>,
    type_: Vec<WChar>,
    options: Vec<WChar>,
    disabled: bool,
}

fn source_args(v: &Value) -> Result<SourceArgs> {
    keys(v, &["uri", "type", "options", "disabled"])?;
    Ok(SourceArgs {
        uri: units(field(v, "uri")?, "uri")?,
        type_: units(field(v, "type")?, "type")?,
        options: units(field(v, "options")?, "options")?,
        disabled: boolean(field(v, "disabled")?, "disabled")?,
    })
}

fn make_source(args: &SourceArgs) -> Result<LibSource> {
    Ok(LibSource {
        uri: wx_text(&args.uri)?,
        type_: wx_text(&args.type_)?,
        options: wx_text(&args.options)?,
        disabled: args.disabled,
    })
}

fn source_json(source: &LibSource) -> Value {
    json!({
        "uri": units_json(&source.uri),
        "type": units_json(&source.type_),
        "options": units_json(&source.options),
        "disabled": source.disabled,
    })
}

/// A `LIBRARY_TABLE_ROW` argument, built with the inline setters.
struct RowArgs {
    nickname: Vec<WChar>,
    uri: Vec<WChar>,
    type_: Vec<WChar>,
    options: Vec<WChar>,
    scope: i32,
}

fn row_args(v: &Value) -> Result<RowArgs> {
    keys(v, &["nickname", "uri", "type", "options", "scope"])?;
    Ok(RowArgs {
        nickname: units(field(v, "nickname")?, "nickname")?,
        uri: units(field(v, "uri")?, "uri")?,
        type_: units(field(v, "type")?, "type")?,
        options: units(field(v, "options")?, "options")?,
        scope: int(field(v, "scope")?, "scope")?,
    })
}

fn make_row(args: &RowArgs) -> Result<LibraryTableRow> {
    let mut row = LibraryTableRow::new();
    row.set_nickname(&wx_text(&args.nickname)?)?;
    row.set_uri(&wx_text(&args.uri)?)?;
    row.set_type(&wx_text(&args.type_)?)?;
    row.set_options(&wx_text(&args.options)?)?;
    row.set_scope(LibraryTableScope(args.scope));
    Ok(row)
}

/// The calls array: at most [`MAX_CALLS`] objects, each checked before any is decoded.
fn calls(v: &Value) -> Result<&Vec<Value>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or("expected calls")?;
    if items.iter().any(|item| !item.is_object()) {
        return Err("expected object".into());
    }
    Ok(items)
}

fn call_name(v: &Value) -> Result<&str> {
    text(v.as_object().ok_or("expected object")?, "call")
}

// LIB_STATUS -------------------------------------------------------------------------------------

enum StatusCall {
    SetLoadStatus(i32),
    SetError(ErrorArgs),
    ResetError,
    Copy,
    Move,
}

fn status_call(v: &Value) -> Result<(String, StatusCall)> {
    let name = call_name(v)?;
    let call = match name {
        "reset_error" | "copy" | "move" => {
            keys(v, &["call"])?;
            match name {
                "reset_error" => StatusCall::ResetError,
                "copy" => StatusCall::Copy,
                _ => StatusCall::Move,
            }
        }
        "set_load_status" => {
            keys(v, &["call", "value"])?;
            StatusCall::SetLoadStatus(int(field(v, "value")?, "value")?)
        }
        "set_error" => {
            keys(v, &["call", "args"])?;
            StatusCall::SetError(error_args(field(v, "args")?)?)
        }
        _ => return Err("unknown call".into()),
    };
    Ok((name.into(), call))
}

fn run_lib_status(v: &Value) -> Result<Value> {
    keys(v, &["op", "calls"])?;
    let decoded = calls(field(v, "calls")?)?
        .iter()
        .map(status_call)
        .collect::<Result<Vec<_>>>()?;
    let mut status = LibStatus::new();
    let initial = status_json(&status);
    let mut replies = Vec::new();
    for (name, call) in &decoded {
        let value = match call {
            StatusCall::SetLoadStatus(value) => {
                status.load_status = LoadStatus(*value);
                Value::Null
            }
            StatusCall::SetError(args) => {
                status.error = Some(make_error(args)?);
                Value::Null
            }
            StatusCall::ResetError => {
                status.error = None;
                Value::Null
            }
            StatusCall::Copy => status_json(&status.try_clone()?),
            StatusCall::Move => status_json(&LibStatus::move_construct(&mut status)),
        };
        replies.push(json!({"call": name, "value": value, "state": status_json(&status)}));
    }
    Ok(json!({"initial": initial, "calls": replies}))
}

// LIB_SOURCE -------------------------------------------------------------------------------------

fn run_lib_source(v: &Value) -> Result<Value> {
    keys(v, &["op", "a", "b"])?;
    let a_args = source_args(field(v, "a")?)?;
    let b_args = source_args(field(v, "b")?)?;
    let mut a = make_source(&a_args)?;
    let b = make_source(&b_args)?;
    let empty = LibSource::new();
    let copy = a.try_clone()?;
    let copy_eq = copy == a;
    let (eq, ne, eq_reversed, eq_default) = (a == b, a != b, b == a, a == empty);
    let moved = LibSource::move_construct(&mut a);
    Ok(json!({
        "default": source_json(&empty),
        "eq": eq,
        "ne": ne,
        "eq_reversed": eq_reversed,
        "eq_default": eq_default,
        "copy": source_json(&copy),
        "copy_eq": copy_eq,
        "moved": source_json(&moved),
        "moved_from": source_json(&a),
        "moved_eq": moved == b,
    }))
}

// LIB_DATA ---------------------------------------------------------------------------------------

type Log = Rc<RefCell<Vec<WxString>>>;

/// A plugin that records its name when destroyed.
struct Plugin {
    base: IoBaseState,
    log: Log,
}

impl Drop for Plugin {
    fn drop(&mut self) {
        let name = core::mem::take(&mut self.base.name);
        let mut log = self.log.borrow_mut();
        // At most one name per plugin, and a request creates at most MAX_CALLS plugins.
        if log.try_reserve(1).is_ok() {
            log.push(name);
        }
    }
}

impl IoBase for Plugin {
    fn io_base(&self) -> &IoBaseState {
        &self.base
    }
    fn io_base_mut(&mut self) -> &mut IoBaseState {
        &mut self.base
    }
    fn get_library_desc(&self) -> core::result::Result<IoFileDesc, IoError> {
        Ok(IoFileDesc::default())
    }
}

enum DataCall {
    New,
    MoveConstruct(usize),
    MoveAssign(usize, usize),
    Reset(usize),
    ClearFields(usize),
    SetPlugin(usize, Option<Vec<WChar>>),
    SetRow(usize, Option<i64>),
    SetOwner(usize, Option<i64>),
    SetStatus(usize, StatusArgs),
    SetUri(usize, Vec<WChar>),
    PushField(usize, Vec<WChar>),
    SetLoadedFrom(usize, SourceArgs),
    SetFileStamp(usize, u64),
    SetModifyHash(usize, i32),
}

fn data_call(v: &Value) -> Result<(String, DataCall)> {
    let name = call_name(v)?;
    let slot = |f: &str| -> Result<usize> { slot_index(field(v, f)?) };
    let call = match name {
        "new" => {
            keys(v, &["call"])?;
            DataCall::New
        }
        "move_construct" | "reset" | "clear_fields" => {
            keys(v, &["call", "slot"])?;
            let s = slot("slot")?;
            match name {
                "move_construct" => DataCall::MoveConstruct(s),
                "reset" => DataCall::Reset(s),
                _ => DataCall::ClearFields(s),
            }
        }
        "move_assign" => {
            keys(v, &["call", "target", "source"])?;
            let target = slot("target")?;
            DataCall::MoveAssign(target, slot("source")?)
        }
        "set_plugin" => {
            keys(v, &["call", "slot", "name"])?;
            let s = slot("slot")?;
            let plugin = field(v, "name")?;
            let plugin = if plugin.is_null() {
                None
            } else {
                Some(units(plugin, "name")?)
            };
            DataCall::SetPlugin(s, plugin)
        }
        "set_row" => {
            keys(v, &["call", "slot", "row"])?;
            let s = slot("slot")?;
            DataCall::SetRow(s, index(field(v, "row")?, ROW_COUNT, true, "row")?)
        }
        "set_owner" => {
            keys(v, &["call", "slot", "owner"])?;
            let s = slot("slot")?;
            DataCall::SetOwner(s, index(field(v, "owner")?, OWNER_COUNT, true, "owner")?)
        }
        "set_status" => {
            keys(v, &["call", "slot", "status"])?;
            let s = slot("slot")?;
            DataCall::SetStatus(s, status_args(field(v, "status")?)?)
        }
        "set_uri" | "push_field" => {
            keys(v, &["call", "slot", "text"])?;
            let s = slot("slot")?;
            let t = units(field(v, "text")?, "text")?;
            if name == "set_uri" {
                DataCall::SetUri(s, t)
            } else {
                DataCall::PushField(s, t)
            }
        }
        "set_loaded_from" => {
            keys(v, &["call", "slot", "source"])?;
            let s = slot("slot")?;
            DataCall::SetLoadedFrom(s, source_args(field(v, "source")?)?)
        }
        "set_file_stamp" => {
            keys(v, &["call", "slot", "value"])?;
            let s = slot("slot")?;
            DataCall::SetFileStamp(s, uint64(field(v, "value")?, "value")?)
        }
        "set_modify_hash" => {
            keys(v, &["call", "slot", "value"])?;
            let s = slot("slot")?;
            DataCall::SetModifyHash(s, int(field(v, "value")?, "value")?)
        }
        _ => return Err("unknown call".into()),
    };
    Ok((name.into(), call))
}

/// Row and owner handles are the indices the request names.
fn handle(index: i64) -> u64 {
    index.unsigned_abs()
}

fn data_json(lib: &LibData) -> Value {
    json!({
        "plugin": lib.plugin.as_ref().map_or(Value::Null, |p| units_json(p.get_name())),
        "row": lib.row.map_or(Value::Null, |r| json!(r.0)),
        "status": status_json(&lib.status),
        "global_owner": lib.global_owner.map_or(Value::Null, |o| json!(o.0)),
        "uri": units_json(&lib.uri),
        "loaded_from": source_json(&lib.loaded_from),
        "file_stamp": lib.file_stamp,
        "modify_hash": lib.modify_hash,
        "available_fields_cache": lib.available_fields_cache.iter().map(units_json)
            .collect::<Vec<_>>(),
    })
}

fn slots_json(slots: &[LibData]) -> Value {
    Value::Array(slots.iter().map(data_json).collect())
}

fn destroyed_json(log: &Log) -> Value {
    let names = core::mem::take(&mut *log.borrow_mut());
    Value::Array(names.iter().map(units_json).collect())
}

fn slot_mut(slots: &mut [LibData], slot: usize) -> Result<&mut LibData> {
    Ok(slots.get_mut(slot).ok_or("invalid slot")?)
}

fn invoke_data(slots: &mut Vec<LibData>, log: &Log, call: &DataCall) -> Result<()> {
    match call {
        DataCall::New => {
            if slots.len() >= MAX_SLOTS {
                return Err("too many slots".into());
            }
            slots.push(LibData::new());
        }
        DataCall::MoveConstruct(s) => {
            slot_mut(slots, *s)?;
            if slots.len() >= MAX_SLOTS {
                return Err("too many slots".into());
            }
            let moved = LibData::move_construct(slot_mut(slots, *s)?);
            slots.push(moved);
        }
        DataCall::MoveAssign(t, s) => {
            slot_mut(slots, *t)?;
            slot_mut(slots, *s)?;
            if t == s {
                return Err("self move assignment is outside the request language".into());
            }
            let (low, high) = if t < s { (*t, *s) } else { (*s, *t) };
            let (head, tail) = slots.split_at_mut(high);
            let (first, second) = (
                head.get_mut(low).ok_or("invalid slot")?,
                tail.first_mut().ok_or("invalid slot")?,
            );
            let (target, source) = if t < s {
                (first, second)
            } else {
                (second, first)
            };
            target.move_assign(source);
        }
        DataCall::Reset(s) => {
            // `slots[s] = LIB_DATA{}`: the temporary is destroyed after the assignment.
            slot_mut(slots, *s)?.move_assign(&mut LibData::new());
        }
        DataCall::SetPlugin(s, name) => {
            let lib = slot_mut(slots, *s)?;
            let plugin: Option<Box<dyn IoBase>> = match name {
                Some(name) => Some(Box::new(Plugin {
                    base: IoBaseState::new(&wx_text(name)?)?,
                    log: Rc::clone(log),
                })),
                None => None,
            };
            // `unique_ptr::reset( p )`: the new plugin is in place before the old one dies.
            drop(core::mem::replace(&mut lib.plugin, plugin));
        }
        DataCall::SetRow(s, row) => {
            slot_mut(slots, *s)?.row = row.map(|r| LibraryRowHandle(handle(r)));
        }
        DataCall::SetOwner(s, owner) => {
            slot_mut(slots, *s)?.global_owner =
                owner.map(|o| LibraryManagerAdapterHandle(handle(o)));
        }
        DataCall::SetStatus(s, args) => apply_status(&mut slot_mut(slots, *s)?.status, args)?,
        DataCall::SetUri(s, t) => slot_mut(slots, *s)?.uri = wx_text(t)?,
        DataCall::SetLoadedFrom(s, args) => slot_mut(slots, *s)?.loaded_from = make_source(args)?,
        DataCall::SetFileStamp(s, value) => slot_mut(slots, *s)?.file_stamp = *value,
        DataCall::SetModifyHash(s, value) => slot_mut(slots, *s)?.modify_hash = *value,
        DataCall::PushField(s, t) => {
            let lib = slot_mut(slots, *s)?;
            let text = wx_text(t)?;
            lib.available_fields_cache
                .try_reserve(1)
                .map_err(|_| "allocation refused: available_fields_cache")?;
            lib.available_fields_cache.push(text);
        }
        DataCall::ClearFields(s) => slot_mut(slots, *s)?.available_fields_cache.clear(),
    }
    Ok(())
}

fn run_lib_data(v: &Value) -> Result<Value> {
    keys(v, &["op", "calls"])?;
    let decoded = calls(field(v, "calls")?)?
        .iter()
        .map(data_call)
        .collect::<Result<Vec<_>>>()?;
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut slots = Vec::with_capacity(MAX_SLOTS);
    slots.push(LibData::new());
    let initial = slots_json(&slots);
    let mut replies = Vec::new();
    for (name, call) in &decoded {
        invoke_data(&mut slots, &log, call)?;
        replies.push(json!({"call": name, "state": slots_json(&slots),
                            "destroyed": destroyed_json(&log)}));
    }
    slots.clear();
    let at_end = destroyed_json(&log);
    Ok(json!({"initial": initial, "calls": replies, "destroyed_at_end": at_end}))
}

// LIBRARY_MANAGER --------------------------------------------------------------------------------

/// The identity of the non-null project a request names.
const PROJECT: ProjectHandle = ProjectHandle(1);

fn manager_json(manager: &LibraryManager) -> Value {
    json!({"project_scoped": manager.is_project_scoped(),
           "generation": manager.global_tables_generation()})
}

fn run_manager(v: &Value, fixture: bool) -> Result<Value> {
    keys(v, &["op", "project", "calls"])?;
    let project = boolean(field(v, "project")?, "project")?;
    let mut names = Vec::new();
    for item in calls(field(v, "calls")?)? {
        let name = call_name(item)?;
        if !matches!(
            name,
            "is_project_scoped" | "global_tables_generation" | "lock" | "unlock"
        ) {
            return Err("unknown call".into());
        }
        keys(item, &["call"])?;
        names.push(name);
    }
    let project = project.then_some(PROJECT);
    let manager = if fixture {
        LibraryManager::fixture(project)
    } else {
        LibraryManager::new(project)?
    };
    let mut locks = Vec::new();
    let initial = manager_json(&manager);
    let mut replies = Vec::new();
    for name in names {
        let value = match name {
            "is_project_scoped" => json!(manager.is_project_scoped()),
            "global_tables_generation" => json!(manager.global_tables_generation()),
            "lock" => {
                let lock = manager
                    .lock_global_tables()
                    .map_err(|e| format!("std::system_error: {e:?}"))?;
                let owns = lock.owns_lock();
                locks.push(lock);
                json!(owns)
            }
            _ => {
                locks.pop().ok_or("no lock is held")?;
                Value::Null
            }
        };
        replies.push(json!({"call": name, "value": value, "state": manager_json(&manager)}));
    }
    drop(locks);
    Ok(json!({"initial": initial, "calls": replies}))
}

// LIBRARY_MANAGER_ADAPTER ------------------------------------------------------------------------

/// An adapter whose `load_one` records the library it receives and returns the scripted status.
/// It overrides none of the inline members, so each call runs the header's body.
struct Adapter {
    state: LibraryManagerAdapterState,
    globals: BTreeMap<WxString, LibData>,
    reply: Option<StatusArgs>,
    seen: Vec<Option<i32>>,
}

/// A failure inside the test adapter: a pure virtual member no request reaches, or a refused
/// allocation building the scripted status. The reply is an `invalid_input` harness failure
/// (through the `Alloc` conversion), never a result.
fn unreached(member: &'static str) -> LibraryTableError {
    LibraryTableError::Alloc { upstream: member }
}

impl LibraryManagerAdapter for Adapter {
    fn adapter(&self) -> &LibraryManagerAdapterState {
        &self.state
    }
    fn adapter_mut(&mut self) -> &mut LibraryManagerAdapterState {
        &mut self.state
    }
    fn type_(&self) -> LibraryTableType {
        LibraryTableType::UNINITIALIZED
    }
    fn load_one(
        &mut self,
        lib: Option<&mut LibData>,
    ) -> core::result::Result<Option<LibStatus>, LibraryTableError> {
        self.seen.push(lib.map(|l| l.modify_hash));
        let Some(reply) = &self.reply else {
            return Ok(None);
        };
        let mut status = LibStatus::new();
        apply_status(&mut status, reply).map_err(|_| unreached("ORACLE_ADAPTER::LoadOne"))?;
        Ok(Some(status))
    }
    fn global_libs(&self) -> &BTreeMap<WxString, LibData> {
        &self.globals
    }
    fn global_libs_mut(&mut self) -> &mut BTreeMap<WxString, LibData> {
        &mut self.globals
    }
    fn enumerate_library(
        &mut self,
        _lib: &mut LibData,
        _uri: &WxString,
    ) -> core::result::Result<(), LibraryTableError> {
        Err(unreached("ORACLE_ADAPTER::enumerateLibrary"))
    }
    fn create_plugin(
        &mut self,
        _row: Option<&LibraryTableRow>,
    ) -> core::result::Result<LibraryResult<Box<dyn IoBase>>, LibraryTableError> {
        Err(unreached("ORACLE_ADAPTER::createPlugin"))
    }
    fn plugin<'a>(&self, _lib: Option<&'a LibData>) -> Option<&'a dyn IoBase> {
        None
    }
}

enum AdapterCall {
    Supports(RowArgs),
    Show(RowArgs, i32),
    Check(Option<i32>, Option<StatusArgs>),
}

fn adapter_call(v: &Value) -> Result<(String, AdapterCall)> {
    let name = call_name(v)?;
    let call = match name {
        "supports_configuration_dialog" => {
            keys(v, &["call", "row"])?;
            AdapterCall::Supports(row_args(field(v, "row")?)?)
        }
        "show_configuration_dialog" => {
            keys(v, &["call", "row", "scope"])?;
            let row = row_args(field(v, "row")?)?;
            AdapterCall::Show(row, int(field(v, "scope")?, "scope")?)
        }
        "check_library" => {
            keys(v, &["call", "lib", "reply"])?;
            let lib = field(v, "lib")?;
            let lib = if lib.is_null() {
                None
            } else {
                keys(lib, &["modify_hash"])?;
                Some(int(field(lib, "modify_hash")?, "modify_hash")?)
            };
            let reply = field(v, "reply")?;
            let reply = if reply.is_null() {
                None
            } else {
                Some(status_args(reply)?)
            };
            AdapterCall::Check(lib, reply)
        }
        _ => return Err("unknown call".into()),
    };
    Ok((name.into(), call))
}

fn run_adapter(v: &Value, fixture: bool) -> Result<Value> {
    keys(v, &["op", "calls"])?;
    let decoded = calls(field(v, "calls")?)?
        .iter()
        .map(adapter_call)
        .collect::<Result<Vec<_>>>()?;
    let manager_handle = LibraryManagerHandle(1);
    let (_manager, state) = if fixture {
        (
            LibraryManager::fixture(None),
            LibraryManagerAdapterState::fixture(manager_handle),
        )
    } else {
        let manager = LibraryManager::new(None)?;
        (manager, LibraryManagerAdapterState::new(manager_handle)?)
    };
    let mut adapter = Adapter {
        state,
        globals: BTreeMap::new(),
        reply: None,
        seen: Vec::new(),
    };
    let mut replies = Vec::new();
    for (name, call) in decoded {
        let value = match call {
            AdapterCall::Supports(row) => {
                let row = make_row(&row)?;
                let base: &dyn LibraryManagerAdapter = &adapter;
                json!(base.supports_configuration_dialog(&row))
            }
            AdapterCall::Show(row, scope) => {
                let row = make_row(&row)?;
                let base: &mut dyn LibraryManagerAdapter = &mut adapter;
                json!(base.show_configuration_dialog(&row, LibraryTableScope(scope), None))
            }
            AdapterCall::Check(hash, reply) => {
                let mut lib = hash.map(|hash| {
                    let mut lib = LibData::new();
                    lib.modify_hash = hash;
                    lib
                });
                adapter.reply = reply;
                adapter.seen.clear();
                let base: &mut dyn LibraryManagerAdapter = &mut adapter;
                let result = base.check_library(lib.as_mut())?;
                json!({"result": result.as_ref().map_or(Value::Null, status_json),
                       "load_one": core::mem::take(&mut adapter.seen)})
            }
        };
        replies.push(json!({"call": name, "value": value}));
    }
    Ok(json!({"calls": replies}))
}

fn run(v: &Value) -> Result<Value> {
    let o = v.as_object().ok_or("expected object")?;
    let op = text(o, "op")?;
    match op {
        "load_status" => {
            keys(v, &["op"])?;
            Ok(
                json!({"values": [LoadStatus::INVALID.0, LoadStatus::LOADING.0,
                                 LoadStatus::LOADED.0, LoadStatus::LOAD_ERROR.0]}),
            )
        }
        "lib_status" => run_lib_status(v),
        "lib_source" => run_lib_source(v),
        "lib_data" => run_lib_data(v),
        "manager" => run_manager(v, false),
        "manager_fixture" => run_manager(v, true),
        "adapter" => run_adapter(v, false),
        "adapter_fixture" => run_adapter(v, true),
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
    if unit != LIBRARY_MANAGER_UNIT {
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
