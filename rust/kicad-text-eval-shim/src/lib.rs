// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_text_eval::{
    units as u, values as v, BinOpData, CalcResult, Document, ErrorCollector, Node, NodeData,
    NodeType, ParserCallbacks, ResultAccess, Token, Value as CalcValue, UNIT,
};
use serde_json::{json, Value};
type Result<T> = core::result::Result<T, &'static str>;
const INVALID: &str = "invalid text evaluation input";
pub fn fields(v: &Value, names: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or(INVALID)?;
    if o.len() != names.len() || names.iter().any(|k| !o.contains_key(*k)) {
        Err(INVALID)
    } else {
        Ok(())
    }
}
pub fn integer(v: &Value) -> Result<i32> {
    let n = v.as_i64().ok_or(INVALID)?;
    i32::try_from(n).map_err(|_| INVALID)
}
fn boolean(v: &Value) -> Result<bool> {
    v.as_bool().ok_or(INVALID)
}
pub fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or(INVALID)
}
pub fn bytes(v: &Value) -> Result<Vec<u8>> {
    let s = text(v)?;
    if s.len() > 32768
        || s.len() % 2 != 0
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(INVALID);
    }
    s.as_bytes()
        .chunks_exact(2)
        .map(|c| {
            core::str::from_utf8(c)
                .ok()
                .and_then(|s| u8::from_str_radix(s, 16).ok())
                .ok_or(INVALID)
        })
        .collect()
}
pub fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn scalar(v: &Value) -> Result<f64> {
    let s = text(v)?;
    if s.len() != 16
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(INVALID);
    }
    Ok(f64::from_bits(
        u64::from_str_radix(s, 16).map_err(|_| INVALID)?,
    ))
}
pub fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}
fn value(v: &Value) -> Result<CalcValue> {
    if v.get("number").is_some() {
        fields(v, &["number"])?;
        Ok(CalcValue::Number(scalar(&v["number"])?))
    } else {
        fields(v, &["string"])?;
        Ok(CalcValue::String(bytes(&v["string"])?))
    }
}
fn encode(v: &CalcValue) -> Value {
    match v {
        CalcValue::Number(n) => json!({"number":bits(*n)}),
        CalcValue::String(s) => json!({"string":hex(s)}),
    }
}
fn outcome(v: CalcResult<CalcValue>) -> Value {
    match v {
        Ok(v) => json!({"value":encode(&v)}),
        Err(e) => json!({"error":hex(&e)}),
    }
}
fn double(v: &CalcValue) -> Value {
    outcome(v::to_double(v).map(CalcValue::Number))
}
pub fn collector(c: &ErrorCollector) -> Value {
    json!({"errors":c.errors().iter().map(|s| hex(s)).collect::<Vec<_>>(),"warnings":c.warnings().iter().map(|s|hex(s)).collect::<Vec<_>>(),"has_errors":c.has_errors(),"has_warnings":c.has_warnings(),"messages":hex(&c.all_messages())})
}
fn list(v: &Value) -> Result<&[Value]> {
    let a = v.as_array().ok_or(INVALID)?;
    if a.len() > 128 {
        Err(INVALID)
    } else {
        Ok(a)
    }
}
fn node(v: &Value, depth: usize, budget: &mut usize) -> Result<Option<Box<Node>>> {
    if v.is_null() {
        return Ok(None);
    }
    if depth > 24 || *budget == 0 {
        return Err(INVALID);
    }
    *budget -= 1;
    let n = match text(&v["kind"])? {
        "text" | "var" | "string" => {
            fields(v, &["kind", "value"])?;
            let b = bytes(&v["value"])?;
            match text(&v["kind"])? {
                "text" => Node::text(b),
                "var" => Node::var(b),
                _ => Node::string(b),
            }
        }
        "number" => {
            fields(v, &["kind", "value"])?;
            Node::number(scalar(&v["value"])?)
        }
        "calc" => {
            fields(v, &["kind", "left"])?;
            Node::calc(node(&v["left"], depth + 1, budget)?)
        }
        "binop" => {
            fields(v, &["kind", "left", "right", "op"])?;
            let op = u8::try_from(integer(&v["op"])?).map_err(|_| INVALID)?;
            Node::bin_op(
                node(&v["left"], depth + 1, budget)?,
                op,
                node(&v["right"], depth + 1, budget)?,
            )
        }
        "function" => {
            fields(v, &["kind", "name", "args"])?;
            let args = list(&v["args"])?
                .iter()
                .map(|n| node(n, depth + 1, budget))
                .collect::<Result<_>>()?;
            Node::function(bytes(&v["name"])?, args)
        }
        _ => return Err(INVALID),
    };
    Ok(Some(n))
}
pub fn encode_node(n: &Option<Box<Node>>) -> Value {
    let Some(n) = n else {
        return Value::Null;
    };
    let kind = match n.kind {
        NodeType::Text => "text",
        NodeType::Calc => "calc",
        NodeType::Var => "var",
        NodeType::Number => "number",
        NodeType::String => "string",
        NodeType::BinOp => "binop",
        NodeType::Function => "function",
    };
    let data = match &n.data {
        NodeData::String(s) => json!({"string":hex(s)}),
        NodeData::Number(n) => json!({"number":bits(*n)}),
        NodeData::BinOp(BinOpData { left, right, op }) => {
            json!({"left":encode_node(left),"right":encode_node(right),"op":op})
        }
        NodeData::Function(f) => {
            json!({"name":hex(&f.name),"args":f.args.iter().map(encode_node).collect::<Vec<_>>()})
        }
    };
    json!({"kind":kind,"data":data})
}
fn run(input: &Value) -> Result<Value> {
    match text(&input["action"])? {
        "units" => {
            fields(input, &["action", "text", "from", "to", "eda", "value"])?;
            let b = bytes(&input["text"])?;
            let from = u::Unit(integer(&input["from"])?);
            let to = u::Unit(integer(&input["to"])?);
            let eda = u::EdaUnits(integer(&input["eda"])?);
            let n = scalar(&input["value"])?;
            let info=u::unit_info(from).map(|i|json!({"unit":i.unit.0,"text":hex(i.text.as_bytes()),"description":hex(i.description.as_bytes()),"factor":bits(i.to_mm)}));
            Ok(
                json!({"parsed":u::parse_unit(&b).0,"valid":u::is_valid_unit(&b),"string":hex(u::unit_string(from).as_bytes()),"strings":u::all_unit_strings().iter().map(|s|hex(s.as_bytes())).collect::<Vec<_>>(),"info":info,"eda_unit":u::from_eda_units(eda).0,"factor":bits(u::conversion_factor(from,to)),"converted":bits(u::convert_value(n,from,to)),"to_eda":bits(u::convert_to_eda_units(n,&b,eda))}),
            )
        }
        "values" => {
            fields(input, &["action", "left", "right", "op"])?;
            let l = value(&input["left"])?;
            let r = value(&input["right"])?;
            let op = u8::try_from(integer(&input["op"])?).map_err(|_| INVALID)?;
            Ok(
                json!({"left_double":double(&l),"right_double":double(&r),"left_string":hex(&v::to_string(&l)),"right_string":hex(&v::to_string(&r)),"left_char":v::to_char(&l),"right_char":v::to_char(&r),"left_truthy":v::is_truthy(&l),"right_truthy":v::is_truthy(&r),"concat":encode(&v::concat_strings(&l,&r)),"arithmetic":outcome(v::arithmetic(&l,&r,op))}),
            )
        }
        "token" => {
            fields(input, &["action", "string", "number"])?;
            let s = Token::string(&bytes(&input["string"])?);
            let n = Token::number(scalar(&input["number"])?);
            Ok(
                json!({"string":{"text":hex(s.text()),"number":bits(s.number),"is_string":s.is_string},"number":{"text":hex(n.text()),"number":bits(n.number),"is_string":n.is_string}}),
            )
        }
        "errors" => {
            fields(input, &["action", "ops"])?;
            let mut c = ErrorCollector::default();
            let mut steps = vec![];
            for op in list(&input["ops"])? {
                match text(&op["op"])? {
                    "error" | "warning" => {
                        fields(op, &["op", "text"])?;
                        let b = bytes(&op["text"])?;
                        if op["op"] == "error" {
                            c.add_error(b)
                        } else {
                            c.add_warning(b)
                        }
                    }
                    "syntax" => {
                        fields(op, &["op", "line", "column"])?;
                        c.add_syntax_error(integer(&op["line"])?, integer(&op["column"])?);
                    }
                    "parse" => {
                        fields(op, &["op"])?;
                        c.add_parse_failure();
                    }
                    "clear" => {
                        fields(op, &["op"])?;
                        c.clear();
                    }
                    _ => return Err(INVALID),
                }
                steps.push(collector(&c));
            }
            Ok(json!({"steps":steps,"state":collector(&c)}))
        }
        "result" => {
            fields(input, &["action", "value", "error"])?;
            let val = value(&input["value"])?;
            let err = bytes(&input["error"])?;
            let success = kicad_text_eval::make_value(val);
            let failure = kicad_text_eval::make_error::<CalcValue>(err);
            Ok(
                json!({"success":outcome(success.clone()),"failure":outcome(failure.clone()),"success_flags":[success.has_value(),success.has_error(),success.is_ok()],"failure_flags":[failure.has_value(),failure.has_error(),failure.is_ok()],"wrong_value":failure.get_value().is_err(),"wrong_error":success.get_error().is_err()}),
            )
        }
        "ast" => {
            fields(input, &["action", "nodes", "raw", "visitor"])?;
            boolean(&input["raw"])?;
            let mut doc = Document::default();
            let mut budget = 256;
            for n in list(&input["nodes"])? {
                doc.add_node(node(n, 0, &mut budget)?);
            }
            let visitor = if input["visitor"].get("error").is_some() {
                fields(&input["visitor"], &["error"])?;
                Err(bytes(&input["visitor"]["error"])?)
            } else {
                Ok(value(&input["visitor"])?)
            };
            let visits = doc
                .iter()
                .map(|n| n.as_ref().map(|n| outcome(n.accept(|_| visitor.clone()))))
                .collect::<Vec<_>>();
            Ok(
                json!({"nodes":doc.nodes().iter().map(encode_node).collect::<Vec<_>>(),"iterated":doc.iter().count(),"has_errors":doc.has_errors(),"errors":doc.errors(),"summary":hex(&doc.error_summary()),"visits":visits}),
            )
        }
        "contexts" => {
            fields(input, &["action", "ops"])?;
            let mut callbacks = ParserCallbacks::default();
            let mut contexts = std::collections::BTreeMap::new();
            let mut collectors = [
                ErrorCollector::default(),
                ErrorCollector::default(),
                ErrorCollector::default(),
            ];
            let mut steps = vec![];
            for op in list(&input["ops"])? {
                match text(&op["op"])? {
                    "open" => {
                        fields(op, &["op", "id", "collector"])?;
                        let id = integer(&op["id"])?;
                        let c = usize::try_from(integer(&op["collector"])?).map_err(|_| INVALID)?;
                        if c >= 3 || contexts.contains_key(&id) {
                            return Err(INVALID);
                        }
                        contexts.insert(id, callbacks.open(c));
                    }
                    "close" => {
                        fields(op, &["op", "id"])?;
                        let c = contexts.remove(&integer(&op["id"])?).ok_or(INVALID)?;
                        callbacks.close(c);
                    }
                    "error" => {
                        fields(op, &["op", "text"])?;
                        let b = bytes(&op["text"])?;
                        if let Some(i) = callbacks.active() {
                            collectors.get_mut(i).ok_or(INVALID)?.add_error(b);
                        }
                    }
                    _ => return Err(INVALID),
                }
                steps.push(json!({"active":callbacks.active(),"collectors":collectors.iter().map(collector).collect::<Vec<_>>()}));
            }
            Ok(json!({"steps":steps}))
        }
        _ => Err(INVALID),
    }
}
pub fn dispatch(line: &str) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let error = |u: Value, c: Value, k: &str, m: &str| json!({"unit":u,"case":c,"error":{"kind":k,"message":m}});
    let req = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return error(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    if req["unit"].is_string() {
        unit = req["unit"].clone();
    }
    if req["case"].is_string() {
        case = req["case"].clone();
    }
    if fields(&req, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !req["input"].is_object()
    {
        return error(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return error(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&req["input"]) {
        Ok(r) => json!({"unit":unit,"case":case,"result":r}),
        Err(e) => error(unit, case, "invalid_input", e),
    }
}
