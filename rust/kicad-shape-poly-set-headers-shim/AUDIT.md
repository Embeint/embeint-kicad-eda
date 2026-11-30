# Audit: shape_poly_set.h and shape_poly_tri_index.h inline bodies (p005)

Unit `libs.kimath.include.geometry.application.ui.p005`, pin `4cf939778df0`. Rust:
`kicad_math::shape_poly_set`, `kicad_math::shape_poly_tri_index` (in-crate tests
`shape_poly_set_tests.rs`). Oracle: `port/oracle/shims/kimath_include_geometry_p005.cpp`.

## Owned bodies and their deferrals

| C++ | Rust | Out-of-line call (owner) |
| --- | --- | --- |
| `TRI( a, b, c, aParent )` | `Tri::new`, `TriRef::new` | none |
| `TRI::Rotate`, `Move` (empty), `IsSolid`, `IsClosed`, `GetPointCount`, `GetSegmentCount` | `TriRef` methods, `TriShape` trait impls | none |
| `TRI::GetPoint`, `GetSegment` | `get_point(_with)`, `get_segment(_with)` | `wxOnAssert` (host effect, `deferred_assert` in production) for an index outside [0, 2] |
| `TRI::Area` | `area` | none (`int` subtractions, exact `double` products) |
| `TRI::BBox` (declared) | `bbox` | `TRI::BBox` (shape_poly_set p002) |
| `TRIANGULATED_POLYGON::Clear`, `GetTriangle`, move assignment, `AddVertex`, `GetTriangleCount`, `Get/SetSourceOutlineIndex`, `Triangles`, `SetTriangles`, `Vertices`, `SetVertices`, `GetVertexCount`, `Move` | same names | none |
| copy constructor, copy assignment, `AddTriangle`, `Refine` (declared) | `copy_of`, `assign_from`, `add_triangle`, `refine` | shape_poly_set p002 |
| `VERTEX_INDEX()` | `VertexIndex::default` | none |
| `ITERATOR_TEMPLATE`: `IsEndContour`, `IsLastPolygon`, `operator bool`, `Advance`, both `operator++`, `Get`, `operator*`, `operator->`, `GetIndex` | `PolyIterator` | none (`CPoint`, `PointCount` of the accepted chain port) |
| `SEGMENT_ITERATOR_TEMPLATE`: `IsLastPolygon`, `operator bool`, `Advance`, both `operator++`, `GetIndex`, `IsAdjacent` | `PolySegmentIterator` | none |
| `SEGMENT_ITERATOR_TEMPLATE::Get`, `operator*` | `get` | `SHAPE_LINE_CHAIN::Segment` (shape_line_chain p001), after the contour is selected |
| `TriangulatedPolyCount`, `TriangulationIndex`, `OutlineCount`, `HoleCount`, both `Outline`, `Hole`, both `Polygon`, `TriangulatedPolygon`, `COutline`, `CHole`, `CPolygon`, `CPolygons`, `IsSolid`, `IsEmpty` | same names (snake case) | none |
| every `Iterate*`, `CIterate*`, `IterateSegments*`, `CIterateSegments*` factory | same names | none |
| `IterateFromVertexWithHoles` | `iterate_from_vertex_with_holes` | `GetRelativeIndices` (p001), then the `std::out_of_range` (`PolySetError::OutOfRange`) or the indices |
| `UnitSet` | `unit_set` | `Subset` (p001), after the `int` sum |
| `Deflate` | `deflate` | `Inflate` (p001), after negating the amount (undefined for `INT_MIN`) |
| `CacheTriangulation` | `cache_triangulation` | `cacheTriangulation` (p002) |
| `SquaredDistance( point, outlineOnly )` | `squared_distance` | `SquaredDistance( point, outlineOnly, nullptr )` (p002) |
| `TransformToPolygon` | `transform_to_polygon` | `Append( const SHAPE_POLY_SET& )` (p002) |
| `TRIANGULATION_INDEX` constructor | `TriangulationIndex::new` | `TRI::BBox` (p002) per triangle; then the accepted packed R-tree build |
| `TRIANGULATION_INDEX::Query` | `query` | none (accepted `PackedRtree::search`) |
| `VisitTriangleCandidates` | `visit_triangle_candidates` | none |
| `AnyTriangleHit( ..., const SHAPE*, ... )` | `any_triangle_hit_shape` | `SHAPE::Collide( const SHAPE*, ... )` (shape_collisions p001) per candidate, through the shape's `collide_shape` |
| `AnyTriangleHit( ..., const VECTOR2I& )` | `any_triangle_hit_point` | `SHAPE_LINE_CHAIN_BASE::Collide( const VECTOR2I& )` (shape_line_chain p001) per candidate |

No owned body or continuation is missing: every continuation after a deferred call is
implemented (`iterate_from_vertex_with_holes`'s exception and index assignment, the index build
after `TRI::BBox`, `any_triangle_hit_shape`'s least-distance walk).

## Minimum co-ports

- `SHAPE_POLY_SET()` (shape_poly_set.cpp:82, `libs.kimath.src.geometry.shape_poly_set.application.ui.p001`):
  `ShapePolySet::new`.
- `TRIANGULATED_POLYGON( int )` and its empty destructor (shape_poly_set.cpp:4199-4207,
  `libs.kimath.src.geometry.shape_poly_set.application.ui.p003`): `TriangulatedPolygon::new` and `Drop`.

Without them neither type can exist; both are recorded in the owners' notes.

## Modelling decisions

- A stored `TRI`'s `parent` is always its container (every constructor and assignment that
  stores triangles sets it), so `Tri` holds only `a`, `b`, `c`; `TriRef` pairs a triangle with
  the parent it points to (`None` is `nullptr`) and, for a stored triangle, its position (the
  identity a `const TRI*` gives). The adapter checks the invariant in every state dump.
- `TriShape` is a `TRI` passed as `const SHAPE*` to another shape's member: the three points the
  parent holds at the call. `SHAPE`'s trait needs `'static`, so the borrowed `TriRef` cannot be
  the shape; the view is taken at the call and dropped after it.
- `SHAPE`'s trait is not implemented for the set: its overrides other than `IsSolid`,
  `SquaredDistance` and `TransformToPolygon` are shape_poly_set.cpp bodies, and a trait default
  (`HasIndexableSubshapes`, without an error channel) would return a faked value. Those three
  are inherent members; the shape_poly_set.cpp units implement the trait.
- The protected `m_polys`, `m_triangulatedPolys` and `m_triIndex` are filled through
  `harness_*` members, as the adapter fills them through a derived class.
- The iterators borrow the set. The C++ holds `SHAPE_POLY_SET* m_poly` and reads the set at
  every call; `detach` and `attach` keep an iterator while its set is edited. `IsAdjacent`
  compares the two sets by address (`core::ptr::eq`), never observing it. An iterator whose set
  was destroyed dangles: a body that reads `m_poly` through it is undefined, and comparing it
  with an iterator of another set is outside the verified domain (a reused address would compare
  equal). Bodies that read only the iterator's own indices stay defined and are replayed:
  `GetIndex`, `IsLastPolygon`, the segment iterator's `operator bool`, and the vertex iterator's
  `operator bool` while `m_currentPolygon < m_lastPolygon` (its first test, which returns true;
  `PolyIteratorState::before_last_polygon`). At or past the last polygon it reads the set.
- `TRIANGULATION_INDEX` keeps each triangle's polygon and position instead of `const TRI*`;
  every query takes the triangulation it was built from.
- `std::deque` members are vectors: no inline body observes their element addresses.
- `size_t` is 64-bit; the `int` and `unsigned int` conversions of sizes wrap.
- Doubles: only `TRI::Area`. Every operand is an exact integer below 2^33 in magnitude, so no
  operation yields a NaN and the IEEE result of each correctly rounded operation fixes every bit
  whatever the compiled operand order; `std::abs` clears the sign. No libm call.

## Domain and refusals

Undefined and refused (both programs, `undefined p005 operation`): an index outside a vector or
deque (every accessor, `GetTriangle`, the TRI vertex reads, the iterators' `CPolygon( i )[c]`
and `CPoint`, `pop_back` on an empty polygon), a null TRI parent, `int` overflow (`aHole + 1`,
`aPolygonIndex + 1`, `-INT_MIN`, `Area`'s subtractions, `Move`, the iterators' increments, the
circle and chain `BBox` of `AnyTriangleHit`), a read of a destroyed set through its iterator,
a null `TRIANGULATION_INDEX` queried, `SquaredDistance` reaching a polygon without contours
(`m_polys[i][0]`), and a simplifying `CacheTriangulation` reaching one (`splitCollinearOutlines`
reads `m_polys[i][0]`, after every earlier polygon passed the domain).

Verified domains (out-of-line calls the port defers, whose undefined domain is not replayed):
coordinates, amounts, clearances and radii within 2^20, a max error in [1, 2^20]; `SetClosed`
only on chains whose first and last points differ; the segment iterator's `Get` with an index
`Segment`'s wxCHECK accepts; `Refine` on at most one triangle; the triangulation's indices valid
wherever `TRI::BBox` or a `Collide` dereferences them; `SquaredDistance` with every coordinate
of the set and the query within 2^30 - 1 (below); `CacheTriangulation` only where no outline is
left to triangulate (below). `Subset`'s own undefined domain and the polygon without contours
of `SquaredDistance` and of a simplifying `CacheTriangulation` are replayed exactly. Rust makes
the same domain checks at the same points, so such a request is refused alike.

`SquaredDistance( aPoint )`: without polygons it returns `ECOORD_MAX` and reads nothing, so the
query is unrestricted. Otherwise it visits every polygon: the outline (`m_polys[i][0]`),
`SHAPE_LINE_CHAIN::PointInside` with accuracy 1 and no bounding-box cache on the outline and
holes (`rescale` and integer comparisons), then `SEG::SquaredDistance` to the segments with
holes until one is at distance 0. A contour without segments reaches `SHAPE_LINE_CHAIN::Segment`'s
defined wxCHECK fallback (the last point as a degenerate segment, or the origin for an empty
chain); the oracle records the assertion, so such contours are replayed whether or not the
loop reaches them (`hand-distance-unvisited-singleton-hole` stops before its hole and records
none). The bound 2^30 - 1 on every point and the query is sufficient for this arc-free path:
every `int` difference fits, `PointInside`'s `int` `rescale` numerator and rounding term fit
`int64` (its quotient narrows to `int`, defined in C++20), and `SEG`'s dot products and squared
norms stay below 8 * B^2 < 2^63; `CrossWide` and the `double` quotient stay in range. It is a
uniform bound, so a point beyond it is refused even in a contour the loop would not reach.

Configuration: the shared oracle's `ADVANCED_CFG::GetCfg` fails closed. `SquaredDistance` never
reaches it. `CacheTriangulation` reaches it for every outline its loop triangulates: both
branches construct a `POLYGON_TRIANGULATION`, whose constructor reads
`m_TriangulateSimplificationLevel`. Without `aSimplify` the loop runs over the set itself, so
only the empty set is replayed. With it, the loop runs over a simplified copy:
`splitCollinearOutlines` splits nothing in an outline of at most two points, and the Clipper2
union of contours of at most two points encloses no area, so no outline is left, the loop never
runs and the fallback loop has nothing to fracture. A simplifying call is replayed on sets whose
contours all have at most two points within 2^20 (`hand-cache-simplify-open-segment`,
`hand-cache-simplify-degenerate-set`, the `cache-*` family); a longer contour stays outside the
verified domain.

The wxCHECK of `Segment` that `SquaredDistance` reaches and the `wxASSERT_MSG` of
`SquaredDistance` with `aOutlineOnly` (deferred callees) are recorded by the oracle's assertion
recorder with TRI's wxCHECKs.

## Generator

`generate_cases.py` replays every program on an exact integer model of the adapter (no float
arithmetic, no libm). The model only classifies: generation never consults it, so a model
correction reclassifies programs without rewriting any. The families of the first corpus
(`6f6a7bb679`) draw from one shared generator and cut three in four of the programs that corpus
refused before the refused step; `legacy_generation.json` freezes those 2628 decisions and the
shared state where the `distance-*` family of `99cc353158` began, so every earlier program keeps
its identifier and exact input. Later families (`sqdist-*`, `cache-*`) draw from generators
seeded by the program's own name and are never cut. `--check` verifies the committed bytes.

## Evidence (local, diagnostic; hosted CI is the reference)

GCC 13.3 (extracted Ubuntu 13.3.0-6ubuntu2~24.04.1) oracle in WSL with the hosted
`GLIBC_TUNABLES` and the shared glibc 2.39 libm preload; ctest 26/26. (Locally only, the
poppler-glib development package the shared oracle needs was unpacked into a private prefix.)

| Check | Result |
| --- | --- |
| difftest `--partial` | 4523 cases, 3326 compared, 1197 deferred, 0 failures, 0 unprocessed |
| oracle | a result for every public case: no refusal, no exception, no configuration read |
| controls | 858 refused as recorded on both programs (154 after a Rust deferral, where Rust's reply is that deferral) |
| wasm replay | every case and control identical, import-free |
| generator `--check` | identical on Windows and in WSL |
| model | every public case's Rust reply is the result or the exact deferral the replay predicts |
| earlier programs | all 4654 of `6f6a7bb679` and all 4917 of `99cc353158` present under their identifiers; every `6f6a7bb679` input unchanged |

Deferred cases by owner (the first deferral Rust reaches): `mergeFirstLastPointIfNeeded` 415,
`SquaredDistance` 231, `SHAPE::Collide( const SHAPE* )` 168, `GetRelativeIndices` 94,
`cacheTriangulation` 91, `TRI::BBox` 61, `Segment` 38, `Append( const SHAPE_POLY_SET& )` 27,
`Refine` 15, `SHAPE_LINE_CHAIN_BASE::Collide` 15, `Inflate` 13, `Subset` 9,
`TRIANGULATED_POLYGON::operator=` 8, its copy constructor 6, `AddTriangle` 6. The oracle runs 51
simplifying `CacheTriangulation` calls on nonempty degenerate sets and records `Segment`'s wxCHECK
in 133 distance cases. Controls: 677 undefined (69 after a Rust deferral), 151 outside a deferred
call's verified domain (73 after a Rust deferral), 30 malformed (12 after a Rust deferral: an
empty iterator slot left by `IterateFromVertexWithHoles`'s exception, or iterators of different
kinds). Every undefined control on an iterator of a destroyed set (14) refuses a call
that reads `m_poly` on its path; the destroyed set's `operator bool` before the last polygon is
public (`hand-dangling-bool-*`, mutable and const).

## Gaps

- `TRIANGULATION_INDEX` over a nonempty triangulation, `Query` with candidates and the index
  path of `VisitTriangleCandidates` and `AnyTriangleHit` defer at `TRI::BBox`: only the empty index
  is compared. They become comparable when p002 ports `TRI::BBox` (10 lines).
- `AnyTriangleHit` with any candidate defers at the collision callee; only the no-candidate
  results are compared.
- The segment iterator's `Get` defers at `Segment`; every other iterator body is compared.
- `SquaredDistance` and `cacheTriangulation` defer to p002: the oracle executes them on their
  domain (polygons for `SquaredDistance`, sets that leave no outline to triangulate for
  `cacheTriangulation`), and they become comparable when p002 ports them. Its
  `PointInside` narrows `rescale`'s 64-bit quotient to `int`, which wraps (defined in C++20) for
  a nearly horizontal edge and a distant point; the p002 port must reproduce that.
