# Match the qualified directory length host

Hosted rust-port run 47471218947 at PR167 source 83d9f470 reports 258 exact
comparison failures among 12,290 public requests. The first is header-1174:
mode directory, empty header, offset 0. The genuine GCC 13.3 / glibc 2.39 / wx 3.2.4
oracle reports GetLength INT64_MAX; the modeled file host reports -1 from the
newer diagnostic GCC 15.2 / glibc 2.43 / wx 3.2.9 environment. This changes recorded
events and, for large offsets, early return and seek/read/assertion behavior.

The test host now returns i64::MAX for the qualified directory fixture.
The seven production bodies, C++ adapter, pinned source, public corpus and all
controls remain byte-identical. Nothing is excluded, normalized or blessed.
Two regressions retain the target length event and check that offset 2^63
returns false before seek/read/assertion. The old host fails both expectations.

All 12,290 corrected Rust public replies match the saved hosted target report,
resolving all 258 mismatches. All 54 retained refusal replies and 54 immediate
success followups still match. Import-free wasm matches those 12,398 rows.
The public reference comes from hosted target execution; the control replies
are retained diagnostic evidence, not newly executed target controls. The
historical 12,398 diagnostic comparison remains evidence for the earlier host
model and must not be represented as current target qualification.

No native build or CTest rerun was performed. A local attempt to load the CI
ELF using the old private glibc2.39 tree stopped on a missing compatible shared
library before replay; no runtime/tree was altered and no qualification is
claimed from it. The original failed CI report, ELF, provenance, manifest,
corrected Rust stream and explicit reference origins are preserved under
%TEMP%/commonio167-target-failure-83d9f470. Compact evidence is in
rust/kicad-common-io-shim/validation/target-directory-host-correction.json.
Fresh independent correction review and final-head live target CI remain pending.
