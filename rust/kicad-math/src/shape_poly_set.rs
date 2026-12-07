// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/include/geometry/shape_poly_set.h.
// Copyright (C) 2015-2019 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// @author Tomasz Wlostowski <tomasz.wlostowski@cern.ch>
// @author Alejandro Garcia Montoro <alejandro.garciamontoro@gmail.com>
//! The inline bodies of `SHAPE_POLY_SET` (libs/kimath/include/geometry/shape_poly_set.h) at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, owned by
//! `libs.kimath.include.geometry.application.ui.p005`: `TRIANGULATED_POLYGON` and its `TRI`,
//! `VERTEX_INDEX`, the vertex and segment iterator templates, and the inline accessors,
//! iterator factories and forwarders of the set.
//!
//! Every out-of-line member these bodies call that lives in shape_poly_set.cpp (split over
//! `libs.kimath.src.geometry.shape_poly_set.application.ui.p001`, `p002` and `p003`) returns
//! [`PolySetError::Unported`] naming its owner, after whatever the C++ evaluates before the call.
//! The shape_line_chain.cpp members are the accepted ports ([`crate::shape_line_chain_source`]
//! and [`crate::shape_line_chain_source_p001`]), with their production hosts. Undefined C++ evaluations (signed overflow, an index
//! outside a vector or deque, a null `parent` dereference) are refused with
//! [`PolySetError::Undefined`] at the first such operation.
//!
//! Minimum co-ports, recorded in their owners' notes: the default constructor `SHAPE_POLY_SET()`
//! (shape_poly_set.cpp:82, p001) as [`ShapePolySet::new`], and `TRIANGULATED_POLYGON( int )`
//! with its empty destructor (shape_poly_set.cpp:4199-4207, p003) as
//! [`TriangulatedPolygon::new`] and `Drop`; without them neither type can exist.
//!
//! Modelling:
//! - `std::deque` members are vectors: no inline body observes element addresses except
//!   through `TRI::parent`, which every stored triangle has equal to its container (see
//!   [`TriRef`]).
//! - The protected `m_polys`, `m_triangulatedPolys` and `m_triIndex`, which a derived class or
//!   `SHAPE_POLY_SET`'s own out-of-line members fill, are reached through the `harness_*`
//!   members, as the oracle's adapter reaches them through a derived class.
//! - `SHAPE`'s virtual interface is not implemented for the set here: every override except
//!   `IsSolid`, `SquaredDistance( const VECTOR2I&, bool )` and `TransformToPolygon` is
//!   out-of-line (shape_poly_set.cpp), and those three are inherent members. The shape_poly_set.cpp
//!   units implement the [`crate::shape::Shape`] trait with their bodies.
//! - `size_t` is 64-bit on the reference (Linux x86-64); `int` conversions of sizes wrap.
use crate::approximation::ErrorLoc;
use crate::box2::Box2I;
use crate::corner_strategy::CornerStrategy;
use crate::eda_angle::EdaAngle;
use crate::seg::Seg;
use crate::shape::{ShapeError, ShapeType};
use crate::shape_line_chain::ShapeLineChain;
use crate::shape_line_chain_source_p001::{collide_point_base, collide_seg_base};
use crate::vector::{Vector2, Vector2D, Vector2I, VectorDomainError};
use kicad_rtree_cow_packed::Error as TreeError;
use kicad_rtree_node::RtreeError;

/// This unit.
pub const UNIT: &str = "libs.kimath.include.geometry.application.ui.p005";
/// Owner of shape_poly_set.cpp lines 1 to 2023 (constructors, `GetRelativeIndices`, `Subset`,
/// `Inflate`).
pub const SHAPE_POLY_SET_P001_UNIT: &str =
    "libs.kimath.src.geometry.shape_poly_set.application.ui.p001";
/// Owner of shape_poly_set.cpp lines 2024 to 4196 (`Append( const SHAPE_POLY_SET& )`,
/// `SquaredDistance`, `cacheTriangulation`, `TRI::BBox`, `TRIANGULATED_POLYGON`'s copy
/// constructor and copy assignment, `AddTriangle`, `Refine`).
pub const SHAPE_POLY_SET_P002_UNIT: &str =
    "libs.kimath.src.geometry.shape_poly_set.application.ui.p002";
/// Owner of shape_poly_set.cpp lines 4197 to 4410 (`TRIANGULATED_POLYGON( int )` and its
/// destructor).
pub const SHAPE_POLY_SET_P003_UNIT: &str =
    "libs.kimath.src.geometry.shape_poly_set.application.ui.p003";

/// The upstream symbol of the host assertion effect of a failed `wxCHECK`.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// The `std::out_of_range` message `IterateFromVertexWithHoles` throws.
pub const VERTEX_DOES_NOT_EXIST: &str = "aGlobalIndex-th vertex does not exist";

/// Why a polygon set operation produced no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolySetError {
    /// A dependency storage reservation failed; no undefined evaluation is claimed.
    Allocation,
    /// The pinned C++ evaluation is undefined for this input.
    Undefined,
    /// A dependency call (or the host assertion handler) that is not ported.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
    /// The C++ throws `std::out_of_range` with this message.
    OutOfRange(&'static str),
    /// A tree failure that is not a reference outcome (a host allocation budget).
    Tree(TreeError),
}

pub type PolySetResult<T> = Result<T, PolySetError>;

impl From<ShapeError> for PolySetError {
    fn from(error: ShapeError) -> Self {
        match error {
            ShapeError::Undefined => Self::Undefined,
            ShapeError::Allocation => Self::Allocation,
            ShapeError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}

impl From<VectorDomainError> for PolySetError {
    fn from(error: VectorDomainError) -> Self {
        ShapeError::from(error).into()
    }
}

impl From<TreeError> for PolySetError {
    fn from(error: TreeError) -> Self {
        match error {
            // A signed overflow in the tree or a Hilbert coordinate conversion out of range.
            TreeError::Overflow | TreeError::Conversion | TreeError::Node(RtreeError::Overflow) => {
                Self::Undefined
            }
            TreeError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            other => Self::Tree(other),
        }
    }
}

/// A call into another unit's body that is not ported yet.
pub(crate) const fn unported<T>(upstream: &'static str, unit: &'static str) -> PolySetResult<T> {
    Err(PolySetError::Unported { upstream, unit })
}

/// `int( size )`: the C++ conversion of a `size_t` to `int` (modulo 2^32).
fn int_of(size: usize) -> i32 {
    size as u64 as u32 as i32
}

/// `container[aIndex]` with an `int` index converted to `size_type`: a negative index becomes a
/// huge one, and an index outside the container is undefined.
fn at<T>(items: &[T], index: i32) -> PolySetResult<&T> {
    let i = usize::try_from(index).map_err(|_| PolySetError::Undefined)?;
    items.get(i).ok_or(PolySetError::Undefined)
}

fn at_mut<T>(items: &mut [T], index: i32) -> PolySetResult<&mut T> {
    let i = usize::try_from(index).map_err(|_| PolySetError::Undefined)?;
    items.get_mut(i).ok_or(PolySetError::Undefined)
}

/// The arguments one `wxCHECK( false, rc )` passes to `wxOnAssert` when `wxTheAssertHandler` is
/// set (wx 3.2: `wxCHECK_MSG( cond, rc, (const char*)NULL )` -> `wxCHECK2_MSG` ->
/// `wxFAIL_COND_MSG( #cond, msg )` -> `wxFAIL_COND_MSG_AT`, which stringifies the already
/// stringified condition). The message is null. `__FILE__` is left to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxCheck {
    /// `__LINE__` in the pinned shape_poly_set.h.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`: the unqualified member name).
    pub function: &'static str,
    /// `#cond` of the stringified condition: the source text in double quotes.
    pub condition: &'static str,
}

/// `default: wxCHECK( false, VECTOR2I() );` in `TRI::GetPoint`.
pub const WX_CHECK_GET_POINT: WxCheck = WxCheck {
    line: 109,
    function: "GetPoint",
    condition: "\"false\"",
};
/// `default: wxCHECK( false, SEG() );` in `TRI::GetSegment`.
pub const WX_CHECK_GET_SEGMENT: WxCheck = WxCheck {
    line: 120,
    function: "GetSegment",
    condition: "\"false\"",
};

/// The `wxOnAssert` callee: `Ok` when the host's handler returned, an error to stop the
/// evaluation there.
pub type OnAssert<'c> = dyn FnMut(&WxCheck) -> PolySetResult<()> + 'c;

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the call is
/// reached from this unit's own bodies, so the deferral names this unit.
pub fn deferred_assert(_check: &WxCheck) -> PolySetResult<()> {
    // UNPORTED(libs.kimath.include.geometry.application.ui.p005): wxOnAssert
    unported(WX_ON_ASSERT, UNIT)
}

// ---------------------------------------------------------------------------------------------
// TRIANGULATED_POLYGON and TRI.

/// The members of `TRIANGULATED_POLYGON::TRI` other than `parent`: the vertex indices.
///
/// `TRI( int _a = 0, int _b = 0, int _c = 0, TRIANGULATED_POLYGON* aParent = nullptr )`. A
/// stored triangle's `parent` is always its container (`SetTriangles`, the move assignment and
/// the out-of-line copy constructor, copy assignment and `AddTriangle` all set it), so it is not
/// stored; [`TriRef`] pairs a triangle with the parent it points to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tri {
    /// `a`.
    pub a: i32,
    /// `b`.
    pub b: i32,
    /// `c`.
    pub c: i32,
}

impl Tri {
    /// `TRI( _a, _b, _c, aParent )` without the parent.
    pub const fn new(a: i32, b: i32, c: i32) -> Self {
        Self { a, b, c }
    }
}

/// A `TRI` together with its `parent` pointer: `None` is `nullptr`. Every `TRI` member is a
/// method here; `SHAPE_LINE_CHAIN_BASE`'s interface for a triangle as a `SHAPE*` is
/// [`TriShape`].
///
/// A stored triangle also carries its position in the parent's `Triangles()`: together with the
/// parent it identifies the triangle as the C++ `const TRI*` does.
#[derive(Clone, Copy, Debug)]
pub struct TriRef<'a> {
    /// The vertex indices.
    pub tri: Tri,
    /// `parent`.
    pub parent: Option<&'a TriangulatedPolygon>,
    /// The position in `parent->Triangles()` of a stored triangle; `None` for a free one.
    pub position: Option<usize>,
}

impl<'a> TriRef<'a> {
    /// `TRI( _a, _b, _c, aParent )`: a free-standing triangle.
    pub const fn new(tri: Tri, parent: Option<&'a TriangulatedPolygon>) -> Self {
        Self {
            tri,
            parent,
            position: None,
        }
    }

    /// `parent->m_vertices[i]`: undefined for a null parent or an index outside the deque.
    fn vertex(&self, index: i32) -> PolySetResult<Vector2I> {
        let parent = self.parent.ok_or(PolySetError::Undefined)?;
        at(&parent.vertices, index).copied()
    }

    /// `SHAPE_BASE::Type`: `SH_POLY_SET_TRIANGLE`.
    pub const fn shape_type(&self) -> ShapeType {
        ShapeType::PolySetTriangle
    }

    /// `Rotate( aAngle, aCenter = { 0, 0 } )`: an empty body.
    pub fn rotate(&mut self, _angle: EdaAngle, _center: Vector2I) {}

    /// `Move( aVector )`: an empty body.
    pub fn move_by(&mut self, _vector: Vector2I) {}

    /// `IsSolid`: `true`.
    pub const fn is_solid(&self) -> bool {
        true
    }

    /// `IsClosed`: `true`.
    pub const fn is_closed(&self) -> bool {
        true
    }

    /// `BBox( int aClearance = 0 )` (shape_poly_set.cpp).
    pub fn bbox(&self, _clearance: i32) -> PolySetResult<Box2I> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI::BBox
        unported(
            "SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI::BBox",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `GetPoint( int aIndex )`, deferring at `wxOnAssert` for an index outside [0, 2].
    pub fn get_point(&self, index: i32) -> PolySetResult<Vector2I> {
        self.get_point_with(index, &mut deferred_assert)
    }

    /// [`TriRef::get_point`] with `on_assert` as the `wxOnAssert` host: the `switch` on the
    /// index first, then the vertex; any other index asserts and returns `VECTOR2I()`.
    pub fn get_point_with(
        &self,
        index: i32,
        on_assert: &mut OnAssert<'_>,
    ) -> PolySetResult<Vector2I> {
        match index {
            0 => self.vertex(self.tri.a),
            1 => self.vertex(self.tri.b),
            2 => self.vertex(self.tri.c),
            _ => {
                on_assert(&WX_CHECK_GET_POINT)?;
                Ok(Vector2::default())
            }
        }
    }

    /// `GetSegment( int aIndex )`, deferring at `wxOnAssert` for an index outside [0, 2].
    pub fn get_segment(&self, index: i32) -> PolySetResult<Seg> {
        self.get_segment_with(index, &mut deferred_assert)
    }

    /// [`TriRef::get_segment`] with `on_assert` as the `wxOnAssert` host: `SEG( first, second )`
    /// with index -1; any other index asserts and returns `SEG()`.
    pub fn get_segment_with(&self, index: i32, on_assert: &mut OnAssert<'_>) -> PolySetResult<Seg> {
        let (first, second) = match index {
            0 => (self.tri.a, self.tri.b),
            1 => (self.tri.b, self.tri.c),
            2 => (self.tri.c, self.tri.a),
            _ => {
                on_assert(&WX_CHECK_GET_SEGMENT)?;
                return Ok(Seg::default());
            }
        };
        let a = self.vertex(first)?;
        let b = self.vertex(second)?;
        Ok(Seg::new(a, b))
    }

    /// `GetPointCount`: 3.
    pub const fn get_point_count(&self) -> usize {
        3
    }

    /// `GetSegmentCount`: 3.
    pub const fn get_segment_count(&self) -> usize {
        3
    }

    /// `Area`: the three vertices are bound by reference (each undefined outside the deque),
    /// then `VECTOR2D ba = bb - aa` and `cb = cc - bb` (`int` subtractions, undefined on
    /// overflow, converted exactly to `double`) and `std::abs( cb.Cross( ba ) * 0.5 )`.
    ///
    /// `Cross` is `x * aVector.y - y * aVector.x` in `double`; every operand is an exact integer
    /// below 2^33 in magnitude, so no operation yields a NaN and the IEEE results fix every bit.
    pub fn area(&self) -> PolySetResult<f64> {
        let aa = self.vertex(self.tri.a)?;
        let bb = self.vertex(self.tri.b)?;
        let cc = self.vertex(self.tri.c)?;
        let ba = to_double(bb.checked_sub(aa)?);
        let cb = to_double(cc.checked_sub(bb)?);
        let cross = cb.cross(ba)?;
        Ok(crate::fp::mul(cross, 0.5).abs())
    }

    /// The triangle as the `const SHAPE*` the C++ passes to other shapes: the three points the
    /// parent holds now. It is taken at the call and does not outlive the borrow of the parent.
    pub fn as_shape(&self) -> TriShape {
        TriShape {
            tri: self.tri,
            points: [
                self.vertex(self.tri.a).ok(),
                self.vertex(self.tri.b).ok(),
                self.vertex(self.tri.c).ok(),
            ],
        }
    }
}

/// `VECTOR2D( const VECTOR2I& )`: each component converted exactly.
fn to_double(v: Vector2I) -> Vector2D {
    Vector2::new(f64::from(v.x), f64::from(v.y))
}

/// A `TRI` seen through `SHAPE_LINE_CHAIN_BASE*` by another shape's member: its type, its points
/// (a `None` point is a dereference the C++ cannot perform: a null parent or an index outside
/// the parent's vertices) and its virtual members. The out-of-line `SHAPE_LINE_CHAIN_BASE`
/// overrides are shape_line_chain.cpp's ports; `TRI::BBox` (shape_poly_set.cpp) defers.
#[derive(Clone, Copy, Debug)]
pub struct TriShape {
    /// The vertex indices.
    pub tri: Tri,
    /// `parent->m_vertices[a]`, `[b]` and `[c]`.
    pub points: [Option<Vector2I>; 3],
}

impl TriShape {
    fn point(&self, i: usize) -> Result<Vector2I, ShapeError> {
        self.points
            .get(i)
            .copied()
            .flatten()
            .ok_or(ShapeError::Undefined)
    }
}

impl crate::shape::Shape for TriShape {
    fn shape_type(&self) -> ShapeType {
        ShapeType::PolySetTriangle
    }

    /// `SHAPE_LINE_CHAIN_BASE::Collide( const VECTOR2I& ... )` (shape_line_chain.cpp p001,
    /// [`collide_point_base`]; `TRI` keeps the base `PointInside`).
    fn collide_point(
        &self,
        p: Vector2I,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> Result<bool, ShapeError> {
        collide_point_base(self, p, clearance, actual, location)
    }

    /// `SHAPE_LINE_CHAIN_BASE::Collide( const SEG& ... )` (shape_line_chain.cpp p001,
    /// [`collide_seg_base`]).
    fn collide_seg(
        &self,
        seg: &Seg,
        clearance: i32,
        actual: Option<&mut i32>,
        location: Option<&mut Vector2I>,
    ) -> Result<bool, ShapeError> {
        collide_seg_base(self, seg, clearance, actual, location)
    }

    /// `TRI::BBox` (shape_poly_set.cpp).
    fn bbox(&self, _clearance: i32) -> Result<Box2I, ShapeError> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI::BBox
        Err(ShapeError::Unported {
            upstream: "SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI::BBox",
            unit: SHAPE_POLY_SET_P002_UNIT,
        })
    }

    /// `TRI::Rotate`: an empty body.
    fn rotate(&mut self, _angle: EdaAngle, _center: Vector2I) -> Result<(), ShapeError> {
        Ok(())
    }

    /// `TRI::Move`: an empty body.
    fn move_by(&mut self, _vector: Vector2I) -> Result<(), ShapeError> {
        Ok(())
    }

    /// `TRI::IsSolid`: `true`.
    fn is_solid(&self) -> Result<bool, ShapeError> {
        Ok(true)
    }

    fn transform_to_polygon(
        &self,
        _buffer: &mut crate::shape_poly_set::ShapePolySet,
        _error: i32,
        _error_loc: crate::approximation::ErrorLoc,
    ) -> crate::shape::ShapeResult<()> {
        Ok(())
    }
    fn as_any(&self) -> &dyn core::any::Any {
        self
    }
}

impl crate::shape::ShapeLineChainBase for TriShape {
    /// `TRI::GetPoint`; the production `wxOnAssert` defers for an index outside [0, 2].
    fn get_point(&self, index: i32) -> Result<Vector2I, ShapeError> {
        match index {
            0..=2 => self.point(index as usize),
            _ => match deferred_assert(&WX_CHECK_GET_POINT) {
                Err(PolySetError::Unported { upstream, unit }) => {
                    Err(ShapeError::Unported { upstream, unit })
                }
                _ => Err(ShapeError::Undefined),
            },
        }
    }

    /// `TRI::GetSegment`; the production `wxOnAssert` defers for an index outside [0, 2].
    fn get_segment(&self, index: i32) -> Result<Seg, ShapeError> {
        let (first, second) = match index {
            0 => (0, 1),
            1 => (1, 2),
            2 => (2, 0),
            _ => {
                return match deferred_assert(&WX_CHECK_GET_SEGMENT) {
                    Err(PolySetError::Unported { upstream, unit }) => {
                        Err(ShapeError::Unported { upstream, unit })
                    }
                    _ => Err(ShapeError::Undefined),
                }
            }
        };
        Ok(Seg::new(self.point(first)?, self.point(second)?))
    }

    /// `TRI::GetPointCount`: 3.
    fn get_point_count(&self) -> usize {
        3
    }

    /// `TRI::GetSegmentCount`: 3.
    fn get_segment_count(&self) -> usize {
        3
    }

    /// `TRI::IsClosed`: `true`.
    fn is_closed(&self) -> bool {
        true
    }
}

/// `SHAPE_POLY_SET::TRIANGULATED_POLYGON`: the triangulation of one outline.
#[derive(Debug, PartialEq, Eq)]
pub struct TriangulatedPolygon {
    /// `m_sourceOutline`.
    source_outline: i32,
    /// `m_triangles`; each triangle's `parent` is this polygon.
    triangles: Vec<Tri>,
    /// `m_vertices`.
    vertices: Vec<Vector2I>,
}

impl TriangulatedPolygon {
    /// `TRIANGULATED_POLYGON( int aSourceOutline )` (shape_poly_set.cpp:4199, a minimum co-port
    /// of `libs.kimath.src.geometry.shape_poly_set.application.ui.p003`): `m_sourceOutline(
    /// aSourceOutline )`, empty deques. Its destructor (4205) is empty.
    pub fn new(source_outline: i32) -> Self {
        Self {
            source_outline,
            triangles: Vec::new(),
            vertices: Vec::new(),
        }
    }

    /// `TRIANGULATED_POLYGON( const TRIANGULATED_POLYGON& )` (shape_poly_set.cpp).
    pub fn copy_of(_other: &TriangulatedPolygon) -> PolySetResult<Self> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRIANGULATED_POLYGON(const TRIANGULATED_POLYGON&)
        unported(
            "SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRIANGULATED_POLYGON(const TRIANGULATED_POLYGON&)",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `operator=( const TRIANGULATED_POLYGON& )` (shape_poly_set.cpp).
    pub fn assign_from(&mut self, _other: &TriangulatedPolygon) -> PolySetResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::TRIANGULATED_POLYGON::operator=(const TRIANGULATED_POLYGON&)
        unported(
            "SHAPE_POLY_SET::TRIANGULATED_POLYGON::operator=(const TRIANGULATED_POLYGON&)",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `Clear`: the vertices, then the triangles.
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.triangles.clear();
    }

    /// `GetTriangle( int index, VECTOR2I& a, VECTOR2I& b, VECTOR2I& c )`: `m_triangles[ index ]`,
    /// then `a`, `b` and `c` assigned in turn from `m_vertices`. Each index outside its deque
    /// is undefined; the reference refuses the call before any assignment is observable.
    pub fn get_triangle(&self, index: i32) -> PolySetResult<(Vector2I, Vector2I, Vector2I)> {
        let tri = at(&self.triangles, index)?;
        let a = *at(&self.vertices, tri.a)?;
        let b = *at(&self.vertices, tri.b)?;
        let c = *at(&self.vertices, tri.c)?;
        Ok((a, b, c))
    }

    /// `Refine` (shape_poly_set.cpp).
    pub fn refine(&mut self) -> PolySetResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::TRIANGULATED_POLYGON::Refine
        unported(
            "SHAPE_POLY_SET::TRIANGULATED_POLYGON::Refine",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `operator=( TRIANGULATED_POLYGON&& aOther ) noexcept`: unless self-assigned (which Rust
    /// borrows cannot express, and which does nothing), `m_sourceOutline` is copied and both
    /// deques are moved (libstdc++ swaps the storage in and clears the source, so `aOther` is
    /// left with empty deques); every triangle's parent becomes this polygon.
    pub fn move_assign_from(&mut self, other: &mut TriangulatedPolygon) {
        self.source_outline = other.source_outline;
        self.triangles = core::mem::take(&mut other.triangles);
        self.vertices = core::mem::take(&mut other.vertices);
    }

    /// `AddTriangle( int a, int b, int c )` (shape_poly_set.cpp).
    pub fn add_triangle(&mut self, _a: i32, _b: i32, _c: i32) -> PolySetResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::TRIANGULATED_POLYGON::AddTriangle
        unported(
            "SHAPE_POLY_SET::TRIANGULATED_POLYGON::AddTriangle",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `AddVertex( const VECTOR2I& aP )`: `m_vertices.push_back( aP )`.
    pub fn add_vertex(&mut self, p: Vector2I) {
        self.vertices.push(p);
    }

    /// `GetTriangleCount`.
    pub fn get_triangle_count(&self) -> usize {
        self.triangles.len()
    }

    /// `GetSourceOutlineIndex`.
    pub const fn get_source_outline_index(&self) -> i32 {
        self.source_outline
    }

    /// `SetSourceOutlineIndex( int aIndex )`.
    pub fn set_source_outline_index(&mut self, index: i32) {
        self.source_outline = index;
    }

    /// `Triangles`.
    pub fn triangles(&self) -> &[Tri] {
        &self.triangles
    }

    /// The `ii`-th triangle of `Triangles()` as the `TRI` object, its parent this polygon.
    pub fn tri(&self, index: usize) -> Option<TriRef<'_>> {
        self.triangles.get(index).map(|tri| TriRef {
            tri: *tri,
            parent: Some(self),
            position: Some(index),
        })
    }

    /// `SetTriangles( const std::deque<TRI>& aTriangles )`: `m_triangles.resize( size )`, then
    /// each triangle copied in and its parent set to this polygon. A source that is this
    /// polygon's own `Triangles()` assigns each element to itself.
    pub fn set_triangles(&mut self, triangles: &[Tri]) {
        self.triangles.resize(triangles.len(), Tri::default());
        self.triangles.copy_from_slice(triangles);
    }

    /// `SetTriangles( Triangles() )`: the source aliases the destination; every element is
    /// assigned to itself and its parent set to this polygon, so nothing observable changes.
    pub fn set_triangles_from_self(&mut self) {}

    /// `Vertices`.
    pub fn vertices(&self) -> &[Vector2I] {
        &self.vertices
    }

    /// `SetVertices( const std::deque<VECTOR2I>& aVertices )`: `m_vertices = aVertices`.
    pub fn set_vertices(&mut self, vertices: &[Vector2I]) {
        self.vertices.clear();
        self.vertices.extend_from_slice(vertices);
    }

    /// `GetVertexCount`.
    pub fn get_vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// `Move( const VECTOR2I& aVec )`: `vertex += aVec` for each vertex in order (`x` then `y`,
    /// undefined on overflow).
    pub fn move_by(&mut self, vec: Vector2I) -> PolySetResult<()> {
        for vertex in &mut self.vertices {
            vertex.add_assign(vec)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// VERTEX_INDEX and the iterators.

/// `SHAPE_POLY_SET::VERTEX_INDEX`: the polygon, contour and vertex indices of a vertex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VertexIndex {
    /// `m_polygon`.
    pub polygon: i32,
    /// `m_contour`.
    pub contour: i32,
    /// `m_vertex`.
    pub vertex: i32,
}

impl Default for VertexIndex {
    /// `VERTEX_INDEX()`: every index -1.
    fn default() -> Self {
        Self {
            polygon: -1,
            contour: -1,
            vertex: -1,
        }
    }
}

/// `SHAPE_POLY_SET::POLYGON`: the outline, then the holes.
pub type Polygon = Vec<ShapeLineChain>;

/// `m_poly->CPolygon( aPolygon )[aContour]`.
fn contour(poly: &ShapePolySet, polygon: i32, index: i32) -> PolySetResult<&ShapeLineChain> {
    at(poly.cpolygon(polygon)?, index)
}

/// `SHAPE_POLY_SET::ITERATOR_TEMPLATE<T>`: visits the vertices of the polygons between the
/// current and the last one. `ITERATOR` (`T = VECTOR2I`) and `CONST_ITERATOR`
/// (`T = const VECTOR2I`) have the same bodies: `Get` returns `const T&` either way.
///
/// The C++ holds `SHAPE_POLY_SET* m_poly` and reads the set at every call, so it sees later
/// edits; here the set is borrowed, and [`PolyIterator::detach`] and
/// [`PolyIteratorState::attach`] keep the same iterator while the caller edits the set.
#[derive(Clone, Copy, Debug)]
pub struct PolyIterator<'a> {
    poly: &'a ShapePolySet,
    state: PolyIteratorState,
}

/// The indices of a [`PolyIterator`] without its set: the iterator while the caller holds the
/// set mutably. Attach it to the same set object again (the C++ `m_poly`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PolyIteratorState {
    current_polygon: i32,
    current_contour: i32,
    current_vertex: i32,
    last_polygon: i32,
    iterate_holes: bool,
}

impl PolyIteratorState {
    /// The iterator over `poly`, which must be the set it was made from.
    pub fn attach(self, poly: &ShapePolySet) -> PolyIterator<'_> {
        PolyIterator { poly, state: self }
    }

    /// The first test of `operator bool`, `m_currentPolygon < m_lastPolygon`: when it holds,
    /// `operator bool` returns true having read only the iterator's own indices, so the answer
    /// needs no set (it is defined in C++ even after the set was destroyed).
    pub fn before_last_polygon(&self) -> bool {
        self.current_polygon < self.last_polygon
    }
}

impl core::ops::Deref for PolyIterator<'_> {
    type Target = PolyIteratorState;

    fn deref(&self) -> &PolyIteratorState {
        &self.state
    }
}

impl core::ops::DerefMut for PolyIterator<'_> {
    fn deref_mut(&mut self) -> &mut PolyIteratorState {
        &mut self.state
    }
}

/// `ITERATOR`.
pub type Iterator<'a> = PolyIterator<'a>;
/// `CONST_ITERATOR`.
pub type ConstIterator<'a> = PolyIterator<'a>;

impl<'a> PolyIterator<'a> {
    /// The indices, without the set.
    pub fn detach(self) -> PolyIteratorState {
        self.state
    }

    /// The set this iterator points to (`m_poly`), for identity comparisons.
    pub fn poly(&self) -> &'a ShapePolySet {
        self.poly
    }

    /// `m_lastPolygon`.
    pub fn last_polygon(&self) -> i32 {
        self.last_polygon
    }

    /// `m_iterateHoles`.
    pub fn iterate_holes(&self) -> bool {
        self.iterate_holes
    }

    /// `IsEndContour`: `m_currentVertex + 1 == CPolygon( m_currentPolygon )[m_currentContour]
    /// .PointCount()`.
    pub fn is_end_contour(&self) -> PolySetResult<bool> {
        let next = self
            .current_vertex
            .checked_add(1)
            .ok_or(PolySetError::Undefined)?;
        Ok(next == contour(self.poly, self.current_polygon, self.current_contour)?.point_count())
    }

    /// `IsLastPolygon`.
    pub fn is_last_polygon(&self) -> bool {
        self.current_polygon == self.last_polygon
    }

    /// `operator bool`: before the last polygon, true; past it, false unless the current
    /// polygon is the set's last, where it is true while a contour or vertex remains.
    pub fn to_bool(&self) -> PolySetResult<bool> {
        if self.before_last_polygon() {
            return Ok(true);
        }

        let last = self
            .poly
            .outline_count()
            .checked_sub(1)
            .ok_or(PolySetError::Undefined)?;

        if self.current_polygon != last {
            return Ok(false);
        }

        let current = self.poly.cpolygon(self.current_polygon)?;
        let last_contour = int_of(current.len())
            .checked_sub(1)
            .ok_or(PolySetError::Undefined)?;

        if self.current_contour < last_contour {
            return Ok(true);
        }

        Ok(self.current_vertex < at(current, self.current_contour)?.point_count())
    }

    /// `Advance`: the next vertex, contour (with holes) or polygon.
    pub fn advance(&mut self) -> PolySetResult<()> {
        self.current_vertex = self
            .current_vertex
            .checked_add(1)
            .ok_or(PolySetError::Undefined)?;

        if self.iterate_holes {
            let count =
                contour(self.poly, self.current_polygon, self.current_contour)?.point_count();

            if self.current_vertex >= count {
                self.current_vertex = 0;
                self.current_contour = self
                    .current_contour
                    .checked_add(1)
                    .ok_or(PolySetError::Undefined)?;

                let total_contours = int_of(self.poly.cpolygon(self.current_polygon)?.len());

                if self.current_contour >= total_contours {
                    self.current_contour = 0;
                    self.current_polygon = self
                        .current_polygon
                        .checked_add(1)
                        .ok_or(PolySetError::Undefined)?;
                }
            }
        } else {
            let count = contour(self.poly, self.current_polygon, 0)?.point_count();

            if self.current_vertex >= count {
                self.current_vertex = 0;
                self.current_polygon = self
                    .current_polygon
                    .checked_add(1)
                    .ok_or(PolySetError::Undefined)?;
            }
        }

        Ok(())
    }

    /// `operator++( int )`: `Advance()`.
    pub fn post_increment(&mut self) -> PolySetResult<()> {
        self.advance()
    }

    /// `operator++()`: `Advance()`.
    pub fn pre_increment(&mut self) -> PolySetResult<()> {
        self.advance()
    }

    /// `Get`: `m_poly->Polygon( m_currentPolygon )[m_currentContour].CPoint( m_currentVertex )`.
    /// `operator*` and `operator->` return the same element.
    pub fn get(&self) -> PolySetResult<Vector2I> {
        let chain = contour(self.poly, self.current_polygon, self.current_contour)?;
        Ok(chain.cpoint(self.current_vertex)?)
    }

    /// `GetIndex`.
    pub fn get_index(&self) -> VertexIndex {
        VertexIndex {
            polygon: self.current_polygon,
            contour: self.current_contour,
            vertex: self.current_vertex,
        }
    }
}

/// `SHAPE_POLY_SET::SEGMENT_ITERATOR_TEMPLATE<T>`: visits the edges of the polygons between the
/// current and the last one. `SEGMENT_ITERATOR` (`T = SEG`) and `CONST_SEGMENT_ITERATOR`
/// (`T = const SEG`) have the same bodies.
#[derive(Clone, Copy, Debug)]
pub struct PolySegmentIterator<'a> {
    poly: &'a ShapePolySet,
    state: PolySegmentIteratorState,
}

/// The indices of a [`PolySegmentIterator`] without its set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PolySegmentIteratorState {
    current_polygon: i32,
    current_contour: i32,
    current_segment: i32,
    last_polygon: i32,
    iterate_holes: bool,
}

impl PolySegmentIteratorState {
    /// The iterator over `poly`, which must be the set it was made from.
    pub fn attach(self, poly: &ShapePolySet) -> PolySegmentIterator<'_> {
        PolySegmentIterator { poly, state: self }
    }
}

impl core::ops::Deref for PolySegmentIterator<'_> {
    type Target = PolySegmentIteratorState;

    fn deref(&self) -> &PolySegmentIteratorState {
        &self.state
    }
}

impl core::ops::DerefMut for PolySegmentIterator<'_> {
    fn deref_mut(&mut self) -> &mut PolySegmentIteratorState {
        &mut self.state
    }
}

/// `SEGMENT_ITERATOR`.
pub type SegmentIterator<'a> = PolySegmentIterator<'a>;
/// `CONST_SEGMENT_ITERATOR`.
pub type ConstSegmentIterator<'a> = PolySegmentIterator<'a>;

impl<'a> PolySegmentIterator<'a> {
    /// The indices, without the set.
    pub fn detach(self) -> PolySegmentIteratorState {
        self.state
    }

    /// The set this iterator points to (`m_poly`), for identity comparisons.
    pub fn poly(&self) -> &'a ShapePolySet {
        self.poly
    }

    /// `m_lastPolygon`.
    pub fn last_polygon(&self) -> i32 {
        self.last_polygon
    }

    /// `m_iterateHoles`.
    pub fn iterate_holes(&self) -> bool {
        self.iterate_holes
    }

    /// `IsLastPolygon`.
    pub fn is_last_polygon(&self) -> bool {
        self.current_polygon == self.last_polygon
    }

    /// `operator bool`: `m_currentPolygon <= m_lastPolygon`.
    pub fn to_bool(&self) -> bool {
        self.current_polygon <= self.last_polygon
    }

    /// `Advance`: the next segment, contour (with holes) or polygon.
    pub fn advance(&mut self) -> PolySetResult<()> {
        self.current_segment = self
            .current_segment
            .checked_add(1)
            .ok_or(PolySetError::Undefined)?;

        if self.iterate_holes {
            let last =
                contour(self.poly, self.current_polygon, self.current_contour)?.segment_count();

            if self.current_segment >= last {
                self.current_segment = 0;
                self.current_contour = self
                    .current_contour
                    .checked_add(1)
                    .ok_or(PolySetError::Undefined)?;

                let total_contours = int_of(self.poly.cpolygon(self.current_polygon)?.len());

                if self.current_contour >= total_contours {
                    self.current_contour = 0;
                    self.current_polygon = self
                        .current_polygon
                        .checked_add(1)
                        .ok_or(PolySetError::Undefined)?;
                }
            }
        } else {
            let last = contour(self.poly, self.current_polygon, 0)?.segment_count();

            if self.current_segment >= last {
                self.current_segment = 0;
                self.current_polygon = self
                    .current_polygon
                    .checked_add(1)
                    .ok_or(PolySetError::Undefined)?;
            }
        }

        Ok(())
    }

    /// `operator++( int )`: `Advance()`.
    pub fn post_increment(&mut self) -> PolySetResult<()> {
        self.advance()
    }

    /// `operator++()`: `Advance()`.
    pub fn pre_increment(&mut self) -> PolySetResult<()> {
        self.advance()
    }

    /// `Get`: `m_poly->Polygon( m_currentPolygon )[m_currentContour].Segment( m_currentSegment )`
    /// (`Segment` is shape_line_chain.cpp's). `operator*` is the same.
    pub fn get(&self) -> PolySetResult<Seg> {
        let chain = contour(self.poly, self.current_polygon, self.current_contour)?;
        Ok(chain.segment(self.current_segment)?)
    }

    /// `GetIndex`: the segment index is `m_vertex`.
    pub fn get_index(&self) -> VertexIndex {
        VertexIndex {
            polygon: self.current_polygon,
            contour: self.current_contour,
            vertex: self.current_segment,
        }
    }

    /// `IsAdjacent( SEGMENT_ITERATOR_TEMPLATE<T> aOther )`: on the same contour of the same
    /// polygon of the same set (`m_poly` compared as a pointer), the segment indices differ by
    /// one or by `SegmentCount() - 1`.
    pub fn is_adjacent(&self, other: PolySegmentIterator<'_>) -> PolySetResult<bool> {
        if core::ptr::eq(self.poly, other.poly)
            && self.current_polygon == other.current_polygon
            && self.current_contour == other.current_contour
        {
            let num_seg =
                contour(self.poly, self.current_polygon, self.current_contour)?.segment_count();
            let index_diff = self
                .current_segment
                .checked_sub(other.current_segment)
                .and_then(i32::checked_abs)
                .ok_or(PolySetError::Undefined)?;

            // SegmentCount() is never negative, so numSeg - 1 cannot overflow.
            return Ok(index_diff == 1 || index_diff == num_seg - 1);
        }

        Ok(false)
    }
}

// ---------------------------------------------------------------------------------------------
// SHAPE_POLY_SET.

/// `SHAPE_POLY_SET::TASK_SUBMITTER`: `std::function<void( std::function<void()> )>`; `None` is
/// an empty function.
pub type TaskSubmitter<'s> = Option<&'s mut dyn FnMut(&mut dyn FnMut())>;

/// `SHAPE_POLY_SET`: a set of polygons with holes.
#[derive(Debug, Default)]
pub struct ShapePolySet {
    /// `m_polys`.
    polys: Vec<Polygon>,
    /// `m_triangulatedPolys` (`std::unique_ptr` elements, never null here).
    triangulated_polys: Vec<TriangulatedPolygon>,
    /// `m_triIndex`: `None` is `nullptr`.
    tri_index: Option<crate::shape_poly_tri_index::TriangulationIndex>,
}

impl ShapePolySet {
    /// `SHAPE_POLY_SET()` (shape_poly_set.cpp:82, a minimum co-port of
    /// `libs.kimath.src.geometry.shape_poly_set.application.ui.p001`): `SHAPE( SH_POLY_SET )`
    /// and default members (no polygons, no triangulation, no index, invalid hashes).
    pub fn new() -> Self {
        Self::default()
    }

    /// `SHAPE_BASE::Type`: `SH_POLY_SET`.
    pub const fn shape_type(&self) -> ShapeType {
        ShapeType::PolySet
    }

    /// The protected `m_polys`, as a derived class reaches it.
    pub fn harness_polys_mut(&mut self) -> &mut Vec<Polygon> {
        &mut self.polys
    }

    /// The protected `m_triangulatedPolys`, replaced as a derived class would; the index over
    /// the previous triangles is dropped first (it would dangle).
    pub fn harness_set_triangulation(&mut self, polys: Vec<TriangulatedPolygon>) {
        self.tri_index = None;
        self.triangulated_polys = polys;
    }

    /// The protected `m_triangulatedPolys`, read as a derived class reads it (the argument the
    /// free functions of shape_poly_tri_index.h take).
    pub fn harness_triangulated_polys(&self) -> &[TriangulatedPolygon] {
        &self.triangulated_polys
    }

    /// `m_triIndex = std::make_unique<TRIANGULATION_INDEX>( m_triangulatedPolys )`, as
    /// `cacheTriangulation` builds it.
    pub fn harness_build_index(&mut self) -> PolySetResult<()> {
        self.tri_index = None;
        let index = crate::shape_poly_tri_index::TriangulationIndex::new(&self.triangulated_polys)?;
        self.tri_index = Some(index);
        Ok(())
    }

    /// `m_triIndex.reset()`.
    pub fn harness_drop_index(&mut self) {
        self.tri_index = None;
    }

    /// `CacheTriangulation( bool aSimplify = false, const TASK_SUBMITTER& aSubmitter = {},
    /// bool aBuildIndexes = false )`: `cacheTriangulation( aSimplify, nullptr, aSubmitter,
    /// aBuildIndexes )` (shape_poly_set.cpp).
    pub fn cache_triangulation(
        &mut self,
        _simplify: bool,
        _submitter: TaskSubmitter<'_>,
        _build_indexes: bool,
    ) -> PolySetResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::cacheTriangulation
        unported(
            "SHAPE_POLY_SET::cacheTriangulation",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `TriangulatedPolyCount`: `m_triangulatedPolys.size()` converted to `unsigned int`.
    pub fn triangulated_poly_count(&self) -> u32 {
        self.triangulated_polys.len() as u64 as u32
    }

    /// `TriangulationIndex`: `m_triIndex.get()`.
    pub fn triangulation_index(&self) -> Option<&crate::shape_poly_tri_index::TriangulationIndex> {
        self.tri_index.as_ref()
    }

    /// `OutlineCount`: `m_polys.size()` converted to `int`.
    pub fn outline_count(&self) -> i32 {
        int_of(self.polys.len())
    }

    /// `HoleCount( int aOutline )`: 0 for an outline outside the set or without holes, else the
    /// contour count less one converted to `int`.
    pub fn hole_count(&self, outline: i32) -> i32 {
        if outline < 0 || outline >= int_of(self.polys.len()) {
            return 0;
        }

        // 0 <= outline < size here.
        match self.polys.get(outline as usize) {
            Some(polygon) if polygon.len() >= 2 => int_of(polygon.len() - 1),
            _ => 0,
        }
    }

    /// `Outline( int aIndex )`: `m_polys[aIndex][0]`.
    pub fn outline_mut(&mut self, index: i32) -> PolySetResult<&mut ShapeLineChain> {
        at_mut(at_mut(&mut self.polys, index)?, 0)
    }

    /// `Outline( int aIndex ) const`: `m_polys[aIndex][0]`.
    pub fn outline(&self, index: i32) -> PolySetResult<&ShapeLineChain> {
        at(at(&self.polys, index)?, 0)
    }

    /// `Subset( int aFirstPolygon, int aLastPolygon )` (shape_poly_set.cpp).
    pub fn subset(
        &mut self,
        _first_polygon: i32,
        _last_polygon: i32,
    ) -> PolySetResult<ShapePolySet> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p001): SHAPE_POLY_SET::Subset
        unported("SHAPE_POLY_SET::Subset", SHAPE_POLY_SET_P001_UNIT)
    }

    /// `UnitSet( int aPolygonIndex )`: `Subset( aPolygonIndex, aPolygonIndex + 1 )`; the `int`
    /// sum is undefined on overflow.
    pub fn unit_set(&mut self, polygon_index: i32) -> PolySetResult<ShapePolySet> {
        let last = polygon_index
            .checked_add(1)
            .ok_or(PolySetError::Undefined)?;
        self.subset(polygon_index, last)
    }

    /// `Hole( int aOutline, int aHole )`: `m_polys[aOutline][aHole + 1]`.
    pub fn hole_mut(&mut self, outline: i32, hole: i32) -> PolySetResult<&mut ShapeLineChain> {
        let index = hole.checked_add(1).ok_or(PolySetError::Undefined)?;
        at_mut(at_mut(&mut self.polys, outline)?, index)
    }

    /// `Polygon( int aIndex )`: `m_polys[aIndex]`.
    pub fn polygon_mut(&mut self, index: i32) -> PolySetResult<&mut Polygon> {
        at_mut(&mut self.polys, index)
    }

    /// `Polygon( int aIndex ) const`: `m_polys[aIndex]`.
    pub fn polygon(&self, index: i32) -> PolySetResult<&Polygon> {
        at(&self.polys, index)
    }

    /// `TriangulatedPolygon( int aIndex ) const`: `m_triangulatedPolys[aIndex].get()`.
    pub fn triangulated_polygon(&self, index: i32) -> PolySetResult<&TriangulatedPolygon> {
        at(&self.triangulated_polys, index)
    }

    /// `COutline( int aIndex ) const`: `m_polys[aIndex][0]`.
    pub fn coutline(&self, index: i32) -> PolySetResult<&ShapeLineChain> {
        self.outline(index)
    }

    /// `CHole( int aOutline, int aHole ) const`: `m_polys[aOutline][aHole + 1]`.
    pub fn chole(&self, outline: i32, hole: i32) -> PolySetResult<&ShapeLineChain> {
        let index = hole.checked_add(1).ok_or(PolySetError::Undefined)?;
        at(at(&self.polys, outline)?, index)
    }

    /// `CPolygon( int aIndex ) const`: `m_polys[aIndex]`.
    pub fn cpolygon(&self, index: i32) -> PolySetResult<&Polygon> {
        at(&self.polys, index)
    }

    /// `CPolygons`.
    pub fn cpolygons(&self) -> &[Polygon] {
        &self.polys
    }

    /// `OutlineCount() - 1`, the `int` subtraction every whole-set factory evaluates.
    fn last_outline(&self) -> PolySetResult<i32> {
        self.outline_count()
            .checked_sub(1)
            .ok_or(PolySetError::Undefined)
    }

    /// `Iterate( int aFirst, int aLast, bool aIterateHoles = false )`: a negative `aLast` is the
    /// set's last polygon.
    pub fn iterate(
        &self,
        first: i32,
        last: i32,
        iterate_holes: bool,
    ) -> PolySetResult<Iterator<'_>> {
        let last_polygon = if last < 0 { self.last_outline()? } else { last };
        Ok(PolyIterator {
            poly: self,
            state: PolyIteratorState {
                current_polygon: first,
                last_polygon,
                current_contour: 0,
                current_vertex: 0,
                iterate_holes,
            },
        })
    }

    /// `Iterate( int aOutline )`: `Iterate( aOutline, aOutline )`.
    pub fn iterate_outline(&self, outline: i32) -> PolySetResult<Iterator<'_>> {
        self.iterate(outline, outline, false)
    }

    /// `IterateWithHoles( int aOutline )`: `Iterate( aOutline, aOutline, true )`.
    pub fn iterate_with_holes_outline(&self, outline: i32) -> PolySetResult<Iterator<'_>> {
        self.iterate(outline, outline, true)
    }

    /// `Iterate()`: `Iterate( 0, OutlineCount() - 1 )`.
    pub fn iterate_all(&self) -> PolySetResult<Iterator<'_>> {
        self.iterate(0, self.last_outline()?, false)
    }

    /// `IterateWithHoles()`: `Iterate( 0, OutlineCount() - 1, true )`.
    pub fn iterate_with_holes(&self) -> PolySetResult<Iterator<'_>> {
        self.iterate(0, self.last_outline()?, true)
    }

    /// `CIterate( int aFirst, int aLast, bool aIterateHoles = false ) const`.
    pub fn citerate(
        &self,
        first: i32,
        last: i32,
        iterate_holes: bool,
    ) -> PolySetResult<ConstIterator<'_>> {
        self.iterate(first, last, iterate_holes)
    }

    /// `CIterate( int aOutline ) const`: `CIterate( aOutline, aOutline )`.
    pub fn citerate_outline(&self, outline: i32) -> PolySetResult<ConstIterator<'_>> {
        self.citerate(outline, outline, false)
    }

    /// `CIterateWithHoles( int aOutline ) const`: `CIterate( aOutline, aOutline, true )`.
    pub fn citerate_with_holes_outline(&self, outline: i32) -> PolySetResult<ConstIterator<'_>> {
        self.citerate(outline, outline, true)
    }

    /// `CIterate() const`: `CIterate( 0, OutlineCount() - 1 )`.
    pub fn citerate_all(&self) -> PolySetResult<ConstIterator<'_>> {
        self.citerate(0, self.last_outline()?, false)
    }

    /// `CIterateWithHoles() const`: `CIterate( 0, OutlineCount() - 1, true )`.
    pub fn citerate_with_holes(&self) -> PolySetResult<ConstIterator<'_>> {
        self.citerate(0, self.last_outline()?, true)
    }

    /// `GetRelativeIndices( int aGlobalIdx, VERTEX_INDEX* aRelativeIndices ) const`
    /// (shape_poly_set.cpp).
    pub fn get_relative_indices(
        &self,
        _global_idx: i32,
        _relative: &mut VertexIndex,
    ) -> PolySetResult<bool> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p001): SHAPE_POLY_SET::GetRelativeIndices
        unported(
            "SHAPE_POLY_SET::GetRelativeIndices",
            SHAPE_POLY_SET_P001_UNIT,
        )
    }

    /// `IterateFromVertexWithHoles( int aGlobalIdx )`: `IterateWithHoles()`, then the relative
    /// indices of the vertex (`std::out_of_range` when it does not exist) become the current
    /// polygon, contour and vertex.
    pub fn iterate_from_vertex_with_holes(&self, global_idx: i32) -> PolySetResult<Iterator<'_>> {
        let mut iter = self.iterate_with_holes()?;
        let mut indices = VertexIndex::default();

        if !self.get_relative_indices(global_idx, &mut indices)? {
            return Err(PolySetError::OutOfRange(VERTEX_DOES_NOT_EXIST));
        }

        iter.current_polygon = indices.polygon;
        iter.current_contour = indices.contour;
        iter.current_vertex = indices.vertex;
        Ok(iter)
    }

    /// `IterateSegments( int aFirst, int aLast, bool aIterateHoles = false )`.
    pub fn iterate_segments(
        &self,
        first: i32,
        last: i32,
        iterate_holes: bool,
    ) -> PolySetResult<SegmentIterator<'_>> {
        let last_polygon = if last < 0 { self.last_outline()? } else { last };
        Ok(PolySegmentIterator {
            poly: self,
            state: PolySegmentIteratorState {
                current_polygon: first,
                last_polygon,
                current_contour: 0,
                current_segment: 0,
                iterate_holes,
            },
        })
    }

    /// `CIterateSegments( int aFirst, int aLast, bool aIterateHoles = false ) const`.
    pub fn citerate_segments(
        &self,
        first: i32,
        last: i32,
        iterate_holes: bool,
    ) -> PolySetResult<ConstSegmentIterator<'_>> {
        self.iterate_segments(first, last, iterate_holes)
    }

    /// `IterateSegments( int aPolygonIdx )`: `IterateSegments( aPolygonIdx, aPolygonIdx )`.
    pub fn iterate_segments_polygon(&self, polygon_idx: i32) -> PolySetResult<SegmentIterator<'_>> {
        self.iterate_segments(polygon_idx, polygon_idx, false)
    }

    /// `CIterateSegments( int aPolygonIdx ) const`.
    pub fn citerate_segments_polygon(
        &self,
        polygon_idx: i32,
    ) -> PolySetResult<ConstSegmentIterator<'_>> {
        self.citerate_segments(polygon_idx, polygon_idx, false)
    }

    /// `IterateSegments()`: `IterateSegments( 0, OutlineCount() - 1 )`.
    pub fn iterate_segments_all(&self) -> PolySetResult<SegmentIterator<'_>> {
        self.iterate_segments(0, self.last_outline()?, false)
    }

    /// `CIterateSegments() const`: `CIterateSegments( 0, OutlineCount() - 1 )`.
    pub fn citerate_segments_all(&self) -> PolySetResult<ConstSegmentIterator<'_>> {
        self.citerate_segments(0, self.last_outline()?, false)
    }

    /// `IterateSegmentsWithHoles()`: `IterateSegments( 0, OutlineCount() - 1, true )`.
    pub fn iterate_segments_with_holes(&self) -> PolySetResult<SegmentIterator<'_>> {
        self.iterate_segments(0, self.last_outline()?, true)
    }

    /// `IterateSegmentsWithHoles( int aOutline )`: `IterateSegments( aOutline, aOutline, true )`.
    pub fn iterate_segments_with_holes_outline(
        &self,
        outline: i32,
    ) -> PolySetResult<SegmentIterator<'_>> {
        self.iterate_segments(outline, outline, true)
    }

    /// `CIterateSegmentsWithHoles() const`: `CIterateSegments( 0, OutlineCount() - 1, true )`.
    pub fn citerate_segments_with_holes(&self) -> PolySetResult<ConstSegmentIterator<'_>> {
        self.citerate_segments(0, self.last_outline()?, true)
    }

    /// `CIterateSegmentsWithHoles( int aOutline ) const`: `CIterateSegments( aOutline,
    /// aOutline, true )`.
    pub fn citerate_segments_with_holes_outline(
        &self,
        outline: i32,
    ) -> PolySetResult<ConstSegmentIterator<'_>> {
        self.citerate_segments(outline, outline, true)
    }

    /// `Inflate( int aAmount, CORNER_STRATEGY aCornerStrategy, int aMaxError, bool aSimplify =
    /// false )` (shape_poly_set.cpp).
    pub fn inflate(
        &mut self,
        _amount: i32,
        _corner_strategy: CornerStrategy,
        _max_error: i32,
        _simplify: bool,
    ) -> PolySetResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p001): SHAPE_POLY_SET::Inflate
        unported("SHAPE_POLY_SET::Inflate", SHAPE_POLY_SET_P001_UNIT)
    }

    /// `Deflate( int aAmount, CORNER_STRATEGY aCornerStrategy, int aMaxError )`: `Inflate(
    /// -aAmount, aCornerStrategy, aMaxError )`; negating `INT_MIN` is undefined.
    pub fn deflate(
        &mut self,
        amount: i32,
        corner_strategy: CornerStrategy,
        max_error: i32,
    ) -> PolySetResult<()> {
        let negated = amount.checked_neg().ok_or(PolySetError::Undefined)?;
        self.inflate(negated, corner_strategy, max_error, false)
    }

    /// `IsSolid`: `true`.
    pub const fn is_solid(&self) -> bool {
        true
    }

    /// `IsEmpty`: `m_polys.empty()`.
    pub fn is_empty(&self) -> bool {
        self.polys.is_empty()
    }

    /// `SquaredDistance( const VECTOR2I& aPoint, bool aOutlineOnly, VECTOR2I* aNearest ) const`
    /// (shape_poly_set.cpp).
    pub fn squared_distance_nearest(
        &self,
        _point: Vector2I,
        _outline_only: bool,
        _nearest: Option<&mut Vector2I>,
    ) -> PolySetResult<i64> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::SquaredDistance(const VECTOR2I&, bool, VECTOR2I*)
        unported(
            "SHAPE_POLY_SET::SquaredDistance(const VECTOR2I&, bool, VECTOR2I*)",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `SquaredDistance( const VECTOR2I& aPoint, bool aOutlineOnly = false ) const override`:
    /// `SquaredDistance( aPoint, aOutlineOnly, nullptr )`.
    pub fn squared_distance(&self, point: Vector2I, outline_only: bool) -> PolySetResult<i64> {
        self.squared_distance_nearest(point, outline_only, None)
    }

    /// `Append( const SHAPE_POLY_SET& aSet )` (shape_poly_set.cpp).
    pub fn append_set(&mut self, _set: &ShapePolySet) -> PolySetResult<()> {
        // UNPORTED(libs.kimath.src.geometry.shape_poly_set.application.ui.p002): SHAPE_POLY_SET::Append(const SHAPE_POLY_SET&)
        unported(
            "SHAPE_POLY_SET::Append(const SHAPE_POLY_SET&)",
            SHAPE_POLY_SET_P002_UNIT,
        )
    }

    /// `TransformToPolygon( SHAPE_POLY_SET& aBuffer, int aError, ERROR_LOC aErrorLoc ) const`:
    /// `aBuffer.Append( *this )`; the error arguments are unused.
    pub fn transform_to_polygon(
        &self,
        buffer: &mut ShapePolySet,
        _error: i32,
        _error_loc: ErrorLoc,
    ) -> PolySetResult<()> {
        buffer.append_set(self)
    }
}
