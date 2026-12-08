// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_common::numeric_format::{self, NumericFormatHost, PrintFormat};
use kicad_map_helpers::WxString;
use kicad_numeric_evaluator::parser::{Parser, Semantic, Token};
use kicad_numeric_evaluator::tables as tokens;
use kicad_numeric_evaluator::{self as eval, EdaUnits, Error, EvalHost, NumericEvaluator, Result};
use serde_json::{json, Value};
pub const CONSTANTS_UNIT: &str = "build.common.libeval.generated.pure.p001";
fn invalid<T>(message: &'static str) -> Result<T> {
    Err(Error::Undefined(message))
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
fn array(v: &Value, bound: usize) -> Result<&[Value]> {
    v.as_array()
        .filter(|v| v.len() <= bound)
        .map(Vec::as_slice)
        .ok_or(Error::Undefined("expected bounded array"))
}
fn int(v: &Value) -> Result<i32> {
    i32::try_from(v.as_i64().ok_or(Error::Undefined("expected int32"))?)
        .map_err(|_| Error::Undefined("expected int32"))
}
fn uint(v: &Value) -> Result<u64> {
    v.as_u64()
        .or_else(|| v.as_i64().and_then(|v| u64::try_from(v).ok()))
        .ok_or(Error::Undefined("expected uint64"))
}
fn byte(v: &Value) -> Result<u8> {
    u8::try_from(uint(v)?).map_err(|_| Error::Undefined("expected byte"))
}
fn boolean(v: &Value) -> Result<bool> {
    v.as_bool().ok_or(Error::Undefined("expected boolean"))
}
fn bits(v: &Value) -> Result<f64> {
    Ok(f64::from_bits(uint(v)?))
}
fn text(v: &Value) -> Result<WxString> {
    let units = array(v, 65536)?
        .iter()
        .map(int)
        .collect::<Result<Vec<_>>>()?;
    WxString::from_units(&units).map_err(|_| Error::Alloc)
}
pub struct CHost;
impl NumericFormatHost for CHost {
    type Error = Error;
    fn snprintf50(&mut self, format: PrintFormat, value: f64) -> Result<Vec<u8>> {
        Ok(numeric_format::c_locale_snprintf50(format, value).into_bytes())
    }
}
impl EvalHost for CHost {
    fn decimal_separator(&mut self) -> Result<u8> {
        Ok(b'.')
    }
    fn atof(&mut self, bytes: &[u8]) -> Result<f64> {
        // Tokenizer numbers contain only decimal digits and its normalized separator;
        // one separator is allowed, and a lone separator consumes no numeric prefix.
        let bytes = bytes
            .get(..bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len()))
            .ok_or(Error::Undefined("atof bytes"))?;
        let text = core::str::from_utf8(bytes).map_err(|_| Error::Undefined("atof bytes"))?;
        Ok(text.parse::<f64>().unwrap_or(0.0))
    }
}
fn snapshot(e: &NumericEvaluator, value: Value) -> Result<Value> {
    Ok(
        json!({"valid":e.is_valid(),"original":e.original_text()?.units(),"result":e.result()?.units(),"value":value}),
    )
}
struct Memory {
    success: bool,
    sizes: Vec<usize>,
    frees: Vec<u64>,
}
impl kicad_numeric_evaluator::parser::ParserAllocator for Memory {
    type Handle = u64;
    fn malloc(&mut self, bytes: usize) -> Result<Option<u64>> {
        self.sizes.push(bytes);
        Ok(self.success.then_some(41))
    }
    fn free(&mut self, handle: u64) -> Result<()> {
        self.frees.push(handle);
        Ok(())
    }
}
fn run(input: &Value) -> Result<Value> {
    let kind = at(input, "kind")
        .as_str()
        .ok_or(Error::Undefined("unknown program kind"))?;
    if kind == "constants" {
        fields(input, &["kind"])?;
        return Ok(
            json!({"VAR":tokens::VAR,"ASSIGN":tokens::ASSIGN,"SEMCOL":tokens::SEMCOL,"PLUS":tokens::PLUS,"MINUS":tokens::MINUS,"UNIT":tokens::UNIT,"DIVIDE":tokens::DIVIDE,"MULT":tokens::MULT,"ENDS":tokens::ENDS,"VALUE":tokens::VALUE,"PARENL":tokens::PARENL,"PARENR":tokens::PARENR}),
        );
    }
    if kind == "format" {
        fields(input, &["kind", "bits"])?;
        return Ok(
            json!({"bytes":numeric_format::ui_double_to_string(bits(at(input,"bits"))?,&mut CHost)?}),
        );
    }
    if kind == "allocation" {
        fields(input, &["kind", "success", "finalize"])?;
        let success = boolean(at(input, "success"))?;
        let finalize = boolean(at(input, "finalize"))?;
        let mut memory = Memory {
            success,
            sizes: Vec::new(),
            frees: Vec::new(),
        };
        let mut allocated = kicad_numeric_evaluator::parser::parse_alloc(&mut memory)?;
        let present = allocated.is_some();
        if let Some(allocation) = allocated.as_mut() {
            if finalize {
                allocation.parser.finalize();
            }
        }
        kicad_numeric_evaluator::parser::parse_free(allocated, &mut memory)?;
        return Ok(
            json!({"allocated":present,"malloc_sizes":memory.sizes,"free_calls":memory.frees.len(),"free_same":if memory.frees.is_empty(){Value::Null}else{json!(memory.frees==[41])}}),
        );
    }
    if kind == "helpers" {
        fields(
            input,
            &["kind", "byte", "wide", "scaler", "separator", "allow"],
        )?;
        let ch = byte(at(input, "byte"))?;
        let wide = u32::try_from(uint(at(input, "wide"))?)
            .map_err(|_| Error::Undefined("expected uint32"))?;
        let initial = bits(at(input, "scaler"))?;
        let separator = byte(at(input, "separator"))?;
        let allow = boolean(at(input, "allow"))?;
        let b = eval::old_school_byte(ch);
        let w = eval::old_school_wide(wide);
        return Ok(
            json!({"byte_match":b.is_some(),"byte_scaler":b.unwrap_or(initial).to_bits(),"wide_match":w.is_some(),"wide_scaler":w.unwrap_or(initial).to_bits(),"decimal":eval::is_decimal_separator(ch,separator,allow),"digit":eval::is_digit(ch)}),
        );
    }
    if kind != "program" && kind != "parser" {
        return invalid("unknown program kind");
    }
    fields(input, &["kind", "units", "steps"])?;
    let units = EdaUnits(int(at(input, "units"))?);
    let steps = array(at(input, "steps"), 4096)?;
    let mut instance = Some(NumericEvaluator::new(units, &mut CHost)?);
    let mut parser = if kind == "parser" {
        Some(Parser::new()?)
    } else {
        None
    };
    let mut trace = Vec::new();
    for step in steps {
        let name = at(step, "op")
            .as_str()
            .ok_or(Error::Undefined("missing operation"))?;
        let e = instance
            .as_mut()
            .ok_or(Error::Undefined("destroyed evaluator"))?;
        if name == "destroy" {
            fields(step, &["op"])?;
            parser = None;
            instance = None;
            trace.push(json!({"alive":false}));
            continue;
        }
        let value = match name {
            "process" => {
                fields(step, &["op", "text"])?;
                json!(e.process(&text(at(step, "text"))?, &mut CHost)?)
            }
            "begin" => {
                fields(step, &["op", "text"])?;
                e.new_string(&text(at(step, "text"))?)?;
                Value::Null
            }
            "token" => {
                fields(step, &["op"])?;
                let t = e.get_token(&mut CHost)?;
                json!({"major":t.major,"bits":t.value.number.ok_or(Error::Undefined("indeterminate parser value"))?.to_bits(),"valid":t.value.valid,"text":t.value.text})
            }
            "set" => {
                fields(step, &["op", "name", "bits"])?;
                let n = text(at(step, "name"))?;
                let v = bits(at(step, "bits"))?;
                e.set_var(&n, v)?;
                Value::Null
            }
            "get" => {
                fields(step, &["op", "name"])?;
                json!(e.get_var(&text(at(step, "name"))?).to_bits())
            }
            "remove" => {
                fields(step, &["op", "name"])?;
                e.remove_var(&text(at(step, "name"))?);
                Value::Null
            }
            "clear_vars" => {
                fields(step, &["op"])?;
                e.clear_var();
                Value::Null
            }
            "clear" => {
                fields(step, &["op"])?;
                e.clear();
                Value::Null
            }
            "units" => {
                fields(step, &["op", "units"])?;
                e.set_default_units(EdaUnits(int(at(step, "units"))?));
                Value::Null
            }
            "locale" => {
                fields(step, &["op"])?;
                e.locale_changed(&mut CHost)?;
                Value::Null
            }
            "error" => {
                fields(step, &["op"])?;
                e.parse_error(b"scripted");
                Value::Null
            }
            "ok" => {
                fields(step, &["op"])?;
                e.parse_ok();
                Value::Null
            }
            "result" => {
                fields(step, &["op", "bits"])?;
                e.parse_set_result(bits(at(step, "bits"))?, &mut CHost)?;
                Value::Null
            }
            "feed" => {
                if step.get("target").is_some() {
                    fields(step, &["op", "major", "bits", "valid", "text", "target"])?;
                } else {
                    fields(step, &["op", "major", "bits", "valid", "text"])?;
                }
                let major = byte(at(step, "major"))?;
                if major > 12 {
                    return invalid("nonterminal parser input");
                }
                let number = bits(at(step, "bits"))?;
                let valid = boolean(at(step, "valid"))?;
                let text = array(at(step, "text"), 31)?
                    .iter()
                    .map(byte)
                    .collect::<Result<Vec<_>>>()?;
                let target = step.get("target").map(boolean).transpose()?.unwrap_or(true);
                parser
                    .as_mut()
                    .ok_or(Error::Undefined("raw parser not selected"))?
                    .feed_with_target(
                        Token {
                            major,
                            value: Semantic::token(number, valid, text),
                        },
                        if target { Some(e) } else { None },
                        &mut CHost,
                    )?;
                Value::Null
            }
            "init" => {
                fields(step, &["op"])?;
                parser
                    .as_mut()
                    .ok_or(Error::Undefined("raw parser not selected"))?
                    .init()?;
                Value::Null
            }
            "finalize" => {
                fields(step, &["op"])?;
                parser
                    .as_mut()
                    .ok_or(Error::Undefined("raw parser not selected"))?
                    .finalize();
                Value::Null
            }
            "fallback" => {
                fields(step, &["op", "token"])?;
                json!(Parser::fallback(int(at(step, "token"))?))
            }
            _ => return invalid("unknown evaluator operation"),
        };
        let mut state = snapshot(e, value)?;
        if let Some(p) = &parser {
            state
                .as_object_mut()
                .ok_or(Error::Undefined("snapshot object"))?
                .insert("stack".into(), json!(p.states()));
        }
        trace.push(state);
    }
    Ok(json!({"steps":trace}))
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
        return fail(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != eval::UNIT
        && unit != eval::HEADER_UNIT
        && unit != eval::PARSER_UNIT
        && unit != CONSTANTS_UNIT
    {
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
