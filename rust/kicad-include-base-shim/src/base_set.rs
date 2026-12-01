// SPDX-License-Identifier: GPL-3.0-or-later
//! The `base_set` request: a program over eight `BASE_SET` slots. Each step answers one value
//! (`null` for a step that only mutates); the reply ends with every slot's state (its size and
//! blocks, read through `dynamic_bitset::data()`), so the unused bits of the last block are
//! compared too.
//!
//! Sizes and positions are at most [`MAX_BITS`]; a position may also be `SIZE_MAX`, whose
//! `pos + 1` wraps in the reference. Iterator positions are any `size_t`.

use crate::{
    boolean, bytes, get, hex_out, int, int64, keys, list, object, string, uint64, Error, Obj, Res,
    MAX_BITS, UNDEFINED,
};
use core::cmp::Ordering;
use kicad_include_base::base_set::{self as bs, BaseSet, SetBitsIterator, SetBitsReverseIterator};
use serde_json::{json, Value};

const SLOTS: usize = 8;

/// The refusal of `ParseHex` with `aStart` at the start of its buffer.
fn parse_hex_undefined() -> Error {
    Error::Invalid(format!("undefined: {}", bs::PARSE_HEX_BEFORE_BUFFER))
}

fn slot_index(v: &Value) -> Res<usize> {
    let n = int(v)?;
    usize::try_from(n)
        .ok()
        .filter(|&n| n < SLOTS)
        .ok_or_else(|| "slot out of range".into())
}

fn size(v: &Value) -> Res<u64> {
    let n = uint64(v)?;
    if n > MAX_BITS {
        return Err("integer out of range".into());
    }
    Ok(n)
}

fn position(v: &Value) -> Res<u64> {
    let n = uint64(v)?;
    if n > MAX_BITS && n != u64::MAX {
        return Err("integer out of range".into());
    }
    Ok(n)
}

fn filled<'a>(slots: &'a [Option<BaseSet>], v: &Value) -> Res<&'a BaseSet> {
    slots
        .get(slot_index(v)?)
        .and_then(Option::as_ref)
        .ok_or_else(|| "empty slot".into())
}

fn filled_mut<'a>(slots: &'a mut [Option<BaseSet>], v: &Value) -> Res<&'a mut BaseSet> {
    slots
        .get_mut(slot_index(v)?)
        .and_then(Option::as_mut)
        .ok_or_else(|| "empty slot".into())
}

fn store(slots: &mut [Option<BaseSet>], v: &Value, set: BaseSet) -> Res<()> {
    let slot = slots.get_mut(slot_index(v)?).ok_or("slot out of range")?;
    *slot = Some(set);
    Ok(())
}

pub(crate) fn state(set: &BaseSet) -> Value {
    json!({
        "size": set.size(),
        "blocks": Value::Array(set.blocks().iter().map(|&b| hex_out(b)).collect()),
    })
}

fn ordering(o: Ordering) -> i32 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// An iterator position: `"begin"`, `"end"` or a `size_t`.
fn iter_pos(set: &BaseSet, v: &Value) -> Res<u64> {
    match v.as_str() {
        Some("begin") => Ok(0),
        Some("end") => Ok(set.size()),
        Some(_) => Err("unknown position".into()),
        None => uint64(v),
    }
}

macro_rules! iterator_program {
    ($set:expr, $ty:ident, $a:expr, $b:expr, $add:expr, $deref:expr) => {{
        let a = bs::$ty::new($set, $a);
        let b = bs::$ty::new($set, $b);
        let diff = a.sub(&b)?;
        let eq = a == b;
        let cmp = a.partial_cmp(&b).map(ordering);
        let plus = a.add($add).pos();
        let mut inc = a;
        inc.inc();
        let deref = if $deref { json!(a.deref()?) } else { Value::Null };
        json!({
            "a": hex_out(a.pos()), "b": hex_out(b.pos()), "diff": diff, "eq": eq, "cmp": cmp,
            "plus": hex_out(plus), "inc": hex_out(inc.pos()), "deref": deref,
        })
    }};
}

fn step(slots: &mut [Option<BaseSet>], s: &Obj) -> Res<Value> {
    let name = string(get(s, "do")?)?;
    Ok(match name {
        "new" => {
            keys(s, &["do", "slot", "size"])?;
            let n = size(get(s, "size")?)?;
            store(slots, get(s, "slot")?, BaseSet::new(n)?)?;
            Value::Null
        }
        "default" => {
            keys(s, &["do", "slot"])?;
            store(slots, get(s, "slot")?, BaseSet::with_default_size()?)?;
            Value::Null
        }
        "copy" => {
            keys(s, &["do", "slot", "from"])?;
            let copy = filled(slots, get(s, "from")?)?.try_clone()?;
            store(slots, get(s, "slot")?, copy)?;
            Value::Null
        }
        "assign" => {
            keys(s, &["do", "slot", "from"])?;
            let copy = filled(slots, get(s, "from")?)?.try_clone()?;
            filled_mut(slots, get(s, "slot")?)?.assign_from(&copy)?;
            Value::Null
        }
        "set" | "reset" | "flip" => {
            keys(s, &["do", "slot", "pos"])?;
            let target = filled_mut(slots, get(s, "slot")?)?;
            let pos = position(get(s, "pos")?)?;
            match name {
                "set" => target.set(pos)?,
                "reset" => target.reset(pos)?,
                _ => target.flip(pos)?,
            };
            Value::Null
        }
        "set_value" => {
            keys(s, &["do", "slot", "pos", "value"])?;
            let target = filled_mut(slots, get(s, "slot")?)?;
            let pos = position(get(s, "pos")?)?;
            let value = boolean(get(s, "value")?)?;
            target.set_value(pos, value)?;
            Value::Null
        }
        "set_all" | "reset_all" | "flip_all" => {
            keys(s, &["do", "slot"])?;
            let target = filled_mut(slots, get(s, "slot")?)?;
            match name {
                "set_all" => target.set_all(),
                "reset_all" => target.reset_all(),
                _ => target.flip_all(),
            };
            Value::Null
        }
        "not" => {
            keys(s, &["do", "slot", "from"])?;
            let result = filled(slots, get(s, "from")?)?.not()?;
            store(slots, get(s, "slot")?, result)?;
            Value::Null
        }
        "and_assign" | "or_assign" | "xor_assign" => {
            keys(s, &["do", "slot", "other"])?;
            // `a op= a` reads the same blocks it writes; equal sizes make a copy equivalent.
            let other = filled(slots, get(s, "other")?)?.try_clone()?;
            let target = filled_mut(slots, get(s, "slot")?)?;
            match name {
                "and_assign" => target.and_assign(&other)?,
                "or_assign" => target.or_assign(&other)?,
                _ => target.xor_assign(&other)?,
            };
            Value::Null
        }
        "and" | "or" | "xor" => {
            keys(s, &["do", "slot", "lhs", "rhs"])?;
            let lhs = filled(slots, get(s, "lhs")?)?;
            let rhs = filled(slots, get(s, "rhs")?)?;
            let result = match name {
                "and" => bs::and(lhs, rhs)?,
                "or" => bs::or(lhs, rhs)?,
                _ => bs::xor(lhs, rhs)?,
            };
            store(slots, get(s, "slot")?, result)?;
            Value::Null
        }
        "resize" => {
            keys(s, &["do", "slot", "size", "value"])?;
            let target = filled_mut(slots, get(s, "slot")?)?;
            let n = size(get(s, "size")?)?;
            let value = boolean(get(s, "value")?)?;
            target.resize(n, value)?;
            Value::Null
        }
        "assign_index" => {
            keys(s, &["do", "slot", "pos", "value"])?;
            let target = filled_mut(slots, get(s, "slot")?)?;
            let pos = position(get(s, "pos")?)?;
            let value = boolean(get(s, "value")?)?;
            target.assign(pos, value)?;
            Value::Null
        }
        // Both unprefixed overloads point aStart at the start of the buffer; the aStart - 1
        // the parser forms is undefined and refused before the call.
        "parse_hex" => {
            keys(s, &["do", "slot", "bytes"])?;
            filled_mut(slots, get(s, "slot")?)?;
            bytes(get(s, "bytes")?)?;
            return Err(parse_hex_undefined());
        }
        "parse_hex_n" => {
            keys(s, &["do", "slot", "bytes", "count"])?;
            filled_mut(slots, get(s, "slot")?)?;
            let buffer = bytes(get(s, "bytes")?)?;
            let count = int(get(s, "count")?)?;
            // ParseHex reads aStart[aCount - 1] down to aStart[0].
            if count < 0 || usize::try_from(count).map_or(true, |n| n > buffer.len()) {
                return Err(UNDEFINED.into());
            }
            return Err(parse_hex_undefined());
        }
        // ParseHex( prefix + bytes + prefix.size(), count ): aStart inside a larger array, so
        // every pointer the parser forms is inside it (count is at most the bytes after aStart).
        "parse_hex_at" => {
            keys(s, &["do", "slot", "prefix", "bytes", "count"])?;
            let target = filled_mut(slots, get(s, "slot")?)?;
            let prefix = bytes(get(s, "prefix")?)?;
            let text = bytes(get(s, "bytes")?)?;
            let count = int(get(s, "count")?)?;
            if count < 0 || usize::try_from(count).map_or(true, |n| n > text.len()) {
                return Err("integer out of range".into());
            }
            if prefix.is_empty() {
                return Err(parse_hex_undefined());
            }
            let start = prefix.len();
            let mut buffer = prefix;
            buffer.extend_from_slice(&text);
            json!(target.parse_hex_at(&buffer, start, count)?)
        }
        "state" => {
            keys(s, &["do", "slot"])?;
            state(filled(slots, get(s, "slot")?)?)
        }
        "test" => {
            keys(s, &["do", "slot", "pos"])?;
            let set = filled(slots, get(s, "slot")?)?;
            json!(set.get(position(get(s, "pos")?)?)?)
        }
        "compare" | "lt" => {
            keys(s, &["do", "a", "b"])?;
            let a = filled(slots, get(s, "a")?)?;
            let b = filled(slots, get(s, "b")?)?;
            if name == "compare" {
                json!(a.compare(b))
            } else {
                json!(a.lt(b))
            }
        }
        "fmt_bin" | "fmt_hex" | "hash" | "set_bits" | "set_bits_reverse" => {
            keys(s, &["do", "slot"])?;
            let set = filled(slots, get(s, "slot")?)?;
            match name {
                "fmt_bin" => json!(set.fmt_bin()?),
                "fmt_hex" => json!(set.fmt_hex()?),
                "hash" => hex_out(set.std_hash()),
                "set_bits" => {
                    let mut out = Vec::new();
                    let mut it = set.set_bits_begin();
                    let end = set.set_bits_end();
                    while it != end {
                        out.push(json!(it.deref()));
                        it.inc();
                    }
                    Value::Array(out)
                }
                _ => {
                    let mut out = Vec::new();
                    let mut it = set.set_bits_rbegin()?;
                    let end = set.set_bits_rend()?;
                    while it != end {
                        out.push(json!(it.deref()));
                        it.inc()?;
                    }
                    Value::Array(out)
                }
            }
        }
        "set_bits_from" => {
            keys(s, &["do", "slot", "index", "steps"])?;
            let set = filled(slots, get(s, "slot")?)?;
            let index = uint64(get(s, "index")?)?;
            let steps = count(get(s, "steps")?)?;
            let mut it = SetBitsIterator::new(set, index);
            let end = set.set_bits_end();
            let mut out = vec![json!([hex_out(it.deref()), it == end])];
            for _ in 0..steps {
                it.inc();
                out.push(json!([hex_out(it.deref()), it == end]));
            }
            Value::Array(out)
        }
        "set_bits_reverse_from" => {
            keys(s, &["do", "slot", "index", "steps"])?;
            let set = filled(slots, get(s, "slot")?)?;
            let index = int64(get(s, "index")?)?;
            let steps = count(get(s, "steps")?)?;
            let mut it = SetBitsReverseIterator::new(set, index)?;
            let mut out = vec![json!(it.deref())];
            for _ in 0..steps {
                it.inc()?;
                out.push(json!(it.deref()));
            }
            Value::Array(out)
        }
        "iter" => {
            keys(s, &["do", "slot", "const", "a", "b", "add", "deref"])?;
            let set = filled(slots, get(s, "slot")?)?;
            let constant = boolean(get(s, "const")?)?;
            let a = iter_pos(set, get(s, "a")?)?;
            let b = iter_pos(set, get(s, "b")?)?;
            let add = int64(get(s, "add")?)?;
            let deref = boolean(get(s, "deref")?)?;
            if constant {
                iterator_program!(set, BaseSetConstIterator, a, b, add, deref)
            } else {
                iterator_program!(set, BaseSetIterator, a, b, add, deref)
            }
        }
        _ => return Err("unknown step".into()),
    })
}

/// A step count, at most LIMIT.
fn count(v: &Value) -> Res<usize> {
    let n = int(v)?;
    usize::try_from(n)
        .ok()
        .filter(|&n| n <= crate::LIMIT)
        .ok_or_else(|| Error::from("integer out of range"))
}

pub(crate) fn run(input: &Obj) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    let steps = list(get(input, "steps")?)?;
    let mut slots: Vec<Option<BaseSet>> = (0..SLOTS).map(|_| None).collect();
    let mut out = Vec::new();
    for s in steps {
        out.push(step(&mut slots, object(s)?)?);
    }
    let finals: Vec<Value> = slots
        .iter()
        .map(|s| s.as_ref().map_or(Value::Null, state))
        .collect();
    Ok(json!({"results": out, "slots": finals}))
}
