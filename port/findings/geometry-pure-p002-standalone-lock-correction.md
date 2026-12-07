# Standalone libm dependency closure correction

PR175 CI run `47641000736` failed on published head
`2bead6ed621612bcbeedc0880911ef0b5b7b4da1` at the first source-check command:
`cargo metadata --locked --manifest-path port/glibc-libm/wasm/Cargo.toml`.
Cargo refused to update that standalone workspace's lockfile. Numerical
comparisons had not started; the report correctly recorded them as not run.

The geometry header port adds a direct kicad-math dependency on the accepted
kicad-rtree crate for GNU sort ordering. The main workspace lockfile contained
that edge, but the standalone libm workspace's committed lockfile did not.
kicad-rtree was already present there transitively. The correction regenerates
the standalone lock with `cargo metadata --offline`; its complete diff is one
added `"kicad-rtree"` entry in kicad-math's dependency list. No package, version,
checksum, numerical source, corpus, workflow or qualification rule changes.

The exact failing command reproduces locally before regeneration. Afterwards,
locked standalone metadata passes on stable and Rust1.85.0, the stable
wasm32-unknown-unknown check passes, the Rust1.85 native check passes, and all
15 libm harness/refusal tests pass. The numerical implementation, coefficient
tables, main lockfile and all source inputs bound to the clean native checkpoint
`c6b67da422fac753e19bec71ea3a8228f4a21db9` are unchanged. Saved failure logs,
before/after metadata and local build artifacts remain in the coordinator's
`Temp/geometry-pure175-final-evidence/libm-lock-correction/`.

This fixes the deterministic closure failure. Final-head hosted numerical
qualification and separate independent review remain required; local metadata
success does not replace either gate.
