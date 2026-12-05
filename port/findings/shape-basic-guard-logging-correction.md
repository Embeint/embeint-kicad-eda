# Record actual assertions without guard duplicates

The independent review of `301158799484f5ec7448ae437a7aba336c513eed`
found a P2 instrumentation defect. A defined singleton rotation of
`[2147483647,2147483647]` by 45 degrees clamps to `[2147483647,0]` and calls
`wxOnAssert` once. The preflight guard executed two additional logged rotations,
polluting the oracle reply with three events. Rect and Segment similarly
recorded six instead of two.

The adapter now uses the accepted scoped `kimath_log::PAUSE` for guard-only
rotation evaluation, ending the pause before the real call. Guard-only Move and
clone-mutation arc-update walks and segment-length evaluation are also scoped.
No guard condition, pinned body, portable implementation or actual assertion is
removed. RAII restores recording on normal and exceptional guard exits.

Seventeen appended public programs cover all three shapes with 45-degree,
maximum-finite, infinity, NaN and subnormal angles, plus two defined segment
length saturations. The latter use the accepted integer EuclideanNorm's silent
clamp. The original 2111 public lines and 57 controls are unchanged. Six rotation
programs reach the precise existing math-util `wxOnAssert` host deferral, raising
the total deferral count from 123 to 129. No defined saturation is refused or
dropped, and no owned body is missing.

The native regression rejects the old oracle. On the corrected build it checks
one real assertion per Simple point and two per Rect/Segment, zero assertions
for silent length saturation, the clamped coordinates, and subsequent state and
Clone continuations.

Fresh clean native checkpoint: `13ac4f27e3415173478940650ae00b3bb9170e11`,
tree `674f712bd9aaea60de312fbb5a3945d1c7105a48`. Embedded and file provenance
agree; all 272 overlay Git blobs match, and the 1280-file pinned archive is
unchanged. Direct ELF SHA-256:
`466ad6a5cb0c5b42c6faf946affa4ed4f46e1ba3596ccf74825d7cc90c22f377`.

- All 30 fresh CTests pass, including the assertion count/state/Clone regression.
- Public corpus: 2128 programs, 1999 exact and 129 precise deferrals; zero failures.
- All 57 controls and 57 successful followups agree. All 2242 native Rust replies
  agree with import-free wasm; Node22.22.1/V8 12.4.254.21-node.35, Rust1.99.1.
- All original 2111 C++/Rust replies remain identical to the independent replay.
- The review's 15 saturation/normalization probes have correct native event counts,
  and all 3734 additional independent requests still compare exactly.
- Eight shim tests, fmt, clippy with warnings denied, Rust1.85.0 all-target checks,
  generator and all 47 filters pass. Existing six accepted caller reports remain
  retained historical evidence; they were not rerun for this adapter-local fix.

The parent retained the prior overlay, source manifest, binaries and CTest log
before rebuilding in the existing dedicated worker root. An initial preservation
attempt assumed the canonical overlay layout and stopped before lock acquisition;
the actual CMake source layout was then checked and preserved. The final build
used a verified owned atomic lock, at most eight jobs, and normal release. No
other worker tree, runtime or evidence was modified.

Compact results are in
`rust/kicad-shape-basic-shim/validation/guard-logging-correction.json`; full
before/after artifacts, script, raw stage, requests/replies and source binding are
retained under `%TEMP%/geometry-guard-correction`. Actual GCC15.2/glibc2.43/wx3.2.9
results remain diagnostic. Fresh corrected review and final-head target-runtime
qualification remain pending. Status stays partial without a golden.
