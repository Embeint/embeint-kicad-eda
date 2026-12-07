// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad shape_rect.h, copyright (C) 2013 CERN / The KiCad Developers.
//! All inline SHAPE_RECT bodies at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//! Host allocation is explicit (see `shape_header_alloc`); source members remain deferred.
use core::any::Any;

use crate::box2::Box2I;
use crate::eda_angle::EdaAngle;
use crate::seg::Seg;
use crate::shape::{
    collide_shape_base, collide_shape_mtv_base, unported, Shape, ShapeError, ShapeResult, ShapeType,
};
use crate::shape_header_alloc::ShapeAllocator;
use crate::shape_line_chain::ShapeLineChain;
use crate::vector::{Vector2, Vector2I};

pub const UNIT: &str = "libs.kimath.include.geometry.application.ui.p006";
pub const SOURCE_UNIT: &str = "libs.kimath.src.geometry.shape_rect.application.ui.p001";

#[derive(Clone, Copy, Debug)]
pub struct ShapeRect {
    position: Vector2I,
    width: i32,
    height: i32,
    radius: i32,
    allocator: ShapeAllocator<Self>,
}

impl ShapeRect {
    /// `SHAPE_RECT()`: VECTOR2I default-initializes to zero.
    pub const fn new(allocator: ShapeAllocator<Self>) -> Self {
        Self::from_coords(0, 0, 0, 0, allocator)
    }

    /// `SHAPE_RECT(BOX2I)`: implicit int conversions of the extended box size wrap.
    pub fn from_box(b: &Box2I, allocator: ShapeAllocator<Self>) -> Self {
        Self::with_size(b.position(), b.width() as i32, b.height() as i32, allocator)
    }

    pub const fn from_coords(
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        allocator: ShapeAllocator<Self>,
    ) -> Self {
        Self::with_size(Vector2::new(x, y), width, height, allocator)
    }

    pub const fn with_size(
        position: Vector2I,
        width: i32,
        height: i32,
        allocator: ShapeAllocator<Self>,
    ) -> Self {
        Self {
            position,
            width,
            height,
            radius: 0,
            allocator,
        }
    }

    pub fn by_corners(
        p0: Vector2I,
        p1: Vector2I,
        allocator: ShapeAllocator<Self>,
    ) -> ShapeResult<Self> {
        let size = p1.try_sub(p0)?;
        Ok(Self::with_size(p0, size.x, size.y, allocator))
    }

    pub const fn copy_of(other: &Self) -> Self {
        *other
    }

    pub fn get_inflated(&self, offset: i32) -> ShapeResult<Self> {
        let p = self.position.try_sub(Vector2::new(offset, offset))?;
        // Preserve the int multiplication before each addition, even if a wider sum fits.
        let twice = offset.checked_mul(2).ok_or(ShapeError::Undefined)?;
        let width = self.width.checked_add(twice).ok_or(ShapeError::Undefined)?;
        let height = self
            .height
            .checked_add(twice)
            .ok_or(ShapeError::Undefined)?;
        let mut r = Self::with_size(p, width, height, self.allocator);
        r.set_radius(
            self.radius
                .checked_add(offset)
                .ok_or(ShapeError::Undefined)?,
        );
        Ok(r)
    }

    pub fn diagonal(&self) -> ShapeResult<i32> {
        Ok(Vector2I::new(self.width, self.height).euclidean_norm()?)
    }
    pub const fn major_dimension(&self) -> i32 {
        if self.width < self.height {
            self.height
        } else {
            self.width
        }
    }
    pub const fn minor_dimension(&self) -> i32 {
        if self.width < self.height {
            self.width
        } else {
            self.height
        }
    }
    pub const fn get_position(&self) -> &Vector2I {
        &self.position
    }
    pub const fn get_size(&self) -> Vector2I {
        Vector2::new(self.width, self.height)
    }
    pub const fn get_height(&self) -> i32 {
        self.height
    }
    pub const fn get_radius(&self) -> i32 {
        self.radius
    }
    pub fn set_radius(&mut self, radius: i32) {
        self.radius = radius;
    }

    /// Separate source-owner seam used by SHAPE_ARC::NearestPoints.
    pub fn outline(&self) -> ShapeResult<ShapeLineChain> {
        // UNPORTED(libs.kimath.src.geometry.shape_rect.application.ui.p001): SHAPE_RECT::Outline
        unported("SHAPE_RECT::Outline", SOURCE_UNIT)
    }
}

impl crate::shape_arc_source::RectOutline for ShapeRect {
    fn outline(&self) -> ShapeResult<ShapeLineChain> {
        self.outline()
    }
}

impl Shape for ShapeRect {
    fn shape_type(&self) -> ShapeType {
        ShapeType::Rect
    }
    fn clone_shape(&self) -> ShapeResult<Option<Box<dyn Shape>>> {
        Ok(Some((self.allocator)(&mut || Ok(Self::copy_of(self)))?))
    }
    fn bbox(&self, clearance: i32) -> ShapeResult<Box2I> {
        let p = self.position.try_sub(Vector2::new(clearance, clearance))?;
        let twice = clearance.checked_mul(2).ok_or(ShapeError::Undefined)?;
        let w = self.width.checked_add(twice).ok_or(ShapeError::Undefined)?;
        let h = self
            .height
            .checked_add(twice)
            .ok_or(ShapeError::Undefined)?;
        Ok(Box2I::new(p, Vector2::new(i64::from(w), i64::from(h)))?)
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
        _seg: &Seg,
        _clearance: i32,
        _actual: Option<&mut i32>,
        _location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        // UNPORTED(libs.kimath.src.geometry.shape_rect.application.ui.p001): SHAPE_RECT::Collide
        unported(
            "SHAPE_RECT::Collide(const SEG&, int, int*, VECTOR2I*)",
            SOURCE_UNIT,
        )
    }
    fn get_width(&self) -> i32 {
        self.width
    }
    fn move_by(&mut self, vector: Vector2I) -> ShapeResult<()> {
        self.position.add_assign(vector)?;
        Ok(())
    }
    fn rotate(&mut self, angle: EdaAngle, center: Vector2I) -> ShapeResult<()> {
        let mut c1 = self.position;
        let mut c2 = self
            .position
            .try_add(Vector2::new(self.width, self.height))?;
        crate::trigo_header::rotate_point_about(&mut c1, center, angle)?;
        crate::trigo_header::rotate_point_about(&mut c2, center, angle)?;
        self.position = Vector2::new(c1.x.min(c2.x), c1.y.min(c2.y));
        self.width =
            c2.x.checked_sub(c1.x)
                .and_then(i32::checked_abs)
                .ok_or(ShapeError::Undefined)?;
        self.height =
            c2.y.checked_sub(c1.y)
                .and_then(i32::checked_abs)
                .ok_or(ShapeError::Undefined)?;
        Ok(())
    }
    fn is_solid(&self) -> ShapeResult<bool> {
        Ok(true)
    }
    fn format(&self, _cplus_plus: bool) -> ShapeResult<String> {
        // UNPORTED(libs.kimath.src.geometry.shape_rect.application.ui.p001): SHAPE_RECT::Format
        unported("SHAPE_RECT::Format", SOURCE_UNIT)
    }
    fn transform_to_polygon(
        &self,
        _buffer: &mut crate::shape_poly_set::ShapePolySet,
        _error: i32,
        _error_loc: crate::approximation::ErrorLoc,
    ) -> crate::shape::ShapeResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_rect.application.ui.p001): SHAPE_RECT::TransformToPolygon
        Err(ShapeError::Unported {
            upstream: "SHAPE_RECT::TransformToPolygon",
            unit: "libs.kimath.src.geometry.shape_rect.application.ui.p001",
        })
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
