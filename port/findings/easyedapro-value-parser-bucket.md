# EasyEDA Pro value converters and declarations

This bucket owns the zero-definition declaration record
`common.io.easyedapro.application.pure.p001` and all 17 definitions in
`common.io.easyedapro.application.thin.replacement.p001`, at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. It adds canonical declarations in
`kicad-io::easyedapro`, using the accepted `WxString`, `VECTOR2<double>` and
request-owned nlohmann primitive host. No new external dependency is introduced.
Declaration coverage is not counted as function coverage.

| Operation / owned source | Implemented behavior | Successful observation | Remaining boundary |
| --- | --- | --- | --- |
| `from_json(SCH_ATTR/PCB_ATTR/SCH_COMPONENT/SCH_WIRE)` | Exact field access, type tests, numeric flags, position and geometry assignment order | Every field, native float bits, accumulation/replacement, preserved old fields and partial mutations on exceptions | Target qualification |
| `from_json(SYM_PIN/SYM_HEAD)` | Position/default handling, enum conversion, field mutation order | Enum defaults/unnamed values, boolean-vs-number conversions, integer truncation and earlier state on late failure | Target qualification |
| `from_json(PRJ_SHEET/PRJ_SCHEMATIC/PRJ_BOARD)` | `value()` defaults and temporary nested-vector conversion before assignment | Missing fields reset, failed nested reads preserve the previous vector, previously assigned name remains | Target qualification |
| `from_json(PRJ_SYMBOL/PRJ_FOOTPRINT/PRJ_DEVICE)` | Source/description/title/version precedence, type and tag tests; attributes argument conversion before external map call | Complete symbol/footprint metadata and device metadata without map call | `EASYEDAPRO::AnyMapToStringMap` is source-owned and deferred for all reached attribute objects, including empty objects |
| `from_json(BLOB/POURED)` | Strict string/int/bool conversion and raw JSON copying | Raw strings, float/int categories, payload identity and earlier-field state after later exceptions | Target qualification |
| `V3_DOC_PARSER::GetProject2/GetLibraryIndex/GetSkippedCount` | Header getter bodies on the canonical parser state | Native runner constructs the genuine parser and calls all three getters | Rust construction calls unavailable `V3_DOC_PARSER::V3_DOC_PARSER`; this query defers before reaching the getters. No successful Rust getter coverage is claimed |

All fourteen converter bodies and their continuations are implemented. No owned
body or continuation after a missing call is omitted. Both unavailable callees
name `common.io.easyedapro.application.ui.p001`; the bucket does not claim archive
loading, v3 document parsing or the map-conversion source body. Five public
requests reach these owners: four attribute-map programs and one parser-state
query. Both records remain partial. No goldens or green status are claimed.

`json.value("name", "")` returns a `std::string`; assignment to wxString uses the
initial C locale and explicit length, preserving embedded NULs and refusing
non-ASCII bytes under that locale. Direct `get<wxString>()` instead uses the
accepted UTF-8 ADL decoder through a C string, ending at the first NUL. These
are deliberately different host primitives and both have boundary fixtures.
The source's `get<int>()` accepts JSON booleans, whereas its enum and double
conversions use nlohmann's numeric-only overload. The declared fixed-underlying
enums retain unnamed int32 values.

Only actual reached undefined float-to-int casts are refused. Native guard
probes preserve the source's earlier JSON-exception barriers; the genuine
converter is then called to produce its own result/exception and partial state.
The program wire format is validated completely before source calls. Primitive
wire budgets are 64 program steps, 4096 nodes, 32768 bytes, 64 array/object
elements, 1024 raw string bytes and depth 8. These are harness bounds, not source
guarantees. Undefined-cast cases are separate controls; defined earlier
exceptions remain in the public corpus.

The genuine native closure compiles the unchanged complete parser,
import-utils and v3-parser source files. It does not extract or rewrite their
bodies, substitute another JSON implementation or reimplement their results.
The new archive follows every previously accepted adapter archive. Targeted
closure checks verify all four compilation owners, both executable links and
14 mutation controls. The request checks require successful followups after
malformed requests. The C++ exception kind, ID, message and complete state are
compared exactly; a legitimate caught source exception is an observable result,
distinct from a malformed/undefined harness refusal or owner deferral.

The fixed-seed corpus has 2640 public programs and 81 controls/followups, 2721
complete replies. Diagnostic replay has 2651 exact results, 65 exact refusals,
five precise owner deferrals and no failures. Every converter has successful
operations as well as JSON exception boundaries (IDs 302/304/306/401). The
entire stream is validated on genuine C++ and native Rust, then replayed in
import-free wasm against that validated Rust stream, retaining the five
deferrals. Windows and Linux Rust and the exact 1.85 MSRV are checked.

The existing common-utility host only gains primitive visibility, a new trait
implementation and a `Budget::default()` forwarding to `Budget::new()`; its
previous operations and cases are preserved. Its complete caller replay remains
part of the bucket validation. Diagnostic GCC15.2/glibc2.43/wx3.2.9 results are
separate from pending exact-head GCC13.3/glibc2.39/wx3.2.4 hosted qualification.
