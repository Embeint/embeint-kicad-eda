// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
pub mod c_host;
use kicad_string_utils::{
    self as s, escaping as e, numeric as n, pins as p, text as t, uri as u, Error, Result, WxString,
};
use serde_json::{json, Value};
pub const UNIT: &str = s::UNIT;
fn at<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&Value::Null)
}
fn fields(v: &Value, keys: &[&str]) -> Result<()> {
    if v.as_object()
        .is_none_or(|v| v.len() != keys.len() || keys.iter().any(|k| !v.contains_key(*k)))
    {
        Err(Error::Undefined("unexpected fields"))
    } else {
        Ok(())
    }
}
fn array(v: &Value, max: usize) -> Result<&[Value]> {
    v.as_array()
        .filter(|v| v.len() <= max)
        .map(Vec::as_slice)
        .ok_or(Error::Undefined("expected bounded array"))
}
fn integer(v: &Value) -> Result<i32> {
    i32::try_from(v.as_i64().ok_or(Error::Undefined("expected int32"))?)
        .map_err(|_| Error::Undefined("expected int32"))
}
fn uint(v: &Value) -> Result<u64> {
    v.as_u64()
        .or_else(|| v.as_i64().and_then(|n| u64::try_from(n).ok()))
        .ok_or(Error::Undefined("expected uint64"))
}
fn boolean(v: &Value) -> Result<bool> {
    v.as_bool().ok_or(Error::Undefined("expected boolean"))
}
fn text(v: &Value) -> Result<WxString> {
    WxString::from_units(
        &array(v, 32768)?
            .iter()
            .map(integer)
            .collect::<Result<Vec<_>>>()?,
    )
    .map_err(|_| Error::Alloc)
}
fn bytes(v: &Value) -> Result<Vec<u8>> {
    array(v, 65536)?
        .iter()
        .map(|v| u8::try_from(uint(v)?).map_err(|_| Error::Undefined("expected byte")))
        .collect()
}
fn number(v: &Value) -> Result<f64> {
    Ok(f64::from_bits(uint(v)?))
}
fn texts(values: &[WxString]) -> Value {
    json!(values.iter().map(WxString::units).collect::<Vec<_>>())
}
fn str_value(v: WxString) -> Value {
    json!({"text":v.units()})
}

struct Reader {
    data: Vec<u8>,
    position: usize,
    buffer: Vec<u8>,
}
impl s::host::LineReader for Reader {
    fn fgets(&mut self, size: i32) -> Result<bool> {
        if size <= 0 || self.position == self.data.len() {
            return Ok(false);
        }
        if size == 1 {
            return Err(Error::Limit("non-advancing fgets size"));
        }
        let cap = usize::try_from(size).map_err(|_| Error::Undefined("line capacity"))?;
        let mut line = Vec::new();
        while self.position < self.data.len() && line.len() < cap - 1 {
            let c = self.data[self.position];
            self.position += 1;
            line.push(c);
            if c == 10 {
                break;
            }
        }
        if cap > self.buffer.len() {
            return Err(Error::Undefined("line capacity"));
        }
        self.buffer[..line.len()].copy_from_slice(&line);
        self.buffer[line.len()] = 0;
        Ok(true)
    }
    fn line(&self) -> &[u8] {
        &self.buffer
    }
    fn line_mut(&mut self) -> &mut [u8] {
        &mut self.buffer
    }
}
fn operation(v: &Value, host: &mut c_host::CHost) -> Result<Value> {
    let op = at(v, "op")
        .as_str()
        .ok_or(Error::Undefined("missing operation"))?;
    macro_rules! check{($($name:expr),* $(,)?)=>{fields(v,&["op",$($name),*])?};}
    macro_rules! one {
        ($f:path) => {{
            check!("text");
            str_value($f(&text(at(v, "text"))?)?)
        }};
    }
    macro_rules! hosted {
        ($f:path) => {{
            check!("text");
            str_value($f(&text(at(v, "text"))?, host)?)
        }};
    }
    Ok(match op {
        "defaults" => {
            check!();
            let mut b = b"/".to_vec();
            let mut w = WxString::from_units(&[42]).map_err(|_| Error::Alloc)?;
            let mut z = WxString::from_units(&[49, 46, 48, 48, 48]).map_err(|_| Error::Alloc)?;
            t::replace_illegal_bytes_default(&mut b)?;
            t::replace_illegal_wide_default(&mut w)?;
            n::strip_trailing_zeros_default(&mut z, host)?;
            let a = WxString::from_units(&[97]).map_err(|_| Error::Alloc)?;
            let upper = WxString::from_units(&[65]).map_err(|_| Error::Alloc)?;
            json!({"wildcard":t::wildcard_default(&a,&upper,host)?,"compare":t::str_num_cmp_default(&a,&upper,host)?,"bytes":b,"wide":w.units(),"zeros":z.units(),"pins":texts(&p::expand_default(&WxString::from_units(&[91,49,44,50,93]).map_err(|_|Error::Alloc)?,host)?),"uri":u::path_to_file_uri_default(&WxString::from_units(&[126]).map_err(|_|Error::Alloc)?,host)?.units()})
        }
        "overbar" => one!(t::new_overbar),
        "unescape" => one!(e::unescape_string),
        "escape_html" => one!(e::escape_html),
        "escape_pin" => one!(p::escape_item),
        "title" => hosted!(t::title_caps),
        "initial" => hosted!(t::initial_caps),
        "unescape_html" => hosted!(e::unescape_html),
        "remove_html" => hosted!(e::remove_html_tags),
        "linkify" => hosted!(e::linkify_html),
        "normalize_uri" => hosted!(u::normalize_file_uri),
        "escape" => {
            check!("text", "context");
            let c = integer(at(v, "context"))?;
            if !(0..=15).contains(&c) {
                return Err(Error::Undefined("escape enum domain"));
            }
            str_value(e::escape_string(
                &text(at(v, "text"))?,
                e::EscapeContext(c as u8),
            )?)
        }
        "smart" => {
            check!("text");
            let mut x = text(at(v, "text"))?;
            let changed = t::smart_quotes(&mut x)?;
            json!({"text":x.units(),"changed":changed})
        }
        "graphemes" => {
            check!("text");
            json!({"texts":texts(&t::grapheme_clusters(&text(at(v,"text"))?,host)?)})
        }
        "escaped_utf8" => {
            check!("text");
            json!({"bytes":e::escaped_utf8(&text(at(v,"text"))?)?})
        }
        "from_utf8" => {
            check!("bytes", "length");
            str_value(e::from_utf8(
                &bytes(at(v, "bytes"))?,
                boolean(at(v, "length"))?,
                host,
            )?)
        }
        "from_null" => {
            check!();
            str_value(e::from_utf8_nullable(None, host)?)
        }
        "is_url" => {
            check!("text");
            json!({"value":e::is_url(&text(at(v,"text"))?,host)?})
        }
        "printable" => {
            check!("text");
            json!({"value":t::printable_count(&text(at(v,"text"))?)?})
        }
        "empty" => {
            check!("text");
            json!({"value":t::no_printable_chars(&text(at(v,"text"))?,host)?})
        }
        "full_filename" => {
            check!("text");
            json!({"value":t::full_filename_valid(&text(at(v,"text"))?,host)?})
        }
        "trailing" => {
            check!("text");
            json!({"value":t::trailing_int(&text(at(v,"text"))?,host)?})
        }
        "illegal" => {
            check!();
            str_value(t::illegal_chars()?)
        }
        "replace_bytes" => {
            check!("bytes", "replacement");
            let mut x = bytes(at(v, "bytes"))?;
            let changed = t::replace_illegal_bytes(&mut x, integer(at(v, "replacement"))?)?;
            json!({"bytes":x,"changed":changed})
        }
        "replace_wide" => {
            check!("text", "replacement");
            let mut x = text(at(v, "text"))?;
            let changed = t::replace_illegal_wide(&mut x, integer(at(v, "replacement"))?)?;
            json!({"text":x.units(),"changed":changed})
        }
        "split" => {
            check!("text", "splitter", "initial");
            let mut out = array(at(v, "initial"), 100)?
                .iter()
                .map(text)
                .collect::<Result<Vec<_>>>()?;
            t::split(&text(at(v, "text"))?, &mut out, integer(at(v, "splitter"))?)?;
            json!({"texts":texts(&out)})
        }
        "compare" => {
            check!("first", "second", "ignore");
            json!({"value":t::str_num_cmp(&text(at(v,"first"))?,&text(at(v,"second"))?,boolean(at(v,"ignore"))?,host)?})
        }
        "wildcard" => {
            check!("first", "second", "sensitive");
            json!({"value":t::wildcard(&text(at(v,"first"))?,&text(at(v,"second"))?,boolean(at(v,"sensitive"))?,host)?})
        }
        "value_compare" => {
            check!("first", "second");
            json!({"value":n::value_string_compare(&text(at(v,"first"))?,&text(at(v,"second"))?,host)?})
        }
        "modifier" => {
            check!("text", "bits");
            let mut value = number(at(v, "bits"))?;
            let ok = n::apply_modifier(&mut value, &text(at(v, "text"))?, host)?;
            json!({"value":ok,"bits":value.to_bits()})
        }
        "separators" => {
            check!("text");
            let mut x = text(at(v, "text"))?;
            let ok = n::convert_separators(&mut x, host)?;
            json!({"text":x.units(),"value":ok})
        }
        "split_number" => {
            check!("text");
            let (a, b, c) = n::split_string(&text(at(v, "text"))?, host)?;
            json!({"begin":a.units(),"digits":b.units(),"end":c.units(),"value":0})
        }
        "split_alias" => {
            check!("slots", "ids");
            let mut slots = array(at(v, "slots"), 16)?
                .iter()
                .map(text)
                .collect::<Result<Vec<_>>>()?;
            let ids = array(at(v, "ids"), 4)?;
            if ids.len() != 4 {
                return Err(Error::Undefined("split slot bounds"));
            }
            let ids = ids
                .iter()
                .map(|v| {
                    usize::try_from(uint(v)?).map_err(|_| Error::Undefined("split slot bounds"))
                })
                .collect::<Result<Vec<_>>>()?;
            let value = n::split_string_shared(&mut slots, ids[0], ids[1], ids[2], ids[3], host)?;
            json!({"slots":texts(&slots),"value":value})
        }
        "quacks" => {
            check!("text", "bits", "output");
            let mut value = number(at(v, "bits"))?;
            let out = boolean(at(v, "output"))?;
            let ok = n::quacks_like_a_duck(
                &text(at(v, "text"))?,
                if out { Some(&mut value) } else { None },
                host,
            )?;
            json!({"value":ok,"bits":value.to_bits()})
        }
        "strip_zeros" => {
            check!("text", "allowed");
            let mut x = text(at(v, "text"))?;
            let count = u32::try_from(uint(at(v, "allowed"))?)
                .map_err(|_| Error::Undefined("expected uint32"))?;
            n::strip_trailing_zeros(&mut x, count, host)?;
            str_value(x)
        }
        "format" => {
            check!("bits", "kind", "precision");
            let x = number(at(v, "bits"))?;
            match at(v, "kind").as_str() {
                Some("fmt") => json!({"bytes":n::format_double(x,host)?}),
                Some("trimmed") => str_value(n::format_trimmed_decimal(
                    x,
                    integer(at(v, "precision"))?,
                    host,
                )?),
                Some("ui") => {
                    struct F;
                    impl kicad_common::numeric_format::NumericFormatHost for F {
                        type Error = Error;
                        fn snprintf50(
                            &mut self,
                            f: kicad_common::numeric_format::PrintFormat,
                            n: f64,
                        ) -> Result<Vec<u8>> {
                            Ok(
                                kicad_common::numeric_format::c_locale_snprintf50(f, n)
                                    .into_bytes(),
                            )
                        }
                    }
                    json!({"bytes":n::ui_double_to_string(x,&mut F)?})
                }
                _ => return Err(Error::Undefined("format kind")),
            }
        }
        "pin_display" => {
            check!("text");
            json!({"texts":texts(&p::display_items(&text(at(v,"text"))?)?)})
        }
        "expand_pins" => {
            check!("text", "valid", "output");
            let mut valid = boolean(at(v, "valid"))?;
            let output = boolean(at(v, "output"))?;
            let out = p::expand(
                &text(at(v, "text"))?,
                if output { Some(&mut valid) } else { None },
                host,
            )?;
            json!({"texts":texts(&out),"valid":valid})
        }
        "path_uri" => {
            check!("text", "project");
            let project = boolean(at(v, "project"))?;
            if project {
                // UNPORTED(common.application.ui.p031): PROJECT::PROJECT
                return Err(Error::Unported {
                    unit: "common.application.ui.p031",
                    upstream: "PROJECT::PROJECT",
                });
            }
            str_value(u::path_to_file_uri(
                &text(at(v, "text"))?,
                if project { Some(1) } else { None },
                host,
            )?)
        }
        "clock" => {
            check!();
            str_value(t::current_iso_datetime(host)?)
        }
        "clock_script" => {
            check!("date");
            let values = array(at(v, "date"), 6)?;
            if values.len() != 6 {
                return Err(Error::Undefined("clock date domain"));
            }
            let mut date = [0; 6];
            for (i, v) in values.iter().enumerate() {
                date[i] = integer(v)?;
            }
            let [y, m, d, h, min, sec] = date;
            if !(1970..=2099).contains(&y)
                || !(1..=12).contains(&m)
                || !(0..=23).contains(&h)
                || !(0..=59).contains(&min)
                || !(0..=59).contains(&sec)
            {
                return Err(Error::Undefined("clock date domain"));
            }
            let days = [
                31,
                if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
                    29
                } else {
                    28
                },
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ];
            if d < 1 || d > days[(m - 1) as usize] {
                return Err(Error::Undefined("clock date domain"));
            }
            let previous = host.clock.replace(c_host::ClockScript { date, calls: 0 });
            let result = t::current_iso_datetime(host);
            let calls = host.clock.as_ref().map(|c| c.calls).unwrap_or(0);
            host.clock = previous;
            json!({"text":result?.units(),"clock_calls":calls})
        }
        "delimited" => {
            check!("bytes", "wide", "size");
            let mut source = bytes(at(v, "bytes"))?;
            source.push(0);
            let is_wide = boolean(at(v, "wide"))?;
            let size = integer(at(v, "size"))?;
            if !is_wide && size > 65536 {
                return Err(Error::Limit("delimiter capacity limit"));
            }
            if is_wide {
                let (x, n) = e::read_delimited_wide(&source, host)?;
                json!({"text":x.units(),"consumed":n})
            } else {
                let (x, n) = e::read_delimited_bytes(&source, size)?;
                json!({"bytes":x,"consumed":n})
            }
        }
        "delimited_alias" => {
            check!("buffer", "source", "destination", "size");
            let mut buf = bytes(at(v, "buffer"))?;
            let src = usize::try_from(uint(at(v, "source"))?)
                .map_err(|_| Error::Undefined("source offset"))?;
            let dst = usize::try_from(uint(at(v, "destination"))?)
                .map_err(|_| Error::Undefined("destination offset"))?;
            let consumed =
                e::read_delimited_in_buffer(&mut buf, src, dst, integer(at(v, "size"))?)?;
            json!({"buffer":buf,"consumed":consumed})
        }
        "purge" => {
            check!("buffer", "offset", "null");
            let mut buf = bytes(at(v, "buffer"))?;
            let offset = usize::try_from(uint(at(v, "offset"))?)
                .map_err(|_| Error::Undefined("purge offset"))?;
            let null = boolean(at(v, "null"))?;
            let result = t::str_purge(if null { None } else { Some(&mut buf) }, offset)?;
            json!({"buffer":buf,"offset":result})
        }
        "lines_alias" => {
            check!("bytes", "size", "word", "number", "count");
            let size = integer(at(v, "size"))?;
            if !(2..=64).contains(&size) {
                return Err(Error::Undefined("aliased line capacity"));
            }
            let word = uint(at(v, "word"))?;
            if word >= 16 {
                return Err(Error::Undefined("line counter bounds"));
            }
            let offset = word as usize * 4;
            let count = uint(at(v, "count"))?;
            if count > 1000 {
                return Err(Error::Limit("line request limit"));
            }
            let mut reader = Reader {
                data: bytes(at(v, "bytes"))?,
                position: 0,
                buffer: vec![0xcc; 64],
            };
            reader.buffer[offset..offset + 4]
                .copy_from_slice(&integer(at(v, "number"))?.to_ne_bytes());
            let mut out = Vec::new();
            for _ in 0..count {
                let base = reader.buffer.as_ptr();
                let returned = t::get_line_buffer_counter(&mut reader, size, offset)?;
                let same = returned.as_ref().map(|b| b.as_ptr() == base);
                let line = returned
                    .map(|b| b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())].to_vec());
                let number = i32::from_ne_bytes(
                    reader.buffer[offset..offset + 4]
                        .try_into()
                        .map_err(|_| Error::Undefined("line counter bounds"))?,
                );
                out.push(json!({"line":line,"position":reader.position,"number":number,"buffer":reader.buffer,"same":same}));
            }
            json!({"lines":out})
        }
        "lines" => {
            check!("bytes", "size", "number", "count");
            let data = bytes(at(v, "bytes"))?;
            let size = integer(at(v, "size"))?;
            if size > 65536 {
                return Err(Error::Limit("line capacity limit"));
            }
            let count = uint(at(v, "count"))?;
            if count > 1000 {
                return Err(Error::Limit("line request limit"));
            }
            let mut counter = if at(v, "number").is_null() {
                None
            } else {
                Some(integer(at(v, "number"))?)
            };
            let mut reader = Reader {
                data,
                position: 0,
                buffer: vec![0xcc; size.max(1) as usize],
            };
            let mut out = Vec::new();
            for _ in 0..count {
                let base = reader.buffer.as_ptr();
                let returned = t::get_line(&mut reader, size, counter.as_mut())?;
                let same = returned.as_ref().map(|b| b.as_ptr() == base);
                let line = returned
                    .map(|b| b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())].to_vec());
                out.push(json!({"line":line,"position":reader.position,"number":counter,"buffer":reader.buffer,"same":same}));
            }
            json!({"lines":out})
        }
        _ => return Err(Error::Undefined("unknown string operation")),
    })
}

#[cfg(test)]
mod tests;
fn run(input: &Value) -> Result<Value> {
    fields(input, &["steps"])?;
    let mut host = c_host::CHost::default();
    let mut out = Vec::new();
    for step in array(at(input, "steps"), 256)? {
        out.push(operation(step, &mut host)?);
    }
    Ok(json!({"steps":out}))
}
pub fn dispatch(line: &str) -> Value {
    let fail = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return fail(
                Value::Null,
                Value::Null,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    let unit = at(&request, "unit")
        .as_str()
        .map(|v| json!(v))
        .unwrap_or(Value::Null);
    let case = at(&request, "case")
        .as_str()
        .map(|v| json!(v))
        .unwrap_or(Value::Null);
    if fields(&request, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !at(&request, "input").is_object()
    {
        return fail(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return fail(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(at(&request, "input")) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(Error::Undefined(m) | Error::Limit(m)) => fail(unit, case, "invalid_input", m),
        Err(Error::Alloc) => fail(unit, case, "invalid_input", "allocation refused"),
        Err(Error::Unported {
            unit: owner,
            upstream,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
        }
    }
}
