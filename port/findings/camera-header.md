# Camera header value API

Unit `include.gal.3d.application.thin.replacement.p001` completes all 26
owned definitions at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`.
The implementation extends the accepted canonical `kicad-camera::camera::Camera`
and `Frustum`, shared `kicad_math::vector::Vector3<f32>` and column-major matrices.
It adds no dependencies, alternate camera state, globals or floating conversions.

| Owned definitions | Successful operations and observables | Boundary |
|---|---|---|
| GetRight, GetUp, GetDir, GetPos, GetCameraInitPos, GetCameraPos, GetLookAtPos, GetLookAtPos_T1 (8) | Typed member borrows; getter-to-member identity; arbitrary binary32 payloads copied unchanged; snapshots before and after mutations | Rust ends shared borrows before a mutable operation |
| GetFocalLen, GetFrustum, GetCurMousePosition (3) | Member borrows; real retained native references observe later assignments; initialized focal words remain available after orthographic changes; full frustum values and extreme mouse coordinates | Native focal values are not read while indeterminate; the standalone Rust getter reports a typed undefined-domain error |
| GetNear, GetFar, GetZoom, GetMinZoom, GetMaxZoom, GetProjection (6) | Exact scalar getters, signed zero and nonfinite words, all signed underlying enum values | No projection rebuild is invented by reading or assigning the enum |
| SetProjection, SetInterpolateMode, SetLookAtPos_T1 (3) | Full fixed-underlying enum domain and target vector assignment; unchanged change flag, matrices, source lookat and unrelated fields | Concrete camera interaction belongs to its separate owners |
| SetMinZoom, SetMaxZoom (2) | Assignment before zoomChanged; actual updated projection, far/near planes, basis, dimensions and focal values; no clamping added | The accepted camera source supplies all continuation bodies |
| ParametersChangedQuery, Update (2) | Repeated query preserves flag; Update recomputes stale inverse, basis and frustum even with a clear flag | Update is not substituted by a no-op or change-flag test |
| CAMERA_FRUSTUM constructor (1) | All ten vectors zero, ratio one and all other eight scalar fields zero, with no camera reset substituted | Reuses the previously recorded minimum coport |
| Virtual CAMERA destructor (1) | Actual base-pointer deletion invokes caller-derived destructor, then its member, once; populated camera sample vectors are owned and released; repeated and non-LIFO explicit deletion | Base destructor has an empty body; Rust Box<dyn CameraObject> owns concrete state and runs its real Drop and member drops |

The header declares other methods whose definitions belong to the already accepted
camera.cpp unit. It declares pure Drag/Pan methods, but supplies no body for them.
The concrete native test classes throw if any such unrelated host call occurs.
Concrete TRACK_BALL, renderer and wx host behavior retain their existing owners.
There are no UNPORTED paths in this header unit or existing deferred Rust callers
to reconnect. All original camera source cases, goldens and evidence remain intact.

Borrowed getters return the live member. Native tests additionally keep const
references to target lookat, frustum and mouse across subsequent mutations, and
compare their values after every step. Safe Rust requires ending a shared borrow
before mutation and reborrows the same canonical member afterwards. The adapter
checks member identity with pointer equality without serializing any address.
No getter returns a snapshot. Typed dynamic camera ownership is separated from
the previously accepted `VirtualCalls` callback interface; neither invents the
unported interactive implementations.

`GetFocalLen` returns an uninitialized native GLM member until a perspective
projection rebuild with both window dimensions nonzero. `SetProjection` only
assigns the enum. A same-size `SetCurWindowSize` does no rebuild, including after a
projection assignment. Orthographic updates retain a previously initialized focal
value. Snapshots use null for indeterminate focal state without calling its native
getter; four narrow undefined-domain controls explicitly attempt the illegal read
and are refused before C++ reads it. Other valid unusual sizes, fixed enum values,
signed zeros, infinities and NaNs remain observable; no broad numerical guard or
dependency deferral is added.

The separate native header adapter compiles the actual pinned header inline
bodies and links the single accepted camera-source archive. It never includes
camera.cpp again, replaces a native body or amalgamates protocol/main with the
adapter. Its closure check binds source hashes, included GLM headers, Release
strict-floating flags, unique compilations, both real final links, getter calls,
retained references and actual base-pointer destruction; negative mutations must
be rejected. The shared diagnostic native build has 459 compilation entries and
all 107 CTests pass.

The fixed-seed public corpus has 833 successful programs. Four undefined-focal
controls and 150 raw controls/followups form a complete 987-request stream with
910 exact results, 77 exact refusals and zero failures or deferrals. C++, Windows
Rust, Linux Rust and import-free wasm must agree on every identity and result.
Seven semantic API tests plus the ten accepted source tests pass on current Rust
and exact MSRV 1.85; fmt, Clippy, generator conservation, routing and planner checks
remain required. Shared CI retains 116 workflow specifications and 975 source
steps, preserving all 966 accepted steps, both fixture sets and complete-stream
wasm execution.

The initial golden is absent on accepted base
`a9a401d949c42fa0d695224dcfe69d1aaf2a38e9`. Fresh live propose/bless/strict
check must precede golden creation; no mismatch or changed old result may be
blessed. The diagnostic driver links actual production objects with extracted
glibc/libm 2.39, diagnostic wx 3.2.9 and auxiliary runtime libraries. The full shared
diagnostic build uses local glibc 2.43/wx 3.2.9. These are distinct from exact-head
hosted GCC13.3/glibc2.39/wx3.2.4 qualification. Keep the PR draft until independent
review and that hosted qualification pass; require the computed merge tree to
equal the reviewed and tested tree.
