// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_camera::{
    camera::{Camera, Frustum, Result},
    matrix, Vec3,
};

#[test]
fn getters_borrow_the_actual_members() -> Result<()> {
    let c = Camera::distance(10.0)?;
    assert!(core::ptr::eq(c.right(), &c.right));
    assert!(core::ptr::eq(c.up(), &c.up));
    assert!(core::ptr::eq(c.dir(), &c.dir));
    assert!(core::ptr::eq(c.pos(), &c.pos));
    assert!(core::ptr::eq(c.camera_init_pos(), &c.camera_init));
    assert!(core::ptr::eq(c.camera_pos(), &c.camera_pos));
    assert!(core::ptr::eq(c.lookat_pos(), &c.lookat));
    assert!(core::ptr::eq(c.lookat_pos_t1(), &c.lookat_t1));
    assert!(core::ptr::eq(c.frustum(), &c.frustum));
    assert!(core::ptr::eq(c.cur_mouse_position(), &c.mouse));
    Ok(())
}
#[test]
fn frustum_default_is_not_camera_reset_state() {
    let f = Frustum::default();
    assert_eq!(f.ratio.to_bits(), 1.0f32.to_bits());
    for x in [f.near, f.far, f.angle, f.tang, f.nw, f.nh, f.fw, f.fh] {
        assert_eq!(x.to_bits(), 0);
    }
    for p in [
        f.nc, f.fc, f.ntl, f.ntr, f.nbl, f.nbr, f.ftl, f.ftr, f.fbl, f.fbr,
    ] {
        assert_eq!([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()], [0; 3]);
    }
}
#[test]
fn query_and_header_assignments_do_not_clear_or_set_flag() -> Result<()> {
    let mut c = Camera::distance(10.0)?;
    assert!(c.parameters_changed_query());
    assert!(c.parameters_changed_query());
    assert!(c.parameters_changed());
    for n in [i32::MIN, -1, 0, 1, 2, i32::MAX] {
        let before = c.projection;
        c.set_projection(n);
        c.set_interpolate_mode(n);
        assert_eq!(c.projection_type(), n);
        assert_eq!(c.interpolation_mode, n);
        assert_eq!(c.projection, before);
        assert!(!c.parameters_changed_query());
    }
    let value = Vec3::new(-0.0, f32::from_bits(0x7f812345), f32::INFINITY);
    let before = c.lookat;
    c.set_lookat_pos_t1(value);
    assert_eq!(c.lookat_pos_t1().x.to_bits(), 0x80000000);
    assert_eq!(c.lookat_pos_t1().y.to_bits(), 0x7f812345);
    assert_eq!(c.lookat, before);
    assert!(!c.parameters_changed_query());
    Ok(())
}
#[test]
fn focal_definedness_and_borrow_survive_orthographic_changes() -> Result<()> {
    let mut c = Camera::distance(10.0)?;
    assert!(c.focal_len().is_err());
    c.set_window([3, 4])?;
    let focal = *c.focal_len()?;
    if let Some(p) = c.focal.as_ref() {
        assert!(core::ptr::eq(c.focal_len()?, p));
    } else {
        return Err(kicad_camera::camera::Error::Undefined(
            "missing fixture focal",
        ));
    }
    c.set_projection(0);
    c.set_max_zoom(3.0)?;
    assert_eq!(*c.focal_len()?, focal);
    Ok(())
}
#[test]
fn zoom_limits_call_continuation_after_assignment() -> Result<()> {
    let mut c = Camera::distance(10.0)?;
    c.set_window([3, 4])?;
    c.parameters_changed();
    c.set_max_zoom(4.0)?;
    assert_eq!(c.max_zoom(), 4.0);
    assert_eq!(c.far(), 80.0);
    c.set_projection(0);
    c.set_min_zoom(-0.0)?;
    assert_eq!(c.min_zoom().to_bits(), 0x80000000);
    assert_eq!(c.near(), -80.0);
    assert!(!c.parameters_changed_query());
    Ok(())
}
#[test]
fn update_recomputes_inverse_when_flag_is_clear() -> Result<()> {
    let mut c = Camera::distance(10.0)?;
    c.set_window([3, 4])?;
    let mut view = matrix::identity();
    view[3] = [3.0, -4.0, -10.0, 1.0];
    c.set_view(view);
    c.parameters_changed();
    let old = c.view_inverse;
    c.update()?;
    assert_ne!(c.view_inverse, old);
    assert_eq!(c.pos(), &Vec3::new(-3.0, 4.0, 10.0));
    assert!(!c.parameters_changed_query());
    Ok(())
}

#[test]
fn boxed_camera_dispatch_drops_derived_and_member_once() -> Result<()> {
    use kicad_camera::header::CameraObject;
    use std::{cell::RefCell, rc::Rc};
    struct Member(Rc<RefCell<Vec<&'static str>>>);
    impl Drop for Member {
        fn drop(&mut self) {
            self.0.borrow_mut().push("member");
        }
    }
    struct Concrete {
        member: Member,
        state: Camera,
    }
    impl Drop for Concrete {
        fn drop(&mut self) {
            self.member.0.borrow_mut().push("derived");
        }
    }
    impl CameraObject for Concrete {
        fn camera(&self) -> &Camera {
            &self.state
        }
        fn camera_mut(&mut self) -> &mut Camera {
            &mut self.state
        }
    }
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut object: Box<dyn CameraObject> = Box::new(Concrete {
        member: Member(Rc::clone(&events)),
        state: Camera::distance(10.0)?,
    });
    object.camera_mut().set_window([3, 4])?;
    assert_eq!(
        object.camera().camera_init_pos(),
        &Vec3::new(0.0, 0.0, -10.0)
    );
    assert!(events.borrow().is_empty());
    drop(object);
    assert_eq!(&*events.borrow(), &["derived", "member"]);
    Ok(())
}
