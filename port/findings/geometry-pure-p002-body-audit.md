# Pure geometry header ownership audit

Owner: `libs.kimath.include.geometry.application.pure.p002`; pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. All 47 recorded owned definitions
are implemented. The ten source ranges include declaration-only headers; they
do not transfer any out-of-line definition into this claim.

| Header / owned definitions | Implementation and observable result | Dependency boundary |
| --- | --- | --- |
| point_types.h: typed point constructor and enum constants | Canonical integer point and full signed metadata; memberwise equality, constants | Preview PT_NONE now aliases the canonical constant |
| vector_utils.h: both direction templates | Original subtraction and extended dot before strict positive test; same-direction delegates with the original argument order | Canonical scalar/vector errors retain their actual owners; pinned callers instantiate int; double probes are explicit |
| roundrect.h: default constructor, radius/rectangle/width/height/position/BBox accessors | Real canonical ShapeRect member and zero default radius; BBox delegates to its actual method | Nondefault constructor and all other source methods stay with roundrect.cpp; fixture includes genuine source construction as explicit deferrals |
| segment_index.h: constructor, size, Segment, clampCoordinate, VisitCandidates | Owning segment snapshot; real accepted packed tree; exact padded/clamped bounds and visitor stop order | Index payload is the actual int instantiation; pointer-size memory accounting is not exposed |
| shape_null.h: default/copy construction, destructor, Clone, BBox, Collide, Move, Rotate, IsSolid, TransformToPolygon | Canonical Shape trait, actual allocation backend and empty shape, unchanged out-parameters and polygon buffer | Allocation stays on the accepted explicit ShapeAllocator boundary; no invented native clone or virtual method |
| shape_file_io.h: reference Write overload | Delegates to the accepted pointer body with the same shape, name/default and C stdio host | Every source-side status/error/Format deferral propagates unchanged |
| transform_trs.h: both constructors, getters, setters and inequality | Extend the canonical TransformTrs, preserving raw double/angle values and X-before-Y mutation | Existing constructors/getters/inequality co-port retained; no out-of-line body edits |
| vertex_set.h: VERTEX constructor, equality/inequality, GetUserData, remove, updateList, zSort, inTriangle, area; VERTEX_SET constructor/destructor | Request-owned stable identities, original link write order, exact source comparators and GNU introsort, blocker reset, inclusive triangle edges, full/partial area and signed-wide simplification square | Production updateList defers precisely at VERTEX::updateOrder, owned by vertex_set.cpp; every owned continuation after that call exists and a returning test host exercises it |
| poisson_disk.h and shape_utils.h | Declarations audited; no owned body to replace | All source-owned methods retain their respective units |

VERTEX const coordinates/index cannot be reassigned; the Rust type does not
expose a Clone/Copy operation in place of its deleted C++ copy constructor.
Sorting snapshots scalar keys internally and uses the accepted GNU ordering
implementation, including observable identities in equal-key groups. NaN sort
inputs are checked for the actual strict-weak-ordering domain, not excluded as a
class. Cycles that cannot reach the sentinel get a distinct liveness refusal.

The native adapter constructs genuine classes and calls the unchanged inline
methods. Linked-list preflight operates on real separately constructed fixture
objects and calls the genuine updateOrder dependency; it supplies no reply and
does not replace a native success. The final call operates on the original
objects. Source-side undefined controls reached after Rust's earlier updateOrder
deferral are kept in a separate, explicitly counted control class.

Initial evidence: eight focused Rust tests and scoped check/fmt/clippy pass.
The generated initial corpus contains 1,219 public cases and 11 separate controls
with immediate successful followups. Native compilation/parity, target
qualification and independent review are pending. The unit is still claimed;
this source audit is not an acceptance or green/golden claim.
