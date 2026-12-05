# Ordinary-file prefix liveness accounting

The independent recheck at local `7682eb8e1654ac477760714570b07a912aaa530a`
found no terminating mismatch in 203645 comparisons, but found an unaccounted
ordinary-file loop. This updates the earlier directory-only liveness limit.

```json
{"unit":"common.io.application.ui.p001","case":"regular-file-decoder-buffer-loop","input":{"op":"prefix","mode":"file","bytes":"efbbbfffffffffffffff","prefix":[],"ignore":true}}
```

The UTF8 BOM and seven invalid bytes fill wxTextInputStream's ten-byte buffer.
No character is produced, no additional byte is consumed, READ_ERROR remains
set and EOF remains false. `IO_UTILS::fileStartsWithPrefix` keeps reading empty
lines. Adding readable trailing bytes cannot help because they are never read.
The faithful Rust production function and host model exhibit the same loop.

The adapter guard is limited to mode=file, ignore=true and that exact ten-byte
byte prefix. No blanket length, encoding-error or whitespace-mode guard was
added. Four new controls retain the looping requests with empty/nonempty
prefixes and with/without a readable suffix. They are explicitly classified
`harness_nontermination`; the transport's invalid_input refusal is not a claim
of undefined C++ behavior or a successful negative result. Every control has
an immediate successful continuation. Ten new ordinary successful requests
exercise the finite nine-byte neighbour, ignore=false and a successfully
decoded character before the malformed buffer.

The original 12280 public lines and 50 controls remain byte-identical prefixes.
All seven portable production bodies, the incremental text host, pinned sources
and real reference calls are unchanged. No golden was added.

The existing standalone genuine liveness executable accepts arbitrary paths.
The updated test driver uses it for a directory and two ordinary files. Three
empty/read-error/non-EOF transitions are recorded before a separate owned
helper is allowed to loop for 0.25 seconds, killed and reaped. The target gate
now requires all three exact probe identities/traces on wx3.2.4/glibc2.39. It
rejects directory-only, missing/duplicate probes, altered traces and the actual
diagnostic runtime. Synthetic schema checks do not qualify any runtime.

Validation performed without a heavy build or shared lock:

- All three bounded genuine diagnostic probes reproduce the loop. The preserved
  standalone executable SHA-256 is
  `d625cf71aa8fcfed4c9b122fe8bb72a4907eb37b5159cf6d053d1694cb8a532d`.
- All 12290 finite public requests and the original 50 control pairs compare
  exactly with the saved genuine oracle: 12390 replies, zero mismatches.
- Rust passes all 12290 public requests and 54 control pairs, including baseline-
  checked successful continuations: 12398 replies, zero deferrals.
- All 12398 fresh Rust-native replies agree with import-free wasm under
  Rust1.99.1 / Node22.22.1 / V8 12.4.254.21-node.35. This includes the four new
  Rust adapter refusals; it is not compiled C++ evidence for those new refusals.
- Scoped tests, fmt, clippy with warnings denied, Rust1.85.0 checks and generator
  verification, all 47 live filters and unit accounting pass. The shared filter
  was regenerated to include this unit's corpus and controls. Further evidence
  is retained with this correction.

These results use diagnostic GCC15.2 / glibc2.43 / wx3.2.9. The saved main oracle
predates the new adapter guard; its ELF is not represented as a corrected-adapter
build. Compiled C++ validation of all four new guard refusals, a current full
CTest run, target qualification and a fresh independent recheck remain pending.
The previous 30/30 CTest result is historical. Unit status remains partial.

Evidence, replay script, saved standalone probe, bounded trace/PID records,
requests and replies are retained under `%TEMP%/common-io-liveness-correction`.
The prior implementation and independent-review evidence remains untouched.
Reference defect details are in `port/upstream-issues/common-io-prefix-bom-loop.md`;
no upstream submission was made. This guard family is deliberately precise and
does not prove liveness for every possible malformed byte string.

Accepted CI infrastructure was merged from `rust` at
`00d721e0b2e5feb2a8dd6133785c1906219f3d70`. The actual new-member derivation
then exposed that this reusable job did not name its unit in the job text.
The job now supplies the explicit, validated owning-unit argument to the same
full replay driver. Derived filters include the unit, adapter, corpus and
controls; 12 planner, 14 transport and 16 trigger tests pass. No predecessor
workflow was invented and no shared planner rule was changed.
