# Audit: shape_line_chain.cpp source p001

Unit `libs.kimath.src.geometry.shape_line_chain.application.ui.p001`, pinned KiCad
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, source lines 1-2027. The raw Git blob SHA-256 is
`35e4eb44a585ddd211a59dc8fa890bd628281ea2ea3b6a07c107cf9e067db2a8`.
That raw source identity is distinct from the historical CRLF compiled projection
`3dcbf0ffcc852ccc6e61a3d02ea3e00d8ed1f0a43c3c13710c552d6427075a99` recorded in the original
manifest. The original evidence is retained with its real provenance; new raw-byte bindings and
review corrections are in `port/findings/shape-line-chain-p001-review-corrections.md`.
The portable implementation extends the existing `ShapeLineChain`, with no parallel chain type.

## Owned bodies and observable evidence

All methods below are in `kicad_math::shape_line_chain_source_p001`, except the existing header
forwarders in `shape_line_chain.rs`. Every owned function/USR in the unit record is represented.
Each family runs the genuine compiled reference; family counts and remaining deferrals are in
`port/findings/shape-line-chain-source-p001-port.md`.

| Owned C++ bodies | Rust implementation and branches | Successful observable evidence / limits |
| --- | --- | --- |
| constants `SHAPE_IS_PT`, `SHAPES_ARE_PT`; `getArcPolygonizationMaxError` | Existing header co-port constants; `get_arc_polygonization_max_error` | Exact value 1000, shared point pairs; no missing body |
| four constructors (ints, points, arc, Clipper path) | `from_ints`, `from_points_with`, `from_arc_with`, `from_clipper_path_with` | Duplicate suppression vs direct vector copy; width/closed state; z narrowing; arc identity reuse and `out_of_range`; odd int vectors refused |
| `convertToClipper2` | `convert_to_clipper2` | Orientation-dependent copy/reversal, point and arc buffers including nonempty prefixes, z/arc offsets |
| `fixIndicesRotation`, `mergeFirstLastPointIfNeeded` | Same snake-case methods with host | Right rotation and its bounded stop; closed duplicate endpoint merge and open shared-arc endpoint expansion; points, shape pairs, arcs and cache observed |
| `convertArc`, `amendArc`, `splitArc` | `convert_arc`, `amend_arc_with`, `split_arc_with` | Negative indices, arc removal and renumbering, coincident/noncoincident and shared/end/start branches; geometry reconstructed from original center; width follows reference |
| both `SHAPE_LINE_CHAIN_BASE::Collide`, `SquaredDistance` | Generic `collide_point_base_with`, `collide_seg_base_with`, `squared_distance_base_with` | Qualified base calls on chains and actual free-standing TRI instances; virtual `PointInside` dispatch reaches chain override; null/present outputs and closed interior shortcuts |
| both `SHAPE_LINE_CHAIN::Collide` | `collide_point_with`, `collide_seg_with` | Straight and curved shapes, clearance/actual/location, interior and zero-distance breaks, exact arc-vs-segment location rules; assertions defer with production host |
| `Rotate`; both `Mirror` | `rotate_with`, `mirror`, `mirror_seg` | Points followed by arcs, integer reflection overflow path, explicit origin and direction; bounding cache follows reference (no unsolicited recomputation) |
| `ClosestSegmentsFast`, local `DIST_PAIR` ctor | `closest_segments_fast`, local `DistPair` | Point boxes, rounded centers/radii, libstdc++ ordering and five-pair limit; 21?64-point cases cross box boundaries |
| static `ClosestSegments`; both `ClosestPoints` | `closest_segments`, `closest_points_ranges`, `closest_points` | Empty ranges and unchanged output sentinels, closest pair and distance; integer64 overflow refused on its path |
| `Reverse`, `ClearArcs`, `Length` | `reverse`, `clear_arcs`, `length_with` | Reversed arcs/pairs and shared points, emptied arc metadata, straight lengths followed by each double arc length accumulated into integer64 |
| both `Replace`; `Remove(int,int)` | `replace_point_with`, `replace_chain_with`, `remove_range_with` | Negative indices, reference no-op branches, matching endpoints, arc splitting and renumbering, closure restoration; sorted ascending original arc removal order preserved |
| `Split(point,bool)`; `Find`, `FindSegment` | `split_at_point_with`, `find`, `find_segment_with` | Existing vertices, exact/nearest segment path, new index and shape state, thresholds; no dependency-body placeholder |
| `ShapeCount`, `Segment`, `NextShape` | `shape_count_with`, `segment_with`, `next_shape_with` | Closed wrap, negative index adjustment, shared arcs, return sentinels and assertions; fallback code executes only when supplied host returns |
| `SetPoint`, `RemoveShape` | `set_point`, `remove_shape_with` | Neighbor arc amendments and range removal state |
| both `Slice` | `slice`, `slice_with_error_with` | Range checks, single arc points, initial/final partial arcs, duplicate endpoints, metadata and max-error parameter; polygonization may defer |
| three `Append` overloads | `append_chain_with`, `append_arc_with`, `append_arc_with_error_with` | Endpoint merging, first shared arc bookkeeping, offset arc indices, width clearing and default/explicit error; self-append is a harness limit |
| three `Insert` overloads | `insert_point_with`, `insert_arc_with`, `insert_arc_with_error_with` | Point insertion and arc splitting, arc insertion at vertex 0, shape offset/mutation before polygonization; reference iterator past `rend()` for nonzero vertex is refused |
| file-scope `compareOriginDistance` ctor/operator | `CompareOriginDistanceSquared::{new,key,compare}` | Extended coordinate differences, saturating squared norms; distinct from header comparator |
| both `Intersect`; `Intersects(SEG)` | `intersect_seg`, `intersect_chain_with`, `intersects_seg` | Preexisting intersections and the nested header rounded/capped-norm comparator with exact libstdc++ tie ordering; the file-scope squared comparator is separate. Collinear endpoints and corner/index flags, explicit/default boxes, sorted segment extents and reject shortcuts; reference BBox overflow guard added |
| `PathLength`, `PointInside` | `path_length_with`, `point_inside_chain_with` | Segment accumulation and explicit/implicit index, cached-box shortcut, even/odd ray test and accuracy >1 edge fallback |

## Call paths, allocation and floating point

A failed wxCHECK/wxASSERT is defined reference behavior. `SlcHost::on_assert` receives the source
site, condition and message; the returning-host continuation exists for each call. The canonical
production host defers at `wxOnAssert` and therefore leaves this unit partial. The assertion macro
expansion belongs to p001; no separately ported wx handler is claimed. Tests supply a recording,
returning host to exercise fallbacks. Assertions compiled out by `NDEBUG` are not invented checks.

Callees are real accepted bodies. The only unavailable dependency reached in the public p001
corpus is `GetArcToSegmentCount(int,int,const EDA_ANGLE&)`, owned by
`libs.kimath.src.geometry.geometry_utils.application.ui.p001`. Its callers retain the complete
post-call algorithm. KiROUND uses the existing math-util log host and reference libm remains in
the accepted math/arc/trigo callees. No global or thread-local scratch vectors are used in Rust.
Local vectors use fallible reservations, reporting `ShapeError::Allocation` as a distinct resource
failure rather than undefined input. Modeled arc capacity changes only after reservation succeeds.
Arc map/set substitutions preserve key identity and ascending set order; shared copies and appends
also reserve fallibly. Sort comparisons are fallible at their actual invocation, with no scratch
key allocation. Arc insertion/copy assignment appends directly into reserved storage rather than
allocating scratch copies. `input = Reverse()` and the p002 Reverse/Slice assignments copy the
const result, preserving destination capacity and member-by-member allocation order.

GCC13.3 disassembly of `SHAPE_LINE_CHAIN::Length()` in the locally rebuilt pinned archive shows
`call SHAPE_ARC::GetLength`, `cvtsi2sd` of the running integer64 sum, `addsd` and `cvttsd2si` back to
integer64 for **each arc**, as implemented. Segment length uses `sqrtsd` before its reference
rounding, not a reassociated sum of arc lengths. Collide square roots similarly use the scalar
square-root operation; no fused operations or host trigonometric libm are introduced. Strict
`-fno-fast-math -ffp-contract=off`, C++20 and `NDEBUG` are verified by the oracle build audit.

## Refusals and harness limits

The adapter walks the actual operation path on a private copy before invoking the genuine body.
Arithmetic/index guards refuse only a reached undefined evaluation. `intersect-41` reaches
`BBox()` and overflows `BOX2::Compute`'s int `vmax-vmin`; this required a guard fix, not a Rust
behavior change. Returning from a wx assertion can later reach undefined indexing; 44 controls
record that the production Rust host defers **before** that later refusal.

The bounded JSON harness uses at most four chains, 64 input points per list, four arcs, 32 calls
and 16 initial intersections. It exposes all owned operations, both actual chain and TRI kinds,
protected members through explicit-instantiation member pointers, optional outputs and defaults.
Self-append is recorded as an `aliased chains` harness limit because the Rust API takes distinct
borrows; the harness makes no claim that every such C++ call has defined behavior. An explicit Intersect box with an edge outside int is the separate `outside the
verified domain` harness limit. These are controls, not claims of C++ undefined behavior. No
successful result is supplied by a stand-in or a copied golden.
