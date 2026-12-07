# Vertex set source audit

Unit `libs.kimath.src.geometry.vertex_set.application.pure.p001` owns all 14 definitions in unchanged pinned `libs/kimath/src/geometry/vertex_set.cpp` (pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`). Canonical types remain in `kicad-math::vertex_set`; source methods are in `vertex_set_source`. No owned method or continuation returns `Unported`.

| Upstream operation | Implemented branches and observable checks | Remaining boundary |
| --- | --- | --- |
| `SetBoundingBox`, `zOrder` | Full signed 64-bit extents and default-invalid box state; ordered clamp; reached NaN-to-uint refusal; Morton masks; cached order skips parent access | None in owned bodies; target compiler/runtime gate pending |
| `createList` | Both winding orders, strict squared-distance simplification, optional existing tail, duplicate removal including detached singleton; owned deque identities and all links | Plain-point line-chain member fixture; does not qualify unrelated arc construction |
| `insertVertex` | Null tail self-links; non-null live link writes and parent/user identity; persistent allocation order | Allocation failure is a typed resource error |
| `area` | Exact subtraction/multiplication order and returned binary64 bits; multiple quiet/signalling NaNs, infinities, tiny/huge values | Native disassembly and full exact replay required |
| `buildReflexIndex` | Clear before walk; collinear reflex membership; cached z; GNU sort ties; valid flag only after success; copied index coordinates | Cycles refused by finite graph proof |
| `same_point` | Null short circuit, coordinate equality, NaN inequality | None |
| `getNextOutlineVertex`, `getPrevOutlineVertex` | Both fracture directions, horizontal edge checks, matching-neighbor tests and fallback pointers | Only reached null dereferences refused |
| `locallyInside`, `middleInside` | Convex/concave inequalities, outline navigation, edge crossing and complete ring traversal | Cycles refused separately from undefined operations |
| `split` | a2 truncates coordinates while b2 retains doubles; a user/parent copied to both; sequential alias-sensitive writes; full-range cast boundary and allocation prefix | No parent lifetime/destruction API outside a request |
| `updateOrder` | Nonzero cached z bypasses missing parent; zero z calls genuine parent mapping | Header `updateList` now calls this implementation |
| `isEar` | Matching-user walks in source order; concavity shortcut; cached blocker; nested ordered min/max; exact Morton range; indexed and linked scans; dead/stale copied entries; blocker writes | `lower_bound` checks only partitioning for the current key; source does not require globally sorted fixtures |

One arena owns parents and vertices for a shared request lifetime. Parents record stable vertex IDs in native deque allocation order. Initial standalone header fixtures have no parent-owned entries. Native adapter objects are genuine derived `VERTEX_SET` objects, genuine `VERTEX` objects and genuine `SHAPE_LINE_CHAIN` objects. Opaque user tokens use a request-owned address table, including zero and UINT64_MAX; pointers are never dereferenced as user data.

The native preflight runs on a separate genuine request graph, checking only reached invalid accesses/casts, comparator-domain or lower-bound preconditions and proven nontermination. Replies come from a second graph executing the actual unchanged source methods. Preflight values do not become replies. Both executable links preserve all accepted adapter order and append one source adapter archive; `vertex_set.cpp` remains compiled exactly once in `kimath`. Closure checks mutate missing/duplicate source/adapter/link bindings.

The source generator preserves strict JSONL, fixed seeds and separate refusal/followup streams. The header public corpus retains its original 1,583 requests and appends four continuation-specific cases. Its original 14 control requests and successful followups are retained. The null-parent update control changes only its expected Rust result from early `Unported(VERTEX::updateOrder)` to the same reached `invalid_input` refusal as native. The old control metadata blob is not claimed byte-identical. Header-owned distinct-NaN vector arithmetic and ROUNDRECT source-constructor deferrals remain owned elsewhere.

Local GCC 15.2 / glibc 2.43 / wx 3.2.9 is diagnostic. Hosted GCC 13.3 / glibc 2.39 / wx 3.2.4 qualification and independent review remain required. No golden is generated before exact qualification.


Independent review found no owned-source mismatch and one P2 in the adapter:
NaN comparator validation scanned every triple, including source-grown lists.
The corrected guard groups by z and finite x and validates only the NaN-connected
equivalence classes. It takes O(n log n) time/O(n) space. A new independent
triple-relation CTest covers 2,296 small domains and both 4,033-vertex z_sort and
update_list requests, without excluding defined inputs or changing timeouts.
See [correction evidence](validation/2026-12-07-625a7b08/README.md).
