# Complete PDF Unicode formatter source port

`common.plotters.application.pure.p001` implements the complete owned
FormatPdfUtf16Hex(uint32_t) body at pin4cf939778df04d2b747bb2c4714fc5014a7565c7.
There are no defaults, discarded parameters, missing owned branches, continuations
or unavailable callees. BMP code units, including surrogates, emit four uppercase
digits; supplementary values emit high then low surrogates; larger uint32 values
emit003F. No normalization or Unicode scalar rejection is added. Licensing and
copyright are retained. No currently ported Rust caller has a stub for this symbol.

The dedicated adapter validates actual uint32 integers on both sides, then calls
the genuine unchanged native source or portable implementation. Its public input
generator writes no results. The C++ source compiles once in its own genuine fmt
archive closure; the same actual adapter is linked in both final executables.
The source/link CTest rejects six meaningful graph mutations. Raw-protocol controls
include integer-negative-zero, floating carriers, parser overflow and duplicate
keys, with an immediate successful reply after every probe.

Clean compiled8995fe9a/treee55edc05 passes38/38diagnostic CTests. Strict7182public
comparisons have zero mismatch, deferral or unprocessed request. All7238complete
C++/WindowsRust/LinuxRust/import-free-wasm replies match. Every Unicode scalar
also agrees with the standard UTF16 encoder in focused Rust tests; all2048BMP
surrogates preserve the source's literal-code-unit behavior. Raw1296pin and
298overlay bindings,376compilations, embedded=file provenance and146runtime
hashes are independently verified. Exact ELF/reply hashes are in the shim's
compact validation summary; full artifacts and the earlier fixture failure are
preserved externally. Only accepted origin/rust aff6c784 was integrated.

GCC15.2/glibc2.43/wx3.2.9 observations are diagnostic. Final-head qualified runtime
CI, independent review and a reviewed golden are still pending. Status remains
partial without changing any comparison/qualification policy.
