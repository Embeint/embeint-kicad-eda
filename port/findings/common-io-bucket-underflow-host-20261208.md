# EasyEDA numeric-host errno boundary correction

Independent review of `3482c1138b9ea816fcbcb126c1552cd5ad0b1c31` found one
P2 in the diagnostic wx numeric host, not the unchanged C++ source: testing only
`is_subnormal()` missed native `ERANGE` for a nonzero decimal rounded to negative
zero and for a tiny value rounded up to the minimum normal double.

Reduced requests use EasyEDA HEAD x/y strings `-1e-500` and
`2.2250738585072012e-308`. The first native call leaves its initialized positive
zero untouched; the original Rust host wrote negative zero. For the second the
original host wrote minimum normal despite a native range error. The source body
ignores the conversion's boolean return, making the output parameter observable.

The correction distinguishes exact signed-zero mantissas from nonzero decimal
underflow rounded to zero and preserves the native initialized positive zero in
the latter case. Nonzero values at or below minimum normal use the already
declared external errno-host boundary, now named `wxString::ToCDouble underflow
errno host`. It includes rounding up to minimum normal; it does not claim that
Rust's parsed float alone determines glibc's range status. No C++ guard, source
algorithm, tolerance or golden is changed. This external host remains partial.

Thirteen added numeric strings exercise signs, zero mantissas, partial prefixes,
and both sides of the minimum-normal boundary through both enum and HEAD paths.
Two focused Rust tests protect positive initialized zero, exact negative zero and
the precise errno-host deferral. All original case identities remain; none is
dropped or blessed.

During the same prepublication correction the Windows-authored generator's
intended U+00C9/U+00E9 literals were corrected to ASCII source escapes. Repeated
locale-default text editing had changed those test values into mojibake. The
common, PADS and EasyEDA corpora are regenerated transparently with the intended
code units, and require fresh native/Windows/Linux/wasm comparison. There are no
goldens for these draft partial records. The frozen original review and its
reproductions remain preserved externally.

The replay validator additionally records the executed binaries' hashes before
and after each process and rejects a changed binary. This strengthens evidence
attribution without changing comparison rules or allowing any new deferral owner.

Original review and 5,026 independent probes:
`D:/agent-port-scratch/pr193-review-3482c113/review.md`. Corrected evidence:
`D:/agent-port-scratch/common-io-20261208`. Fresh independent correction review
and exact-head hosted target qualification remain required.
