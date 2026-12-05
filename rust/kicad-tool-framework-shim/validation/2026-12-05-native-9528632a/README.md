# Diagnostic native checkpoint

Commit `9528632abfefe32a33053100b4ddc6ba51987a56`, tree
`bcb5248dc27fbf14c725db60a7ffc9cfbf46b734`, contains the accepted-rust
infrastructure merge. Later evidence/docs and derived-trigger edits do not
change compiled inputs. These reports do not qualify the target runtime.

`evidence.json` binds the clean raw export, full overlay hashes, binary,
compile commands, actual runtime libraries, failed replay and native/wasm
artifacts. Full binaries/source/provenance and replies remain in the dedicated
Linux root named there. No parent runtime/evidence or other worker root changed.

- `compare.json`: 413 public requests, 388 fixture comparisons, 25 deferrals.
- `probes-controls.json`: 194 separate diagnostic programs; 12 controls and
  12 immediately following successful requests. Never backend qualification.
- `instantiations.json`: full 26 positive/nine ill-formed compile diagnostics
  and assembly selection, genuine unrenamed pinned headers.
- `ctest.log`: 31/31, including actual-process child failure containment.
- `link-proof.json`: exactly one last-position adapter per oracle executable.
- `accepted-callers-summary.json`: zero failures for KiAny/vector, with full
  report hashes and retained paths (complete per-case reports remain there).

GCC 15.2/glibc 2.43/wx 3.2.9 is a diagnostic runtime. GCC 13.3/glibc 2.39/
wx 3.2.4 target qualification and independent review remain pending. All
631 ordered requests execute in import-free wasm against new native Rust
replies (Node 22.22.1 / V8 12.4.254.21-node.35); incomplete native prefix
observations remain 25 typed Rust deferrals. Unit stays partial, without golden.
