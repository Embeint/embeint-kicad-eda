# Pure preview header ownership and caller continuation

Unit `include.preview_items.application.pure.p001`, raw source pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`: 40 inline bodies across the ten
recorded header ranges. Five headers contain only declarations. Draw-context,
polygon editing/validation and drawing/text ordering therefore remain owned by
their actual common/preview_items source units; those algorithms are not missing
inline implementations of this unit.

The real two-point manager now implements the accepted TwoPointGeometry caller
seam and reaches MIRROR_AXIS_ITEM::ViewBBox. That caller's genuine native
constructor and the accepted explicit Rust overlay fixture are distinguished:
this continuation evidence does not qualify unavailable Rust base constructors.
Approved ArcDrawMode and full-domain LeaderMode carriers preserve scoped-enum
casts without changing tools or math bodies. Narrow adoption notes identify
their actual owners.

Pinned POLYGON_GEOM_MANAGER::AllowIntersections ignores its boolean argument and
always writes true. The port preserves this observable behavior for false as
well as true. No change is proposed to native KiCad or upstream.

Full function/continuation/declaration audit and current evidence are in
`rust/kicad-preview-items-shim/PURE_AUDIT.md`. Status remains partial with precise
source deferrals; target C++ qualification and independent review remain gates.

Genuine local comparison on clean source `1591164fc3` now passes: 995 exact,
eight source-owner deferrals, zero failures, UI caller 176 exact, both control
sets and all successful continuations agree, and all 30 CTests pass. The real
native constructor chain additionally requires unchanged `common/kiid.cpp`;
it is compiled once as a native prerequisite, with no Rust KIID co-port or
constructor/RNG replacement. Parent integration must deduplicate that source
against other topics before accepting a combined tree. The native archive,
direct ELF, embedded provenance, raw Git blobs and actual loaded-library bytes
are bound in the audit's validation records. GCC15.2/glibc2.43/wx3.2.9 local
evidence remains diagnostic; hosted target qualification is still required.
