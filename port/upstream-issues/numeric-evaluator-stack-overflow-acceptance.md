# Parser overflow clears its stack without marking the evaluator invalid

Location: mapped `@build/common/libeval/grammar.c`, yyStackOverflow lines
716-732 and its shift calls; pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7` and canonical generated mapping.

The fixed 100-entry stack's overflow handler pops entries but its error action
is empty. Process can consequently accept an incomplete expression after the
reset. In the diagnostic genuine native run, 99 opening parentheses return
false, but 100 and 200 opening parentheses return true with result `0`.
One hundred `+` characters also return true with result `0`. Each immediately
following `2+3` returns true with result `5`.

Confirmation: unchanged native generated machine execution and exact Rust/wasm
comparisons in `reference-recovery-edge-2` through `-5`; raw-depth cases also
observe initialized state/major stack fields. The port preserves the quirk and
does not reinterpret the overflow as a portable error. Full target qualification
remains the hosted gate. Reproduce with the generated evaluator corpus and
`port/tools/validate_numeric_evaluator.py`. No upstream report was sent.
