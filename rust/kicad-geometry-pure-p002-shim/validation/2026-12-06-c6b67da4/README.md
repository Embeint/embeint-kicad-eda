# Diagnostic source and runtime binding

Compiled head `c6b67da422fac753e19bec71ea3a8228f4a21db9`, tree
`07f7dbf275992a15accf9b16de23649c55d64aee`.

The genuine build passes all 37 CTests and eight closure mutation controls.
All 1,583 public inputs execute: 1,397 exact results, 186 precise dependency
deferrals and zero failures. Fourteen separate controls each have an immediate
successful followup. One control explicitly records a Rust source deferral that
precedes a later native undefined call. The complete 1,611-row replay has 1,424
exact replies, 186 public deferrals and that one separate control; zero failures.
Windows/Linux native Rust and import-free wasm replies agree byte for byte.

The canonical PT_NONE caller rerun retains its original 1,378-row hash: 995 exact
and eight deferred pure cases, all 176 UI cases, 69/61 controls and 69 successful
continuations pass in the genuine native process and in import-free wasm.

`summary.json` records the direct ELF/provenance/reply hashes, 1,295 raw pinned
source files, 295 raw overlay files, 373 compilation entries, 146 runtime library
hashes and both wasm hashes. Full scripts, logs, initial/final executables and
replays remain in the coordinator's `Temp/geometry-pure175-final-evidence` and
owned Linux `~/geometry-pure-p002-native-20261206` root. Initial artifacts and
every original case/control prefix are preserved. The shared lock is released.

GCC15.2/glibc2.43/wx3.2.9 observations are diagnostic. Target
GCC13.3/glibc2.39/wx3.2.4 and separate independent review remain required. This
unit stays partial with no golden. Publication changes only notes, documentation
and compact evidence; compiled inputs retain the checkpoint's exact bytes.
