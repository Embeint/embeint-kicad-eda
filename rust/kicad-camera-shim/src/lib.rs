// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_camera::{
    camera::{Camera, Error, OutputSlot, VecField, VirtualCalls},
    float,
    matrix::Matrix4,
    Vec3, UNIT,
};
use serde_json::{json, Value};
mod header;
const INVALID: &str = "invalid camera input";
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
fn int(v: &Value) -> Result<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or(INVALID)
}
fn scalar(v: &Value) -> Result<f32> {
    let s = text(v)?;
    if s.len() != 8
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(INVALID);
    }
    Ok(f32::from_bits(
        u32::from_str_radix(s, 16).map_err(|_| INVALID)?,
    ))
}
fn arr<const N: usize>(v: &Value) -> Result<&[Value; N]> {
    v.as_array()
        .and_then(|a| a.as_slice().try_into().ok())
        .ok_or(INVALID)
}
fn vec(v: &Value) -> Result<Vec3> {
    let a = arr::<3>(v)?;
    Ok(Vec3::new(scalar(&a[0])?, scalar(&a[1])?, scalar(&a[2])?))
}
fn mat(v: &Value) -> Result<Matrix4> {
    let a = arr::<4>(v)?;
    let mut m = [[0.0; 4]; 4];
    for (c, col) in a.iter().enumerate() {
        for (r, x) in arr::<4>(col)?.iter().enumerate() {
            m[c][r] = scalar(x)?;
        }
    }
    Ok(m)
}
fn pair(v: &Value) -> Result<[i32; 2]> {
    let a = arr::<2>(v)?;
    Ok([int(&a[0])?, int(&a[1])?])
}
fn fp(v: &Value) -> Result<[f32; 2]> {
    let a = arr::<2>(v)?;
    Ok([scalar(&a[0])?, scalar(&a[1])?])
}
fn bits(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}
fn vbits(v: Vec3) -> Value {
    json!([bits(v.x), bits(v.y), bits(v.z)])
}
fn mbits(m: Matrix4) -> Value {
    json!(m.map(|c| c.map(bits)))
}
fn result<T>(r: core::result::Result<T, Error>) -> Result<T> {
    r.map_err(|_| INVALID)
}
struct Host {
    custom: bool,
    events: Vec<&'static str>,
}
impl VirtualCalls for Host {
    fn reset(&mut self, c: &mut Camera) -> kicad_camera::camera::Result<()> {
        if self.custom {
            self.events.push("reset");
        }
        c.reset()
    }
    fn reset_t1(&mut self, c: &mut Camera) {
        if self.custom {
            self.events.push("reset_t1");
        }
        c.reset_t1();
        if self.custom {
            c.lookat_t1.x += 1.0;
        }
    }
    fn set_t0_t1(&mut self, c: &mut Camera) {
        if self.custom {
            self.events.push("set_t0_t1");
        }
        c.set_t0_t1();
        if self.custom {
            c.rotate_t0.z += 0.125;
        }
    }
    fn interpolate(&mut self, c: &mut Camera, t: f32) -> kicad_camera::camera::Result<()> {
        if self.custom {
            self.events.push("interpolate");
        }
        c.interpolate(t)
    }
}
fn slot(v: &Value) -> Result<OutputSlot> {
    if v.is_number() {
        let n = int(v)?;
        if (0..3).contains(&n) {
            return Ok(OutputSlot::External(n as usize));
        }
        return Err(INVALID);
    }
    if v.is_array() {
        let a = arr::<2>(v)?;
        let i = usize::try_from(int(&a[1])?).map_err(|_| INVALID)?;
        return match text(&a[0])? {
            "right" => Ok(OutputSlot::RightSample(i)),
            "up" => Ok(OutputSlot::UpSample(i)),
            _ => Err(INVALID),
        };
    }
    Ok(OutputSlot::Field(match text(v)? {
        "right" => VecField::Right,
        "up" => VecField::Up,
        "dir" => VecField::Dir,
        "pos" => VecField::Pos,
        "camera_init" => VecField::CameraInit,
        "camera_pos" => VecField::CameraPos,
        "camera_t0" => VecField::CameraT0,
        "camera_t1" => VecField::CameraT1,
        "lookat" => VecField::Lookat,
        "lookat_t0" => VecField::LookatT0,
        "lookat_t1" => VecField::LookatT1,
        "board_lookat_init" => VecField::BoardLookatInit,
        "rotate_aux" => VecField::Rotate,
        "rotate_t0" => VecField::RotateT0,
        "rotate_t1" => VecField::RotateT1,
        "nc" => VecField::Nc,
        "fc" => VecField::Fc,
        "ntl" => VecField::Ntl,
        "ntr" => VecField::Ntr,
        "nbl" => VecField::Nbl,
        "nbr" => VecField::Nbr,
        "ftl" => VecField::Ftl,
        "ftr" => VecField::Ftr,
        "fbl" => VecField::Fbl,
        "fbr" => VecField::Fbr,
        _ => return Err(INVALID),
    }))
}
fn snapshot(c: &Camera, external: [Vec3; 3], host: &Host, value: Value) -> Value {
    let f = &c.frustum;
    json!({"value":value,"events":host.events,"external":external.map(vbits),
 "zoom":[bits(c.zoom),bits(c.zoom_t0),bits(c.zoom_t1),bits(c.min_zoom),bits(c.max_zoom)],"window":c.window,"mouse":c.mouse,"projection_type":c.projection_type,"mode":c.interpolation_mode,"changed":c.changed,
 "matrices":[mbits(c.rotation),mbits(c.rotation_aux),mbits(*c.view_matrix()),mbits(*c.view_matrix_inverse()),mbits(*c.projection_matrix()),mbits(*c.projection_matrix_inverse()),mbits(c.rotation_matrix())],
 "vectors":([c.right,c.up,c.dir,c.pos,c.camera_init,c.camera_pos,c.camera_t0,c.camera_t1,c.lookat,c.lookat_t0,c.lookat_t1,c.board_lookat_init,c.rotate_aux,c.rotate_t0,c.rotate_t1,f.nc,f.fc,f.ntl,f.ntr,f.nbl,f.nbr,f.ftl,f.ftr,f.fbl,f.fbr].map(vbits)),
 "frustum":([f.near,f.far,f.ratio,f.angle,f.tang,f.nw,f.nh,f.fw,f.fh].map(bits)),"focal":c.focal.map(|v|v.map(bits)),"min_dimension":bits(c.min_dimension()),
 "screen_x":c.screen_x.iter().copied().map(bits).collect::<Vec<_>>(),"screen_y":c.screen_y.iter().copied().map(bits).collect::<Vec<_>>(),"right_x":c.right_x.iter().copied().map(vbits).collect::<Vec<_>>(),"up_y":c.up_y.iter().copied().map(vbits).collect::<Vec<_>>()})
}
fn run(input: &Value) -> Result<Value> {
    match text(&input["action"])? {
        "math" => {
            fields(input, &["action", "x"])?;
            let x = scalar(&input["x"])?;
            let (s, c) = float::sincos(x);
            Ok(json!([
                float::sin(x),
                float::cos(x),
                float::tan(x),
                s,
                c,
                float::sqrt(x)
            ]
            .map(bits)))
        }
        "normalize" => {
            fields(input, &["action", "x"])?;
            Ok(json!(bits(result(kicad_camera::camera::normalise_2pi(
                scalar(&input["x"])?
            ))?)))
        }
        "camera" => {
            fields(input, &["action", "init", "custom", "external", "ops"])?;
            let init = &input["init"];
            let mut c = if init.get("distance").is_some() {
                fields(init, &["distance"])?;
                result(Camera::distance(scalar(&init["distance"])?))?
            } else {
                fields(init, &["position", "lookat", "projection"])?;
                result(Camera::new(
                    vec(&init["position"])?,
                    vec(&init["lookat"])?,
                    int(&init["projection"])?,
                ))?
            };
            let a = arr::<3>(&input["external"])?;
            let mut external = [vec(&a[0])?, vec(&a[1])?, vec(&a[2])?];
            let mut host = Host {
                custom: input["custom"].as_bool().ok_or(INVALID)?,
                events: Vec::new(),
            };
            let ops = input["ops"]
                .as_array()
                .filter(|o| o.len() <= 64)
                .ok_or(INVALID)?;
            let mut steps = vec![snapshot(&c, external, &host, Value::Null)];
            for op in ops {
                let name = text(&op["op"])?;
                let mut value = Value::Null;
                match name {
                    "seed" => {
                        fields(op, &["op", "slot", "xyz"])?;
                        let target = slot(&op["slot"])?;
                        *result(c.slot(target, &mut external))? = vec(&op["xyz"])?;
                    }
                    "reset" | "reset_t1" | "reset_xy" | "reset_xy_t1" | "update_view"
                    | "update_rotation" | "update_frustum" | "rebuild_projection"
                    | "zoom_changed" | "toggle_projection" | "zoom_reset" | "set_t0_t1"
                    | "changed" => {
                        fields(op, &["op"])?;
                        match name {
                            "reset" => result(host.reset(&mut c))?,
                            "reset_t1" => host.reset_t1(&mut c),
                            "reset_xy" => result(c.reset_xy())?,
                            "reset_xy_t1" => c.reset_xy_t1(),
                            "update_view" => c.update_view(),
                            "update_rotation" => result(c.update_rotation())?,
                            "update_frustum" => result(c.update_frustum())?,
                            "rebuild_projection" => result(c.rebuild_projection())?,
                            "zoom_changed" => result(c.zoom_changed())?,
                            "toggle_projection" => result(c.toggle_projection())?,
                            "zoom_reset" => result(c.zoom_reset())?,
                            "set_t0_t1" => host.set_t0_t1(&mut c),
                            "changed" => value = json!(c.parameters_changed()),
                            _ => return Err(INVALID),
                        }
                    }
                    "window" | "mouse" => {
                        fields(op, &["op", "xy"])?;
                        let p = pair(&op["xy"])?;
                        if name == "window" {
                            if p.iter().any(|n| *n > 512) {
                                return Err(INVALID);
                            }
                            value = json!(result(c.set_window(p))?);
                        } else {
                            c.set_mouse(p);
                        }
                    }
                    "projection" | "mode" | "view_command" => {
                        fields(op, &["op", "value"])?;
                        let n = int(&op["value"])?;
                        match name {
                            "projection" => c.projection_type = n,
                            "mode" => c.interpolation_mode = n,
                            _ => value = json!(c.view_command_with(n, &mut host)),
                        }
                    }
                    "board_lookat" | "lookat_t1" => {
                        fields(op, &["op", "xyz"])?;
                        let v = vec(&op["xyz"])?;
                        if name == "board_lookat" {
                            result(c.set_board_lookat(v))?;
                        } else {
                            c.lookat_t1 = v;
                        }
                    }
                    "rotation_matrix" | "view_matrix" => {
                        fields(op, &["op", "matrix"])?;
                        let v = mat(&op["matrix"])?;
                        if name == "rotation_matrix" {
                            c.set_rotation(v);
                        } else {
                            c.set_view(v);
                        }
                    }
                    "ray" | "ray_float" | "mouse_ray" => {
                        if name == "mouse_ray" {
                            fields(op, &["op", "origin", "direction"])?;
                        } else {
                            fields(op, &["op", "xy", "origin", "direction"])?;
                        }
                        let a = slot(&op["origin"])?;
                        let b = slot(&op["direction"])?;
                        result(c.slot(a, &mut external))?;
                        result(c.slot(b, &mut external))?;
                        match name {
                            "ray" => {
                                result(c.make_ray_into(pair(&op["xy"])?, a, b, &mut external))?
                            }
                            "ray_float" => {
                                result(c.make_ray_float_into(fp(&op["xy"])?, a, b, &mut external))?
                            }
                            _ => {
                                result(c.mouse_ray_into(a, b, &mut external))?;
                            }
                        }
                    }
                    "zoom" | "zoom_t1" | "min_zoom" | "max_zoom" | "rotate_screen" | "rotate_x"
                    | "rotate_y" | "rotate_z" | "rotate_x_t1" | "rotate_y_t1" | "rotate_z_t1"
                    | "interpolate" => {
                        fields(op, &["op", "x"])?;
                        let x = scalar(&op["x"])?;
                        match name {
                            "zoom" => value = json!(result(c.zoom(x))?),
                            "zoom_t1" => value = json!(c.zoom_t1(x)),
                            "min_zoom" => {
                                c.min_zoom = x;
                                result(c.zoom_changed())?;
                            }
                            "max_zoom" => {
                                c.max_zoom = x;
                                result(c.zoom_changed())?;
                            }
                            "rotate_screen" => result(c.rotate_screen(x))?,
                            "rotate_x" => result(c.rotate_x(x))?,
                            "rotate_y" => result(c.rotate_y(x))?,
                            "rotate_z" => result(c.rotate_z(x))?,
                            "rotate_x_t1" => c.rotate_x_t1(x),
                            "rotate_y_t1" => c.rotate_y_t1(x),
                            "rotate_z_t1" => c.rotate_z_t1(x),
                            "interpolate" => result(host.interpolate(&mut c, x))?,
                            _ => return Err(INVALID),
                        }
                    }
                    _ => return Err(INVALID),
                }
                steps.push(snapshot(&c, external, &host, value));
            }
            Ok(json!({"steps":steps}))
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
    if unit != UNIT && unit != kicad_camera::HEADER_UNIT {
        return error(unit, case, "unknown_unit", "unit has no registered shim");
    }
    let output = if unit == kicad_camera::HEADER_UNIT {
        header::run(&req["input"])
    } else {
        run(&req["input"])
    };
    match output {
        Ok(v) => json!({"unit":unit,"case":case,"result":v}),
        Err(_) => error(unit, case, "invalid_input", INVALID),
    }
}
