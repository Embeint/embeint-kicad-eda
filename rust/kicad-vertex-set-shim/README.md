# Vertex set source

All 14 definitions in pinned `libs/kimath/src/geometry/vertex_set.cpp` are implemented on the canonical `kicad-math::vertex_set` types. Source bodies live in `vertex_set_source`; one arena owns parents, stable vertex IDs and each parent's allocation order.

The JSONL fixture supplies up to four parent sets, 128 initial vertices and 64 source-operation steps. Parent boxes have int32 origins, full int64 dimensions, or null for the genuine default-invalid box. Each result records the returned value, complete vertex identities/links/bits/cache flags and parent-owned storage/reflex snapshots. Binary64 fields use 16-digit hex strings. User tokens span uint64 or null. Input identity tokens must name existing objects.

Operations cover bbox assignment, Morton code, insertion/list creation, split/order, triangle area, reflex rebuilding, equality/outline/inside/ear predicates and the newly available header update continuation. The native adapter calls unchanged source methods; independent preflight guards never supply results. See [body audit](AUDIT.md) and [checkpoint evidence](validation/2026-12-07-10cca4d4/README.md).

Local results: 2,773 successful public operations plus 34 refusal/success pairs, all 2,841 exact C++/Rust/wasm replies; 43 CTests pass, including exhaustive comparator-domain and 4,033-node growth regressions. The retained header caller has 1,510 exact public replies and 77 unrelated actual-owner deferrals. All 109 prior vertex-source deferrals resolve. Target-runtime CI and separate review remain pending, so the unit stays partial without a golden.

The independent-review performance finding in native NaN preflight is corrected
by z/coordinate grouping. The reported complete request takes approximately
1.2 seconds after the fix, compared with 92.7 seconds before it. All 2,298 added
small/grown comparisons agree with Rust; original reply bytes and portable inputs
are unchanged. [Correction evidence](validation/2026-12-07-625a7b08/README.md).
Corrected-head independent recheck and target CI remain pending.
