# Geometry-utils nested compound construction guard

Independent review of PR177 at `dc8954881cc7e797f77574de8a59bea2f38d5b0a`
found that a nested compound containing a null child reached genuine
`SHAPE_COMPOUND::AddShape` before the hit-test guard. That inline source body
flattens compounds by dereferencing every child for `Clone`; a directly stored
null child is legal, while dereferencing it during flattening is undefined.
The frozen native child failed with signal 11; Rust correctly refused the input.

The adapter now inspects a constructed compound's child list immediately before
the genuine flattening call and refuses only a reached null-dereference path.
Direct null storage, empty nested compounds and non-null nested compounds retain
their original genuine `AddShape` call. No reference or portable body changes.

Three new refusal controls cover a null child, a valid child before the null,
and a deeper nested null. Each is followed by a successful arc-count request.
Three appended public cases preserve defined direct-null and nested behavior.
The original 8,142 public requests, 131 controls and all nine long diagnostics
remain exact byte prefixes. Compiled CTest probes independently exercise the
same distinctions and process continuations.

Correction validation at clean `84c4c15a7f49431daf6a5be8dda38b914e937ea3`
passes all 39 CTests and all 8,431 native/wasm rows: 6,924 exact non-deferred
replies, 1,507 explicit dependency deferrals and zero failures. All original
8,422 replies are unchanged. An additional 400 construction probes agree
(349 results / 51 refusals). See
`rust/kicad-geometry-utils-shim/validation/2026-12-07-84c4c15a`.
Fresh independent recheck and final-head target qualification remain pending. The original
review, reduced requests/replies and frozen source/binary evidence remain
untouched under `geometry-utils177-review-dc895488` and
`geometry-utils-p001-native-20261207`.
