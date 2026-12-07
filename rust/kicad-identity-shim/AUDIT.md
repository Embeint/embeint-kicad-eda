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

## Clean checkpoint validation

Compiled head `34124ae618b1a7fac654371e1f924fd61b3c4385`, tree
`dd3df6fb40c1c563588e6a94121a9b8bfe306c2a`, passed the genuine audited native
build and all 42 CTests. The new closure test includes eight negative mutations;
both executable graphs retain exactly one accepted KIID source owner. Native
Windows Git independently verifies all 1,297 pinned raw blobs and 305 overlay
blobs. There are 380 compilation entries, not a claim of 380 distinct objects.
Embedded provenance equals the sidecar and binds the clean compiled checkpoint.

All 1,731 public programs compare exactly: 689 scores and 1,042 reconciliations,
zero deferrals, failures or unprocessed requests. They observe 598 direct and
557 similarity matches, 3,379 A-only and 3,136 B-only paths, and 180/191 duplicate
paths respectively. The 102 controls plus 102 immediate followups yield 84
precise refusals and 120 successes. All 1,935 C++/Windows Rust/Linux Rust/import-
free wasm replies agree; Windows/Linux Rust output is also byte-identical.
Boundary coverage includes int32 extremes, int64 normalization/end arithmetic,
zero/negative/positive tolerances, repeated properties, same-ID/different-type
descriptors, path length/byte ordering, duplicate encounter order, greedy ties,
NaN/infinite/negative thresholds, config updates, all byte values and raw wide
characters. Unreachable undefined box arithmetic remains legal stored input.

Windows current Rust and exact MSRV 1.85.0 pass all 58 scoped tests (53 core,
five diff), fmt, clippy with warnings denied and portable core/diff wasm checks.
Linux Rust build/tests/clippy, strict comparison and controls finish with a
directly captured Bash exit 0. The generated corpus, 15 planner, 19 transport,
16 trigger, 16 policy, two source-export tests, all 47 filters, actionlint,
unit/source accounting and golden policy checks pass. Runtime wasm uses Node
22.22.1/V8 12.4.254.21-node.35 with no imports.

Compact bindings and comparison reports are in
`validation/2026-12-07-34124ae6/`. The dedicated native root and its immutable
`evidence-3412` directory preserve both executables, compile/link commands,
provenance, 42-test log, requests/replies, controls, Rust executable/log/exit
receipt, wasm and 146 actual ldd dependency hashes. This records startup library
bindings, not a complete lazy-module trace. The full archive is
`C:/Users/KarlVonRichter/AppData/Local/Temp/identity-next/native-artifacts-3412.tar.gz`,
SHA256 `32d20c3ff79ead3b0612e974b22ee5ea55312098f6ad3be0f4f012d2e52000eb`.
ELF SHA256 is
`9019966fbd31a34064e2413a52f60011c2a51b2a8c2dcdfa73e04d6455f7076d`.

Status remains partial without a golden. Actual local GCC15.2/glibc2.43/wx3.2.9
is diagnostic; exact-head GCC13.3/glibc2.39/wx3.2.4 CI and separate independent
review remain required. Standard allocation/node traces and other FP/runtime
environments are not qualified. The final evidence-only commit must preserve
every compiled source, adapter, corpus and build/workflow input unchanged.
