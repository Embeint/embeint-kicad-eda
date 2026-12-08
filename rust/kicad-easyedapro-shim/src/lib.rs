// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_common_utilities_shim::host_json::{self, Budget, Json, JsonError};
use kicad_core_json::SerializerError;
use kicad_io::easyedapro::*;
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Value};

fn bits(n: f64) -> String {
    format!("{:016x}", n.to_bits())
}
fn pos(p: kicad_io::easyedapro::Position) -> Value {
    json!([bits(p.x), bits(p.y)])
}
fn state_sch_attr(d: &SchAttr) -> Value {
    json!({"id":d.id.units(),"parentId":d.parent_id.units(),"key":d.key.units(),"value":d.value.units(),"keyVisible":d.key_visible,"valVisible":d.val_visible,"position":d.position.map(pos),"rotation":bits(d.rotation),"fontStyle":d.font_style.units()})
}
fn state_pcb_attr(d: &PcbAttr) -> Value {
    json!({"id":d.id.units(),"layer":d.layer,"parentId":d.parent_id.units(),"textOrigin":d.text_origin,"position":pos(d.position),"key":d.key.units(),"value":d.value.units(),"keyVisible":d.key_visible,"valVisible":d.val_visible,"fontName":d.font_name.units(),"height":bits(d.height),"strokeWidth":bits(d.stroke_width),"rotation":bits(d.rotation),"inverted":d.inverted})
}
fn state_component(d: &SchComponent<Json>) -> Value {
    json!({"id":d.id.units(),"name":d.name.units(),"position":pos(d.position),"rotation":bits(d.rotation),"mirror":d.mirror,"customProps":d.custom_props.wire(),"unk1":d.unk1,"unk2":d.unk2})
}
fn state_wire(d: &SchWire) -> Value {
    json!({"id":d.id.units(),"geometry":d.geometry.iter().map(|r|r.iter().map(|v|bits(*v)).collect::<Vec<_>>()).collect::<Vec<_>>(),"lineStyle":d.line_style.units(),"unk1":d.unk1})
}
fn state_pin(d: &SymPin) -> Value {
    json!({"id":d.id.units(),"position":pos(d.position),"length":bits(d.length),"rotation":bits(d.rotation),"inverted":d.inverted})
}
fn state_head(d: &SymHead) -> Value {
    json!({"origin":pos(d.origin),"version":d.version.units(),"maxId":d.max_id,"symbolType":d.symbol_type.0})
}
fn state_sheet(d: &PrjSheet) -> Value {
    json!({"id":d.id,"name":d.name.units(),"uuid":d.uuid.units()})
}
fn state_schematic(d: &PrjSchematic) -> Value {
    json!({"name":d.name.units(),"sheets":d.sheets.iter().map(state_sheet).collect::<Vec<_>>()})
}
fn state_board(d: &PrjBoard) -> Value {
    json!({"schematic":d.schematic.units(),"pcb":d.pcb.units()})
}
fn state_symbol(d: &PrjSymbol<Json>) -> Value {
    json!({"source":d.source.units(),"desc":d.desc.units(),"tags":d.tags.wire(),"custom_tags":d.custom_tags.wire(),"title":d.title.units(),"version":d.version.units(),"type":d.symbol_type.0})
}
fn state_footprint(d: &PrjFootprint<Json>) -> Value {
    json!({"source":d.source.units(),"desc":d.desc.units(),"tags":d.tags.wire(),"custom_tags":d.custom_tags.wire(),"title":d.title.units(),"version":d.version.units(),"type":d.footprint_type.0})
}
fn state_device(d: &PrjDevice<Json>) -> Value {
    json!({"source":d.source.units(),"description":d.description.units(),"tags":d.tags.wire(),"custom_tags":d.custom_tags.wire(),"title":d.title.units(),"version":d.version.units(),"attributes":d.attributes.iter().map(|(k,v)|json!([k.units(),v.units()])).collect::<Vec<_>>()})
}
fn state_blob(d: &Blob) -> Value {
    json!({"objectId":d.object_id.units(),"url":d.url.units()})
}
fn state_poured(d: &Poured<Json>) -> Value {
    json!({"pouredId":d.poured_id.units(),"parentId":d.parent_id.units(),"unki":d.unki,"isPoly":d.is_poly,"polyData":d.poly_data.wire()})
}

#[derive(Debug)]
enum Error {
    Invalid(String),
    Unported(&'static str, &'static str),
}
impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Self::Invalid(s.into())
    }
}
impl From<String> for Error {
    fn from(s: String) -> Self {
        Self::Invalid(s)
    }
}
fn run(input: &Value) -> Result<Value, Error> {
    if input
        .as_object()
        .is_none_or(|v| v.len() != 2 || !v.contains_key("kind") || !v.contains_key("program"))
    {
        return Err("unexpected fields".into());
    }
    let kind = input["kind"].as_str().ok_or("expected kind string")?;
    if kind == "enums" {
        return Ok(
            json!({"symbol":[SymbolType::NORMAL.0,SymbolType::POWER_PORT.0,SymbolType::NETPORT.0,SymbolType::SHEET_SYMBOL.0,SymbolType::SHORT.0],"footprint":[FootprintType::NORMAL.0],"flags":[IMPORT_POURED,IMPORT_POURED_ECOP]}),
        );
    }
    if kind == "v3" {
        let units: Vec<_> = b"unopened.epro2".iter().map(|b| i32::from(*b)).collect();
        let name =
            WxString::from_units(&units).map_err(|_| Error::Invalid("std::bad_alloc".into()))?;
        let parser = V3DocParser::<Json>::new(&name).map_err(|e| match e {
            SerializerError::Unported { upstream, unit } => Error::Unported(upstream, unit),
            _ => Error::Invalid("std::bad_alloc".into()),
        })?;
        return Ok(
            json!({"project2":parser.project2().wire(),"libraryIndex":parser.library_index().wire(),"skippedCount":parser.skipped_count()}),
        );
    }
    let inputs = input["program"]
        .as_array()
        .filter(|v| v.len() <= 64)
        .ok_or("expected bounded program")?;
    if ![
        "sch_attr",
        "pcb_attr",
        "sch_component",
        "sch_wire",
        "sym_pin",
        "sym_head",
        "prj_sheet",
        "prj_schematic",
        "prj_board",
        "prj_symbol",
        "prj_footprint",
        "prj_device",
        "blob",
        "poured",
    ]
    .contains(&kind)
    {
        return Err("unknown kind".into());
    }
    let mut budget = Budget::new();
    let values = inputs
        .iter()
        .map(|v| host_json::parse(v, &mut budget, 0))
        .collect::<Result<Vec<_>, _>>()?;
    fn program<T: Default>(
        values: &[Json],
        convert: fn(&Json, &mut T) -> Result<(), SerializerError<JsonError>>,
        snapshot: fn(&T) -> Value,
    ) -> Result<Value, Error> {
        let mut data = T::default();
        let mut steps = vec![];
        for j in values {
            let result = convert(j, &mut data);
            let exception = match result {
                Ok(()) => Value::Null,
                Err(SerializerError::Json(e)) if e.id != 0 => {
                    json!({"id":e.id,"message":e.message})
                }
                Err(SerializerError::Json(_)) => return Err("undefined integer conversion".into()),
                Err(SerializerError::Unported { upstream, unit }) => {
                    return Err(Error::Unported(upstream, unit))
                }
                Err(_) => return Err("std::bad_alloc".into()),
            };
            steps.push(json!({"state":snapshot(&data),"exception":exception}));
        }
        Ok(json!({"steps":steps}))
    }
    match kind {
        "sch_attr" => program(&values, from_json_sch_attr, state_sch_attr),
        "pcb_attr" => program(&values, from_json_pcb_attr, state_pcb_attr),
        "sch_component" => program(&values, from_json_sch_component, state_component),
        "sch_wire" => program(&values, from_json_sch_wire, state_wire),
        "sym_pin" => program(&values, from_json_sym_pin, state_pin),
        "sym_head" => program(&values, from_json_sym_head, state_head),
        "prj_sheet" => program(&values, from_json_prj_sheet, state_sheet),
        "prj_schematic" => program(&values, from_json_prj_schematic, state_schematic),
        "prj_board" => program(&values, from_json_prj_board, state_board),
        "prj_symbol" => program(&values, from_json_prj_symbol, state_symbol),
        "prj_footprint" => program(&values, from_json_prj_footprint, state_footprint),
        "prj_device" => program(&values, from_json_prj_device, state_device),
        "blob" => program(&values, from_json_blob, state_blob),
        "poured" => program(&values, from_json_poured, state_poured),
        _ => Err("unknown kind".into()),
    }
}
pub fn dispatch(line: &str) -> Value {
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let r = match kicad_difftest::request::parse(line) {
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
    let unit = r
        .get("unit")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    let case = r
        .get("case")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    if r.as_object().is_none_or(|v| v.len() != 3)
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !r.get("input").is_some_and(Value::is_object)
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT && unit != HEADER_UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&r["input"]) {
        Ok(v) => json!({"unit":unit,"case":case,"result":v}),
        Err(Error::Invalid(e)) => failure(unit, case, "invalid_input", &e),
        Err(Error::Unported(upstream, owner)) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner}})
        }
    }
}
