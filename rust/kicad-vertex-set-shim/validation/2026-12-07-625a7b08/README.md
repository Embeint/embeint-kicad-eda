# Comparator preflight correction

Independent review found one P2 in the prior source adapter: a valid allocation-grown list with a separately ordered NaN vertex triggered cubic triple validation. The 4,033-node request completed in 92.734 seconds despite the genuine header sort taking approximately 0.3 milliseconds excluding protocol work. The old review report/reproducer and every old artifact remain preserved.

The correction groups by z, then finite x. A NaN x connects its whole z group by comparator equivalence; a NaN y connects its equal-finite-x group. Only those connected groups must have one finite comparator key. Maps never receive a NaN key. Time is O(n log n), space O(n); there is no new refusal, input restriction or enlarged replay timeout. Portable implementations and both original corpora remain byte-identical to the previously reviewed tree.

Clean native checkpoint `625a7b083ca7fe14d0945815ecb0a3765595c2e4`, tree `16f52ef7981f335edc34f3d9bfa448abeb33449e`, passes all 43 CTests. The new CTest independently checks all triple relations for 2,296 small domains (1,474 defined and 822 invalid), plus both maximum-step 4,033-node z_sort/update_list cases. Their complete native protocol executions take 1.223/1.266 seconds, including snapshots, under a 20-second regression bound per request. The old cubic algorithm exceeds that bound on the reported domain.

All 2,298 extra complete replies match the preserved Rust executable exactly. All 2,841 original source replies and 1,615 header replies remain byte-identical to the old native stream. Header accounting stays 1,510 exact public / 77 actual-owner deferrals, plus all controls/followups. Original wasm artifacts and portable/MSRV evidence remain applicable because no portable source/build/corpus input changes.

The fresh direct ELF, both executable links, 378 compilation entries, 1,296 unchanged raw pin files, 307 raw overlay files, embedded/file provenance and 146 runtime library hashes are bound in the summary/source manifest. Full fresh artifacts are preserved in Windows Temp `vertex-set180-sort-fix/native-artifacts-625a.tar.gz` and new WSL root `~/vertex-set-sort-guard-20261207/evidence-625a`; the original root and frozen evidence were not modified. Full small/large requests and C++/Rust replies are retained externally; compact hashes are committed here.

Local GCC15.2/glibc2.43/wx3.2.9 remains diagnostic. Corrected-head independent recheck and hosted target qualification remain required. Partial; no golden.
