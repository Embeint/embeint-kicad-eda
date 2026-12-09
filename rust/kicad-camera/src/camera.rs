// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2015-2016 Mario Luzeiro <mrluzeiro@ua.pt>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Canonical camera state and the complete camera.cpp bodies.
use crate::sse2::{add as fa, div as fd, mul as fm, sub as fs};
use crate::{float, matrix as m, matrix::Matrix4, Vec3};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Allocation,
    Limit(&'static str),
    Undefined(&'static str),
}
pub type Result<T> = core::result::Result<T, Error>;
#[derive(Clone, Debug)]
pub struct Frustum {
    pub nc: Vec3,
    pub fc: Vec3,
    pub ntl: Vec3,
    pub ntr: Vec3,
    pub nbl: Vec3,
    pub nbr: Vec3,
    pub ftl: Vec3,
    pub ftr: Vec3,
    pub fbl: Vec3,
    pub fbr: Vec3,
    pub near: f32,
    pub far: f32,
    pub ratio: f32,
    pub angle: f32,
    pub tang: f32,
    pub nw: f32,
    pub nh: f32,
    pub fw: f32,
    pub fh: f32,
}
impl Default for Frustum {
    fn default() -> Self {
        let z = Vec3::new(0.0, 0.0, 0.0);
        Self {
            nc: z,
            fc: z,
            ntl: z,
            ntr: z,
            nbl: z,
            nbr: z,
            ftl: z,
            ftr: z,
            fbl: z,
            fbr: z,
            near: 0.0,
            far: 0.0,
            ratio: 1.0,
            angle: 0.0,
            tang: 0.0,
            nw: 0.0,
            nh: 0.0,
            fw: 0.0,
            fh: 0.0,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Camera {
    pub zoom: f32,
    pub zoom_t0: f32,
    pub zoom_t1: f32,
    pub min_zoom: f32,
    pub max_zoom: f32,
    pub window: [i32; 2],
    pub mouse: [i32; 2],
    pub rotation: Matrix4,
    pub rotation_aux: Matrix4,
    pub view: Matrix4,
    pub view_inverse: Matrix4,
    pub projection: Matrix4,
    pub projection_inverse: Matrix4,
    pub projection_type: i32,
    pub frustum: Frustum,
    pub right: Vec3,
    pub up: Vec3,
    pub dir: Vec3,
    pub pos: Vec3,
    /// The original GLM member has no initialization until a perspective rebuild.
    pub focal: Option<[f32; 2]>,
    pub camera_init: Vec3,
    pub camera_pos: Vec3,
    pub camera_t0: Vec3,
    pub camera_t1: Vec3,
    pub lookat: Vec3,
    pub lookat_t0: Vec3,
    pub lookat_t1: Vec3,
    pub board_lookat_init: Vec3,
    pub rotate_aux: Vec3,
    pub rotate_t0: Vec3,
    pub rotate_t1: Vec3,
    pub interpolation_mode: i32,
    pub screen_x: Vec<f32>,
    pub screen_y: Vec<f32>,
    pub right_x: Vec<Vec3>,
    pub up_y: Vec<Vec3>,
    pub changed: bool,
}
/// Caller-provided derived-class behavior for upstream virtual calls. Constructors
/// dispatch to the base reset exactly as C++ does; ViewCommand dispatches through
/// this interface. Drag/Pan have no body in camera.cpp and remain with the host.
pub trait VirtualCalls {
    fn reset(&mut self, c: &mut Camera) -> Result<()> {
        c.reset()
    }
    fn reset_t1(&mut self, c: &mut Camera) {
        c.reset_t1();
    }
    fn set_t0_t1(&mut self, c: &mut Camera) {
        c.set_t0_t1();
    }
    fn interpolate(&mut self, c: &mut Camera, t: f32) -> Result<()> {
        c.interpolate(t)
    }
}
pub struct BaseCalls;
impl VirtualCalls for BaseCalls {}
#[derive(Clone, Copy, Debug)]
pub enum VecField {
    Right,
    Up,
    Dir,
    Pos,
    CameraInit,
    CameraPos,
    CameraT0,
    CameraT1,
    Lookat,
    LookatT0,
    LookatT1,
    BoardLookatInit,
    Rotate,
    RotateT0,
    RotateT1,
    Nc,
    Fc,
    Ntl,
    Ntr,
    Nbl,
    Nbr,
    Ftl,
    Ftr,
    Fbl,
    Fbr,
}
#[derive(Clone, Copy, Debug)]
pub enum OutputSlot {
    External(usize),
    Field(VecField),
    RightSample(usize),
    UpSample(usize),
}
pub fn normalise_2pi(mut x: f32) -> Result<f32> {
    let step = f32::from_bits(0x40c90fdb);
    let mut count = 0;
    while x > 0.0 {
        let next = fs(x, step);
        if next == x {
            return Err(Error::Limit("angle normalization does not progress"));
        }
        x = next;
        count += 1;
        if count > 1_000_000 {
            return Err(Error::Limit("angle normalization budget"));
        }
    }
    while x < 0.0 {
        let next = fa(x, step);
        if next == x {
            return Err(Error::Limit("angle normalization does not progress"));
        }
        x = next;
        count += 1;
        if count > 1_000_000 {
            return Err(Error::Limit("angle normalization budget"));
        }
    }
    Ok(x)
}
fn resize<T: Clone>(v: &mut Vec<T>, n: usize, value: T) -> Result<()> {
    if n > 1_048_576 {
        return Err(Error::Limit("pixel sample budget"));
    }
    if n > v.len() {
        v.try_reserve(n - v.len()).map_err(|_| Error::Allocation)?;
    }
    v.resize(n, value);
    Ok(())
}
impl Camera {
    pub fn distance(distance: f32) -> Result<Self> {
        Self::new(Vec3::new(0.0, 0.0, -distance), Vec3::new(0.0, 0.0, 0.0), 1)
    }
    pub fn new(initial: Vec3, lookat: Vec3, projection_type: i32) -> Result<Self> {
        let z = Vec3::new(0.0, 0.0, 0.0);
        let id = m::identity();
        let mut c = Self {
            zoom: 1.0,
            zoom_t0: 1.0,
            zoom_t1: 1.0,
            min_zoom: 0.020,
            max_zoom: 2.0,
            window: [0, 0],
            mouse: [0, 0],
            rotation: id,
            rotation_aux: id,
            view: id,
            view_inverse: id,
            projection: id,
            projection_inverse: id,
            projection_type,
            frustum: Frustum::default(),
            right: z,
            up: z,
            dir: z,
            pos: z,
            focal: None,
            camera_init: initial,
            camera_pos: initial,
            camera_t0: initial,
            camera_t1: initial,
            lookat,
            lookat_t0: lookat,
            lookat_t1: lookat,
            board_lookat_init: lookat,
            rotate_aux: z,
            rotate_t0: z,
            rotate_t1: z,
            interpolation_mode: 2,
            screen_x: Vec::new(),
            screen_y: Vec::new(),
            right_x: Vec::new(),
            up_y: Vec::new(),
            changed: true,
        };
        c.reset()?;
        Ok(c)
    }
    pub fn reset(&mut self) -> Result<()> {
        self.changed = true;
        self.projection = m::identity();
        self.projection_inverse = m::identity();
        self.rotation = m::identity();
        self.rotation_aux = m::identity();
        self.mouse = [0, 0];
        self.zoom = 1.0;
        self.zoom_t0 = 1.0;
        self.zoom_t1 = 1.0;
        self.camera_pos = self.camera_init;
        self.camera_t0 = self.camera_init;
        self.camera_t1 = self.camera_init;
        self.lookat = self.board_lookat_init;
        self.lookat_t0 = self.board_lookat_init;
        self.lookat_t1 = self.board_lookat_init;
        let z = Vec3::new(0.0, 0.0, 0.0);
        self.rotate_aux = z;
        self.rotate_t0 = z;
        self.rotate_t1 = z;
        self.update_rotation()?;
        self.update_view();
        self.view_inverse = m::inverse(&self.view);
        self.screen_x.clear();
        self.screen_y.clear();
        self.rebuild_projection()
    }
    pub fn reset_t1(&mut self) {
        self.camera_t1 = self.camera_init;
        self.zoom_t1 = 1.0;
        self.rotate_t1 = Vec3::new(0.0, 0.0, 0.0);
        self.lookat_t1 = self.board_lookat_init;
        let turn = f32::from_bits(0x40c90fdb);
        if f64::from(self.rotate_t0.x) > core::f64::consts::PI {
            self.rotate_t1.x = turn;
        }
        if f64::from(self.rotate_t0.y) > core::f64::consts::PI {
            self.rotate_t1.y = turn;
        }
        if f64::from(self.rotate_t0.z) > core::f64::consts::PI {
            self.rotate_t1.z = turn;
        }
    }
    pub fn view_command(&mut self, command: i32) -> bool {
        self.view_command_with(command, &mut BaseCalls)
    }
    pub fn view_command_with(&mut self, command: i32, host: &mut impl VirtualCalls) -> bool {
        match command {
            3 => {
                host.set_t0_t1(self);
                host.reset_t1(self);
                self.rotate_z_t1(m::radians(-90.0));
                self.rotate_x_t1(m::radians(-90.0));
            }
            2 => {
                host.reset_t1(self);
                self.rotate_z_t1(m::radians(90.0));
                self.rotate_x_t1(m::radians(-90.0));
            }
            4 => {
                host.reset_t1(self);
                self.rotate_x_t1(m::radians(-90.0));
            }
            5 => {
                host.reset_t1(self);
                self.rotate_x_t1(m::radians(-90.0));
                self.rotate_z_t1(m::radians(179.999));
            }
            0 => host.reset_t1(self),
            1 => {
                host.reset_t1(self);
                self.rotate_y_t1(m::radians(179.999));
            }
            6 => self.rotate_y_t1(m::radians(179.999)),
            _ => return false,
        }
        true
    }
    pub fn set_board_lookat(&mut self, p: Vec3) -> Result<()> {
        if self.board_lookat_init != p {
            self.board_lookat_init = p;
            self.lookat = p;
            self.changed = true;
            self.update_view();
            self.update_frustum()?;
        }
        Ok(())
    }
    pub fn zoom_changed(&mut self) -> Result<()> {
        if self.zoom < self.min_zoom {
            self.zoom = self.min_zoom;
        }
        if self.zoom > self.max_zoom {
            self.zoom = self.max_zoom;
        }
        self.camera_pos.z = fm(self.zoom, self.camera_init.z);
        self.update_view();
        self.rebuild_projection()
    }
    pub fn update_view(&mut self) {
        let a = m::multiply(&m::camera_translation(self.camera_pos), &self.rotation);
        let b = m::multiply(&a, &self.rotation_aux);
        self.view = m::multiply(&b, &m::lookat_translation(self.lookat));
    }
    pub fn update_rotation(&mut self) -> Result<()> {
        self.rotation_aux = m::rotate(&m::identity(), self.rotate_aux.x, Vec3::new(1.0, 0.0, 0.0));
        self.rotate_aux.x = normalise_2pi(self.rotate_aux.x)?;
        self.rotation_aux = m::rotate(
            &self.rotation_aux,
            self.rotate_aux.y,
            Vec3::new(0.0, 1.0, 0.0),
        );
        self.rotate_aux.y = normalise_2pi(self.rotate_aux.y)?;
        self.rotation_aux = m::rotate(
            &self.rotation_aux,
            self.rotate_aux.z,
            Vec3::new(0.0, 0.0, 1.0),
        );
        self.rotate_aux.z = normalise_2pi(self.rotate_aux.z)?;
        self.changed = true;
        self.update_view();
        self.update_frustum()
    }
    pub fn rotation_matrix(&self) -> Matrix4 {
        m::multiply(&self.rotation, &self.rotation_aux)
    }
    pub fn projection_matrix(&self) -> &Matrix4 {
        &self.projection
    }
    pub fn projection_matrix_inverse(&self) -> &Matrix4 {
        &self.projection_inverse
    }
    pub fn view_matrix(&self) -> &Matrix4 {
        &self.view
    }
    pub fn view_matrix_inverse(&self) -> &Matrix4 {
        &self.view_inverse
    }
    pub fn set_rotation(&mut self, a: Matrix4) {
        self.changed = true;
        let b = m::multiply(&a, &m::inverse(&self.rotation_aux));
        self.rotation[..3].copy_from_slice(&b[..3]);
    }
    pub fn rebuild_projection(&mut self) -> Result<()> {
        let [w, h] = self.window;
        if w == 0 || h == 0 {
            return Ok(());
        }
        let f = &mut self.frustum;
        f.ratio = fd(w as f32, h as f32);
        f.far = fm(fm(self.max_zoom, m::length(self.camera_init)), 2.0);
        f.angle = 45.0;
        if self.projection_type == 0 {
            f.tang = float::tan(fm(m::radians(f.angle), 0.5));
            f.near = -f.far;
            let k = fm(fm(m::length(self.camera_init), self.zoom), f.tang);
            self.projection = m::ortho(fm(-f.ratio, k), fm(f.ratio, k), -k, k, f.near, f.far);
            self.projection_inverse = m::inverse(&self.projection);
            f.nw = fm(fm(k, 2.0), f.ratio);
            f.nh = fm(k, 2.0);
            f.fw = f.nw;
            f.fh = f.nh;
        } else {
            f.near = 0.10;
            self.projection = m::perspective(m::radians(f.angle), f.ratio, f.near, f.far);
            self.projection_inverse = m::inverse(&self.projection);
            f.tang = float::tan(fm(m::radians(f.angle), 0.5));
            self.focal = Some([fd(fd(h as f32, w as f32), f.tang), fd(1.0, f.tang)]);
            f.nh = fm(fm(2.0, f.near), f.tang);
            f.nw = fm(f.nh, f.ratio);
            f.fh = fm(fm(2.0, f.far), f.tang);
            f.fw = fm(f.fh, f.ratio);
        }
        if w > 0 && h > 0 {
            let nx = usize::try_from(
                w.checked_add(1)
                    .ok_or(Error::Undefined("window width overflow"))?,
            )
            .map_err(|_| Error::Undefined("window width"))?;
            let ny = usize::try_from(
                h.checked_add(1)
                    .ok_or(Error::Undefined("window height overflow"))?,
            )
            .map_err(|_| Error::Undefined("window height"))?;
            resize(&mut self.screen_x, nx, 0.0)?;
            resize(&mut self.screen_y, ny, 0.0)?;
            for (i, x) in self.screen_x.iter_mut().enumerate() {
                *x = fs(fm(2.0, fd(fa(i as f32, 0.5), fs(w as f32, 0.0))), 1.0);
            }
            for (i, y) in self.screen_y.iter_mut().enumerate() {
                *y = fs(fm(2.0, fd(fa(i as f32, 0.5), fs(h as f32, 0.0))), 1.0);
            }
            self.update_frustum()?;
        }
        Ok(())
    }
    pub fn update_frustum(&mut self) -> Result<()> {
        self.view_inverse = m::inverse(&self.view);
        let id = &self.view_inverse;
        self.right = m::normalize_frustum(m::vector3(id, Vec3::new(1.0, 0.0, 0.0), 0.0));
        self.up = m::normalize_frustum(m::vector3(id, Vec3::new(0.0, 1.0, 0.0), 0.0));
        self.dir = m::normalize_frustum(m::vector3(id, Vec3::new(0.0, 0.0, 1.0), 0.0));
        self.pos = m::vector3(id, Vec3::new(0.0, 0.0, 0.0), 1.0);
        let f = &mut self.frustum;
        // Exact SSE2 operand choices in the target's inlined vector expressions.
        let rn = m::scale(
            Vec3::new(
                fm(f.nw, self.right.x),
                fm(f.nw, self.right.y),
                fm(f.nw, self.right.z),
            ),
            0.5,
        );
        let rf = m::scale(
            Vec3::new(
                fm(f.fw, self.right.x),
                fm(self.right.y, f.fw),
                fm(self.right.z, f.fw),
            ),
            0.5,
        );
        let un = m::scale(
            Vec3::new(
                fm(f.nh, self.up.x),
                fm(f.nh, self.up.y),
                fm(f.nh, self.up.z),
            ),
            0.5,
        );
        let uf = m::scale(
            Vec3::new(
                fm(f.fh, self.up.x),
                fm(self.up.y, f.fh),
                fm(self.up.z, f.fh),
            ),
            0.5,
        );
        f.nc = m::sub(
            self.pos,
            Vec3::new(
                fm(f.near, self.dir.x),
                fm(f.near, self.dir.y),
                fm(f.near, self.dir.z),
            ),
        );
        f.fc = m::sub(
            self.pos,
            Vec3::new(
                fm(f.far, self.dir.x),
                fm(self.dir.y, f.far),
                fm(self.dir.z, f.far),
            ),
        );
        let near_top = Vec3::new(fa(f.nc.x, un.x), fa(f.nc.y, un.y), fa(un.z, f.nc.z));
        f.ntl = m::sub(near_top, rn);
        f.ntr = m::add(near_top, rn);
        f.nbl = m::sub(m::sub(f.nc, un), rn);
        f.nbr = m::add(m::sub(f.nc, un), rn);
        // In the target's inlined far-top expressions the X add has half_up_fh
        // as its SSE2 destination; the Y/Z adds retain the center first.
        let far_top = Vec3::new(fa(uf.x, f.fc.x), fa(uf.y, f.fc.y), fa(f.fc.z, uf.z));
        f.ftl = m::sub(far_top, rf);
        f.ftr = m::add(far_top, rf);
        f.fbl = m::sub(m::sub(f.fc, uf), rf);
        f.fbr = m::add(m::sub(f.fc, uf), rf);
        if self.window[0] > 0 && self.window[1] > 0 {
            let nx = self.window[0] as usize + 1;
            let ny = self.window[1] as usize + 1;
            let zero = Vec3::new(0.0, 0.0, 0.0);
            resize(&mut self.right_x, nx, zero)?;
            resize(&mut self.up_y, ny, zero)?;
            for (i, v) in self.right_x.iter_mut().enumerate() {
                *v = m::scale(
                    rn,
                    *self
                        .screen_x
                        .get(i)
                        .ok_or(Error::Undefined("uninitialized horizontal samples"))?,
                );
            }
            for (i, v) in self.up_y.iter_mut().enumerate() {
                *v = m::scale(
                    un,
                    *self
                        .screen_y
                        .get(i)
                        .ok_or(Error::Undefined("uninitialized vertical samples"))?,
                );
            }
        }
        Ok(())
    }
    fn direction(&self, origin: Vec3) -> Vec3 {
        if self.projection_type == 0 {
            Vec3::new(
                fs(f32::EPSILON, self.dir.x),
                fs(f32::EPSILON, self.dir.y),
                fs(f32::EPSILON, self.dir.z),
            )
        } else {
            m::normalize_frustum(m::sub(origin, self.pos))
        }
    }
    fn ray_origin(&self, p: [i32; 2]) -> Result<Vec3> {
        if p[0] < 0 || p[1] < 0 || p[0] >= self.window[0] || p[1] >= self.window[1] {
            return Err(Error::Undefined("ray pixel"));
        }
        let u = *self
            .up_y
            .get(p[1] as usize)
            .ok_or(Error::Undefined("vertical ray sample"))?;
        let r = *self
            .right_x
            .get(p[0] as usize)
            .ok_or(Error::Undefined("horizontal ray sample"))?;
        let n = self.frustum.nc;
        let origin = Vec3::new(
            fa(fa(u.x, n.x), r.x),
            fa(fa(u.y, n.y), r.y),
            fa(fa(n.z, u.z), r.z),
        );
        Ok(origin)
    }
    fn ray_origin_float(&self, p: [f32; 2]) -> Result<Vec3> {
        if p.iter()
            .enumerate()
            .any(|(i, x)| !x.is_finite() || *x < 0.0 || *x >= self.window[i] as f32)
        {
            return Err(Error::Undefined("floating ray pixel"));
        }
        // Preserve floor(-0) through the relative-coordinate subtraction; an
        // index round-trip would turn it into +0 and produce a -0 weight.
        let floor = [libm::floorf(p[0]), libm::floorf(p[1])];
        let xy = [floor[0] as usize, floor[1] as usize];
        let dx = fs(p[0], floor[0]);
        let dy = fs(p[1], floor[1]);
        let u0 = *self
            .up_y
            .get(xy[1])
            .ok_or(Error::Undefined("vertical ray sample"))?;
        let u1 = *self
            .up_y
            .get(xy[1] + 1)
            .ok_or(Error::Undefined("next vertical ray sample"))?;
        let r0 = *self
            .right_x
            .get(xy[0])
            .ok_or(Error::Undefined("horizontal ray sample"))?;
        let r1 = *self
            .right_x
            .get(xy[0] + 1)
            .ok_or(Error::Undefined("next horizontal ray sample"))?;
        let a = m::scale(u0, fs(1.0, dy));
        let b = m::scale(u1, dy);
        // The target packs X/Y into one SSE2 add with the next up sample as
        // its destination; the separately evaluated Z add keeps the first.
        let up = Vec3::new(fa(b.x, a.x), fa(b.y, a.y), fa(a.z, b.z));
        let v = m::add(m::add(up, m::scale(r0, fs(1.0, dx))), m::scale(r1, dx));
        let origin = m::add(v, self.frustum.nc);
        Ok(origin)
    }
    pub fn make_ray(&self, p: [i32; 2]) -> Result<(Vec3, Vec3)> {
        let origin = self.ray_origin(p)?;
        Ok((origin, self.direction(origin)))
    }
    pub fn make_ray_float(&self, p: [f32; 2]) -> Result<(Vec3, Vec3)> {
        let origin = self.ray_origin_float(p)?;
        Ok((origin, self.direction(origin)))
    }
    pub fn slot<'a>(
        &'a mut self,
        slot: OutputSlot,
        external: &'a mut [Vec3; 3],
    ) -> Result<&'a mut Vec3> {
        Ok(match slot {
            OutputSlot::External(i) => external
                .get_mut(i)
                .ok_or(Error::Undefined("external ray output"))?,
            OutputSlot::RightSample(i) => self
                .right_x
                .get_mut(i)
                .ok_or(Error::Undefined("horizontal output alias"))?,
            OutputSlot::UpSample(i) => self
                .up_y
                .get_mut(i)
                .ok_or(Error::Undefined("vertical output alias"))?,
            OutputSlot::Field(f) => match f {
                VecField::Right => &mut self.right,
                VecField::Up => &mut self.up,
                VecField::Dir => &mut self.dir,
                VecField::Pos => &mut self.pos,
                VecField::CameraInit => &mut self.camera_init,
                VecField::CameraPos => &mut self.camera_pos,
                VecField::CameraT0 => &mut self.camera_t0,
                VecField::CameraT1 => &mut self.camera_t1,
                VecField::Lookat => &mut self.lookat,
                VecField::LookatT0 => &mut self.lookat_t0,
                VecField::LookatT1 => &mut self.lookat_t1,
                VecField::BoardLookatInit => &mut self.board_lookat_init,
                VecField::Rotate => &mut self.rotate_aux,
                VecField::RotateT0 => &mut self.rotate_t0,
                VecField::RotateT1 => &mut self.rotate_t1,
                VecField::Nc => &mut self.frustum.nc,
                VecField::Fc => &mut self.frustum.fc,
                VecField::Ntl => &mut self.frustum.ntl,
                VecField::Ntr => &mut self.frustum.ntr,
                VecField::Nbl => &mut self.frustum.nbl,
                VecField::Nbr => &mut self.frustum.nbr,
                VecField::Ftl => &mut self.frustum.ftl,
                VecField::Ftr => &mut self.frustum.ftr,
                VecField::Fbl => &mut self.frustum.fbl,
                VecField::Fbr => &mut self.frustum.fbr,
            },
        })
    }
    fn write_ray(
        &mut self,
        origin: Vec3,
        a: OutputSlot,
        b: OutputSlot,
        external: &mut [Vec3; 3],
    ) -> Result<()> {
        // Native output references may alias each other or camera members. The
        // origin write can change the direction's source (notably m_pos/m_dir).
        *self.slot(a, external)? = origin;
        let stored = *self.slot(a, external)?;
        let direction = self.direction(stored);
        *self.slot(b, external)? = direction;
        Ok(())
    }
    pub fn make_ray_into(
        &mut self,
        p: [i32; 2],
        a: OutputSlot,
        b: OutputSlot,
        external: &mut [Vec3; 3],
    ) -> Result<()> {
        let origin = self.ray_origin(p)?;
        self.write_ray(origin, a, b, external)
    }
    pub fn make_ray_float_into(
        &mut self,
        p: [f32; 2],
        a: OutputSlot,
        b: OutputSlot,
        external: &mut [Vec3; 3],
    ) -> Result<()> {
        let origin = self.ray_origin_float(p)?;
        self.write_ray(origin, a, b, external)
    }
    pub fn mouse_ray_into(
        &mut self,
        a: OutputSlot,
        b: OutputSlot,
        external: &mut [Vec3; 3],
    ) -> Result<bool> {
        let p = [
            self.mouse[0],
            self.window[1]
                .checked_sub(self.mouse[1])
                .ok_or(Error::Undefined("mouse coordinate overflow"))?,
        ];
        if p[0] > 0 && p[0] < self.window[0] && p[1] > 0 && p[1] < self.window[1] {
            self.make_ray_into(p, a, b, external)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    pub fn mouse_ray(&self) -> Result<Option<(Vec3, Vec3)>> {
        let p = [
            self.mouse[0],
            self.window[1]
                .checked_sub(self.mouse[1])
                .ok_or(Error::Undefined("mouse coordinate overflow"))?,
        ];
        if p[0] > 0 && p[0] < self.window[0] && p[1] > 0 && p[1] < self.window[1] {
            self.make_ray(p).map(Some)
        } else {
            Ok(None)
        }
    }
    pub fn min_dimension(&self) -> f32 {
        fm(-self.camera_init.z, self.frustum.tang)
    }
    pub fn reset_xy(&mut self) -> Result<()> {
        self.changed = true;
        self.camera_pos.x = 0.0;
        self.camera_pos.y = 0.0;
        self.update_view();
        self.update_frustum()
    }
    pub fn reset_xy_t1(&mut self) {
        self.camera_t1.x = 0.0;
        self.camera_t1.y = 0.0;
    }
    pub fn set_view(&mut self, mut a: Matrix4) {
        self.set_rotation(a);
        let look = m::vector3(&a, self.lookat, 1.0);
        self.zoom = fd(look.z, self.camera_init.z);
        if self.zoom > self.max_zoom {
            self.zoom = self.max_zoom;
            a[3][2] = fa(fs(fm(self.camera_init.z, self.max_zoom), look.z), a[3][2]);
        } else if self.zoom < self.min_zoom {
            self.zoom = self.min_zoom;
            a[3][2] = fa(fs(fm(self.camera_init.z, self.min_zoom), look.z), a[3][2]);
        }
        self.view = a;
        let t = m::multiply(&self.rotation, &self.rotation_aux);
        let b = m::multiply(&t, &m::set_view_lookat_translation(self.lookat));
        let col = m::inverse(&b)[3];
        let v = m::vector(&self.view, col);
        self.camera_pos = Vec3::new(v[0], v[1], v[2]);
    }
    pub fn set_mouse(&mut self, p: [i32; 2]) {
        self.mouse = p;
    }
    pub fn toggle_projection(&mut self) -> Result<()> {
        self.projection_type = if self.projection_type == 0 { 1 } else { 0 };
        self.rebuild_projection()
    }
    pub fn set_window(&mut self, p: [i32; 2]) -> Result<bool> {
        if self.window != p {
            self.window = p;
            self.rebuild_projection()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    pub fn zoom_reset(&mut self) -> Result<()> {
        self.zoom = 1.0;
        self.camera_pos.z = self.camera_init.z;
        self.update_view();
        self.rebuild_projection()
    }
    pub fn zoom(&mut self, mut factor: f32) -> Result<bool> {
        if (self.zoom <= self.min_zoom && factor > 1.0)
            || (self.zoom >= self.max_zoom && factor < 1.0)
            || factor == 1.0
        {
            return Ok(false);
        }
        let before = self.zoom;
        self.zoom = fd(self.zoom, factor);
        if self.zoom <= self.min_zoom && factor > 1.0 {
            factor = fd(before, self.min_zoom);
            self.zoom = self.min_zoom;
        } else if self.zoom >= self.max_zoom && factor < 1.0 {
            factor = fd(before, self.max_zoom);
            self.zoom = self.max_zoom;
        }
        self.camera_pos.z = fd(self.camera_pos.z, factor);
        self.update_view();
        self.rebuild_projection()?;
        Ok(true)
    }
    pub fn zoom_t1(&mut self, factor: f32) -> bool {
        if (self.zoom <= self.min_zoom && factor > 1.0)
            || (self.zoom >= self.max_zoom && factor < 1.0)
            || factor == 1.0
        {
            return false;
        }
        self.zoom_t1 = fd(self.zoom, factor);
        if self.zoom_t1 < self.min_zoom {
            self.zoom_t1 = self.min_zoom;
        }
        if self.zoom_t1 > self.max_zoom {
            self.zoom_t1 = self.max_zoom;
        }
        self.camera_t1.z = fm(self.zoom_t1, self.camera_init.z);
        true
    }
    pub fn rotate_screen(&mut self, angle: f32) -> Result<()> {
        self.set_rotation(m::rotate(&self.rotation_matrix(), angle, self.dir));
        self.update_rotation()
    }
    pub fn rotate_x(&mut self, angle: f32) -> Result<()> {
        self.set_rotation(m::rotate(
            &self.rotation_matrix(),
            angle,
            Vec3::new(1.0, 0.0, 0.0),
        ));
        self.update_rotation()
    }
    pub fn rotate_y(&mut self, angle: f32) -> Result<()> {
        self.set_rotation(m::rotate(
            &self.rotation_matrix(),
            angle,
            Vec3::new(0.0, 1.0, 0.0),
        ));
        self.update_rotation()
    }
    pub fn rotate_z(&mut self, angle: f32) -> Result<()> {
        self.set_rotation(m::rotate(
            &self.rotation_matrix(),
            angle,
            Vec3::new(0.0, 0.0, 1.0),
        ));
        self.update_rotation()
    }
    pub fn rotate_x_t1(&mut self, a: f32) {
        self.rotate_t1.x = fa(self.rotate_t1.x, a);
    }
    pub fn rotate_y_t1(&mut self, a: f32) {
        self.rotate_t1.y = fa(self.rotate_t1.y, a);
    }
    pub fn rotate_z_t1(&mut self, a: f32) {
        self.rotate_t1.z = fa(self.rotate_t1.z, a);
    }
    pub fn set_t0_t1(&mut self) {
        self.camera_t0 = self.camera_pos;
        self.lookat_t0 = self.lookat;
        self.rotate_t0 = self.rotate_aux;
        self.zoom_t0 = self.zoom;
        self.camera_t1 = self.camera_pos;
        self.lookat_t1 = self.lookat;
        self.rotate_t1 = self.rotate_aux;
        self.zoom_t1 = self.zoom;
    }
    pub fn interpolate(&mut self, t: f32) -> Result<()> {
        if t.is_nan() || t < 0.0 {
            return Err(Error::Undefined("interpolation assertion"));
        }
        let t0 = fs(1.0, t);
        self.camera_pos = m::add(m::scale(self.camera_t1, t), m::scale(self.camera_t0, t0));
        self.lookat = m::add(m::scale(self.lookat_t1, t), m::scale(self.lookat_t0, t0));
        self.rotate_aux = m::add(m::scale(self.rotate_t1, t), m::scale(self.rotate_t0, t0));
        self.zoom = fa(fm(self.zoom_t0, t0), fm(self.zoom_t1, t));
        self.changed = true;
        self.update_rotation()?;
        self.rebuild_projection()
    }
    pub fn parameters_changed(&mut self) -> bool {
        let old = self.changed;
        self.changed = false;
        old
    }
}
