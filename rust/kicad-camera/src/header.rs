// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2015-2016 Mario Luzeiro <mrluzeiro@ua.pt>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Inline camera.h API on the canonical camera.cpp state. Borrowed getters
//! expose the member itself; safe Rust requires ending a borrow before mutation.
use crate::camera::{Camera, Error, Frustum, Result};
use crate::Vec3;

/// Owning interface for caller-defined concrete cameras. Dropping a
/// `Box<dyn CameraObject>` runs the concrete destructor and all owned members.
/// The upstream base destructor has an empty body. Interactive Drag/Pan behavior
/// belongs to the concrete host, separately from the camera value API.
pub trait CameraObject {
    fn camera(&self) -> &Camera;
    fn camera_mut(&mut self) -> &mut Camera;
}

impl Camera {
    pub fn right(&self) -> &Vec3 {
        &self.right
    }
    pub fn up(&self) -> &Vec3 {
        &self.up
    }
    pub fn dir(&self) -> &Vec3 {
        &self.dir
    }
    pub fn pos(&self) -> &Vec3 {
        &self.pos
    }
    /// The C++ member is uninitialized until a perspective projection rebuild.
    pub fn focal_len(&self) -> Result<&[f32; 2]> {
        self.focal
            .as_ref()
            .ok_or(Error::Undefined("uninitialized focal length"))
    }
    pub fn near(&self) -> f32 {
        self.frustum.near
    }
    pub fn far(&self) -> f32 {
        self.frustum.far
    }
    pub fn frustum(&self) -> &Frustum {
        &self.frustum
    }
    pub fn lookat_pos(&self) -> &Vec3 {
        &self.lookat
    }
    pub fn lookat_pos_t1(&self) -> &Vec3 {
        &self.lookat_t1
    }
    pub fn camera_pos(&self) -> &Vec3 {
        &self.camera_pos
    }
    pub fn camera_init_pos(&self) -> &Vec3 {
        &self.camera_init
    }
    pub fn cur_mouse_position(&self) -> &[i32; 2] {
        &self.mouse
    }
    pub fn projection_type(&self) -> i32 {
        self.projection_type
    }
    /// Assignment alone deliberately leaves projection matrices stale.
    pub fn set_projection(&mut self, value: i32) {
        self.projection_type = value;
    }
    pub fn zoom_value(&self) -> f32 {
        self.zoom
    }
    pub fn min_zoom(&self) -> f32 {
        self.min_zoom
    }
    pub fn max_zoom(&self) -> f32 {
        self.max_zoom
    }
    /// Both limit setters assign before calling the genuine zoom continuation.
    pub fn set_min_zoom(&mut self, value: f32) -> Result<()> {
        self.min_zoom = value;
        self.zoom_changed()
    }
    pub fn set_max_zoom(&mut self, value: f32) -> Result<()> {
        self.max_zoom = value;
        self.zoom_changed()
    }
    pub fn set_lookat_pos_t1(&mut self, value: Vec3) {
        self.lookat_t1 = value;
    }
    pub fn set_interpolate_mode(&mut self, value: i32) {
        self.interpolation_mode = value;
    }
    pub fn parameters_changed_query(&self) -> bool {
        self.changed
    }
    /// Update recomputes the frustum even when the change flag is false.
    pub fn update(&mut self) -> Result<()> {
        self.update_frustum()
    }
}
