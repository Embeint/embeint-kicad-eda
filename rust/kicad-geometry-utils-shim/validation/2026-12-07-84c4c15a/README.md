# Nested-compound correction validation

Clean compiled source `84c4c15a7f49431daf6a5be8dda38b914e937ea3`, tree
`c333775b3a85c5014de5da66f438d0c93c666028`.

The precise construction guard refuses null dereference during genuine compound
flattening, before AddShape executes it. Direct null storage, empty nested
compounds and non-null nesting remain defined and execute genuine native bodies.
No pinned source, portable implementation, caller input or comparison rule changed.

Fresh genuine GCC 15.2 / glibc 2.43 / wxWidgets 3.2.9 build passes all 39 CTests.
375 compilation entries, 305 raw-Git overlay hashes and 1,295 raw pin hashes
verify. Embedded/file provenance is identical; 146 actual runtime library hashes
and both generated-fragment bindings are recorded. This is diagnostic evidence;
final-head GCC 13.3 / glibc 2.39 / wxWidgets 3.2.4 qualification remains pending.

8,145 public requests give 6,638 exact comparisons and 1,507 precise dependency
deferrals. 134 controls, nine retained long diagnostics and 143 immediate
successful followups bring the total to 8,431. Every non-deferred reply matches:
6,924 exact, zero failures. All original 8,422 replies remain unchanged by case
identity; original corpus/control/diagnostic files remain exact byte prefixes.
Native C++ emits 8,290 results and 141 refusals. No request is dropped. The long
diagnostics retain two defined results, six overflows and one proven cycle.
Import-free wasm reproduces all 8,431 Rust-native replies. Another 400 nested
construction probes match: 349 results and 51 refusals.

The ten callers' historical 35,171 public comparisons, 5,835 controls/followups
and 41,383 wasm rows remain in the immutable afbcb968 validation directory.
Their production/input blobs are unchanged; this correction only affects this
unit's native request construction. These caller replays were not repeated.

Fresh binaries, generated fragments, provenance, compile database, both build
command closures, CTest log and runtime bindings are frozen under
`~/geometry-utils-p001-correction-20261207/evidence-84c4`. The archive and all
requests/replies, raw Git exports, executed wasm module, stderr and independent
construction probes are preserved in Windows Temp/geometry-utils177-correction.
`archives.json` binds them. Old roots and review evidence remain untouched.

This unit remains partial with no golden. A new independent correction recheck
and exact published-head hosted checks are required before readiness.
