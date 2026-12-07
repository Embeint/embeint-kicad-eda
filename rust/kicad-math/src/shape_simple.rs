// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad shape_simple.h, copyright The KiCad Developers.
//! All inline SHAPE_SIMPLE bodies at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//! Owns a complete ShapeLineChain (including arcs, width, closed flag and bbox cache).
//! Clear opens that inner chain; IsClosed still returns true. Copies do not close it again.
use crate::box2::Box2I;
use crate::eda_angle::EdaAngle;
use crate::seg::Seg;
use crate::shape::{unported, Shape, ShapeError, ShapeLineChainBase, ShapeResult, ShapeType};
use crate::shape_header_alloc::ShapeAllocator;
use crate::shape_line_chain::ShapeLineChain;
use crate::shape_line_chain_source_p001::{collide_point_base, ProductionHost, SlcHost};
use crate::vector::{Vector2D, Vector2I};
use core::any::Any;

#[derive(Debug)]
pub struct ShapeSimple {
    points: ShapeLineChain,
    allocator: ShapeAllocator<Self>,
}

impl ShapeSimple {
    pub fn new(allocator: ShapeAllocator<Self>) -> ShapeResult<Self> {
        let mut points = ShapeLineChain::new();
        points.set_closed(true)?;
        Ok(Self { points, allocator })
    }
    pub fn from_chain(
        chain: &ShapeLineChain,
        allocator: ShapeAllocator<Self>,
    ) -> ShapeResult<Self> {
        Self::from_chain_with(chain, allocator, &mut ProductionHost)
    }
    pub fn from_chain_with(
        chain: &ShapeLineChain,
        allocator: ShapeAllocator<Self>,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<Self> {
        let mut points = ShapeLineChain::copy_of(chain)?;
        points.set_closed_with(true, host)?;
        Ok(Self { points, allocator })
    }
    pub fn copy_of(other: &Self) -> ShapeResult<Self> {
        Ok(Self {
            points: ShapeLineChain::copy_of(&other.points)?,
            allocator: other.allocator,
        })
    }
    pub fn clear(&mut self) {
        self.points.clear();
    }
    pub fn point_count(&self) -> i32 {
        self.points.point_count()
    }
    pub fn cpoint(&self, index: i32) -> ShapeResult<&Vector2I> {
        let count = self.point_count();
        let adjusted = if index < 0 {
            index.wrapping_add(count)
        } else if index >= count {
            index.wrapping_sub(count)
        } else {
            index
        };
        self.points
            .cpoints()
            .get(usize::try_from(adjusted).map_err(|_| ShapeError::Undefined)?)
            .ok_or(ShapeError::Undefined)
    }
    pub fn cdpoint(&self, index: i32) -> ShapeResult<Vector2D> {
        let p = self.cpoint(index)?;
        Ok(Vector2D::new(f64::from(p.x), f64::from(p.y)))
    }
    pub const fn vertices(&self) -> &ShapeLineChain {
        &self.points
    }
    pub fn append_xy(&mut self, x: i32, y: i32) -> ShapeResult<()> {
        self.append(Vector2I::new(x, y))
    }
    pub fn append(&mut self, p: Vector2I) -> ShapeResult<()> {
        self.points.append(p, false)
    }
    pub fn get_segment_with(&self, index: i32, host: &mut dyn SlcHost) -> ShapeResult<Seg> {
        self.points.segment_with(index, host)
    }
    pub fn collide_seg_with(
        &self,
        seg: &Seg,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
        host: &mut dyn SlcHost,
    ) -> ShapeResult<bool> {
        self.points
            .collide_seg_with(seg, clearance, actual, location, host)
    }
}

impl Shape for ShapeSimple {
    fn shape_type(&self) -> ShapeType {
        ShapeType::Simple
    }
    fn clone_shape(&self) -> ShapeResult<Option<Box<dyn Shape>>> {
        Ok(Some((self.allocator)(&mut || Self::copy_of(self))?))
    }
    fn bbox(&self, clearance: i32) -> ShapeResult<Box2I> {
        self.points.bbox(clearance)
    }
    fn collide_seg(
        &self,
        seg: &Seg,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        self.points.collide_seg(seg, clearance, actual, location)
    }
    // Inherited C++ SHAPE_LINE_CHAIN_BASE override, not SHAPE's point->SEG forwarder.
    fn collide_point(
        &self,
        p: Vector2I,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        collide_point_base(self, p, clearance, actual, location)
    }
    fn rotate(&mut self, angle: EdaAngle, center: Vector2I) -> ShapeResult<()> {
        self.points.rotate(angle, center)
    }
    fn move_by(&mut self, vector: Vector2I) -> ShapeResult<()> {
        self.points.move_by(vector)
    }
    fn is_solid(&self) -> ShapeResult<bool> {
        Ok(true)
    }
    fn transform_to_polygon(
        &self,
        _buffer: &mut crate::shape_poly_set::ShapePolySet,
        _error: i32,
        _error_loc: crate::approximation::ErrorLoc,
    ) -> ShapeResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape.application.ui.p001): SHAPE_SIMPLE::TransformToPolygon
        unported(
            "SHAPE_SIMPLE::TransformToPolygon",
            "libs.kimath.src.geometry.shape.application.ui.p001",
        )
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl ShapeLineChainBase for ShapeSimple {
    fn get_point(&self, index: i32) -> ShapeResult<Vector2I> {
        Ok(*self.cpoint(index)?)
    }
    fn get_segment(&self, index: i32) -> ShapeResult<Seg> {
        self.points.csegment(index)
    }
    fn get_point_count(&self) -> usize {
        self.points.point_count() as usize
    }
    fn get_segment_count(&self) -> usize {
        self.points.segment_count() as usize
    }
    fn is_closed(&self) -> bool {
        true
    }
}
