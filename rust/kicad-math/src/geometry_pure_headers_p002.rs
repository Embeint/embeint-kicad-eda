// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad geometry/{roundrect,segment_index,shape_null,vector_utils}.h.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// SHAPE_NULL: Copyright (C) 2020 CERN; Tomasz Wlostowski.
//! The remaining pure geometry header definitions at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7. Source-owned methods stay with their
//! actual units. Points and vertex rings are in `point_types` and `vertex_set`.
use crate::approximation::ErrorLoc;
use crate::box2::Box2I;
use crate::eda_angle::EdaAngle;
use crate::seg::Seg;
use crate::shape::{Shape, ShapeError, ShapeResult, ShapeType};
use crate::shape_header_alloc::ShapeAllocator;
use crate::shape_poly_set::ShapePolySet;
use crate::shape_rect::ShapeRect;
use crate::vector::{Vector2, Vector2I, VectorComponent, VectorDomainError};
use core::any::Any;
use kicad_rtree_cow_packed::{Builder, Error as TreeError, NodeData, PackedRtree};

pub const UNIT: &str = "libs.kimath.include.geometry.application.pure.p002";

/// The two vector templates, for the accepted canonical scalar instantiations.
/// Perpendicular and zero directions compare false; integral intermediates are checked.
pub fn point_is_in_direction<T: VectorComponent>(
    point: Vector2<T>,
    direction: Vector2<T>,
    from: Vector2<T>,
) -> Result<bool, VectorDomainError> {
    Ok(point.try_sub(from)?.dot(direction)? > T::Extended::default())
}

pub fn points_are_in_same_direction<T: VectorComponent>(
    a: Vector2<T>,
    b: Vector2<T>,
    from: Vector2<T>,
) -> Result<bool, VectorDomainError> {
    point_is_in_direction(b, a.try_sub(from)?, from)
}

/// ROUNDRECT's header-owned default and read-only accessors. Its nondefault
/// construction/normalization/outset/polygon bodies belong to roundrect.cpp.
#[derive(Clone, Copy, Debug)]
pub struct RoundRect {
    rect: ShapeRect,
    radius: i32,
}

impl RoundRect {
    pub const fn new(allocator: ShapeAllocator<ShapeRect>) -> Self {
        Self {
            rect: ShapeRect::new(allocator),
            radius: 0,
        }
    }
    pub const fn get_round_radius(&self) -> i32 {
        self.radius
    }

    /// The declared nondefault constructor is source-owned, not part of this header unit.
    pub fn from_rect(_rect: ShapeRect, _radius: i32, _normalize: bool) -> ShapeResult<Self> {
        // UNPORTED(libs.kimath.src.geometry.roundrect.application.ui.p001): ROUNDRECT::ROUNDRECT(SHAPE_RECT, int, bool)
        Err(ShapeError::Unported {
            upstream: "ROUNDRECT::ROUNDRECT(SHAPE_RECT, int, bool)",
            unit: "libs.kimath.src.geometry.roundrect.application.ui.p001",
        })
    }
    pub const fn get_rect(&self) -> &ShapeRect {
        &self.rect
    }
    pub fn get_width(&self) -> i32 {
        self.rect.get_width()
    }
    pub const fn get_height(&self) -> i32 {
        self.rect.get_height()
    }
    pub const fn get_position(&self) -> Vector2I {
        *self.rect.get_position()
    }
    pub fn bbox(&self) -> ShapeResult<Box2I> {
        self.rect.bbox(0)
    }
}

/// The empty concrete shape. Allocation uses the same explicit backend as the
/// accepted header shapes; its constructor/copy have no source-owned side effects.
#[derive(Clone, Copy, Debug)]
pub struct ShapeNull {
    allocator: ShapeAllocator<Self>,
}

impl ShapeNull {
    pub const fn new(allocator: ShapeAllocator<Self>) -> Self {
        Self { allocator }
    }
    pub const fn copy_of(other: &Self) -> Self {
        Self::new(other.allocator)
    }
}

impl Shape for ShapeNull {
    fn shape_type(&self) -> ShapeType {
        ShapeType::Null
    }
    fn clone_shape(&self) -> ShapeResult<Option<Box<dyn Shape>>> {
        Ok(Some((self.allocator)(&mut || Ok(Self::copy_of(self)))?))
    }
    fn bbox(&self, _clearance: i32) -> ShapeResult<Box2I> {
        Ok(Box2I::default())
    }
    fn collide_seg(
        &self,
        _seg: &Seg,
        _clearance: i32,
        _actual: Option<&mut i32>,
        _location: Option<&mut Vector2I>,
    ) -> ShapeResult<bool> {
        Ok(false)
    }
    fn move_by(&mut self, _vector: Vector2I) -> ShapeResult<()> {
        Ok(())
    }
    fn rotate(&mut self, _angle: EdaAngle, _center: Vector2I) -> ShapeResult<()> {
        Ok(())
    }
    fn is_solid(&self) -> ShapeResult<bool> {
        Ok(false)
    }
    /// The SHAPE_NULL override leaves the existing polygon buffer untouched.
    fn transform_to_polygon(
        &self,
        _buffer: &mut ShapePolySet,
        _error: i32,
        _loc: ErrorLoc,
    ) -> ShapeResult<()> {
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// This actual PACKED_RTREE instantiation stores segment indices (`int`), not
/// external object addresses. Its generic payload carries the index unchanged;
/// no pointer-sized memory-usage accounting is exposed by SEGMENT_INDEX.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SegmentId(i32);
impl NodeData for SegmentId {}

pub struct SegmentIndex {
    segments: Vec<Seg>,
    tree: PackedRtree<SegmentId, i32, 2>,
}

impl SegmentIndex {
    /// Owning immutable snapshot: later changes to the source cannot alter it.
    pub fn new(segments: Vec<Seg>) -> Result<Self, TreeError> {
        let mut builder = Builder::<SegmentId, i32, 2>::new(segments.len())?;
        builder.reserve(segments.len())?;
        for (i, seg) in segments.iter().enumerate() {
            // The pinned static_cast<int>(size_t) uses the reference narrowing.
            builder.add(
                [seg.a.x.min(seg.b.x), seg.a.y.min(seg.b.y)],
                [seg.a.x.max(seg.b.x), seg.a.y.max(seg.b.y)],
                Some(SegmentId(i as i32)),
            )?;
        }
        Ok(Self {
            segments,
            tree: builder.build()?,
        })
    }
    pub fn size(&self) -> usize {
        self.segments.len()
    }
    pub fn segment(&self, index: i32) -> ShapeResult<&Seg> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.segments.get(i))
            .ok_or(ShapeError::Undefined)
    }
    pub fn clamp_coordinate(value: i64) -> i32 {
        value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
    }
    pub fn visit_candidates(
        &self,
        query: &Seg,
        padding: i32,
        mut visitor: impl FnMut(i32) -> bool,
    ) -> Result<(), TreeError> {
        let p = i64::from(padding.max(0));
        let min = [
            Self::clamp_coordinate(i64::from(query.a.x.min(query.b.x)) - p),
            Self::clamp_coordinate(i64::from(query.a.y.min(query.b.y)) - p),
        ];
        let max = [
            Self::clamp_coordinate(i64::from(query.a.x.max(query.b.x)) + p),
            Self::clamp_coordinate(i64::from(query.a.y.max(query.b.y)) + p),
        ];
        let mut missing = false;
        self.tree.search(min, max, |item| match item {
            Some(id) => visitor(id.0),
            None => {
                missing = true;
                false
            }
        })?;
        if missing {
            return Err(TreeError::Invariant);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape_line_chain::ShapeLineChain;

    fn allocate_null(
        construct: &mut dyn FnMut() -> ShapeResult<ShapeNull>,
    ) -> ShapeResult<Box<dyn Shape>> {
        let mut slot = Box::new(ShapeNull::new(allocate_null));
        *slot = construct()?;
        Ok(slot)
    }

    #[test]
    fn null_polygon_override_is_reachable_through_base_and_clone() -> ShapeResult<()> {
        let shape = ShapeNull::new(allocate_null);
        let base: &dyn Shape = &shape;
        let clone = base.clone_shape()?.ok_or(ShapeError::Undefined)?;
        let mut outline = ShapeLineChain::new();
        let points = [Vector2::new(4, 7), Vector2::new(-9, 2)];
        for point in points {
            outline.append(point, true)?;
        }
        let mut buffer = ShapePolySet::new();
        buffer.harness_polys_mut().push(vec![outline]);
        for object in [base, clone.as_ref()] {
            for error in [i32::MIN, 0, i32::MAX] {
                for loc in [ErrorLoc::ErrorInside, ErrorLoc::ErrorOutside] {
                    object.transform_to_polygon(&mut buffer, error, loc)?;
                    assert_eq!(buffer.outline_count(), 1);
                    assert_eq!(
                        buffer
                            .outline(0)
                            .map_err(|_| ShapeError::Undefined)?
                            .cpoints(),
                        &points
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn snapshot_queries_clamp_padding_and_stop_globally() -> Result<(), TreeError> {
        let index = SegmentIndex::new(vec![
            Seg::new(Vector2::new(i32::MIN, 0), Vector2::new(i32::MIN + 1, 1)),
            Seg::new(Vector2::new(10, 0), Vector2::new(11, 1)),
            Seg::new(Vector2::new(20, 0), Vector2::new(21, 1)),
        ])?;
        let q = Seg::new(Vector2::new(i32::MIN, 0), Vector2::new(i32::MIN, 1));
        let mut ids = Vec::new();
        index.visit_candidates(&q, -1, |i| {
            ids.push(i);
            true
        })?;
        assert_eq!(ids, vec![0]);
        ids.clear();
        index.visit_candidates(&q, i32::MAX, |i| {
            ids.push(i);
            false
        })?;
        assert_eq!(ids.len(), 1);
        Ok(())
    }
    #[test]
    fn direction_is_strict_and_checks_the_original_component_difference() {
        assert_eq!(
            point_is_in_direction(Vector2::new(10, 0), Vector2::new(0, 1), Vector2::new(0, 0)),
            Ok(false)
        );
        assert_eq!(
            point_is_in_direction(
                Vector2::new(i32::MAX, 0),
                Vector2::new(0, 0),
                Vector2::new(i32::MIN, 0)
            ),
            Err(VectorDomainError::IntegerOverflow)
        );
    }
}
