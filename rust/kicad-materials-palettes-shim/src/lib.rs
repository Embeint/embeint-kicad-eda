// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_calculator::{self as calc, Error, MatchHost};
use kicad_gal::color4d::Color4D;
use kicad_kiplatform_wxgtk::host::Colour;
use kicad_map_helpers::WxString;
use kicad_pcb::stackup::{self as stack, BoardStackupItemType as Kind, PaletteHost};
use serde_json::{json, Value};
type Result<T> = core::result::Result<T, Error>;
fn err<T>(message: &'static str) -> Result<T> {
    Err(Error::Undefined(message))
}
fn fields(v: &Value, names: &[&str]) -> Result<()> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        return err("unexpected fields");
    }
    Ok(())
}
fn at<'a>(v: &'a Value, name: &str) -> &'a Value {
    v.get(name).unwrap_or(&Value::Null)
}
fn array(v: &Value, bound: usize) -> Result<&[Value]> {
    v.as_array()
        .filter(|a| a.len() <= bound)
        .map(Vec::as_slice)
        .ok_or(Error::Undefined("expected bounded array"))
}
fn integer(v: &Value) -> Result<i32> {
    let n = v.as_i64().ok_or(Error::Undefined("expected int32"))?;
    i32::try_from(n).map_err(|_| Error::Undefined("expected int32"))
}
fn boolean(v: &Value) -> Result<bool> {
    v.as_bool().ok_or(Error::Undefined("expected boolean"))
}
fn text(v: &Value) -> Result<WxString> {
    let a = array(v, 4096)?;
    let units = a.iter().map(integer).collect::<Result<Vec<_>>>()?;
    WxString::from_units(&units).map_err(|_| Error::Alloc)
}
fn kind(v: &Value) -> Result<Kind> {
    let n = integer(v)?;
    let n = u8::try_from(n).map_err(|_| Error::Undefined("undefined stackup enum conversion"))?;
    stack_result(Kind::from_native(n))
}
fn stack_result<T>(r: stack::Result<T>) -> Result<T> {
    r.map_err(|e| match e {
        stack::Error::Undefined(s) => Error::Undefined(s),
        stack::Error::Alloc => Error::Alloc,
        stack::Error::Unported { unit, upstream } => Error::Unported { unit, upstream },
    })
}
fn color(value: &Color4D) -> Value {
    json!([
        value.r.to_bits(),
        value.g.to_bits(),
        value.b.to_bits(),
        value.a.to_bits()
    ])
}
struct CHost;
impl MatchHost for CHost {
    fn decimal_separator(&mut self) -> Result<u8> {
        Ok(b'.')
    }
    fn to_double(&mut self, value: &WxString) -> Result<Option<f64>> {
        // C locale wcstod. Non-ASCII cannot be a digit or whitespace here;
        // it terminates a successfully parsed ASCII prefix just as wcstod does.
        let s: String = value
            .units()
            .iter()
            .take_while(|&&c| c > 0 && c < 128)
            .filter_map(|&c| char::from_u32(c as u32))
            .collect();
        let s = s.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
        let body = s.strip_prefix(['+', '-']).unwrap_or(s).to_ascii_lowercase();
        if body.starts_with("0x") {
            // UNPORTED(pcb_calculator.application.thin.replacement.p001): wxString::ToDouble extended numeric host
            return Err(Error::Unported {
                unit: calc::UNIT,
                upstream: "wxString::ToDouble extended numeric host",
            });
        }
        if body.starts_with("inf") {
            return Ok(Some(if s.starts_with('-') {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }));
        }
        if body.starts_with("nan") {
            return Ok(Some(f64::NAN));
        }
        let b = s.as_bytes();
        let mut end = usize::from(s.starts_with(['+', '-']));
        let mut digits = 0;
        while b.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
            digits += 1;
        }
        if b.get(end) == Some(&b'.') {
            end += 1;
            while b.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
                digits += 1;
            }
        }
        if digits == 0 {
            return Ok(None);
        }
        if b.get(end).is_some_and(|c| *c == b'e' || *c == b'E') {
            let start = end;
            end += 1;
            if b.get(end).is_some_and(|c| *c == b'+' || *c == b'-') {
                end += 1;
            }
            let first = end;
            while b.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
            if first == end {
                end = start;
            }
        }
        let token = s.get(..end).ok_or(Error::Undefined("numeric prefix"))?;
        let number = token
            .parse::<f64>()
            .map_err(|_| Error::Undefined("numeric prefix"))?;
        if !number.is_finite() {
            return Ok(None);
        }
        let nonzero = token
            .split(['e', 'E'])
            .next()
            .unwrap_or_default()
            .bytes()
            .any(|c| (b'1'..=b'9').contains(&c));
        if number == 0.0 && nonzero {
            return Ok(None);
        }
        if number != 0.0 && number.abs() <= f64::MIN_POSITIVE {
            // Tininess before rounding can set ERANGE even at MIN_POSITIVE.
            // UNPORTED(pcb_calculator.application.thin.replacement.p001): wxString::ToDouble underflow errno host
            return Err(Error::Unported {
                unit: calc::UNIT,
                upstream: "wxString::ToDouble underflow errno host",
            });
        }
        Ok(Some(number))
    }
}
impl PaletteHost for CHost {
    fn translate(&mut self, value: &WxString) -> stack::Result<WxString> {
        value.try_clone().map_err(|_| stack::Error::Alloc)
    }
    fn cmp_no_case(&mut self, left: &WxString, right: &WxString) -> stack::Result<bool> {
        let lower = |c: i32| if (65..=90).contains(&c) { c + 32 } else { c };
        Ok(left
            .units()
            .iter()
            .copied()
            .map(lower)
            .eq(right.units().iter().copied().map(lower)))
    }
}
fn fab(value: &stack::FabLayerColor, kind: Kind) -> Result<Value> {
    Ok(
        json!({"name":value.get_name().units(),"color":color(&stack_result(value.get_color(kind))?),
        "gerber":stack_result(value.get_color_as_string(&mut CHost))?.units()}),
    )
}
fn run(unit: &str, input: &Value) -> Result<Value> {
    let operation = at(input, "kind")
        .as_str()
        .ok_or(Error::Undefined("unknown program kind"))?;
    if unit == calc::UNIT {
        return match operation {
            "catalogs" => {
                fields(input, &["kind"])?;
                Ok(json!({
                    "dielectric":calc::standard_relative_dielectric_constant_list()?.iter().map(WxString::units).collect::<Vec<_>>(),
                    "loss":calc::standard_loss_tangent_list()?.iter().map(WxString::units).collect::<Vec<_>>(),
                    "resistivity":calc::standard_resistivity_list()?.iter().map(WxString::units).collect::<Vec<_>>(),
                    "conductor":calc::standard_cable_conductor_list()?.iter().map(WxString::units).collect::<Vec<_>>(),
                    "temperature":calc::standard_cable_temp_coef_list()?.iter().map(WxString::units).collect::<Vec<_>>()
                }))
            }
            "match" => {
                fields(input, &["kind", "list", "value"])?;
                let list = array(at(input, "list"), 1024)?
                    .iter()
                    .map(text)
                    .collect::<Result<Vec<_>>>()?;
                let value = text(at(input, "value"))?;
                let mut index = 0;
                let found = calc::find_match(&list, &value, &mut index, &mut CHost)?;
                Ok(json!({"found":found,"index":index}))
            }
            "transline" => {
                fields(input, &["kind", "type"])?;
                let n = integer(at(input, "type"))?;
                if !(0..=15).contains(&n) {
                    return err("undefined transline enum conversion");
                }
                let _: calc::TranslineIdent<'_, ()> = calc::TranslineIdent::new(n as u32)?;
                err("unavailable source constructor")
            }
            _ => err("unknown program kind"),
        };
    }
    let palettes = stack_result(stack::StackupPalettes::new())?;
    match operation {
        "finishes" => {
            fields(input, &["kind", "translate"])?;
            let translate = boolean(at(input, "translate"))?;
            Ok(
                json!({"values":stack_result(stack::get_standard_copper_finishes(translate,&mut CHost))?.iter().map(WxString::units).collect::<Vec<_>>()}),
            )
        }
        "palette_identity" => {
            fields(input, &["kind", "left", "right"])?;
            let left = kind(at(input, "left"))?;
            let right = kind(at(input, "right"))?;
            let a = palettes.get_standard_colors(left);
            let b = palettes.get_standard_colors(right);
            let name_same = if a.is_empty() || b.is_empty() {
                Value::Null
            } else {
                json!(core::ptr::eq(
                    palettes
                        .get_standard_color_name(left, 0)
                        .map_err(|_| Error::Undefined("stackup color index out of bounds"))?,
                    palettes
                        .get_standard_color_name(right, 0)
                        .map_err(|_| Error::Undefined("stackup color index out of bounds"))?
                ))
            };
            Ok(json!({"same_list":core::ptr::eq(a,b),"same_name":name_same}))
        }
        "palette" => {
            fields(input, &["kind", "type"])?;
            let k = kind(at(input, "type"))?;
            let values = palettes
                .get_standard_colors(k)
                .iter()
                .map(|v| fab(v, k))
                .collect::<Result<Vec<_>>>()?;
            Ok(
                json!({"values":values,"user_index":palettes.get_color_user_defined_list_idx(k),"not_specified":stack_result(stack::not_specified_prm())?.units()}),
            )
        }
        "index" => {
            fields(input, &["kind", "type", "index", "op"])?;
            let k = kind(at(input, "type"))?;
            let index = integer(at(input, "index"))?;
            match at(input, "op").as_str() {
                Some("custom") => Ok(json!({"value":palettes.is_custom_color_idx(k,index)})),
                Some("default") => {
                    Ok(json!({"value":color(&stack_result(palettes.get_default_user_color(k))?)}))
                }
                Some("color") => {
                    Ok(json!({"value":color(&stack_result(palettes.get_standard_color(k,index))?)}))
                }
                Some("name") => Ok(
                    json!({"value":stack_result(palettes.get_standard_color_name(k,index))?.units()}),
                ),
                _ => err("unknown index operation"),
            }
        }
        "color" => {
            fields(input, &["kind", "type", "init"])?;
            let k = kind(at(input, "type"))?;
            let init = at(input, "init");
            let value = if init.is_null() {
                stack::FabLayerColor::default()
            } else {
                fields(init, &["name", "rgba"])?;
                let name = text(at(init, "name"))?;
                let a = array(at(init, "rgba"), 4)?;
                if a.len() != 4 {
                    return err("expected four channels");
                }
                let mut channels = [0_u8; 4];
                for (c, v) in channels.iter_mut().zip(a) {
                    *c = u8::try_from(integer(v)?)
                        .map_err(|_| Error::Undefined("channel out of range"))?;
                }
                let [red, green, blue, alpha] = channels;
                stack_result(stack::FabLayerColor::new(
                    &name,
                    &Colour {
                        red,
                        green,
                        blue,
                        alpha,
                    },
                ))?
            };
            fab(&value, k)
        }
        "normalized" => {
            fields(input, &["kind", "name"])?;
            let name = text(at(input, "name"))?;
            Ok(json!({"value":stack_result(stack::is_color_name_normalized(&name,&mut CHost))?}))
        }
        "row" => {
            fields(input, &["kind", "sub_item", "row"])?;
            let sub = integer(at(input, "sub_item"))?;
            let row = integer(at(input, "row"))?;
            let value: stack::BoardStackupRowUiItem<'_, (), ()> =
                stack::BoardStackupRowUiItem::new(None, sub, row);
            Ok(
                json!({"item_null":value.item.is_none(),"sub_item":value.sub_item,"row":value.row,"enabled":value.enabled,
                "controls_null":value.controls.iter().map(Option::is_none).collect::<Vec<_>>(),"color":color(&value.user_color)}),
            )
        }
        "panel" => {
            fields(input, &["kind"])?;
            let _: stack::PanelSetupBoardStackup<()> =
                stack_result(stack::PanelSetupBoardStackup::new())?;
            err("unavailable source constructor")
        }
        _ => err("unknown program kind"),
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
        || !at(&request, "input").is_object()
    {
        return fail(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != calc::UNIT && unit != stack::UNIT {
        return fail(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(unit.as_str().unwrap_or_default(), at(&request, "input")) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(Error::Undefined(m)) => fail(unit, case, "invalid_input", m),
        Err(Error::Alloc) => fail(unit, case, "invalid_input", "allocation refused"),
        Err(Error::Unported {
            unit: owner,
            upstream,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
        }
    }
}
