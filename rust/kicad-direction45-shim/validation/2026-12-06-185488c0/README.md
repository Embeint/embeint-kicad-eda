# Diagnostic source binding

Compiled head: `185488c04b1ed4000656034a2b080656f134a7f9`.
Tree: `d1cc5bdde10e73f8fdfef4dc0c8af1a1fe163d3e`.

`summary.json` records the genuine final clean build and runtime identity. All
37 CTests pass. The 8,442 public cases produce 8,194 exact results and 248 precise
arc-segmentation dependency deferrals. All 42 separate controls and 42 immediate
successful followups agree; 8,526 replies match across Windows native, Linux
native and import-free wasm Rust, with no mismatches or harness failures.

Raw native Windows Git independently verifies 1,295 pinned source files and 297
overlay files. The final binary embeds exactly the saved provenance, both actual
links are audited, 374 compilation entries are retained, and 146 real runtime
library hashes are recorded. The full build roots, initial and final logs,
native executables, wasm, replay streams, verification scripts and archive remain
in the coordinator's `Temp/direction45-174-final-evidence` and dedicated Linux
`~/direction45-p001-native-20261206` root. The archive hash is in the summary.

Local GCC 15.2 / glibc 2.43 / wx 3.2.9 is diagnostic. This is not the required
target GCC 13.3 / glibc 2.39 / wx 3.2.4 profile. The unit remains partial without
a golden, pending target CI and separate review. The publication commit changes
only documentation, the unit's notes and this compact evidence; compiled inputs
remain byte-identical to the checkpoint above.
