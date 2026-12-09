// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_render_values::{
    trackball::{self, Memory, Vec3},
    ColorRgba, Image, OrphanContext, OrphanScope, UNIT,
};
use serde_json::{json, Value};
const INVALID: &str = "invalid render values input";
type Result<T> = core::result::Result<T, &'static str>;
fn fields(v: &Value, names: &[&str]) -> Result<()> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|s| !o.contains_key(*s)))
    {
        Err(INVALID)
    } else {
        Ok(())
    }
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or(INVALID)
}
fn array(v: &Value) -> Result<&[Value]> {
    v.as_array().map(Vec::as_slice).ok_or(INVALID)
}
fn arr<const N: usize>(v: &Value) -> Result<&[Value; N]> {
    array(v)?.try_into().map_err(|_| INVALID)
}
fn uint(v: &Value) -> Result<u32> {
    v.as_u64()
        .or_else(|| v.as_i64().and_then(|n| u64::try_from(n).ok()))
        .and_then(|v| u32::try_from(v).ok())
        .ok_or(INVALID)
}
fn index(v: &Value) -> Result<usize> {
    Ok(uint(v)? as usize)
}
fn word(v: &Value, n: usize) -> Result<u64> {
    let s = text(v)?;
    if s.len() != n
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(INVALID);
    }
    u64::from_str_radix(s, 16).map_err(|_| INVALID)
}
fn scalar(v: &Value) -> Result<f64> {
    Ok(f64::from_bits(word(v, 16)?))
}
fn f32scalar(v: &Value) -> Result<f32> {
    Ok(f32::from_bits(word(v, 8)? as u32))
}
fn byte(v: &Value) -> Result<u8> {
    u8::try_from(uint(v)?).map_err(|_| INVALID)
}
fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}
fn fb(v: f32) -> String {
    format!("{:08x}", v.to_bits())
}
fn native<T>(v: kicad_render_values::Result<T>) -> Result<T> {
    v.map_err(|_| INVALID)
}
fn color(v: &Value) -> Result<ColorRgba> {
    let a = arr::<4>(v)?;
    Ok(ColorRgba::rgba([
        byte(&a[0])?,
        byte(&a[1])?,
        byte(&a[2])?,
        byte(&a[3])?,
    ]))
}
fn run(v: &Value) -> Result<Value> {
    match text(&v["action"])? {
        "math" => {
            fields(v, &["action", "memory", "ops"])?;
            let a = array(&v["memory"])?;
            let ops = array(&v["ops"])?;
            if a.len() > 1024 || ops.len() > 4096 {
                return Err(INVALID);
            }
            let mut m = native(Memory::new(
                a.iter().map(scalar).collect::<Result<Vec<_>>>()?,
            ))?;
            let mut steps = vec![
                json!({"memory":m.values().iter().copied().map(bits).collect::<Vec<_>>(),"value":null}),
            ];
            for o in ops {
                let n = text(&o["op"])?;
                let value = match n {
                    "zero" | "normal" | "normalize_quat" | "length" | "matrix" => {
                        fields(o, &["op", "a"])?;
                        let a = index(&o["a"])?;
                        match n {
                            "zero" => {
                                native(m.zero(a))?;
                                Value::Null
                            }
                            "normal" => {
                                native(m.normal(a))?;
                                Value::Null
                            }
                            "normalize_quat" => {
                                native(m.normalize_quat(a))?;
                                Value::Null
                            }
                            "length" => json!(bits(native(m.length(a))?)),
                            _ => json!(native(m.matrix(a))?.map(|row| row.map(fb))),
                        }
                    }
                    "set" => {
                        fields(o, &["op", "a", "xyz"])?;
                        let p = arr::<3>(&o["xyz"])?;
                        native(m.set(
                            index(&o["a"])?,
                            Vec3::new(scalar(&p[0])?, scalar(&p[1])?, scalar(&p[2])?),
                        ))?;
                        Value::Null
                    }
                    "copy" => {
                        fields(o, &["op", "a", "d"])?;
                        native(m.copy(index(&o["a"])?, index(&o["d"])?))?;
                        Value::Null
                    }
                    "add" | "sub" | "cross" | "add_quats" => {
                        fields(o, &["op", "a", "b", "d"])?;
                        let a = index(&o["a"])?;
                        let b = index(&o["b"])?;
                        let d = index(&o["d"])?;
                        native(match n {
                            "cross" => m.cross(a, b, d),
                            "add_quats" => m.add_quats(a, b, d),
                            _ => m.binary(a, b, d, n == "sub"),
                        })?;
                        Value::Null
                    }
                    "dot" => {
                        fields(o, &["op", "a", "b"])?;
                        json!(bits(native(m.dot(index(&o["a"])?, index(&o["b"])?))?))
                    }
                    "scale" | "axis" => {
                        let a = index(&o["a"])?;
                        let x = scalar(&o["x"])?;
                        if n == "scale" {
                            fields(o, &["op", "a", "x"])?;
                            native(m.scale(a, x))?;
                        } else {
                            fields(o, &["op", "a", "x", "d"])?;
                            native(m.axis(a, x, index(&o["d"])?))?;
                        }
                        Value::Null
                    }
                    "trackball" => {
                        fields(o, &["op", "d", "xy"])?;
                        let a = arr::<4>(&o["xy"])?;
                        native(m.trackball(
                            index(&o["d"])?,
                            [
                                scalar(&a[0])?,
                                scalar(&a[1])?,
                                scalar(&a[2])?,
                                scalar(&a[3])?,
                            ],
                        ))?;
                        Value::Null
                    }
                    "project" => {
                        fields(o, &["op", "r", "x", "y"])?;
                        json!(bits(trackball::project(
                            scalar(&o["r"])?,
                            scalar(&o["x"])?,
                            scalar(&o["y"])?
                        )))
                    }
                    _ => return Err(INVALID),
                };
                steps.push(json!({"memory":m.values().iter().copied().map(bits).collect::<Vec<_>>(),"value":value}));
            }
            Ok(json!({"steps":steps}))
        }
        "color" => {
            fields(v, &["action", "kind", "value", "alpha"])?;
            let mut c = match text(&v["kind"])? {
                "zero" => {
                    if !v["value"].is_null() {
                        return Err(INVALID);
                    }
                    ColorRgba::zero()
                }
                "bytes3" => {
                    let a = arr::<3>(&v["value"])?;
                    ColorRgba::rgb([byte(&a[0])?, byte(&a[1])?, byte(&a[2])?])
                }
                "bytes4" => color(&v["value"])?,
                "float3" => {
                    let a = arr::<3>(&v["value"])?;
                    native(ColorRgba::float_rgb(kicad_math::vector::Vector3::new(
                        f32scalar(&a[0])?,
                        f32scalar(&a[1])?,
                        f32scalar(&a[2])?,
                    )))?
                }
                "float4" => {
                    let a = arr::<4>(&v["value"])?;
                    native(ColorRgba::float_rgba([
                        f32scalar(&a[0])?,
                        f32scalar(&a[1])?,
                        f32scalar(&a[2])?,
                        f32scalar(&a[3])?,
                    ]))?
                }
                "blend" => {
                    let a = array(&v["value"])?;
                    if !(2..=4).contains(&a.len()) {
                        return Err(INVALID);
                    }
                    native(ColorRgba::blend(
                        &a.iter().map(color).collect::<Result<Vec<_>>>()?,
                    ))?
                }
                _ => return Err(INVALID),
            };
            if !v["alpha"].is_null() {
                c.alpha = Some(byte(&v["alpha"])?);
            }
            let floats = if c.alpha.is_some() {
                json!(native(c.floats())?.map(fb))
            } else {
                Value::Null
            };
            Ok(
                json!({"channels":[Some(c.rgb[0]),Some(c.rgb[1]),Some(c.rgb[2]),c.alpha],"float":floats}),
            )
        }
        "image" => {
            fields(v, &["action", "size"])?;
            let a = arr::<2>(&v["size"])?;
            let x = uint(&a[0])?;
            let y = uint(&a[1])?;
            if x.wrapping_mul(y) > 4096 {
                return Err(INVALID);
            }
            let i = native(Image::new(x, y))?;
            Ok(json!({"size":[i.width(),i.height()],"pixels":i.buffer()}))
        }
        "orphan" => {
            fields(v, &["action", "ops"])?;
            let ops = array(&v["ops"])?;
            if ops.len() > 4096 {
                return Err(INVALID);
            }
            let mut ctx = OrphanContext::default();
            let mut slots: Vec<Option<OrphanScope>> = (0..32).map(|_| None).collect();
            let mut states = vec![ctx.active()];
            for o in ops {
                fields(o, &["op", "slot"])?;
                let n = text(&o["op"])?;
                match n {
                    "active" => {
                        if !o["slot"].is_null() {
                            return Err(INVALID);
                        }
                    }
                    "open" | "close" => {
                        let slot = slots.get_mut(index(&o["slot"])?).ok_or(INVALID)?;
                        if n == "open" {
                            if slot.is_some() {
                                return Err(INVALID);
                            }
                            *slot = Some(ctx.enter());
                        } else {
                            ctx.leave(slot.take().ok_or(INVALID)?);
                        }
                    }
                    _ => return Err(INVALID),
                }
                states.push(ctx.active());
            }
            Ok(json!({"active":states}))
        }
        _ => Err(INVALID),
    }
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
        Ok(v) => json!({"unit":unit,"case":case,"result":v}),
        Err(_) => error(unit, case, "invalid_input", INVALID),
    }
}
