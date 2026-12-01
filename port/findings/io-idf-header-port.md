# IDF header port and evidence limits

The portable crate `rust/kicad-io-idf` owns the three IDF headers at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The function-by-function evidence
table and dependency boundaries are in `rust/kicad-io-idf-shim/AUDIT.md`.

The following hashes identify the raw pinned Git blobs. The preserved local
comparison instead compiled native Windows Git archive exports converted to CRLF
by the workstation's Git settings. All six IDF files match their raw blobs after
newline normalization, but those compiled bytes are not raw-blob evidence.
Raw pinned header SHA-256 values:

| Header | SHA-256 |
| --- | --- |
| `idf_common.h` | `94f1e9b86187bcb9479caa7606f220012fd815fc002c52d79cfaae5852d23bbc` |
| `idf_helpers.h` | `d352783cbe9200a45803a444bc977ec7002872b18e0d407bb9651dfdcb015082` |
| `idf_outlines.h` | `93d4ea4b7b489a31e676aac3b222b82b54a76a8504c950bfa2b2c63d9f420535` |

The preserved implementation incorrectly assumed that an outline could never
contain a null segment. Its public pointer-reference accessors and iterators can
store null without invoking `push`; `delete nullptr` is defined. The representation
now preserves null segments, with additive pointer read/write/clear cases. Only
empty front/back and invalid iterator writes are classified as undefined on the
tested call paths. The complete program is syntactically validated before any
step runs, preserving malformed-after-undefined controls.

Local validation uses GCC 13.3.0 (Ubuntu 13.3.0-6ubuntu2~24.04.1), contraction off,
no fast math, hosted CPU tunables and the supplied glibc 2.39 libm preload. The
system is WSL Ubuntu with glibc 2.43 and wxWidgets 3.2.9. This is local diagnostic
evidence, not a claim that the hosted GCC 13/glibc 2.39/wx 3.2.4 environment has
already passed. No owned inline body calls libm, performs nontrivial floating-point
arithmetic, or invokes wx assertions. Out-of-line geometry and stream formatting
remain typed actual-owner deferrals. The live workflow repeats the genuine
comparison on Ubuntu 24.04; CI and independent review remain required.

The fresh local canonical difftest reports 474 cases: 472 exact comparisons,
2 Rust deferrals (drill/board out-of-line constructors), zero failures, zero
unprocessed cases, zero run faults and zero extra replies. Every C++ case returns
a genuine result; `verify_report.py` accepts the per-case accounting. All 49
controls agree exactly in both programs, including the malformed constructor
controls. The original 470 cases are preserved byte for byte. No golden is written.

Focused fmt, clippy with warnings denied and all 11 Rust tests pass. The full
workspace `cargo +1.85 check --locked --workspace --all-targets` passes, as do
locked metadata in the main and libm-wasm workspaces, every portable crate's wasm
build, deterministic generator checks, unit/source accounting and golden policy
against `origin/rust`. The import-free wasm runtime agrees with all 523 freshly
executed Windows-native replies. Node is 22.22.1 / V8 12.4.254.21-node.35.
The new live workflow passes actionlint; all 74 workflow filters are regenerated.

The integrated harness initially exposed a synthetic IEC60664 audit fixture that
omitted the new required IDF archive. Its complete source/archive fixture and
expected compilation count are updated without weakening its refusal checks.
An additional source-binding guard rejects missing/substituted IDF sources,
duplicate compilation and absent archive linkage. The final clean oracle source checkpoint is
`acca15a6a289bb4460d3aa670c7916b0dccd8793`; its rebuilt CTest suite passes 29/29.
The comparison was repeated against that rebuilt executable and retains 472 exact
comparisons, two deferrals and zero failures. The compiled IDF adapter disassembly
contains zero scalar floating-point arithmetic/FMA instructions; its floating
values are copied as bits. Later changes only narrow the report validator's
record reads, complete its workflow filter, and record evidence.

| Evidence | SHA-256 |
| --- | --- |
| Case corpus | `45ffb38c6e599a9b594990b0c16ebafad6d999ddd7a5fc7cd33d8c8e19eea641` |
| Exact comparison report | `5a3da9e508b28030efad176e397a48b7afc2fd2867ed7b8e63175a5ca61808c3` |
| Oracle executable | `8dea52a7e9be6104af3b27096f7e000e33b4fd4b744b9c195774125d918b5558` |
| Oracle provenance | `0f400bc131a32cf9e615b73aad2e7a2001a9ce05b55d9987fa700b032ce47ef3` |
| Historical CRLF-export source manifest | `a831316bc9820ffc5beb2e2fbbe0969235b7d22c07350b3c44b32292cdc73028` |

Local historical evidence is preserved in `$TEMP/io-idf-evidence-acca15a6`; the live job
uploads fresh comparison/provenance/binary/source-manifest artifacts for its own
head. These local hashes are diagnostic evidence, not golden blessing evidence.
The owned heavy-build lock was released normally; the temporary WSL build root
and this checkout's `rust/target` are removed after preserving evidence.

The independent review identified the CRLF provenance mismatch above. Reference
preparation now sets both Git newline options explicitly and checks every exported
file byte for byte against `git cat-file --batch` before writing its manifest.
Archive substitutions that change a blob are rejected. Regression tests exercise
CRLF workstation settings with text and binary data, and reject `export-subst`.
The historical executable, comparison and manifest remain intact and are not
relabeled as a new raw-source build; exact-head hosted qualification must compile
the newly verified export and bind its own results to it.

Parent verification of this correction exported all 1,280 pinned inputs and
checked their raw-blob equality, then passed `verify_archive.py`. Both export
regressions pass with native Windows Git and Linux Git. The existing source-audit
guards pass (22 passed, three Windows platform skips), all 74 live filters pass,
and actionlint passes for the global and IDF jobs. Those jobs now run the export
regressions before preparing their reference. These are export/validation checks;
no fresh C++ comparison or target-runtime qualification is inferred from them.
