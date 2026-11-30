# shape_poly_set.h and shape_poly_tri_index.h port (libs.kimath.include.geometry.application.ui.p005)

Location: `libs/kimath/include/geometry/shape_poly_set.h` and `shape_poly_tri_index.h` at
`4cf939778df0`; Rust `rust/kicad-math/src/shape_poly_set.rs` and `shape_poly_tri_index.rs`;
adapter `port/oracle/shims/kimath_include_geometry_p005.cpp`; details in
`rust/kicad-shape-poly-set-headers-shim/AUDIT.md`.

Findings:

1. The header owns almost no arithmetic of its own: accessors, iterator bookkeeping,
   `TRI::Area` and the index plumbing. Every constructor of `SHAPE_POLY_SET` and
   `TRIANGULATED_POLYGON( int )` is out-of-line, so the port co-ports the two trivial ones
   (`SHAPE_POLY_SET()`, `TRIANGULATED_POLYGON( int )`) to make the types exist, and the adapter
   fills the protected members through a derived class instead of the out-of-line `NewOutline`,
   `AddHole` and `AddTriangle`.
2. A stored `TRI`'s `parent` is always its container: `SetTriangles`, the move assignment and the
   out-of-line copy constructor, copy assignment and `AddTriangle` all set it. The adapter checks
   this in every state dump; a free-standing `TRI` may point anywhere, including `nullptr`, and
   only its `GetPoint` / `GetSegment` with an index in [0, 2] and `Area` dereference it.
3. `TRI::Area` is compiled (inlined into the adapter's `triCall`) as two `int` subtractions per
   vector, `cvtsi2sd`, `mulsd`, `mulsd`, `subsd`, a `mulsd` by 0.5 and an `andpd`. Every operand is
   an exact integer below 2^33, so no NaN can arise and the IEEE results fix every bit.
4. `ITERATOR_TEMPLATE::operator bool` reads `CPolygon( m_currentPolygon )` when the current
   polygon is the set's last: for an empty set an iterator made with a negative outline index
   (`CIterate( -1 )`, whose last polygon is then `OutlineCount() - 1 = -1`) evaluates
   `CPolygon( -1 )`, which is undefined (`hand-empty-set-last-polygon`); `CIterate()` on the
   same set is defined and false. Its first test, `m_currentPolygon < m_lastPolygon`, returns
   true from the iterator's own indices, so it stays defined after the set is destroyed
   (`hand-dangling-bool-before-last-*`); at the last polygon it reads the dead set.
5. `SHAPE_POLY_SET::SquaredDistance( aPoint )` reads no `ADVANCED_CFG`: without polygons it reads
   nothing; otherwise it visits every polygon, reads its outline (`m_polys[i][0]`, undefined for
   a polygon without contours), runs `SHAPE_LINE_CHAIN::PointInside` with accuracy 1 and no
   bounding-box cache, and otherwise takes `SEG::SquaredDistance` over the segments, with holes,
   from `SHAPE_LINE_CHAIN::Segment` until one is at distance 0. A contour without segments
   reaches `Segment`'s defined wxCHECK fallback (the last point, or the origin), which the
   oracle records. Every coordinate and the query within 2^30 - 1 is a sufficient bound for
   that arithmetic; the oracle runs it there and Rust defers it to p002. That `PointInside`
   narrows `rescale`'s 64-bit quotient to `int`, which wraps (defined in C++20) for a nearly
   horizontal edge and a distant point; the p002 port must reproduce it. `cacheTriangulation`
   reaches `ADVANCED_CFG` for every outline its loop triangulates: both branches construct a
   `POLYGON_TRIANGULATION`, whose constructor reads `m_TriangulateSimplificationLevel`, and the
   shared oracle's `ADVANCED_CFG::GetCfg` fails closed. Without `aSimplify` that is every
   outline, so only the empty set is replayed; with it the loop runs over a simplified copy, and
   contours of at most two points leave no outline (nothing to split, a Clipper2 union with no
   area), so those sets are replayed too. p002 needs an oracle configuration decision to compare
   it where an outline remains.
6. `SquaredDistance( aPoint, true )` raises the `wxASSERT_MSG` "does not yet support
   aOutlineOnly==true" before computing; the adapter records it with the header's wxCHECKs.
7. No accepted Rust names this unit in a deferral (kicad-view mentions it only in comments), so
   no caller is rewired: 0 before, 0 after.

Confirmation: local diagnostic oracle (GCC 13.3, glibc 2.39 libm): 4787 cases, 3411 compared,
1376 deferred, 0 failures, a result from the oracle for every case; 891 controls refused as
recorded by both programs (721 with identical replies on both, 170 after a Rust deferral, where
Rust's reply is that exact deferral); wasm identical. Every identifier and every exact input of
the two earlier corpora is present: `6f6a7bb679`'s inputs under their identifiers, and the 297
`forwarders-*` inputs `99cc353158` had generated under those identifiers as
`forwarders-99cc-<n>`. Hosted CI is the reference.
