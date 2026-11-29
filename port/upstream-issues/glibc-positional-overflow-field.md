<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# glibc's positional printf ignores a width or precision above INT_MAX

Reference environment: glibc `2.39-0ubuntu8.12` (x86-64), reached from KiCad
`4cf939778df04d2b747bb2c4714fc5014a7565c7` `libs/kimath/src/math/util.cpp:48`
(`kimathLogDebug`'s `wxVLogWarning`, wx 3.2.4 `vswprintf`). Not a KiCad defect.

Trigger: a width or precision whose digits exceed `INT_MAX`. In an unnumbered format the fast
path's `read_int` returns -1 and the call fails with `EOVERFLOW`
(`stdio-common/vfprintf-internal.c:800-802`, POSIX `fprintf`), which wx's `DoStringPrintfV`
retries up to `MAX_BUFFER_SIZE` and then reports as an empty message. In a numbered format
`__parse_one_spec` keeps the field unset when `read_int` fails (`printf-parsemb.c:197`,
`239`): the width is 0 and the precision absent, and the call succeeds.

Reproduction: `swprintf( buf, n, L"%2147483648lld", 1LL )` fails with `EOVERFLOW`;
`L"%1$2147483648lld|%2$.2147483648f"` with `5LL` and `2.0` formats `5|2.000000`.

Evidence: the math util corpus's `EOVERFLOW` and numbered overflow cases compare exactly
(`kicad_math::math_util::printf::format_printf`). See
`port/findings/math-util-debug-format.md`.

Confirmation: observed in the glibc 2.39 source and in execution under the reference runtime.
Not reported to glibc or KiCad.
