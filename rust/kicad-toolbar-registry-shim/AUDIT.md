<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Toolbar context-menu factory registry

Unit `common.tool.ui.application.pure.p001`, pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, owns six definitions and their complete
continuations in `common/tool/ui/toolbar_context_menu_registry.cpp`.

| Definition | Portable body and observable coverage | Remaining qualification |
| --- | --- | --- |
| getActionMenus | One stable action map in the application-owned context, ordered unsigned byte-string keys, initially empty | Native global initialization/teardown and node identity |
| getGroupMenus | Independent group map with the same value semantics | Same lifetime/node limits |
| RegisterMenuFactory | By-value nullable callable replaces the matching entry; new key copy/reservation fallible, value stored before old value destruction | Standard node/allocator and callable destructor/reentrancy traces |
| RegisterGroupMenuFactory | Identical mutation in the independent group namespace | Same allocation/lifetime limits |
| GetMenuFactory | Missing or empty registration returns empty; otherwise return a host-provided independently owned copy, propagating a throwing target copy | Standard std::function storage/allocator representation |
| GetGroupMenuFactory | Same copied-value behavior in the group namespace | Same standard storage limits |

The six bodies are implemented in `kicad_tool_framework::toolbar_registry` with no
owned or dependency deferral. One explicit application-owned context replaces the
native process globals, as portable code cannot own mutable globals. The generic
host callable type implements CopyFactory; null is Option::None. No menu is
constructed or invoked by the registry source. The module neither fabricates a
TOOL_MANAGER nor implements ACTION_MENU. No existing UNPORTED caller names these
six functions. The header owner `include.tool.ui.application.pure.p001` changes
notes only for the minimum class/factory-alias declarations; all other fields and
statuses remain unchanged. No open topic is imported and no library is added.

Portable map storage is a fallibly reserved sorted vector. Keys retain arbitrary
bytes, empty strings, embedded NULs and unsigned-byte lexical order. Null factories
remain stored entries even though a lookup has the same empty callable result as
a missing key. New key/value construction precedes insertion. On replacement the
new value is stored before dropping the old one, matching std::function's moved
temporary/swap assignment. Copies outlive replacement and evolve independently.
Standard container node identity, allocation-failure injection and callback
destructor reentrancy require separate host qualification; this is not a claim
that sorted-vector allocation traces equal std::map/std::function allocation.

The actual unchanged C++ source and real adapter compile in separate archives.
The new adapter links after accepted adapters in both drivers, preserving their
weak-template selection order. Eight closure mutations reject missing/duplicate
compilation, wrong source owner/archive, omitted driver and missing adapter.
Each native request uses RunIsolated; real global maps initialize and mutate in
the child, with no private-map reset, fake constructor or parent-state leakage.

The fixture stores actual std::function targets carrying a tag, uint32 counter,
copy/call exception flags and request-owned trace. A successful invocation returns
a genuine null unique_ptr<ACTION_MENU>; a throwing target copy/call and empty
std::function invocation exercise real C++ exception paths. It does not stand in
for a live menu or claim to qualify creating one. Portable fixtures expose the
same captured state/copies, trace and ordinary unsigned counter wrapping. Native
operator(), not adapter-manufactured output, generates the trace/call result.
Both maps and every retained slot are observable through genuine copied lookups.

The protocol validates all operations before mutation. Bounds: 256 operations,
32 retained slots and 128 raw key bytes; these are harness budgets, not C++
undefined domains. All uint32/byte/slot fields accept integer -0 and refuse float
spellings. Programs cover missing/empty/overwritten factories, independent maps,
retained copies after replacement, repeated getters, self-copy and slot aliasing,
throwing copies with unchanged destinations, throwing calls with retained counter
mutation, null-call exceptions, raw byte keys and maximum budgets.

Public fixed-seed corpus has 1,136 programs. Malformed/refusal/raw-protocol probes
and immediate successful register/get/call followups have 204 rows. Current/MSRV,
native, wasm, source bindings and final validation counts will be recorded below.
No golden or completed target qualification is claimed.
