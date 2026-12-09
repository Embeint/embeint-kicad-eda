// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_camera::{
    camera::{Camera, OutputSlot, VecField, VirtualCalls},
    matrix, Vec3,
};
fn camera() -> Camera {
    match Camera::distance(10.0) {
        Ok(c) => c,
        Err(e) => panic!("fixture construction: {e:?}"),
    }
}
#[test]
fn focal_definedness_and_retention() {
    let mut c = camera();
    assert!(c.focal.is_none());
    assert!(c.set_window([5, 7]).is_ok());
    let focal = c.focal;
    assert!(focal.is_some());
    assert!(c.toggle_projection().is_ok());
    assert_eq!(c.focal, focal);
    assert!(c.reset().is_ok());
    assert_eq!(c.focal, focal);
}
#[test]
fn setters_preserve_stale_state_and_change_flag() {
    let mut c = camera();
    assert!(c.parameters_changed());
    assert!(!c.parameters_changed());
    assert!(c.set_window([5, 7]).is_ok());
    assert!(!c.changed);
    let inverse = c.view_inverse;
    let mut v = matrix::identity();
    v[3][2] = -1000.0;
    c.set_view(v);
    assert!(c.changed);
    assert_eq!(c.zoom, 2.0);
    assert_eq!(c.view[3][2], -20.0);
    assert_eq!(c.view_inverse, inverse);
}
#[test]
fn ray_origin_alias_changes_perspective_direction() {
    let mut c = camera();
    assert!(c.set_window([5, 7]).is_ok());
    let mut out = [Vec3::new(9.0, 8.0, 7.0); 3];
    assert!(c
        .make_ray_into(
            [2, 3],
            OutputSlot::Field(VecField::Pos),
            OutputSlot::External(0),
            &mut out
        )
        .is_ok());
    // The origin writes m_pos before normalize(origin-m_pos), so all components
    // are genuine 0*infinity real-indefinite NaNs rather than the ordinary ray.
    assert_eq!(
        [out[0].x.to_bits(), out[0].y.to_bits(), out[0].z.to_bits()],
        [0xffc00000; 3]
    );
}
struct Host {
    events: Vec<&'static str>,
}
impl VirtualCalls for Host {
    fn reset_t1(&mut self, c: &mut Camera) {
        self.events.push("reset");
        c.reset_t1();
        c.lookat_t1.x = 123.0;
    }
    fn set_t0_t1(&mut self, c: &mut Camera) {
        self.events.push("copy");
        c.set_t0_t1();
    }
}
#[test]
fn right_view_dispatches_copy_before_reset() {
    let mut c = camera();
    let mut h = Host { events: Vec::new() };
    assert!(c.view_command_with(3, &mut h));
    assert_eq!(h.events, ["copy", "reset"]);
    assert_eq!(c.lookat_t1.x, 123.0);
    h.events.clear();
    assert!(c.view_command_with(2, &mut h));
    assert_eq!(h.events, ["reset"]);
    h.events.clear();
    assert!(!c.view_command_with(99, &mut h));
    assert!(h.events.is_empty());
}
#[test]
fn tiny_angle_preserves_repeated_rounding() {
    assert_eq!(
        kicad_camera::camera::normalise_2pi(f32::from_bits(1)).map(f32::to_bits),
        Ok(0)
    );
    assert_eq!(
        kicad_camera::camera::normalise_2pi(f32::from_bits(0x80000001)).map(f32::to_bits),
        Ok(0x40c90fdb)
    );
    assert!(kicad_camera::camera::normalise_2pi(f32::INFINITY).is_err());
}
#[test]
fn interpolation_is_unclamped_and_ignores_mode() {
    let mut c = camera();
    c.lookat_t1 = Vec3::new(1.0, 2.0, 3.0);
    c.interpolation_mode = 0;
    assert!(c.interpolate(2.0).is_ok());
    let expected = c.lookat;
    for mode in [1, 2, -1] {
        let mut c = camera();
        c.interpolation_mode = mode;
        c.lookat_t1 = Vec3::new(1.0, 2.0, 3.0);
        assert!(c.interpolate(2.0).is_ok());
        assert_eq!(c.lookat, expected);
    }
    assert_eq!(expected, Vec3::new(2.0, 4.0, 6.0));
}
#[test]
fn sse2_nan_operands_are_ordered() {
    use kicad_camera::sse2::*;
    let a = f32::from_bits(0x7f812345);
    let b = f32::from_bits(0xffc54321);
    for op in [add, sub, mul, div] {
        assert_eq!(op(a, b).to_bits(), 0x7fc12345);
        assert_eq!(op(b, a).to_bits(), 0xffc54321);
    }
    assert_eq!(mul(0.0, f32::INFINITY).to_bits(), 0xffc00000);
    assert_eq!(div(0.0, 0.0).to_bits(), 0xffc00000);
}

#[test]
fn ray_fraction_keeps_the_sign_of_the_floating_floor() {
    let mut c = camera();
    c.window = [1, 1];
    c.projection_type = 0;
    let negative = Vec3::new(-0.0, -0.0, -0.0);
    c.frustum.nc = negative;
    c.up_y = vec![negative; 2];
    c.right_x = vec![negative, Vec3::new(-1.0, -1.0, -1.0)];
    let (origin, _) = match c.make_ray_float([-0.0, -0.0]) {
        Ok(r) => r,
        Err(e) => panic!("ray: {e:?}"),
    };
    assert_eq!(
        [origin.x.to_bits(), origin.y.to_bits(), origin.z.to_bits()],
        [0x80000000; 3]
    );
}

#[test]
fn floating_ray_xy_and_z_keep_distinct_nan_operand_order() {
    let mut c = camera();
    c.window = [1, 1];
    c.projection_type = 0;
    c.frustum.nc = Vec3::new(0.0, 0.0, 0.0);
    let n = f32::from_bits(0x7fc12345);
    c.up_y = vec![
        Vec3::new(n, n, n),
        Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
    ];
    c.right_x = vec![Vec3::new(0.0, 0.0, 0.0); 2];
    let (origin, _) = match c.make_ray_float([-0.0, -0.0]) {
        Ok(v) => v,
        Err(e) => panic!("ray: {e:?}"),
    };
    assert_eq!(
        [origin.x.to_bits(), origin.y.to_bits(), origin.z.to_bits()],
        [0xffc00000, 0xffc00000, 0x7fc12345]
    );
}

#[test]
fn compiled_adapter_preserves_up_basis_and_frustum_nan_bits() {
    let mut c = camera();
    assert!(c.set_window([5, 7]).is_ok());
    assert_eq!(c.zoom(-0.0), Ok(true));
    let bits = |v: Vec3| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()];
    // Recorded by the complete hosted GCC13.3 adapter, case camera-00733.
    assert_eq!(bits(c.up), [0x7fc00000, 0x7fc00000, 0xffc00000]);
    assert_eq!(c.frustum.ntl.y.to_bits(), 0x7fc00000);
    assert_eq!(c.frustum.ntr.y.to_bits(), 0x7fc00000);
    assert_eq!(c.frustum.ftl.z.to_bits(), 0xffc00000);
    assert_eq!(c.frustum.ftr.z.to_bits(), 0xffc00000);
}
