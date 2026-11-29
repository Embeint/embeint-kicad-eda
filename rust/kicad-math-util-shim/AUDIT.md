<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Math util source audit

Owned unit: `libs.kimath.src.math.util.application.ui.p001`, all 182 lines of
`libs/kimath/src/math/util.cpp`, five extracted USRs. Reference pin:
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Accepted starting base:
`origin/rust` = `eb4cd4724ff6f5fa2119c86248c1a4beb4847451`, fetched and verified
before edits on 2026-11-24. Open claims were searched by exact title, `util.cpp`
and `RoundedHypotWide`; only unrelated PRs #50 and #58 targeted `rust`.
No open topic branch is included.

Read in full: pinned util.cpp, util.h and wide_int.h; contribution/port/MCP rules;
port-pr-review skill; native registry/protocol, source-pin audit and live CI gate.
The non-MSVC `KI_UINT128` is actual `unsigned __int128`, not an arbitrary-precision
integer or a floating approximation. The MSVC alias is `std::_Unsigned128` from
the installed STL; that implementation has not been executed here.

| Owned symbol | Implementation and checked observable | Remaining gap |
| --- | --- | --- |
| `RoundedHypotWide(uint64_t,uint64_t)` | Canonical `kicad_math::math_util::rounded_hypot_wide`; both squares, unsigned-128 modular sum, 64 descending candidate bits, exact floor-root test and unsigned-64 modular increment. Corpus includes full-u64 inputs. | Native evidence is the selected Linux branch only; MSVC STL branch uncertified. |
| `rescale<int>` | `rescale_i32`; signed product, sign XOR, signed denominator/2 truncation before adjustment, division toward zero, low-32-bit quotient. Amplification, negatives, halfways, odd divisors, extrema and narrowing retained. | Other compiler/platform conversion contracts uncertified. |
| `rescale<int64_t>` | `rescale_i64_int128`; exact checked signed-128 product/adjustment/division, low-64-bit signed result. | MSVC `_mul128`/`_div128`/SEH and no-int128 fallback bodies deliberately unported. |
| `kimathLogDebug` | `kimath_log_debug`: `IsLevelEnabled( wxLOG_Debug, "" )`, the format's `wxString( const char* )` conversion (to the first NUL; empty in the C locale if a byte is above 0x7F), `wxVLogWarning`'s second query at `wxLOG_Warning`, `wxString::FormatV` as wx 3.2.4 evaluates it on Linux (glibc 2.39 `vswprintf` of the unchanged format, wx's buffer growth to 128 Mi characters and its empty message on failure; `math_util::printf`) and the record to `wxLog::OnLog` (level 2, line 48, `kimathLogDebug`, component `""`). Every conversion the `long long` and `double` varargs satisfy, with every defined flag, field, length and numbered argument. Undefined calls are `UndefinedConversion`/`UndefinedFormat`, only once formatting is reached. | The wx host itself (`KimathLog`): production `PinnedLog` defers at `wxLog::IsLevelEnabled`. Other vararg types (pointers, strings, `int`, `long double`) are not transported and are refused as undefined with the transported types. Reachable only from the unported MSVC rescale branch. |
| `kimathLogOverflow` | `kimath_log_overflow`: `wxString typeName( aTypeName )` (C string, C locale: empty on a byte above 0x7F), `wxString::Format( "\n\nOverflow converting value %f to %s.", v, typeName )` with glibc `%f` (ties to even, `-0.000000`, `inf`/`-inf`, `nan`/`-nan` by sign), then `wxFAIL_MSG`: the `wxOnAssert` call (line 58, `kimathLogOverflow`, `"\"Assert failure\""`, message). Returns when the handler does. | The wx assertion host: production `PinnedLog` defers at `wxOnAssert`; `RecordingLog` records and returns, as the reference process does. |

## Integer-domain audit

Each u64 square fits u128. Their sum can overflow: use `wrapping_add`, preserving
C++ unsigned arithmetic for **every** u64 pair, including values outside the
header's stated magnitudes <= 2^63. The source comment `n <= 2^127` describes its
usual callers; it is not a wrapper refusal. For the wrapped n, every candidate
square fits u128 and the final floor f satisfies f^2 <= n < (f+1)^2 (the upper
bound is mathematical when f is u64::MAX). Thus subtraction is safe. When
`n - f^2 > f`, the final unsigned increment may wrap. For x = u64::MAX,
y = 2^32 - 1 returns u64::MAX; y = 2^32 returns 0. With both arguments u64::MAX,
the u128 sum wraps and the returned root is u64::MAX - 1. These values are source
semantics, not a claim about the mathematical hypotenuse outside the header domain.
No float square root, saturation or upper-domain restriction is introduced.

For i32 operands, product magnitude <= 2^62 and rounding magnitude <= 2^30;
native int64 intermediates cannot overflow. The shared Rust i128 calculation is
therefore identical to the int64 calculation before narrowing. For i64 operands,
product magnitude <= 2^126 and rounding magnitude <= 2^62, safely inside i128.
Division cannot reach signed MIN / -1 in either native intermediate width.
Denominator zero is refused before native division, including 0*0/0. It is the
only arithmetic undefined-input guard on the selected native branches.

Signed denominator/2 and final division both truncate toward zero. For a negative
quotient the body subtracts denominator/2; for a nonnegative quotient it adds it.
This preserves negative-denominator behavior and halfway rounding away from zero.
A zero product with a negative denominator also follows the exact XOR branch.
The header's `numerator <= denominator` prose is not enforced by the specialization;
no ratio, result-range or sign restriction is added. Results beyond int32/int64 are
narrowed to low signed bits by `as`, matching the selected Linux C++20 conversion
contract; native corpus cases exercise that conversion rather than rejecting it.
All arithmetic that could fail in shared signed intermediates uses checked methods;
the typed `IntermediateOverflow` branch is unreachable for the exposed widths.

## Other native profiles: not interchangeable

MSVC x64 uses signed multiply into two words, adds signed rounding words with carry,
then `_div128`. A quotient overflow can raise `EXCEPTION_INT_OVERFLOW`, call
`kimathLogDebug` and **return 0 after logging**. That is not the int128 branch's
low-bit narrowing result. `-aDenominator` in the rounding expression also needs
special care for INT64_MIN. Neither an SEH reproduction nor that profile's input
refusals have been implemented or executed; no MSVC equivalence is asserted.

The fallback takes signed `abs` (undefined for INT64_MIN), has signed-expression
overflow risks in its small-b/c path, and uses a manual word multiply/divide in
its other path. Its unsigned final multiplication and signed narrowing require
a separate profile audit and native tests. It is not exposed under an int128
name or silently routed through the present implementation.

## Logging bodies and their wx host

Both logging functions are ported in source order onto a `KimathLog` host trait with three
calls: `is_level_enabled( level, component )` (`wxLog::IsLevelEnabled`), `log( record )`
(`wxLog::OnLog` with the formatted message and the `wxLogRecordInfo` source fields) and
`on_assert( call )` (`wxOnAssert`, made only when `wxTheAssertHandler` is set; a host with no
handler returns without effect). The portable crate keeps no global state: callers pass the
host. The reference build compiles util.cpp with `wxDEBUG_LEVEL` 1 (wx's default, also under
`NDEBUG`), so `wxFAIL_MSG` is active; `wxLOG_COMPONENT` is wx's exported empty string.

- `PinnedLog` (`PINNED_LOG`) is the production host. No unit ports the wx log and assertion
  host, so each body defers at its first wx call, naming this unit: `wxLog::IsLevelEnabled`
  for `kimathLogDebug`, `wxOnAssert` for `kimathLogOverflow`.
- `RecordingLog` records each call and returns, as wx 3.2.4 does in the reference process:
  with no `wxApp`, `wxDefaultAssertHandler` prints the message and returns `false`, so
  `wxTrapInAssert` stays false and the caller continues; the initial log level is `wxLOG_Max`
  (no `wxIMPLEMENT_APP` lowers it). The level query models the global level and
  `wxLog::EnableLogging`.

The oracle calls the real functions. `port/oracle/kimath_log.h` wraps the process's assertion
handler for one request, records each `wxOnAssert` call from util.cpp and calls the wrapped
handler; other assertions pass through unrecorded. For `log_debug` the adapter sets the level
and `EnableLogging` for the call and installs a recording log target that forwards to the
previous one. The variadic call is built from typed arguments and any format string. When both
level queries enable the message, `CheckFormat` refuses a call C leaves undefined with the same
rules, in the same order, as the Rust port; otherwise, and always with the message disabled, the
real call is made.

## kimathLogDebug formatting

wx 3.2.4 on Linux passes the converted format unchanged to glibc's `vswprintf`
(`wxVsnprintf`; no format conversion), after setting `errno = 0`, and retries with a doubled
buffer from 1024 up to `MAX_BUFFER_SIZE` (128 Mi wide characters); a failure there, or an
`EOVERFLOW` from a width or precision above `INT_MAX` in an unnumbered format, leaves the message
empty. `math_util::printf` ports that path in the C locale:

| Conversion | Varargs and lengths | Flags | Notes |
| --- | --- | --- | --- |
| `d i` | `long long`: `ll`, `L`, `q` | `- + space 0 ' I` | `'` and `I` have no effect in the C locale |
| `u o x X b B` | non-negative `long long`: `ll`, `L`, `q` | `u`: `- + space 0 ' I`; others `- + space 0 #` | `+` and space have no effect |
| `f F e E g G a A` | `double`: none or `l` | `- + space 0 #`; `'` for `f F g G` | exact decimal expansion, ties to even; glibc's `%a` digit rounding |
| `%m` | none | `- + space #` | `Success` (`strerror( 0 )`); `#` prints `"0"` |
| `%%` | none | none | no fields, length or position |

Widths and precisions are decimal (`.` alone is 0); `*` needs an `int` vararg and is refused.
Numbered formats (`%N$`) follow POSIX (all numbered, no gaps, one type per argument, `%%` only
unnumbered, no `%m`). The glibc 2.39 behaviours the comparison exposed are reproduced: the
positional parser fetches `L`/`q` integers as `int` (a later `ll` read of such an argument is
refused as uninitialized), ignores an oversized width or precision, and `%#g` drops its zeros
when rounding carries an `f`-style value with P integer digits to 10^P. Every refusal rule, the
reference source lines and the evidence are in `port/findings/math-util-debug-format.md` and
`port/upstream-issues/glibc-*.md`.

Continuations: `KiROUND` and `KiCheckedCast<long long, int>` return their clamp after the
logging call returns, and every accepted caller takes the host (`_with` entry points; see
`port/findings/math-util-logging-callers.md`). The MSVC `rescale<int64_t>` branch that would
call `kimathLogDebug` and return 0 remains unported.

No util.h helper body was co-ported: `UnsignedAbs`, `RoundedHypot`, `ct_sqrt`,
`isqrt`, `KiROUND`, `KiCheckedCast`, generic rescale, sign and equals remain with
`libs.kimath.include.math.application.ui.p001`. Its record/status/ownership are
unchanged. Existing vector/hash implementations are unchanged.

## Downstream handoff

PR #58 can wire its exact-deferred source calls to `rounded_hypot_wide`,
`rescale_i32` and `rescale_i64_int128` after parent integration. This PR does not
edit vector.rs or claim the header RoundedHypot helper. Header callers needing
that helper still need owner-approved narrow-path/unsigned-abs/root support;
calling the source port does not certify those caller continuations. The parent
must rerun newly enabled vector cases, preserving any remaining header-owned gaps.
In PR #58's general Resize path, the concrete source-owned deferral is its
`rescale_i64` helper. Adapt that helper to `rescale_i64_int128`, preserving the
vector's error conversion and subsequent sqrt/round/sign reconstruction. A newly
reached KiROUND call remains header-owned and may still defer; do not report it
as a successful complete Resize solely because rescale is now available.
PR #50 and other dependency integration remain parent work.
