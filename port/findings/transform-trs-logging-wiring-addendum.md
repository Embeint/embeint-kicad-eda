<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# transform_trs.cpp: wiring to the util.cpp logging host (addendum)

Addendum to `port/findings/transform-trs-source-port.md`, whose deferral section it supersedes.
Unit `libs.kimath.src.geometry.transform_trs.application.ui.p001`, wired to the logging bodies of
`libs.kimath.src.math.util.application.ui.p001` (PR #111). Not a reference defect.

## What changed

Every integer result of `TRANSFORM_TRS` (`Apply( VECTOR2I )`, `InverseApply( VECTOR2I )`,
`RescaleAround`) ends in `VECTOR2I( KiROUND( r.x ), KiROUND( r.y ) )`. A saturating `KiROUND` logs
through `kimathLogOverflow`, whose `wxFAIL_MSG` the reference process answers by printing and
returning, so the oracle returns the clamped coordinates. These members now have `_with`
variants taking the `KimathLog` host; the plain members keep the production `PINNED_LOG`, which
defers at `wxOnAssert`. The shim supplies the recording host by default (`--kimath-log=deferred`
selects production), and the oracle adapter is registered through `kimath_log::Logged`, so a
reply whose request logged carries the `wxOnAssert` calls in call order.

## Log order

GCC 13.3 evaluates the `VECTOR2I` constructor's arguments right to left, so `y` is rounded and
logged before `x` (the source port's disassembly, already reproduced by `round_xy`). Of the 1,609
logging replies, 927 log one call and 682 log two (both components saturate); 510 of those 682
log two different messages (for example a positive and a negative overflow, or a NaN and a finite
overflow), so the order is observable, and they compare exactly.

## Counts

| Operation | Deferrals before (`kimathLogOverflow`) | After, recording host | Production host |
| --- | ---: | ---: | ---: |
| `apply_i` | 759 | 0 | 759 at `wxOnAssert` |
| `inverse_apply_i` | 694 | 0 | 694 at `wxOnAssert` |
| `rescale_around` | 156 | 0 | 156 at `wxOnAssert` |
| Total | 1,609 of 8,332 | 0 | 1,609 |

No continuation cases were needed: the existing corpus already reaches the rounding of every
integer result with one and with two distinct calls. Case IDs, the generator and the 142
controls are unchanged (the only undefined operation, `RescaleAround`'s `int` difference,
precedes any rounding).

The unit stays `partial`: the production wx host is unported, so production calls that saturate
still defer, explicitly.

## Evidence

Local diagnostic run on the merged head `3f8d61ed1f` (base `rust@fb52681bc7`): WSL with the
extracted Ubuntu GCC 13.3 (`13.3.0-6ubuntu2~24.04.1`), host wx 3.2.9 and glibc 2.43, the hosted
`GLIBC_TUNABLES` and `fma` bound to the locked glibc 2.39 libm (oracle SHA-256
`8aa55e93f76b...f309`, CTest 17 of 17).

- Recording host: 8,332 of 8,332 compared, 0 deferred, 0 failures. Every reply equals the
  oracle's after canonical key ordering; the raw lines differ only in object key order (the
  shim's map keeps insertion order, the oracle's sorts; 1,884 lines, 275 of them replies without
  logged calls that the wiring does not change).
- Production host (`--kimath-log=deferred`): 6,723 compared, 1,609 deferred at `wxOnAssert`,
  0 failures.
- 142 controls refused identically by both programs; the generator's `--check` passes.
- Every case and control replays identically in import-free wasm (Node 22).

Hosted CI (GCC 13.3, glibc 2.39, wx 3.2.4) is the reference.
