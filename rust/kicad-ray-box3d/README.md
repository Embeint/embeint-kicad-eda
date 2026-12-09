# 3D ray–box source port

This crate owns all four definitions in
`3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`: both ray-slope `BBOX_3D::Intersect`
overloads and its `Min`/`Max` reference accessors. `green` applies to those four
definitions and the stated reference profile. It does not mark other bounding-box,
ray construction, triangle or viewer definitions complete.

| Owned source definition | Portable implementation | Observable coverage |
| --- | --- | --- |
| `Min() const` | `BoundingBox::min`, borrowed canonical vector | Every component's exact bits; stable and distinct min/max storage |
| `Max() const` | `BoundingBox::max`, borrowed canonical vector | Same, including equal vectors, inverted bounds and every IEEE category |
| `Intersect(const RAY&) const` | `BoundingBox::intersect` | All 26 classes, all 174 ordered guard witnesses, arbitrary initialized state and unknown fixed-int enum values |
| `Intersect(const RAY&,float*) const` | `BoundingBox::intersect_distance` | Same guard sequence; all 54 distance expressions in their source order; strict greater-than selections, retained outputs, defined null rejections and precise null-write refusals |

`generate_ray_box3d.py` reads raw pinned Git source, checks both complete ordered
guard sequences agree, and generates only the concrete branch table. It rejects
an unfamiliar source shape, incomplete enum/case set, reordered/unparsed output
statements or changed operator structure. The native oracle compiles both complete
unchanged `bbox_3d.cpp` and `bbox_3d_ray.cpp` exactly once; it does not execute the
generated Rust table or a replacement native algorithm.

The source credits the public-domain work “Fast Ray / Axis-Aligned Bounding Box
Overlap Tests using Ray Slopes” by Martin Eisemann, Thorsten Grosch, Stefan Müller
and Marcus Magnor. This port retains KiCad's copyright and GPLv3-or-later terms.

## Canonical types and construction boundary

`Vec3` aliases the accepted `kicad_math::vector::Vector3<f32>` storage. Only its
scalar fields, ordinary construction/copy and borrow semantics are used; there
is no duplicate vector type or claim to have implemented GLM's other operations.
`Ray` retains every public `RAY` field, including the unused direction, ID and
negative flags. `Classification(i32)` represents its fixed-int scoped enum,
including unknown values that both source overloads reject without a write.

`BoundingBox::from_fixture` explicitly installs initial min/max state. It is not
the source constructor. Production constructors/other box methods remain with
`3d.viewer.3d_rendering.raytracing.shapes3d.application.ui.p001`; `RAY::Init`
and its other bodies remain with
`3d.viewer.3d_rendering.raytracing.application.pure.p001`. Minimal type co-ports are
recorded in those units and the original 3D API declaration unit; their statuses
and function ownership remain unchanged.

The oracle constructs a genuine `BBOX_3D` through its real point constructor.
Its returned const references refer to mutable subobjects of a nonconst object;
the fixture can therefore legally write their actual min/max values through
`const_cast`. No private class declaration, fake constructor or private-access
macro is used. A genuine public `RAY` aggregate is value-initialized before every
field is supplied. Fixtures may contain inconsistent precomputed values as well
as ordinary coherent rays: the owned source methods impose no extra validation.
No fabricated `RAY::Init` success is claimed.

The existing native GLM dependency is supplied by the GPL-compatible `libglm-dev`
headers. Every oracle producer/consumer installs it through the shared runtime
setup script. The portable crate reuses the repository's existing math crate;
no new third-party Rust dependency or general math implementation is introduced.

## Exact arithmetic and defined domain

Scalar calculations keep their source binary32 operation order, without FMA or
reassociation. Distance subtraction/multiplication explicitly retain the selected
x86 SSE2 NaN sign/payload, quiet signaling NaNs and produce negative indefinite
NaNs for invalid arithmetic. The reference is the repository's default
round-to-nearest/no-FTZ/DAZ GCC13.3 SSE2 profile. Other FP modes, trap flags and
compilers need their own qualification.

Every IEEE binary32 input pattern is admitted, including subnormals, signed zero,
infinities and distinct quiet/signaling NaNs. Bounds are not normalized; negative
entry distances are not clamped. The first distance is stored before subsequent
strict comparisons, so a first NaN remains while later NaNs do not replace it.
On rejection, even signaling-NaN output bits remain untouched.

A null output pointer is defined when the ray is rejected before a write. It is
refused only when a matched source branch would dereference it. The native guard
uses the genuine no-output overload, whose identical complete ordered checks are
verified from pinned source; a safely rejected null pointer is then passed to the
genuine distance overload. No valid non-null or defined null call is dropped.
The canonical API uses `Option<&mut f32>` and reports only that undefined write.
Other unavailable source methods are outside these owned calls, not hidden behind
a successful default answer.

An output pointer can also legally name any of the 27 float members in the
mutable actual box or ray. `intersect_distance_aliased` takes a typed `Field`
location and mutable state; it reads the live input fields again after each source
write. It preserves changes to subsequent distance expressions and observations
without unsafe or overlapping Rust references. For example, writing the first
entry distance into `ray.inverse.y` can change the second entry distance. The
genuine native adapter passes the actual member's address to the source method.
There are 3,510 class/field/IEEE alias cases and 300 multi-call alias sequences.
Writes through float pointers into integer fields would be undefined C++ and are
not represented as float locations.

The adapter accepts at most 256 operations per request. Binary32 values are exact
eight-digit lowercase hexadecimal words. Full box/ray observations preserve every
field. Public cases include 174 guard witnesses and all 26 classes, while 26
dedicated controls exercise the undefined null writes. Malformed controls always
retain a genuine successful intersection followup.

## Evidence and remaining gates

The 19,779 public programs, 26 undefined-write controls and 58 raw controls/followups
form 19,863 requests: 19,810 exact protocol results and 53 exact refusals, zero
mismatches or deferrals in diagnostic native C++, Windows/Linux Rust and import-free
wasm. Eight semantic Rust tests, all generators, formatting, Clippy with warnings
denied, current/MSRV 1.85 and wasm builds pass. Protocol results include both ray
hits and genuine geometric rejections; they are not all successful hits.

Diagnostic GCC13/glibc2.43/wx3.2.9 results remain distinct from hosted
GCC13.3/glibc2.39/wx3.2.4 qualification. The raw-Git build at
`583e53a3dd0eacf1b6f393458f2a4f9b83db4a47` passes all 97 CTests and 22
source-closure mutations. Separate review matched another 1,040 mutable programs
with 46,800 operations and found no remaining implementation or scope objections.
Those inputs also pass fresh Linux Rust and import-free wasm: the complete stream
has 20,903 requests, 20,850 exact protocol results and 53 exact refusals.

The review's generator fail-closed finding is corrected: the source preamble,
function/switch prologues, inter-case gaps, default handling and epilogues must
match the parsed shape exactly. Ten source-mutation negatives include all three
independently reduced valid-C++ changes. Generated tables and every executable
input remain unchanged. Exact published-head hosted CI remains the merge gate.

Hosted run `48274776744` subsequently passed all 97 CTests and all 19,779 live
comparisons, then stopped because the green unit's initial golden was absent.
That initial golden and immutable per-case evidence now exist. Fresh genuine
`propose`/`bless`/strict `check` runs pass, and every golden byte matches the
recovered hosted native replies. The evidence honestly identifies its local
blessing and separately verified target comparison. No existing result, case,
status or gate is relaxed; the complete final-head hosted run remains required.
