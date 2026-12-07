# Integrate accepted pure geometry headers

Merge only accepted origin/rust d1869e238734df46fe8c98222afe7883e5e77571,
which delivered independently reviewed and qualified PR175. Preserve its canonical
Shape dispatch, header algorithms, corpus, fixtures, both static native adapter
closures, standalone libm lock edge and all CI consumers alongside the reviewed
PDF formatter. No open direction topic is imported.

Every accepted source/corpus/record blob is preserved outside the shared Cargo,
CMake, registration and CI unions. PDF production implementation, native adapter,
cases and controls are unchanged. Historical parent artifacts remain preserved;
combined-tree source/link build, CTest, live comparisons, runtime bindings and
wasm execution must qualify on the new exact hosted head. A separate independent
integration review is required before acceptance.

Locked metadata, scoped all-target clippy with warnings denied, planner14,
transport19, trigger16 and all47 workflow filters pass on the integration.
