# common/gal/color4d.cpp port and the glibc scanf difference

Owner: `common.gal.application.ui.p001`.
Source: KiCad pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`, `common/gal/color4d.cpp`.

## Port

Every body of `color4d.cpp` is ported in `kicad_gal::color4d_source` and replaces the 32 typed
deferrals the `include/gal/color4d.h` port (`include.gal.application.ui.p001`) left naming this
unit. The rest of the unit (`gal_display_options.cpp`, `cursors.cpp`, `bitmap_texture.cpp`) is not
ported yet, so the unit is `partial`. Details, operand orders and the evidence table are in
`rust/kicad-gal-common-shim/AUDIT.md`.

Two observations from the reference object that a reader would not expect from the source:

- `FromHSL`'s `std::fmod( scaled_hue, 2.0 )` is the inline x87 `fprem` loop. The C library's `fmod`
  is called only when the inline result is NaN, and its return value is discarded (the call exists
  for `errno`). The port reproduces the inline result exactly and does not model `errno`, so no
  libm `fmod` port is needed.
- `FindNearestLegacyColor` returns the index of the nearest `colorRefs()` entry, not that entry's
  `m_Numcolor`. The table interleaves the orange entries, so the two agree only for entries 0-5
  and 34 (entry 31, "Red 4", is `PURERED` = 27 but returns 31). The port keeps the index.

## glibc 2.39 and 2.43 disagree on `0x` without digits

Trigger: `SetFromHexString( "#0xg23456" )` (or `"#0x"` followed by a NUL unit), through
`wxSscanf( str.wx_str() + 1, wxT( "%lx" ), &tmp )`, i.e. `__isoc23_swscanf`.

Reproduction: a C program calling `swscanf( L"0xg23456", L"%lx", &v )`, run with the system libc and
with glibc 2.39's own loader and libc (`~/trigo103-fix/glibc239`):

| Input | glibc 2.39 | glibc 2.43 (Ubuntu 2.43-2ubuntu2.7) |
| --- | --- | --- |
| `0xg23456` | 1, v = 0 | 0 |
| `0x` NUL `123` | 1, v = 0 | 0 |
| `-0xg` | 1, v = 0 | 0 |
| `0Xz` | 1, v = 0 | 0 |
| `FF8000`, `0x1A`, `0Ｘ...` | same | same |
| U+00A0, U+3000, U+0085 then digits | 0 (not white space) | 0 |

glibc 2.39's `vfscanf-internal.c` adds the `0` to the conversion buffer, consumes the `x` without
adding it, and converts the buffer `"0"` when no hexadecimal digit follows. The reference
environment is glibc 2.39 (Ubuntu 24.04), so `SetFromHexString` returns true there with a black
colour; the port follows 2.39. A local oracle on a glibc 2.43 host returns false for these inputs,
which is why the local diagnostic comparison shows 12 differences (`wx-string-26-*`,
`wx-string-53-*`, `hex-15-*`, `hex-42-*`) and the hosted comparison is the one of record.

Confirmation state: the 2.39 behaviour is confirmed by source and by the probe; the hosted live
job is expected to compare these cases exactly. This is a C library version difference, not a
KiCad defect.
