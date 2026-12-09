# Ray–box source bucket and exact null-output domain

Owned unit: `3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001`.
All four recorded definitions are ported. The canonical API, complete operation
audit, type co-ports, arithmetic profile and construction boundary are documented
in `rust/kicad-ray-box3d/README.md`.

The native oracle compiles the complete unchanged pinned `bbox_3d.cpp` and
`bbox_3d_ray.cpp` once each. Genuine point construction precedes explicit fixture
state writes through the public bound references of that mutable object. This is
not a fabricated constructor, private class or substituted source reply. Full
value-initialized public `RAY` state includes every unused field too. Its source
`Init` body remains owned and unimplemented in the ray unit. Canonical component
storage reuses `kicad_math::vector::Vector3<f32>`.

Both intersection overloads have identical ordered checks for all 26 source
classifications. Each distance branch writes before returning true; each rejected
branch returns before a write. Consequently only a matched branch with a null
distance pointer is undefined. The genuine bool overload provides a precise
native preflight; defined null rejections still call the actual distance overload
with that null pointer. Dedicated controls refuse all 26 write paths, while 174
guard witnesses exercise defined null rejection and signaling-NaN retention.

The parameter audit also preserves all legal aliases of the output float into
the actual box/ray's 27 float members. The safe Rust API accepts a typed mutable
location, applies each write immediately, and re-reads input fields for the later
source expressions. The native adapter passes the corresponding genuine member
address. Appended cases cover 3,510 class/field/IEEE combinations and 300 multi-call
sequences without changing any earlier public program. Integer members are not
float locations; writing through an incompatible float pointer would be undefined.

No numeric pattern, invalid enum value representable by its fixed int, inverted
bounds or inconsistent-but-initialized ray state is excluded. Source arithmetic
and output order remain exact; negative distances and NaNs are not improved.
Native GLM headers are a GPL-compatible existing source dependency, installed for
every producer/consumer. No new Rust math dependency beyond the existing canonical
math crate is added.

External diagnostic evidence is retained at
`D:/agent-port-scratch/ray-box3d-20261209/`. The 19,863-request complete stream
contains 19,779 public programs, 26 precise undefined controls and 58 raw
controls/followups. Diagnostic native C++, Windows/Linux Rust and import-free wasm
agree on 19,810 protocol results and 53 exact refusals, with no deferrals or
mismatches. These counts do not claim production construction/other viewer methods
or replace raw-export, separate-review and exact target-runtime qualification.

The raw-Git source build at `583e53a3dd0eacf1b6f393458f2a4f9b83db4a47`
passes all 97 CTests, including 22 ray-box closure mutations. Independent review
compared 1,040 further mutable programs/46,800 operations with no runtime mismatch
or remaining scope objection. The complete 20,903-request stream also passes
fresh Linux Rust and import-free wasm (20,850 protocol results, 53 exact refusals).

The review found a fail-closed generator defect: although complete case bodies
were checked, unexpected source prologues and fallthrough/default code could be
ignored. It reproduced three valid-C++ source changes accepted by the frozen
generator: changed unknown-enum returns, an early ray-ID rejection, and an output
write before the distance switch. The correction checks the exact complete source
shape surrounding every parsed case. All three reduced reproductions and seven
other structural negatives now reject; the generated table is byte-identical.
This was a validation defect, not a reproduced current source-body mismatch. The
final correction changes no executable Rust/native input or public program.

Hosted run `48274776744` passed all 97 native CTests and compared every one of
the 19,779 public cases exactly on GCC13.3/glibc2.39/wx3.2.4. Its sole reported
failure was the missing initial golden required by this green unit. The complete
failed-check report retains all successful native replies. Their identities,
order, input hash, output hash, executable identities, clean raw-source tree and
target provenance were verified independently of the missing-golden verdict.

The initial snapshot is now created through fresh genuine `propose`, `bless` and
strict `check` runs. All 19,779 new lines are byte-identical to that hosted native
stream; every old value is absent, with no changed result blessed. Immutable
per-case evidence records the actual diagnostic blessing and explicitly cites
its separately verified hosted counterpart. It does not claim a hosted blessing.
The unit remains green, and the strict golden and complete hosted gates are
unchanged. Remaining cross-unit, control and wasm qualification must finish on
the final published head.
