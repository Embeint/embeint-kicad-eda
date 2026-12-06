# PDF Unicode formatter source unit

Owns the complete `FormatPdfUtf16Hex(uint32_t)` body at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7` (`common.plotters.application.pure.p001`).
The portable function is `kicad_plotters::pdf_unicode::format_pdf_utf16_hex`.

| Operation | Implementation and observable evidence | Remaining gate |
| --- | --- | --- |
| BMP, including U+D800..U+DFFF | Four uppercase digits; all 2,048 surrogate units in corpus; standard UTF-16 scalar sweep | Native replay passes; target CI / separate review |
| U+10000..U+10FFFF | High surrogate then low surrogate; every high-surrogate boundary and every low surrogate covered | Native replay passes; target CI / separate review |
| U+110000..UINT32_MAX | Literal `003F`, including signed/unsigned boundary carriers | Native replay passes; target CI / separate review |
| JSONL harness | Strict uint32 integer input, no normalization; malformed/raw protocol controls with immediate successful followups | Native CTest passes; target CI / separate review |

There are 7,182 generated public requests, 17 ordinary malformed controls, ten
additional raw protocol refusals, one defined integer-negative-zero probe, and
28 immediate successful followups (7,238 complete replay rows). No deferral or
missing owned continuation is designed into this unit. No golden is committed.

The generator writes inputs only. The native adapter calls unchanged pinned
`common/plotters/pdf_unicode.cpp` through the genuine fmt library, in the audited
shared oracle. `test_pdf_unicode_inputs.py` tests both programs independently.
The wasm example executes the same public and raw control bytes in order and
requires exact agreement with freshly executed native Rust replies; its runner
rejects all WebAssembly host imports.

Clean compiled checkpoint `8995fe9a832c7e1798cd4e64a3b8493db6136313`
passes all38native CTests, including actual source/adapter compilation ownership,
both final executable links and six mutation controls. All7,182 public cases
compare strictly with genuine C++; the complete7,238-row stream agrees in
Windows Rust, Linux Rust and import-free wasm, with no mismatch or deferral.
Reply SHA256: `3b782096f005fa1588764b65610387ddf52c85f7ffa1300053ba49fb5c493cea`.

Seven plotter tests pass, including every Unicode scalar against the standard
UTF-16 encoder and all surrogate code units. Fmt, clippy with warnings denied,
Rust1.85 locked checks, generator, planner14/transport19/trigger16, all47filters
and isolated-input/branch/near-match selection checks pass. The earlier exported
fixture-location failure is preserved and corrected; formatting code and corpus
are unchanged. Raw1,296pin+298overlay hashes,376compilation entries, embedded
provenance and146runtime-library hashes are verified. See the compact binding
under `validation/2026-12-07-8995fe9a/`.

Local GCC15.2/glibc2.43/wx3.2.9 is diagnostic. Final-head target qualification,
separate review and a golden remain pending. The unit stays partial and PR draft.
