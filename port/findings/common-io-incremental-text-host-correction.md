<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Incremental file-text host correction

This is an implementation correction following the independent P2 review of
local unpublished commit `683523af3f68e24100010a4239a32cf2158bdcee`, tree
`cc974e9a06d51156584486e825aae8303b0cea08`. It is not a new independent review
or a target-reference qualification. Unit `common.io.application.ui.p001`
remains partial, with no golden. Source publication remains coordinated with
the parent and accepted infrastructure only.

The memory host formerly validated an entire file as UTF8 before reading its
first line, falling back to Latin1 for the entire file on any invalid suffix.
That changed already valid text retroactively. A per-line validation would
still fail the second example below. Genuine wxConvAuto converts progressively
and can switch its converter only for the current/future bytes, while a BOM
prevents fallback.

All five reduced counterexamples are retained as ordinary successful public
cases (`review-reduced-0` through `review-reduced-4`):

| File bytes | Prefix units | Ignore whitespace | Genuine result |
| --- | --- | --- | --- |
| `c3a90aff` | `[233]` | false | true |
| `c3a9ff0a` | `[233]` | false | true |
| `efbbbf61ff0a` | `[97,255]` | false | false |
| `efbb` | `[239]` | false | false |
| `0ac3a9ff0a` | `[233]` | true | true |

`rust/kicad-common-io-shim/src/wx_text_host.rs` now models persistent encoding
selection, partial BOM detection, delayed UTF8 fallback, forced BOM encodings,
the ten-byte text-stream decoder buffer, retry after a multi-character
conversion, and raw-byte pushback after CR lookahead. NUL terminates ReadLine
with READ_ERROR when EOF is false; an actual EOF is checked first and replaces
the read error. UTF8 decoding reuses the accepted WxString explicit-range
decoder, including its nonstandard accepted forms. UTF16 models the genuine
surrogate helper, including its first-surrogate range quirk; UTF32 preserves
the signed wide units. No whole-file or whole-line validity decision remains.

All seven production bodies, shared WxString methods and C++ oracle files are
byte-unchanged from the reviewed checkpoint. The existing directory
nontermination guard and all controls/followups are unchanged; no new refusal
or excluded finite counterexample was introduced. Arbitrary generated fragments
with ignore-whitespace enabled are short enough to terminate at physical EOF;
the ten-byte converter behavior itself is preserved, rather than bypassed.

The generated public corpus retains the original **1431 lines byte for byte**
as its prefix and adds 5 reduced requests, the exact 397-request review file-text
sweep, the exact 4301-request review CSV sweep, the 466-request review
writer/header/hash sweep, and 5680 additional incremental state cases. These
cover invalid suffixes before/after LF, incomplete BOMs and terminal sequences,
forced UTF8/UTF16/UTF32, CR lookahead, embedded NUL and multiline state.
All 50 control records and their successful continuations remain byte-identical.

Fresh diagnostic results:

| Validation | Actual result |
| --- | --- |
| Expanded public corpus | 12280 successful C++/Rust comparisons |
| Controls and same-process followups | 50 exact refusals + 50 exact successes |
| Full native stream | 12380 exact replies, zero mismatches or deferrals |
| Original ordered stream | 1531 exact replies, separately rerun |
| Separate review sweeps | 397 file-text + 4301 CSV + 466 other, zero mismatches |
| Import-free wasm | All 12380 fresh C++ replies agree; zero imports |
| Scoped Rust tests | 4 new host-state + 11 IO + 8 map-helper tests pass |
| Formatting, clippy -Dwarnings, Rust1.85.0 all-target check | Pass |
| Deterministic generator | 12280 cases / 50 controls reproduced exactly |

Canonical sorted fresh C++ reply JSONL SHA256:
`46b50dc1ec90bfc17836479d6850c60e60f7bd22196887dab05d0d4a06018a33`.
Public case SHA256:
`5bd10d89366bcc0cd41532f62621c40d89cf18bd3ec1521ebda3684e916394b3`.
Unchanged control SHA256:
`b70dff617ec1d1c6539e147dcc671936ecc14acf26d27f357702b2aa1cd5d1b9`.

The saved genuine ELF SHA256 is unchanged:
`67444cf735d7c58e884ad34e878a93a93a57e59058b69b46903d839fbb1c6da9`.
Before reuse, its checksum, embedded provenance, manifest digest, every compiled
overlay hash and genuine pinned source hashes were checked. Reference KiCad pin
remains `4cf939778df04d2b747bb2c4714fc5014a7565c7`; no moving source, duplicate
archive, wrapper change or reference replacement was introduced. The original
30/30 CTest result is retained historical evidence; it was not rebuilt or rerun
for this Rust-host-only correction.

Actual replay runtime is WSL x86_64, GCC15.2 provenance, glibc2.43, wx3.2.9,
with the accepted SSE2 tunables. Fresh Rust is native Windows, rustc1.99.0;
wasm executes on Node22.22.1 / V8 12.4.254.21-node.35. Local provenance still
names the claim revision with dirty-overlay export. Hash equality proves reuse
of the unchanged genuine C++ code, not clean final-head hosted qualification.

wxWidgets v3.2.4 and v3.2.9 `convauto.cpp` SHA256 is
`fae909253a58cb9de18122204a05c8b96bad6a1ad4a59b7907fa8918ea4de88a`;
both `txtstrm.cpp` versions hash to
`5cb825a8fee1422612b871fc5e2dc0943604df490690400cfa014d31529a54bf`.
`strconv.cpp` differs in UTF16 pointer typedef spelling. Source comparison and
diagnostic execution do not certify wx3.2.4 runtime behavior. Hosted target
validation, including the existing liveness gate, and a fresh independent
review of the corrected concrete head remain required.

The new host derivative retains wx copyright attribution, the wxWindows licence
and underlying LGPL text (`WX-LICENSE.txt`, `WX-COPYING.LIB`) and is distributed
under GPL-3.0-or-later as LGPL section 3 permits. It is a test host service, not
an invented extractor unit. No child agent, heavy WSL build, lock acquisition,
parent private runtime change or upstream publication was performed.

Correction evidence, original-order replies, separate sweeps, source/runtime
bindings and fresh native/wasm binaries are retained under
`C:/Users/KarlVonRichter/.t3/common-io-correction`. The independent review's
original artifacts and the prior genuine evidence directory remain untouched.
