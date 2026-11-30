// SPDX-License-Identifier: GPL-3.0-or-later
//! Operation decoding and execution: the counterpart of `run` in
//! `port/oracle/shims/kiplatform_os_common_ui_p001.cpp`, field for field, with the same
//! validation order and messages. Every request is decoded before its host script is read, as
//! the C++ adapter decodes it before it arms the fakes.

use kicad_kiplatform::io::{FileLock, IoPlatform, MappedData};
use kicad_kiplatform_unix::common_io::file_lock_move_assign_self;
use kicad_kiplatform_unix::platform::UnixPlatform;
use kicad_kiplatform_unix::{Ptr, UnixError};
use kicad_kiplatform_unix_shim::host::ScriptedHost;
use kicad_kiplatform_unix_shim::json::{
    check_keys, hex, member, read_hex, read_integer, read_text, read_units, refuse, units, Refusal,
    Result,
};
use kicad_map_helpers::WxString;
use serde_json::{json, Map, Value};

/// `MAX_TARGETS`: `make_sibling_temp_path` calls in one case.
pub const MAX_TARGETS: usize = 8;
/// `MAX_STEPS`: `file_lock` steps in one case.
pub const MAX_STEPS: usize = 32;
/// `LOCK_SLOTS`: the `FILE_LOCK` objects a `file_lock` case has.
pub const LOCK_SLOTS: usize = 3;

type Platform = UnixPlatform<ScriptedHost>;

/// What a run of the port ended with, other than a value (as the os/unix shim maps it).
fn port_error(error: UnixError) -> Refusal {
    match error {
        UnixError::Host(message) => Refusal::Input(message.to_owned()),
        UnixError::Undefined(why) => Refusal::Input(format!("undefined: {why}")),
        UnixError::Unported { upstream, unit } => {
            Refusal::Execution(format!("unported\u{0}{upstream}\u{0}{unit}"))
        }
        UnixError::BadFunctionCall => Refusal::Execution("bad_function_call".into()),
        UnixError::Wx(_) | UnixError::Alloc => Refusal::Execution("allocation refused".into()),
    }
}

/// A deferral, recognised by [`crate::dispatch`].
pub fn as_unported(refusal: &Refusal) -> Option<(String, String)> {
    match refusal {
        Refusal::Execution(message) => {
            let mut parts = message.split('\u{0}');
            match (parts.next(), parts.next(), parts.next()) {
                (Some("unported"), Some(upstream), Some(unit)) => {
                    Some((upstream.to_owned(), unit.to_owned()))
                }
                _ => None,
            }
        }
        Refusal::Input(_) => None,
    }
}

/// The platform of one case: the reference's process state (`s_counter` zero) over the
/// case's scripted host (`readHost`), read after the arguments.
fn platform(host: &Value) -> Result<Platform> {
    Ok(UnixPlatform::new(ScriptedHost::new(host)?))
}

fn result(platform: &Platform, mut extra: Map<String, Value>) -> Value {
    extra.insert(
        "calls".into(),
        Value::from(platform.host.calls.borrow().clone()),
    );
    Value::Object(extra)
}

fn arg_units(args: &Value, name: &str) -> Result<WxString> {
    read_units(member(args, name)?, name)
}

/// An optional `wxString*` out-parameter: null, or the units it holds before the call.
fn out_param(args: &Value, name: &str) -> Result<Option<WxString>> {
    let value = member(args, name)?;
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(read_units(value, name)?))
}

fn out_value(out: &Option<WxString>) -> Value {
    out.as_ref().map_or(Value::Null, units)
}

fn make_sibling_temp_path(args: &Value, host: &Value) -> Result<Value> {
    check_keys(args, &["targets"], "args")?;
    let Some(list) = args["targets"]
        .as_array()
        .filter(|l| !l.is_empty() && l.len() <= MAX_TARGETS)
    else {
        return refuse("expected 1 to 8 targets");
    };
    let mut targets = Vec::new();
    for target in list {
        targets.push(read_units(target, "targets")?);
    }
    let mut p = platform(host)?;
    let mut out = Vec::new();
    for target in &targets {
        out.push(units(
            &p.make_sibling_temp_path(target).map_err(port_error)?,
        ));
    }
    let mut extra = Map::new();
    extra.insert("returned".into(), Value::from(out));
    Ok(result(&p, extra))
}

fn open_unique_sibling_temp_file(args: &Value, host: &Value) -> Result<Value> {
    check_keys(args, &["target", "mode", "temp_out", "error"], "args")?;
    let target = arg_units(args, "target")?;
    let mode = arg_units(args, "mode")?;
    let mut temp_out = out_param(args, "temp_out")?;
    let mut error = out_param(args, "error")?;
    let mut p = platform(host)?;
    let fp = match error.as_mut() {
        // The declaration's default argument aError = nullptr.
        None => p.open_unique_sibling_temp_file_without_error(&target, &mode, temp_out.as_mut()),
        Some(error) => {
            p.open_unique_sibling_temp_file(&target, &mode, temp_out.as_mut(), Some(error))
        }
    }
    .map_err(port_error)?;
    let mut extra = Map::new();
    extra.insert("returned".into(), p.host.name(fp));
    extra.insert("temp_out".into(), out_value(&temp_out));
    extra.insert("error".into(), out_value(&error));
    Ok(result(&p, extra))
}

fn one_path(args: &Value, host: &Value, name: &str) -> Result<Value> {
    check_keys(args, &[name], "args")?;
    let path = arg_units(args, name)?;
    let mut p = platform(host)?;
    let returned = if name == "dir" {
        Value::from(p.flush_directory(&path).map_err(port_error)?)
    } else {
        units(&p.resolve_symlink_target(&path).map_err(port_error)?)
    };
    let mut extra = Map::new();
    extra.insert("returned".into(), returned);
    Ok(result(&p, extra))
}

fn two_paths(args: &Value, host: &Value, first: &str, second: &str) -> Result<Value> {
    check_keys(args, &[first, second, "error"], "args")?;
    let a = arg_units(args, first)?;
    let b = arg_units(args, second)?;
    let mut error = out_param(args, "error")?;
    let mut p = platform(host)?;
    let commit = first == "temp";
    let returned = match (commit, error.as_mut()) {
        (false, None) => p.atomic_rename_without_error(&a, &b),
        (false, Some(error)) => p.atomic_rename(&a, &b, Some(error)),
        (true, None) => p.commit_temp_file_without_error(&a, &b),
        (true, Some(error)) => p.commit_temp_file(&a, &b, Some(error)),
    }
    .map_err(port_error)?;
    let mut extra = Map::new();
    extra.insert("returned".into(), Value::from(returned));
    extra.insert("error".into(), out_value(&error));
    Ok(result(&p, extra))
}

fn atomic_write_file(args: &Value, host: &Value) -> Result<Value> {
    check_keys(args, &["target", "data", "error"], "args")?;
    let target = arg_units(args, "target")?;
    let data = read_hex(member(args, "data")?, "data")?;
    let mut error = out_param(args, "error")?;
    let mut p = platform(host)?;
    let returned = match error.as_mut() {
        None => p.atomic_write_file_without_error(&target, &data),
        Some(error) => p.atomic_write_file(&target, &data, Some(error)),
    }
    .map_err(port_error)?;
    let mut extra = Map::new();
    extra.insert("returned".into(), Value::from(returned));
    extra.insert("error".into(), out_value(&error));
    Ok(result(&p, extra))
}

fn mapped_file(args: &Value, host: &Value) -> Result<Value> {
    check_keys(args, &["name"], "args")?;
    let name = arg_units(args, "name")?;
    let mut p = platform(host)?;
    let mut extra = Map::new();
    match p.mapped_file_open(&name).map_err(port_error)? {
        Ok(file) => {
            // Data() shown to Size() bytes.
            let shown = |bytes: &[u8]| {
                usize::try_from(file.size())
                    .ok()
                    .and_then(|size| bytes.get(..size))
                    .map_or_else(|| hex(bytes), hex)
            };
            let data = file.data().map(shown);
            let points_to = match file.data_member() {
                MappedData::FallbackBuffer if file.data().is_some() => {
                    Value::from("fallback_buffer")
                }
                MappedData::Mapping { address, .. } => p.host.name(Some(Ptr(*address))),
                _ => Value::Null,
            };
            extra.insert("data".into(), data.map_or(Value::Null, Value::from));
            extra.insert("size".into(), Value::from(file.size()));
            extra.insert("is_mapped".into(), Value::from(file.is_mapped()));
            extra.insert("points_to".into(), points_to);
            extra.insert("fallback".into(), Value::from(hex(file.fallback_buffer())));
            p.mapped_file_close(file).map_err(port_error)?;
        }
        Err(error) => {
            extra.insert("exception".into(), Value::from(hex(&error.what)));
        }
    }
    Ok(result(&p, extra))
}

/// One decoded `file_lock` step.
struct Step {
    action: String,
    lock: usize,
    from: usize,
    path: WxString,
    data: Vec<u8>,
}

fn slot(step: &Value, name: &str) -> Result<usize> {
    let value = read_integer(member(step, name)?, name, 0, LOCK_SLOTS as i64 - 1)?;
    usize::try_from(value).or_else(|_| refuse(format!("integer out of range: {name}")))
}

/// `readSteps`: the steps and their slot checks, before any step runs.
fn read_steps(args: &Value) -> Result<Vec<Step>> {
    check_keys(args, &["steps"], "args")?;
    let Some(list) = args["steps"]
        .as_array()
        .filter(|l| !l.is_empty() && l.len() <= MAX_STEPS)
    else {
        return refuse("expected 1 to 32 steps");
    };
    let mut steps = Vec::new();
    let mut live = [false; LOCK_SLOTS];
    for entry in list {
        let action = read_text(member(entry, "do")?, "do")?.to_owned();
        let a = action.as_str();
        match a {
            "new" | "is_open" | "release" | "destroy" | "move_assign_self" => {
                check_keys(entry, &["do", "lock"], "step")?;
            }
            "move_new" | "move_assign" => check_keys(entry, &["do", "lock", "from"], "step")?,
            "acquire" | "inspect" => check_keys(entry, &["do", "lock", "path"], "step")?,
            "read_all" => check_keys(entry, &["do", "lock", "contents"], "step")?,
            "rewrite" => check_keys(entry, &["do", "lock", "data"], "step")?,
            _ => return refuse(format!("unknown step: {a}")),
        }
        let lock = slot(entry, "lock")?;
        let moves = a == "move_new" || a == "move_assign";
        let from = if moves { slot(entry, "from")? } else { 0 };
        let path = if a == "acquire" || a == "inspect" {
            read_units(&entry["path"], "path")?
        } else {
            WxString::new()
        };
        let data = match a {
            "read_all" => read_hex(&entry["contents"], "contents")?,
            "rewrite" => read_hex(&entry["data"], "data")?,
            _ => Vec::new(),
        };
        let constructs = a == "new" || a == "move_new";
        let is_live = live.get(lock).copied().unwrap_or(false);
        if constructs == is_live {
            return refuse(if constructs {
                "lock slot in use"
            } else {
                "lock slot empty"
            });
        }
        if moves && (from == lock || !live.get(from).copied().unwrap_or(false)) {
            return refuse("bad move source");
        }
        if let Some(state) = live.get_mut(lock) {
            if constructs {
                *state = true;
            }
            if a == "destroy" {
                *state = false;
            }
        }
        steps.push(Step {
            action,
            lock,
            from,
            path,
            data,
        });
    }
    Ok(steps)
}

/// A slot the decoded steps guarantee is live.
fn live(locks: &mut [Option<FileLock>; LOCK_SLOTS], index: usize) -> Result<&mut FileLock> {
    match locks.get_mut(index).and_then(Option::as_mut) {
        Some(lock) => Ok(lock),
        None => Err(Refusal::Execution("lock slot empty".into())),
    }
}

/// Take a live slot's lock out (to pass two locks at once); [`put`] returns it.
fn take(locks: &mut [Option<FileLock>; LOCK_SLOTS], index: usize) -> Result<FileLock> {
    match locks.get_mut(index).and_then(Option::take) {
        Some(lock) => Ok(lock),
        None => Err(Refusal::Execution("lock slot empty".into())),
    }
}

fn put(locks: &mut [Option<FileLock>; LOCK_SLOTS], index: usize, lock: FileLock) {
    if let Some(entry) = locks.get_mut(index) {
        *entry = Some(lock);
    }
}

fn members(locks: &[Option<FileLock>; LOCK_SLOTS]) -> Value {
    Value::from(
        locks
            .iter()
            .map(|lock| {
                lock.as_ref().map_or(
                    Value::Null,
                    |lock| json!({"fd": lock.fd(), "state": lock.state().value()}),
                )
            })
            .collect::<Vec<_>>(),
    )
}

fn file_lock(args: &Value, host: &Value) -> Result<Value> {
    let steps = read_steps(args)?;
    let mut p = platform(host)?;
    let mut locks: [Option<FileLock>; LOCK_SLOTS] = [None, None, None];
    let mut out = Vec::new();
    for step in &steps {
        let mut reply = Map::new();
        match step.action.as_str() {
            "new" => put(&mut locks, step.lock, FileLock::new()),
            "move_new" => {
                let mut from = take(&mut locks, step.from)?;
                let lock = p.file_lock_move_construct(&mut from).map_err(port_error)?;
                put(&mut locks, step.from, from);
                put(&mut locks, step.lock, lock);
            }
            "acquire" => {
                let mut created = false;
                let state = p
                    .file_lock_acquire(live(&mut locks, step.lock)?, &step.path, &mut created)
                    .map_err(port_error)?;
                reply.insert("returned".into(), Value::from(state.value()));
                reply.insert("created".into(), Value::from(created));
            }
            "inspect" => {
                let mut held = false;
                let returned = p
                    .file_lock_open_for_inspect(live(&mut locks, step.lock)?, &step.path, &mut held)
                    .map_err(port_error)?;
                reply.insert("returned".into(), Value::from(returned));
                reply.insert("held".into(), Value::from(held));
            }
            "is_open" => {
                let returned = p
                    .file_lock_is_open(live(&mut locks, step.lock)?)
                    .map_err(port_error)?;
                reply.insert("returned".into(), Value::from(returned));
            }
            "read_all" => {
                let mut contents = step.data.clone();
                let returned = p
                    .file_lock_read_all(live(&mut locks, step.lock)?, &mut contents)
                    .map_err(port_error)?;
                reply.insert("returned".into(), Value::from(returned));
                reply.insert("contents".into(), Value::from(hex(&contents)));
            }
            "rewrite" => {
                let returned = p
                    .file_lock_rewrite(live(&mut locks, step.lock)?, &step.data)
                    .map_err(port_error)?;
                reply.insert("returned".into(), Value::from(returned));
            }
            "release" => {
                p.file_lock_release(live(&mut locks, step.lock)?)
                    .map_err(port_error)?;
            }
            "move_assign" => {
                let mut lock = take(&mut locks, step.lock)?;
                let mut from = take(&mut locks, step.from)?;
                let moved = p.file_lock_move_assign(&mut lock, &mut from);
                put(&mut locks, step.from, from);
                put(&mut locks, step.lock, lock);
                moved.map_err(port_error)?;
            }
            "move_assign_self" => file_lock_move_assign_self(live(&mut locks, step.lock)?),
            _ => {
                let lock = take(&mut locks, step.lock)?;
                p.file_lock_destroy(lock).map_err(port_error)?;
            }
        }
        reply.insert("locks".into(), members(&locks));
        out.push(Value::Object(reply));
    }
    // The locks still alive are destroyed in reverse slot order, as the C++ array is.
    for index in (0..LOCK_SLOTS).rev() {
        if let Some(lock) = locks.get_mut(index).and_then(Option::take) {
            p.file_lock_destroy(lock).map_err(port_error)?;
        }
    }
    let mut extra = Map::new();
    extra.insert("steps".into(), Value::from(out));
    Ok(result(&p, extra))
}

/// Answer one request's `input`.
pub fn run(input: &Value) -> Result<Value> {
    check_keys(input, &["op", "args", "host"], "input")?;
    let op = read_text(&input["op"], "op")?;
    let args = &input["args"];
    let host = &input["host"];
    match op {
        "make_sibling_temp_path" => make_sibling_temp_path(args, host),
        "open_unique_sibling_temp_file" => open_unique_sibling_temp_file(args, host),
        "resolve_symlink_target" => one_path(args, host, "path"),
        "flush_directory" => one_path(args, host, "dir"),
        "atomic_rename" => two_paths(args, host, "src", "dst"),
        "commit_temp_file" => two_paths(args, host, "temp", "target"),
        "atomic_write_file" => atomic_write_file(args, host),
        "mapped_file" => mapped_file(args, host),
        "file_lock" => file_lock(args, host),
        _ => refuse("unknown operation"),
    }
}
