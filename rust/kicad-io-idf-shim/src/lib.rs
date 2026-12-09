// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `common.io.idf.application.pure.p001` (`common/io/idf/idf_common.h`,
//! `idf_helpers.h`, `idf_outlines.h`). It mirrors `port/oracle/shims/io_idf_p001.cpp` request
//! for request, with the same validation order and messages. Doubles are their IEEE bits in
//! 16 lowercase hexadecimal digits, `std::string`s their bytes in lowercase hexadecimal,
//! enumerations their underlying `int`:
//!
//! - `constants`: the header macros and every `IDF3` enumerator;
//! - `point`: `IDF_POINT()` or `IDF_POINT( x, y )`, its members read back;
//! - `outline`: an `IDF_OUTLINE`, constructed (`fixture` null) or constructed and given private
//!   `dir` and segments (a fixture, not `push`), then a program of its inline members; the
//!   state (`dir` and every segment) after each step. `front`/`back` of an empty outline, and
//!   writing through an iterator at or past `end()`, are undefined and refused;
//! - `drill_owner`: `IDF_DRILL_DATA::GetDrillOwner` of a drill fixture with a given `owner`;
//! - `board_error`: `BOARD_OUTLINE::GetError` of an outline fixture with a given `errormsg`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_io_idf::common::{IdfDrillData, IdfOutline, IdfPoint, IdfSegment, MIN_ANG};
use kicad_io_idf::helpers::{
    IDF_MIN_DIA_MM, IDF_MIN_DIA_THOU, IDF_MIN_DIA_TNM, IDF_THOU_TO_MM, IDF_TNM_TO_MM,
};
use kicad_io_idf::idf3::{
    enumerations, IdfUnit, KeyHoletype, KeyOwner, KeyPlating, KeyRefdes, OutlineType,
};
use kicad_io_idf::outlines::{BoardOutline, BoardOutlineMembers};
use kicad_io_idf::{IdfError, UNIT};
use serde_json::{json, Map, Value};
mod source;

/// Most steps or segments in one request, shared with the C++ adapter.
pub const LIMIT: usize = 4096;
/// Most bytes in one `std::string`, shared with the C++ adapter.
pub const BYTES_LIMIT: usize = 65536;
const UNDEFINED: &str = "undefined outline operation";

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
impl From<IdfError> for Error {
    fn from(e: IdfError) -> Self {
        match e {
            IdfError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            IdfError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
            other => Self::Invalid(other.to_string()),
        }
    }
}

type Obj = Map<String, Value>;

fn keys(v: &Obj, fields: &[&str]) -> Result<(), String> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn object(v: &Value) -> Result<&Obj, String> {
    v.as_object().ok_or_else(|| "expected object".to_string())
}
fn get<'a>(v: &'a Obj, name: &str) -> Result<&'a Value, String> {
    v.get(name)
        .ok_or_else(|| "unexpected or missing field".to_string())
}
fn op(v: &Obj) -> Result<&str, String> {
    v.get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "expected op string".to_string())
}
fn array(v: &Value) -> Result<&Vec<Value>, String> {
    v.as_array().ok_or_else(|| "expected array".to_string())
}

/// `oracle::Integer`: a JSON integer within `[min, max]`.
fn integer(v: &Obj, name: &str, min: i64, max: i64) -> Result<i64, String> {
    let value = get(v, name)?;
    let out = || format!("integer out of range: {name}");
    if let Some(n) = value.as_u64() {
        if max < 0 || n > max as u64 || (min > 0 && n < min as u64) {
            return Err(out());
        }
        return i64::try_from(n).map_err(|_| out());
    }
    let n = value.as_i64().ok_or_else(out)?;
    if n < min || n > max {
        return Err(out());
    }
    Ok(n)
}

fn decode_bits(v: &Value) -> Result<f64, String> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| "invalid hex".into())
}
fn bits(v: f64) -> Value {
    Value::String(format!("{:016x}", v.to_bits()))
}

fn decode_bytes(v: &Value) -> Result<Vec<u8>, String> {
    let s = v.as_str().ok_or("expected bytes")?;
    if s.len() > 2 * BYTES_LIMIT {
        return Err("too many bytes".into());
    }
    if s.len() % 2 != 0 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid bytes".into());
    }
    s.as_bytes()
        .chunks(2)
        .map(|pair| {
            core::str::from_utf8(pair)
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok())
                .ok_or_else(|| "invalid bytes".to_string())
        })
        .collect()
}
fn hex_bytes(v: &[u8]) -> Value {
    Value::String(v.iter().map(|b| format!("{b:02x}")).collect())
}

fn read_point(v: &Value) -> Result<IdfPoint, String> {
    let v = array(v)?;
    let [x, y] = v.as_slice() else {
        return Err("expected two components".into());
    };
    Ok(IdfPoint::with_xy(decode_bits(x)?, decode_bits(y)?))
}
fn point(p: &IdfPoint) -> Value {
    json!([bits(p.x), bits(p.y)])
}

fn read_segment(v: &Value) -> Result<IdfSegment, String> {
    let v = object(v)?;
    keys(v, &["start", "end", "center", "angle", "offset", "radius"])?;
    Ok(IdfSegment {
        start_point: read_point(get(v, "start")?)?,
        end_point: read_point(get(v, "end")?)?,
        center: read_point(get(v, "center")?)?,
        angle: decode_bits(get(v, "angle")?)?,
        offset_angle: decode_bits(get(v, "offset")?)?,
        radius: decode_bits(get(v, "radius")?)?,
    })
}
fn read_nullable_segment(v: &Value) -> Result<Option<IdfSegment>, String> {
    if v.is_null() {
        Ok(None)
    } else {
        read_segment(v).map(Some)
    }
}
fn nullable_segment(s: &Option<Box<IdfSegment>>) -> Value {
    s.as_deref().map(segment).unwrap_or(Value::Null)
}
fn segment(s: &IdfSegment) -> Value {
    json!({"angle": bits(s.angle), "center": point(&s.center), "end": point(&s.end_point),
           "offset": bits(s.offset_angle), "radius": bits(s.radius),
           "start": point(&s.start_point)})
}

fn constants() -> Value {
    let mut enums = Map::new();
    for (name, values) in enumerations() {
        let mut map = Map::new();
        for (n, v) in values {
            map.insert(n.into(), json!(v));
        }
        enums.insert(name.into(), Value::Object(map));
    }
    json!({"enums": enums, "macros": {
        "IDF_MIN_DIA_MM": bits(IDF_MIN_DIA_MM), "IDF_MIN_DIA_THOU": bits(IDF_MIN_DIA_THOU),
        "IDF_MIN_DIA_TNM": IDF_MIN_DIA_TNM, "IDF_THOU_TO_MM": bits(IDF_THOU_TO_MM),
        "IDF_TNM_TO_MM": bits(IDF_TNM_TO_MM), "MIN_ANG": bits(MIN_ANG)}})
}

fn run_point(v: &Obj) -> Result<Value, Error> {
    keys(v, &["op", "args"])?;
    let args = get(v, "args")?;
    let p = if args.is_null() {
        IdfPoint::new()
    } else {
        let a = array(args)?;
        let [x, y] = a.as_slice() else {
            return Err("expected two components".into());
        };
        IdfPoint::with_xy(decode_bits(x)?, decode_bits(y)?)
    };
    Ok(json!({"x": bits(p.x), "y": bits(p.y)}))
}

enum Step {
    Size,
    Empty,
    Front,
    Back,
    Iterate,
    EndDistance,
    SetFront(Option<IdfSegment>),
    SetBack(Option<IdfSegment>),
    SetAt(usize, Option<IdfSegment>),
    Clear,
    Reconstruct,
}

fn read_step(v: &Value) -> Result<Step, String> {
    let v = object(v)?;
    let name = op(v)?;
    let plain = |step: Step| -> Result<Step, String> {
        keys(v, &["op"])?;
        Ok(step)
    };
    match name {
        "size" => plain(Step::Size),
        "empty" => plain(Step::Empty),
        "front" => plain(Step::Front),
        "back" => plain(Step::Back),
        "iterate" => plain(Step::Iterate),
        "end_distance" => plain(Step::EndDistance),
        "clear" => plain(Step::Clear),
        "reconstruct" => plain(Step::Reconstruct),
        "set_front" | "set_back" => {
            keys(v, &["op", "segment"])?;
            let s = read_nullable_segment(get(v, "segment")?)?;
            Ok(if name == "set_front" {
                Step::SetFront(s)
            } else {
                Step::SetBack(s)
            })
        }
        "set_at" => {
            keys(v, &["op", "index", "segment"])?;
            let index = integer(v, "index", 0, LIMIT as i64)?;
            let s = read_nullable_segment(get(v, "segment")?)?;
            Ok(Step::SetAt(
                usize::try_from(index).map_err(|_| "integer out of range: index")?,
                s,
            ))
        }
        _ => Err("unknown step".into()),
    }
}

fn state(o: &mut IdfOutline) -> Value {
    let segments: Vec<Value> = o.begin().map(|s| nullable_segment(s)).collect();
    json!({"dir": bits(o.dir()), "segments": segments})
}

fn run_outline(v: &Obj) -> Result<Value, Error> {
    keys(v, &["op", "fixture", "steps"])?;
    let fixture = get(v, "fixture")?;
    let mut members = None;
    if !fixture.is_null() {
        let f = object(fixture)?;
        keys(f, &["dir", "segments"])?;
        let dir = decode_bits(get(f, "dir")?)?;
        let list = array(get(f, "segments")?)?;
        if list.len() > LIMIT {
            return Err("too many segments".into());
        }
        let mut segments = Vec::new();
        segments
            .try_reserve_exact(list.len())
            .map_err(|_| "too many segments")?;
        for s in list {
            segments.push(read_nullable_segment(s)?.map(Box::new));
        }
        members = Some((dir, segments));
    }
    let list = array(get(v, "steps")?)?;
    if list.len() > LIMIT {
        return Err("too many steps".into());
    }
    let steps = list.iter().map(read_step).collect::<Result<Vec<_>, _>>()?;

    let mut o = match members {
        None => IdfOutline::new(),
        Some((dir, segments)) => IdfOutline::from_members(dir, segments),
    };
    let initial = state(&mut o);
    let mut results = Vec::new();
    for step in steps {
        let mut value = Value::Null;
        match step {
            Step::Size => value = json!(o.size()),
            Step::Empty => value = json!(o.empty()),
            Step::Front => value = nullable_segment(o.front()?),
            Step::Back => value = nullable_segment(o.back()?),
            Step::Iterate => value = Value::Array(o.begin().map(|s| nullable_segment(s)).collect()),
            Step::EndDistance => {
                let end = o.end().len();
                value = json!(o.begin().len().saturating_sub(end));
            }
            Step::SetFront(s) => *o.front()? = s.map(Box::new),
            Step::SetBack(s) => *o.back()? = s.map(Box::new),
            Step::SetAt(index, s) => {
                let slot = o.begin().nth(index).ok_or(UNDEFINED)?;
                *slot = s.map(Box::new);
            }
            Step::Clear => o.clear(),
            Step::Reconstruct => drop(core::mem::replace(&mut o, IdfOutline::new())),
        }
        results.push(json!({"state": state(&mut o), "value": value}));
    }
    Ok(json!({"initial": initial, "steps": results}))
}

fn run_drill_owner(v: &Obj) -> Result<Value, Error> {
    keys(v, &["op", "owner"])?;
    let owner = integer(v, "owner", i64::from(i32::MIN), i64::from(i32::MAX))?;
    let owner = KeyOwner(i32::try_from(owner).map_err(|_| "integer out of range: owner")?);
    // The members IDF_DRILL_DATA() initialises, with the requested owner.
    let drill = IdfDrillData::from_members(
        0.0,
        0.0,
        0.0,
        KeyPlating::NPTH,
        KeyRefdes::NOREFDES,
        KeyHoletype::MTG,
        Vec::new(),
        Vec::new(),
        owner,
    );
    Ok(json!({"owner": drill.get_drill_owner().0}))
}

fn run_board_error(v: &Obj) -> Result<Value, Error> {
    keys(v, &["op", "errormsg"])?;
    let errormsg = decode_bytes(get(v, "errormsg")?)?;
    // The members BOARD_OUTLINE() initialises, with the requested errormsg.
    let board: BoardOutline<()> = BoardOutline::from_members(BoardOutlineMembers {
        errormsg,
        outlines: Vec::new(),
        owner: KeyOwner::UNOWNED,
        outline_type: OutlineType::OTLN_BOARD,
        single: false,
        comments: Vec::new(),
        unit: IdfUnit::UNIT_MM,
        parent: None,
        thickness: 0.0,
    });
    Ok(json!({"error": hex_bytes(board.get_error())}))
}

fn run(input: &Value) -> Result<Value, Error> {
    let v = object(input)?;
    match op(v)? {
        "constants" => {
            keys(v, &["op"])?;
            Ok(constants())
        }
        "point" => run_point(v),
        "outline" => run_outline(v),
        "drill_owner" => run_drill_owner(v),
        "board_error" => run_board_error(v),
        "drill_construct" => {
            keys(v, &["op"])?;
            let drill = IdfDrillData::new()?;
            Ok(json!({"owner": drill.get_drill_owner().0}))
        }
        "board_construct" => {
            keys(v, &["op"])?;
            let board = BoardOutline::<()>::new()?;
            Ok(json!({"error": hex_bytes(board.get_error())}))
        }
        _ => Err("unknown operation".into()),
    }
}

/// The same value with every object's keys in byte order, as nlohmann::json writes them.
fn sorted(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// One reply line for one request line.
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
        .is_some_and(|o| keys(o, &["unit", "case", "input"]).is_ok());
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
    if unit != UNIT && unit != kicad_io_idf::IDF_COMMON_UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match if unit == UNIT {
        run(&request["input"])
    } else {
        source::run(&request["input"])
    } {
        Ok(result) => json!({"case":case,"result":sorted(result),"unit":unit}),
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
