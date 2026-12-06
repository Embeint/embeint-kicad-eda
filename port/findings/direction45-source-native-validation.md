# Initial-trace diagnostic comparisons

The clean initial source checkpoint `cec33a0d7402b47a8473922344c714abd1a623a2`
builds the genuine pinned function and passes all 37 CTests, including the two
new actual-process and compilation/link-closure checks. The closure check also
rejects ten mutations. The preflight class redirection compiles without changing
the pinned source or substituting a result.

The public corpus has 8,442 requests: 8,194 exact results and 248 precise
`GetArcToSegmentCount(int, int, const EDA_ANGLE&)` dependency deferrals. All 42
separate controls and 42 immediate successful followups agree. No mismatches or
harness failures occurred in the 8,526-row Windows Rust/genuine C++ comparison.
The Rust reply hash is
`8e985a213400c2d1b41c1cc87af935f26d4297ba4eeefbf5ff55b98f6408c100`.

The genuine preflight classified the previously withheld full-range rounded90
squares: `[0,0] -> [INT_MAX,INT_MAX]` is defined and produces 816 native polyline
points; `[INT_MIN,INT_MIN] -> [-1,-1]` and the reverse positive square reach
undefined dependency arithmetic. These are retained as one public input and two
separate controls. Rounded45, diagonal start, `[0,0] -> [INT_MAX,INT_MAX-1]` also
reaches undefined arithmetic and is a third explicit control. Defined diagnostic
mode/start variants remain public, with actual dependency deferrals preserved.
The original 8,432 cases and 39 controls remain byte-identical prefixes.

The initial 8,510-row Rust replay executes exactly in import-free wasm under
Node 22.22.1. Final expanded replay and source bindings are recorded separately
after their execution; this paragraph does not claim them prematurely.

Local runtime is GCC 15.2 / glibc 2.43 / wx 3.2.9, diagnostic only. Target GCC
13.3 / glibc 2.39 / wx 3.2.4 and independent review remain acceptance gates.
All owned branches are implemented; the dependency deferrals keep this unit
partial and no golden is proposed.
