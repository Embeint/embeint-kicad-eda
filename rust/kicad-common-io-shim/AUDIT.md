<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# common.io.application.ui.p001

All seven owned bodies are implemented against KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Topic base is accepted
`1b978f35ff2ab348a979addeb03dfd33517fb099`; draft claim is PR #167.
No moving-upstream source, topic imports or body stubs are used.

| Owned symbol | Complete behavior and successful observation | Remaining qualification |
| --- | --- | --- |
| `CSV_WRITER::CSV_WRITER` | Borrow supplied output stream; comma, quote, LF and empty escape defaults. Default output observed. | Host stream implementations beyond tested profile. |
| `WriteLine` | Original quote replacement, escape containing quotes, delimiter insertion, always quoting, empty row LF, UTF8 explicit length and one Write. Bytes, each OnSysWrite request/count, LastWrite, error and IsOk compared. | Allocation exhaustion is typed, not native bad_alloc injection. |
| `WriteLines` | Rows in order, including empty rows; continues after short writes because WriteLine ignores stream status. Multi-row writes and reset/followup state compared. | Same host qualification as WriteLine. |
| `AutoDecodeCSV` | Scan entire wide input for tab before locale conversion; rapidcsv document constructed before clearing existing output; first-row column count; per-row resize, truncate/pad; explicit-length FromUTF8 per cell; return based on first row. Comments, spaces, CR/CRLF, quoted LF, unbalanced/doubled quotes, NUL, locale failures, ragged rows, BOM and 64KiB parser boundary compared. | Other process locales remain host-provided. Fallible conversion tests preserve partial output/exception order. |
| `fileStartsWithPrefix` | Open with scoped logging suppression, IsOk/Eof order, first ReadLine, Eof-before-empty while test, trim only subsequent lines, StartsWith and close. Actual files/directories/missing paths and exact stream call order compared. | Directory+ignore requests and the precisely identified BOM-selected ten-byte blocked-buffer family are **harness nontermination limits**, separately checked by bounded genuine processes. Corrected adapter compilation and target wx3.2.4 qualification pending. |
| `fileHasBinaryHeader` | Signed length to u64, wrapping offset+header size, signed SeekI argument and boolean result (`-1` continues; zero returns false), zero-filled header buffer, ReadAll and equality, close. Empty headers, seek failures, directories, wrap and partial/EOF reads compared. | Host-specific seek implementations beyond target Linux profile. |
| `fileHashMMH3` | Open without suppressing logging, construct accepted MMH3 seed `68AF835D`, 1024-byte reads, add positive LastRead chunks in order, break on zero count even without EOF, digest, host locale ToString, close; missing open returns none. Exact digests and read/EOF/status sequences compared through 65536 bytes. | No substitute hash. Multi-gigabyte wrap behavior uses accepted MMH3 but is not allocated in the corpus. |

## Boundaries and supporting code

`kicad_io::common_io` is no_std, forbids unsafe and inherits the crate's denied
panic/indexing lints. Every owned input-driven allocation uses try_reserve or
the accepted fallible WxString constructor. Arithmetic reproduces the pinned
64-bit Linux unsigned wrap explicitly on native and wasm32. No filesystem,
process, global mutable state or wx object exists in the portable bodies.

`InputFile`, `FileHost`, `OutputStream`, and `CsvConversions` are explicit host
services, rather than an invented unavailable unit. The file host owns closing
the file; the writer retains a mutable stream borrow. Read/seek errors are
stream results/state, not Rust errors; an Err indicates host/resource failure.
The host supplies wxTextInputStream/wxConvAuto and process locale conversions.
The accepted std::ostream abstraction is deliberately not substituted for
wxOutputStream: it has different sentry, locale, retry and error behavior.

The shim's memory host is a test implementation of these services for the
stated profile. C++ constructs real wxFFileInputStream/wxTextInputStream on a
new disposable filesystem fixture, and a genuine wxOutputStream subclass that
records OnSysWrite. Ten linker wrappers forward unchanged wx service calls,
recording only while this adapter is armed. Inactive calls reach the genuine
wx functions. The adapter and archive follow every accepted adapter/archive in
both executables; there is exactly one compilation of each reference source.

Two additive `csv.h` inline setters are minimum co-ports needed to reach the
owned writer configurations (`common.io.application.thin.replacement.p001` owns that header).
The canonical shared WxString minimum co-port in kicad-map-helpers gains only
`WxString::from_utf8_range`: it reuses the existing strict decoder with an
explicit byte range, retaining NULs and all-or-nothing failure. Existing methods
and the map-helper owned bodies are unchanged. The canonical type's accepted
record is `libs.core.include.core.application.thin.replacement.p001`; this
addition is noted in this unit's notes rather than changing another claim.

`rapidcsv_compat.rs` is a focused compatibility port of rapidcsv 8.87
ParseCsv/Trim/Unquote with exactly the reached options. It is GPL-3.0-or-later
AND BSD-3-Clause, with the complete retained notice in
`rust/kicad-io/src/RAPIDCSV-LICENSE.BSD3` (copied from the pin). It is not a
new extractor unit or a claim to all rapidcsv functionality. HAS_CODECVT is
not enabled by the pinned csv.cpp or rapidcsv CMake target, so no UTF16-file
reopening exception branch exists in this build; there is no catch in the
owned decoder. The parser's other allocation exceptions propagate as typed
errors before clearing output. The qualified glibc ctype behavior is ASCII
space at the byte-parser layer, including its negative-char compatibility.

Harness bounds: at most 131072 items per JSON array, 65536 bytes per file/header,
65536 cells+units per row-vector fixture. Writer steps and wide strings have
the array bound. These are explicit adapter resource refusals, not a portable
definition-domain restriction. Larger inputs remain supported through host
services and fallible allocation subject to the accepted WxString MAX_UNITS.

## Initial evidence and honest status

Current diagnostic run: GCC 15.2.0, glibc 2.43, wxWidgets 3.2.9, strict FP
flags. 1431 public requests, 50 refused controls and 50 successful continuations
give **1531 exact C++/Rust replies, zero mismatches and zero deferrals**, including
stream state and ordered events. Reply SHA256 (canonical sorted JSONL):
`f679e900fae7acbbe8537c63033ce3b58dc8360539254c63b33fbd0bfb82759d`.
30/30 CTests pass, including the genuine bounded liveness probe.

The identical 1531 fresh C++ replies replay in import-free wasm32, checked by
Node v22.22.1 / V8 12.4.254.21-node.35. Scoped Windows Rust tests, fmt, clippy
with warnings denied, portable wasm compilation and Rust 1.85 all-target checks
pass. Policy and unit-accounting checks pass. Shared trigger/planner validation
awaits the parent's accepted infrastructure for genuinely new members.

Local provenance records claim commit `2785c2b7a9` with dirty overlay export;
source hashes bind the actual tested code. It is not clean final-head reference
qualification. The dedicated local root and external evidence directory are
retained for independent review. No golden is created, status remains partial.
Hosted GCC 13.3 / glibc 2.39 / wx 3.2.4 and separate review must qualify the concrete
head, including the guard. All accepted shared and standalone gates remain registered;
this member uses the same runtime refresh, checksum/producer-attempt binding
and attempt-qualified artifacts.

## Incremental text-host correction after review of 683523af

The initial corpus did not cover an incremental conversion defect in the memory
host: whole-file UTF8 validation retroactively changed valid text before an
invalid suffix. This was a P2 finding in the independent source review, not a
production-body mismatch. `src/wx_text_host.rs` now models the persistent
wxConvAuto converter and wxTextInputStream byte buffer. It delays incomplete
BOM/UTF8 prefixes, keeps BOM-selected encodings, changes only future bytes on
Latin1 fallback, retries buffered multiple-character conversions, and preserves
CR lookahead/raw-byte pushback, NUL, read-error and EOF ordering. It reuses the
canonical strict UTF8 decoder. The seven production bodies are unchanged.

The original 1431 case lines remain a byte-identical prefix and all 50 control
records/followups remain byte-identical. Ordinary public cases now include all
five reduced repros, the full 397 file-text sweep, 4301 CSV sweep, 466 additional
writer/header/hash probes and 5680 incremental state cases. There are **12280
public requests + 50 controls + 50 successful followups = 12380 exact native and
import-free wasm replies**, with zero mismatches/deferrals. The original ordered
1531-request stream also passes independently, as do the separate review sweeps.
Four focused host-state tests cover persisted fallback, CR pushback, forced and
incomplete BOMs, and NUL/read-error/EOF state transitions.

The unchanged saved ELF is reused after verification of its binary checksum,
embedded provenance, manifest hash, every overlay hash and pinned reference
source hashes. No C++ build, WSL Rust build, build lock or heavy validation token
was used for this correction. Actual replay remains diagnostic GCC15.2/glibc2.43/
wx3.2.9. Source comparison found v3.2.4/v3.2.9 convauto.cpp and txtstrm.cpp byte
identical; strconv.cpp differs in UTF16 pointer typedef spelling. This source
comparison does not grant target runtime qualification. The wxWindows licence
and LGPL text are retained alongside the host model; the derivative is GPLv3.

See `port/findings/common-io-incremental-text-host-correction.md` for correction
identity, exact counts/hashes and retained evidence. The unit remains partial,
without a golden; a fresh independent review and hosted target validation are
still required. Earlier evidence above remains historical rather than a claim
that the reviewed host was already correct on the newly supplied inputs.

## Ordinary-file liveness accounting after review of 7682eb8e

The recheck found a second nontermination family: a UTF8 BOM followed by seven
`FF` bytes fills the ten-byte converter buffer without producing a character.
Subsequent reads retry those same bytes with READ_ERROR and EOF false; the
unchanged production while loop never reaches the prefix comparison. Bytes
following that blocked prefix are never read. This is not undefined input, an
`Unported` call, or a false return value.

Both test adapters now reserve only that exact ten-byte prefix, with mode=file
and ignore=true, as a liveness refusal. The production bodies and text-host
model remain unchanged. Four appended controls cover empty/nonempty prefixes
and files with/without trailing readable bytes, each with a successful followup.
Ten appended ordinary cases preserve finite nine-byte, ignore=false and
already-nonempty-line neighbours. All original 12280 public and 50 control lines
are unchanged prefixes. The conservative generated short-fragment sampling is
not a claim of exhaustive arbitrary-file liveness.

The standalone genuine probe already accepts any file path. The CTest driver
now checks three cases: directory, blocked ordinary file, and blocked ordinary
file with a readable suffix. For each it records three empty/read-error/non-EOF
transitions, then kills/reaps only its own looping helper after 0.25 seconds.
The target gate requires all three exact records on wx3.2.4/glibc2.39; a legacy
directory-only report and the actual local diagnostic report cannot pass.

Saved genuine diagnostic probes confirm all three loops. All 12290 finite
public requests plus the original 50 control pairs (12390 replies) still match
the unchanged saved oracle. Rust additionally passes all 54 control pairs.
Compilation/replay of the four new C++ adapter refusals, current full CTest,
target qualification and a fresh independent recheck remain pending. See
`port/findings/common-io-bom-prefix-liveness.md` for the current validation scope.

## Current compiled validation at 7920067339

The newly built genuine adapter now passes all **12398** replies: 12290 public
successes, 54 exact refusals and 54 immediate successful followups, with zero
mismatches/deferrals. All 30 current CTests pass, including the directory and
both malformed-BOM file liveness probes. The complete fresh C++ stream also
agrees in import-free wasm. Reply SHA256 is
`7a08d796650f43bee461038f6fe86b9c3cd61a0499a0ef3e7035153081eca468`.
This supersedes the pending *local* compiled-guard/CTest work in the historical
paragraph above; it does not supersede target qualification or fresh review.

The clean compiled source is `7920067339a44e16f4763a5f72590b1b0724f285`,
tree `0ad7945925f26411adf6d14b7468e261a26b77f9`; all raw pinned/overlay,
manifest, embedded provenance, launcher and runtime hashes were bound. The
new ELF hashes to
`23338e98d2f6b298a11a376987a0b5c5accda2f72a7a25e8abe604cef78bd490`.
All three exact liveness identities/traces pass their diagnostic structural
check, and the actual wx3.2.9/glibc2.43 report correctly fails the strict target
gate with exit 1. Unit status remains partial, without a golden. See
`port/findings/common-io-compiled-validation.md` for complete current evidence,
toolchains, preserved old artifacts and remaining gates.

## Hosted target directory host correction

The hosted glibc2.39/wx3.2.4 oracle returns INT64_MAX for a directory length;
the newer diagnostic host returned -1. The native test host now models the
qualified target. All 12,290 saved target public replies match, including258
previous failures; the seven production bodies and every input are unchanged.
Two focused regressions protect length events and the large-offset early return.
All 12,398 native/wasm rows match using saved target public and retained diagnostic
control replies, with those origins kept explicit. Prior 30 CTests and diagnostic
full-replay evidence remains historical; current live target CI/review is pending.
See port/findings/common-io-target-directory-length.md.
