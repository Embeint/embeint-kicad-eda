# PDF Unicode formatter source unit

Owns the complete `FormatPdfUtf16Hex(uint32_t)` body at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7` (`common.plotters.application.pure.p001`).
The portable function is `kicad_plotters::pdf_unicode::format_pdf_utf16_hex`.

| Operation | Implementation and observable evidence | Remaining gate |
| --- | --- | --- |
| BMP, including U+D800..U+DFFF | Four uppercase digits; all 2,048 surrogate units in corpus; standard UTF-16 scalar sweep | Genuine native replay and target CI |
| U+10000..U+10FFFF | High surrogate then low surrogate; every high-surrogate boundary and every low surrogate covered | Genuine native replay and target CI |
| U+110000..UINT32_MAX | Literal `003F`, including signed/unsigned boundary carriers | Genuine native replay and target CI |
| JSONL harness | Strict uint32 integer input, no normalization; malformed/raw protocol controls with immediate successful followups | Native CTest and independent review |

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

Local implementation checkpoint: seven plotter tests pass, including every
Unicode scalar against the standard UTF-16 encoder and all surrogate code units;
fmt, clippy with warnings denied, Rust 1.85 locked check, and all 56 controls and
followups pass. Native build, live comparison, wasm execution, final-head target
qualification and separate review remain pending. The PR stays draft.
