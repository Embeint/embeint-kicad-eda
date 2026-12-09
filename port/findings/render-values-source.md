# Complete 3D rendering value definitions

Unit `3d.viewer.3d_rendering.application.pure.p001` implements all 30 recorded
bodies at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Canonical
`Vector3<f64>` and `Vector3<f32>` are reused. The already accepted glibc 2.39
binary64 backends supply asin and sincos; the new public asin facade forwards the
existing private implementation without changing it. No dependency version changes.
The original SGI permission, copyright and warranty notice is preserved in
`rust/kicad-render-values/licenses/SGI.txt`; the derived code is GPL-3.0-or-later.

| Owned definitions | Implemented branches and observable successful work | Remaining boundary |
|---|---|---|
| vzero, vset, vsub, vcopy, vcross, vlength, vscale, vnormal, vdot, vadd (10) | Caller-owned double arena; component loops versus cross-product temporaries; exact partial overlaps, lengths, scalar results and all mutated words | Valid bounded ranges; source-invalid pointers are refused before calling C++ |
| trackball, axis_to_quat, tb_project_to_sphere (3) | Zero-motion branch; sphere/hyperbola projection; both clamps; mutated axis before copy; all output aliases; actual sincos/asin and f32 constants promoted to f64 | No drag/pan/window interaction or concrete TRACK_BALL method is claimed |
| add_quats, normalize_quat, build_rotmatrix (3) | q1/q2/destination overlaps; request-owned call counter; call 98 renormalization; squared norm division exactly as source; all 16 matrix entries and float narrowing | Finite double results outside float's representable range are guarded before conversion |
| COLOR_RGBA five constructors, SFVEC4F conversion, three BlendColor overloads (9) | Default zeros, byte constructors, float-to-int before clamp, two/three/four-color averaging, alpha assignment, exact converted f32 words | Three-byte alpha stays undefined until assigned; it is never read by an observer or converter |
| IMAGE::GetWidth and GetHeight (2) | Real constructor, dimensions including unsigned-product wrap, zeroed buffer, both getters | Only minimum construction/destruction/storage coports; effects, drawing, wrapping, copying and PNG output remain with the blocked UI owner |
| ORPHANED_GL_OBJECTS constructor, destructor and Active (3) | Request-owned context, previous flag per object, automatic Rust Drop and arbitrary destruction order, nested scopes and fresh followups | Actual GL object deletion and rendering remain with their original owners |

The remaining inventoried headers contain declarations rather than owned bodies.
`test_cases.cpp` has its old test body under `#if 0`. No disabled function is
represented as successfully ported. The other unit's extraction gap, status and
image/render/interaction ownership remain unchanged. There is no owned UNPORTED
continuation and no existing Rust caller with a deferred call into this unit.

`ColorRgba::alpha` is `None` after the genuine three-byte constructor, matching
its uninitialized fourth byte. Snapshots emit null for that unknown byte and skip
conversion; assigning alpha makes the normal conversion legal. The standalone API
refuses conversion of unknown alpha. This avoids manufacturing a default or
reading an indeterminate native byte. Float colors are guarded only when their
actual binary32 product with 255 cannot be converted to int; valid out-of-color-
range values still convert and then clamp exactly like C++.

`Memory` is the host's execution arena and counter context. The source's static
quaternion counter becomes private state shared by every call in that arena.
Normalization occurs after the increment exceeds 97 and divides by the sum of
squares, without a square root. `OrphanContext` owns an `Rc<Cell<bool>>`; each
scope restores its recorded prior value on Drop, including non-LIFO destruction.
There are no global mutable variables, thread-local state, clocks or addresses in
portable results. Native requests use RunIsolated from the genuine initialized
process, so neither source static leaks across requests.

The adapter includes the complete unchanged trackball.cpp once to expose its two
TU-local helpers. Genuine color_rgba.cpp and image.cpp have unique compiled owners.
IMAGE construction is genuine, never a substituted class or modified private
access. The minimum Rust constructor/destructor/GetBuffer storage coport is recorded
with `3d.viewer.3d_rendering.application.ui.p001`. Its u32 product wraps before
allocation and the buffer is zeroed. The library checks a 4 MiB storage budget;
the runner's 4,096-pixel budget bounds complete byte snapshots. Empty and wrapped-
product dimensions remain observable without inventing valid pixel accesses.

GCC's SSE2 destinations are explicitly preserved where inlining changes NaN
selection: the standalone axis routine, its copied/overlapping output and retained
original X product, packed cross products, scalar/packed quaternion sums, matrix
XY products, the inlined Y-first length/quaternion reductions and trackball's
Y-first sphere projections and Z-first displacement reduction. Default IEEE
rounding with gradual underflow is required, as for the shared math backends.
No tolerance, NaN canonicalization or changed comparison is used.

The public corpus has 2,224 successes. Thirteen separate source-undefined
controls cover nonfinite/out-of-int-range color conversion and finite double-to-
float overflow. Raw envelope/shape/limit/alias controls and fresh scope followups
add 166 rows, including literal integer -0. Fresh complete replay contains 2,403
requests: 2,308 exact results, 95 exact refusals, zero failures and zero deferrals.
Genuine C++, Windows release Rust, Linux Rust and import-free wasm agree exactly.
Eight semantic API tests pass on current Rust and exact MSRV 1.85; formatting,
Clippy, generator conservation, planner and batch checks pass.

An additional fixed-seed 10,000-request boundary sweep agrees with the actual
production objects: 9,953 results and 47 precise finite matrix-narrowing refusals.
Programs exercise nonfinite payloads of both signs, subnormals, overlapping pointers
and the normalization counter boundary. All 105 native diagnostic CTests pass.
The audit binds 1,524 pinned files and 458 compilation entries; the new closure
check rejects 21 mutations and binds 269 included GLM headers. Shared CI retains
115 workflow specifications and 966 source steps, including every comparison,
input control and complete-stream wasm replay.

The golden is new on accepted base `9f6df16018ad4ed93360aa4ffdf28d6238028944`.
Fresh live propose/bless/strict check compares all 2,224 native/Rust results before
creating the initial evidence; no mismatch is blessed and no previous golden,
case or evidence is edited. The diagnostic driver links the full CMake production
objects separately and uses actual extracted glibc/libm 2.39. Its wx 3.2.9 and
auxiliary libraries remain diagnostic. The shared diagnostic build uses local
glibc 2.43/wx 3.2.9. Neither replaces independent review and final published-head
GCC13.3/glibc2.39/wx3.2.4 hosted qualification. Keep the draft until both gates pass.

The first immutable initial-evidence reason records the original 139 raw controls
and 2,376-row replay. Before publication, 27 further raw rows add correctly shaped
pointer-range failures and followups plus a successful maximum slot 31. They
preserve every original program and the entire public golden. The final 166 raw
rows and 2,403-request replay supersede those diagnostic control counts; the
initial golden evidence and earlier replay remain unchanged.
