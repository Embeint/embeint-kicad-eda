# Bind PDF controls to the exported oracle overlay

The first clean diagnostic native build (2fb264d3b34ad922bd8be4cc44552b88ea4ba9b4)
compiled successfully and passed37of38CTests. The PDF input test used a checkout
root when opening its fixture; the genuine build runs that script from a copied
oracle overlay, where the calculated path did not exist. Resolve the controls
relative to the script, preserving every request and expected refusal. No C++
or portable formatting code or corpus byte changes.

The trigger self-test also detected that the new closure-check script lacked an
explicit unit identity. Add its actual unit constant to the emitted check result
so existing input derivation selects its owning consumer for an isolated change.
Do not widen shared filters or modify planner/trigger policy logic. Regenerated
filters, all16trigger tests, isolated selection/branch/near-match checks and the
Windows controls pass. The prior failed CTest log remains in external validation
artifacts; a clean native metadata rebind/rebuild is required at the corrected
checkpoint. Target runtime and independent review remain pending.
