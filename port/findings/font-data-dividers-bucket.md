# Complete stroke-font data and resistor-divider source

This bucket owns `common.application.pure.p002` through `p034` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The 32 leading records are slices
of generated immutable data, with zero extracted functions. The last record
contains the final font data, `newstroke_font_bufsize`, and all three source
definitions in `common/r_divider_solver.cpp`. Data coverage is not function
coverage. The original generated C++ is never edited.

| Operation / source | Implementation | Checked observable result | Remaining gate |
| --- | --- | --- | --- |
| `newstroke_font`, complete initializer | Raw pinned Git parser; generated immutable Rust byte table on canonical header API | All 65,487 entries once in order, every byte and complete NUL-delimited SHA256; source-line ownership of every slice | Exact-head target CI |
| `newstroke_font_bufsize` | Canonical getter returns checked table length | Native integer size and end/empty ranges | Exact-head target CI |
| `legsNear` | Singles, bounded-spread pairs, native arithmetic/filter order, accepted GCC13 introsort | Duplicate/equivalent legs, series and parallel pairs, sparse/negative/zero/extreme series; chosen component identities and all float bits | Exact-head target CI |
| `nearest` | Native lower-bound plus adjacent range | Empty, begin/end and both-neighbor paths through solver searches | Exact-head target CI |
| `FindResistorDividers` | Both impedance modes and targets, all tolerance/step limits, tie comparator, first-minimum selection, de-duplication and stable partition | Ordered complete divider lists; each leg, impedance and both errors as raw binary64 hex | Exact-head target CI |

No owned continuation is stubbed or deferred. The enums and aggregates remain
the accepted `kicad-include-pure-p005` canonical types. Fixed-underlying enums
retain all int32 values: unnamed impedance values follow SERIES and unnamed
target values follow VOLTAGE, exactly as the source comparisons do.

The header documents ascending resistor input. Both adapters preserve native
early returns before refusing reached nonascending/NaN inputs at the first
lower-bound call. The protocol bounds a request to 128 resistors and a font
query to 512 glyphs; these are explicit harness limits, not source guarantees.
All refusal controls remain separate from public defined-outcome cases, and
successful followups prove the process continues after each refusal.

`generate_newstroke.py` reads the raw pinned blob, admits only the exact string
initializer grammar, and retains the original copyright and license notices.
The bundled CJK font material remains under SIL OFL-1.1; the conversion code's
MIT notice and the original GPL notices are retained verbatim in
`rust/kicad-include-pure-p005/NEWSTROKE-NOTICES.txt`. Rust code is GPL-3.0-or-later.
Cargo metadata describes the combined package rather than relabeling the font.
`newstroke_font::NEWSTROKE_NOTICES` makes these notices available to distributors.
No new third-party dependency is introduced, and the primary font name remains
newstroke; the reserved primary font name "Source" is not used for this port.

The existing header shim has no operations calling these previously unavailable
APIs; a repository-wide Rust search found no other `UNPORTED` callers to wire.
Its corpus is replayed after wiring to check preservation. Existing math-sort
code is exposed without changing its body or its strict-weak-order contract.

Diagnostic evidence on GCC15.2/glibc2.43/wx3.2.9 includes a genuine source build,
the 74 existing CTests, Windows/Linux Rust, exact MSRV 1.85, and complete
import-free wasm replay. The bucket corpus has 3,215 public requests and 102
protocol/domain controls: 3,317 exact replies, zero deferrals or mismatches,
1,822 successful public solver requests and 516 returned pair legs. Every glyph
is included in that traversal. The two new CTests check protocol continuations
and all three source owners/both final links with mutation controls.

These diagnostic results do not replace the pending GCC13.3/glibc2.39/wx3.2.4
target qualification. Records remain partial, no goldens are written, and the
PR stays draft until independent review and target qualification are complete.
