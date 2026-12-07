// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
mod json;
use json::{Budget, Json, JsonError};
use kicad_bom_settings::{AllocError, BomField, BomFormatPreset, BomPreset, FilterScope, UNIT};
use kicad_core_json::{AdlSerializer, SerializerError};
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Value};
fn fields(v: &Value, names: &[&str]) -> Result<(), String> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        Err("unexpected fields".into())
    } else {
        Ok(())
    }
}
fn flag(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected boolean".into())
}
fn text(v: &Value) -> Result<WxString, String> {
    let a = v
        .as_array()
        .filter(|a| a.len() <= 128)
        .ok_or("expected at most 128 wide units")?;
    let units = a
        .iter()
        .map(|v| {
            v.as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or_else(|| "wide unit outside int32".into())
        })
        .collect::<Result<Vec<_>, String>>()?;
    WxString::from_units(&units).map_err(|_| "std::bad_alloc".into())
}
fn field(v: &Value) -> Result<BomField, String> {
    fields(v, &["name", "label", "show", "group_by"])?;
    Ok(BomField {
        name: text(&v["name"])?,
        label: text(&v["label"])?,
        show: flag(&v["show"])?,
        group_by: flag(&v["group_by"])?,
    })
}
fn view(v: &Value) -> Result<BomPreset, String> {
    fields(
        v,
        &[
            "name",
            "read_only",
            "fields_ordered",
            "sort_field",
            "sort_asc",
            "filter_string",
            "filter_scope",
            "group_symbols",
            "exclude_dnp",
            "include_excluded_from_bom",
        ],
    )?;
    let a = v["fields_ordered"]
        .as_array()
        .filter(|a| a.len() <= 32)
        .ok_or("expected at most 32 fields")?;
    Ok(BomPreset {
        name: text(&v["name"])?,
        read_only: flag(&v["read_only"])?,
        fields_ordered: a.iter().map(field).collect::<Result<_, _>>()?,
        sort_field: text(&v["sort_field"])?,
        sort_asc: flag(&v["sort_asc"])?,
        filter_string: text(&v["filter_string"])?,
        filter_scope: FilterScope(
            v["filter_scope"]
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .ok_or("scope outside int32")?,
        ),
        group_symbols: flag(&v["group_symbols"])?,
        exclude_dnp: flag(&v["exclude_dnp"])?,
        include_excluded_from_bom: flag(&v["include_excluded_from_bom"])?,
    })
}
fn format(v: &Value) -> Result<BomFormatPreset, String> {
    fields(
        v,
        &[
            "name",
            "read_only",
            "field_delimiter",
            "string_delimiter",
            "ref_delimiter",
            "ref_range_delimiter",
            "keep_tabs",
            "keep_line_breaks",
            "include_byte_order_mark",
        ],
    )?;
    Ok(BomFormatPreset {
        name: text(&v["name"])?,
        read_only: flag(&v["read_only"])?,
        field_delimiter: text(&v["field_delimiter"])?,
        string_delimiter: text(&v["string_delimiter"])?,
        ref_delimiter: text(&v["ref_delimiter"])?,
        ref_range_delimiter: text(&v["ref_range_delimiter"])?,
        keep_tabs: flag(&v["keep_tabs"])?,
        keep_line_breaks: flag(&v["keep_line_breaks"])?,
        include_byte_order_mark: flag(&v["include_byte_order_mark"])?,
    })
}
fn field_state(f: &BomField) -> Value {
    json!({"name":f.name.units(),"label":f.label.units(),"show":f.show,"group_by":f.group_by})
}
fn view_state(p: &BomPreset) -> Value {
    json!({"name":p.name.units(),"read_only":p.read_only,"fields_ordered":p.fields_ordered.iter().map(field_state).collect::<Vec<_>>(),"sort_field":p.sort_field.units(),"sort_asc":p.sort_asc,"filter_string":p.filter_string.units(),"filter_scope":p.filter_scope.0,"group_symbols":p.group_symbols,"exclude_dnp":p.exclude_dnp,"include_excluded_from_bom":p.include_excluded_from_bom})
}
fn format_state(p: &BomFormatPreset) -> Value {
    json!({"name":p.name.units(),"read_only":p.read_only,"field_delimiter":p.field_delimiter.units(),"string_delimiter":p.string_delimiter.units(),"ref_delimiter":p.ref_delimiter.units(),"ref_range_delimiter":p.ref_range_delimiter.units(),"keep_tabs":p.keep_tabs,"keep_line_breaks":p.keep_line_breaks,"include_byte_order_mark":p.include_byte_order_mark})
}
trait State: Default + PartialEq + AdlSerializer<Json> {
    fn read(v: &Value) -> Result<Self, String>;
    fn snapshot(&self) -> Value;
    fn name_less(&self, other: &Self) -> bool;
    fn builtin_valid(name: &str) -> bool;
    const HAS_LIST: bool;
    fn builtin(name: &str) -> Result<Self, String>;
    fn builtins() -> Result<Vec<Self>, String>;
}
fn alloc(_: AllocError) -> String {
    "std::bad_alloc".into()
}
impl State for BomField {
    fn read(v: &Value) -> Result<Self, String> {
        field(v)
    }
    fn snapshot(&self) -> Value {
        field_state(self)
    }
    fn name_less(&self, o: &Self) -> bool {
        self.name_less(o)
    }
    fn builtin_valid(_: &str) -> bool {
        false
    }
    const HAS_LIST: bool = false;
    fn builtin(_: &str) -> Result<Self, String> {
        Err("unknown builtin".into())
    }
    fn builtins() -> Result<Vec<Self>, String> {
        Err("no field builtin list".into())
    }
}
impl State for BomPreset {
    fn read(v: &Value) -> Result<Self, String> {
        view(v)
    }
    fn snapshot(&self) -> Value {
        view_state(self)
    }
    fn name_less(&self, o: &Self) -> bool {
        self.name_less(o)
    }
    fn builtin_valid(name: &str) -> bool {
        matches!(
            name,
            "default_editing" | "grouped_by_value" | "grouped_by_value_footprint" | "attributes"
        )
    }
    const HAS_LIST: bool = true;
    fn builtin(name: &str) -> Result<Self, String> {
        match name {
            "default_editing" => Self::default_editing().map_err(alloc),
            "grouped_by_value" => Self::grouped_by_value().map_err(alloc),
            "grouped_by_value_footprint" => Self::grouped_by_value_footprint().map_err(alloc),
            "attributes" => Self::attributes().map_err(alloc),
            _ => Err("unknown builtin".into()),
        }
    }
    fn builtins() -> Result<Vec<Self>, String> {
        Self::built_in_presets().map_err(alloc)
    }
}
impl State for BomFormatPreset {
    fn read(v: &Value) -> Result<Self, String> {
        format(v)
    }
    fn snapshot(&self) -> Value {
        format_state(self)
    }
    fn name_less(&self, o: &Self) -> bool {
        self.name_less(o)
    }
    fn builtin_valid(name: &str) -> bool {
        matches!(name, "csv" | "tsv" | "semicolons")
    }
    const HAS_LIST: bool = true;
    fn builtin(name: &str) -> Result<Self, String> {
        match name {
            "csv" => Self::csv().map_err(alloc),
            "tsv" => Self::tsv().map_err(alloc),
            "semicolons" => Self::semicolons().map_err(alloc),
            _ => Err("unknown builtin".into()),
        }
    }
    fn builtins() -> Result<Vec<Self>, String> {
        Self::built_in_presets().map_err(alloc)
    }
}
enum Step<T> {
    Set(T),
    Compare(T),
    From(Json),
    To(Json),
    Builtin(String),
    List,
}
enum RunError {
    Input(String),
    Serialize(SerializerError<JsonError>),
}
impl From<String> for RunError {
    fn from(s: String) -> Self {
        Self::Input(s)
    }
}
fn run<T: State>(input: &Value) -> Result<Value, RunError> {
    let mut state = if input["initial"].is_null() {
        T::default()
    } else {
        T::read(&input["initial"])?
    };
    let returning = flag(&input["returning_assert"])?;
    let list = input["steps"]
        .as_array()
        .filter(|a| a.len() <= 16)
        .ok_or_else(|| "expected at most 16 steps".to_string())?;
    let mut steps = Vec::new();
    let mut budget = Budget::new();
    for step in list {
        let op = step["op"]
            .as_str()
            .ok_or_else(|| "expected operation".to_string())?;
        steps.push(match op {
            "set" | "compare" => {
                fields(step, &["op", "value"])?;
                let value = T::read(&step["value"])?;
                if op == "set" {
                    Step::Set(value)
                } else {
                    Step::Compare(value)
                }
            }
            "from" | "to" => {
                fields(step, &["op", "value"])?;
                let value = json::parse(&step["value"], &mut budget, 0)?;
                if op == "from" {
                    Step::From(value)
                } else {
                    Step::To(value)
                }
            }
            "builtin" => {
                fields(step, &["op", "name"])?;
                {
                    let name = step["name"]
                        .as_str()
                        .filter(|n| T::builtin_valid(n))
                        .ok_or_else(|| "unknown builtin".to_string())?;
                    Step::Builtin(name.to_string())
                }
            }
            "list" => {
                fields(step, &["op"])?;
                if !T::HAS_LIST {
                    return Err("no field builtin list".to_string().into());
                }
                Step::List
            }
            _ => return Err("unknown operation".to_string().into()),
        });
    }
    let mut results = Vec::new();
    for step in steps {
        let result = match step {
            Step::Set(value) => {
                state = value;
                json!({"status":"ok"})
            }
            Step::Builtin(name) => {
                state = T::builtin(&name)?;
                json!({"status":"ok"})
            }
            Step::Compare(other) => {
                json!({"status":"ok","eq":state==other,"ne":state!=other,"lt":state.name_less(&other),"reverse_lt":other.name_less(&state)})
            }
            Step::List => {
                json!({"status":"ok","presets":T::builtins()?.iter().map(State::snapshot).collect::<Vec<_>>()})
            }
            Step::From(j) => match T::from_json(&j, &mut state) {
                Ok(()) => json!({"status":"ok"}),
                Err(SerializerError::Json(e)) => {
                    json!({"status":"json_exception","id":e.id,"message":e.message})
                }
                Err(e) => return Err(RunError::Serialize(e)),
            },
            Step::To(mut j) => {
                let mut count = 0u32;
                let result = if returning {
                    T::to_json(&mut j, &state, &mut |_| {
                        count += 1;
                        Ok(())
                    })
                } else {
                    T::to_json(&mut j, &state, &mut kicad_core_json::deferred_assert)
                };
                match result {
                    Ok(()) => json!({"status":"ok","json":j.wire(),"assertions":count}),
                    Err(SerializerError::Json(e)) => {
                        json!({"status":"json_exception","id":e.id,"message":e.message})
                    }
                    Err(e) => return Err(RunError::Serialize(e)),
                }
            }
        };
        results.push(json!({"result":result,"state":state.snapshot()}));
    }
    Ok(json!({"results":results,"state":state.snapshot()}))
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
    if request.as_object().is_none_or(|o| o.len() != 3)
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !request.get("input").is_some_and(Value::is_object)
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    let input = &request["input"];
    if let Err(e) = fields(input, &["kind", "initial", "steps", "returning_assert"]) {
        return failure(unit, case, "invalid_input", &e);
    }
    let result = match input["kind"].as_str() {
        Some("field") => run::<BomField>(input),
        Some("view") => run::<BomPreset>(input),
        Some("format") => run::<BomFormatPreset>(input),
        _ => Err(RunError::Input("unknown kind".into())),
    };
    match result {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(RunError::Input(e)) => failure(
            unit,
            case,
            if e == "std::bad_alloc" {
                "execution_error"
            } else {
                "invalid_input"
            },
            &e,
        ),
        Err(RunError::Serialize(SerializerError::Unported {
            upstream,
            unit: owner,
        })) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner}})
        }
        Err(RunError::Serialize(SerializerError::Alloc { .. })) => {
            failure(unit, case, "execution_error", "std::bad_alloc")
        }
        Err(RunError::Serialize(SerializerError::Undefined { reason, .. })) => {
            failure(unit, case, "invalid_input", reason)
        }
        Err(RunError::Serialize(SerializerError::Json(e))) => {
            failure(unit, case, "execution_error", &e.message)
        }
    }
}
