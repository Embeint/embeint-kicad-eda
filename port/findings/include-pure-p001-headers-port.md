<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# include.application.pure.p001 header port

Unit `include.application.pure.p001` (`include/3d_enums.h`, `array_axis.h`, `array_options.h`,
`base_set.h`, `base_units.h`, `bitmap_tracing.h`, `bitmaps.h`,
`board_design_settings_defaults.h`, `build_version.h`, `clipboard.h`, `column_formatter.h`,
`common.h`, `config_map.h`; pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`), ported into the new
portable crate `kicad-include-base`, with `base_units.h` in `kicad_math::base_units`. The evidence
table is in `rust/kicad-include-base-shim/AUDIT.md`.

## BASE_SET and its base class

`BASE_SET` derives from `sul::dynamic_bitset<uint64_t>` (the pinned header-only
`thirdparty/dynamic_bitset`, which is not a unit). The port models the library's storage, a
vector of 64-bit blocks and a bit count with the bits beyond the count in the last block kept
zero (`sanitize`), and ports the members `BASE_SET` calls from the pinned source. Every case
compares the blocks themselves, so the unused bits are checked too.

The oracle compiles with `-DNDEBUG`, so the library's `assert( pos < size() )` checks are
compiled out. A position past the size but inside the block storage is then an in-bounds
vector access: a read returns the (zero) stored bit and a write through `operator[]`'s
reference sets a bit beyond the size, which a later `resize` exposes (both compared). Only a
block index beyond the vector is undefined and refused. The minimal co-port in `kicad-view`
refused every position past the size; its callers only use 2048-bit sets, which end on a block
boundary, so the view's accepted replies are unchanged, and its header test now states the
faithful limit.

`BASE_SET::set( size_t pos )` (and `reset`, `flip`, `set( pos, value )`) resizes to `pos + 1`
first; for `SIZE_MAX` that wraps to 0, so the set is emptied and the following library write
is outside the storage (refused). `operator&=`, `|=` and `^=` take three paths by size; `a op=
a` reads the blocks it writes, which the shim reproduces with a copy (equal sizes).

`ParseHex` consumes its terminating byte (the loop post-decrements before testing it), treats
`_` as a separator, stops once every bit is assigned, reads bytes as signed `char` and replaces
the set only when at least one byte was consumed. It forms `aStart - 1` before its loop, which
is undefined when `aStart` is the start of its array: the `std::string` overload always passes
`c_str()`, so every call of it is undefined, and the pointer/count overload is defined only for
an `aStart` with an accessible element before it (see
`port/upstream-issues/base-set-parse-hex-before-begin-pointer.md`). Both unprefixed requests
(`parse_hex`, `parse_hex_n`) are refused before the call in both programs; `parse_hex_at`
passes `buffer + prefix.size()` into a `prefix + bytes` array, so the pinned parser is compared
there. The 187 programs that called the unprefixed overloads keep their ids as controls, and
each has a public `-prefixed` twin with the parse steps rewritten to `parse_hex_at`, so every
other step stays compared (their results equal the earlier replies).

`FmtBin` converts `size()` to `int` (modular in GCC); a size beyond `INT_MAX` would give an
empty string. The protocol bounds sizes at 65536 bits, so that branch is ported but not
compared.

The defaulted `operator<=>` of `iterator` and `const_iterator` compares `m_set` then `m_pos`;
the order of pointers to distinct sets is unspecified, so the Rust `partial_cmp` is `None` for
them and the protocol compares iterators of one set only.

## Undefined evaluations

Every refusal is an undefined evaluation on the request's call path, classified by
`generate_cases.py` from the request alone and checked by `compare_controls.py` on both
programs: an unscoped enumeration cast outside its values (`NUMBERING_TYPE` 0..3,
`ARRAY_TYPE_T` 0..1, `RESOLUTION_CONTEXT` 0..7); an `EDA_IU_SCALE` double-to-`int` or
double-to-`int64_t` conversion out of range or of NaN, and `IUToNm`'s overflowing product;
`aMap[0]` of an empty config map; and the `BASE_SET` accesses above (plus an overflowing
iterator difference, a `set_bits_reverse_iterator` decrement of `SSIZE_MIN` and a start beyond
the storage); `ParseHex` with `aStart` at the start of its buffer (`aStart - 1`); and the grid
`GetTransform`'s `n % 0` on default options. `double` division by zero and overflow are IEC 60559 operations on the reference
(as other units treat them) and are compared, including scales built from zero, infinities, NaN
and denormals.

## Deferred bodies and the oracle

The constructors of `ARRAY_GRID_OPTIONS` and `ARRAY_CIRCULAR_OPTIONS` are inline, but their
`ARRAY_AXIS` members use the constructor `common/array_axis.cpp` defines (unit
`common.application.thin.replacement.p001`), and their vtables are keyed to
`common/array_options.cpp` (unit `common.application.ui.p001`). The oracle's new
`array-options-reference` archive compiles those two files and `common/increment.cpp` (its
`AlphabeticFromIndex` is what `ARRAY_AXIS::GetItemNumber` calls), unchanged; no other archive
compiles them. So the 36 deferred cases are compared against genuine reference results: 6
production constructions (deferring `ARRAY_AXIS::ARRAY_AXIS`) and 30 override calls
(`GetArraySize`, `GetItemNumber`, and 18 circular `GetTransform` calls). No request changes
the grid or circular members, so `GetTransform` runs on the default options. The grid body
evaluates the integer `n % axisSize` with `axisSize = m_nx = 0`, which is undefined: those calls
are controls. The circular body's `360.0 * n / double( m_nPts )` divides a `double` by 0, which
is defined (NaN for `n = 0`, an infinity otherwise); `EDA_ANGLE::Normalize` (via `RotatePoint`)
folds a non-finite angle to 0, so with the default centre and `m_rotateItems == false` every
position gives a zero offset and rotation. Those cases (`n` 0, 1, -1, 5, `INT_MAX`, `INT_MIN`
at (0,0), (1000,-2500) and (`INT_MAX`,`INT_MIN`)) run the genuine override in the oracle and
defer to `common.application.ui.p001` in Rust. The 12 fixture cases run the Rust member
initialisation with the axis constructor supplied and compare every non-axis member with the
genuine constructor; they are not constructor comparisons.

`build_version.h`, `clipboard.h` and `common.h` declare functions with default arguments whose
bodies are in other units. `reference/include_pure_p001_defaults.cpp` renames only those
declarations while including the pinned headers and defines recording bodies (no genuine
symbol); the Rust side is the provided methods of `BuildVersionApi`, `ClipboardApi` and
`CommonApi` on a recording host.

`COLUMN_FORMATTER` binds a `REPORTER&`, and `REPORTER`'s key function `Report( const KI_ERROR& )`
is defined in `common/reporter.cpp` (unit `common.application.ui.p033`), so no `REPORTER` object
can be built without it. `reference/include_pure_p001_formatter.cpp` compiles
`column_formatter.h` with `REPORTER` and `COLUMN_FORMATTER` renamed and defines only the renamed
class's `Report( const KI_ERROR& )` (it throws; it is never called). Its `UNITS_PROVIDER` is
genuine.

## Co-ports taken over

- `kicad-view`'s `BaseSet` (storage and `operator[]`, recorded for this unit in
  `include.view.application.ui.p001`) is now `pub use kicad_include_base::base_set::BaseSet`.
  `ViewError` gains a `From<kicad_include_base::Error>`; the view-ui shim builds its caches and
  fixtures with the owned type. Its corpus compares as before: 1782 cases, 1121 compared, 661
  deferred, 0 failures.
- `kicad-math`'s `shape_arc.rs` carried `pcb_mm_to_iu`, `ARC_HIGH_DEF_MM` and `ARC_HIGH_DEF`.
  `base_units.h` is ported in `kicad_math::base_units` (the lowest crate that reads it, so no
  dependency cycle) and `shape_arc` re-exports the two constants; `kicad-include-base` re-exports
  the module.

No `UNPORTED` tag or `Unported` error on accepted `rust` named this unit; only `depends_on`
lists and the two co-ports did.

## Relationship to include.application.pure.p003

`include.application.pure.p003` (#154, crate `kicad-include-pure`, not merged when this unit was
ported) ports other `include/` headers. The units share no header, so this unit is a separate
crate to avoid conflicts; the two may later be merged into one crate with a module per header.
The adapters use separate input helpers (`include_pure_p001_input.h`), and
`array-options-reference` compiles `common/increment.cpp`, which #154 defers: if a later unit
links its own copy, one of the archives must drop it.

## Limits

- wx 3.2.9 and glibc 2.43 in the local WSL run differ from the hosted 3.2.4 and 2.39; the hosted
  live workflow is the reference.
- `sul::dynamic_bitset` members `BASE_SET` does not call (`count`, `any`, shifts, `push_back`, ...)
  are not modelled; a later caller that needs them extends the block model.
- `KICOMMON_API` visibility and the Windows `ssize_t` typedef are not modelled (no behaviour on
  the Linux oracle).
