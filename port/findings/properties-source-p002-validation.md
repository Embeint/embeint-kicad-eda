# Property source validation checkpoint, 2026-12-05

Implementation commit: `73316fc24c25a4eefbbe46579e7e7a85548657cd`.
Tested tree: `8a35bdf97edefd77553d5dd78556aacd5e4ae153`.
Accepted starting base: `1b978f35ff2ab348a979addeb03dfd33517fb099`.
Source pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.
The final raw-Git source manifest records that implementation commit and
`overlay_dirty_at_export = false`; all 1,282 exported files were checked against raw
Git blobs. This documentation/evidence checkpoint changes no implementation input.

## Exact comparison results

| Corpus | Cases | Exact | Deferred | Failed |
| --- | ---: | ---: | ---: | ---: |
| common.properties.application.ui.p002 | 10,001 | 9,903 | 98 | 0 |
| include.properties.application.ui.p002, original unchanged requests | 3,021 | 2,235 | 786 | 0 |
| include.properties.application.ui.p001, original unchanged requests | 2,136 | 1,901 | 235 | 0 |

The original p002 header corpus exposes 95 additional exact results (previously
2,140); p001 exposes 17 additional exact results (previously 1,884). There is no
remaining deferral to this source unit. Its 98 deferred requests name the accepted
wx library locale/parsing/formatting host owner, `include.properties.application.ui.p001`.
No defined case was excluded, no mismatch blessed and no golden changed.

- All **30 CTests** pass, including both genuine drivers, source/archive/flags audits,
  the property bootstrap and registry baseline tests. The new structural audit has
  five successful/negative controls; the existing IEC fixture remains complete.
- Source **22 controls** (18 undefined, four malformed), original p002 **388**, original
  p001 **172**, and bootstrap **eight** controls are refused identically by both programs.
- All **eight bootstrap cases** compare exactly with the separate genuine foundation
  executable. The shared singleton is never reset to make that constructor test pass.
- The baseline probe replays **5,758 requests** unchanged with/without isolated
  registration. All **20 leak controls** detect deliberate unisolated registration.
- The final import-free wasm module replays **10,039 source/control/bootstrap requests**
  exactly against freshly executed native Rust replies, including precise deferrals.
  Node 22.22.1 / V8 12.4.254.21-node.35; no wasm imports.
- Scoped fmt, clippy `-D warnings`, library/shim tests and original/additive corpus
  tests pass on Windows; all scoped tests also pass on Linux. Rust 1.85.0 locked
  metadata/portable check and 1.99.1 wasm portable check pass.
- All three deterministic generators pass `--check` on Windows and Linux. Unit/source
  accounting, golden-change policy and its 16 tests pass. Shared artifact transport
  has 14 passing tests; live-trigger regression has 16. All three affected live filters
  follow derivation, and actionlint 1.7.12 accepts the new consumer/shared caller and
  changed original header workflow.

## Actual runtime and qualification limit

The native diagnostic oracle used Ubuntu **GCC 15.2.0**, **glibc 2.43**, **wxWidgets
3.2.9**, strict floating-point flags and the accepted SSE2 GLIBC_TUNABLES, with an
empty LD_LIBRARY_PATH. Linux Rust was **1.99.1** (58cf8f9c3), cargo 1.99.1, LLVM
23.1.1. Windows native Rust was **1.99.0**, the wasm compiler **1.99.1**, and the MSRV
check **1.85.0**. These are actual executions, not target qualification inferred from
diagnostics. Reference target qualification remains **GCC 13.3 / glibc 2.39 /
wxWidgets 3.2.4**, in hosted CI or the parent's locked manual runtime.

The canonical WSL slot was explicitly granted by the parent, builds used at most
`-j8`, and only this worker's acquired directory lock was released. All native
binaries, manifests, compile commands, reports, hashes and the full run log are
preserved outside Git under the task's `properties-source-p002-evidence` directory;
no parent runtime/evidence or shared KiCad install was modified. No further heavy
work is held by this worker.

## Artifact identity

See `rust/validation/2026-12-05-properties-source-p002/summary.json` for all retained
artifact SHA-256 values. Key identities:

| Artifact | SHA-256 |
| --- | --- |
| final genuine kicad-oracle | `24aa0bbc39e8ae74c59537a00fc050f439ffc130462def1e70d86f22420e2fad` |
| raw source manifest | `03ed717200c2338f2f76a7a33584ca9f1da3512c9349ba1ee87ec04c0fa33973` |
| native source corpus | `bbd443cb18e82611d35448a9da1f434b5cf5b0dc80b990eff601a0aba2f5d489` |
| final wasm module | `0a58ed5cb567fd54aa344cf30baed24d4669e5db0ec68daab021b1a7485baad6` |
| fresh native wasm-reference replies | `8744a5793537b1dd36be259ba17975abdfa407f15ee9b42b30fe0bf3bdda6507` |

## Publication and remaining gates

The source unit remains honestly `partial` because of the 98 precise wx host
requests. Implementation is complete locally. The draft claim is PR #170; source
publication is held at the parent's explicit request until native-member CI
infrastructure PR #171 is accepted on `origin/rust`. The new source consumer has
no invented `original_workflow`; historical migration tests await that accepted
infrastructure. This worker has not changed the shared planner/tests, imported the
open topic, merged/watched a PR, or started another agent. Independent parent review
and exact target-runtime CI remain pending. After notification, only accepted
`origin/rust` may be merged, with a merge commit.
