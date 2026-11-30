// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.application.thin.replacement.p004` (the inline bodies of
//! `richio.h`, `stroke_params.h`, `stroke_params_parser.h` and `template_fieldnames.h`). It
//! mirrors `port/oracle/shims/include_thin_p004.cpp`: the same requests, validation order and
//! messages, and the same refusals.
//!
//! Requests (`input` objects):
//!
//! - `{"op": "constants"}`: the limits, enumerators, field lists and (untranslated) labels.
//! - `{"op": "line_reader", "fixture": FIXTURE, "calls": [NAME...]}`: a fixture reader of the
//!   fixture's `kind` (`base`, `file`, `string`, `inputstream`) whose protected members are set
//!   from the request (the constructors are deferred, so the fixture stands in for them), then
//!   each inline body: `get_source`, `line`, `char_ptr`, `line_number`, `length` through the
//!   `LINE_READER&` / `dyn LineReader`, and `rewind` through `FILE_LINE_READER`. The reply is the
//!   results and the fixture's state.
//! - `{"op": "line_reader_construct", "kind": KIND, ...}`: a genuine reader constructor and
//!   `ReadLine` calls, deferred to `common.application.ui.p033`.
//! - `{"op": "string_formatter", "args": [RESERVE[, QUOTE]], "calls": [CALL...]}`: the genuine
//!   `STRING_FORMATTER` constructor (its default arguments when omitted), its inline members,
//!   `Finish` through `OUTPUTFORMATTER&`, and at most one out-of-line call, last (deferred).
//! - `{"op": "stroke", "args": [...], "calls": [CALL...]}`: `STROKE_PARAMS`.
//! - `{"op": "template_fieldname", "ctor": ...}` and `{"op": "templates"}`: the constructors.
//! - `{"op": "parser", "reader": null|READER, "iu_per_mm": N}`: `STROKE_PARAMS_PARSER`'s
//!   constructor, deferred at its reader or its generated base.
//!
//! Texts are arrays of signed 32-bit `wchar_t` units, byte strings lower-case hex, `double`s the
//! 16 lower-case hex digits of their bits. See `AUDIT.md`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use std::rc::Rc;

use kicad_gal::Color4D;
use kicad_include_thin::richio::{
    FileHandle, FileHost, FileLineReader, InputStreamHandle, InputStreamLineReader, LineReader,
    LineReaderExt, LineReaderState, OutputFormatter, OutputFormatterExt, StringFormatter,
    StringLineReader, DEFAULT_QUOTE_CHAR, LINE_READER_LINE_DEFAULT_MAX,
    LINE_READER_LINE_INITIAL_SIZE, OUTPUTFMTBUFZ,
};
use kicad_include_thin::stroke_params::{
    default_line_style_label, default_wire_style_label, indeterminate_style, LineStyle,
    StrokeParams, WireStyle,
};
use kicad_include_thin::stroke_params_parser::StrokeParamsParser;
use kicad_include_thin::template_fieldnames::{
    FieldT, Scope, TemplateFieldname, Templates, Translation, GLOBALLABEL_MANDATORY_FIELDS,
    MANDATORY_FIELDS, SHEET_MANDATORY_FIELDS,
};
use kicad_include_thin::{ThinError, UNIT};
use kicad_kiplatform::printing::Untranslated;
use kicad_map_helpers::{WChar, WxString};
use serde_json::{json, Map, Value};

const MAX_UNITS: usize = 4096;
const MAX_BYTES: usize = 4096;
const MAX_CAPACITY: i64 = 4096;
const MAX_RESERVE: i64 = 65536;
const MAX_CALLS: usize = 32;
const MAX_READS: i64 = 8;
const MAX_NEST: i64 = 64;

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

impl From<ThinError> for Error {
    fn from(e: ThinError) -> Self {
        match e {
            ThinError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            ThinError::Undefined { upstream } => Self::Invalid(format!("undefined: {upstream}")),
            other => Self::Invalid(format!("unexpected outcome: {other}")),
        }
    }
}

type Result<T> = core::result::Result<T, Error>;

// Request fields --------------------------------------------------------------------------------

fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}

fn field<'a>(v: &'a Value, name: &str) -> Result<&'a Value> {
    v.as_object()
        .and_then(|o| o.get(name))
        .ok_or_else(|| Error::Invalid("unexpected or missing field".into()))
}

fn text(v: &Value, name: &str) -> Result<String> {
    field(v, name)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("expected string: {name}").into())
}

fn boolean(v: &Value, name: &str) -> Result<bool> {
    field(v, name)?
        .as_bool()
        .ok_or_else(|| format!("expected boolean: {name}").into())
}

/// A JSON integer within `[min, max]`.
fn integer(v: &Value, min: i64, max: i64, name: &str) -> Result<i64> {
    let message = || Error::Invalid(format!("integer out of range: {name}"));
    if let Some(u) = v.as_u64() {
        return i64::try_from(u)
            .ok()
            .filter(|&n| n <= max && n >= min)
            .ok_or_else(message);
    }
    v.as_i64()
        .filter(|&n| n >= min && n <= max)
        .ok_or_else(message)
}

fn int32(v: &Value, name: &str) -> Result<i32> {
    i32::try_from(integer(v, i64::from(i32::MIN), i64::from(i32::MAX), name)?)
        .map_err(|_| format!("integer out of range: {name}").into())
}

fn uint32(v: &Value, name: &str) -> Result<u32> {
    u32::try_from(integer(v, 0, i64::from(u32::MAX), name)?)
        .map_err(|_| format!("integer out of range: {name}").into())
}

fn decode_bits(v: &Value) -> Result<f64> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| "invalid hex".into())
}

fn bits(v: f64) -> Value {
    json!(format!("{:016x}", v.to_bits()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Lower-case hex of at most `max` bytes.
fn read_bytes(v: &Value, name: &str, max: usize) -> Result<Vec<u8>> {
    let s = v.as_str().ok_or_else(|| format!("expected hex: {name}"))?;
    if s.len() % 2 != 0
        || s.len() / 2 > max
        || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(format!("invalid hex: {name}").into());
    }
    (0..s.len() / 2)
        .map(|i| {
            s.get(2 * i..2 * i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(|| Error::Invalid(format!("invalid hex: {name}")))
        })
        .collect()
}

fn read_units(v: &Value, name: &str) -> Result<WxString> {
    let list = v
        .as_array()
        .filter(|a| a.len() <= MAX_UNITS)
        .ok_or_else(|| format!("expected units: {name}"))?;
    let units = list
        .iter()
        .map(|u| int32(u, name))
        .collect::<Result<Vec<WChar>>>()?;
    WxString::from_units(&units).map_err(|_| "allocation refused".into())
}

fn units_of(s: &WxString) -> Value {
    json!(s.units())
}

/// The bytes before the first nul, or all of them.
fn c_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    hex(bytes.get(..end).unwrap_or_default())
}

fn read_color(v: &Value) -> Result<Color4D> {
    keys(v, &["r", "g", "b", "a", "text"])?;
    let mut color = Color4D::new();
    color.r = decode_bits(field(v, "r")?)?;
    color.g = decode_bits(field(v, "g")?)?;
    color.b = decode_bits(field(v, "b")?)?;
    color.a = decode_bits(field(v, "a")?)?;
    let t = field(v, "text")?;
    if !t.is_null() {
        color.m_text = Some(Rc::new(read_units(t, "text")?));
    }
    Ok(color)
}

fn color_json(c: &Color4D) -> Value {
    json!({"r": bits(c.r), "g": bits(c.g), "b": bits(c.b), "a": bits(c.a),
           "text": c.m_text.as_deref().map_or(Value::Null, units_of)})
}

fn read_calls(v: &Value) -> Result<&Vec<Value>> {
    field(v, "calls")?
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or_else(|| "expected calls".into())
}

// Constants ---------------------------------------------------------------------------------------

fn named(values: &[(&str, i32)]) -> Value {
    Value::Array(values.iter().map(|(n, v)| json!([n, v])).collect())
}

fn field_list(fields: &[FieldT]) -> Value {
    Value::Array(fields.iter().map(|f| json!(f.0)).collect())
}

fn constants() -> Result<Value> {
    let mut host = Untranslated;
    let label = |r: core::result::Result<WxString, _>| -> Result<Value> {
        r.map(|s| units_of(&s))
            .map_err(|_| Error::Invalid("allocation refused".into()))
    };
    Ok(json!({
        "line_reader_line_default_max": LINE_READER_LINE_DEFAULT_MAX,
        "line_reader_line_initial_size": LINE_READER_LINE_INITIAL_SIZE,
        "outputfmtbufz": OUTPUTFMTBUFZ,
        "line_style": named(&[
            ("DEFAULT", LineStyle::DEFAULT.0), ("SOLID", LineStyle::SOLID.0),
            ("FIRST_TYPE", LineStyle::FIRST_TYPE.0), ("DASH", LineStyle::DASH.0),
            ("DOT", LineStyle::DOT.0), ("DASHDOT", LineStyle::DASHDOT.0),
            ("DASHDOTDOT", LineStyle::DASHDOTDOT.0), ("LAST_TYPE", LineStyle::LAST_TYPE.0)]),
        "wire_style": named(&[
            ("DEFAULT", WireStyle::DEFAULT.0), ("SOLID", WireStyle::SOLID.0),
            ("DASH", WireStyle::DASH.0), ("DOT", WireStyle::DOT.0),
            ("DASHDOT", WireStyle::DASHDOT.0), ("DASHDOTDOT", WireStyle::DASHDOTDOT.0)]),
        "field_t": named(&[
            ("USER", FieldT::USER.0), ("REFERENCE", FieldT::REFERENCE.0),
            ("VALUE", FieldT::VALUE.0), ("FOOTPRINT", FieldT::FOOTPRINT.0),
            ("DATASHEET", FieldT::DATASHEET.0), ("DESCRIPTION", FieldT::DESCRIPTION.0),
            ("INTERSHEET_REFS", FieldT::INTERSHEET_REFS.0), ("SHEET_NAME", FieldT::SHEET_NAME.0),
            ("SHEET_FILENAME", FieldT::SHEET_FILENAME.0), ("SHEET_USER", FieldT::SHEET_USER.0),
            ("SHEET_REF_SUFFIX", FieldT::SHEET_REF_SUFFIX.0)]),
        "mandatory_fields": field_list(&MANDATORY_FIELDS),
        "globallabel_mandatory_fields": field_list(&GLOBALLABEL_MANDATORY_FIELDS),
        "sheet_mandatory_fields": field_list(&SHEET_MANDATORY_FIELDS),
        "translation": named(&[
            ("UNTRANSLATED", Translation::Untranslated as i32),
            ("TRANSLATED", Translation::Translated as i32)]),
        "templates_scope": named(&[("PROJECT", Scope::PROJECT.0), ("GLOBAL", Scope::GLOBAL.0)]),
        "labels": {
            "default_line_style_label": label(default_line_style_label(&mut host))?,
            "default_wire_style_label": label(default_wire_style_label(&mut host))?,
            "indeterminate_style": label(indeterminate_style(&mut host))?,
        },
    }))
}

// Line readers ------------------------------------------------------------------------------------

/// The abstract `LINE_READER` made concrete for a fixture; its `ReadLine` is never called.
struct BaseReader {
    base: LineReaderState,
}

impl LineReader for BaseReader {
    fn line_reader(&self) -> &LineReaderState {
        &self.base
    }

    fn line_reader_mut(&mut self) -> &mut LineReaderState {
        &mut self.base
    }

    fn read_line(&mut self) -> kicad_include_thin::ThinResult<Option<&[u8]>> {
        Err(ThinError::Undefined {
            upstream: "the fixture ReadLine is never called",
        })
    }
}

/// The fixture `FILE`: its length, position and indicators.
#[derive(Clone, Copy, Debug)]
struct FixtureFile {
    position: u64,
    eof: bool,
    error: bool,
}

/// The C library over the one fixture file.
struct Files {
    file: Option<FixtureFile>,
}

impl FileHost for Files {
    fn rewind(&mut self, _file: FileHandle) {
        if let Some(file) = self.file.as_mut() {
            file.position = 0;
            file.eof = false;
            file.error = false;
        }
    }
}

fn file_state(file: Option<FixtureFile>) -> Value {
    file.map_or(
        Value::Null,
        |f| json!({"position": f.position, "eof": f.eof, "error": f.error}),
    )
}

fn line_pointer(pointer: Option<&[u8]>, line: Option<&[u8]>) -> Value {
    match (pointer, line) {
        (Some(p), Some(l)) => {
            let offset = (p.as_ptr() as usize).wrapping_sub(l.as_ptr() as usize);
            json!({"offset": offset, "c_string": c_string(p)})
        }
        _ => Value::Null,
    }
}

fn fixture_state(state: &LineReaderState) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("length".into(), json!(state.length));
    out.insert("line_num".into(), json!(state.line_num));
    out.insert(
        "line".into(),
        state.line.as_deref().map_or(Value::Null, |l| json!(hex(l))),
    );
    out.insert("capacity".into(), json!(state.capacity));
    out.insert("max_line_length".into(), json!(state.max_line_length));
    out.insert("source".into(), units_of(&state.source));
    out
}

enum Fixture {
    Base(BaseReader),
    File(FileLineReader),
    String(StringLineReader),
    Stream(InputStreamLineReader),
}

impl Fixture {
    fn reader(&self) -> &dyn LineReader {
        match self {
            Self::Base(r) => r,
            Self::File(r) => r,
            Self::String(r) => r,
            Self::Stream(r) => r,
        }
    }
}

fn line_reader_fixture(input: &Value) -> Result<Value> {
    keys(input, &["op", "fixture", "calls"])?;
    let f = field(input, "fixture")?;
    let kind = text(f, "kind")?;
    const COMMON: [&str; 7] = [
        "kind",
        "length",
        "line_num",
        "line",
        "capacity",
        "max_line_length",
        "source",
    ];
    let extras: &[&str] = match kind.as_str() {
        "base" => &[],
        "file" => &["own", "file"],
        "string" => &["lines", "ndx"],
        "inputstream" => &["stream"],
        _ => return Err("unknown reader kind".into()),
    };
    let names: Vec<&str> = COMMON.iter().chain(extras).copied().collect();
    keys(f, &names)?;

    let capacity = uint32(field(f, "capacity")?, "capacity")?;
    let length = uint32(field(f, "length")?, "length")?;
    let line_num = uint32(field(f, "line_num")?, "line_num")?;
    let max_line_length = uint32(field(f, "max_line_length")?, "max_line_length")?;
    let source = read_units(field(f, "source")?, "source")?;
    if i64::from(capacity) > MAX_CAPACITY {
        return Err("integer out of range: capacity".into());
    }
    let buffer_size = capacity as usize + 5;
    let line_value = field(f, "line")?;
    let line = if line_value.is_null() {
        None
    } else {
        let bytes = read_bytes(line_value, "line", MAX_BYTES + 5)?;
        if bytes.len() > buffer_size {
            return Err("line exceeds capacity + 5".into());
        }
        let mut buffer = bytes;
        buffer.resize(buffer_size, 0);
        Some(buffer)
    };

    let mut own = false;
    let mut file: Option<FixtureFile> = None;
    let mut lines = Vec::new();
    let mut ndx = 0usize;
    let mut stream = false;
    match kind.as_str() {
        "file" => {
            own = boolean(f, "own")?;
            let value = field(f, "file")?;
            if !value.is_null() {
                keys(value, &["content", "position", "eof"])?;
                let content = read_bytes(field(value, "content")?, "content", MAX_BYTES)?;
                let len = content.len() as i64;
                let position = integer(field(value, "position")?, 0, len, "position")?;
                let eof = boolean(value, "eof")?;
                if eof && position != len {
                    return Err("eof requires the end position".into());
                }
                file = Some(FixtureFile {
                    position: position as u64,
                    eof,
                    error: false,
                });
            }
        }
        "string" => {
            lines = read_bytes(field(f, "lines")?, "lines", MAX_BYTES)?;
            ndx = integer(field(f, "ndx")?, 0, lines.len() as i64, "ndx")? as usize;
        }
        "inputstream" => {
            let value = field(f, "stream")?;
            if !value.is_null() {
                read_bytes(value, "stream", MAX_BYTES)?;
                stream = true;
            }
        }
        _ => {}
    }

    let calls = read_calls(input)?;
    let mut names = Vec::new();
    for call in calls {
        let name = call.as_str().ok_or("expected call name")?;
        match name {
            "rewind" => {
                if kind != "file" {
                    return Err("rewind is no member of this reader".into());
                }
                if file.is_none() {
                    return Err("undefined: rewind( nullptr ) in FILE_LINE_READER::Rewind".into());
                }
            }
            "get_source" | "line" | "char_ptr" | "line_number" | "length" => {}
            _ => return Err("unknown call".into()),
        }
        names.push(name);
    }

    let base = LineReaderState {
        length,
        line_num,
        line,
        capacity,
        max_line_length,
        source,
    };
    let mut fixture = match kind.as_str() {
        "base" => Fixture::Base(BaseReader { base }),
        "file" => Fixture::File(FileLineReader {
            base,
            i_own: own,
            fp: file.map(|_| FileHandle(1)),
        }),
        "string" => Fixture::String(StringLineReader { base, lines, ndx }),
        _ => Fixture::Stream(InputStreamLineReader {
            base,
            stream: stream.then_some(InputStreamHandle(1)),
        }),
    };
    let mut files = Files { file };
    let mut results = Vec::new();
    for name in names {
        let reader = fixture.reader();
        let line = reader.line_reader().line.as_deref();
        results.push(match name {
            "get_source" => units_of(reader.get_source()),
            "line" => line_pointer(reader.line(), line),
            "char_ptr" => line_pointer(reader.as_char_ptr(), line),
            "line_number" => json!(reader.line_number()),
            "length" => json!(reader.length()),
            _ => {
                if let Fixture::File(r) = &mut fixture {
                    r.rewind(&mut files)?;
                }
                Value::Null
            }
        });
    }

    let mut state = fixture_state(fixture.reader().line_reader());
    match &fixture {
        Fixture::File(r) => {
            state.insert("own".into(), json!(r.i_own));
            state.insert("file".into(), file_state(files.file));
        }
        Fixture::String(r) => {
            state.insert("lines".into(), json!(hex(&r.lines)));
            state.insert("ndx".into(), json!(r.ndx));
        }
        Fixture::Stream(r) => {
            state.insert("stream".into(), json!(r.stream.is_some()));
        }
        Fixture::Base(_) => {}
    }
    Ok(json!({"calls": results, "state": state}))
}

/// The lengths of the first `reads` lines `FILE_LINE_READER::ReadLine` reads, newlines
/// included.
fn line_lengths(content: &[u8], reads: i64) -> Vec<usize> {
    let mut lengths = Vec::new();
    let mut start = 0usize;
    let mut i = 0;
    while i < reads && start < content.len() {
        let rest = content.get(start..).unwrap_or_default();
        let end = rest
            .iter()
            .position(|&b| b == b'\n')
            .map_or(content.len(), |n| start + n + 1);
        lengths.push(end - start);
        start = end;
        i += 1;
    }
    lengths
}

fn line_reader_construct(input: &Value) -> Result<Value> {
    let kind = text(input, "kind")?;
    match kind.as_str() {
        "base" => {
            keys(input, &["op", "kind", "max"])?;
            let max = field(input, "max")?;
            let max = if max.is_null() {
                LINE_READER_LINE_DEFAULT_MAX
            } else {
                uint32(max, "max")?
            };
            LineReaderState::new(max)?;
            Err("constructed a deferred reader".into())
        }
        "string" | "string_copy" => {
            if kind == "string" {
                keys(input, &["op", "kind", "text", "source", "reads"])?;
            } else {
                keys(
                    input,
                    &["op", "kind", "text", "source", "reads", "copy_reads"],
                )?;
            }
            let text = read_bytes(field(input, "text")?, "text", MAX_BYTES)?;
            let source = read_units(field(input, "source")?, "source")?;
            integer(field(input, "reads")?, 0, MAX_READS, "reads")?;
            if kind == "string_copy" {
                integer(field(input, "copy_reads")?, 0, MAX_READS, "copy_reads")?;
            }
            StringLineReader::new(&text, &source)?;
            Err("constructed a deferred reader".into())
        }
        "file" => {
            keys(
                input,
                &[
                    "op", "kind", "content", "name", "own", "start", "max", "reads",
                ],
            )?;
            let content = read_bytes(field(input, "content")?, "content", MAX_BYTES)?;
            let name = read_units(field(input, "name")?, "name")?;
            let own_value = field(input, "own")?;
            let start_value = field(input, "start")?;
            let max_value = field(input, "max")?;
            let reads = integer(field(input, "reads")?, 0, MAX_READS, "reads")?;
            if (own_value.is_null() && !start_value.is_null())
                || (start_value.is_null() && !max_value.is_null())
            {
                return Err("default arguments must be trailing".into());
            }
            let own = if own_value.is_null() {
                FileLineReader::DEFAULT_DO_OWN
            } else {
                own_value.as_bool() == Some(true)
            };
            if !own_value.is_null() && !own_value.is_boolean() {
                return Err("expected boolean: own".into());
            }
            let start = if start_value.is_null() {
                FileLineReader::DEFAULT_STARTING_LINE_NUMBER
            } else {
                uint32(start_value, "start")?
            };
            let max = if max_value.is_null() {
                LINE_READER_LINE_DEFAULT_MAX
            } else {
                uint32(max_value, "max")?
            };
            if max == u32::MAX && line_lengths(&content, reads).iter().any(|&n| n >= 5) {
                return Err(
                    "undefined: FILE_LINE_READER::ReadLine writes past m_line when \
                            aMaxLineLength is UINT_MAX"
                        .into(),
                );
            }
            FileLineReader::from_file(Some(FileHandle(1)), &name, own, start, max)?;
            Err("constructed a deferred reader".into())
        }
        "inputstream" => {
            keys(input, &["op", "kind", "content", "source", "reads"])?;
            read_bytes(field(input, "content")?, "content", MAX_BYTES)?;
            let source = read_units(field(input, "source")?, "source")?;
            integer(field(input, "reads")?, 0, MAX_READS, "reads")?;
            InputStreamLineReader::new(Some(InputStreamHandle(1)), &source)?;
            Err("constructed a deferred reader".into())
        }
        _ => Err("unknown reader kind".into()),
    }
}

// STRING_FORMATTER --------------------------------------------------------------------------------

fn deferred_call(name: &str) -> bool {
    matches!(
        name,
        "print" | "indent" | "quotes" | "quotew" | "get_quote_char" | "strip_useless"
    )
}

fn string_formatter(input: &Value) -> Result<Value> {
    keys(input, &["op", "args", "calls"])?;
    let args = field(input, "args")?
        .as_array()
        .filter(|a| a.len() <= 2)
        .ok_or("expected args")?;
    let reserve = match args.first() {
        Some(v) => int32(v, "reserve")?,
        None => OUTPUTFMTBUFZ,
    };
    let quote = match args.get(1) {
        Some(v) => i8::try_from(integer(v, -128, 127, "quote")?)
            .map_err(|_| Error::Invalid("integer out of range: quote".into()))?,
        None => DEFAULT_QUOTE_CHAR,
    };
    if i64::from(reserve) > MAX_RESERVE {
        return Err("harness limit: an OUTPUTFORMATTER buffer above 65536 bytes".into());
    }
    let calls = read_calls(input)?;
    for (i, call) in calls.iter().enumerate() {
        let name = text(call, "call")?;
        match name.as_str() {
            "get_string" | "clear" | "finish" | "strip_useless" => keys(call, &["call"])?,
            "append" | "assign" | "quotes" | "get_quote_char" => {
                keys(call, &["call", "bytes"])?;
                read_bytes(field(call, "bytes")?, "bytes", MAX_BYTES)?;
            }
            "quotew" => {
                keys(call, &["call", "units"])?;
                read_units(field(call, "units")?, "units")?;
            }
            "indent" => {
                keys(call, &["call", "nest"])?;
                integer(field(call, "nest")?, -MAX_NEST, MAX_NEST, "nest")?;
            }
            "print" => {
                keys(call, &["call", "nest", "text"])?;
                let nest = field(call, "nest")?;
                if !nest.is_null() {
                    integer(nest, -MAX_NEST, MAX_NEST, "nest")?;
                }
                read_bytes(field(call, "text")?, "text", MAX_BYTES)?;
            }
            _ => return Err("unknown call".into()),
        }
        if deferred_call(&name) && i + 1 != calls.len() {
            return Err("a call reaching an out-of-line body must be the last".into());
        }
    }

    let mut formatter = match StringFormatter::new(reserve, quote) {
        Ok(formatter) => formatter,
        Err(ThinError::LengthError { what, .. }) => {
            return Ok(json!({"threw": {"type": "std::length_error", "what": what}}));
        }
        Err(other) => return Err(other.into()),
    };
    let mut results = Vec::new();
    for call in calls {
        let name = text(call, "call")?;
        let empty = formatter.output_formatter().buffer().is_empty();
        results.push(match name.as_str() {
            "get_string" => json!(hex(formatter.get_string())),
            "append" => {
                let bytes = read_bytes(field(call, "bytes")?, "bytes", MAX_BYTES)?;
                formatter.mutable_string().extend_from_slice(&bytes);
                Value::Null
            }
            "assign" => {
                *formatter.mutable_string() =
                    read_bytes(field(call, "bytes")?, "bytes", MAX_BYTES)?;
                Value::Null
            }
            "clear" => {
                formatter.clear();
                Value::Null
            }
            "finish" => {
                let base: &mut dyn OutputFormatter = &mut formatter;
                json!(base.finish()?)
            }
            "strip_useless" => {
                // isspace( *i ) of a plain (signed) char: 0x80..=0xFE are negative and not EOF.
                if formatter
                    .get_string()
                    .iter()
                    .any(|&b| (0x80..=0xfe).contains(&b))
                {
                    return Err(
                        "undefined: isspace() of a negative char in STRING_FORMATTER::StripUseless"
                            .into(),
                    );
                }
                formatter.strip_useless()?;
                Value::Null
            }
            "quotes" => {
                let bytes = read_bytes(field(call, "bytes")?, "bytes", MAX_BYTES)?;
                let base: &dyn OutputFormatter = &formatter;
                json!(hex(&base.quotes(&bytes)?))
            }
            "quotew" => {
                let units = read_units(field(call, "units")?, "units")?;
                let base: &dyn OutputFormatter = &formatter;
                json!(hex(&base.quotew(&units)?))
            }
            "get_quote_char" => {
                let mut bytes = read_bytes(field(call, "bytes")?, "bytes", MAX_BYTES)?;
                let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                bytes.truncate(end);
                let wrapee = std::ffi::CString::new(bytes)
                    .map_err(|_| Error::Invalid("invalid hex: bytes".into()))?;
                let base: &dyn OutputFormatter = &formatter;
                let quote = base.get_quote_char(&wrapee)?;
                let member = base.output_formatter().quote_char().as_ptr();
                json!({"is_quote_char": core::ptr::eq(quote.as_ptr().cast::<i8>(), member),
                       "c_string": hex(quote.to_bytes())})
            }
            "indent" => {
                let nest = int32(field(call, "nest")?, "nest")?;
                if nest > 0 && empty {
                    return Err("undefined: &m_buffer[0] of an empty OUTPUTFORMATTER buffer".into());
                }
                let base: &mut dyn OutputFormatter = &mut formatter;
                json!(base.indent(nest)?)
            }
            _ => {
                let text = read_bytes(field(call, "text")?, "text", MAX_BYTES)?;
                if empty {
                    return Err("undefined: &m_buffer[0] of an empty OUTPUTFORMATTER buffer".into());
                }
                let _ = text;
                let fmt = c"%s";
                let base: &mut dyn OutputFormatter = &mut formatter;
                let nest = field(call, "nest")?;
                if nest.is_null() {
                    json!(base.print(fmt, &[])?)
                } else {
                    json!(base.print_nested(int32(nest, "nest")?, fmt, &[])?)
                }
            }
        });
    }
    let state = formatter.output_formatter();
    let quote_char = state.quote_char();
    let out = json!({
        "buffer_size": state.buffer().len(),
        "buffer_zero": state.buffer().iter().all(|&b| b == 0),
        "quote_char": [quote_char[0], quote_char[1]],
        "string": hex(formatter.get_string()),
    });
    // Dropped through the base: `virtual ~OUTPUTFORMATTER() {}`.
    let owner: Box<dyn OutputFormatter> = Box::new(formatter);
    drop(owner);
    Ok(json!({"calls": results, "state": out}))
}

// STROKE_PARAMS -----------------------------------------------------------------------------------

fn make_stroke(args: &Value) -> Result<StrokeParams> {
    let args = args
        .as_array()
        .filter(|a| a.len() <= 3)
        .ok_or("expected args")?;
    let arg = |i: usize| {
        args.get(i)
            .ok_or_else(|| Error::Invalid("expected args".into()))
    };
    Ok(match args.len() {
        0 => StrokeParams::default(),
        1 => StrokeParams::new(
            int32(arg(0)?, "width")?,
            StrokeParams::DEFAULT_LINE_STYLE,
            &Color4D::UNSPECIFIED,
        ),
        2 => StrokeParams::new(
            int32(arg(0)?, "width")?,
            LineStyle(int32(arg(1)?, "line_style")?),
            &Color4D::UNSPECIFIED,
        ),
        _ => {
            let width = int32(arg(0)?, "width")?;
            let style = LineStyle(int32(arg(1)?, "line_style")?);
            StrokeParams::new(width, style, &read_color(arg(2)?)?)
        }
    })
}

fn stroke_state(stroke: &StrokeParams) -> Value {
    json!({"width": stroke.get_width(), "line_style": stroke.get_line_style().0,
           "color": color_json(&stroke.get_color())})
}

fn stroke(input: &Value) -> Result<Value> {
    keys(input, &["op", "args", "calls"])?;
    let mut stroke = make_stroke(field(input, "args")?)?;
    let calls = read_calls(input)?;
    for call in calls {
        let name = text(call, "call")?;
        match name.as_str() {
            "get_width" | "get_line_style" | "get_color" | "eq_self" => keys(call, &["call"])?,
            "set_width" | "set_line_style" => {
                keys(call, &["call", "value"])?;
                int32(field(call, "value")?, "value")?;
            }
            "set_color" => {
                keys(call, &["call", "color"])?;
                read_color(field(call, "color")?)?;
            }
            "eq" | "ne" => {
                keys(call, &["call", "other"])?;
                make_stroke(field(call, "other")?)?;
            }
            _ => return Err("unknown call".into()),
        }
    }
    let mut results = Vec::new();
    for call in calls {
        let name = text(call, "call")?;
        results.push(match name.as_str() {
            "get_width" => json!(stroke.get_width()),
            "set_width" => {
                stroke.set_width(int32(field(call, "value")?, "value")?);
                Value::Null
            }
            "get_line_style" => json!(stroke.get_line_style().0),
            "set_line_style" => {
                stroke.set_line_style(LineStyle(int32(field(call, "value")?, "value")?));
                Value::Null
            }
            "get_color" => {
                let first = stroke.get_color();
                let second = stroke.get_color();
                let mut color = color_json(&first);
                let shared = matches!((&first.m_text, &second.m_text),
                                      (Some(a), Some(b)) if Rc::ptr_eq(a, b));
                if let Value::Object(map) = &mut color {
                    map.insert("text_shared".into(), json!(shared));
                }
                color
            }
            "set_color" => {
                stroke.set_color(&read_color(field(call, "color")?)?);
                Value::Null
            }
            "eq_self" => json!(stroke.equals(&stroke)),
            "eq" => json!(stroke.equals(&make_stroke(field(call, "other")?)?)),
            _ => json!(stroke.not_equals(&make_stroke(field(call, "other")?)?)),
        });
    }
    Ok(json!({"calls": results, "state": stroke_state(&stroke)}))
}

// TEMPLATE_FIELDNAME, TEMPLATES, STROKE_PARAMS_PARSER ---------------------------------------------

fn fieldname_state(field: &TemplateFieldname) -> Value {
    json!({"name": units_of(&field.name), "visible": field.visible, "url": field.url})
}

fn template_fieldname(input: &Value) -> Result<Value> {
    let ctor = text(input, "ctor")?;
    match ctor.as_str() {
        "default" => {
            keys(input, &["op", "ctor"])?;
            Ok(json!({"field": fieldname_state(&TemplateFieldname::new())}))
        }
        "name" => {
            keys(input, &["op", "ctor", "name"])?;
            let name = read_units(field(input, "name")?, "name")?;
            Ok(json!({"field": fieldname_state(&TemplateFieldname::from_name(&name)?)}))
        }
        "copy" => {
            keys(input, &["op", "ctor", "source"])?;
            let source = field(input, "source")?;
            keys(source, &["name", "visible", "url"])?;
            let mut original =
                TemplateFieldname::from_name(&read_units(field(source, "name")?, "name")?)?;
            original.visible = boolean(source, "visible")?;
            original.url = boolean(source, "url")?;
            let copy = TemplateFieldname::copy_from(&original)?;
            Ok(json!({"field": fieldname_state(&copy), "source": fieldname_state(&original)}))
        }
        _ => Err("unknown constructor".into()),
    }
}

fn templates(input: &Value) -> Result<Value> {
    keys(input, &["op"])?;
    let templates = Templates::new();
    let list = |l: &[TemplateFieldname]| Value::Array(l.iter().map(fieldname_state).collect());
    Ok(
        json!({"globals": list(templates.globals()), "project": list(templates.project()),
              "resolved": list(templates.resolved()),
              "resolved_dirty": templates.resolved_dirty()}),
    )
}

fn parser(input: &Value) -> Result<Value> {
    keys(input, &["op", "reader", "iu_per_mm"])?;
    let reader = field(input, "reader")?;
    let iu_per_mm = int32(field(input, "iu_per_mm")?, "iu_per_mm")?;
    let mut owned = None;
    if !reader.is_null() {
        keys(reader, &["text", "source"])?;
        let text = read_bytes(field(reader, "text")?, "text", MAX_BYTES)?;
        let source = read_units(field(reader, "source")?, "source")?;
        owned = Some(StringLineReader::new(&text, &source)?);
    }
    let parser =
        StrokeParamsParser::new(owned.as_mut().map(|r| r as &mut dyn LineReader), iu_per_mm)?;
    Ok(json!({"iu_per_mm": parser.iu_per_mm(), "reader_is_argument": true}))
}

fn run(input: &Value) -> Result<Value> {
    let op = text(input, "op")?;
    match op.as_str() {
        "constants" => {
            keys(input, &["op"])?;
            constants()
        }
        "line_reader" => line_reader_fixture(input),
        "line_reader_construct" => line_reader_construct(input),
        "string_formatter" => string_formatter(input),
        "stroke" => stroke(input),
        "template_fieldname" => template_fieldname(input),
        "templates" => templates(input),
        "parser" => parser(input),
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
    let shaped = keys(&request, &["unit", "case", "input"]).is_ok();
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
        Err(Error::Invalid(message)) => failure(unit, case, "invalid_input", &message),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => json!({"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner},
                     "unit":unit}),
    }
}

#[cfg(test)]
mod tests;
