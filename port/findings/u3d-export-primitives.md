# U3D export primitive bucket

Owns all 48 definitions of `pcbnew.exporters.u3d.application.pure.p001` at
KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`. The portable implementation is
`rust/kicad-export/src/u3d.rs`, with the shared JSONL shim in `kicad-u3d-shim`.
The record remains **partial**: the real `U3D::WRITER` constructor is owned by
`pcbnew.exporters.u3d.application.ui.p001` and returns a precise `Unported` in Rust.
The two inline getter bodies retain their reference semantics; no successful Rust
getter execution through the unavailable constructor is claimed. `Writer<B>` keeps
the source-owned bounding-box type opaque until that dependency is implemented.

| Upstream symbols | Body and branches | Observable evidence | Remaining gap |
| --- | --- | --- | --- |
| `BIT_STREAM_WRITER` constructor, all unsigned/signed/float writers | Exact initial state, byte reversal, little-endian decomposition, raw IEEE bits including NaNs/infinities | Scalar boundary programs and mixed streams; complete allocated data vectors, bit counts and byte sizes | None within bounded harness domain |
| `WriteCompressedU8/U16/U32`, `writeSymbol` | Dynamic escape and repeated-symbol branches, static/raw contexts, unsigned wrap, exact probability-operation order, renormalization and underflow bits | First/repeated/maximum values; contexts 0, 1, 1023, 1025 through MaxRange and UINT32_MAX; mixed coding/alignment/retrieval | Context StaticFull has zero total and causes native division by zero; refused separately |
| `WriteString` | Wrapped 16-bit prefix and all bytes, including embedded NUL | Lengths 0 through 131072, especially 65535/65536/65537 | No UTF-8 assumption |
| `AlignToByte`, `AlignTo4Byte`, `GetBitCount`, `writeBit`, `putLocal`, `incrementPosition`, `checkPosition` | Preserved bit offset, word rollover, complete allocation growth and cached-word copies | Mixed streams and exact 9208-word growth boundaries | None |
| `GetDataBlock`, `WriteDataBlock` | Every retrieval writes another compressed terminator; full vector copied after byte-size assignment; all declared words including padding written | Multiple retrievals with later writes, non-aligned embedded data/metadata blocks | A declared byte size exceeding actual storage would index outside the native vector; separate refusal controls |
| `CONTEXT_MANAGER` constructor and all five methods | Escape initialization, dynamic/static discrimination, resizing by symbol+32, 8191-frequency rescale, trailing-zero inverse-frequency scan, unsigned wrap | Complete before/after frequency queries, 9000-add rescale program, ignored symbol 65535 and high contexts | No probabilistic or format cleanup |
| `DATA_BLOCK` constructor and all accessors/setters | Byte-size resize rounds up; SetData leaves size unchanged; SetMetaData ignores a wrong-size vector; priority/type preserved | Mutating programs expose every full data/metadata vector after each call | None |
| `MESH::IsEmpty`, both color methods | Actual OR condition, independent maps/vectors and first-insertion index, signed-zero equality | Coordinate/index emptiness transitions, separate diffuse/specular streams, direct API controls for externally edited vectors/maps | No native aggregate uninitialized scalar is read; portable `per_vertex_color` records the unset state explicitly |
| `std::hash<NCollection_Vec4<float>>` | Exact four existing qualified libstdc++ scalar hashes and shifted XOR | Signed zeros, infinities, subnormals and NaN payloads; portable/native/wasm bit representation | The hash follows the qualified 64-bit libstdc++ contract, including on Windows/wasm Rust |
| `WRITER::GetCenter/GetMeshBoundingBox` | Reference getters implemented with private state; unavailable source constructor retained at its call | Genuine C++ constructor/getter request and Rust owner deferral; API signature checks | Source-owned constructor, document traversal and export remain unported |

The native library compiles the unchanged complete `bit_stream_writer.cpp`,
`context_manager.cpp`, `constants.cpp`, `data_block.cpp` and `writer.cpp`. Function
sections discard unreached source export bodies; no source fragment, replacement
constructor, private-layout write or test-only body is used. Both final driver
links retain the primitive archive and genuine OCCT kernel/math prerequisites.
The native header/color/constructor checks use system OCCT only as the reference;
the portable implementation introduces no third-party dependency. The accepted
`kicad-hash` and `kicad-math` types are reused.

The native shared build now needs `libocct-data-exchange-dev`; every workflow
installing its wx build prerequisites installs that package too. The new reusable
workflow retains exact partial difftest, both raw-input controls and complete-stream
import-free wasm replay in the single combined run. Existing workflows and checks
remain in the batch plan.

Only fixed-seed generated public data is used. Native undefined or resource-bound
inputs are separate controls: StaticFull division by zero, short block vectors,
NaN unordered-map keys (which violate the key equality equivalence requirement),
oversized storage/histograms. NaN raw float writes and standalone hashes remain
successful public cases. Scalar narrowing, negative integers, floating JSON
integer spellings and malformed requests are rejected with exact messages; literal
integer `-0` remains valid. Harness arrays, strings, output words, writer bytes,
histogram storage and operation counts are bounded. No floating tolerance, dropped
case, alternate native result, golden blessing or green record is introduced.

The original primitive sources' Apache-2.0 license and attribution are retained in
`rust/kicad-export/licenses`; this Rust derived work is GPL-3.0-or-later. Mesh/header
helpers retain the KiCad GPL attribution. No new Rust third-party crate is added.

Initial complete native/Windows Rust/Linux Rust/import-free wasm replay passed
all 721 requests (640 public plus 81 controls/followups): 678 exact results, 42
exact refusals, one declared constructor deferral, zero failures. The final corpus
also adds two adjacent allocation boundaries and a 9000-symbol compressed writer
rescale program. All 80 native CTests pass, including 20 source/link mutations.
Exact MSRV 1.85, formatting, Clippy and generated-byte checks pass. Final replay
and independent review are recorded against the frozen published head in the PR. Local GCC15.2/glibc2.43/wx3.2.9 execution is diagnostic;
exact GCC13.3/glibc2.39/wx3.2.4 target qualification remains the hosted merge gate.

Independent review correction: mesh trace snapshots now count all four components
of every retained diffuse/specular color against the same cumulative output-word
limit used by block snapshots, with a 2048-color refusal control. The native
compressed histogram budget follows the actual `length <= symbol` resize test,
including the first escape-zero allocation, rather than pessimistically charging
`symbol + 32` for an already-stored symbol. Six successful near-cap streams retain
the defined native results; the Rust implementation was not broadened to refuse
them. All earlier public identities and programs remain unchanged and in order.
