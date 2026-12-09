# Text parser target runtime correction

This adds to the earlier parser implementation and qualification findings. Those
records describe diagnostic glibc2.43 results, which did not establish target
parity. Hosted run `48335282761`, head
`8a31bc073976cecdb21fca8172992998dacd6c73`, found six actual mismatches among
1,724 public programs, with no deferrals or unprocessed requests.

The target glibc2.39 `strtod` retains ERANGE when a NaN integer payload overflows.
The original `std::stod` reduction catches it, optionally reports the token and
creates a zero node. The diagnostic glibc2.43 conversion instead returned a NaN.
An overflowing numeric prefix can set ERANGE even when the rest of the payload
prevents using that integer as the NaN payload. The Rust helper now preserves
the target prefix conversion, range status and original caught continuation.

The target tiny-significand shift also loses its initial normal-precision half
bit when no other discarded bit is set. This can return an inexact subnormal
without ERANGE. Decimal parsing has a finite precision budget through 2^-1076;
smaller discarded bits still set its sticky flag. The Rust helper implements
both native paths. See the local reference-behavior record
`port/upstream-issues/text-parser-glibc239-tiny-errno.md`.

| Existing case | Old diagnostic golden | Required target native result |
| --- | --- | --- |
| parser-00363, parser-00364, parser-00365 | NaN bits `7fffffffffffffff`, no error | Zero node; invalid-number diagnostic only in the supplied collector |
| parser-00387 | Caught error and zero | Bits `8000000000000001`, no error |
| parser-00392 | Caught error and zero | Bits `8000000000000002`, no error |
| parser-00397 | Caught error and zero | Bits `8008000000000000`, no error |

The complete new native replies for these six cases independently equal the
retained hosted failing replies. Every other original golden is unchanged.
All 1,724 original case bytes, identities and order are conserved; 423 additional
NaN-prefix, hexadecimal and exact-decimal boundary programs are appended. A
conservation test pins the original input SHA256 in CI. No program is removed,
reclassified or deferred.

Frozen correction `f36628aabdbbe4e9fd0a9740ec4cc0599d65456a` matches 81,009
genuine target-loaded C++ `std::stod` probes. All 2,147 public programs and 134
controls/followups match genuine target-loaded unchanged parser/adapter/TLS,
Windows/Linux Rust and import-free wasm: 2,214 exact results and 67 refusals,
zero failures or deferrals. Eleven semantic tests pass current/MSRV1.85, along
with formatting, Clippy and the complete 16-test trigger suite.

Independent correction review at the frozen source found no actionable findings.
Its 16,042 additional scalar comparisons and 4,573 complete parser/wasm requests
pass, including three semantic mutation controls, all six hosted replies and
original-case/CI preservation. Current and exact MSRV tests and lint also pass.

The standalone target reference reuses unchanged production parser, genuine TLS
and fmt archives, original registry/protocol sources and isolated requests. Its
real compiler commands, archive/executable hashes, source provenance, glibc2.39
loader/libc/libm and libgcc hashes are retained. It has no replacement numeric
routine or cached result. Its narrow driver selects this unit only; it does not
claim the full hosted runtime, wx3.2.4 or all-unit native qualification. Production
oracle sources and the previous 101-test native graph remain unchanged.

Two live propose/bless/strict-check sequences retain both the exact six old/new
transitions plus 423 additions, and a fresh empty-old baseline against accepted
`rust`, where this unit has no golden. Earlier immutable diagnostic evidence is
preserved. Final published-head combined hosted qualification remains required.

A separate target-baseline review at
`377505bbeea052d3bcffff17b60ecbf8bfcbae6f` found no actionable findings or scope
objections. Its fresh strict check matches all 2,147 goldens; four novel token
programs also match expected native/Rust ASTs. Actual loader/library, parser/Rust
ELF, archive and driver-source hashes match the evidence before and after. All
1,513 pinned and 419 overlay bytes independently match raw Git. The review also
verifies all 2,281 retained requests, three native streams and 134 precise
controls, including the separate loader and parser ELF identities in provenance.
