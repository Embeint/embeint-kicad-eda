# Version-dependent tiny conversion errno in text parser dependency

**Confirmation:** Native glibc2.39 source behavior is reproduced, including the
same complete parser replies in hosted run48335282761. glibc2.43 differs.
Upstream issue-tracker status has not been investigated; no external report has
been submitted.

**Location:** KiCad's generated text parser NUMBER reduction calls `std::stod`.
Its glibc2.39 dependency uses `stdlib/strtod_l.c::round_and_return`. When shifting
a tiny significand, the function folds bits below the initial rounding bit into
`more_bits`, then overwrites the rounding limb without including that bit.

**Trigger:** `std::stod("-0x1.00000000000008p-1074")` on the required native
runtime returns bits `8000000000000001` without the range exception. The exact
value has a nonzero discarded bit. Adding another discarded bit, as in
`-0x1.00000000000008001p-1074`, causes the range exception. Positive values have
the corresponding behavior. The decimal reader's precision budget makes its
behavior distinct for sufficiently tiny exact decimal representations.

**Evidence:** The retained hosted parser replies, standalone genuine C++ probes
loaded by actual glibc2.39, and adjacent values in the public parser corpus agree.
Source inspection explains the discarded initial half bit. The parser still
runs the unchanged original reduction, including its caught error/zero branch.

**Port decision:** Preserve the required target's exact values and statuses.
This observation is not a comparison exemption or permission to change source
behavior. See `port/findings/text-eval-parser-target-runtime-correction.md` for
the correction, controls and remaining hosted qualification gate.
