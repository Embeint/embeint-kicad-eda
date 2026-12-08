// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
mod easyeda;
mod easyedapro_host;
#[path = "../../kicad-bom-settings-shim/src/json.rs"]
pub mod host_json;
use kicad_common::application_utilities::*;
use kicad_include_base::array_axis::{ArrayAxis, NumberingType};
use kicad_include_base::Error as AxisError;
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Value};
const PADS: &str = "common.io.pads.application.thin.replacement.p001";
const CSV: &str = "common.io.application.thin.replacement.p001";
const GIT: &str = "include.git.application.pure.p001";
type Res<T> = Result<T, Error>;
#[derive(Debug)]
enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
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
impl From<kicad_map_helpers::wx_string::WxError> for Error {
    fn from(_: kicad_map_helpers::wx_string::WxError) -> Self {
        Self::Invalid("std::bad_alloc".into())
    }
}
impl From<AxisError> for Error {
    fn from(e: AxisError) -> Self {
        match e {
            AxisError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            AxisError::Undefined {
                operation: "static_cast<NumberingType>",
            } => "undefined axis enum".into(),
            AxisError::Undefined { .. } => "undefined axis arithmetic".into(),
            AxisError::ResourceLimit { .. } => "std::bad_alloc".into(),
        }
    }
}
fn fields(v: &Value, names: &[&str]) -> Res<()> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        Err("unexpected fields".into())
    } else {
        Ok(())
    }
}
fn list(v: &Value, max: usize) -> Res<&[Value]> {
    v.as_array()
        .filter(|a| a.len() <= max)
        .map(Vec::as_slice)
        .ok_or_else(|| "expected bounded array".into())
}
fn int(v: &Value) -> Res<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "expected int32".into())
}
fn signed(v: &Value) -> Res<i64> {
    v.as_i64().ok_or_else(|| "expected int64".into())
}
fn flag(v: &Value) -> Res<bool> {
    v.as_bool().ok_or_else(|| "expected boolean".into())
}
fn operation(v: &Value) -> Res<&str> {
    v["do"].as_str().ok_or_else(|| "expected string".into())
}
fn text(v: &Value) -> Res<WxString> {
    let a = v
        .as_array()
        .filter(|a| a.len() <= 128)
        .ok_or("expected at most 128 wide units")?;
    let units = a
        .iter()
        .map(|v| {
            v.as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or_else(|| Error::from("wide unit outside int32"))
        })
        .collect::<Res<Vec<_>>>()?;
    Ok(WxString::from_units(&units)?)
}
fn axis_state(a: &ArrayAxis) -> Value {
    let (kind, offset, step, lower) = a.state();
    json!([kind.value(), offset, step, lower])
}
fn axis(v: &Value) -> Res<Value> {
    fields(v, &["op", "steps"])?;
    let mut axis = ArrayAxis::new()?;
    let mut replies = Vec::new();
    for step in list(&v["steps"], 128)? {
        let value = match operation(step)? {
            "alphabet" => {
                fields(step, &["do"])?;
                json!(axis.get_alphabet()?.units())
            }
            "offset" => {
                fields(step, &["do"])?;
                json!(axis.get_offset()?)
            }
            "type" => {
                fields(step, &["do", "value"])?;
                axis.set_axis_type(NumberingType::try_new(int(&step["value"])?)?)?;
                Value::Null
            }
            "set_offset" => {
                fields(step, &["do", "value"])?;
                axis.set_offset(int(&step["value"])?)?;
                Value::Null
            }
            "step" => {
                fields(step, &["do", "value"])?;
                axis.set_step(int(&step["value"])?)?;
                Value::Null
            }
            "name" => {
                fields(step, &["do", "value"])?;
                json!(axis.set_offset_name(&text(&step["value"])?)?)
            }
            "item" => {
                fields(step, &["do", "value"])?;
                json!(axis.get_item_number(int(&step["value"])?)?.units())
            }
            _ => return Err("unknown operation".into()),
        };
        replies.push(json!({"value":value,"state":axis_state(&axis)}));
    }
    Ok(json!({"initial":[0,0,1,false],"replies":replies,"state":axis_state(&axis)}))
}
fn groups_state(groups: &JumperGroupSet) -> Value {
    json!(groups
        .groups()
        .iter()
        .map(|g| g.names().iter().map(WxString::units).collect::<Vec<_>>())
        .collect::<Vec<_>>())
}
fn jumpers(v: &Value) -> Res<Value> {
    fields(v, &["op", "steps"])?;
    let mut groups = JumperGroupSet::default();
    let mut replies = Vec::new();
    for step in list(&v["steps"], 128)? {
        let mut value = Value::Null;
        match operation(step)? {
            "add" => {
                fields(step, &["do", "names", "via_group"])?;
                let names = list(&step["names"], 128)?
                    .iter()
                    .map(text)
                    .collect::<Res<Vec<_>>>()?;
                if flag(&step["via_group"])? {
                    let group = JumperGroup::make(names);
                    value = json!(group.is_some());
                    if let Some(group) = group {
                        groups.add(group)?;
                    }
                } else {
                    groups.add_names(names)?;
                }
            }
            "find" => {
                fields(step, &["do", "name"])?;
                let name = text(&step["name"])?;
                if let Some(found) = groups.find_containing(&name) {
                    value = json!(groups.groups().iter().position(|g| core::ptr::eq(g, found)));
                }
            }
            "clear" => {
                fields(step, &["do"])?;
                groups.clear();
            }
            _ => return Err("unknown operation".into()),
        }
        replies
            .push(json!({"value":value,"groups":groups_state(&groups),"empty":groups.is_empty()}));
    }
    Ok(json!(replies))
}
fn status(s: &ModelPreviewStatus) -> Value {
    json!({"component":s.component.0,"enablement":s.enablement.0,"guidance":s.guidance.0,"bundled_version":s.bundled_version.units(),"registered_version":s.registered_version.units(),"requirement_id":s.requirement_id.units(),"detail":s.detail.units(),"repair":s.can_repair_registration})
}
fn classify(v: &Value) -> Res<Value> {
    fields(
        v,
        &[
            "op",
            "bundled_present",
            "foreign_owner",
            "same_module",
            "observations",
            "bundled_version",
            "registered_version",
            "requirement_id",
        ],
    )?;
    let obs = list(&v["observations"], 5)?;
    if obs.len() != 5 {
        return Err("expected five observations".into());
    }
    let s = WindowsModelPreviewSnapshot {
        bundled_present: flag(&v["bundled_present"])?,
        foreign_owner: flag(&v["foreign_owner"])?,
        same_module: flag(&v["same_module"])?,
        module: Observation(int(&obs[0])?),
        associations: Observation(int(&obs[1])?),
        surrogate: Observation(int(&obs[2])?),
        class_metadata: Observation(int(&obs[3])?),
        preview_list: Observation(int(&obs[4])?),
        bundled_version: text(&v["bundled_version"])?,
        registered_version: text(&v["registered_version"])?,
        requirement_id: text(&v["requirement_id"])?,
    };
    Ok(status(&classify_windows_model_preview_status(&s)?))
}
fn policy(v: &Value) -> Res<Value> {
    fields(
        v,
        &[
            "op",
            "enablement",
            "guidance",
            "repair",
            "requirement_id",
            "declined",
            "decline",
        ],
    )?;
    let s = ModelPreviewStatus {
        enablement: EnablementState(int(&v["enablement"])?),
        guidance: Guidance(int(&v["guidance"])?),
        can_repair_registration: flag(&v["repair"])?,
        requirement_id: text(&v["requirement_id"])?,
        ..ModelPreviewStatus::default()
    };
    let mut declined = list(&v["declined"], 128)?
        .iter()
        .map(text)
        .collect::<Res<Vec<_>>>()?;
    let before = should_prompt_for_model_preview_setup(&s, &declined)?;
    for t in list(&v["decline"], 128)? {
        decline_model_preview_requirement(&text(t)?, &mut declined)?;
    }
    Ok(
        json!({"before":before,"after":should_prompt_for_model_preview_setup(&s,&declined)?,"declined":declined.iter().map(WxString::units).collect::<Vec<_>>()}),
    )
}
fn common(v: &Value) -> Res<Value> {
    match v["op"].as_str().ok_or("expected string")? {
        "axis" => axis(v),
        "jumpers" => jumpers(v),
        "classify" => classify(v),
        "policy" => policy(v),
        "pin" => {
            fields(v, &["op", "type"])?;
            get_canonical_electrical_type_name(ElectricalPinType(int(&v["type"])?))
                .map(|s| json!(s.units()))
                .map_err(|e| match e {
                    PinNameError::UndefinedIndex => "undefined pin name index".into(),
                    PinNameError::String(e) => e.into(),
                })
        }
        _ => Err("unknown operation".into()),
    }
}
fn run(unit: &str, v: &Value) -> Res<Value> {
    match unit {
        UNIT => common(v),
        kicad_io::easyeda::UNIT => easyeda::source(v),
        kicad_io::easyeda::HEADER_UNIT => easyeda::header(v),
        PADS => {
            fields(v, &["pcb", "schematic"])?;
            let f = kicad_io::pads::RelatedFiles {
                pcb_file: text(&v["pcb"])?,
                schematic_file: text(&v["schematic"])?,
            };
            Ok(json!({"pcb":f.has_pcb(),"schematic":f.has_schematic(),"both":f.has_both()}))
        }
        GIT => {
            fields(v, &["a", "b"])?;
            let a = list(&v["a"], 2)?;
            let b = list(&v["b"], 2)?;
            if a.len() != 2 || b.len() != 2 {
                return Err("expected stamp pair".into());
            }
            use kicad_include_pure::git_editor_snapshot::{EditorSnapshot, FileStamp};
            let x = FileStamp {
                modified: signed(&a[0])?,
                size: signed(&a[1])?,
            };
            let y = FileStamp {
                modified: signed(&b[0])?,
                size: signed(&b[1])?,
            };
            let d = FileStamp::default();
            let snapshot = EditorSnapshot::default();
            Ok(
                json!({"eq":x==y,"ne":x!=y,"default":[d.modified,d.size],"empty_files":snapshot.settings.files.is_empty(),"empty_editors":snapshot.editors.is_empty()}),
            )
        }
        _ => Err("unknown unit".into()),
    }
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
        || !request["input"].is_object()
    {
        return fail(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    let name = unit.as_str().unwrap_or_default();
    if name == CSV {
        let mut remapped = request.clone();
        remapped["unit"] = json!("common.io.application.ui.p001");
        let mut reply = kicad_common_io_shim::dispatch(&remapped.to_string());
        reply["unit"] = unit;
        return reply;
    }
    if ![
        UNIT,
        kicad_io::easyeda::UNIT,
        kicad_io::easyeda::HEADER_UNIT,
        PADS,
        GIT,
    ]
    .contains(&name)
    {
        return fail(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(name, &request["input"]) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(Error::Invalid(message)) => fail(unit, case, "invalid_input", &message),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner}})
        }
    }
}
