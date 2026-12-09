# Text evaluation header foundation

Owned unit: `include.text_eval.application.pure.p001`, all 65 recorded definitions at KiCad pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

| Owned source group | Canonical implementation | Observable contract |
| --- | --- | --- |
| RESULT constructors, accessors, boolean conversion and MakeValue/MakeError | `CalcResult`, `ResultAccess`, `make_value`, `make_error` | Numbers/byte strings stay distinct from errors; wrong variant access is a typed error |
| ERROR_COLLECTOR | `ErrorCollector` | Exact messages, errors before warnings, embedded NUL bytes, reset |
| TOKEN_TYPE helpers | `Token` | Numeric bits unchanged; byte truncation at 1,023 and first NUL |
| VALUE_UTILS | `values` | Complete conversion consumption, original error priority, formatting, byte concatenation and all 12 arithmetic/comparison operators |
| BIN_OP_DATA, FUNC_DATA, all NODE factories and Accept | `Node`, `NodeData`, `BinOpData`, `FuncData` | Nullable owned children, raw/unique ownership transfer, custom visitor invocation |
| DOC | `Document` | Ordered ownership including null entries, iteration, original empty diagnostic member |
| PARSE_CONTEXT | `ParserCallbacks`, `ParseContext` | Explicit request-owned callback slot; nesting replaces it and destruction clears it without restoring an earlier slot |
| UnitRegistry, all nine definitions | `units` | Exact table order, duplicate mil aliases, invalid marker info, unknown fixed-int enums, reciprocal/multiplication order |

The canonical unit enum retains unknown signed int values. `EdaUnits` is re-exported from the already accepted preview-items co-port. Power calls reuse the accepted pinned SSE2 `kicad_math::reference_libm::pow` implementation. The portable crate contains no unsafe code, process, filesystem, thread-local storage or global mutable state. The parser callback slot belongs to a request runtime; context destruction uses Rust Drop.

The native adapter includes genuine pinned headers and compiles the complete unchanged `common/text_eval/text_eval_parser.cpp` for its actual thread-local pointer. Its unused evaluator bodies remain uncalled; existing function-section garbage collection keeps unrelated dependencies outside this adapter's linked closure. No replacement callback definition or private-member access is used. Raw and unique factories both execute, and a supplied custom visitor proves Accept forwarding without claiming the unported EVAL_VISITOR.

The adapter admits at most 128 operations/roots, 256 AST nodes, depth 24 and 16,384 bytes per byte string. All binary64 values use exact lowercase 16-digit hexadecimal words; arbitrary std::string bytes use hexadecimal too. Null AST children are source-defined. Malformed protocol requests are separate from legitimate calculation-error values. Full 7,686-request native/Windows/Linux/wasm parity, all 99 CTests and the initial 7,632-line golden are checked. Nine semantic tests, exact MSRV1.85, Clippy, formatting and portable compilation pass. Independent correction and initial baseline reviews are clear; 30,526 independent native/Windows/Linux comparisons match. Full target-runtime qualification remains pending.

`EVAL_VISITOR`, `DOC_PROCESSOR`, `EXPRESSION_EVALUATOR` and generated/parser implementation methods retain their original owning units. This bucket constructs documents and invokes caller-supplied visitors; it does not parse or evaluate complete expressions. No existing Rust caller stub was found for these new types.

Nearest-shortest decimal conversion reuses the already locked MIT-licensed `zmij` 1.0.23 dependency (also used by serde_json); fmt presentation and the source smart-integer rule remain explicit. GCC13.3 emits x87 FPREM for std::fmod, quieting signaling NaNs on load, choosing the larger dual-NaN significand and preferring positive sign on ties. It retains that result when calling libm afterward for errno. Direct libm output is therefore not the compiled source's result. All 256 payload/sign/quietness combinations are retained; no native output is rewritten and no alternate reference driver is required. Full hosted libc2.39/wx3.2.4 qualification remains required.
