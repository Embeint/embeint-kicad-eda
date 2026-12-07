<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# BOM settings source audit

Own `common.settings.application.thin.replacement.p001`, all 24 definitions and
continuations of `common/settings/bom_settings.cpp` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Portable bodies are in
`kicad-bom-settings`; canonical WxString and the accepted core AdlSerializer are
reused. The JSON host supplies only nlohmann primitives, not any BOM algorithm.

| Owned surface | Implementation and observed state | Remaining qualification |
| --- | --- | --- |
| BOM_FIELD ==, !=, < | Full field equality/negation; ordering by name only, including raw wide units and embedded NUL | Standard string allocation/representation |
| BOM_FIELD to/from JSON | Four exact keys, original read order and partial mutation; destination JSON assigned after construction | Production wx assertion host on invalid wide text |
| BOM_PRESET ==, !=, < | All ten members including readOnly; name-only order independent of equality | Standard vector/string allocation traces |
| BOM_PRESET to/from JSON | Nine serialized keys, readOnly omitted/preserved; fields default empty, scope defaults reference, include-excluded defaults false. Vector conversion completes before assigning the destination. Required/default fields keep source order and exception state | Same assertion/storage limits |
| Four view factories and BuiltInPresets | Exact names, flags, field order/labels/grouping and source list order | Standard temporary/copy/allocation traces |
| BOM_FMT_PRESET ==, !=, < | All nine members including readOnly; name-only order | Standard string representation |
| BOM_FMT_PRESET to/from JSON | Eight serialized keys, readOnly omitted/preserved, optional BOM flag defaults false; exact read/mutation order | Production wx assertion host |
| CSV/TSV/Semicolons and BuiltInPresets | Exact names/delimiters/flags and list order | Standard temporary/allocation traces |

Minimum header co-port in `include.settings.application.pure.p001`: the three
value declarations/defaults, fixed-underlying-int BOM_FILTER_SCOPE, and the two
enum JSON mapping bodies. Recognized strings are reference/visible/all; every
unrecognized JSON value or unrecognized stored enum serializes/maps to reference
as the source macro specifies. Raw enum values preserve the full int32 domain;
no out-of-enumerator guard is imposed on this scoped enum. Header owner changes
notes only; its other fields/status and AddSnapInferenceParams remain untouched.
No unrelated settings class/constructor or PARAM_LIST body is claimed. There is
no open topic import or new external library version.

Name-only ordering is exposed as name_less instead of an Ord implementation:
the source compares only names for < but all members for ==, which would violate
Rust's Ord/Eq consistency contract. The != operator retains exact equality
negation. Default state and readOnly are separate from serialized state; a
roundtrip is not incorrectly made to recover an omitted flag. _HKI is wxT, a
literal marker, not runtime translation.

from_json preserves each completed earlier member on failure. fields_ordered is
converted into a temporary vector, so a bad later field leaves the old vector
intact. to_json builds a temporary JSON object and only then replaces its target.
Unknown keys are ignored. The accepted wx serializer decodes JSON byte strings
through FromUTF8/c_str and encodes ToUTF8/c_str, including NUL truncation. BOM
logic neither replaces these calls nor normalizes their results.

The source's wxOnAssert dependency remains unavailable in production. Passing
the accepted deferred_assert reports its exact core-header owner when reached;
the BOM bodies and continuations after it are fully implemented. Explicit
returning-assert fixture programs exercise those continuations. The native
adapter installs a genuine returning wx assertion handler in each isolated
request, and to_json results record its actual call count. returning_assert
selects Rust host availability; native always supplies that real handler so its
defined continuation can be observed. Production-unavailable cases are deferred,
never relabeled as successful or removed. Other callback/library allocation and
assertion lifecycle traces remain unqualified.

Native calls use the unchanged actual source and actual BOM structs. Both final
drivers link the real adapter after accepted adapters. No fake settings/base
constructor, header replacement, private-state reset or source patch is allowed.
RunIsolated contains the request's assertion hook/enum static state. Tagged JSON
wire values retain raw string bytes, signed/unsigned numbers, binary64 bits,
arrays and ordered objects, including duplicate input keys resolved by actual
object assignment. This avoids losing invalid UTF-8, NULs or nonfinite storage
in a Unicode-only transport. It is a primitive host fixture, not a JSON-library
replacement or a claim that other nlohmann operations have been ported.

Protocol budgets: 16 steps, 128 wide units per raw string, 32 fields per raw
state; JSON wire has depth eight, 4,096 nodes, 32,768 aggregate bytes, 64 children,
1,024 bytes/string and 128 bytes/key. These are harness bounds, not C++ undefined
domains. JSON conversion may produce 64 fields from a wire array; that result is
observed without imposing the separate raw-fixture field limit. Integer -0 is
valid where integers are required; float spellings are refused. Portable BOM code
uses fallibly reserved allocation and introduces no input-driven recursion, I/O,
GUI type, clock or global mutable state.

## Clean checkpoint validation

Compiled head `83309ce01f14081709f8e123b69285a3c8bf1118`, tree
`b7bf9b52251c93f18c734ea457b2ab402dde4ea2`, passes the genuine audited build
and all 42 CTests, including eight source/owner/link mutations. Actual unchanged
BOM source, including its PARAM_LIST instantiations, compiles once. No fake base
or settings implementation is linked. Native Windows Git verifies 1,297 pin and
306 overlay blobs; provenance binds 379 compilation entries. Embedded and sidecar
provenance agree at the clean checkpoint.

The 1,011 public programs (295 field, 362 view, 354 format) give 944 exact and 67
precise production wxOnAssert deferrals, zero failed/unprocessed. Native records
3,350 successful steps and 1,029 genuine JSON exceptions: 587 id403, 421 id302,
21 id304, with state after every operation. The 43 refusal/lexical probes plus
43 immediate conversions give 86 control rows. C++ matches 1,030 of all 1,097 rows
exactly and produces genuine defined results for every deferred row. Windows/
Linux Rust bytes and import-free wasm agree on all 1,097 replies, deferrals included.

All 67 deferred programs were also replayed with the returning assertion host:
their complete continuations match C++, Windows Rust, Linux Rust and fresh wasm.
The extended wasm run has 1,164 rows. Original cases, deferrals and frozen evidence
remain unchanged; this does not qualify the production assertion host or make a
deferred public case green. It verifies the continuation after every reached
unavailable call.

Current Rust and exact MSRV1.85.0 pass two scoped tests. fmt, clippy with warnings
denied, portable BOM wasm, generator and both fresh wasm runs pass. Linux build/
tests/clippy/controls/partial comparison finish with captured Bash exit0. The
14 planner, 19 transport, 16 trigger, 16 policy and two export tests, all 47 filters,
actionlint, unit/source accounting and golden policy pass. All 94 corpus runners
resolve to actual Cargo binaries. Wasm uses Node22.22.1/V8 12.4.254.21-node.35.
No existing Rust UNPORTED caller names these new functions/types. Existing opaque
FIELDS_TABLE_BOM_SETTINGS slots and other settings constructors are unchanged.
The header owner preserves every field except minimum co-port notes.

Bindings/reports: `validation/2026-12-07-83309ce0/`. Retained Linux
`/home/karlvonrichter/bom-settings-p001-native-20261207/evidence-8330` preserves
both drivers, source archive, compile/link/provenance/CTest data, all streams,
Windows/Linux Rust binaries, raw logs/exit receipt, wasm and 146 startup dependency
hashes (not full lazy-module traces). Main archive:
`C:/Users/KarlVonRichter/AppData/Local/Temp/bom-settings-next/native-artifacts-8330.tar.gz`,
SHA256 `fa9d8e3354e3621fbc684169996f419be1f4d4c3ba76ffb03d474ebf4650294a`.
ELF SHA256
`85b792ec8f60ff5bcd2eb00c5c09684277c59d801a5e762c1435bea33ee3aeff`.
Separate `assert-continuation-evidence-8330.tar.gz` beside it preserves continuation
data/extended wasm, SHA256
`0207ee6739930ebf5b887da028511ae10206c75cac5cd6d648f89975daeadc92`.

All 24 owned bodies/continuations and two minimum enum mapping bodies are
implemented. Status remains partial, no golden: actual GCC15.2/glibc2.43/wx3.2.9
is diagnostic. Exact-head GCC13.3/glibc2.39/wx3.2.4 CI and independent review remain
pending. Production assertion availability, standard allocation/copy/static-table
traces, other settings bodies and other runtime environments remain unqualified.
Final publication must preserve all compiled sources, adapters, corpus and
build/workflow inputs unchanged from the checkpoint.
