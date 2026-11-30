// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/include/geometry/shape_poly_tri_index.h.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `TRIANGULATION_INDEX`, `VisitTriangleCandidates` and both `AnyTriangleHit` overloads
//! (libs/kimath/include/geometry/shape_poly_tri_index.h) at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, owned by
//! `libs.kimath.include.geometry.application.ui.p005`, over the accepted
//! `KIRTREE::PACKED_RTREE` port ([`kicad_rtree_cow_packed::PackedRtree`]).
//!
//! The C++ index keeps `const TRI*` pointers into the triangulation it was built from. Here it
//! keeps each triangle's polygon and position, and every query takes that triangulation again:
//! a caller must pass the polygons the index was built from, unchanged (the C++ index would
//! dangle otherwise, as its owner documents).
use crate::box2::Box2I;
use crate::shape::Shape;
use crate::shape_poly_set::{PolySetError, PolySetResult, TriRef, TriangulatedPolygon};
use crate::vector::{Vector2, Vector2I};
use kicad_rtree_cow_packed::{Builder, NodeData, PackedRtree};

/// The `uint32_t` datum of the packed tree: the position of the triangle in `m_tris`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriSlot(pub u32);

impl NodeData for TriSlot {}

/// `KIRTREE::PACKED_RTREE<uint32_t, int, 2>` (fanout 16).
pub type TriTree = PackedRtree<TriSlot, i32, 2, 16>;

/// `TRIANGULATION_INDEX`: a packed R-tree over the bounding boxes of every triangle of every
/// polygon of a triangulation. Immutable once constructed.
pub struct TriangulationIndex {
    /// `m_tree`.
    tree: TriTree,
    /// `m_tris`: for each indexed triangle, its polygon and its position in `Triangles()`.
    tris: Vec<(usize, usize)>,
}

impl core::fmt::Debug for TriangulationIndex {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("TriangulationIndex")
            .field("tris", &self.tris)
            .finish_non_exhaustive()
    }
}

/// `aPolys[polygon]->Triangles()[triangle]` with its parent.
fn tri_at(
    polys: &[TriangulatedPolygon],
    (polygon, triangle): (usize, usize),
) -> PolySetResult<TriRef<'_>> {
    polys
        .get(polygon)
        .and_then(|p| p.tri(triangle))
        .ok_or(PolySetError::Undefined)
}

impl TriangulationIndex {
    /// `explicit TRIANGULATION_INDEX( const std::vector<std::unique_ptr<TRIANGULATED_POLYGON>>&
    /// aPolys )`: an empty index when there are no triangles; otherwise every triangle's
    /// `BBox()` (shape_poly_set.cpp) as `{ GetX(), GetY() }` to `{ GetRight(), GetBottom() }`,
    /// its datum the triangle's position, then `Build()`.
    pub fn new(polys: &[TriangulatedPolygon]) -> PolySetResult<Self> {
        let mut count = 0usize;

        for poly in polys {
            count = count
                .checked_add(poly.get_triangle_count())
                .ok_or(PolySetError::Undefined)?;
        }

        let mut index = Self {
            tree: TriTree::new()?,
            tris: Vec::new(),
        };

        if count == 0 {
            return Ok(index);
        }

        index
            .tris
            .try_reserve_exact(count)
            .map_err(|_| PolySetError::Tree(kicad_rtree_cow_packed::Error::ResourceLimit))?;

        let mut builder: Builder<TriSlot, i32, 2, 16> = Builder::new(count)?;
        builder.reserve(count)?;

        for (p, poly) in polys.iter().enumerate() {
            for t in 0..poly.get_triangle_count() {
                let tri = tri_at(polys, (p, t))?;
                let bbox = tri.bbox(0)?;
                let lo = [bbox.x(), bbox.y()];
                let hi = [bbox.right()?, bbox.bottom()?];
                // m_tris.size() < count, which fits the reference's size_t; the uint32_t cast
                // is modular.
                let slot = index.tris.len() as u64 as u32;
                builder.add(lo, hi, Some(TriSlot(slot)))?;
                index.tris.push((p, t));
            }
        }

        index.tree = builder.build()?;
        Ok(index)
    }

    /// The number of indexed triangles (`m_tris.size()`).
    pub fn len(&self) -> usize {
        self.tris.len()
    }

    /// `m_tris.empty()`.
    pub fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }

    /// `Query( const BOX2I& aBox, VISITOR aVisitor ) const`: nothing for an empty index;
    /// otherwise the tree's `Search` over `{ GetX(), GetY() }` to `{ GetRight(), GetBottom() }`
    /// of `aBox`, the visitor called with each candidate triangle until it returns `false`.
    /// `polys` is the triangulation the index was built from. An error from the visitor (a
    /// deferred callee) stops the search and is returned.
    pub fn query<'p>(
        &self,
        polys: &'p [TriangulatedPolygon],
        bbox: &Box2I,
        mut visitor: impl FnMut(TriRef<'p>) -> PolySetResult<bool>,
    ) -> PolySetResult<()> {
        if self.tris.is_empty() {
            return Ok(());
        }

        let lo = [bbox.x(), bbox.y()];
        let hi = [bbox.right()?, bbox.bottom()?];
        let mut failure = None;

        self.tree.search(lo, hi, |data| {
            let mut forward = || -> PolySetResult<bool> {
                let TriSlot(slot) = (*data).ok_or(PolySetError::Undefined)?;
                let position = *self
                    .tris
                    .get(slot as usize)
                    .ok_or(PolySetError::Undefined)?;
                visitor(tri_at(polys, position)?)
            };

            match forward() {
                Ok(go_on) => go_on,
                Err(error) => {
                    failure = Some(error);
                    false
                }
            }
        })?;

        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

/// `VisitTriangleCandidates( aIndex, aPolys, aBox, aVisitor )`: through the index when there is
/// one (its candidates in the tree's order), otherwise every triangle of every polygon in
/// order. `false` when the visitor stopped the walk.
pub fn visit_triangle_candidates<'p>(
    index: Option<&TriangulationIndex>,
    polys: &'p [TriangulatedPolygon],
    bbox: &Box2I,
    mut visitor: impl FnMut(TriRef<'p>) -> PolySetResult<bool>,
) -> PolySetResult<bool> {
    if let Some(index) = index {
        let mut stopped = false;

        index.query(polys, bbox, |tri| {
            if visitor(tri)? {
                return Ok(true);
            }

            stopped = true;
            Ok(false)
        })?;

        return Ok(!stopped);
    }

    for poly in polys {
        for t in 0..poly.get_triangle_count() {
            let tri = poly.tri(t).ok_or(PolySetError::Undefined)?;

            if !visitor(tri)? {
                return Ok(false);
            }
        }
    }

    Ok(true)
}

/// `AnyTriangleHit( aIndex, aPolys, const SHAPE* aShape, int aClearance = 0, int* aActual =
/// nullptr, VECTOR2I* aLocation = nullptr )`.
///
/// The query box is `aShape->BBox()` (clearance 0), inflated by a positive `aClearance`. Without
/// `aActual` and `aLocation` the walk stops at the first triangle `aShape->Collide( aTri,
/// aClearance )` hits. Otherwise every candidate is tried with `Collide( aTri, aClearance,
/// &triActual, &triLocation )` and the least distance and its location are kept; `false`
/// (and no output) when none hit.
pub fn any_triangle_hit_shape(
    index: Option<&TriangulationIndex>,
    polys: &[TriangulatedPolygon],
    shape: &dyn Shape,
    clearance: i32,
    actual: Option<&mut i32>,
    location: Option<&mut Vector2I>,
) -> PolySetResult<bool> {
    let mut qbox = shape.bbox(0)?;

    if clearance > 0 {
        qbox.inflate_uniform(clearance)?;
    }

    if actual.is_none() && location.is_none() {
        let completed = visit_triangle_candidates(index, polys, &qbox, |tri| {
            Ok(!shape.collide_shape(&tri.as_shape(), clearance, None, None)?)
        })?;
        return Ok(!completed);
    }

    let mut best = i32::MAX;
    let mut best_location: Vector2I = Vector2::default();

    visit_triangle_candidates(index, polys, &qbox, |tri| {
        // `int triActual;` is uninitialised in the C++; a Collide that returns true without
        // writing it would be read undefined. Every Collide body sets it when it returns true.
        let mut tri_actual = 0;
        let mut tri_location: Vector2I = Vector2::default();

        if shape.collide_shape(
            &tri.as_shape(),
            clearance,
            Some(&mut tri_actual),
            Some(&mut tri_location),
        )? && tri_actual < best
        {
            best = tri_actual;
            best_location = tri_location;
        }

        // Finding a minimum needs every candidate.
        Ok(true)
    })?;

    if best == i32::MAX {
        return Ok(false);
    }

    if let Some(actual) = actual {
        *actual = best;
    }

    if let Some(location) = location {
        *location = best_location;
    }

    Ok(true)
}

/// `AnyTriangleHit( aIndex, aPolys, const VECTOR2I& aPt )`: whether any candidate triangle in
/// `BOX2I( aPt, VECTOR2I( 0, 0 ) )` contains the point (`aTri->Collide( aPt )`, the
/// shape_line_chain.cpp `SHAPE_LINE_CHAIN_BASE` override).
pub fn any_triangle_hit_point(
    index: Option<&TriangulationIndex>,
    polys: &[TriangulatedPolygon],
    pt: Vector2I,
) -> PolySetResult<bool> {
    let bbox = Box2I::new(pt, Vector2::new(0, 0))?;
    let completed = visit_triangle_candidates(index, polys, &bbox, |tri| {
        Ok(!tri.as_shape().collide_point(pt, 0, None, None)?)
    })?;
    Ok(!completed)
}
