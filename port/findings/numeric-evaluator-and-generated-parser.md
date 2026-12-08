# Numeric evaluator and mapped Lemon parser

This bucket starts from accepted `rust`
`1fe43a3528feac8c9743d1a9d124fde7eeb62c3b`. It owns all 18 source definitions,
five header definitions and 16 mapped generated parser definitions, plus the
12 generated token constants. All four records remain partial pending production
host and exact-target qualification. `UIDouble2Str` alone is co-ported from
`common.application.ui.p035`; that whole unit remains todo.

| Operation / upstream symbols | Body and observable checks | Remaining gap |
| --- | --- | --- |
| Constructor, destructor, TokenStat, Clear, Result, OriginalText, IsValid | Canonical WxString and EdaUnits; initialized flags, zero-capacity null buffer, full original wide text, variable persistence, result bytes and destruction; Clear keeps source lengths/position and finished state | Actual high-level constructor malloc-null injection and production allocation failure behavior are not native-forced |
| Process, newString, getToken | Source token order, first encoded NUL, ASCII-space-only skipping, 31-byte variable names, every unit conversion/default, separators and IEC infix factors; state and fresh successful recovery compared | Non-C locale/atof and wx assertion services remain supplied hosts; signed-char ctype domain is guarded only when reached |
| SetVar/GetVar, RemoveVar/ClearVar | Exact keys and double bits, insert/replace/remove ordering, missing-key error flag, persistence across Clear and repeated expressions | No owned body omitted |
| LocaleChanged, both IsOldSchoolDecimalSeparator overloads, IsDecimalSeparator/IsDigit | Byte and wide overload distinction, micro characters, unchanged scaler on false and decimal precedence; byte helper sweep and host-call-order tests | Production locale switching host not qualified |
| parseError/parseOk/parseSetResult and UIDouble2Str co-port | Source flag/mutation order, forced NaN spelling, actual output capacity, fixed16 versus general10 threshold, trailing zeros, signed zero, exponent rounding and random double bits | Production snprintf/rounding/locale host remains open; diagnostic host uses initial C locale/RNE |
| Parse, yy_reduce and table searches | All reduction rules, actual generated arrays, status/error count, assignments, callback order, syntax recovery, initialized state/major stack observations and precise reached undefined-value refusal | Target compiler NaN sign/payload propagation must qualify; no invented semantic value on undefined paths |
| yy_shift/yyStackOverflow, pop/destructor, parse_failed/accept | Fixed 100-entry stack, original overflow reset without error callback, reductions, end-input acceptance and subsequent successful request | Original overflow acceptance quirk is preserved and reported separately |
| ParseInit/Finalize/Fallback, ParseAlloc/Free | State reset, destructor no-ops, fallback zero, real native allocator callbacks, 5632-byte request, same-allocation release, malloc-null/free-null no-op, nullable evaluator target until reached callback | Portable typed allocation handles need production allocator integration; no byte-level native storage/address equivalence is claimed |
| Generated grammar.h | All 12 exact named token values | No constant gap |

The primary C++ result comes from real evaluator objects, complete unchanged
`numeric_evaluator.cpp`, canonical mapped generated parser bytes, and genuine
`UIDouble2Str` through the existing formatter library owner. A separate checked
parser and shadow evaluator only preflight defined behavior; they never supply
an oracle result. The checked parser tracks absent doubles, retaining aggregate
copy semantics, and refuses only a reached numeric read. This keeps `1/0;`,
`1/(x=0)` and later defined variable mutations as actual public comparisons.
`1/0`, `(1/0);` and assignment/arithmetic uses that read the absent value remain
separate refusal controls. Earlier lexical errors do not inspect later Unicode.

`generate_numeric_evaluator_sources.py` validates the canonical mapping, pin,
build-file hash and raw/normalized source hashes from raw Git blobs. The primary
grammar.c retains its original mixed CRLF/LF bytes (SHA256
`31cc76ae4ca2c3474be7c8bea90d4988edc9d8333691ebecf5743c5a9937c244`).
The checked projection changes only union-to-struct storage and the location and
initialization of the reduction temporary. Generated copies are never hand-edited.
The source export adds the two libeval files while preserving all prior 1493
pinned inputs. Closure checks bind both drivers and the genuine formatter owner.

Public corpus: 5009 source + 100 header + 262 parser + one constant program =
5372. Twenty-seven undefined-input fixtures and 66 raw controls/recoveries stay
separate. All 5465 requests are replayed through native, Linux/Windows Rust and
import-free wasm. Diagnostic expected accounting: 5406 exact results, 59 exact
refusals, zero deferrals/mismatches. Nine initially generated undefined programs
retain their complete input and IDs in the refusal fixture; none are dropped.
All streams include immediate valid followups and both nullable-target and
allocation callback controls. No goldens or relaxed comparisons are introduced.

Local native GCC15/glibc2.43/wx3.2.9 evidence is diagnostic. The hosted combined
gate must qualify GCC13.3/glibc2.39/wx3.2.4, including NaN propagation, build
provenance, all CTests and complete native/Rust/wasm streams on the frozen head.
Neither a diagnostic pass nor all-defined corpus replies imply production host
or whole-application completion.
