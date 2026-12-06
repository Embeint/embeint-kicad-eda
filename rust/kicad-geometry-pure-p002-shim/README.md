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
Nondefault ROUNDRECT construction and VERTEX::updateOrder retain precise Rust
source-owner deferrals. Every owned continuation is implemented. A returning
Rust host tests the continuation without fabricating a native method. Declaration
headers do not transfer ownership of the bodies they merely declare.

`generate_cases.py` emits public fixed-seed cases and separate UB, liveness and
parser controls. `compare_controls.py` checks every control followed immediately
by clean success and saves a complete replay. Controls where a Rust source
deferral precedes later native UB have explicit expected errors and their own
accounting; they never become successful public comparisons. The wasm executable
checks the same full stream against freshly executed native Rust replies.

Initial lightweight Rust checks pass. Native and target qualification and
independent review are pending. No golden is proposed.
