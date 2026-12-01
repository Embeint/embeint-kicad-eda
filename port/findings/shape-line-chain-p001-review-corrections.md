# shape_line_chain.cpp p001: independent-review corrections

Addresses F1-F3 from review of `be29578c523687571e3bd190158f0b7ceef4fee9`. The historical artifacts
remain unchanged in the original implementation and review temporary directories. The earlier
finding now explicitly labels its old CRLF compilation and reported pre-correction counts;
it does not qualify the corrected runtime. No golden is added for this partial unit.

## Comparator selection and the reached domain (F1)

Member lookup in Intersect(SEG) selects `SHAPE_LINE_CHAIN::compareOriginDistance` from the header,
whose keys use signed int differences and rounded/capped integer EuclideanNorm. The distinct
file-scope squared extended-coordinate comparator remains implemented as its own owned body;
Intersect does not select it. The Rust sort now invokes the accepted nested comparator through
the retained libstdc++ algorithm. Its fallible form stops at the first failed comparison and has
no scratch key vector or extra invocation; existing infallible clients use the same implementation.

The genuine oracle guard reproduces actual intersection generation on its private vector copy,
then runs the real std::sort invocation order with a checked nested comparator on all entries,
including incoming intersections. The singleton/empty paths make no comparisons and do not
spuriously reject a point whose subtraction would overflow if compared.

Ten deterministic requests are additive. Eight defined programs compare exactly: small rounded
ties on empty and nonempty chains, capped ties in both orders, mixed rounded ties, a vector that
crosses the introsort threshold, and singleton/empty paths. Each continues with Length and the
max-error helper after Intersect. Two new controls reach signed subtraction overflow in the
actual final comparator. Original `intersect-189` reaches the same missed undefined evaluation:
its exact request is preserved under the same identifier and moved to controls. All original
4072 program objects are unchanged; the corpus/control union now contains 4082 programs.

## Allocation type, capacity and const-return assignments (F2)

New fallible storage paths report `ShapeError::Allocation`, distinct from Undefined and Unported.
Affected protocol adapters serialize it as `resource_error / allocation failed`; it cannot be
counted as a dependency deferral or invalid input. ShapeIndexError and PolySetError preserve the
identity, selection-area copies map it to ViewError::ResourceLimit, and ArcBoundingBox/from_arc
carry ShapeResult instead of collapsing shape failures into arithmetic errors. These are minimum
error-carrier co-ports; unit notes name them and retain the original C++ body owners/domains.
The existing ReservePoints LengthError/BadAlloc API remains unchanged.

Modeled arc capacity is computed locally, storage is reserved, and only then is capacity
committed. Negative int counts passed to vector size operations are defined length/resource
failures rather than Undefined or a silent zero-sized success; signed overflow in the preceding
closest-box arithmetic remains Undefined. A failed valid reservation retains prior capacity and storage. The safe unit regression
checks the reservation boundary, capacity, point/shape/bbox state, capacity-overflow failure and a
subsequent successful growth. A temporary native-only allocator fault probe independently checks:

- valid Insert(arc, vertex 0) failure returns Allocation and preserves the complete chain/debug
  state, including modeled capacity;
- Append failure retains the bbox update that preceded allocation;
- copy-assignment shape allocation failure retains the already assigned points;
- Clipper conversion performs the const Reverse copy assignment before modifying output buffers.

The fault injector is confined to an isolated temporary native program; portable code remains
forbid(unsafe_code), without global allocator hooks or panic placeholders. The source and output
are retained with the new run evidence. This does not claim global malloc-trace identity or fix
all older accepted allocation sites; resource availability is separate from input validity.

Scratch arc-copy vectors were removed from append, reserved assignment tails and Clipper buffer
insertion: SHAPE_ARC's accepted copy constructor copies plain fields and allocates nothing.
`input = Reverse()` uses copy assignment because Reverse returns const. The three p002 Reverse
assignments and its three const Slice assignments are corrected too, retaining destination
capacity and actual member-by-member assignment/failure order. Direct initialization from the
const ConvertToPolyline value in Append is copy-elided under C++17; Insert binds the const
temporary, so neither needs an invented extra copy. Mutations made before a failed allocation
remain visible; no whole-chain rollback is invented.

## Raw source and binary bindings (F3)

The new exporter invocation scopes BOTH `core.autocrlf=false` and `core.eol=lf` to its subprocess
environment. No shared Git configuration or open-topic exporter patch is imported. The unit-local
verify_reference_export.py is wired into its live workflow before and after compilation and
retains both binding reports as artifacts. Its Windows --prepare path passes, and it rejects
the known historical CRLF archive without changing that evidence. Independent
native Windows git cat-file --batch verification compares **every one of 1269** tar entries to
its raw pinned Git blob. After extraction/build, an independent hash pass checks **every one of
1269 actual reference-tree files** again against those native blob bindings. All match byte for
byte, including both shape_line_chain.cpp and shape_line_chain.h.

| New artifact | Identity |
| --- | --- |
| KiCad pin | `4cf939778df04d2b747bb2c4714fc5014a7565c7` |
| Overlay export revision | `e5809a49d0821de6f9ddbbe168e1a15a0c991ad5` |
| Manifest SHA-256 | `e981cfc8ebdeba5e4cb367eee195d7ba5ebd8d35698419ea4fb875c32ad8d7bd` |
| Actual oracle ELF SHA-256 | `b3d701eee811793045e44c918196de4d26d600dd13d46fa6086deb7220f22d47` |
| Initial raw-build launcher SHA-256 | `b6e7bec1f63cb6270f892b283ad9e973b816b53e10a2574431348ef925226324` |
| Final replay launcher SHA-256 | `720276692f46b9fc813736044fb0952b778cd14315a7e85b7b2d23942123c899` |
| Raw AND compiled cpp SHA-256 | `35e4eb44a585ddd211a59dc8fa890bd628281ea2ea3b6a07c107cf9e067db2a8` |
| Raw AND compiled header SHA-256 | `1f4e0ebe6ba381ca02f518bef65ac7dba33a22e463d80be74d3ff88dbedd6ff5` |

This is a fresh raw-byte compilation, not a relabeling of the old ELF/manifest or its overlay
revision. Strict C++20, -O3, -DNDEBUG, -fno-fast-math and -ffp-contract=off are audited. The source
is compiled once in kimath; the adapter remains after shape_file_io in both executables.
GCC13.3/glibc2.43/wx3.2.9 with the hosted GLIBC_TUNABLES and glibc2.39 libm preload remains **local
diagnostic** evidence. Hosted GCC13/glibc2.39/wx3.2.4 reference validation is still required.

## Fresh validation

Runtime bodies at `34a1821b8b` include the corrected comparator/resource/copy and vector-count behavior. Later
changes are documentation, co-port notes and unit-local export validation. The oracle overlay and
its exact revision above are recorded separately. The final Rust replays execute that preserved genuine ELF using the final
launcher recorded above; they do not recompile or relabel it. Its C++ sources, registry, CMake and audit are
unchanged, while three new control rows were subsequently added to the external fixture. Those
389 controls are freshly executed against that binary; the export revision is not replaced with
the published head. All 29 CTests pass. All four new native reports pass verify_report with no
failures, unprocessed requests or extra replies:

| Unit | Public | Compared | Deferred | Controls verified on both binaries | Rebuilt wasm requests |
| --- | ---: | ---: | ---: | ---: | ---: |
| source p001 | 3693 | 3240 | 453 | 389 | 4082 |
| source p002 | 2193 | 2019 | 174 | 531 | 2724 |
| header p004 | 4259 | 4207 | 52 | 1550 | 5809 |
| header p005 | 4788 | 3571 | 1217 | 891 | 5679 |
| Total | 14933 | 13037 | 1896 | 3361 | 18294 |

The review's saved 15686-request stream (3686 original public cases plus 12000 extra fixed-seed
programs) was also freshly replayed against the corrected Rust and raw-source oracle: 13397 exact
results/refusals, 2289 typed deferrals, zero mismatches. That supplementary stream is not counted
as the registered corpus or embedded in the wasm probes.

The three caller request files and all their controls remain unchanged from the reviewed head.
P001 retains 407 wxOnAssert and 46 actual-owner geometry_utils deferrals, and 44 deferral-first
controls. Caller deferrals remain as enumerated in the earlier caller addendum. New native replies
are embedded in four freshly rebuilt import-free wasm probes; all 18294 replies match exactly
under Node22.22.1/V8 12.4.254.21-node.35. These are not replays of the old saved wasm artifacts.
The portable workspace build and affected fmt/clippy -D warnings/tests pass. MSRV1.85 workspace
all-targets, both locked metadata checks, unit/source validation, 74 live filters, golden policy
against accepted origin/rust, and actionlint pass. No tolerance, stand-in result or golden was used.

| Current p001 family | Compared | Deferred |
| --- | ---: | ---: |
| `ctor-ints` | 19 | 0 |
| `ctor-points` | 26 | 4 |
| `ctor-arc` | 32 | 8 |
| `ctor-clipper` | 75 | 1 |
| `to-clipper` | 78 | 0 |
| `bookkeeping` | 149 | 0 |
| `closing` | 40 | 0 |
| `convert-arc` | 62 | 0 |
| `amend-arc` | 21 | 37 |
| `split-arc` | 148 | 0 |
| `collide` | 279 | 6 |
| `tri` | 78 | 0 |
| `squared-distance` | 76 | 0 |
| `point-inside` | 83 | 0 |
| `transform` | 231 | 0 |
| `closest` | 81 | 0 |
| `closest-static` | 54 | 0 |
| `remove` | 255 | 7 |
| `remove-shape` | 116 | 0 |
| `set-point` | 67 | 0 |
| `replace` | 64 | 73 |
| `split` | 145 | 0 |
| `find` | 117 | 0 |
| `shapes` | 174 | 36 |
| `slice` | 94 | 156 |
| `append` | 110 | 27 |
| `insert` | 69 | 62 |
| `intersect` | 220 | 0 |
| `path-length` | 73 | 0 |
| `script` | 190 | 36 |
| `arc-polygonization-max` | 1 | 0 |
| `edge-collide` | 1 | 0 |
| `edge-collide-seg` | 1 | 0 |
| `edge-insert-arc-vertex` | 1 | 0 |
| `edge-empty` | 1 | 0 |
| `edge-clipper` | 1 | 0 |
| `sort-review` | 8 | 0 |

The new evidence is retained separately under the task's `slcp001-review-fixes` temporary directory:
raw/compiled bindings, manifest, provenance and compile database, ELF and launcher, four reports,
new native outputs, wasm artifacts, allocator probe/source and command logs. Owned build outputs
are removed after verification; the earlier implementation and independent-review directories are
preserved. Hosted check status and independent re-review are reported separately in the PR.
