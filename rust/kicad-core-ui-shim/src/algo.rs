// SPDX-License-Identifier: GPL-3.0-or-later
//! The `kicad_algo.h` requests.

use std::cmp::Ordering;

use kicad_core::kicad_algo as alg;
use kicad_core::ui_header::WRAP_LOOP_LIMIT;
use serde_json::{json, Value};

use crate::{
    check_keys, field, integer_in, narrow, read_array, read_double, read_doubles, read_hex,
    read_i32, read_int, read_ints, read_text, read_u64, undefined, Assertions, Error, Res,
};

const I32: (i128, i128) = (i32::MIN as i128, i32::MAX as i128);
const I64: (i128, i128) = (i64::MIN as i128, i64::MAX as i128);

pub(crate) fn run_on_pair(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "pair"])?;
    let values: Vec<i64> = read_ints(input, "pair", I64.0, I64.1)?;
    let [first, second] = values[..] else {
        return Err("expected pair".into());
    };
    let mut pair = (first, second);
    let mut calls = Vec::new();
    alg::run_on_pair(&mut pair, |value| {
        calls.push(*value);
        *value = !*value;
        Ok::<(), ()>(())
    })
    .map_err(|()| Error::from("run_on_pair"))?;
    Ok(json!({"calls": calls, "pair": [pair.0, pair.1]}))
}

pub(crate) fn pairs(input: &Value, all: bool) -> Res<Value> {
    check_keys(input, &["op", "values"])?;
    let mut values: Vec<i32> = read_ints(input, "values", I32.0, I32.1)?;
    if all && values.len() > 256 {
        return Err("harness limit: too many values".into());
    }
    let mut calls = Vec::new();
    let record = |a: &mut i32, b: &mut i32| {
        calls.push(json!([*a, *b]));
        *a ^= *b;
        Ok::<(), ()>(())
    };
    let done = if all {
        alg::for_all_pairs(&mut values, record)
    } else {
        alg::adjacent_pairs(&mut values, record)
    };
    done.map_err(|()| Error::from("pairs"))?;
    Ok(json!({"calls": calls, "values": values}))
}

pub(crate) fn contains(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "kind", "values", "value"])?;
    let result = match read_text(input, "kind")? {
        "int" => {
            let values: Vec<i32> = read_ints(input, "values", I32.0, I32.1)?;
            alg::contains(&values, read_i32(input, "value")?)
        }
        "double" => {
            let values = read_doubles(input, "values")?;
            alg::contains(&values, read_double(field(input, "value")?, "value")?)
        }
        _ => return Err("unknown kind".into()),
    };
    Ok(json!({"result": result}))
}

pub(crate) fn pair_contains(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "kind", "pair", "value"])?;
    let kind = read_text(input, "kind")?;
    let pair_values = read_array(input, "pair", 2)?;
    let [p0, p1] = &pair_values[..] else {
        return Err("expected pair".into());
    };
    let result = if kind == "i64_i64" || kind == "i64_i32" {
        let first: i64 = narrow(integer_in(p0, I64.0, I64.1, "pair")?)?;
        let second: i64 = narrow(integer_in(p1, I64.0, I64.1, "pair")?)?;
        let pair = (first, second);
        if kind == "i64_i64" {
            let value: i64 = narrow(read_int(input, "value", I64.0, I64.1)?)?;
            alg::pair_contains(&pair, value)?
        } else {
            alg::pair_contains(&pair, read_i32(input, "value")?)?
        }
    } else {
        let first: i32 = narrow(integer_in(p0, I32.0, I32.1, "pair")?)?;
        let second: i32 = narrow(integer_in(p1, I32.0, I32.1, "pair")?)?;
        let pair = (first, second);
        match kind {
            "i32_f64" => {
                let value = read_double(field(input, "value")?, "value")?;
                let t = value.trunc();
                if !(-2147483648.0..2147483648.0).contains(&t) {
                    return undefined("static_cast<int>( double ) out of range");
                }
                alg::pair_contains(&pair, value)?
            }
            "i32_i64" => {
                let value: i64 = narrow(read_int(input, "value", I64.0, I64.1)?)?;
                alg::pair_contains(&pair, value)?
            }
            "i32_u32" => {
                let value: u32 = narrow(read_int(input, "value", 0, u32::MAX.into())?)?;
                alg::pair_contains(&pair, value)?
            }
            _ => return Err("unknown kind".into()),
        }
    };
    Ok(json!({"result": result}))
}

const LIMIT_MESSAGE: &str = "harness limit: a wrap loop exceeds 2^28 iterations";
const NON_TERMINATING: &str = "a wrap loop makes no progress and never terminates";

/// The refusals of `within_wrapped_range`'s loops, simulated as the C++ adapter does.
trait WrapCheck: Copy + PartialOrd {
    fn check_subtract(x: &mut Self, wrap: Self) -> Res<()>;
    fn check_add(x: &mut Self, wrap: Self) -> Res<()>;
}

macro_rules! integral_check {
    ($($t:ty),*) => {$(
        impl WrapCheck for $t {
            fn check_subtract(x: &mut Self, wrap: Self) -> Res<()> {
                if *x >= wrap {
                    if i128::from(*x) / i128::from(wrap) > i128::from(WRAP_LOOP_LIMIT) {
                        return Err(LIMIT_MESSAGE.into());
                    }
                    *x %= wrap;
                }
                Ok(())
            }

            fn check_add(x: &mut Self, wrap: Self) -> Res<()> {
                if *x < 0 {
                    let count = (-i128::from(*x) + i128::from(wrap) - 1) / i128::from(wrap);
                    if count > i128::from(WRAP_LOOP_LIMIT) {
                        return Err(LIMIT_MESSAGE.into());
                    }
                    let r = *x % wrap;
                    *x = if r == 0 { 0 } else { r + wrap };
                }
                Ok(())
            }
        }
    )*};
}

integral_check!(i32, i64);

impl WrapCheck for f64 {
    fn check_subtract(x: &mut Self, wrap: Self) -> Res<()> {
        let mut steps = 0u64;
        while *x >= wrap {
            let next = *x - wrap;
            if next == *x {
                return undefined(NON_TERMINATING);
            }
            steps += 1;
            if steps > WRAP_LOOP_LIMIT {
                return Err(LIMIT_MESSAGE.into());
            }
            *x = next;
        }
        Ok(())
    }

    fn check_add(x: &mut Self, wrap: Self) -> Res<()> {
        let mut steps = 0u64;
        while *x < 0.0 {
            let next = *x + wrap;
            if next == *x {
                return undefined(NON_TERMINATING);
            }
            steps += 1;
            if steps > WRAP_LOOP_LIMIT {
                return Err(LIMIT_MESSAGE.into());
            }
            *x = next;
        }
        Ok(())
    }
}

fn wrapped<T: WrapCheck + alg::WrapValue>(
    val: T,
    min: T,
    max: T,
    wrap: T,
    host: &Assertions,
) -> Res<bool> {
    if wrap > <T as alg::WrapValue>::ZERO {
        let (mut mx, mut mn, mut v) = (max, min, val);
        T::check_subtract(&mut mx, wrap)?;
        T::check_add(&mut mx, wrap)?;
        T::check_subtract(&mut mn, wrap)?;
        T::check_add(&mut mn, wrap)?;
        T::check_add(&mut v, wrap)?;
        T::check_subtract(&mut v, wrap)?;
    }
    Ok(alg::within_wrapped_range(val, min, max, wrap, &mut |at| {
        host.on_assert(at)
    })?)
}

pub(crate) fn within_wrapped_range(input: &Value, host: &Assertions) -> Res<Value> {
    check_keys(input, &["op", "kind", "val", "min", "max", "wrap"])?;
    let result = match read_text(input, "kind")? {
        "int" => {
            let r = |n| read_i32(input, n);
            let (val, min, max, wrap) = (r("val")?, r("min")?, r("max")?, r("wrap")?);
            wrapped(val, min, max, wrap, host)?
        }
        "int64" => {
            let r = |n| -> Res<i64> { narrow(read_int(input, n, I64.0, I64.1)?) };
            let (val, min, max, wrap) = (r("val")?, r("min")?, r("max")?, r("wrap")?);
            wrapped(val, min, max, wrap, host)?
        }
        "double" => {
            let r = |n| read_double(field(input, n)?, n);
            let (val, min, max, wrap) = (r("val")?, r("min")?, r("max")?, r("wrap")?);
            wrapped(val, min, max, wrap, host)?
        }
        _ => return Err("unknown kind".into()),
    };
    Ok(json!({"result": result}))
}

pub(crate) fn remove_duplicates(input: &Value, op: &str) -> Res<Value> {
    if op == "remove_duplicates" {
        check_keys(input, &["op", "values"])?;
        let mut values: Vec<i32> = read_ints(input, "values", I32.0, I32.1)?;
        alg::remove_duplicates(&mut values);
        return Ok(json!({"values": values}));
    }
    check_keys(input, &["op", "values", "modulus"])?;
    let mut values: Vec<i32> = read_ints(input, "values", I32.0, I32.1)?;
    let modulus: i32 = narrow(read_int(input, "modulus", 1, 1000)?)?;
    let mut calls = Vec::new();
    alg::remove_duplicates_by(&mut values, |a, b| {
        calls.push(json!([*a, *b]));
        a % modulus == b % modulus
    });
    Ok(json!({"calls": calls, "values": values}))
}

pub(crate) fn signbit(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "kind", "value"])?;
    let kind = read_text(input, "kind")?;
    let v = field(input, "value")?;
    let result = match kind {
        "i8" => alg::signbit::<i8>(narrow(integer_in(
            v,
            i8::MIN.into(),
            i8::MAX.into(),
            "value",
        )?)?),
        "i32" => alg::signbit::<i32>(narrow(integer_in(v, I32.0, I32.1, "value")?)?),
        "i64" => alg::signbit::<i64>(narrow(integer_in(v, I64.0, I64.1, "value")?)?),
        "u32" => alg::signbit::<u32>(narrow(integer_in(v, 0, u32::MAX.into(), "value")?)?),
        "u64" => alg::signbit::<u64>(read_u64(v, "value")?),
        _ => return Err("unknown kind".into()),
    };
    Ok(json!({"result": result}))
}

pub(crate) fn longest_common_subset(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "kind", "a", "b"])?;
    let result = match read_text(input, "kind")? {
        "int" => {
            let a: Vec<i32> = read_ints(input, "a", I32.0, I32.1)?;
            let b: Vec<i32> = read_ints(input, "b", I32.0, I32.1)?;
            if a.len() > 512 || b.len() > 512 {
                return Err("harness limit: containers above 512 elements".into());
            }
            alg::longest_common_subset(&a, &b)?
        }
        "string" => {
            let a = read_hex(field(input, "a")?, "a")?;
            let b = read_hex(field(input, "b")?, "b")?;
            if a.len() > 512 || b.len() > 512 {
                return Err("harness limit: containers above 512 elements".into());
            }
            alg::longest_common_subset(&a, &b)?
        }
        _ => return Err("unknown kind".into()),
    };
    Ok(json!({"result": result}))
}

pub(crate) fn lexicographical(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "kind", "a", "b"])?;
    let total = |a: &i32, b: &i32| Some(a.cmp(b));
    let result = match read_text(input, "kind")? {
        "int_int" => {
            let a: Vec<i32> = read_ints(input, "a", I32.0, I32.1)?;
            let b: Vec<i32> = read_ints(input, "b", I32.0, I32.1)?;
            alg::lexicographical_compare_three_way(a.iter(), b.iter(), |x, y| total(x, y))
        }
        "double_double" => {
            let a = read_doubles(input, "a")?;
            let b = read_doubles(input, "b")?;
            alg::lexicographical_compare_three_way(a, b, |x: &f64, y: &f64| x.partial_cmp(y))
        }
        "int_double" => {
            let a: Vec<i32> = read_ints(input, "a", I32.0, I32.1)?;
            let b = read_doubles(input, "b")?;
            // int <=> double converts the int to double (exactly).
            alg::lexicographical_compare_three_way(a, b, |x: &i32, y: &f64| {
                f64::from(*x).partial_cmp(y)
            })
        }
        "char_char" => {
            // char is signed on the reference's x86-64.
            let a = read_hex(field(input, "a")?, "a")?;
            let b = read_hex(field(input, "b")?, "b")?;
            let signed = |v: &u8| i8::from_ne_bytes([*v]);
            alg::lexicographical_compare_three_way(a, b, |x: &u8, y: &u8| {
                Some(signed(x).cmp(&signed(y)))
            })
        }
        "uchar_uchar" => {
            let a = read_hex(field(input, "a")?, "a")?;
            let b = read_hex(field(input, "b")?, "b")?;
            alg::lexicographical_compare_three_way(a, b, |x: &u8, y: &u8| Some(x.cmp(y)))
        }
        _ => return Err("unknown kind".into()),
    };
    let _: Option<Ordering> = None;
    Ok(json!({"result": result}))
}
