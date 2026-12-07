<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Router size settings

Owns all46 definitions of `pcbnew/router/pns_sizes_settings.{h,cpp}` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, unit
`pcbnew.router.application.thin.replacement.p001`. The canonical portable model
is `kicad_router::sizes_settings::SizesSettings`. It reuses accepted wchar32
`WxString` and `PcbLayerId`; the coordinated minimum `ViaType` and F_CU/B_CU
constants live in `kicad_common`, with actual header ownership recorded there.
No open topic is imported and no competing type model is created.

Every scalar/string getter and setter, constructor and empty destructor,
differential-pair gap selection, effective gap calculation and layer-pair method
is implemented. Map keys retain signed order; AddLayerPair writes bottom->top,
then top->bottom, without removing old partners. GetLayerBottom reads the first
entry's *value*, even after overlapping pair writes. Missing lookups do not insert.
The portable ordered storage is fallible and retains a completed first insertion
if the second allocation fails. Wide-string copies use the canonical fallible
owner; no UTF8 normalization is introduced.

Protocol inputs:

- `{"op":"default_width"}` constructs a real object and reads TrackWidth.
- `{"op":"constants"}` observes all minimum-co-port constants.
- `{"op":"run","calls":[...],"queries":[...]}` runs up to128 calls and names up
  to256 extra layer lookup keys. `queries` is optional. Every step returns its
  real value/status and a complete scalar/string/queried-pair state.

Calls use `call`: scalar getters and `set_<getter>` with `value`, four wide-string
getters/setters (`clearance_source`, `width_source`, `diff_pair_width_source`,
`diff_pair_gap_source`), `layer_top`, `layer_bottom`, `clear_layer_pairs`,
`add_layer_pair` with `a`/`b`, `paired_layer` with `value`, and `effective_gap`.
Wide strings are arrays of at most4096 signed int32 wchar units, including NUL,
surrogates and arbitrary values on the reference's wchar32 build. These limits
bound the harness; they are not new C++ domain rules.

Effective gap is evaluated **only when explicitly requested**. Legal setters
and snapshots retain extreme values even when a later effective calculation
would be undefined. Exact signed-overflow preflight guards check the subtraction,
twice the annular ring and both clearance expressions before the genuine call.
They supply no reply values and impose no coordinate/width positivity limit.

Native replies come from unchanged pinned C++ and real header definitions.
The reference source retains its real board/router includes: raw pinned headers
are exported, never replaced by stand-ins. These are compilation prerequisites,
not claims that board/transmission-line bodies have been ported or executed.
Both drivers link the new source/adapter archive after all accepted adapters;
the closure check requires unique compilation and correct final link order.

The public fixed-seed generator exercises every getter/setter, negative and
integer-limit stores, all fixed-enum values/unknowns, wide strings, both gap modes,
overlapping/self/negative/extreme layer pairs, missing lookups/clears, signed odd
annular rings, defined integer-limit calculations and full-state mixed sequences.
Separate malformed/overflow controls each have an immediate genuine success.
The distinct `router_sizes_parity` example executes every public/control request
in import-free wasm against fresh native Rust replies. No customer/design data,
golden or target qualification is claimed before the required gates complete.
