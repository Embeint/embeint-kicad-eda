# CADSTAR parts-library source port

The complete 75-definition unit `common.io.cadstar.application.pure.p001`
uses canonical byte-based model types in this crate. It has no dependencies,
filesystem, process or GUI imports. `Files` supplies acquisition and errors;
both public file overloads continue through the same header/full-content paths.
The shim supplies request-owned fixture bytes and the native adapter opens real
temporary files. Production file services, process locale and allocation-failure
behavior still need integration; the unit remains `partial`.

External-code decision: this ports the concrete instantiated grammar rather than
introducing a general parser framework. Using another PEG engine would still
require auditing its action/backtracking and exception-marker behavior against
PEGTL, and reproducing the pinned C++ diagnostic type names. The small interpreter
states those source operations directly; no new third-party dependency or parser
library is vendored. The native oracle retains genuine pinned PEGTL.

All 93 pinned rule declarations (302 instantiated table nodes, 89 callable
non-template rules) and 60 action specializations are retained. The generator
reads raw pinned Git source. PEGTL ordered choices rewind input but retain action
mutations. Derived rules inherit matching bodies without invoking the base rule's
action. Required markers belong to their actual sequence/repetition/action span;
exceptions preserve both the error position and final rewound input position.

`ReadContent` preserves source output and returns completed parts/hierarchy even
when a later parse error stops the library. Duplicate maps keep the first value;
duplicate reserved attributes throw at the original action span. Strings retain
NULs, high bytes, continuations and source ordering. Empty optional values remain
distinct from absent values. C++ scoped enum classes have fixed `int` underlying
types and preserve all representable signed 32-bit constructor values. Linux
`long` is modeled explicitly as signed 64-bit on every Rust target.

`helperStringToLong` refuses only empty/whitespace sentry exhaustion, where the
source reads an uninitialized long. Nonnumeric nonempty input returns zero and
overflow saturates as genuine libstdc++ extraction does. Native preflight uses
two initialized stream destinations and calls the genuine helper for every
defined input. Grammar numeric actions match digits before calling that helper.
No successful native reply is substituted. The release oracle disables source
assertions, as the selected target does; a debug-assertion build is a distinct
contract. Diagnostic type spelling follows pinned PEGTL/GCC13.

Requests have at most 128 operations, each byte input at most 65,536 bytes, and
constructor symbols at most 1,024 pins. These are explicit adapter resource
bounds, identical on both sides. The grammar is finite and nonrecursive; the
portable interpreter also fails explicitly above depth 128. No production
filesystem or locale qualification is inferred from the fixture host.

Validation retains 2,116 public programs, three undefined-helper controls and 42
raw controls/successful followups. All 2,161 diagnostic requests agree exactly
between genuine GCC13 C++, Windows Rust, Linux Rust and import-free wasm:
2,137 exact successful protocol results and 24 exact refusals, zero deferrals or
mismatches. Successful protocol results include genuine parse exceptions and
partial models; they do not assert all input libraries are valid. Six semantic
tests, generator checks, current/MSRV builds and Clippy pass. The raw-Git native
build at `663d83d3496957ba0eb3be042b5fdff1b6b21c6b` passes all 95 CTests,
including 19 CADSTAR closure mutations. Independent review found no source parity
defect in all 75 definitions and 3,852 further requests. Those requests also pass
fresh Linux Rust and import-free wasm: the complete 6,013-request stream has 5,989
exact protocol results and 24 exact refusals. The review's CI test-filename finding
is corrected in both the source and generated shared workflows. Hosted
GCC13.3/glibc2.39/wx3.2.4 qualification remains the merge gate.

## Complete operation and definition audit

| Source definitions | Rust implementation and observable validation | Remaining boundary |
| --- | --- | --- |
| `helperStringToLong` | `string_to_long`; whitespace, signs, prefixes, saturation, invalid and undefined sentry controls | Process-global nonclassic locale and allocation failures |
| `checkHeaderHelper`, both `CheckFileHeader` overloads, `CheckContentHeader` | `Parser::check_content_header`, `check_file_header`; prefix/line limits, content and genuine file fixtures, missing-file exception | Production `Files` service |
| `readCadstarHelper`, `ReadContent`, both `ReadFile` overloads | `Parser::read_content`, `read_file`; full libraries, malformed/duplicate libraries, completed partial models and exact diagnostics | Production `Files` service |
| Parser constructor/destructor | `Parser::new`/normal resource-free drop; fresh parser for every program | No owned native resources |
| Two pin constructors, two symbol constructors | `model::{Pin,Symbol}::{new,with_values}`/`Default`; all fields, optionals, signed enum range and bytes observed | Allocation failure |
| All 60 action specializations below | `actions::apply`, generated grammar and interpreter; each named rule sample, malformed neighbors, 250 persistent-state programs; every state/model field encoded | Release assertion profile stated above |
| Grammar/model/archive declarations | Canonical public model and generated rule tables; native source hashes and genuine include dependencies | Future callers must use these types |

The following rows enumerate every recorded action, rather than treating a
successful top-level parse as coverage of otherwise unreachable definitions.

| Recorded specialization | Implementation | Observable corpus path |
| --- | --- | --- |
| `ACCEPTANCE_PART_NAME` | `actions::apply` and generated matching body | `rule-ACCEPTANCE_PART_NAME`, neighbors and state snapshots |
| `ACCEPTANCE_TEXT` | `actions::apply` and generated matching body | `rule-ACCEPTANCE_TEXT`, neighbors and state snapshots |
| `ATTRIBUTE_NAME` | `actions::apply` and generated matching body | `rule-ATTRIBUTE_NAME`, neighbors and state snapshots |
| `CURRENT_FORMAT_NUMBER` | `actions::apply` and generated matching body | `rule-CURRENT_FORMAT_NUMBER`, neighbors and state snapshots |
| `DEFINITION_NAME` | `actions::apply` and generated matching body | `rule-DEFINITION_NAME`, neighbors and state snapshots |
| `DFN_LINE` | `actions::apply` and generated matching body | `rule-DFN_LINE`, neighbors and state snapshots |
| `EQUIVALENT_PIN` | `actions::apply` and generated matching body | `rule-EQUIVALENT_PIN`, neighbors and state snapshots |
| `EQUIVALENT_PINS_GROUP` | `actions::apply` and generated matching body | `rule-EQUIVALENT_PINS_GROUP`, neighbors and state snapshots |
| `EXTERNAL_SWAP_GATE` | `actions::apply` and generated matching body | `rule-EXTERNAL_SWAP_GATE`, neighbors and state snapshots |
| `EXTERNAL_SWAP_GROUP` | `actions::apply` and generated matching body | `rule-EXTERNAL_SWAP_GROUP`, neighbors and state snapshots |
| `HIDDEN_PIN_ENTRY` | `actions::apply` and generated matching body | `rule-HIDDEN_PIN_ENTRY`, neighbors and state snapshots |
| `HIERARCHY_CURRENT_NODE` | `actions::apply` and generated matching body | `rule-HIERARCHY_CURRENT_NODE`, neighbors and state snapshots |
| `HIERARCHY_NODE_ENTRY` | `actions::apply` and generated matching body | `rule-HIERARCHY_NODE_ENTRY`, neighbors and state snapshots |
| `HIERARCHY_NODE_INDEX` | `actions::apply` and generated matching body | `rule-HIERARCHY_NODE_INDEX`, neighbors and state snapshots |
| `HIERARCHY_NODE_NAME` | `actions::apply` and generated matching body | `rule-HIERARCHY_NODE_NAME`, neighbors and state snapshots |
| `HIERARCHY_PARENT_NODE` | `actions::apply` and generated matching body | `rule-HIERARCHY_PARENT_NODE`, neighbors and state snapshots |
| `HIERARCHY_PART_NAME` | `actions::apply` and generated matching body | `rule-HIERARCHY_PART_NAME`, neighbors and state snapshots |
| `INTERNAL_SWAP_GATE` | `actions::apply` and generated matching body | `rule-INTERNAL_SWAP_GATE`, neighbors and state snapshots |
| `INTERNAL_SWAP_GROUP` | `actions::apply` and generated matching body | `rule-INTERNAL_SWAP_GROUP`, neighbors and state snapshots |
| `MAX_PIN_COUNT` | `actions::apply` and generated matching body | `rule-MAX_PIN_COUNT`, neighbors and state snapshots |
| `MXP_LINE` | `actions::apply` and generated matching body | `rule-MXP_LINE`, neighbors and state snapshots |
| `NGS_LINE` | `actions::apply` and generated matching body | `rule-NGS_LINE`, neighbors and state snapshots |
| `NPV_LINE` | `actions::apply` and generated matching body | `rule-NPV_LINE`, neighbors and state snapshots |
| `PAC_LINE` | `actions::apply` and generated matching body | `rule-PAC_LINE`, neighbors and state snapshots |
| `PART_ATTRIBUTE` | `actions::apply` and generated matching body | `rule-PART_ATTRIBUTE`, neighbors and state snapshots |
| `PART_DESCRIPTION` | `actions::apply` and generated matching body | `rule-PART_DESCRIPTION`, neighbors and state snapshots |
| `PART_ENTRY` | `actions::apply` and generated matching body | `rule-PART_ENTRY`, neighbors and state snapshots |
| `PART_NAME` | `actions::apply` and generated matching body | `rule-PART_NAME`, neighbors and state snapshots |
| `PART_NUMBER` | `actions::apply` and generated matching body | `rule-PART_NUMBER`, neighbors and state snapshots |
| `PART_VALUE` | `actions::apply` and generated matching body | `rule-PART_VALUE`, neighbors and state snapshots |
| `PART_VERSION` | `actions::apply` and generated matching body | `rule-PART_VERSION`, neighbors and state snapshots |
| `PCB_ALTERNATE` | `actions::apply` and generated matching body | `rule-PCB_ALTERNATE`, neighbors and state snapshots |
| `PCB_ATTRIBUTE` | `actions::apply` and generated matching body | `rule-PCB_ATTRIBUTE`, neighbors and state snapshots |
| `PCB_COMPONENT` | `actions::apply` and generated matching body | `rule-PCB_COMPONENT`, neighbors and state snapshots |
| `PINLABEL_ENTRY` | `actions::apply` and generated matching body | `rule-PINLABEL_ENTRY`, neighbors and state snapshots |
| `PINNAME` | `actions::apply` and generated matching body | `rule-PINNAME`, neighbors and state snapshots |
| `PINNAME_ENTRY` | `actions::apply` and generated matching body | `rule-PINNAME_ENTRY`, neighbors and state snapshots |
| `PINNUM` | `actions::apply` and generated matching body | `rule-PINNUM`, neighbors and state snapshots |
| `PIN_ENTRY` | `actions::apply` and generated matching body | `rule-PIN_ENTRY`, neighbors and state snapshots |
| `PIN_IDENTIFIER` | `actions::apply` and generated matching body | `rule-PIN_IDENTIFIER`, neighbors and state snapshots |
| `PIN_LOADING` | `actions::apply` and generated matching body | `rule-PIN_LOADING`, neighbors and state snapshots |
| `PIN_POSITION` | `actions::apply` and generated matching body | `rule-PIN_POSITION`, neighbors and state snapshots |
| `PIN_SIGNAL_NAME` | `actions::apply` and generated matching body | `rule-PIN_SIGNAL_NAME`, neighbors and state snapshots |
| `PIN_TYPE` | `actions::apply` and generated matching body | `rule-PIN_TYPE`, neighbors and state snapshots |
| `READONLY` | `actions::apply` and generated matching body | `rule-READONLY`, neighbors and state snapshots |
| `SCH_ALTERNATE` | `actions::apply` and generated matching body | `rule-SCH_ALTERNATE`, neighbors and state snapshots |
| `SCH_NAME` | `actions::apply` and generated matching body | `rule-SCH_NAME`, neighbors and state snapshots |
| `SCH_PCB_ATTRIBUTE` | `actions::apply` and generated matching body | `rule-SCH_PCB_ATTRIBUTE`, neighbors and state snapshots |
| `SCM_ATTRIBUTE` | `actions::apply` and generated matching body | `rule-SCM_ATTRIBUTE`, neighbors and state snapshots |
| `SPICE_MODEL` | `actions::apply` and generated matching body | `rule-SPICE_MODEL`, neighbors and state snapshots |
| `SPICE_PART_NAME` | `actions::apply` and generated matching body | `rule-SPICE_PART_NAME`, neighbors and state snapshots |
| `SPI_LINE` | `actions::apply` and generated matching body | `rule-SPI_LINE`, neighbors and state snapshots |
| `STEM` | `actions::apply` and generated matching body | `rule-STEM`, neighbors and state snapshots |
| `STM_LINE` | `actions::apply` and generated matching body | `rule-STM_LINE`, neighbors and state snapshots |
| `SYMBOL_ENTRY` | `actions::apply` and generated matching body | `rule-SYMBOL_ENTRY`, neighbors and state snapshots |
| `SYM_ELEMENT_NAME` | `actions::apply` and generated matching body | `rule-SYM_ELEMENT_NAME`, neighbors and state snapshots |
| `USER_PART_ATTRIBUTE` | `actions::apply` and generated matching body | `rule-USER_PART_ATTRIBUTE`, neighbors and state snapshots |
| `USER_PART_ATTRIBUTE_NAME` | `actions::apply` and generated matching body | `rule-USER_PART_ATTRIBUTE_NAME`, neighbors and state snapshots |
| `VALUE` | `actions::apply` and generated matching body | `rule-VALUE`, neighbors and state snapshots |
| `STR_SEGMENT_EXCLUDING` | `actions::apply` and generated matching body | String-valued named rules and continuation programs |
