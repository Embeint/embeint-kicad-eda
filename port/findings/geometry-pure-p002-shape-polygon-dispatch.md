# Restore the canonical polygon-conversion virtual slot

Independent review of PR175 at dddef06e083bf3a6be614528eb350167e81f3d7a found
that `SHAPE_NULL::TransformToPolygon` was implemented only as an inherent Rust
method. The genuine native adapter called through `SHAPE*`, whereas a Rust
`&dyn Shape` (including a clone) could not compile the valid operation (E0599).

The pure virtual slot belongs on canonical `Shape`. Relocate the existing
line-chain and simple overrides from the narrower `ShapeLineChainBase` trait
without changing their bodies. Explicitly retain TRI's inherited empty body and
forward arcs to their accepted concrete dependency boundary. The remaining
source-owned overrides name their actual unavailable callees/owners; there is
no default successful base body. The new ShapeNull override implements the same
no-op through `Shape`, and the Rust adapter now uses the same base dispatch as
C++. No native source, fixture, public case or control is changed.

The trait-slot regression checks a nonempty polygon buffer through both a base
reference and an allocated clone, both error locations and signed error extremes.
Existing line-chain and TRI tests also exercise `dyn Shape`. The reviewer's
standalone compile reproduction now succeeds. Scoped tests, fmt, clippy across
math/new shim and four shape callers, Rust1.85 locked all-target checking and
portable wasm checking pass. Fresh 1,611-row native Rust replay retains SHA256
40f6e6ed1f4f5452318e1fc28697265b13bec80c7b0fbb974f0232c55e156533,
including all precise earlier dependency deferrals and successful followups.
Final-head hosted checks and a new independent correction review remain required.
