<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# glibc's positional printf fetches L and q integer arguments as int on LP64

Reference environment: glibc `2.39-0ubuntu8.12` (x86-64), reached from KiCad
`4cf939778df04d2b747bb2c4714fc5014a7565c7` `libs/kimath/src/math/util.cpp:48`
(`kimathLogDebug`'s `wxVLogWarning`, wx 3.2.4 `vswprintf`). Not a KiCad defect.

Trigger: a numbered (`%N$`) integer conversion with the `L` or `q` length, which the glibc
manual documents as `long long int`. `__parse_one_spec` handles `L` and `q` by setting only
`is_long_double` (`stdio-common/printf-parsemb.c:275-279`; `ll` also sets `is_long`). The
argument type is `PA_INT|PA_FLAG_LONG_LONG` only `#if LONG_MAX != LONG_LONG_MAX`, so on LP64
it is `PA_INT`, and `printf_positional` fetches it with `va_arg( ap, int )`
(`stdio-common/vfprintf-internal.c:1208`). The unnumbered fast path treats the same lengths as
`long long` (`mod_longlong`). The last specification naming an argument decides its fetch; after
an `int` fetch the upper half of the stored union is uninitialized, and an `ll` specification of
that argument reads it.

Reproduction: `swprintf( buf, n, L"%1$qd|%1$Lx", ( 1LL << 35 ) + 7 )` prints `7|7`;
`L"%qd|%Lx"` (unnumbered) prints `34359738375|800000007`.

Evidence: the math util corpus's numbered `q`/`L` cases (329 of the first comparison's
differences) compare exactly once the port fetches the low 32 bits; `%1$lld %1$qd` (last
fetch `int`) is an undefined-argument control on both programs. See
`port/findings/math-util-debug-format.md`.

Confirmation: observed in the glibc 2.39 source and in execution under the reference runtime.
Not reported to glibc or KiCad.
