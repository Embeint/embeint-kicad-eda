// SPDX-License-Identifier: GPL-3.0-or-later
//! Native harness and deterministic in-memory wx host for CSV/I/O corpus replay.
//! Production bodies have explicit host services; this host models only the
//! stated Linux/C-locale reference profile and is qualified against real files.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

mod wx_text_host;

use kicad_hash::Hash128;
use kicad_io::common_io::{
    self, CsvConversions, CsvWriter, Error, FileHost, InputFile, OutputStream, UNIT,
};
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum ShimError {
    Invalid(String),
    Port(Error),
}
impl From<&str> for ShimError {
    fn from(s: &str) -> Self {
        Self::Invalid(s.into())
    }
}
impl From<String> for ShimError {
    fn from(s: String) -> Self {
        Self::Invalid(s)
    }
}
impl From<Error> for ShimError {
    fn from(e: Error) -> Self {
        Self::Port(e)
    }
}
type Result<T> = std::result::Result<T, ShimError>;
const LIMIT: usize = 65536;
fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array()
        .filter(|a| a.len() <= 2 * LIMIT)
        .ok_or_else(|| "expected bounded array".into())
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or_else(|| "expected string".into())
}
fn boolean(v: &Value) -> Result<bool> {
    v.as_bool().ok_or_else(|| "expected boolean".into())
}
fn unsigned(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(|| "expected unsigned integer".into())
}
fn wide(v: &Value) -> Result<WxString> {
    let units: Vec<i32> = array(v)?
        .iter()
        .map(|u| {
            u.as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or_else(|| ShimError::from("invalid wchar"))
        })
        .collect::<Result<_>>()?;
    WxString::from_units(&units).map_err(|e| Error::from(e).into())
}
fn rows(v: &Value) -> Result<Vec<Vec<WxString>>> {
    let mut total = 0;
    let mut out = Vec::new();
    for row in array(v)? {
        let mut r = Vec::new();
        for cell in array(row)? {
            r.push(wide(cell)?);
            total += r.last().map_or(0, WxString::len) + 1;
            if total > LIMIT {
                return Err("too many cells or units".into());
            }
        }
        out.push(r);
    }
    Ok(out)
}
fn rows_out(rows: &[Vec<WxString>]) -> Value {
    json!(rows
        .iter()
        .map(|r| r.iter().map(WxString::units).collect::<Vec<_>>())
        .collect::<Vec<_>>())
}
fn bytes(v: &Value) -> Result<Vec<u8>> {
    let s = text(v)?;
    if s.len() % 2 != 0
        || s.len() / 2 > LIMIT
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("invalid bytes".into());
    }
    s.as_bytes()
        .chunks_exact(2)
        .map(|c| {
            std::str::from_utf8(c)
                .ok()
                .and_then(|s| u8::from_str_radix(s, 16).ok())
                .ok_or_else(|| "invalid bytes".into())
        })
        .collect()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Default)]
struct Conversions {
    utf8_locale: bool,
    asserts: Vec<&'static str>,
}
impl CsvConversions for Conversions {
    fn to_std_string(&mut self, text: &WxString) -> common_io::Result<Vec<u8>> {
        if !self.utf8_locale {
            return Ok(if text.units().iter().all(|&u| (0..=127).contains(&u)) {
                text.units().iter().map(|&u| u as u8).collect()
            } else {
                Vec::new()
            });
        }
        // glibc wcstombs in a UTF-8 locale accepts extended UTF-8 up to INT_MAX,
        // but rejects surrogates and negative wchar_t. No replacement characters.
        let mut out = Vec::new();
        for &unit in text.units() {
            if unit < 0 || (0xD800..=0xDFFF).contains(&unit) {
                return Ok(Vec::new());
            }
            let code = unit as u32;
            if code <= 127 {
                out.push(code as u8);
                continue;
            }
            let count = if code <= 0x7FF {
                2
            } else if code <= 0xFFFF {
                3
            } else if code <= 0x1FFFFF {
                4
            } else if code <= 0x3FFFFFF {
                5
            } else {
                6
            };
            let prefix = [0u8, 0, 0xC0, 0xE0, 0xF0, 0xF8, 0xFC];
            out.push(prefix[count] | (code >> (6 * (count - 1))) as u8);
            for shift in (0..count - 1).rev() {
                out.push(0x80 | ((code >> (shift * 6)) & 63) as u8);
            }
        }
        Ok(out)
    }
    fn decode_utf8_range(&mut self, bytes: &[u8]) -> common_io::Result<WxString> {
        Ok(WxString::from_utf8_range(bytes)?)
    }
    fn utf8_string(&mut self, units: &[i32]) -> common_io::Result<Vec<u8>> {
        let mut handler = |_at: &kicad_font::wx_conv::WxAssert| {
            self.asserts.push("wxOnAssert");
            Ok(())
        };
        match kicad_font::wx_conv::strict_utf8(units, &mut handler) {
            Ok(value) => Ok(value.unwrap_or_default()),
            Err(_) => Err(Error::Alloc),
        }
    }
}
#[derive(Default)]
struct StreamState {
    capacity: u64,
    data: Vec<u8>,
    last: usize,
    error: u8,
    events: Vec<Value>,
}
#[derive(Clone)]
struct Recording(Rc<RefCell<StreamState>>);
impl OutputStream for Recording {
    fn write(&mut self, bytes: &[u8]) -> common_io::Result<()> {
        let mut s = self.0.borrow_mut();
        // wxOutputStream::Write resets LastWrite and attempts every request,
        // even after a preceding short write. Native comparison checks this.
        s.last = 0;
        let count = (s.capacity - s.data.len() as u64).min(bytes.len() as u64) as usize;
        s.data.extend_from_slice(&bytes[..count]);
        s.last = count;
        if count < bytes.len() {
            s.error = 2;
        }
        s.events.push(json!({"request":hex(bytes),"written":count}));
        Ok(())
    }
}

struct MemoryFile {
    events: Rc<RefCell<Vec<Value>>>,
    asserts: Rc<RefCell<Vec<&'static str>>>,
    mode: String,
    bytes: Vec<u8>,
    pos: u64,
    eof: bool,
    error: bool,
    text: wx_text_host::TextInput,
}
impl Drop for MemoryFile {
    fn drop(&mut self) {
        self.events.borrow_mut().push(json!({"op":"close"}));
    }
}
impl MemoryFile {
    fn stream_error(&self) -> u8 {
        if self.error {
            3
        } else if self.eof {
            1
        } else {
            0
        }
    }
    fn read_bytes(&mut self, buffer: &mut [u8]) -> usize {
        if self.mode == "directory" {
            return 0;
        }
        let count = buffer
            .len()
            .min(self.bytes.len().saturating_sub(self.pos as usize));
        if count < buffer.len() {
            self.eof = true;
        }
        if count > 0 {
            buffer[..count]
                .copy_from_slice(&self.bytes[self.pos as usize..self.pos as usize + count]);
            self.pos += count as u64;
        }
        count
    }
}
impl InputFile for MemoryFile {
    fn is_ok(&mut self) -> common_io::Result<bool> {
        let value = self.mode != "missing" && !self.error;
        self.events
            .borrow_mut()
            .push(json!({"op":"is_ok","value":value}));
        Ok(value)
    }
    fn eof(&mut self) -> common_io::Result<bool> {
        self.events
            .borrow_mut()
            .push(json!({"op":"eof","value":self.eof}));
        Ok(self.eof)
    }
    fn length(&mut self) -> common_io::Result<i64> {
        let value = if self.mode == "directory" {
            // The qualified glibc 2.39 / wx 3.2.4 file host reports LONG_MAX
            // for a directory. Newer diagnostic hosts can return -1 instead.
            i64::MAX
        } else {
            self.bytes.len() as i64
        };
        self.events
            .borrow_mut()
            .push(json!({"op":"length","value":value}));
        Ok(value)
    }
    fn seek_start(&mut self, offset: i64) -> common_io::Result<i64> {
        let value = if offset < 0 {
            -1
        } else {
            self.pos = offset as u64;
            self.eof = false;
            offset
        };
        self.events
            .borrow_mut()
            .push(json!({"op":"seek","offset":offset,"value":value}));
        Ok(value)
    }
    fn read(&mut self, buffer: &mut [u8]) -> common_io::Result<usize> {
        let count = self.read_bytes(buffer);
        self.events.borrow_mut().push(json!({"op":"read","size":buffer.len(),"last":count,"error":self.stream_error(),"data":hex(&buffer[..count])}));
        Ok(count)
    }
    fn read_all(&mut self, buffer: &mut [u8]) -> common_io::Result<bool> {
        let count = if buffer.is_empty() {
            self.asserts.borrow_mut().push("wxOnAssert");
            0
        } else {
            self.read_bytes(buffer)
        };
        let value = count == buffer.len();
        self.events.borrow_mut().push(json!({"op":"read_all","size":buffer.len(),"last":count,"value":value,"error":self.stream_error(),"data":hex(&buffer[..count])}));
        Ok(value)
    }
    fn read_line(&mut self) -> common_io::Result<WxString> {
        if self.mode == "directory" {
            self.error = true;
            self.eof = false;
            self.events
                .borrow_mut()
                .push(json!({"op":"read_line","value":[]}));
            return Ok(WxString::new());
        }
        let line =
            self.text
                .read_line(&self.bytes, &mut self.pos, &mut self.eof, &mut self.error)?;
        self.events
            .borrow_mut()
            .push(json!({"op":"read_line","value":line.units()}));
        Ok(line)
    }
    fn trim_left(&mut self, text: &WxString) -> common_io::Result<WxString> {
        let units = text.units();
        let start = units
            .iter()
            .position(|&u| !matches!(u, 9..=13 | 32))
            .unwrap_or(units.len());
        self.events
            .borrow_mut()
            .push(json!({"op":"trim","right":false,"value":&units[start..]}));
        Ok(WxString::from_units(&units[start..])?)
    }
}
struct Files {
    events: Rc<RefCell<Vec<Value>>>,
    asserts: Rc<RefCell<Vec<&'static str>>>,
    mode: String,
    bytes: Vec<u8>,
}
impl FileHost for Files {
    type File = MemoryFile;
    fn open(&mut self, _path: &WxString, _quiet: bool) -> common_io::Result<MemoryFile> {
        self.events
            .borrow_mut()
            .push(json!({"op":"open","quiet":_quiet}));
        Ok(MemoryFile {
            events: Rc::clone(&self.events),
            asserts: Rc::clone(&self.asserts),
            mode: self.mode.clone(),
            bytes: self.bytes.clone(),
            pos: 0,
            eof: false,
            error: false,
            text: wx_text_host::TextInput::default(),
        })
    }
    fn hash_to_string(&mut self, hash: &Hash128) -> common_io::Result<WxString> {
        Ok(WxString::from_utf8_range(hash.to_hex_string().as_bytes())?)
    }
}
fn run(v: &Value) -> Result<Value> {
    if !v.is_object() || v.get("op").is_none() {
        return Err("expected op".into());
    }
    let op = text(&v["op"])?;
    let mut conv = Conversions::default();
    match op {
        "write" => {
            keys(v, &["op", "capacity", "steps"])?;
            let state = Rc::new(RefCell::new(StreamState {
                capacity: unsigned(&v["capacity"])?,
                ..Default::default()
            }));
            let mut stream = Recording(Rc::clone(&state));
            let mut writer = CsvWriter::new(&mut stream)?;
            let mut states = Vec::new();
            for step in array(&v["steps"])? {
                if !step.is_object() || step.get("op").is_none() {
                    return Err("expected op".into());
                }
                match text(&step["op"])? {
                    action @ ("delimiter" | "escape") => {
                        keys(step, &["op", "value"])?;
                        let value = wide(&step["value"])?;
                        if action == "delimiter" {
                            writer.set_delimiter(&value)?;
                        } else {
                            writer.set_escape(&value)?;
                        }
                    }
                    "line" => {
                        keys(step, &["op", "cols"])?;
                        let cols = array(&step["cols"])?
                            .iter()
                            .map(wide)
                            .collect::<Result<Vec<_>>>()?;
                        writer.write_line(&cols, &mut conv)?;
                    }
                    "lines" => {
                        keys(step, &["op", "rows"])?;
                        writer.write_lines(&rows(&step["rows"])?, &mut conv)?;
                    }
                    "reset" => {
                        keys(step, &["op"])?;
                        state.borrow_mut().error = 0;
                    }
                    _ => return Err("unknown writer action".into()),
                }
                let s = state.borrow();
                states.push(
                    json!({"data":hex(&s.data),"last":s.last,"error":s.error,"ok":s.error==0}),
                );
            }
            Ok(json!({"states":states,"writes":state.borrow().events,"asserts":conv.asserts}))
        }
        "decode" => {
            keys(v, &["op", "text", "initial", "locale"])?;
            let input = wide(&v["text"])?;
            let mut data = rows(&v["initial"])?;
            conv.utf8_locale = match text(&v["locale"])? {
                "C" => false,
                "C.UTF-8" => true,
                _ => return Err("unknown locale".into()),
            };
            let value = common_io::auto_decode_csv(&input, &mut data, &mut conv)?;
            Ok(json!({"value":value,"data":rows_out(&data),"asserts":conv.asserts}))
        }
        "prefix" | "header" | "hash" => {
            match op {
                "prefix" => keys(v, &["op", "mode", "bytes", "prefix", "ignore"]),
                "header" => keys(v, &["op", "mode", "bytes", "header", "offset"]),
                _ => keys(v, &["op", "mode", "bytes"]),
            }?;
            let mode = text(&v["mode"])?;
            let data = bytes(&v["bytes"])?;
            let prefix = if op == "prefix" {
                wide(&v["prefix"])?
            } else {
                WxString::new()
            };
            let ignore = if op == "prefix" {
                boolean(&v["ignore"])?
            } else {
                false
            };
            let header = if op == "header" {
                bytes(&v["header"])?
            } else {
                Vec::new()
            };
            let offset = if op == "header" {
                unsigned(&v["offset"])?
            } else {
                0
            };
            if !["file", "missing", "directory"].contains(&mode) {
                return Err("unknown file mode".into());
            }
            if op == "prefix" && mode == "directory" && ignore {
                return Err("nonterminating directory prefix probe".into());
            }
            // This exact forced-UTF8 buffer never advances on the qualified wx
            // host. Keep it a harness liveness control, not a production result.
            if op == "prefix"
                && mode == "file"
                && ignore
                && data.starts_with(&[0xef, 0xbb, 0xbf, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff])
            {
                return Err("nonterminating BOM prefix probe".into());
            }
            let mut host = Files {
                events: Rc::new(RefCell::new(Vec::new())),
                asserts: Rc::new(RefCell::new(Vec::new())),
                mode: mode.into(),
                bytes: data,
            };
            let path = WxString::new();
            let value = match op {
                "prefix" => json!(common_io::file_starts_with_prefix(
                    &mut host, &path, &prefix, ignore
                )?),
                "header" => json!(common_io::file_has_binary_header(
                    &mut host, &path, &header, offset
                )?),
                _ => json!(common_io::file_hash_mmh3(&mut host, &path)?
                    .as_ref()
                    .map(WxString::units)),
            };
            Ok(
                json!({"value":value,"asserts":*host.asserts.borrow(),"events":*host.events.borrow()}),
            )
        }
        _ => Err("unknown op".into()),
    }
}
include!("dispatch.rs");
