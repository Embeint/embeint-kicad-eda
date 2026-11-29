<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# kimathLogDebug formats through glibc's vswprintf, not a closed grammar

Unit: `libs.kimath.src.math.util.application.ui.p001` (`libs/kimath/src/math/util.cpp` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`). Raised by the independent review of PR #111 at
`8ffd220e98` (P2). Not a KiCad reference defect; three glibc behaviours it exposed are recorded
in `port/upstream-issues/` (see below).

## Finding

Both adapters accepted only printable ASCII text, `%%`, `%lld` and `%f`, and refused anything
else as `unsupported format` before the level checks. The portable `format_printf` returned
`UndefinedFormat` for any other format. The pinned `kimathLogDebug` has no grammar: defined calls
such as `kimathLogDebug( "\t" )`, `( "%.3f", 1.25 )`, `( "hello\0%lld" )` and, below
`wxLOG_Debug`, `( "%s" )` were refused although the reference evaluates them.

## The reference evaluation

With both level queries enabled, `wxVLogWarning` reaches `wxLogger::DoCallOnLog`, which logs
`wxString::FormatV( format, argptr )` (wx 3.2.4 `include/wx/log.h:1189`). On Linux
(`wxUSE_UNICODE_WCHAR`, `HAVE_UNIX98_PRINTF`) `wxVsnprintf` passes `format.wc_str()` unchanged to
`vswprintf` (`src/common/wxcrt.cpp:641`, `include/wx/wxcrtvararg.h:78`); no format conversion
applies. `DoStringPrintfV` (`src/common/string.cpp:2032`) sets `errno = 0` (line 2059), tries a
1024-character buffer and doubles it while `vswprintf` fails, up to `MAX_BUFFER_SIZE` of 128 Mi
characters (line 2100); a failure there, or an `EILSEQ`/`EINVAL` failure, leaves the message
empty. glibc 2.39's `vswprintf` fails with `E2BIG` when the output does not fit, and with
`EOVERFLOW` when an unnumbered format's width or precision exceeds `INT_MAX`
(`stdio-common/vfprintf-internal.c:800`).

`kicad_math::math_util::printf` ports this for the `long long` and `double` varargs the callers
pass. Message lengths are computed before any text is built, so no allocation exceeds the
reference's own limit.

## What is refused, and why

Only a call C leaves undefined, and only once both level queries enable formatting. The rules
are applied in the same order by the Rust port and by the oracle adapter's `CheckFormat`:

- **undefined conversion specification**: an incomplete specification, an unknown conversion,
  `%%` with flags, fields or a position, a flag the conversion does not define (`#` with
  `d i u`, `0` with `m`, `'` outside `d i u f F g G`, `I` outside `d i u`), a length the
  conversion does not take (`h`, `hh`, `ll`, `q`, `j`, `z`, `t`, `wN` with floating
  conversions, any length with `%m`), and an unsupported `wN` (ISO C 7.21.6.1/6 and /9, POSIX
  `fprintf`, the glibc manual for `'`, `I`, `L`/`q` and `%m`);
- **undefined format arguments**: a vararg that is missing or of another type than the
  conversion takes (`int`, `long`, `intmax_t`, `size_t`, `ptrdiff_t`, `intN_t`, `long double`,
  characters, strings, pointers, `*` fields), a negative `long long` for an unsigned
  conversion, a mixed numbered/unnumbered format, `%m` in a numbered one, a gap, a position
  beyond the arguments, one argument used with two types (POSIX), and a `long long` read of an
  argument glibc fetched as `int` (below).

Everything else is formatted: `d i u o x X b B` with `ll`, `L` or `q`; `f F e E g G a A` with no
length or `l`; every defined flag in any order, widths, precisions (including `.` alone),
numbered arguments, `%%`, `%m` and `%#m`.

## glibc 2.39 behaviours the comparison exposed

The first comparison against the pinned util.cpp under the reference runtime (below) differed in
448 of the 13,224 new cases it then had, all from three glibc behaviours the port now reproduces:

1. `%#m` prints `__get_errname( 0 )`, the string `"0"`, through the string path
   (`stdio-common/vfprintf-process-arg.c:356`), so `+`, space and the precision act as for
   `%s`; `%m` prints `strerror( 0 )`, `Success` (102 cases).
2. The positional parser gives `L` and `q` integer conversions `PA_INT` on LP64: it sets only
   `is_long_double` (`stdio-common/printf-parsemb.c:275-279`), which selects `long long` only
   where `long` is narrower. `printf_positional` then fetches the argument with
   `va_arg( ap, int )` (`vfprintf-internal.c:1208`): the low 32 bits. The type of the last
   specification naming an argument decides the fetch; after an `int` fetch the upper half of
   the stored value is uninitialized, so an `ll` specification of the same argument is refused
   as undefined (329 cases; `port/upstream-issues/glibc-positional-quad-int-fetch.md`).
3. `%g` chooses its style on the exponent before rounding. When an `f`-style value with
   exactly P integer digits rounds up to 10^P, the repair at `printf_fp.c:881` switches to `e`
   style but keeps the `f` style's `fracdig_min` (line 730), zero, so `%#g` strips the zeros
   (line 924): `%#g` of 999999.5 is `1.e+06`, not ISO C's `1.00000e+06` (17 cases;
   `port/upstream-issues/glibc-alt-g-carry-zeros.md`).

A numbered format's oversized width or precision is ignored by the positional parser
(`printf-parsemb.c:197`, `239`) where the unnumbered fast path fails with `EOVERFLOW`; the port
reproduces both (`port/upstream-issues/glibc-positional-overflow-field.md`).

## Evidence

- Reference harness: the oracle adapter and the pinned util.cpp (SHA-256 `2247f0b4...53b3`, as
  recorded for the pin) compiled with the extracted Ubuntu GCC 13.3 (`13.3.0-6ubuntu2~24.04.1`)
  against the wx 3.2.4 headers (`3.2.4+dfsg-4build1`), linked to that wx and run under the
  extracted glibc `2.39-0ubuntu8.12` loader and libc (SHA-256 `755a371e...e09a`, the required
  hash) with the hosted `GLIBC_TUNABLES`. All 24,828 corpus cases and 548 controls give the same
  replies as the Rust shim. Diagnostic; the hosted oracle is the reference.
- The corpus adds 13,223 logging cases (14,172 in all): the review's examples, undefined formats
  below `wxLOG_Debug` or with logging disabled, every conversion with each flag set and field,
  hex rounding at every digit position with carries into the leading digit, `%g` around its
  style boundaries, full expansions of the extremes (`%.1074f` to `%.1200e`), `%m`, numbered
  arguments and the three glibc behaviours, wx's buffer growth (1022 to 70,000 characters), its
  limit (`%134217728lld` and a two-conversion total of 2^27) and `EOVERFLOW`, and 6,000 fixed-seed
  formats with random text, flag order, fields, lengths and values.
- 118 controls refuse the undefined calls identically on both programs (49 specification,
  69 argument), each followed by a successful continuation.
