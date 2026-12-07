<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Document identity reconciliation

Unit `common.diff_merge.application.thin.replacement.p001` owns all five
definitions in pinned `common/diff_merge/identity_reconciler.cpp` at
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. All bodies and continuations are
implemented in `kicad_diff::identity`; no owned body or dependency call is deferred.

| Definition | Portable behavior and observable checks | Remaining qualification |
| --- | --- | --- |
| positionsEqual | Exact vector equality at tolerance zero, otherwise widen both int32 components before subtraction/abs; inclusive uint32 tolerance, full coordinate extremes | None in defined domain |
| bboxesEqual | Canonical Box2I::equals normalizes copies at tolerance zero; positive tolerance checks raw origins first, then narrowed ends only when origins match | Undefined signed int64 arithmetic precisely refused |
| keyPropOverlap | Zero when either list is empty; each A pair counts if any exact B pair exists; divide by max list length, no deduplication | Standard allocation traces |
| ScoreSimilarity | Cross-type early zero, then position 0.40, bbox 0.20, overlap*0.40 in source order; exact binary64 score bits | Other FP environments |
| Reconcile | First-seen indexing; duplicate vectors in first-repeat encounter order; optional duplicate-key erasure; direct ID matches regardless of properties; type-bucketed fallback; score-desc/input-A-index/input-B-index greedy ordering; copied sorted forward/inverse maps and unmatched sets | Standard map/node/allocator identity traces |

The source describes overlap as symmetric and ties as preferring closest position.
Its body counts repeated A properties without deduplicating, and ties use original
input indices. This port preserves those actual defined observations, including
their differences from those descriptions; no result is corrected or exempted.
Similarity scores are finite nonnegative weighted counts. The comparator's
total_cmp is therefore equivalent to the source's score comparison; threshold
NaNs never become candidate scores. Negative/infinite/NaN thresholds remain legal
stored configuration values, with native comparison behavior.

## Canonical models and coordinated minimum co-ports

Accepted `Vector2I`, `Vector2L`, `Box2I` and raw wchar32 `WxString` are reused.
Three actual owner records change notes only; all other fields/statuses remain:

- `include.diff_merge.application.pure.p001`: ITEM_DESCRIPTOR, RECONCILIATION,
  CONFIG and the default/config constructor/GetConfig/SetConfig subset as
  `kicad_diff::identity` types. Results own copied IDs independent of source
  descriptors and configuration. Their ordered containers use fallibly reserved
  sorted vectors instead of standard-library nodes.
- `include.application.pure.p004`: minimum canonical `kicad_core::kiid::{Kiid,
  KiidPath}` byte values, equality, UUID-byte order, empty path and path ordering.
  KIID_PATH compares length first, then UUID values, not ordinary Vec lexical order.
  The existing LSEQ co-port is untouched.
- `common.application.ui.p024`: deterministic KIID FromBytes/AsBytes subset and
  only its internal legal nil construction. The existing locked MIT/Apache-2.0
  UUID 1.18.1 crate supplies byte-value storage with default features disabled.
  No new library version, RNG, string/timestamp/hash/global-mode implementation
  or qualification is introduced. Existing AnyValue UUID byte payloads are
  transport values, not a second canonical KIID class; they are unchanged.

The genuine native `common/kiid.cpp` remains compiled exactly once by the accepted
properties-reference archive. The adapter calls real KIID::FromBytes/AsBytes and
constructs actual ITEM_DESCRIPTOR, BOX2I and wxString objects. No UUID normalization,
random replacement, document stand-in, fake header/constructor or open topic
import is used. The reconciler is a descriptor API; no source branch dispatches
on an EDA_ITEM subclass or needs a live document object.

## Defined arithmetic and protocol domain

Native arithmetic checks inspect raw box fields with overflow-safe operations.
They do not call Normalize/GetEnd or generate assertions. At tolerance zero,
only negative-size normalization arithmetic needs checking; large positive
sizes need no endpoint evaluation. At positive tolerance, endpoints are checked
only after raw origins compare within tolerance. A type mismatch skips all box
math. The Reconcile precheck mirrors only reachability of scoring calls: first
entries, duplicate erasure, direct matches and type buckets. It produces no
reference result. Disabled similarity, direct IDs, excluded/ignored duplicates,
empty counterparts and unrelated types leave unused box fields observable as
legal stores. Infinite/NaN thresholds still require scoring before filtering.
Every reported score/map/set comes from the unchanged genuine source call.

The portable body naturally propagates canonical geometry arithmetic errors.
No int32-narrowing range guard is added: the recorded Linux generic cast keeps
its low bits. Only undefined int64 negation/addition/subtraction is refused.
No tolerance is relaxed and no request is dropped.

Protocol inputs use raw 16-byte UUIDs, signed wchar32 units, byte property values,
int32 positions, raw optional box origin/int64 size fields and hexadecimal double
configuration bits. Integer `-0` is valid at every integer position; floating
spellings are refused there. Bounds are 256 descriptors per side, 64 UUIDs/path,
128 properties/item, 1,024 units/string, 4,096 bytes/value, 16 config updates;
aggregate limits are 4,096 properties and 2^20 units/bytes. These are declared
harness bounds, not undefined C++ domains. Portable algorithm allocations reserve
fallibly; its state has no clocks, I/O, mutable globals or unsafe code.

The native archive contains only the unchanged reconciler source. Both final
executables contain the real adapter and source archive; eight missing/duplicate/
wrong-link mutations also verify the accepted unique KIID compilation owner.
No existing Rust UNPORTED caller names the new reconciler or UUID byte/path API.

Clean native/portable/wasm comparison, source bindings and exact validation counts
will follow. Target GCC13.3/glibc2.39/wx3.2.4 CI and separate independent review
remain required. No golden or completed target qualification is claimed.
