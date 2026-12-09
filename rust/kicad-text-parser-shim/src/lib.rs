// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_text_eval::{Document, ErrorCollector, Token};
use kicad_text_eval_shim::{
    bits, bytes, collector, encode_node, fields, hex, integer, scalar, text,
};
use kicad_text_parser::{
    parser::{AllocationHost, Minor, Parser},
    UNIT,
};
use serde_json::{json, Value};
const INVALID: &str = "invalid text parser input";
type Result<T> = core::result::Result<T, &'static str>;
struct Host {
    success: bool,
    events: Vec<Value>,
}
impl AllocationHost for Host {
    fn allocate(&mut self, bytes: usize) -> bool {
        self.events.push(json!({"alloc":bytes}));
        self.success
    }
    fn free(&mut self) {
        self.events.push(json!({"free":true}));
    }
}
fn document(doc: &Document) -> Value {
    json!(doc.nodes().iter().map(encode_node).collect::<Vec<_>>())
}
fn token(t: &Token) -> Value {
    json!({"text":hex(t.text()),"number":bits(t.number),"is_string":t.is_string})
}
fn index(v: &Value) -> Result<usize> {
    let n = usize::try_from(integer(v)?).map_err(|_| INVALID)?;
    if n >= 3 {
        Err(INVALID)
    } else {
        Ok(n)
    }
}
fn run(input: &Value) -> Result<Value> {
    fields(input, &["action", "ops"])?;
    if input["action"] != "parse" {
        return Err(INVALID);
    }
    let ops = input["ops"]
        .as_array()
        .filter(|a| a.len() <= 512)
        .ok_or(INVALID)?;
    let mut parser = None;
    let mut docs: [Option<Document>; 3] = [None, None, None];
    let mut collectors = [
        ErrorCollector::default(),
        ErrorCollector::default(),
        ErrorCollector::default(),
    ];
    let mut host = Host {
        success: true,
        events: Vec::new(),
    };
    let mut steps = Vec::new();
    for op in ops {
        let mut value = Value::Null;
        match text(&op["op"])? {
            "alloc" => {
                fields(op, &["op", "success"])?;
                if parser.is_some() {
                    return Err(INVALID);
                }
                host.success = op["success"].as_bool().ok_or(INVALID)?;
                parser = Parser::allocate(&mut host).map_err(|_| INVALID)?;
            }
            "free" => {
                fields(op, &["op"])?;
                Parser::free(parser.take(), &mut host);
            }
            "init" => {
                fields(op, &["op"])?;
                parser
                    .as_mut()
                    .ok_or(INVALID)?
                    .init()
                    .map_err(|_| INVALID)?;
            }
            "finalize" => {
                fields(op, &["op"])?;
                parser.as_mut().ok_or(INVALID)?.finalize();
            }
            "feed" => {
                fields(op, &["op", "major", "token", "slot", "collector"])?;
                let major = integer(&op["major"])?;
                let slot = index(&op["slot"])?;
                let c = integer(&op["collector"])?;
                if !(-1..=2).contains(&c) {
                    return Err(INVALID);
                }
                let t = &op["token"];
                fields(t, &["text", "number", "is_string"])?;
                let mut minor = Token::string(&bytes(&t["text"])?);
                minor.number = scalar(&t["number"])?;
                minor.is_string = t["is_string"].as_bool().ok_or(INVALID)?;
                let collector = if c < 0 {
                    None
                } else {
                    collectors.get_mut(c as usize)
                };
                parser
                    .as_mut()
                    .ok_or(INVALID)?
                    .feed(major, minor, docs.get_mut(slot).ok_or(INVALID)?, collector)
                    .map_err(|_| INVALID)?;
            }
            "fallback" => {
                fields(op, &["op", "token"])?;
                value = json!(Parser::fallback(integer(&op["token"])?));
            }
            "lookup" => {
                fields(op, &["op", "kind", "state", "token"])?;
                let state = u8::try_from(integer(&op["state"])?).map_err(|_| INVALID)?;
                let token = u8::try_from(integer(&op["token"])?).map_err(|_| INVALID)?;
                value = json!(match text(&op["kind"])? {
                    "shift" => Parser::shift_action(token, state),
                    "reduce" => Parser::reduce_action(state, token),
                    _ => return Err(INVALID),
                }
                .map_err(|_| INVALID)?);
            }
            _ => return Err(INVALID),
        }
        let state = parser.as_ref().map(|p| {
            json!({"errors":p.error_count(),"stack":p.entries().iter().enumerate().map(|(i,e)|{
            let minor=if i==0 {Value::Null} else {match &e.minor {
                Minor::Empty=>Value::Null,
                Minor::Token(t)=>token(t),
                Minor::Node(n)=>encode_node(n),
                Minor::Document(d)=>d.as_ref().map(document).unwrap_or(Value::Null),
                Minor::Arguments(a)=>json!(a.iter().map(encode_node).collect::<Vec<_>>()),
            }};
            json!({"state":e.state,"major":e.major,"minor":minor})
        }).collect::<Vec<_>>()})
        });
        steps.push(json!({"parser":state,"documents":docs.iter().map(|d|d.as_ref().map(document)).collect::<Vec<_>>(),"collectors":collectors.iter().map(collector).collect::<Vec<_>>(),"events":host.events,"value":value}));
    }
    Parser::free(parser, &mut host);
    Ok(json!({"steps":steps}))
}
pub fn dispatch(line: &str) -> Value {
    let error = |u: Value, c: Value, k: &str, m: &str| json!({"unit":u,"case":c,"error":{"kind":k,"message":m}});
    let req = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return error(
                Value::Null,
                Value::Null,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    let unit = req["unit"].as_str().map_or(Value::Null, |s| json!(s));
    let case = req["case"].as_str().map_or(Value::Null, |s| json!(s));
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
        Err(_) => error(unit, case, "invalid_input", INVALID),
    }
}
