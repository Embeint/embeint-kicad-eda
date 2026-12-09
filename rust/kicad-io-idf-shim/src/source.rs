// SPDX-License-Identifier: GPL-3.0-or-later
//! Source programs use real constructors and retain state after each source exception.
use super::*;
use kicad_io_idf::common::{IdfErrorException, IdfNote};
use kicad_io_idf::{helpers as h, idf3 as e, stream as io};

enum StepError {
    Input(String),
    Body(IdfError),
}
impl From<String> for StepError {
    fn from(s: String) -> Self {
        Self::Input(s)
    }
}
impl From<IdfError> for StepError {
    fn from(s: IdfError) -> Self {
        Self::Body(s)
    }
}
type R = Result<Value, StepError>;
fn int(v: &Obj, k: &str) -> Result<i32, String> {
    integer(v, k, i64::from(i32::MIN), i64::from(i32::MAX)).map(|v| v as i32)
}
fn boolean(v: &Obj, k: &str) -> Result<bool, String> {
    get(v, k)?
        .as_bool()
        .ok_or_else(|| "expected boolean".into())
}
fn output(v: &Value) -> Result<io::MemoryOutput, String> {
    let v = object(v)?;
    keys(v, &["state", "flags", "width", "precision", "fill"])?;
    let mut out = io::MemoryOutput {
        state: integer(v, "state", 0, 7)? as u8,
        ..io::MemoryOutput::default()
    };
    out.format.width = integer(v, "width", -512, 512)?;
    out.format.precision = integer(v, "precision", -10, 512)?;
    out.format.fill = char::from(integer(v, "fill", 0, 255)? as u8);
    for flag in array(get(v, "flags")?)? {
        match flag.as_str().ok_or("expected flag")? {
            "scientific" => out.format.flags.scientific = true,
            "showpos" => out.format.flags.showpos = true,
            "showpoint" => out.format.flags.showpoint = true,
            "uppercase" => out.format.flags.uppercase = true,
            "left" => out.format.flags.left = true,
            "right" => out.format.flags.right = true,
            "internal" => out.format.flags.internal = true,
            _ => return Err("invalid flag".into()),
        }
    }
    Ok(out)
}
fn output_state(o: &io::MemoryOutput) -> Value {
    json!({"bytes":hex_bytes(&o.bytes),"state":o.state,"width":o.format.width,
        "precision":o.format.precision,"fixed":o.format.flags.fixed})
}
fn input(v: &Obj) -> Result<io::MemoryInput, String> {
    let bytes = decode_bytes(get(v, "bytes")?)?;
    let position = integer(v, "pos", 0, bytes.len() as i64)? as usize;
    let state = integer(v, "state", 0, 7)? as u8;
    Ok(io::MemoryInput {
        bytes,
        position,
        state,
    })
}
fn stream_state(i: &io::MemoryInput) -> Value {
    json!({"state":i.state,"pos":i.position})
}
fn ctor(v: &Value) -> Result<IdfSegment, StepError> {
    let v = object(v)?;
    let kind = get(v, "ctor")?
        .as_str()
        .ok_or("expected constructor".to_string())?;
    Ok(match kind {
        "default" => {
            keys(v, &["ctor"])?;
            IdfSegment::new()?
        }
        "line" => {
            keys(v, &["ctor", "a", "b"])?;
            IdfSegment::line(&read_point(get(v, "a")?)?, &read_point(get(v, "b")?)?)?
        }
        "arc" => {
            keys(v, &["ctor", "a", "b", "angle", "kicad"])?;
            IdfSegment::arc(
                &read_point(get(v, "a")?)?,
                &read_point(get(v, "b")?)?,
                decode_bits(get(v, "angle")?)?,
                boolean(v, "kicad")?,
            )?
        }
        "members" => {
            keys(v, &["ctor", "value"])?;
            read_segment(get(v, "value")?)?
        }
        _ => return Err(StepError::Input("unknown constructor".into())),
    })
}
struct State {
    note: IdfNote,
    drill: IdfDrillData,
    segment: IdfSegment,
    outline: IdfOutline,
}
impl State {
    fn snapshot(&mut self) -> Result<Value, IdfError> {
        let (x, y) = self.note.get_position()?;
        let (height, length) = self.note.get_size()?;
        let kicad_io_idf::common::IdfDrillMembers {
            dia,
            x: dx,
            y: dy,
            plating,
            kref,
            khole,
            refdes: reference,
            holetype: hole,
            owner,
        } = self.drill.members();
        let drill = json!({"dia":bits(dia),"x":bits(dx),"y":bits(dy),"plating":plating.0,"kref":kref.0,
            "khole":khole.0,"refdes":hex_bytes(reference),"holetype":hex_bytes(hole),"owner":owner.0});
        let dir = bits(self.outline.dir());
        let segments: Vec<Value> = self.outline.begin().map(|s| nullable_segment(s)).collect();
        Ok(
            json!({"note":{"text":hex_bytes(self.note.get_text()?),"x":bits(x),"y":bits(y),"height":bits(height),"length":bits(length)},
            "drill":drill,"segment":segment(&self.segment),"outline":{"dir":dir,"segments":segments}}),
        )
    }
    fn step(&mut self, v: &Value) -> R {
        let v = object(v)?;
        let kind = op(v)?;
        let value = match kind {
            "error" => {
                keys(v, &["op", "file", "method", "line", "message"])?;
                let optional = |v: &Value| {
                    if v.is_null() {
                        Ok(None)
                    } else {
                        decode_bytes(v).map(Some)
                    }
                };
                let file = optional(get(v, "file")?)?;
                let method = optional(get(v, "method")?)?;
                let err = IdfErrorException::nullable(
                    file.as_deref(),
                    method.as_deref(),
                    int(v, "line")?,
                    &decode_bytes(get(v, "message")?)?,
                )?;
                json!({"message":hex_bytes(&err.message),"what":hex_bytes(err.what()?)})
            }
            "note_new" => {
                keys(v, &["op"])?;
                self.note = IdfNote::new()?;
                Value::Null
            }
            "note_set" => {
                keys(v, &["op", "text", "position", "size"])?;
                self.note.set_text(&decode_bytes(get(v, "text")?)?)?;
                let a = read_point(get(v, "position")?)?;
                let b = read_point(get(v, "size")?)?;
                self.note.set_position(a.x, a.y)?;
                self.note.set_size(b.x, b.y)?;
                Value::Null
            }
            "drill_new" => {
                keys(v, &["op", "args"])?;
                self.drill = if get(v, "args")?.is_null() {
                    IdfDrillData::new()?
                } else {
                    let a = object(get(v, "args")?)?;
                    keys(
                        a,
                        &["dia", "position", "plating", "refdes", "hole", "owner"],
                    )?;
                    let p = read_point(get(a, "position")?)?;
                    IdfDrillData::with_values(
                        decode_bits(get(a, "dia")?)?,
                        p.x,
                        p.y,
                        e::KeyPlating(int(a, "plating")?),
                        &decode_bytes(get(a, "refdes")?)?,
                        &decode_bytes(get(a, "hole")?)?,
                        e::KeyOwner(int(a, "owner")?),
                    )?
                };
                Value::Null
            }
            "note_read" | "drill_read" => {
                if kind == "note_read" {
                    keys(v, &["op", "bytes", "pos", "state", "unit", "board"])?;
                } else {
                    keys(
                        v,
                        &["op", "bytes", "pos", "state", "unit", "board", "version"],
                    )?;
                }
                let mut stream = input(v)?;
                let unit = e::IdfUnit(int(v, "unit")?);
                let mut board = e::FileState(int(v, "board")?);
                let result = if kind == "note_read" {
                    self.note.read_note(&mut stream, &mut board, unit)
                } else {
                    self.drill
                        .read(&mut stream, unit, board, e::IdfVersion(int(v, "version")?))
                };
                let result = body(result.map(|v| json!(v)))?;
                json!({"return":result,"stream":stream_state(&stream),"board":board.0})
            }
            "note_write" | "drill_write" | "write_layer" => {
                keys(v, &["op", "value", "stream"])?;
                let mut out = output(get(v, "stream")?)?;
                let value = int(v, "value")?;
                let result = match kind {
                    "note_write" => self
                        .note
                        .write_note(&mut out, e::IdfUnit(value))
                        .map(|v| json!(v)),
                    "drill_write" => self
                        .drill
                        .write(&mut out, e::IdfUnit(value))
                        .map(|()| Value::Null),
                    _ => h::write_layers_text(&mut out, e::IdfLayer(value)).map(|v| json!(v)),
                };
                json!({"return":body(result)?,"stream":output_state(&out)})
            }
            "drill_get" => {
                keys(v, &["op", "dia", "position"])?;
                let p = read_point(get(v, "position")?)?;
                let matched = self.drill.matches(decode_bits(get(v, "dia")?)?, p.x, p.y)?;
                let reference = hex_bytes(self.drill.get_drill_ref_des()?);
                let hole = hex_bytes(self.drill.get_drill_hole_type()?);
                json!({"matches":matched,"refdes":reference,"hole":hole,"dia":bits(self.drill.get_drill_dia()?),
                    "x":bits(self.drill.get_drill_x_pos()?),"y":bits(self.drill.get_drill_y_pos()?),"plating":self.drill.get_drill_plating()?.0})
            }
            "point" => {
                keys(v, &["op", "a", "b", "radius"])?;
                let a = read_point(get(v, "a")?)?;
                let b = read_point(get(v, "b")?)?;
                json!({"matches":a.matches(&b,decode_bits(get(v,"radius")?)?)?,"distance":bits(a.calc_distance(&b)?)})
            }
            "angle" => {
                keys(v, &["op", "a", "b"])?;
                let a = read_point(get(v, "a")?)?;
                let b = read_point(get(v, "b")?)?;
                json!({"rad":bits(e::calc_angle_rad(&a,&b)?),"deg":bits(e::calc_angle_deg(&a,&b)?)})
            }
            "segment" => {
                keys(v, &["op", "value"])?;
                self.segment = ctor(get(v, "value")?)?;
                Value::Null
            }
            "segment_eval" => {
                keys(v, &["op", "point", "radius", "calc", "swap"])?;
                if boolean(v, "calc")? {
                    self.segment.calc_center_and_radius()?;
                }
                if boolean(v, "swap")? {
                    self.segment.swap_ends()?;
                }
                let p = read_point(get(v, "point")?)?;
                let r = decode_bits(get(v, "radius")?)?;
                json!({"circle":self.segment.is_circle()?,"minx":bits(self.segment.get_min_x()?),
                    "start":self.segment.matches_start(&p,r)?,"end":self.segment.matches_end(&p,r)?})
            }
            "outline_clear" => {
                keys(v, &["op"])?;
                self.outline.clear();
                Value::Null
            }
            "outline_push" => {
                keys(v, &["op", "null"])?;
                let mut slot = if boolean(v, "null")? {
                    None
                } else {
                    Some(Box::new(self.segment))
                };
                let result = self.outline.push_slot(&mut slot)?;
                json!({"accepted":result,"retained":slot.is_some()})
            }
            "outline_eval" => {
                keys(v, &["op", "circle"])?;
                json!(if boolean(v, "circle")? {
                    self.outline.is_circle()?
                } else {
                    self.outline.is_ccw()?
                })
            }
            "outline_extract" => {
                keys(v, &["op", "segments"])?;
                let list = array(get(v, "segments")?)?;
                if list.len() > LIMIT {
                    return Err(StepError::Input("too many segments".into()));
                }
                let mut list = list
                    .iter()
                    .map(|s| ctor(s).map(Box::new))
                    .collect::<Result<Vec<_>, _>>()?;
                e::get_outline(&mut list, &mut self.outline)?;
                Value::Array(list.iter().map(|s| segment(s)).collect())
            }
            "token" => {
                keys(v, &["op", "line", "token", "quoted", "index"])?;
                let mut token = decode_bytes(get(v, "token")?)?;
                let mut quoted = boolean(v, "quoted")?;
                let mut index = int(v, "index")?;
                let result = h::get_idf_string(
                    &decode_bytes(get(v, "line")?)?,
                    &mut token,
                    &mut quoted,
                    &mut index,
                )?;
                json!({"return":result,"token":hex_bytes(&token),"quoted":quoted,"index":index})
            }
            "compare" => {
                keys(v, &["op", "token", "input"])?;
                json!(h::compare_token(
                    &decode_bytes(get(v, "token")?)?,
                    &decode_bytes(get(v, "input")?)?
                )?)
            }
            "owner" | "layer" => {
                keys(v, &["op", "token", "value"])?;
                let token = decode_bytes(get(v, "token")?)?;
                let mut value = int(v, "value")?;
                let result = if kind == "owner" {
                    let mut owner = e::KeyOwner(value);
                    let r = h::parse_owner(&token, &mut owner)?;
                    value = owner.0;
                    r
                } else {
                    let mut layer = e::IdfLayer(value);
                    let r = h::parse_idf_layer(&token, &mut layer)?;
                    value = layer.0;
                    r
                };
                json!({"return":result,"value":value})
            }
            "labels" => {
                keys(v, &["op", "owner", "layer", "placement"])?;
                json!({"owner":hex_bytes(&h::get_owner_string(e::KeyOwner(int(v,"owner")?))?),
                    "layer":hex_bytes(&h::get_layer_string(e::IdfLayer(int(v,"layer")?))?),
                    "placement":hex_bytes(&h::get_placement_string(e::IdfPlacement(int(v,"placement")?))?)})
            }
            "fetch" => {
                keys(
                    v,
                    &[
                        "op", "bytes", "pos", "state", "line", "comment", "filepos", "count",
                    ],
                )?;
                let mut stream = input(v)?;
                let mut line = decode_bytes(get(v, "line")?)?;
                let mut comment = boolean(v, "comment")?;
                let mut pos = i64::from(int(v, "filepos")?);
                let mut rows = Vec::new();
                for _ in 0..integer(v, "count", 0, 100)? {
                    let result = h::fetch_idf_line(&mut stream, &mut line, &mut comment, &mut pos)?;
                    rows.push(json!({"return":result,"line":hex_bytes(&line),"comment":comment,"filepos":pos,"stream":stream_state(&stream)}));
                }
                Value::Array(rows)
            }
            _ => return Err(StepError::Input("unknown operation".into())),
        };
        Ok(value)
    }
}
fn body(value: Result<Value, IdfError>) -> Result<Value, StepError> {
    match value {
        Err(IdfError::Source { message }) => Ok(
            json!({"exception":{"message":hex_bytes(&message),"what":hex_bytes(io::c_str(&message))}}),
        ),
        other => other.map_err(StepError::Body),
    }
}
pub(super) fn run(v: &Value) -> Result<Value, Error> {
    let v = object(v)?;
    keys(v, &["op", "steps"])?;
    if op(v)? != "program" {
        return Err("unknown operation".into());
    }
    let steps = array(get(v, "steps")?)?;
    if steps.len() > LIMIT {
        return Err("too many steps".into());
    }
    let mut state = State {
        note: IdfNote::new()?,
        drill: IdfDrillData::new()?,
        segment: IdfSegment::new()?,
        outline: IdfOutline::new(),
    };
    let mut out = Vec::new();
    for step in steps {
        let value = match state.step(step) {
            Ok(v) => v,
            Err(StepError::Input(v)) => return Err(v.into()),
            Err(StepError::Body(IdfError::Undefined { .. })) => {
                return Err("undefined IDF source operation".into())
            }
            Err(StepError::Body(e)) => body(Err(e)).map_err(|e| match e {
                StepError::Input(s) => Error::Invalid(s),
                StepError::Body(e) => e.into(),
            })?,
        };
        out.push(json!({"value":value,"state":state.snapshot()?}));
    }
    Ok(json!({"steps":out}))
}
