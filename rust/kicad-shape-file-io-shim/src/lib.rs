// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.src.geometry.shape_file_io.application.pure.p001`
//! (`SHAPE_FILE_IO`, shape_file_io.cpp). It mirrors `port/oracle/shims/shape_file_io_p001.cpp`:
//! the same requests, key validation order and messages, and the same reply (each object's
//! state after construction and after every call, the observed bytes, stdout and the final
//! sandbox). Everything else is the port's own result: undefined evaluations are its
//! `invalid_input` refusals and deferrals are reported as `unported` with their owner.
//!
//! The port's [`CStdio`] host here is [`Vfs`], an in-memory model of what the oracle's genuine C
//! library does in its per-request sandbox directory on Linux, so the shim touches no file
//! system and runs unchanged in WebAssembly: `fopen` follows the path's directories (a missing
//! or non-directory component fails), `"rb"` opens an existing file or directory, `"wb"` and
//! `"ab"` refuse a directory and create a missing file, `"wb"` truncates; a stream opened for
//! reading drops what `fprintf` writes (glibc fails the call); every stream, stdout included
//! (a regular file in the oracle), is fully buffered: bytes reach the file at `fflush` or
//! `fclose`, and the request bounds keep the oracle's buffers from filling in between.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::box2::Box2I;
use kicad_math::shape::{Shape, ShapeError};
use kicad_math::shape_arc::ShapeArc;
use kicad_math::shape_circle::ShapeCircle;
use kicad_math::shape_file_io::{CFile, CStdio, IoMode, ShapeFileIo, DEFAULT_NAME, UNIT};
use kicad_math::shape_line_chain::{ShapeLineChain, SHAPES_ARE_PT};
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

const UNDEFINED: &str = "undefined shape_file_io operation";
const SANDBOX_ENTRIES: usize = 8;
const SESSIONS: usize = 4;
const OPS: usize = 24;
const POINTS: usize = 64;
const NAME_BYTES: usize = 64;
const PATH_BYTES: usize = 64;
const PATH_DEPTH: usize = 4;
const CONTENT_BYTES: usize = 1024;

enum Error {
    Allocation,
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
impl From<ShapeError> for Error {
    fn from(e: ShapeError) -> Self {
        match e {
            ShapeError::Undefined => Self::Invalid(UNDEFINED.into()),
            ShapeError::Allocation => Self::Allocation,
            ShapeError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}
type Result<T> = core::result::Result<T, Error>;

// Decoding, in the oracle adapter's order and with its messages --------------------------------

fn object(v: &Value) -> Result<&Map<String, Value>> {
    Ok(v.as_object().ok_or("expected object")?)
}
fn keys<'a>(v: &'a Value, fields: &[&str]) -> Result<&'a Map<String, Value>> {
    let o = object(v)?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(o)
}
/// The keys are exactly `fields`, or `fields` and `optional`; whether `optional` is present.
fn keys_optional(v: &Value, fields: &[&str], optional: &str) -> Result<bool> {
    let o = object(v)?;
    let has = o.contains_key(optional);
    if o.len() != fields.len() + usize::from(has) || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(has)
}
fn field<'a>(o: &'a Map<String, Value>, name: &str) -> Result<&'a Value> {
    Ok(o.get(name).ok_or("unexpected or missing field")?)
}
fn array<'a>(o: &'a Map<String, Value>, name: &str, max: usize) -> Result<&'a Vec<Value>> {
    let a = field(o, name)?
        .as_array()
        .ok_or_else(|| format!("expected array: {name}"))?;
    if a.len() > max {
        return Err(format!("too many entries: {name}").into());
    }
    Ok(a)
}
fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    Ok(v.as_str()
        .ok_or_else(|| format!("expected string: {name}"))?)
}
fn read_int(v: &Value) -> Result<i32> {
    Ok(v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or("integer out of range")?)
}
fn read_point(v: &Value) -> Result<Vector2I> {
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok(Vector2::new(read_int(x)?, read_int(y)?)),
        _ => Err("expected point".into()),
    }
}
const fn path_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-')
}
/// A plain relative path: 1 to `PATH_DEPTH` components of `[A-Za-z0-9._-]`, none "." or "..".
fn plain_path(path: &[u8]) -> bool {
    if path.is_empty() || path.len() > PATH_BYTES {
        return false;
    }
    let mut depth = 0;
    for part in path.split(|&c| c == b'/') {
        depth += 1;
        if part.is_empty()
            || part == b"."
            || part == b".."
            || !part.iter().all(|&c| path_char(c))
            || depth > PATH_DEPTH
        {
            return false;
        }
    }
    true
}
fn parent_of(path: &[u8]) -> &[u8] {
    match path.iter().rposition(|&c| c == b'/') {
        Some(slash) => &path[..slash],
        None => &[],
    }
}
/// The bytes before the first NUL.
fn c_str(s: &[u8]) -> &[u8] {
    match s.iter().position(|&b| b == 0) {
        Some(end) => &s[..end],
        None => s,
    }
}
/// A `SHAPE_FILE_IO` file name: empty, or a plain path before its first NUL (which may be
/// empty) followed by path characters, '/' and NUL only.
fn session_path(path: &[u8]) -> bool {
    if path.len() > PATH_BYTES {
        return false;
    }
    let prefix = c_str(path);
    if !prefix.is_empty() && !plain_path(prefix) {
        return false;
    }
    path[prefix.len()..]
        .iter()
        .all(|&c| path_char(c) || c == b'/' || c == 0)
}
fn decode_hex(v: &Value) -> Result<Vec<u8>> {
    let s = text(v, "content")?.as_bytes();
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    if s.len() % 2 != 0 || s.len() > 2 * CONTENT_BYTES {
        return Err("invalid hex".into());
    }
    s.chunks(2)
        .map(|pair| match pair {
            [hi, lo] => match (digit(*hi), digit(*lo)) {
                (Some(hi), Some(lo)) => Ok(hi * 16 + lo),
                _ => Err("invalid hex".into()),
            },
            _ => Err("invalid hex".into()),
        })
        .collect()
}
fn hex(bytes: &[u8]) -> Value {
    Value::String(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
fn read_name(v: &Value) -> Result<Vec<u8>> {
    let name = text(v, "name")?;
    if name.len() > NAME_BYTES {
        return Err("name too long".into());
    }
    Ok(name.as_bytes().to_vec())
}
fn read_shape(v: &Value) -> Result<Option<Box<dyn Shape>>> {
    if v.is_null() {
        return Ok(None);
    }
    let o = object(v)?;
    let kind = text(o.get("kind").ok_or("expected string: kind")?, "kind")?;
    match kind {
        "line_chain" => {
            let o = keys(v, &["kind", "points", "closed"])?;
            let points = array(o, "points", POINTS)?
                .iter()
                .map(read_point)
                .collect::<Result<Vec<_>>>()?;
            let closed = field(o, "closed")?
                .as_bool()
                .ok_or("expected bool: closed")?;
            let shapes = vec![SHAPES_ARE_PT; points.len()];
            Ok(Some(Box::new(ShapeLineChain::from_members(
                points,
                shapes,
                Vec::new(),
                closed,
                0,
                Box2I::default(),
            ))))
        }
        "arc" => {
            keys(v, &["kind"])?;
            Ok(Some(Box::new(ShapeArc::new())))
        }
        "circle" => {
            let o = keys(v, &["kind", "center", "radius"])?;
            let center = read_point(field(o, "center")?)?;
            let radius = read_int(field(o, "radius")?)?;
            Ok(Some(Box::new(ShapeCircle::with_center_radius(
                center, radius,
            ))))
        }
        _ => Err("unknown shape".into()),
    }
}

enum Op {
    BeginGroup(Option<Vec<u8>>),
    EndGroup,
    Read,
    Write(Option<Box<dyn Shape>>, Option<Vec<u8>>),
    Observe,
}

enum Open {
    /// `SHAPE_FILE_IO()`.
    Default,
    /// `SHAPE_FILE_IO( aFilename[, aMode] )`.
    File(Vec<u8>, Option<IoMode>),
}

struct Session {
    open: Open,
    ops: Vec<Op>,
}

// The C library and sandbox model ---------------------------------------------------------------

enum Node {
    Dir,
    File(Vec<u8>),
}

struct Stream {
    /// The file the stream writes to; `None` is the stdout capture.
    path: Option<Vec<u8>>,
    writable: bool,
    /// Written but not yet flushed bytes.
    pending: Vec<u8>,
}

/// The sandbox directory, its open streams and the stdout capture.
pub struct Vfs {
    nodes: BTreeMap<Vec<u8>, Node>,
    streams: BTreeMap<u32, Stream>,
    next: u32,
    stdout: Vec<u8>,
}

const STDOUT: CFile = CFile(0);

impl Vfs {
    fn new(dirs: Vec<Vec<u8>>, files: Vec<(Vec<u8>, Vec<u8>)>) -> Self {
        let mut nodes = BTreeMap::new();
        for d in dirs {
            nodes.insert(d, Node::Dir);
        }
        for (path, content) in files {
            nodes.insert(path, Node::File(content));
        }
        let mut streams = BTreeMap::new();
        streams.insert(
            STDOUT.0,
            Stream {
                path: None,
                writable: true,
                pending: Vec::new(),
            },
        );
        Self {
            nodes,
            streams,
            next: 1,
            stdout: Vec::new(),
        }
    }

    /// The regular file at `path`, as the oracle's `std::filesystem::is_regular_file` sees it.
    fn regular(&self, path: &[u8]) -> Option<&[u8]> {
        match self.nodes.get(path) {
            Some(Node::File(content)) => Some(content),
            _ => None,
        }
    }
}

impl CStdio for Vfs {
    fn stdout(&self) -> CFile {
        STDOUT
    }

    fn fopen(&mut self, path: &[u8], mode: &'static str) -> Option<CFile> {
        // ENOENT for "", ENOENT or ENOTDIR for a missing or non-directory parent.
        if path.is_empty() {
            return None;
        }
        let mut end = 0;
        while let Some(slash) = path[end..].iter().position(|&c| c == b'/') {
            end += slash;
            if !matches!(self.nodes.get(&path[..end]), Some(Node::Dir)) {
                return None;
            }
            end += 1;
        }
        let writable = mode != "rb";
        match (self.nodes.get_mut(path), mode) {
            (None, "rb") => return None,
            (Some(Node::Dir), "wb" | "ab") => return None,
            (Some(Node::File(content)), "wb") => content.clear(),
            (None, _) => {
                self.nodes.insert(path.to_vec(), Node::File(Vec::new()));
            }
            _ => {}
        }
        let file = CFile(self.next);
        self.next = self.next.checked_add(1)?;
        self.streams.insert(
            file.0,
            Stream {
                path: Some(path.to_vec()),
                writable,
                pending: Vec::new(),
            },
        );
        Some(file)
    }

    fn fprintf(&mut self, file: CFile, output: &[u8]) {
        if let Some(stream) = self.streams.get_mut(&file.0).filter(|s| s.writable) {
            stream.pending.extend_from_slice(output);
        }
    }

    fn fflush(&mut self, file: CFile) {
        let Some(stream) = self.streams.get_mut(&file.0) else {
            return;
        };
        let pending = core::mem::take(&mut stream.pending);
        match &stream.path {
            None => self.stdout.extend_from_slice(&pending),
            Some(path) => {
                if let Some(Node::File(content)) = self.nodes.get_mut(path) {
                    content.extend_from_slice(&pending);
                }
            }
        }
    }

    fn fclose(&mut self, file: CFile) {
        self.fflush(file);
        self.streams.remove(&file.0);
    }
}

fn state(io: &ShapeFileIo, host: &Vfs) -> Value {
    let file = match io.file() {
        None => "null",
        Some(f) if f == host.stdout() => "stdout",
        Some(_) => "stream",
    };
    json!({"file": file, "group_active": io.group_active(), "mode": io.mode().value()})
}

fn run(input: &Value) -> Result<Value> {
    // Decode and validate the whole request before anything runs.
    let top = keys(input, &["sandbox", "sessions"])?;
    let sandbox = keys(field(top, "sandbox")?, &["dirs", "files"])?;
    let mut dirs: Vec<Vec<u8>> = Vec::new();
    for d in array(sandbox, "dirs", SANDBOX_ENTRIES)? {
        let path = text(d, "dir")?.as_bytes();
        let parent = parent_of(path);
        if !plain_path(path)
            || dirs.iter().any(|e| e == path)
            || (!parent.is_empty() && !dirs.iter().any(|e| e == parent))
        {
            return Err("invalid path".into());
        }
        dirs.push(path.to_vec());
    }
    let mut files: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for f in array(sandbox, "files", SANDBOX_ENTRIES)? {
        let f = keys(f, &["path", "content"])?;
        let path = text(field(f, "path")?, "path")?.as_bytes();
        let parent = parent_of(path);
        if !plain_path(path)
            || dirs.iter().any(|e| e == path)
            || files.iter().any(|(e, _)| e == path)
            || (!parent.is_empty() && !dirs.iter().any(|e| e == parent))
        {
            return Err("invalid path".into());
        }
        files.push((path.to_vec(), decode_hex(field(f, "content")?)?));
    }

    let sessions_json = field(top, "sessions")?
        .as_array()
        .ok_or("expected array: sessions")?;
    if sessions_json.is_empty() || sessions_json.len() > SESSIONS {
        return Err("invalid session count".into());
    }
    let mut sessions = Vec::new();
    let mut total_ops = 0;
    for s in sessions_json {
        let s = keys(s, &["open", "ops"])?;
        let open_json = field(s, "open")?;
        let open = if let Some(name) = open_json.as_str() {
            if name != "default" {
                return Err("unknown open".into());
            }
            Open::Default
        } else {
            let has_mode = keys_optional(open_json, &["path"], "mode")?;
            let o = object(open_json)?;
            let path = text(field(o, "path")?, "path")?.as_bytes();
            if !session_path(path) {
                return Err("invalid path".into());
            }
            let mode = if has_mode {
                let value = field(o, "mode")?
                    .as_i64()
                    .and_then(|v| i32::try_from(v).ok())
                    .and_then(IoMode::from_value)
                    .ok_or("integer out of range: mode")?;
                Some(value)
            } else {
                None
            };
            Open::File(path.to_vec(), mode)
        };
        let mut ops = Vec::new();
        for o in array(s, "ops", OPS)? {
            total_ops += 1;
            if total_ops > OPS {
                return Err("too many operations".into());
            }
            let map = object(o)?;
            let name = text(map.get("op").ok_or("expected string: op")?, "op")?;
            ops.push(match name {
                "begin_group" => {
                    let name = if keys_optional(o, &["op"], "name")? {
                        Some(read_name(field(map, "name")?)?)
                    } else {
                        None
                    };
                    Op::BeginGroup(name)
                }
                "end_group" | "read" | "observe" => {
                    keys(o, &["op"])?;
                    match name {
                        "end_group" => Op::EndGroup,
                        "read" => Op::Read,
                        _ => Op::Observe,
                    }
                }
                "write" => {
                    let has_name = keys_optional(o, &["op", "shape"], "name")?;
                    let shape = read_shape(field(map, "shape")?)?;
                    let name = if has_name {
                        Some(read_name(field(map, "name")?)?)
                    } else {
                        None
                    };
                    Op::Write(shape, name)
                }
                _ => return Err("unknown operation".into()),
            });
        }
        sessions.push(Session { open, ops });
    }

    // Run the sessions in the modelled sandbox.
    let mut vfs = Vfs::new(dirs, files);
    let mut replies = Vec::new();
    for session in &sessions {
        let (mut io, target) = match &session.open {
            Open::Default => (ShapeFileIo::new(&vfs), None),
            Open::File(path, mode) => (
                ShapeFileIo::open(&mut vfs, path, mode.unwrap_or(IoMode::READ))?,
                Some(c_str(path)),
            ),
        };
        let mut reply_ops = Vec::new();
        let constructed = state(&io, &vfs);
        for op in &session.ops {
            let mut entry = Map::new();
            match op {
                Op::BeginGroup(name) => {
                    io.begin_group(&mut vfs, name.as_deref().unwrap_or(DEFAULT_NAME));
                }
                Op::EndGroup => io.end_group(&mut vfs),
                Op::Read => {
                    let returned = io.read();
                    entry.insert(
                        "returned".into(),
                        returned.map_or(Value::Null, |_| json!("shape")),
                    );
                }
                Op::Write(shape, name) => io.write(
                    &mut vfs,
                    shape.as_deref(),
                    name.as_deref().unwrap_or(DEFAULT_NAME),
                )?,
                Op::Observe => {
                    let content = match target {
                        None => Some(vfs.stdout.as_slice()),
                        Some(t) if !t.is_empty() => vfs.regular(t),
                        Some(_) => None,
                    };
                    entry.insert("content".into(), content.map_or(Value::Null, hex));
                }
            }
            entry.insert("state".into(), state(&io, &vfs));
            reply_ops.push(Value::Object(entry));
        }
        io.destroy(&mut vfs);
        replies.push(json!({"state": constructed, "ops": reply_ops}));
    }

    // The adapter restores stdout and closes the capture.
    vfs.fclose(STDOUT);
    let sandbox: Vec<Value> = vfs
        .nodes
        .iter()
        .map(|(path, node)| {
            let path = String::from_utf8_lossy(path);
            match node {
                Node::Dir => json!({"path": path, "kind": "dir"}),
                Node::File(content) => {
                    json!({"path": path, "kind": "file", "content": hex(content)})
                }
            }
        })
        .collect();
    Ok(json!({"sessions": replies, "stdout": hex(&vfs.stdout), "sandbox": sandbox}))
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
    match run(&request["input"]) {
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
        Err(Error::Allocation) => failure(unit, case, "resource_error", "allocation failed"),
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
