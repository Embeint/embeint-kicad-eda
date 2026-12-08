// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_router::primitives::{
    self, Error, LayerRange, LocalTimeMillis, MouseTrailTracer, NativeNumber, Range, RangedNum,
    TimeLimit,
};
use serde_json::{json, Value};
type Result<T> = core::result::Result<T, Error>;
fn invalid<T>(s: &'static str) -> Result<T> {
    Err(Error::Undefined(s))
}
fn fields(v: &Value, names: &[&str]) -> Result<()> {
    if v.as_object()
        .is_none_or(|v| v.len() != names.len() || names.iter().any(|n| !v.contains_key(*n)))
    {
        return invalid("unexpected fields");
    }
    Ok(())
}
fn at<'a>(v: &'a Value, n: &str) -> &'a Value {
    v.get(n).unwrap_or(&Value::Null)
}
fn array(v: &Value, max: usize) -> Result<&[Value]> {
    v.as_array()
        .filter(|v| v.len() <= max)
        .map(Vec::as_slice)
        .ok_or(Error::Undefined("expected bounded array"))
}
fn int(v: &Value) -> Result<i64> {
    v.as_i64().ok_or(Error::Undefined("expected int64"))
}
fn uint(v: &Value) -> Result<u64> {
    v.as_u64()
        .or_else(|| v.as_i64().and_then(|v| u64::try_from(v).ok()))
        .ok_or(Error::Undefined("expected uint64"))
}
fn i32v(v: &Value) -> Result<i32> {
    i32::try_from(int(v)?).map_err(|_| Error::Undefined("expected int32"))
}
fn operation(v: &Value) -> Result<&str> {
    at(v, "op")
        .as_str()
        .ok_or(Error::Undefined("missing operation"))
}
trait Scalar: NativeNumber {
    fn read(v: &Value) -> Result<Self>;
    fn encode(self) -> Value;
}
macro_rules! signed {
    ($($t:ty),*)=>{$(impl Scalar for $t {
        fn read(v:&Value)->Result<Self>{Self::try_from(int(v)?).map_err(|_|Error::Undefined("scalar out of range"))}
        fn encode(self)->Value{json!(self)}
    })*};
}
macro_rules! unsigned {
    ($($t:ty),*)=>{$(impl Scalar for $t {
        fn read(v:&Value)->Result<Self>{Self::try_from(uint(v)?).map_err(|_|Error::Undefined("scalar out of range"))}
        fn encode(self)->Value{json!(self)}
    })*};
}
signed!(i32, i64);
unsigned!(u32, u64);
impl Scalar for f32 {
    fn read(v: &Value) -> Result<Self> {
        Ok(Self::from_bits(
            u32::try_from(uint(v)?).map_err(|_| Error::Undefined("scalar out of range"))?,
        ))
    }
    fn encode(self) -> Value {
        json!(self.to_bits())
    }
}
impl Scalar for f64 {
    fn read(v: &Value) -> Result<Self> {
        Ok(Self::from_bits(uint(v)?))
    }
    fn encode(self) -> Value {
        json!(self.to_bits())
    }
}
fn read_range<T: Scalar>(v: &Value) -> Result<Range<T>> {
    if v.is_null() {
        return Ok(Range::new());
    }
    let a = array(v, 2)?;
    if a.len() != 2 {
        return invalid("expected two range bounds");
    }
    Ok(Range::between(T::read(&a[0])?, T::read(&a[1])?))
}
fn numeric<T: Scalar>(input: &Value) -> Result<Value> {
    fields(input, &["kind", "type", "init", "steps"])?;
    let steps = array(at(input, "steps"), 4096)?;
    let mut trace = Vec::new();
    if at(input, "kind") == "range" {
        let mut range = read_range::<T>(at(input, "init"))?;
        for step in steps {
            let name = operation(step)?;
            let mut value = Value::Null;
            match name {
                "grow" | "inside" => {
                    fields(step, &["op", "value"])?;
                    let n = T::read(at(step, "value"))?;
                    if name == "grow" {
                        range.grow(n);
                    } else {
                        value = json!(range.inside(&n));
                    }
                }
                "overlaps" => {
                    fields(step, &["op", "range"])?;
                    value = json!(range.overlaps(&read_range::<T>(at(step, "range"))?));
                }
                "min" | "max" | "defined" => {
                    fields(step, &["op"])?;
                    value = match name {
                        "min" => range.min()?.encode(),
                        "max" => range.max()?.encode(),
                        _ => json!(range.defined()),
                    };
                }
                _ => return invalid("unknown range operation"),
            }
            let bounds = if range.defined() {
                json!([range.min()?.encode(), range.max()?.encode()])
            } else {
                Value::Null
            };
            trace.push(json!({"defined":range.defined(),"bounds":bounds,"value":value}));
        }
    } else {
        let mut number = if at(input, "init").is_null() {
            RangedNum::<T>::default()
        } else {
            let a = array(at(input, "init"), 3)?;
            if a.is_empty() {
                return invalid("expected one to three number arguments");
            }
            RangedNum::new(
                T::read(&a[0])?,
                a.get(1).map(T::read).transpose()?.unwrap_or(T::ZERO),
                a.get(2).map(T::read).transpose()?.unwrap_or(T::ZERO),
            )
        };
        for step in steps {
            let name = operation(step)?;
            let mut answer = Value::Null;
            let mut same = Value::Null;
            match name {
                "assign" | "matches" => {
                    fields(step, &["op", "value"])?;
                    let n = T::read(at(step, "value"))?;
                    if name == "assign" {
                        let before = core::ptr::from_ref(&number);
                        same = json!(core::ptr::eq(before, number.assign(n)));
                    } else {
                        answer = json!(number.matches(&n)?);
                    }
                }
                "value" | "convert" => {
                    fields(step, &["op"])?;
                    answer = number.value().encode();
                }
                _ => return invalid("unknown number operation"),
            }
            trace.push(json!({"value":number.value().encode(),"answer":answer,"same":same}));
        }
    }
    Ok(json!({"steps":trace}))
}
fn layer(v: &Value) -> Result<LayerRange> {
    if v.is_null() {
        return Ok(LayerRange::new());
    }
    if v.is_array() {
        let a = array(v, 2)?;
        if a.len() != 2 {
            return invalid("expected two layer bounds");
        }
        Ok(LayerRange::between(i32v(&a[0])?, i32v(&a[1])?))
    } else {
        Ok(LayerRange::single(i32v(v)?))
    }
}
struct Script<'a> {
    times: &'a [Value],
    used: usize,
}
impl LocalTimeMillis for Script<'_> {
    fn local_time_millis(&mut self) -> Result<i64> {
        let v = self.times.get(self.used).ok_or(Error::ClockExhausted)?;
        self.used += 1;
        int(v)
    }
}
fn run(input: &Value) -> Result<Value> {
    let kind = at(input, "kind")
        .as_str()
        .ok_or(Error::Undefined("unknown program kind"))?;
    match kind {
        "range" | "number" => match at(input, "type").as_str() {
            Some("i32") => numeric::<i32>(input),
            Some("i64") => numeric::<i64>(input),
            Some("u32") => numeric::<u32>(input),
            Some("u64") => numeric::<u64>(input),
            Some("f32") => numeric::<f32>(input),
            Some("f64") => numeric::<f64>(input),
            _ => invalid("unknown scalar type"),
        },
        "layer" => {
            fields(input, &["kind", "init", "steps"])?;
            let mut current = layer(at(input, "init"))?;
            let mut trace = Vec::new();
            for step in array(at(input, "steps"), 4096)? {
                let name = operation(step)?;
                let mut value = Value::Null;
                match name {
                    "all" => {
                        fields(step, &["op"])?;
                        current = LayerRange::all();
                    }
                    "contains" => {
                        fields(step, &["op", "value"])?;
                        value = json!(current.overlaps_layer(i32v(at(step, "value"))?));
                    }
                    "copy" | "assign" | "merge" | "intersection" | "overlaps" | "equal"
                    | "not_equal" => {
                        fields(step, &["op", "range"])?;
                        let other = layer(at(step, "range"))?;
                        match name {
                            "copy" => current = other,
                            "assign" => {
                                let before = core::ptr::from_ref(&current);
                                value = json!(core::ptr::eq(before, current.assign(&other)));
                            }
                            "merge" => current.merge(other),
                            "intersection" => current = current.intersection(other),
                            "overlaps" => value = json!(current.overlaps(other)),
                            "equal" => value = json!(current == other),
                            _ => value = json!(current != other),
                        }
                    }
                    _ => return invalid("unknown layer operation"),
                }
                trace.push(json!({"start":current.start(),"end":current.end(),"multi":current.is_multilayer(),"value":value}));
            }
            Ok(json!({"steps":trace}))
        }
        "timer" => {
            fields(input, &["kind", "limit", "clock", "steps"])?;
            let times = array(at(input, "clock"), 4097)?;
            for t in times {
                int(t)?;
            }
            let mut script = Script { times, used: 0 };
            let limit = if at(input, "limit").is_null() {
                0
            } else {
                i32v(at(input, "limit"))?
            };
            let mut timer = TimeLimit::new(limit, &mut script)?;
            let mut trace = Vec::new();
            for step in array(at(input, "steps"), 4096)? {
                let name = operation(step)?;
                let mut value = Value::Null;
                match name {
                    "set" => {
                        fields(step, &["op", "value"])?;
                        timer.set(i32v(at(step, "value"))?);
                    }
                    "get" | "restart" | "expired" => {
                        fields(step, &["op"])?;
                        match name {
                            "get" => value = json!(timer.get()),
                            "restart" => timer.restart(&mut script)?,
                            _ => value = json!(timer.expired(&mut script)?),
                        }
                    }
                    _ => return invalid("unknown timer operation"),
                }
                trace.push(json!({"limit":timer.get(),"clock_used":script.used,"value":value}));
            }
            Ok(json!({"limit":timer.get(),"clock_used":script.used,"steps":trace}))
        }
        "mouse" => {
            fields(input, &["kind", "steps"])?;
            let steps = array(at(input, "steps"), 4096)?;
            for step in steps {
                match operation(step)? {
                    "tolerance" => {
                        fields(step, &["op", "value"])?;
                        i32v(at(step, "value"))?;
                    }
                    "directions" => {
                        fields(step, &["op", "initial", "last"])?;
                        i32v(at(step, "initial"))?;
                        i32v(at(step, "last"))?;
                    }
                    "disable" => {
                        fields(step, &["op", "value"])?;
                        if !at(step, "value").is_boolean() {
                            return invalid("expected boolean");
                        }
                    }
                    "disable_default" | "manual" => fields(step, &["op"])?,
                    _ => return invalid("unknown mouse operation"),
                }
            }
            let _: MouseTrailTracer<()> = MouseTrailTracer::new()?;
            Ok(json!({"steps":[]}))
        }
        _ => invalid("unknown program kind"),
    }
}
pub fn dispatch(line: &str) -> Value {
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return failure(
                Value::Null,
                Value::Null,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    let unit = request
        .get("unit")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    let case = request
        .get("case")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    if fields(&request, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !at(&request, "input").is_object()
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != primitives::PURE_UNIT && unit != primitives::TIMER_UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(at(&request, "input")) {
        Ok(v) => json!({"unit":unit,"case":case,"result":v}),
        Err(Error::Undefined(m)) => failure(unit, case, "invalid_input", m),
        Err(Error::ClockExhausted) => failure(unit, case, "invalid_input", "clock exhausted"),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
        }
    }
}
