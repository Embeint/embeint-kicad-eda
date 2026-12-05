# Preview pure header validation

Compiled source: `1591164fc3da6aedf192f5d3c4d2002e5d6d88ac`.
Tree: `1cca19604ef06425bed663784b98080fbca2445b`.
Pinned native source: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

The final publication adds only audit/evidence/unit notes to this compiled source.
No manager, adapter, native build input, original corpus or control changes follow
this clean native comparison. Final PR head/tree are recorded in the PR body;
the compiled identity above remains the actual local execution identity.

Actual tools: GCC 15.2.0, glibc 2.43, wxWidgets 3.2.9, Rust 1.99.1 and Node
22.22.1/V8 12.4.254.21-node.35. Native oracle executes directly as ELF with the
accepted SSE2 dispatch tunables and empty LD_LIBRARY_PATH/LD_PRELOAD. This is
diagnostic evidence, not target GCC13.3/glibc2.39/wx3.2.4 qualification.

- Genuine CMake build of both oracle executables and the unarmed platform probe;
  all 30 CTests pass, including the new reference-closure audit.
- `kicad-difftest compare --partial`: pure 1,003 cases, 995 exact, eight precise
  source-owner deferrals, zero failures/unprocessed/faults; UI 176 exact.
- `check_pure_replay.py --oracle ... --rust ...`: 69 pure and 61 UI controls agree,
  all 69 linked successful continuations agree, 1,378 total Rust replies retained.
- `pure_corpus_parity` builds for wasm32-unknown-unknown and the import-free Node
  runner replays every newly executed native reply exactly. Linux and Windows
  native Rust streams share SHA256
  `b299bb5633e6a27b13cb37903e37da19ef4416f2500f94d40f2e2ae3b1561981`.
- Scoped Rust tests (15), clippy with warnings denied and deterministic generators
  pass. Windows Rust 1.85 checks/locked metadata and source/trigger/policy checks
  are recorded in the unit audit.

`raw-git-binding.json` records independent native Windows Git equality for all
1,286 pinned source blobs and 271 compiled-overlay blobs. `native-binding.json`
binds the direct ELF, clean manifest, embedded provenance, Rust and wasm binaries.
`runtime-libraries.json` gives all 146 actual resolved runtime-library hashes.
The compare reports retain every corpus case disposition; `replay.json` records
the control/continuation replay. No golden was proposed.

The full preserved evidence archive (SHA256
`74518b3515b64c74e39bc84f258bfa77face467a5063b0e0cc241ecd50c26d6e`)
also retains configure/build/CTest/Rust/wasm logs, failed native attempts,
compile commands and link plan, source/embedded provenance, raw source bindings,
readelf/ldd reports, actual oracle/Rust/wasm binaries and reference archive.
The dedicated build root is retained. Its acquired lock was removed normally
after successful replay; no further heavy work is pending for this worker.

The native closure has five preview source files plus the approved genuine KIID
prerequisite. UUID data is unobserved by the bounding-box requests. Rust overlay
fixtures do not qualify unavailable base constructors. Parent integration must
retain one genuine KIID compilation when combining property work, then rerun
the combined link, source audit, CTests and callers.
