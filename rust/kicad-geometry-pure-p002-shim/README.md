# Pure geometry headers, p002

The runner exercises the 47 owned inline definitions in the ten recorded header
ranges, using canonical math, shape, file-IO and packed-tree types. Pointer
identity is an index into request-owned vertex storage; all observed identities,
link mutations, const coordinate bits, flags, areas and sort order are retained.
See `port/findings/geometry-pure-p002-body-audit.md` for the per-header audit.

Inputs select typed points, vector directions, rounded rectangles, null shapes,
transform setters, immutable segment queries, reference shape writes or vertex
operations. Binary64 values are exact 16-digit hex strings, not JSON numbers.
Arrays have explicit host resource limits: 128 vertices, 256 segments, 64 queries
and 64 line-chain points. Identity links name a vertex in this request or null;
parent tokens name either of two real fixture parent sets or null. Metadata and
geometric integer parameters preserve their complete signed carriers.

The native adapter invokes genuine unchanged headers and source dependencies.
Nondefault ROUNDRECT construction retains its precise Rust source-owner
deferral. The vertex-set source unit now supplies VERTEX::updateOrder on the
same canonical arena with both genuine parent fixture contexts. Every owned continuation is implemented. A returning
Rust host tests the continuation without fabricating a native method. Declaration
headers do not transfer ownership of the bodies they merely declare.

`generate_cases.py` emits public fixed-seed cases and separate UB, liveness and
parser controls. `compare_controls.py` checks every control followed immediately
by clean success and saves a complete replay. Controls where a Rust source
deferral precedes later native UB have explicit expected errors and their own
accounting; they never become successful public comparisons. The wasm executable
checks the same full stream against freshly executed native Rust replies.

Clean checkpoint `c6b67da422` passes 37 genuine CTests and the 1,611-row replay:
1,397 exact public results, 186 precise public deferrals, all 14 controls and
followups, and one explicitly separate earlier-deferral control. There are zero
mismatches. Windows/Linux native Rust and import-free wasm agree; the changed
preview caller's 1,378-row native/wasm stream remains unchanged. Compact evidence
is under `validation/2026-12-06-c6b67da4/`.

Local GCC15.2/glibc2.43/wx3.2.9 is diagnostic. Target qualification and separate
review remain pending. The unit is partial and no golden is proposed.

The vertex-set source wiring retains all 1,583 original public requests and
appends four continuation cases. Current comparison is 1,510 exact public replies
and 77 actual-owner deferrals (37 distinct-NaN vector arithmetic and 40 ROUNDRECT
constructors), plus all 14 controls and followups. The null-parent update control
now refuses at the native invalid access instead of deferring before it. Historical
validation above remains frozen; see `../kicad-vertex-set-shim/AUDIT.md` for the
source/caller audit and new checkpoint evidence.
