<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Teardrop parameters

Unit `pcbnew.teardrop.application.pure.p001` owns all ten definitions and enum/type
declarations in pinned `pcbnew/teardrop/teardrop_parameters.{h,cpp}` and
`teardrop_types.h`, revision `4cf939778df04d2b747bb2c4714fc5014a7565c7`.
The canonical model lives in portable `kicad_pcb::teardrop`, reusing the accepted
`kicad_math::base_units::PCB_IU_SCALE`. No dependency implementation is copied.

All parameter fields, both setters, their call-site defaults, explicit equality
order and inequality are implemented. The list owns three parameters and returns
live borrowed references to them. Its fixed storage replaces the private vector
without adding a resize API. The portable model carries typed out-of-range errors;
the oracle shim observes the real vector::at exception class and diagnostic on the
reference Linux x86-64 ABI. Negative enum-to-size_t conversion is modeled explicitly
at 64 bits so wasm sees the same error. This is not a std::vector allocation-failure
host qualification. The native fixture uses the genuine list and constructors.

`TARGET_TD` is an unscoped enum with the defined signed three-bit range -4..3;
unknown defined values return the source's empty canonical name. `TEARDROP_TYPE`
has fixed int underlying type, retaining all int32 values. Name input is a byte
array, supporting embedded NUL and non-UTF8 bytes. Double fields use exact lowercase
16-digit binary64 hex, retaining signed zero, infinities and all NaN payloads.

Shared-protocol inputs:

- `target_name`: `target` is a defined TARGET_TD value.
- `target_type`: `name_bytes` is at most 4,096 uint8 values (a harness resource cap).
- `type`: `value` is any int32, returning it and all four enum constants.
- `parameters`: optional `initial`/`other` field patches and up to 64 `calls`.
  Actions are `get`, `fields` with `values`, `set_size` with `length`/`height`,
  and `set_ratio` with `args` containing zero, one or two binary64 values.
  Every resulting field is observed after each action; equality, inequality and
  both self comparisons are evaluated after the last action.
- `list`: optional five public `flags` and up to 64 `calls` of
  `{"target":n,"action":...}`. GetParameters occurs before the action. An
  out-of-range exception is observed before decoding an unreached action;
  a later call can still succeed. Replies contain actual reference-identity
  comparisons, every final parameter/flag and a trace of state or exceptions.

The native adapter calls unchanged source and real inline bodies from a final
archive after all accepted adapters. The source/export/link audit covers both
executable drivers and deliberate graph mutations. The fixed-seed public generator
checks defaults, every enum value, all fields and booleans, arbitrary byte names,
size and ratio boundaries, default arguments, NaN/zero equality, live mutations,
exceptions and followups. Separate malformed/protocol controls each have an
immediate successful target-name call. The distinct `teardrop_parity` example
replays every public/control row against freshly executed native Rust replies in
import-free wasm. No customer or Embeint design data is used.

No unavailable owned body or continuation is left, and no existing Rust caller
stub was found to wire. Exact native evidence, hosted target qualification and
separate independent review are required before readiness; no golden is claimed.
