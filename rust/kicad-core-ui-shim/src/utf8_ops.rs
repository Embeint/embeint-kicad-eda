// SPDX-License-Identifier: GPL-3.0-or-later
//! The `utf8.h` script: `UTF8` strings and `uni_iter`s, as the C++ adapter runs them.

use std::collections::BTreeMap;
use std::ffi::CStr;

use kicad_core::ui_header::UiResult;
use kicad_core::utf8::{StringId, UniIter, Utf8};
use kicad_map_helpers::wx_string::{WChar, WxString};
use serde_json::{json, Value};

use crate::{
    check_keys, field, hex_bytes, integer_in, narrow, read_array, read_bool, read_hex, read_i32,
    read_id, read_int, read_text, read_u64, undefined, Error, Res, MAX_ITEMS, MAX_STEPS,
};

/// The C string a `const char*` built from these bytes reads: up to the first NUL.
fn c_string(bytes: &[u8]) -> Res<Vec<u8>> {
    // Never fails; a Result keeps the call sites uniform.
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    let mut out = bytes.get(..end).unwrap_or_default().to_vec();
    out.push(0);
    Ok(out)
}

fn as_cstr(buffer: &[u8]) -> Res<&CStr> {
    CStr::from_bytes_with_nul(buffer).map_err(|_| "invalid C string".into())
}

pub(crate) fn wide_of(units: &Value) -> Res<Vec<WChar>> {
    let array = units
        .as_array()
        .filter(|a| a.len() <= MAX_ITEMS)
        .ok_or("expected units")?;
    array
        .iter()
        .map(|u| narrow(integer_in(u, i32::MIN.into(), i32::MAX.into(), "units")?))
        .collect()
}

#[derive(Clone, Copy)]
struct UIter {
    it: UniIter,
    owner: Option<i64>,
    valid: bool,
}

/// The `UTF8::uni_forward` callee the `uni_iter` bodies run: [`Utf8::uni_forward`] (deferred) in
/// production; tests pass a stand-in to exercise the continuation after it.
pub(crate) type Forward = fn(&[u8], bool) -> UiResult<(i32, Option<u32>)>;

/// A script string's identity: its id, never reused in one script (a destroyed string keeps it).
fn identity(id: i64) -> Res<StringId> {
    Ok(StringId(u64::try_from(id).map_err(|_| "invalid id")?))
}

struct Script {
    events: Vec<Value>,
    strings: BTreeMap<i64, Option<Utf8>>,
    iters: BTreeMap<i64, UIter>,
    forward: Forward,
}

impl Script {
    fn text(&self, step: &Value, name: &str) -> Res<i64> {
        let id = read_id(step, name)?;
        match self.strings.get(&id) {
            None => Err("unknown string".into()),
            Some(None) => undefined("using a destroyed string"),
            Some(Some(_)) => Ok(id),
        }
    }

    fn get(&self, id: i64) -> Res<&Utf8> {
        self.strings
            .get(&id)
            .and_then(Option::as_ref)
            .ok_or_else(|| "unknown string".into())
    }

    fn get_mut(&mut self, id: i64) -> Res<&mut Utf8> {
        self.strings
            .get_mut(&id)
            .and_then(Option::as_mut)
            .ok_or_else(|| "unknown string".into())
    }

    /// A non-const `std::string` member call invalidates the string's `uni_iter`s.
    fn mutate(&mut self, id: i64) {
        for record in self.iters.values_mut() {
            if record.owner == Some(id) {
                record.valid = false;
            }
        }
    }

    fn iterator(&self, step: &Value, name: &str) -> Res<UIter> {
        let id = read_id(step, name)?;
        let record = *self.iters.get(&id).ok_or("unknown uni_iter")?;
        if !record.valid {
            return undefined("invalidated uni_iter");
        }
        Ok(record)
    }

    fn store(&mut self, id: i64, it: UniIter, owner: Option<i64>) {
        self.iters.insert(
            id,
            UIter {
                it,
                owner,
                valid: true,
            },
        );
        let event = match owner {
            Some(owner) => json!(["uiter", id, owner, it.offset()]),
            None => json!(["uiter", id, null, null]),
        };
        self.events.push(event);
    }

    fn push(&mut self, event: Value) {
        self.events.push(event);
    }

    fn step(&mut self, step: &Value) -> Res<()> {
        let call = read_text(step, "call")?;
        match call {
            "new" => {
                let from = read_text(step, "from")?;
                let id = read_id(step, "s")?;
                if self.strings.contains_key(&id) {
                    return Err("string id in use".into());
                }
                let made = match from {
                    "default" => {
                        check_keys(step, &["call", "s", "from"])?;
                        Utf8::new()
                    }
                    "cstr" | "string" => {
                        check_keys(step, &["call", "s", "from", "bytes"])?;
                        let bytes = read_hex(field(step, "bytes")?, "bytes")?;
                        if from == "cstr" {
                            Utf8::from_c_str(as_cstr(&c_string(&bytes)?)?)?
                        } else {
                            Utf8::from_string(&bytes)?
                        }
                    }
                    "copy" => {
                        check_keys(step, &["call", "s", "from", "src"])?;
                        let src = self.text(step, "src")?;
                        self.get(src)?.try_clone()?
                    }
                    "wxstring" | "wchar" => {
                        check_keys(step, &["call", "s", "from", "units"])?;
                        let units = wide_of(field(step, "units")?)?;
                        if from == "wxstring" {
                            Utf8::from_wx_string(
                                &WxString::from_units(&units).map_err(|_| "allocation failed")?,
                            )?
                        } else {
                            Utf8::from_wchar(&units)?
                        }
                    }
                    _ => return Err("unknown constructor".into()),
                };
                self.strings.insert(id, Some(made));
                return Ok(());
            }
            "destroy" => {
                check_keys(step, &["call", "s"])?;
                let id = self.text(step, "s")?;
                self.mutate(id);
                self.strings.insert(id, None);
                return Ok(());
            }
            "unew" => {
                check_keys(step, &["call", "u"])?;
                let id = read_id(step, "u")?;
                self.store(id, UniIter::new(), None);
                return Ok(());
            }
            "ubegin" | "uend" => {
                check_keys(step, &["call", "s", "u"])?;
                let sid = self.text(step, "s")?;
                let s = self.get(sid)?;
                let it = if call == "ubegin" {
                    s.ubegin(identity(sid)?)
                } else {
                    s.uend(identity(sid)?)
                };
                let id = read_id(step, "u")?;
                self.store(id, it, Some(sid));
                return Ok(());
            }
            "ucopy" => {
                check_keys(step, &["call", "u", "v"])?;
                let record = self.iterator(step, "u")?;
                let id = read_id(step, "v")?;
                self.store(id, record.it, record.owner);
                return Ok(());
            }
            "uinc" | "upostinc" | "uderef" | "uarrow" => {
                let post = call == "upostinc";
                if post {
                    check_keys(step, &["call", "u", "v"])?;
                } else {
                    check_keys(step, &["call", "u"])?;
                }
                let record = self.iterator(step, "u")?;
                let Some(owner) = record.owner else {
                    return undefined("uni_forward reads through a null uni_iter");
                };
                let stepping = call == "uinc" || post;
                let size = self.get(owner)?.c_str().len();
                if stepping && record.it.offset() == Some(size) {
                    return undefined("uni_iter steps past the end");
                }
                let s = self.get(owner)?;
                let mut forward = self.forward;
                let mut it = record.it;
                let uid = read_id(step, "u")?;
                if post {
                    let before = s.post_increment_with(&mut it, &mut forward)?;
                    self.store(read_id(step, "v")?, before, Some(owner));
                    self.store(uid, it, Some(owner));
                } else if stepping {
                    s.increment_with(&mut it, &mut forward)?;
                    self.store(uid, it, Some(owner));
                } else {
                    let code = s.code_point_with(&it, &mut forward)?;
                    self.push(json!(["code", code]));
                }
                return Ok(());
            }
            "uminus" => {
                check_keys(step, &["call", "u", "n", "v"])?;
                let record = self.iterator(step, "u")?;
                let n = read_i32(step, "n")?;
                let moved = match record.owner {
                    None if n != 0 => return undefined("pointer arithmetic outside the string"),
                    None => record.it,
                    Some(owner) => self.get(owner)?.minus(&record.it, n).map_err(|_| {
                        Error::Invalid("undefined: pointer arithmetic outside the string".into())
                    })?,
                };
                let id = read_id(step, "v")?;
                self.store(id, moved, record.owner);
                return Ok(());
            }
            "ucmp" => {
                check_keys(step, &["call", "u", "v", "cmp"])?;
                let a = self.iterator(step, "u")?;
                let b = self.iterator(step, "v")?;
                let cmp = read_text(step, "cmp")?;
                let result = match cmp {
                    "eq" => a.it.equals(&b.it),
                    "ne" => a.it.not_equals(&b.it),
                    "lt" => a.it.less(&b.it)?,
                    "le" => a.it.less_equal(&b.it)?,
                    "gt" => a.it.greater(&b.it)?,
                    "ge" => a.it.greater_equal(&b.it)?,
                    _ => return Err("unknown comparison".into()),
                };
                self.push(json!(["cmp", result]));
                return Ok(());
            }
            "uni_forward" => {
                check_keys(step, &["call", "bytes", "result"])?;
                let bytes = read_hex(field(step, "bytes")?, "bytes")?;
                let want = read_bool(step, "result")?;
                let buffer = c_string(&bytes)?;
                let (count, result) = (self.forward)(&buffer, want)?;
                // The adapter's `unsigned result = 0` is reported when a result was asked for.
                let result = if want {
                    json!(result.unwrap_or(0))
                } else {
                    Value::Null
                };
                self.push(json!(["uni_forward", count, result]));
                return Ok(());
            }
            "is_utf8" => {
                check_keys(step, &["call", "bytes"])?;
                let bytes = read_hex(field(step, "bytes")?, "bytes")?;
                kicad_core::utf8::is_utf8(as_cstr(&c_string(&bytes)?)?)?;
                return Err("IsUTF8 returned".into());
            }
            _ => {}
        }

        // The members of one string.
        let sid = read_id(step, "s")?;
        self.text(step, "s")?;
        match call {
            "c_str" | "empty" | "length" | "size" | "as_string" | "bytes" | "clear" | "wx_str"
            | "to_wxstring" | "stream" => {
                check_keys(step, &["call", "s"])?;
                let s = self.get(sid)?;
                let event = match call {
                    "c_str" => {
                        let bytes = s.c_str();
                        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                        json!(["c_str", hex_bytes(bytes.get(..end).unwrap_or_default())])
                    }
                    "empty" => json!(["empty", s.empty()]),
                    "length" => json!(["length", s.length()]),
                    "size" => json!(["size", s.size()]),
                    "as_string" => json!(["string", hex_bytes(s.as_string())]),
                    "bytes" => json!(["bytes", hex_bytes(&s.bytes().copied().collect::<Vec<_>>())]),
                    "clear" => {
                        self.mutate(sid);
                        self.get_mut(sid)?.clear();
                        return Ok(());
                    }
                    "wx_str" => {
                        s.wx_str()?;
                        return Err("wx_str returned".into());
                    }
                    "to_wxstring" => {
                        s.to_wx_string()?;
                        return Err("operator wxString returned".into());
                    }
                    _ => {
                        let mut stream = ();
                        kicad_core::utf8::write_to_stream(&mut stream, s)?;
                        return Err("operator<< returned".into());
                    }
                };
                self.push(event);
            }
            "find" => {
                check_keys(step, &["call", "s", "c"])?;
                let c: u8 = narrow(read_int(step, "c", 0, 255)?)?;
                let found = self.get(sid)?.find(c);
                self.push(json!(["find", found]));
            }
            "find_from" => {
                check_keys(step, &["call", "s", "c", "pos"])?;
                let c: u8 = narrow(read_int(step, "c", 0, 255)?)?;
                let pos = read_u64(field(step, "pos")?, "pos")?;
                let found = self.get(sid)?.find_from(c, pos);
                self.push(json!(["find", found]));
            }
            "compare" | "eq_string" | "eq_cstr" => {
                check_keys(step, &["call", "s", "bytes"])?;
                let bytes = read_hex(field(step, "bytes")?, "bytes")?;
                let s = self.get(sid)?;
                let event = match call {
                    "compare" => json!(["compare", s.compare(&bytes)]),
                    "eq_string" => json!(["eq", s.eq_string(&bytes)]),
                    _ => json!(["eq", s.eq_c_str(as_cstr(&c_string(&bytes)?)?)]),
                };
                self.push(event);
            }
            "eq_utf8" | "ne_utf8" | "lt_utf8" | "gt_utf8" => {
                check_keys(step, &["call", "s", "t"])?;
                let tid = self.text(step, "t")?;
                let (s, t) = (self.get(sid)?, self.get(tid)?);
                let result = match call {
                    "eq_utf8" => s.eq_utf8(t),
                    "ne_utf8" => s.ne_utf8(t),
                    "lt_utf8" => s.lt_utf8(t),
                    _ => s.gt_utf8(t),
                };
                self.push(json!([call.get(..2).unwrap_or_default(), result]));
            }
            "find_first_of" | "find_first_of_from" => {
                let from = call == "find_first_of_from";
                if from {
                    check_keys(step, &["call", "s", "bytes", "pos"])?;
                } else {
                    check_keys(step, &["call", "s", "bytes"])?;
                }
                let bytes = read_hex(field(step, "bytes")?, "bytes")?;
                let pos = if from {
                    read_u64(field(step, "pos")?, "pos")?
                } else {
                    0
                };
                let found = self.get(sid)?.find_first_of(&bytes, pos);
                self.push(json!(["find", found]));
            }
            "append_utf8" | "assign" | "move_assign" => {
                check_keys(step, &["call", "s", "t"])?;
                let tid = self.text(step, "t")?;
                match call {
                    "append_utf8" | "assign" => {
                        let t = self.get(tid)?.try_clone()?;
                        self.mutate(sid);
                        let s = self.get_mut(sid)?;
                        if call == "append_utf8" {
                            s.append_utf8(&t)?;
                        } else {
                            s.assign(&t)?;
                        }
                    }
                    _ if sid == tid => {
                        // The self-move guard skips the std::string move entirely.
                        self.get_mut(sid)?.move_assign_self();
                    }
                    _ => {
                        self.mutate(sid);
                        self.mutate(tid);
                        let mut t = self.get_mut(tid).map(std::mem::take)?;
                        self.get_mut(sid)?.move_assign(&mut t);
                        *self.get_mut(tid)? = t;
                    }
                }
            }
            "append_char" | "assign_char" => {
                check_keys(step, &["call", "s", "c"])?;
                let c: u8 = narrow(read_int(step, "c", 0, 255)?)?;
                self.mutate(sid);
                let s = self.get_mut(sid)?;
                if call == "append_char" {
                    s.append_char(c)?;
                } else {
                    s.assign_char(c)?;
                }
            }
            "append_cstr" | "assign_cstr" | "assign_string" => {
                check_keys(step, &["call", "s", "bytes"])?;
                let bytes = read_hex(field(step, "bytes")?, "bytes")?;
                self.mutate(sid);
                let buffer = c_string(&bytes)?;
                let s = self.get_mut(sid)?;
                match call {
                    "append_cstr" => s.append_c_str(as_cstr(&buffer)?)?,
                    "assign_cstr" => s.assign_c_str(as_cstr(&buffer)?)?,
                    _ => s.assign_string(&bytes)?,
                };
            }
            "append_unicode" => {
                check_keys(step, &["call", "s", "w"])?;
                let w: u32 = narrow(read_int(step, "w", 0, u32::MAX.into())?)?;
                self.mutate(sid);
                self.get_mut(sid)?.append_unicode(w)?;
                return Err("operator+=( unsigned ) returned".into());
            }
            "assign_wxstring" => {
                check_keys(step, &["call", "s", "units"])?;
                let units = wide_of(field(step, "units")?)?;
                self.mutate(sid);
                let text = WxString::from_units(&units).map_err(|_| "allocation failed")?;
                self.get_mut(sid)?.assign_wx_string(&text)?;
                return Err("operator=( wxString ) returned".into());
            }
            "substr" => {
                let size = step.as_object().map_or(0, serde_json::Map::len);
                let (pos, len) = if size == 2 {
                    check_keys(step, &["call", "s"])?;
                    (0, kicad_core::utf8::NPOS)
                } else if size == 3 {
                    check_keys(step, &["call", "s", "pos"])?;
                    (
                        read_u64(field(step, "pos")?, "pos")?,
                        kicad_core::utf8::NPOS,
                    )
                } else {
                    check_keys(step, &["call", "s", "pos", "len"])?;
                    let pos = read_u64(field(step, "pos")?, "pos")?;
                    (pos, read_u64(field(step, "len")?, "len")?)
                };
                let event = match self.get(sid)?.substr(pos, len) {
                    Ok(out) => json!(["substr", hex_bytes(&out?)]),
                    Err(range) => json!(["out_of_range", range.what()]),
                };
                self.push(event);
            }
            _ => return Err("unknown call".into()),
        }
        Ok(())
    }
}

pub(crate) fn run(input: &Value) -> Res<Value> {
    run_with(input, Utf8::uni_forward)
}

/// [`run`] with the `uni_forward` callee supplied.
pub(crate) fn run_with(input: &Value, forward: Forward) -> Res<Value> {
    check_keys(input, &["op", "steps"])?;
    let steps = read_array(input, "steps", MAX_STEPS)?;
    let mut script = Script {
        events: Vec::new(),
        strings: BTreeMap::new(),
        iters: BTreeMap::new(),
        forward,
    };
    for step in steps {
        script.step(step)?;
    }
    Ok(json!({"events": script.events}))
}
