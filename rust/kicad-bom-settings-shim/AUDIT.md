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
valid where integers are required; float spellings are refused. Portable BOM code uses fallibly reserved allocation and introduces no
input-driven recursion, I/O, GUI type, clock or global mutable state. Existing caller/UNPORTED wiring and final counts will be recorded after
genuine validation. No golden or completed target qualification is claimed.
