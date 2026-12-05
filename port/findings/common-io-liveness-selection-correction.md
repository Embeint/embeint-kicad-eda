# Probe-only changes select liveness qualification

The independent final review at `39a6b26d41861e5d296d895fe60e8b661ae340ea`
found one P2 workflow-selection gap. Changes confined to either genuine
liveness probe file did not trigger the shared workflow or select its common-io
consumer, so the strict target-runtime report verifier could be skipped.

Both `port/oracle/test_common_io_liveness.cpp` and
`port/oracle/test_common_io_liveness.py` are now explicit common-io member
selection inputs. The central filter includes both paths. A regression checks
each isolated path against the actual member selector, central PR filter and
excluded main branch. Shared planner/transport semantics and native/portable
implementations remain unchanged.

Both isolated changes now select common-io and trigger the central workflow;
main remains excluded. All 13 planner, 14 transport and 16 trigger tests pass,
as do all 47 filters, actionlint and diff checking. Selection evidence is
retained under `%TEMP%/common-io-selection-correction/selection.json`.

The prior independent review's 12398 exact native/wasm replies and 8192 extra
finite probes remain evidence for the unchanged implementation. No native
rebuild or numerical replay was performed for this CI-only correction. The
compiled checkpoint, genuine three-probe liveness checks, strict rejection of
the diagnostic runtime, source bytes and corpus/control bytes are unchanged.
Fresh corrected recheck and final-head target-runtime CI remain pending.
