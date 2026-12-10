// SPDX-License-Identifier: GPL-3.0-or-later
//! Genuine camera.h observations on the same canonical camera state.
use super::*;
use kicad_camera::{camera::Frustum, header::CameraObject};
use std::{cell::RefCell, rc::Rc};

fn frustum(f: &Frustum) -> Value {
    json!({"vectors":([f.nc,f.fc,f.ntl,f.ntr,f.nbl,f.nbr,f.ftl,f.ftr,f.fbl,f.fbr].map(vbits)),
        "scalars":([f.near,f.far,f.ratio,f.angle,f.tang,f.nw,f.nh,f.fw,f.fh].map(bits))})
}
fn snapshot(c: &Camera, value: Value) -> Value {
    let members = core::ptr::eq(c.right(), &c.right)
        && core::ptr::eq(c.up(), &c.up)
        && core::ptr::eq(c.dir(), &c.dir)
        && core::ptr::eq(c.pos(), &c.pos)
        && core::ptr::eq(c.camera_init_pos(), &c.camera_init)
        && core::ptr::eq(c.camera_pos(), &c.camera_pos)
        && core::ptr::eq(c.lookat_pos(), &c.lookat)
        && core::ptr::eq(c.lookat_pos_t1(), &c.lookat_t1)
        && core::ptr::eq(c.frustum(), &c.frustum)
        && core::ptr::eq(c.cur_mouse_position(), &c.mouse)
        && match (c.focal_len(), c.focal.as_ref()) {
            (Ok(a), Some(b)) => core::ptr::eq(a, b),
            (Err(_), None) => true,
            _ => false,
        };
    // Rust reborrows after each mutation: a shared borrow cannot coexist with
    // the mutating camera operation. It still observes the same live member,
    // never a cloned getter snapshot or an address serialized into the protocol.
    json!({"vectors":([*c.right(),*c.up(),*c.dir(),*c.pos(),*c.camera_init_pos(),*c.camera_pos(),*c.lookat_pos(),*c.lookat_pos_t1()].map(vbits)),
        "frustum":frustum(c.frustum()),"near_far":[bits(c.near()),bits(c.far())],
        "zoom":[bits(c.zoom_value()),bits(c.min_zoom()),bits(c.max_zoom())],"projection":c.projection_type(),
        "mode":c.interpolation_mode,"changed":c.parameters_changed_query(),"query_again":c.parameters_changed_query(),
        "mouse":c.cur_mouse_position(),"members":members,"focal":c.focal_len().ok().map(|p|p.map(bits)),
        "view":mbits(*c.view_matrix()),"inverse":mbits(*c.view_matrix_inverse()),"projection_matrix":mbits(*c.projection_matrix()),
        "value":value,"retained":[vbits(*c.lookat_pos_t1()),frustum(c.frustum()),json!(c.cur_mouse_position())]})
}
type Events = Rc<RefCell<Vec<Value>>>;
struct Member {
    events: Events,
    id: i32,
}
impl Drop for Member {
    fn drop(&mut self) {
        self.events.borrow_mut().push(json!(["member", self.id]));
    }
}
struct Derived {
    // Concrete members precede the base state, matching C++ teardown order.
    member: Member,
    camera: Camera,
}
impl Drop for Derived {
    fn drop(&mut self) {
        self.member
            .events
            .borrow_mut()
            .push(json!(["derived", self.member.id]));
    }
}
impl CameraObject for Derived {
    fn camera(&self) -> &Camera {
        &self.camera
    }
    fn camera_mut(&mut self) -> &mut Camera {
        &mut self.camera
    }
}
fn construct(init: &Value) -> Result<Camera> {
    if init.get("distance").is_some() {
        fields(init, &["distance"])?;
        result(Camera::distance(scalar(&init["distance"])?))
    } else {
        fields(init, &["position", "lookat", "projection"])?;
        result(Camera::new(
            vec(&init["position"])?,
            vec(&init["lookat"])?,
            int(&init["projection"])?,
        ))
    }
}
pub(super) fn run(input: &Value) -> Result<Value> {
    match text(&input["action"])? {
        "frustum" => {
            fields(input, &["action"])?;
            Ok(frustum(&Frustum::default()))
        }
        "lifetime" => {
            fields(input, &["action", "count", "order"])?;
            let count = int(&input["count"])?;
            let order = input["order"]
                .as_array()
                .filter(|v| v.len() <= 64)
                .ok_or(INVALID)?;
            if !(0..=32).contains(&count) {
                return Err(INVALID);
            }
            let events = Rc::new(RefCell::new(Vec::new()));
            let mut objects: Vec<Option<Box<dyn CameraObject>>> = Vec::new();
            for id in 0..count {
                let c = result(Camera::distance(10.0))?;
                let mut object: Box<dyn CameraObject> = Box::new(Derived {
                    member: Member {
                        events: Rc::clone(&events),
                        id,
                    },
                    camera: c,
                });
                result(object.camera_mut().set_window([3, 4]))?;
                objects.push(Some(object));
            }
            for x in order {
                let i = usize::try_from(int(x)?).map_err(|_| INVALID)?;
                drop(objects.get_mut(i).ok_or(INVALID)?.take());
            }
            for object in &mut objects {
                drop(object.take());
            }
            let output = json!(*events.borrow());
            Ok(output)
        }
        "camera" => {
            fields(input, &["action", "init", "ops"])?;
            let mut c = construct(&input["init"])?;
            let ops = input["ops"]
                .as_array()
                .filter(|v| v.len() <= 64)
                .ok_or(INVALID)?;
            let mut steps = vec![snapshot(&c, Value::Null)];
            for op in ops {
                let name = text(&op["op"])?;
                let mut value = Value::Null;
                match name {
                    "update" | "clear_changed" | "query" | "focal" => {
                        fields(op, &["op"])?;
                        match name {
                            "update" => result(c.update())?,
                            "clear_changed" => value = json!(c.parameters_changed()),
                            "query" => value = json!(c.parameters_changed_query()),
                            _ => value = json!(result(c.focal_len())?.map(bits)),
                        }
                    }
                    "projection" | "mode" => {
                        fields(op, &["op", "value"])?;
                        let x = int(&op["value"])?;
                        if name == "projection" {
                            c.set_projection(x);
                        } else {
                            c.set_interpolate_mode(x);
                        }
                    }
                    "min_zoom" | "max_zoom" => {
                        fields(op, &["op", "x"])?;
                        let x = scalar(&op["x"])?;
                        if name == "min_zoom" {
                            result(c.set_min_zoom(x))?;
                        } else {
                            result(c.set_max_zoom(x))?;
                        }
                    }
                    "window" | "mouse" => {
                        fields(op, &["op", "xy"])?;
                        let p = pair(&op["xy"])?;
                        if name == "mouse" {
                            c.set_mouse(p);
                        } else {
                            if p.iter().any(|n| *n > 512) {
                                return Err(INVALID);
                            }
                            value = json!(result(c.set_window(p))?);
                        }
                    }
                    "seed" | "lookat_t1" => {
                        if name == "seed" {
                            fields(op, &["op", "field", "xyz"])?;
                        } else {
                            fields(op, &["op", "xyz"])?;
                        }
                        let v = vec(&op["xyz"])?;
                        if name == "lookat_t1" {
                            c.set_lookat_pos_t1(v);
                        } else {
                            match text(&op["field"])? {
                                "right" => c.right = v,
                                "up" => c.up = v,
                                "dir" => c.dir = v,
                                "pos" => c.pos = v,
                                "camera_init" => c.camera_init = v,
                                "camera_pos" => c.camera_pos = v,
                                "lookat" => c.lookat = v,
                                "lookat_t1" => c.lookat_t1 = v,
                                _ => return Err(INVALID),
                            }
                        }
                    }
                    "view" => {
                        fields(op, &["op", "matrix"])?;
                        c.set_view(mat(&op["matrix"])?);
                    }
                    _ => return Err(INVALID),
                }
                steps.push(snapshot(&c, value));
            }
            Ok(json!({"steps":steps}))
        }
        _ => Err(INVALID),
    }
}
