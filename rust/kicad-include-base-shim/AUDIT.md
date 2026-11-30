# include.application.pure.p001 audit

Unit `include.application.pure.p001`: the pinned (`4cf939778df0`) `include/3d_enums.h`,
`array_axis.h`, `array_options.h`, `base_set.h`, `base_units.h`, `bitmap_tracing.h`, `bitmaps.h`,
`board_design_settings_defaults.h`, `build_version.h`, `clipboard.h`, `column_formatter.h`,
`common.h` and `config_map.h`. Port: `rust/kicad-include-base` (`base_units.h` in
`rust/kicad-math/src/base_units.rs`, re-exported). Status **partial**: 1730 public cases, 1712
compared exactly, 18 deferred, 0 failures; 429 controls refused identically.

## Evidence

| Upstream | Ported body and branches | Successful operation checked | Remaining gap |
| --- | --- | --- | --- |
| `3d_enums.h` (7 enum classes) | every enumerator; casts of any `int` | `constants`, 108 `enum` cases incl. `INT_MIN`/`INT_MAX` | none |
| `ARRAY_AXIS::NUMBERING_TYPE`, `TypeIsNumeric` | values 0..=3, both branches | 4 `enum` cases (0..3), `numeric` flag | out-of-range casts are controls |
| `ARRAY_AXIS()` and members (`array_axis.cpp`) | typed deferrals | production `array_grid`/`array_circular` (6 cases, deferred; oracle runs the genuine constructor) | owner `common.application.thin.replacement.p001` |
| `ARRAY_OPTIONS` constructor, 8 inline members, `~ARRAY_OPTIONS` | all; `GetNumberingStartIsSpecified`'s `&&` both ways | 26 `array_options` cases, both types | none |
| `ARRAY_GRID_OPTIONS()` / `ARRAY_CIRCULAR_OPTIONS()` initialisers | every member in declaration order; axes last | 12 fixture cases compare every non-axis member against the genuine constructor | production constructor deferred (axes) |
| grid/circular overrides (`array_options.cpp`) | typed deferrals | 12 deferred cases (`GetArraySize`, `GetItemNumber`), genuine oracle results | owner `common.application.ui.p001`; `GetTransform` not requested (pinned body divides by zero on default options) |
| `BASE_SET` (every inline member, iterators, operators, `std::hash`) | grow-to-`pos + 1` incl. the `SIZE_MAX` wrap, the three size cases of `&=`/`|=`/`^=` incl. aliasing, `FmtBin`'s `|`/`_` separators and `int` size, `FmtHex` groups, `ParseHex` termination (consumed terminator, `_`, bit limit, signed `char`), iterator `+`/`-`/`++`/`<=>`, set-bit iterators from any index | 398 `base_set` programs: blocks compared after every program (unused bits included), sizes 0..65537 | none |
| `sul::dynamic_bitset` storage (library, not a unit) | `resize` (both values), `test`, both `operator[]`, `set`/`reset`/`flip`, block `&=`/`|=`/`^=`, `data`, `num_blocks` | `resize`, `assign_index`, `test` programs | other library members are not modelled (no caller) |
| `base_units.h` | scales, 7 conversions, constants; out-of-range casts and `IUToNm` overflow refused | `constants`, 1074 `iu_scale` cases on named and constructed scales (zero, NaN, infinities, denormals) | none |
| `board_design_settings_defaults.h` | every macro | `constants` (bit patterns) | none |
| `build_version.h`, `clipboard.h`, `common.h`, `bitmap_tracing.h` | declarations as traits/functions; default arguments as provided methods | 3 `defaults` cases + 6 mixed, each arity of every defaulted function | bodies deferred to `common.application.ui.p002`/`p003`/`p034` |
| `CLIPBOARD_MIME_DATA` | implicit default constructor (wx 3.2.4 `wxMemoryBuffer`: length 0, 1024 bytes) | `clipboard_mime` | none |
| `COLUMN_FORMATTER` | `BOOL_FORMAT`, constructor, destructor | 20 `column_formatter` cases (identities, flags, any `int` format) | `stringFromBool`, `boolFromString`, `MatchTranslationOrNative` deferred (`common.application.ui.p003`), not reachable by a case |
| `RESOLUTION_CONTEXT` | values 0..=7 | `enum`, `defaults` | none |
| `config_map.h` | both templates over `int` and `ROTATION_DIR`, first match, default entry | 49 `config_map` cases incl. duplicates and `LONG` extremes | empty map is a control |

## Refusals (controls)

Each is an undefined evaluation on the actual call path, classified by `generate_cases.py`:

- `static_cast` to `NUMBERING_TYPE`, `ARRAY_TYPE_T` or `RESOLUTION_CONTEXT` outside its values.
- `EDA_IU_SCALE`: `(int)`/`static_cast<int64_t>` of an out-of-range (or NaN) double; `IUToNm`'s
  `int64_t` product overflowing. `double` division by zero and overflow are IEC 60559 on the
  reference and are compared.
- `aMap[0]` of an empty `CFG_MAP`.
- `BASE_SET`: `set`/`reset`/`flip`/`set( pos, value )` of `SIZE_MAX` (`pos + 1` wraps to 0, the
  set is emptied, the write is outside it); a read or write at or beyond `64 * num_blocks()`;
  `ParseHex( const char*, int )` with a negative count or one larger than the buffer; an
  iterator difference overflowing `ptrdiff_t`; `set_bits_reverse_iterator`'s decrement of
  `SSIZE_MIN`; its start beyond the storage.

`ParseHex` forms `aStart - 1` on every call (undefined pointer arithmetic, compiled
deterministically by GCC 13.3); see `port/upstream-issues/base-set-parse-hex-before-begin-pointer.md`.

## Harness notes

- `REPORTER`'s vtable is keyed to `common/reporter.cpp`; the formatter probe compiles
  `column_formatter.h` with `REPORTER` and `COLUMN_FORMATTER` renamed and defines only the renamed
  class's `Report( const KI_ERROR& )`.
- The defaults probe renames only the declarations that carry default arguments.
- Fixture cases (`array-*-fixture-*`) compare state against the genuine constructor with the
  Rust axis constructor supplied; they are not constructor comparisons, and their replies omit
  the axes.
