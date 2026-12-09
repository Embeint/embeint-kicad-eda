# Camera adapter compilation correction

Hosted run [48395218356](https://github.com/Embeint/embeint-kicad-eda/actions/runs/48395218356),
head `cc0085e8f8bd14fec9e5f7b12f09d717ffbab13c`, reached the complete camera
comparison and found 906 mismatches among 3,831 public requests. The compiler
was GCC 13.3.0-6ubuntu2~24.04.1, with glibc 2.39 and wx 3.2.4. Artifact
`16333301167` has ZIP SHA256
`33e006469646083ca1b4551e871952719452ffe9af405decf3bb3feed497971b`.
All mismatches are retained in that original report, with both complete replies.

The previous diagnostic probe amalgamated the camera adapter, protocol and driver
into one translation unit. Its additional context changed GCC inlining and SSE2
operand destinations. The production build compiles `camera_source.cpp` separately.
This is a diagnostic harness error, not a reference defect or an allowed deferral.
The original native source and production adapter are unchanged.

In the separately compiled adapter, the constant up-axis matrix product is
inlined while the other basis products call GLM's generic operator. Its X partial
sum has the opposite addition destination, its X normalization uses the reciprocal
as multiplication destination, and its Y/Z products omit the constant multiply by
one. Near-top Y and far-top Z also use the half-up vector as addition destination.
`matrix::up_basis` and the two corner sums now preserve these actual instructions.
The correction preserves all nonfinite sign/payload bits; no comparison is weakened.

A diagnostic driver linked to the actual separately compiled production object,
using target glibc/libm 2.39, reproduces every one of the 3,831 saved hosted oracle
replies exactly. Its wx 3.2.9 headers/runtime remain diagnostic. Source bindings,
object and executable hashes, runtime-library hashes, assembly, the original
hosted report and a complete hosted-to-replay comparison are retained externally
under `camera-source-20261210/compiled-adapter-correction` and
`camera-source-20261210/hosted-48395218356`. New-head hosted qualification remains
required; this diagnostic replay does not establish wx 3.2.4 qualification.

All original 3,831 input lines, IDs and order remain a byte prefix. Sixteen reduced
nonfinite regressions are appended, covering both projections, negative-zero zoom,
nonfinite initial distances, integer rays and floating rays. A semantic API test
checks the up basis and all four affected corner components against hosted case
`camera-00733`. The corpus contains 3,847 successes plus five separately retained
assertion controls and 176 raw controls/followups. Fresh native, Windows/Linux Rust
and import-free wasm agree on all 4,028 replies: 3,936 results, 92 exact refusals,
zero failures and zero deferrals. Ten API tests pass on current Rust and MSRV 1.85;
formatting, Clippy and generator checks pass.

The new live propose/bless/strict-check correction artifact records exactly the
906 corrected prior golden replies and 16 additions. Every corrected prior reply
matches the saved genuine hosted oracle reply; the other 2,925 are unchanged.
The three previous evidence artifacts and all prior scratch replays remain
immutable. A separate new accepted-base artifact records the direct absent-golden
to-final delta on `70283b387975ba58ffe933c1e1c039026ab01ca9`, produced by fresh live
comparison in a disposable root; its golden must equal the final golden exactly.
These new artifacts supersede the earlier diagnostic golden values explicitly;
no reference/Rust mismatch is blessed.
