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
temporary/swap assignment. Owned copies outlive replacement. Value-captured fixture counters evolve
independently; host copies retain any intentional sharing of captured referents.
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

## Clean checkpoint validation

Compiled head `e28c16ebf8d94037d313c45df70f84d968509960`, tree
`06d12aef7c65e3c3bc70e77a989218fb7131f693`, passes the genuine audited native
build and all 42 CTests, including eight closure mutations. Native Windows Git
independently verifies all 1,297 pinned source blobs and 306 overlay blobs. There
are 379 compilation entries. Embedded provenance equals the sidecar and binds
the clean checkpoint. The header co-port record preserves all fields but notes.

All 1,136 public programs compare exactly, zero deferred, failed or unprocessed.
They perform 23,520 registrations, 17,053 getters, 7,698 retained-copy operations
and 7,181 clears. Getters observe 5,050 nonempty and 11,335 empty results, plus
668 genuine target-copy exceptions. Callback traces contain 2,442 successful
nonnull-callable invocations returning null owned menus and 97 throwing calls;
7,851 empty-callable invocations raise bad_function_call. Legitimate exception
results and retained mutation are exact observations, not deferrals or failures.
The 102 malformed/raw-protocol probes each have an immediate successful
register/get/call followup, giving 204 rows. All 1,340 C++/Windows Rust/Linux Rust/
import-free wasm replies agree; Windows/Linux Rust bytes match too.

Current Rust and exact MSRV1.85.0 scoped suites pass six tests, including the
accepted terminal-cleanup regressions. fmt, clippy with warnings denied, portable
framework wasm, generated corpus and fresh wasm execution pass. Linux build/
tests/clippy/controls/strict comparison finish with directly captured Bash exit0.
14 planner, 19 transport, 16 trigger, 16 policy and two export tests, all 47
filters, actionlint, source/unit accounting and golden policy pass. All 94 corpus
runner registrations resolve to actual Cargo binaries. Import-free wasm executes
with Node22.22.1/V8 12.4.254.21-node.35.

Compact bindings/reports: `validation/2026-12-07-e28c16eb/`. Retained root
`/home/karlvonrichter/toolbar-registry-p001-native-20261207/evidence-e28c` keeps
both native drivers, genuine source archive, build/link commands, provenance,
all CTest results, requests/replies/controls, Windows/Linux Rust executables,
raw MSRV/Linux logs and exit receipt, wasm and 146 startup ldd dependency hashes.
This is not a full lazy-module trace. Full archive:
`C:/Users/KarlVonRichter/AppData/Local/Temp/toolbar-registry-next/native-artifacts-e28c.tar.gz`,
SHA256 `581d48585618b4208fd45585c18db4f9e603a84c5bcea7d7145cfaeb713ca849`.
ELF SHA256
`6676f3b44cc2fa6b187f64bad1e40ac2bdd59270580246e7f59e773662e69d09`.

All owned bodies and continuations are implemented. Status remains partial with
no golden. Actual local GCC15.2/glibc2.43/wx3.2.9 is diagnostic; exact-head target
GCC13.3/glibc2.39/wx3.2.4 CI and separate independent review remain pending.
Standard callable/container storage, allocation/lifecycle/reentrancy traces,
singleton initialization/teardown and live menus remain host qualification.
Final evidence publication must preserve every compiled source, adapter, corpus
and build/workflow input unchanged from the checkpoint.
