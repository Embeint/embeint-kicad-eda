<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Math util JSONL adapter

Native runner for `libs.kimath.src.math.util.application.ui.p001`. Portable code
is in `kicad-math/src/math_util.rs`. See [AUDIT.md](AUDIT.md) for source behavior,
platform profiles, wx host design and downstream handoff. Status is **partial**.

Each request is `{"unit":"libs.kimath.src.math.util.application.ui.p001",
"case":"name","input":{...}}`; identity and schema checks follow the existing
strict oracle protocol. Inputs have exactly the fields below. JSON integer
literals retain all bits; floats, booleans and out-of-range integers are refused.
Integer `-0` is accepted as zero, including for unsigned inputs; `-0.0` remains a
floating-point input and is refused. Raw-token tests preserve this distinction.

| op | Other fields | Result |
| --- | --- | --- |
| `hypot_wide` | `x`, `y`: full u64 | `{"value":<u64>}` |
| `rescale_i32` | `numerator`, `value`, `denominator`: full i32 | `{"value":<i32>}`; zero denominator refused |
| `rescale_i64_int128` | Same, full i64 | `{"value":<i64>}`; Linux int128 profile; zero denominator refused |
| `log_debug` | `format`: printable ASCII and newline with only `%%`, `%lld`, `%f` conversions; `args`: up to four `{"lld": i64}` or `{"f": hex bits}`; `log_level`: 0 to 10000 (`wxLog::SetLogLevel` for the call); `logging`: bool (`wxLog::EnableLogging`) | `{"kimath_log": [...]}`: the `wxLog` records that reached the log target |
| `log_overflow` | `bits`: 16 lowercase hex digits for binary64, `type_name`: string (a C string: it ends at the first NUL) | `{"kimath_log": [...]}`: the `wxOnAssert` calls |

A `kimath_log` entry is `{"call": "wxOnAssert", "line", "function", "condition", "message"}`
or `{"call": "wxLog", "level", "message", "line", "function", "component"}`. The shim's
default host records and returns, as the reference process does; `--kimath-log=deferred`
selects the production host, which defers at the first wx call. The callers' shims include
`src/kimath_log.rs` and report the same entries in their replies (see AUDIT.md).

The main corpus contains **11,605 cases**: 10,656 arithmetic cases (2,504 hypot and
4,076 of each rescale width) and 949 logging cases (`log-*`). It includes full-width boundary grids, both unsigned wrap
transitions, halfways, odd/negative divisors, narrowing, amplification and
fixed-seed generated inputs (LCG seed `0x64a17e0328bd591f`). The logging cases cover
every Linux typeid name `KiROUND` passes, empty, NUL-truncated and non-ASCII names, specials and
NaN signs, every target's limits, sixth-digit ties and carries, a binade sweep and fixed-seed bit
patterns (seed `0x2f6b1c94a3d07e55`), the rescale format at the int64 limits and every relevant
log level with logging on and off. The separate control fixture contains **453 refusals**
(42 for the logging grammar, arguments and undefined format/argument mismatches); each is
followed by a successful arithmetic request in the process test.

This separation follows the existing harness: ordinary oracle errors and native
oracle deferrals are failures in a numerical difftest. Controls therefore run as
CTest `oracle-math-util-inputs`, Rust shim unit tests, and the hosted script below.
None are counted as successful comparisons. No golden is proposed or blessed.

```sh
python3 rust/kicad-math-util-shim/generate_cases.py --check
cargo test --locked --manifest-path rust/Cargo.toml -p kicad-math -p kicad-math-util-shim -j2
cargo build --locked --manifest-path rust/Cargo.toml -p kicad-difftest -p kicad-math-util-shim -j2
cargo build --locked --manifest-path rust/Cargo.toml -p kicad-math-util-shim --release -j2
bash rust/kicad-math-util-shim/hosted_validation.sh ORACLE_BUILD_DIR OUT_DIR
```

The existing `rust-port.yml` builds the real pin's kimath library and this C++
adapter, runs native CTest controls, then automatically builds the registered
shim and compares every arithmetic case live. No workflow settings or source pin
changes are needed. The optional hosted script adds release comparison, byte
comparison between Rust profiles, controls through both programs and binary hashes.
[VALIDATION.md](VALIDATION.md) distinguishes completed evidence from pending runs.
