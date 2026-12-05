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
