// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_export::u3d::{
    self, BitStreamWriter, Color, ContextManager, DataBlock, Error, Mesh, Writer,
};
use kicad_math::vector::Vector3D;
use serde_json::{json, Value};
type Result<T> = core::result::Result<T, Error>;
fn invalid<T>(message: &'static str) -> Result<T> {
    Err(Error::Invalid(message))
}
fn fields(v: &Value, names: &[&str]) -> Result<()> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        return invalid("unexpected fields");
    }
    Ok(())
}
fn at<'a>(v: &'a Value, name: &str) -> &'a Value {
    v.get(name).unwrap_or(&Value::Null)
}
fn uint(v: &Value) -> Result<u64> {
    if !v.is_u64() && !v.is_i64() {
        return invalid("expected unsigned integer");
    }
    v.as_u64()
        .or_else(|| v.as_i64().and_then(|n| u64::try_from(n).ok()))
        .ok_or(Error::Invalid("expected unsigned integer"))
}
fn u32v(v: &Value) -> Result<u32> {
    u32::try_from(uint(v)?).map_err(|_| Error::Invalid("uint32 out of range"))
}
fn array(v: &Value, max: usize) -> Result<&[Value]> {
    v.as_array()
        .filter(|v| v.len() <= max)
        .map(Vec::as_slice)
        .ok_or(Error::Invalid("expected bounded array"))
}
fn words(v: &Value) -> Result<Vec<u32>> {
    array(v, 262144)?.iter().map(u32v).collect()
}
fn color(v: &Value) -> Result<Color> {
    let a = array(v, 4)?;
    if a.len() != 4 {
        return invalid("expected four color bit patterns");
    }
    let mut result = [0_f32; 4];
    for (r, v) in result.iter_mut().zip(a) {
        *r = f32::from_bits(u32v(v)?);
    }
    Ok(Color(result))
}
fn output_block(b: &DataBlock) -> Value {
    json!({"type":b.block_type(),"priority":b.priority(),"data_size":b.data_size(),"data":b.data(),"metadata_size":b.metadata_size(),"metadata":b.metadata()})
}
fn block_op(b: &mut DataBlock, v: &Value) -> Result<()> {
    fields(v, &["op", "value"])?;
    if at(v, "op").as_str().is_none() {
        return invalid("missing operation");
    }
    match at(v, "op").as_str() {
        Some("data_size") => b.set_data_size(u32v(at(v, "value"))?),
        Some("metadata_size") => b.set_metadata_size(u32v(at(v, "value"))?),
        Some("type") => {
            b.set_block_type(u32v(at(v, "value"))?);
            Ok(())
        }
        Some("priority") => {
            b.set_priority(u32v(at(v, "value"))?);
            Ok(())
        }
        Some("data") => b.set_data(&words(at(v, "value"))?),
        Some("metadata") => {
            b.set_metadata(&words(at(v, "value"))?);
            Ok(())
        }
        _ => invalid("unknown block operation"),
    }
}
fn read_block(v: &Value) -> Result<DataBlock> {
    let mut b = DataBlock::new();
    for op in array(v, 64)? {
        block_op(&mut b, op)?;
    }
    Ok(b)
}
fn run(input: &Value) -> Result<Value> {
    fields(input, &["kind", "steps"])?;
    let steps = array(at(input, "steps"), 20000)?;
    let mut trace = Vec::new();
    let mut output_words = 0_usize;
    let mut writer_bytes = 0_usize;
    match at(input, "kind").as_str() {
        Some("block") => {
            let mut b = DataBlock::new();
            for step in steps {
                block_op(&mut b, step)?;
                output_words += b.data().len() + b.metadata().len();
                if output_words > 8_388_608 {
                    return invalid("output word limit exceeded");
                }
                trace.push(output_block(&b));
            }
        }
        Some("context") => {
            let mut c = ContextManager::new();
            for step in steps {
                fields(step, &["op", "context", "symbol"])?;
                let context = u32v(at(step, "context"))?;
                let symbol = u32v(at(step, "symbol"))?;
                if at(step, "op").as_str().is_none() {
                    return invalid("missing operation");
                }
                let out = match at(step, "op").as_str() {
                    Some("add") => {
                        c.add_symbol(context, symbol)?;
                        Value::Null
                    }
                    Some("frequency") => json!(c.symbol_frequency(context, symbol)),
                    Some("cumulative") => json!(c.cumulative_symbol_frequency(context, symbol)),
                    Some("total") => json!(c.total_symbol_frequency(context)),
                    Some("from_frequency") => json!(c.symbol_from_frequency(context, symbol)),
                    _ => return invalid("unknown context operation"),
                };
                trace.push(out);
            }
        }
        Some("writer") => {
            let mut w = BitStreamWriter::new()?;
            for step in steps {
                writer_bytes += 16;
                if writer_bytes > 524288 {
                    return invalid("writer byte limit exceeded");
                }
                let op = at(step, "op")
                    .as_str()
                    .ok_or(Error::Invalid("missing operation"))?;
                let mut block = None;
                match op {
                    "u8" | "u16" | "u32" | "u64" | "i32" | "f32" | "f64" | "string"
                    | "data_block" => {
                        fields(step, &["op", "value"])?;
                        let v = at(step, "value");
                        match op {
                            "u8" => w.write_u8(
                                u8::try_from(uint(v)?)
                                    .map_err(|_| Error::Invalid("uint8 out of range"))?,
                            )?,
                            "u16" => w.write_u16(
                                u16::try_from(uint(v)?)
                                    .map_err(|_| Error::Invalid("uint16 out of range"))?,
                            )?,
                            "u32" => w.write_u32(u32v(v)?)?,
                            "u64" => w.write_u64(uint(v)?)?,
                            "i32" => w.write_i32(
                                v.as_i64()
                                    .and_then(|v| i32::try_from(v).ok())
                                    .ok_or(Error::Invalid("int32 out of range"))?,
                            )?,
                            "f32" => w.write_f32(f32::from_bits(u32v(v)?))?,
                            "f64" => w.write_f64(f64::from_bits(uint(v)?))?,
                            "string" => {
                                let bytes: core::result::Result<Vec<_>, _> = array(v, 131072)?
                                    .iter()
                                    .map(|v| {
                                        u8::try_from(uint(v)?)
                                            .map_err(|_| Error::Invalid("uint8 out of range"))
                                    })
                                    .collect();
                                let bytes = bytes?;
                                writer_bytes += bytes.len();
                                if writer_bytes > 524288 {
                                    return invalid("writer byte limit exceeded");
                                }
                                w.write_string(&bytes)?;
                            }
                            "data_block" => {
                                let b = read_block(v)?;
                                writer_bytes += b.data_size() as usize + b.metadata_size() as usize;
                                if writer_bytes > 524288 {
                                    return invalid("writer byte limit exceeded");
                                }
                                w.write_data_block(&b)?;
                            }
                            _ => return invalid("unknown writer operation"),
                        }
                    }
                    "compressed_u8" | "compressed_u16" | "compressed_u32" => {
                        fields(step, &["op", "context", "value"])?;
                        let c = u32v(at(step, "context"))?;
                        let n = uint(at(step, "value"))?;
                        match op {
                            "compressed_u8" => w.write_compressed_u8(
                                c,
                                u8::try_from(n)
                                    .map_err(|_| Error::Invalid("uint8 out of range"))?,
                            )?,
                            "compressed_u16" => w.write_compressed_u16(
                                c,
                                u16::try_from(n)
                                    .map_err(|_| Error::Invalid("uint16 out of range"))?,
                            )?,
                            _ => w.write_compressed_u32(
                                c,
                                u32::try_from(n)
                                    .map_err(|_| Error::Invalid("uint32 out of range"))?,
                            )?,
                        }
                    }
                    "align_byte" | "align_4byte" | "count" | "block" => {
                        fields(step, &["op"])?;
                        match op {
                            "align_byte" => w.align_to_byte()?,
                            "align_4byte" => w.align_to_4byte()?,
                            "block" => {
                                let b = w.data_block()?;
                                output_words += b.data().len();
                                if output_words > 8_388_608 {
                                    return invalid("output word limit exceeded");
                                }
                                block = Some(output_block(&b));
                            }
                            _ => {}
                        }
                    }
                    _ => return invalid("unknown writer operation"),
                }
                trace.push(json!({"bits":w.bit_count(),"block":block}));
            }
        }
        Some("mesh") => {
            let mut mesh = Mesh::default();
            for step in steps {
                let op = at(step, "op")
                    .as_str()
                    .ok_or(Error::Invalid("missing operation"))?;
                let result = match op {
                    "diffuse" | "specular" | "hash" => {
                        fields(step, &["op", "color"])?;
                        let c = color(at(step, "color"))?;
                        match op {
                            "diffuse" => json!(mesh.get_or_add_unique_diffuse_color(c)?),
                            "specular" => json!(mesh.get_or_add_unique_specular_color(c)?),
                            _ => json!(c.std_hash()),
                        }
                    }
                    "coords" | "indices" => {
                        fields(step, &["op", "count"])?;
                        let n = uint(at(step, "count"))?;
                        if n > 65536 {
                            return invalid("mesh count limit");
                        }
                        if op == "coords" {
                            mesh.coords.resize(n as usize, Vector3D::new(0.0, 0.0, 0.0));
                        } else {
                            mesh.coord_indices.resize(n as usize, 0);
                        }
                        json!(mesh.is_empty())
                    }
                    _ => return invalid("unknown mesh operation"),
                };
                output_words += (mesh.diffuse_colors.len() + mesh.specular_colors.len()) * 4;
                if output_words > 8_388_608 {
                    return invalid("output word limit exceeded");
                }
                let bits =
                    |v: &[Color]| v.iter().map(|c| c.0.map(f32::to_bits)).collect::<Vec<_>>();
                trace.push(json!({"value":result,"empty":mesh.is_empty(),"diffuse":bits(&mesh.diffuse_colors),"specular":bits(&mesh.specular_colors)}));
            }
        }
        Some("writer_init") => {
            if !steps.is_empty() {
                return invalid("writer_init has no steps");
            }
            let _: Writer<()> = Writer::new(b"")?;
        }
        _ => return invalid("unknown program kind"),
    }
    Ok(json!({"steps":trace}))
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
    if unit != u3d::UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(at(&request, "input")) {
        Ok(v) => json!({"unit":unit,"case":case,"result":v}),
        Err(Error::Invalid(m)) => failure(unit, case, "invalid_input", m),
        Err(Error::Allocation) => failure(unit, case, "invalid_input", "allocation failed"),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
        }
    }
}
