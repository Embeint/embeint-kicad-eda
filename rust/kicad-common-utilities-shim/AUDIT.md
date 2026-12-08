# Common utilities and JSON I/O bucket audit

Pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`. This is six source/declaration
records on accepted PR192, with one combined target qualification gate. All records
remain partial without goldens while exact-head target CI is pending. Independent source, correction and request-conservation reviews are clear through `d265b6c9`.

| Operation / owned definitions | Implementation and observed result | Remaining boundary |
| --- | --- | --- |
| ARRAY_AXIS constructor, GetAlphabet, SetAxisType, both SetOffset overloads, GetOffset, SetStep, getNumberingOffset, GetItemNumber; schemeNonUnitColsStartAt0 | Canonical `kicad_include_base::array_axis::ArrayAxis`. Four immutable alphabet references, exact enum domain, digit/case parsing, retained lowercase flag, unchanged state on failed parsing, checked signed arithmetic before the dependency call. Tests exercise previously blocked grid/circular constructors. | `AlphabeticFromIndex` is still the canonical declaration's actual-owner deferral to `common.application.ui.p023`. Its surrounding arithmetic, call arguments, propagated errors and lowercase continuation are implemented. |
| JUMPER_GROUP constructor, Make, Contains; both JUMPER_GROUP_SET Add overloads, FindContaining | Canonical `kicad_common::application_utilities` types: empty-name removal, deduplication/signed-wide ordering, private constructor, ordered groups, first-match borrowed identity, no addition for an empty factory result. Header accessors/equality/clear are minimum co-ports recorded with their owner. | Allocation/node traces and other ABIs remain unqualified. |
| canonicalRequirement, ShouldPromptForModelPreviewSetup, DeclineModelPreviewRequirement | Original early returns, C-locale trim/lower, short-circuit matching, no-op for empty or existing requirements; state checked before/after decline. | String policy is the oracle process's initial C locale. Other locales require a qualified host; no Unicode folding is substituted. |
| Uncertain, Damaged, ClassifyWindowsModelPreviewStatus | All observation predicates and precedence branches; exhaustive named-observation combinations plus unnamed fixed-int values; versions, requirement, diagnostics and repair flag checked. | Registry collection/repair and inactive Windows UI prompting are not these owned definitions. No OS service is claimed. |
| GetCanonicalElectricalTypeName | Exact 12-entry name table on fixed-int ElectricalPinType; enum declarations/counts for electrical, graphic and orientation values retained. Invalid subscripts refused before native access. | UI names/icons and orientation helpers declared here are separately defined in `eeschema/pin_type.cpp`; no such body or bitmap service is claimed. |
| EasyEDA DOC_TYPE from_json | String/number branches, initialized numeric output, unchanged value for other JSON kinds, defined GCC integer conversions and explicit floating-cast guards. | Native wx conversion host is distinct from the body. |
| EasyEDA HEAD, DOCUMENT, DOCUMENT_PCB, DOCUMENT_SYM, DOCUMENT_SCHEMATICS, C_PARA from_json | All fields in source order, missing/null/type distinctions, optional construction, vector/map replacement, intermediate state after genuine library exceptions, special x/y defaults, nested document conversion, parsed dataStr object replacement. Canonical WxString/core JSON serializers; existing raw-byte JSON host reused. Map key locale construction retains embedded NULs and differs from JSON value UTF-8 conversion. | Hexadecimal/NaN-payload `ToCDouble` and underflow errno decisions (including rounding up to the minimum normal) are explicit external-host deferrals, named at this source call boundary. Production nlohmann/wx host, other locales and allocator traces remain unqualified. |
| EasyEDA UnwrapDataStr | Both object/head tests and one move of the inner JSON value; no clone allocation added to the portable body. | External JSON value operations remain host primitives. |
| EasyEDA header (zero function definitions) | All enum/value declarations, defaults, empty containers/options and signed fixed-int values. | Declaration checks confer no invented body-coverage credit. |
| RELATED_FILES HasPcb, HasSchematic, HasBoth | Canonical `kicad_io::pads::RelatedFiles`; arbitrary wide fields and embedded NUL count as nonempty. | Other PADS declarations keep their source owners. |
| CSV_WRITER SetDelimiter, SetEscape | Reuses the previously implemented `CsvWriter` and genuine native adapter, registering the header separately. Original 339 writer programs are retained verbatim under the header unit ID. Successive bytes, mutations, copied arguments, short writes and stream observations remain covered. | No duplicate writer or reference output; production stream/encoding contracts remain with the accepted source unit. |
| FILE_STAMP ==, !=; snapshot declarations | Canonical signed64 values, left-to-right field equality, negated inequality, zero defaults; maps reuse WxString/FrameT. Both-field boundary pairs and empty snapshot maps checked. | No filesystem or Git operation is introduced. |

All new portable code forbids unsafe code and denied panic/unchecked indexing
patterns. WxString has immutable static or owned storage with slice-based
Eq/Ord/Hash; copying remains fallible. Static alphabet references are shared across
axes without per-call allocation or a duplicate string type.

The adapters have explicit count/string/wire budgets. Embedded JSON text bracket
nesting is limited to 32 outside quoted strings, before parsing. Its wire output
doubles nesting; this bound prevents process/wasm stack exhaustion and keeps
results inside the shared JSONL recursion budget. The same native/Rust harness
refusal is retained at and beyond the limit, including formerly crashing deep
requests. This is an adapter qualification limit, not a C++ source precondition,
reference defect, successful source result or reason to mark the source green.

Native source bodies are unchanged at the pin. One new reference archive owns the
four new source files; ARRAY_AXIS/increment retain their accepted unique archive.
The new adapter archive is appended after accepted adapters in both executable
links. Closure checks mutate missing/duplicate sources, owners, target definitions,
arithmetic flags and archive/final-link admission. Native CTests and both binaries
exercise malformed requests followed immediately by successful requests.

Validation entry points:

- `python port/tools/generate_common_io_bucket_cases.py --check`
- `python port/tools/validate_common_io_bucket.py --oracle <oracle> --rust <shim> --output <new-dir>`
- `python port/oracle/test_common_io_bucket_inputs.py <binary>`
- `python port/oracle/test_common_io_bucket_closure.py --build <build> --source <source> --overlay <overlay>`
- `cargo test/clippy/fmt` for the affected crates; exact MSRV and portable wasm
  execution using the complete fresh Rust stream, including every refusal/deferral.

Initial diagnostic evidence is under `D:/agent-port-scratch/common-io-20261208`.
Its GCC15.2/glibc2.43/wx3.2.9 results do not replace hosted
GCC13.3/glibc2.39/wx3.2.4 target qualification. Final checkpoint bindings, counts,
caller replays and independent review are recorded when those checks complete.

The first local global-gate attempt correctly rejected undefined-domain cases
stored in the public corpus. Those 76 requests (54 common, 22 EasyEDA) now live
in generated per-unit refusal fixtures under `port/controls/`; the 11,563 valid
public requests remain in `port/cases/`. The replay executes their complete union
plus 70 protocol/followup controls: 11,709 requests. Every original identity and
input survives across the two partitions, with the documented Unicode correction
and 26 appended numeric probes. Refusals remain errors and never become successful
source results. Prefix hashes and partition checks guard identity/order/coverage.

Final diagnostic checkpoint: `d265b6c9101a3c9f55b52da11126624e7c0e56f5`.
All six public difftests pass: 11,563 requests, 11,268 compared, 295 precise
external dependency/host deferrals, zero failures/unprocessed. The complete
11,709-request replay has 11,303 exact results, 111 exact refusals, 295 declared
deferrals, zero failures; Windows/Linux Rust replies are identical, and every
reply executes identically in import-free wasm. All 74 native CTests, 19 native
closure mutations, 1,288 workspace Rust tests (six existing ignores), scoped MSRV,
fmt/Clippy, generator/identity/partition checks, 47 filters, planner/transport
checks and actionlint pass. Native graph: 414 compilation entries, 1,356 pinned
files, 368 overlay files and 146 diagnostic runtime-library bindings.

The broader local global gate stops at 50 inherited GAL target-vs-host differences.
All 6,602 replies from preserved/current C++ binaries and all 6,602 replies from
preserved/current Rust binaries are independently identical. The accepted GAL
unit documents libc scanning and compiler/runtime differences; no comparison is
relaxed and no golden is changed. The full strict global gate remains required
on GCC13.3/glibc2.39/wx3.2.4 in the single combined hosted run. Current results and
all artifact hashes are recorded in `port/validation/common-io-20261208/diagnostic-summary.json`.
