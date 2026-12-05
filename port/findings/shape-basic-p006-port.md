# Rectangle, segment and simple-polygon header port

Claim: https://github.com/Embeint/embeint-kicad-eda/pull/168. Source pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`; accepted starting base
`1b978f35ff2ab348a979addeb03dfd33517fb099`. This owns all 66 bodies in
`libs.kimath.include.geometry.application.ui.p006`, without out-of-line source co-ports.

The complete symbol/branch, allocator, lifetime, callee and harness audit is
[`rust/kicad-shape-basic-shim/AUDIT.md`](../../rust/kicad-shape-basic-shim/AUDIT.md).
The portable modules reuse the accepted Shape, SEG, ShapeLineChain, vector, BOX2,
EDA_ANGLE and rotation bodies. Public constructors require an explicit allocation
backend; no shared Shape signature changes or portable Box::new are introduced.

Windows lightweight checks pass: scoped fmt, clippy with warnings denied, Rust 1.85
check, locked workspace metadata, math/shim tests, deterministic generator, portable
wasm compilation, all 2225 import-free wasm/native replies, golden policy, trigger
regressions, derived central filter and actionlint. The 2111 public Rust programs yield
1988 results and 123 precise deferrals; all 57 separate refusal controls have successful
followups. These counts do not yet establish C++ agreement. The shared planner test is
pending the parent's accepted native-member infrastructure correction (new members have
no historical `original_workflow`); it is not hidden or independently weakened here.

The genuine pinned oracle, CTest, exact difftest and unchanged accepted shape/arc caller
corpora await the parent-granted serialized WSL slot. The local GCC/glibc/wx runtime is
diagnostic; hosted or locked reference qualification and independent review remain
required. Status stays partial and no golden is created.
