// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad shape_segment.h, copyright (C) 2013 CERN / The KiCad Developers.
//! All inline SHAPE_SEGMENT bodies at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
use crate::box2::Box2I;
use crate::eda_angle::EdaAngle;
use crate::seg::Seg;
use crate::shape::{
    collide_shape_base, collide_shape_mtv_base, unported, Shape, ShapeError, ShapeResult, ShapeType,
};
use crate::shape_header_alloc::ShapeAllocator;
use crate::vector::{Vector2, Vector2D, Vector2I};
use core::any::Any;

pub const SOURCE_UNIT: &str = "libs.kimath.src.geometry.shape_segment.application.ui.p001";

#[derive(Clone, Copy, Debug)]
pub struct ShapeSegment {
    seg: Seg,
    width: i32,
    allocator: ShapeAllocator<Self>,
}

impl ShapeSegment {
    pub fn new(allocator: ShapeAllocator<Self>) -> Self {
        Self::from_seg(&Seg::default(), 0, allocator)
    }
    /// Point constructor defaults width to 0 at the call site; creates SEG with index -1.
    pub const fn from_points(
        a: Vector2I,
        b: Vector2I,
        width: i32,
        allocator: ShapeAllocator<Self>,
    ) -> Self {
        Self {
            seg: Seg::new(a, b),
            width,
            allocator,
        }
    }
    /// SEG copy constructor copies its index too.
    pub const fn from_seg(seg: &Seg, width: i32, allocator: ShapeAllocator<Self>) -> Self {
        Self {
            seg: *seg,
            width,
            allocator,
        }
    }
    pub fn set_seg(&mut self, seg: &Seg) {
        self.seg = *seg;
    }
    pub const fn get_seg(&self) -> &Seg {
        &self.seg
    }
    pub fn get_total_length(&self) -> ShapeResult<i32> {
        self.seg
            .length()?
            .checked_add(self.width)
            .ok_or(ShapeError::Undefined)
    }
    pub fn get_center(&self) -> ShapeResult<Vector2I> {
        Ok(self.seg.center()?)
    }
    pub fn get_angle(&self) -> ShapeResult<EdaAngle> {
        let v = self.seg.b.try_sub(self.seg.a)?;
        Ok(EdaAngle::from_vector(Vector2D::new(
            f64::from(v.x),
            f64::from(v.y),
        ))?)
    }

    fn half_width(&self) -> ShapeResult<i32> {
        Ok(self.width.checked_add(1).ok_or(ShapeError::Undefined)? / 2)
    }

    /// Shared *continuation* of the two inline collision bodies. Location is assigned before
    /// Actual; when Actual is null the sqrt/cast/subtraction must not be evaluated.
    fn finish_collision(
        &self,
        dist_sq: i64,
        half: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
        nearest: impl FnOnce() -> ShapeResult<Vector2I>,
    ) -> ShapeResult<bool> {
        if let Some(location) = location {
            *location = nearest()?;
        }
        if let Some(actual) = actual {
            let root = (dist_sq as f64).sqrt().trunc();
            if !(-2_147_483_648.0..2_147_483_648.0).contains(&root) {
                return Err(ShapeError::Undefined);
            }
            let difference = (root as i32)
                .checked_sub(half)
                .ok_or(ShapeError::Undefined)?;
            *actual = 0.max(difference);
        }
        Ok(true)
    }
}

impl Shape for ShapeSegment {
    fn shape_type(&self) -> ShapeType {
        ShapeType::Segment
    }
    fn clone_shape(&self) -> ShapeResult<Option<Box<dyn Shape>>> {
        Ok(Some((self.allocator)(&mut || {
            Ok(Self::from_seg(&self.seg, self.width, self.allocator))
        })?))
    }
    fn bbox(&self, clearance: i32) -> ShapeResult<Box2I> {
        let delta = self.seg.b.try_sub(self.seg.a)?;
        let mut b = Box2I::new(
            self.seg.a,
            Vector2::new(i64::from(delta.x), i64::from(delta.y)),
        )?;
        let inflate = clearance
            .checked_add(self.half_width()?)
            .ok_or(ShapeError::Undefined)?;
        b.inflate_uniform(inflate)?;
        Ok(b)
    }
    fn collide_shape_mtv(
        &self,
        shape: &dyn Shape,
        clearance: i32,
        mtv: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        collide_shape_mtv_base(self, shape, clearance, mtv)
    }
    fn collide_shape(
        &self,
        shape: &dyn Shape,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        collide_shape_base(self, shape, clearance, actual, location)
    }
    fn collide_seg(
        &self,
        seg: &Seg,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        if seg.a == seg.b {
            return self.collide_point(seg.a, clearance, actual, location);
        }
        let half = self.half_width()?;
        let min_dist = half.checked_add(clearance).ok_or(ShapeError::Undefined)?;
        let dist_sq = self.seg.squared_distance_seg(seg)?;
        if dist_sq == 0 || dist_sq < Seg::square(min_dist) {
            return self.finish_collision(dist_sq, half, actual, location, || {
                Ok(self.seg.nearest_point_seg(seg)?)
            });
        }
        Ok(false)
    }
    fn collide_point(
        &self,
        point: Vector2I,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        let half = self.half_width()?;
        let min_dist = half.checked_add(clearance).ok_or(ShapeError::Undefined)?;
        let dist_sq = self.seg.squared_distance_point(point)?;
        if dist_sq == 0 || dist_sq < Seg::square(min_dist) {
            return self.finish_collision(dist_sq, half, actual, location, || {
                Ok(self.seg.nearest_point_point(point)?)
            });
        }
        Ok(false)
    }
    fn get_start(&self) -> Vector2I {
        self.seg.a
    }
    fn get_end(&self) -> Vector2I {
        self.seg.b
    }
    fn set_width(&mut self, width: i32) {
        self.width = width;
    }
    fn get_width(&self) -> i32 {
        self.width
    }
    fn is_solid(&self) -> ShapeResult<bool> {
        Ok(true)
    }
    fn rotate(&mut self, angle: EdaAngle, center: Vector2I) -> ShapeResult<()> {
        crate::trigo_header::rotate_point_about(&mut self.seg.a, center, angle)?;
        crate::trigo_header::rotate_point_about(&mut self.seg.b, center, angle)?;
        Ok(())
    }
    fn move_by(&mut self, vector: Vector2I) -> ShapeResult<()> {
        self.seg.a.add_assign(vector)?;
        self.seg.b.add_assign(vector)?;
        Ok(())
    }
    fn format(&self, _cplus_plus: bool) -> ShapeResult<String> {
        // UNPORTED(libs.kimath.src.geometry.shape_segment.application.ui.p001): SHAPE_SEGMENT::Format
        unported("SHAPE_SEGMENT::Format", SOURCE_UNIT)
    }
    fn transform_to_polygon(
        &self,
        _buffer: &mut crate::shape_poly_set::ShapePolySet,
        _error: i32,
        _error_loc: crate::approximation::ErrorLoc,
    ) -> crate::shape::ShapeResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_segment.application.ui.p001): SHAPE_SEGMENT::TransformToPolygon
        Err(ShapeError::Unported {
            upstream: "SHAPE_SEGMENT::TransformToPolygon",
            unit: "libs.kimath.src.geometry.shape_segment.application.ui.p001",
        })
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
// The explicitly empty C++ destructor has no effects; Rust drops SEG and the scalar fields.
