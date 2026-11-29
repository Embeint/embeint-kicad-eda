<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Validation evidence

Implementation base: `eb4cd4724ff6f5fa2119c86248c1a4beb4847451` on official
`origin/rust`; native source pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

Initial tested implementation revision:
`012e8c9ac61bfd7ab5a61b2301c395494324ab87`. The final evidence commit adds only
logs and documentation on top of that implementation. Official `origin/rust`
was fetched again after these reruns and still equals the accepted base.

Local validation on Darwin 25.5.0 arm64, rustc/cargo 1.96.1, capped at `-j2`:
20 tests across kicad-math and the shim passed in both debug and release.
`cargo fmt --all --check`, scoped clippy `--all-targets -- -D warnings`, locked
wasm32 `cargo check -p kicad-math`, `validate_units.py`, deterministic generator
check and `git diff --check` passed. Debug and release binaries each passed 411
refusals, 7 explicit host deferrals and 418 successful continuation calls. All
10,656 arithmetic reply lines were byte-identical between Rust debug/release:
SHA-256 `db9fe1117b870099b21d457e108643017a91a819cf5eec665fcd3bf637b688de`.
Commands, exits, binary/corpus hashes and results are committed under
[validation/2026-11-24-012e8c9ac6](validation/2026-11-24-012e8c9ac6/summary.json).
The C++ adapter additionally passed a Clang C++20 syntax-only check with
`-Wall -Wextra -Werror`, using a temporary empty config.h. This checks the adapter
against the pinned-equivalent util.h, not a real wx build or any native results.
No local C++ result is claimed: this workstation has no wx-config; the audited
oracle intentionally builds on Linux. No Windows/WSL process or full KiCad build
was started.

Hosted Linux live arithmetic comparison and native controls are pending on this
PR's head. Registration uses the existing `rust-port.yml`/partial-unit path.
Expected fixture sizes (not claimed runtime passes): 10,656 real arithmetic
results, 411 refusal controls, 7 explicit logging transport deferrals and 418
successful post-control continuations. The script also supports debug/release
comparison when those binaries are built; its availability is not execution evidence.

## Signed-zero input review follow-up

Independent review of `63ab599c6bb4e727ea567d7ffdbef34296e81f97` found that
the Rust unsigned parser rejected literal integer `-0`, while an isolated native
guard probe accepted it. The follow-up accepts checked nonnegative signed
integers as well as unsigned integers. It changes no arithmetic body or corpus.
Native guard-probe evidence is distinct from full native arithmetic execution.

On macOS arm64 / Rust 1.96.1, with `-j2`, the follow-up working tree based on
that reviewed head passed both shim tests in debug and release, including the
full 10,656-case success accounting and original refusal/deferral accounting.
Each newly built binary passed the process controls (411 refusals, seven host
deferrals and 418 continuations), three raw literal integer `-0` successes and
four raw floating-zero/negative-integer refusals. Scoped all-target clippy with
warnings denied and workspace formatting passed. The native CTest uses the
same raw-token process controls.

## Hosted execution

Hosted run 45394757102 (Ubuntu x86-64, `rust-port`) at head
`9f949fa3c3739a07ca39b04ab0a3780a712802cb` passed CTest `oracle-math-util-inputs`
and the live comparison: mode `partial`, 10,656 of 10,656 cases compared, zero
failures. Oracle and Rust output SHA-256 both equal the locally recorded
`db9fe1117b870099b21d457e108643017a91a819cf5eec665fcd3bf637b688de`. An independent re-review at that head found no defects.
The later base sync (`rust@1313250cd0`) brings only CI workflows and runner/MCP
documentation; its own hosted run is the merge gate.

## Accepted matrix-port integration

The parent merged accepted `origin/rust@1ac339f229d8ccb8ccb297f489493622903cc468`
after PR50 landed. Cargo's member/package lists retain both shims, and the math
module list retains `math_util` alongside every accepted matrix/trig/generated
module. The real matrix-before-hash oracle link order is preserved. The accepted
numerical implementations, cases, goldens and evidence are unchanged.

On the integrated working tree, macOS arm64 / Rust 1.96.1, `cargo test --locked`
for math, math-shim, math-util-shim and hash passed 78 tests, with two full-reference
tests ignored. Utility/math clippy with all targets and warnings denied, portable
math wasm32 checking and workspace formatting passed. Broader clippy including
the accepted matrix shim reports its pre-existing `nonminimal_bool` warning under
Rust 1.96.1; the same full scoped command passes under Rust 1.99.1, used for the
accepted matrix implementation. No matrix source was changed to address this
tool-version difference. Combined current-head native CI remains pending.

## Logging bodies and caller wiring

Base: accepted `origin/rust@a8c7c72535`. Local diagnostic run in WSL with the extracted Ubuntu
GCC 13.3 toolchain (`13.3.0-6ubuntu2~24.04.1`), the host's wx 3.2.9 and glibc 2.43, the hosted
`GLIBC_TUNABLES` and `fma` bound to the locked glibc 2.39 libm. Hosted CI (GCC 13.3, glibc 2.39,
wx 3.2.4) is the reference; these counts are diagnostic.

- This unit: 11,605 cases, 11,605 compared (10,656 arithmetic, 949 logging), 0 deferred, 0
  failures; CTest `oracle-math-util-inputs` and `test_math_util_inputs.py` on both programs:
  453 refusals, 0 host deferrals, 453 continuations. The oracle's and Rust's replies to the
  logging cases are byte-identical.
- Callers, `kimathLogOverflow` deferrals before and after: trigo.h
  (`libs.kimath.include.application.ui.p001`) 109 -> 0, 4,693 of 4,693 compared; EDA_ANGLE
  header (`libs.kimath.include.geometry.application.ui.p001`) 1,096 -> 0, 22,151 of 22,199
  compared (48 `GRID_GEOMETRY::Area` remain); util/BOX2 (`libs.kimath.include.math.application.ui.p001`)
  1,447 -> 0, 16,060 of 16,074 (8 new continuation cases; 14 other-owner deferrals remain);
  VECTOR2 (`libs.kimath.include.math.application.ui.p002`) 40 -> 0, 11,799 of 12,230 (22 new;
  431 other-owner deferrals remain); CIRCLE 6 -> 0, 4,883 of 4,978 (95 other remain); ELLIPSE
  100 -> 0, 2,224 of 2,224; trigo.cpp 56 -> 0, 5,953 of 5,987 (34 other remain). Every caller
  has zero failures. 2,854 deferrals in all now compare, with their logged calls.
- Controls: trigo.h 397 and trigo.cpp 260 (18 that were "after Rust deferral" now refuse
  identically), CIRCLE 84, ELLIPSE 249, shape headers 484, seg 1,887, distribute 679, util/BOX2
  19, geometry 7 + 6: all agree on both programs. Every generator's `--check` passes.
- Shim tests replay each caller corpus with both hosts: replies without logged calls are
  identical, and each reply with calls defers at this unit's `wxOnAssert` under the production
  host.
- `cargo +1.85 check --locked --workspace --all-targets`, workspace clippy with warnings denied,
  `cargo test` of every affected crate and `kicad-math` for wasm32 pass.

The unit stays partial: the production wx host defers (no unit ports it), and the MSVC and
no-int128 `rescale<int64_t>` profiles remain unported. There is no golden. See AUDIT.md for the
per-symbol evidence/gap table and `port/findings/math-util-logging-callers.md` for the orders
the caller comparison exposed.

## Debug format review follow-up

The independent review of `8ffd220e98` found that the adapters refused defined `kimathLogDebug`
calls and the portable formatter called them undefined. The bodies now format through glibc's
`vswprintf` as wx 3.2.4 does (`port/findings/math-util-debug-format.md`). Base: accepted
`origin/rust@bfd1ff35e8` (PR #107 merged with a merge commit). Tested commit:
`59e3242486`; the commit after it adds only records.

- Reference harness (diagnostic): the oracle adapter and the pinned util.cpp compiled with the
  extracted Ubuntu GCC 13.3 against wx `3.2.4+dfsg-4build1`, run under the extracted glibc
  `2.39-0ubuntu8.12` (libc SHA-256 `755a371e...e09a`) with the hosted `GLIBC_TUNABLES`: all 24,828
  cases and 548 controls give the Rust shim's replies.
- Local oracle build (WSL, extracted GCC 13.3, host wx 3.2.9 and glibc 2.43, hosted
  `GLIBC_TUNABLES`, `fma` bound to the locked glibc 2.39 libm; oracle SHA-256
  `8a4586364e45...d1b8`): CTest 17 of 17. This unit: 24,828 of 24,828 compared, 0 deferred, 0
  failures; `test_math_util_inputs.py` on the oracle, debug and release shims: 548 refusals and
  548 continuations each; oracle, debug and release replies byte-identical; every case and
  control replays identically in import-free wasm (`examples/corpus_parity.rs`, Node 22).
- Callers rerun with the same oracle, unchanged from the previous head: trigo.h 4,693 of 4,693
  (397 controls); EDA_ANGLE header 22,151 of 22,199 (48 `GRID_GEOMETRY::Area`; 7 controls);
  util/BOX2 16,060 of 16,074 (19 controls); VECTOR2 11,799 of 12,230; CIRCLE 4,883 of 4,978
  (39 `wxOnAssert`, 56 vector NaN; 84 controls); ELLIPSE 2,224 of 2,224 (249 controls);
  trigo.cpp 5,953 of 5,987 (34 vector NaN; 260 controls); shape headers 4,068 of 4,255 (484
  controls); seg 9,503 of 9,503 debug and release (1,887 controls); distribute 2,758 of 2,758
  (679 controls); geometry pure p001 (PR #107) 7,269 of 7,635 (366 `SHAPE_ARC` constructor; 1,127
  controls). Zero failures throughout; no caller defers at `kimathLogOverflow`;
  `check_caller_regressions.py` retains every accepted VECTOR2 and EDA_ANGLE result. Every
  caller's wasm replay agrees.
- The five touched generators pass `--check` and rewrite byte-identical files on Windows (Python
  3.12) and Linux (Python 3.14). `check_goldens_policy.py --base origin/rust` passes.
- On the full archived tree in WSL with the CI toolchain (Rust 1.99.1): workspace `cargo fmt
  --check`, clippy with warnings denied and `cargo test` (659 passed, 0 failed, 6
  reference-dependent tests ignored); `cargo +1.85 check --locked --workspace --all-targets`;
  `check_goldens_policy.py --wasm` and `--ci --require-phase0` (43 unit reports, 0 failures;
  phase 0 complete, 1,801 validated records).

Hosted CI on the pushed head is the reference; these runs are diagnostic.

## transform_trs.cpp integration

Base: accepted `origin/rust@fb52681bc7` (PR #114, the transform_trs.cpp source port, merged after
this change was approved). Tested commit: `3f8d61ed1f`; the commit after it adds only records.
Local diagnostic run in WSL: extracted Ubuntu GCC 13.3 (`13.3.0-6ubuntu2~24.04.1`), host wx 3.2.9
and glibc 2.43, hosted `GLIBC_TUNABLES`, `fma` bound to the locked glibc 2.39 libm (oracle SHA-256
`8aa55e93f76b...f309`, CTest 17 of 17). Hosted CI is the reference.

- transform_trs (`libs.kimath.src.geometry.transform_trs.application.ui.p001`):
  `kimathLogOverflow` deferrals 1,609 -> 0 (759 Apply, 694 InverseApply, 156 RescaleAround);
  8,332 of 8,332 compared, 0 failures; 142 controls agree on both programs; wasm replay agrees.
  With `--kimath-log=deferred` the same 1,609 defer at `wxOnAssert` and 6,723 compare. 682
  replies log two calls, 510 of them two different messages, all y before x.
- This unit: 24,828 of 24,828 compared, 0 deferred; `test_math_util_inputs.py`: 548 refusals,
  548 continuations.
- Callers rerun with the same oracle, unchanged from the previous head: trigo.h 4,693 of 4,693
  (397 controls); EDA_ANGLE header 22,151 of 22,199 (7 controls); util/BOX2 16,060 of 16,074
  (19 controls); VECTOR2 11,799 of 12,230; CIRCLE 4,883 of 4,978 (84 controls); ELLIPSE 2,224 of
  2,224 (249 controls); trigo.cpp 5,953 of 5,987 (260 controls); shape headers 4,068 of 4,255
  (484 controls); seg 9,503 of 9,503 (1,887 controls); distribute 2,758 of 2,758 (679 controls).
  The units merged since the approval reach no logging KiROUND and are unchanged: geometry pure
  p001 7,269 of 7,635 (366 `SHAPE_ARC` constructor; 1,127 controls), shape_line_chain headers
  4,053 of 4,256 (203 shape_line_chain/collision owners; 1,548 controls), line.cpp 3,888 of
  3,888 (489 controls). Zero failures throughout; every remaining deferral names another owner.
- Workspace (Rust 1.99.1): `cargo fmt --check`, clippy with warnings denied, `cargo test` (696
  passed, 0 failed, 6 reference-dependent ignored); `cargo +1.85 check --locked --workspace
  --all-targets`; `check_goldens_policy.py --base origin/rust` and `--wasm` pass;
  `validate_units.py` passes; `check_goldens_policy.py --ci --require-phase0` (45 unit reports, 0
  failures; phase 0 complete, 1,801 validated records).
