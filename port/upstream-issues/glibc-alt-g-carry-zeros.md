<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# glibc's %#g drops its trailing zeros when rounding carries into e style

Reference environment: glibc `2.39-0ubuntu8.12` (x86-64), reached from KiCad
`4cf939778df04d2b747bb2c4714fc5014a7565c7` `libs/kimath/src/math/util.cpp:48`
(`kimathLogDebug`'s `wxVLogWarning`, wx 3.2.4 `vswprintf`). Not a KiCad defect.

Trigger: `%#g` (or `%#G`) with precision P of a value with exactly P integer digits that rounds
up to 10^P. ISO C 7.21.6.1/8 chooses the style on the exponent after rounding (here P, so `e`
style with P - 1 fraction digits) and `#` keeps trailing zeros. `__printf_fp` chooses the style
on the exponent before rounding (`f`, with `fracdig_max` and, under `#`, `fracdig_min` zero:
`stdio-common/printf_fp.c:730`). Its carry repair for `intdig_no == dig_max` (line 881) switches
to `e` style but leaves `fracdig_min` at zero, so the zero removal at line 924 strips every
fraction digit and only the point stays.

Reproduction: `printf( "%#g|%#.2g|%#.10g", 999999.5, 99.5, 9999999999.5 )` prints
`1.e+06|1.e+02|1.e+10`; ISO C gives `1.00000e+06|1.0e+02|1.000000000e+10`. Without `#` the
results agree (`1e+06`).

Evidence: 17 cases of the math util corpus's first comparison; they compare exactly once the
port reproduces the repair (`kicad_math::math_util::printf::general`). See
`port/findings/math-util-debug-format.md`.

Confirmation: observed in the glibc 2.39 source and in execution under the reference runtime.
Not reported to glibc or KiCad.
