# Tool framework header body audit

The later terminal-host correction is documented in
`port/findings/tool-framework-terminal-host-correction.md`. `Error::Terminate`
stops modeled C++ caller destruction/release callbacks across parameter forwarding,
implicit action conversion, PushTool and zoom construction. Ordinary errors and
`Unported` instrumentation retain cleanup. Four host-protocol tests cover this
distinction separately from unchanged 631-request native/wasm and 750 additional
comparison streams. The compiled-checkpoint evidence below remains historical.

Unit `include.tool.application.ui.p005`, source pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, accepted starting base
`1b978f35ff2ab348a979addeb03dfd33517fb099`. GPL-3.0-or-later derived
implementation; the unchanged source headers retain their original notices.

The implementation is `kicad-tool-framework`, with a separate JSONL shim. No
geometry, property, native event-pump, native constructor or source-unit body is
adopted by this unit. The draft claim precedes implementation (PR #169).

## Source and inventory

`prepare.py` exports raw Git blobs with both EOL settings fixed, compares every
exported file to `cat-file --batch`, and records the full source manifest. The
owned source ranges are the entire four headers, totalling 1,078 lines.

| Header | Raw blob | SHA-256 |
| --- | --- | --- |
| tool_manager.h:1–699 | a7eb1a6493f6dc5b4d9baa180962314b69a2af0c | f894c5725009196c00774eb630bfee863e9a4a890ba6a8b117d9033188f17d28 |
| tool_menu.h:1–114 | 41f81d4335717b0eb27d6adabf762bd4f4f0b17f | 68ed1c984db112a03a298ae67ede877b32bd1304e3a1f22592f2a674b94dcf40 |
| tools_holder.h:1–217 | 93d1ef039ab25e0ea4116bbbc530d270d815a10a | 9c5ebdba5d74b77a7336c055c1b4dc2f86301a10b075aaaa65fb771402abee50 |
| zoom_menu.h:1–48 | 8e3a10dd4f75596d4ae191ba0ea29e5311178554 | 07284ee03a73a4c0e058828af2e6fd058f0dce3caffbe84a30a996d000a3e25c |

The generated record has 48 USRs: 30 manager, 14 holder, two scoped pusher,
one submenu getter and one zoom factory. Three manager template bodies each
have two whitespace variants of their `enable_if` USR. The canonical raw pin
contains 27 manager definitions, covering both variants of each of those three
entries. Some extracted template USRs also retain a trailing bool parameter
that is absent from the pinned definition. No extra `aNow` argument is invented:
the pinned wrappers pass their literal `true`/`false` to `doRunAction`. The
inventory is retained; the raw pinned body is the behavior contract.

## Every owned body

| Upstream symbol(s) | Portable body and branches | Observation / evidence | Remaining dependency |
| --- | --- | --- | --- |
| GetActionManager, GetView, GetViewControls, GetModel, GetSettings, GetToolHolder | manager's direct opaque-identity accessors | six distinct values, nulls, model clearing, repeated reads in manager-state fixtures | real environment setup belongs to source owner |
| ClearModel | writes only model=null | before/after environment retains all other pointer identities | none for a supplied state |
| GetCurrentToolId | empty→-1, otherwise **front**, irrespective of registration | empty/nonempty/multiple/negative/absent IDs | none |
| GetCurrentTool | calls `FindTool(GetCurrentToolId())`, including -1 | production deferral for empty/nonempty active stacks | `TOOL_MANAGER::FindTool(int)`, common.tool.application.ui.p008 |
| GetCurrentToolState | id-index lookup using current ID; returns mapped value or null | an index entry for -1 is returned even with no active tools; null mapped values retained | no dereference of TOOL_STATE |
| GetTool<T> | lookup by **pointer identity** of `typeid(T).name()`, static downcast if present; null otherwise | real TOOL_BASE-derived A/B fixtures (B has a secondary TOOL_BASE subobject and an adjusted derived-pointer identity); a separate string with identical A name does not match; invalid non-null static downcast refused before execution | host supplies RTTI pointer identity, the adjusted derived-pointer identity and valid derived-object relation; no name hashing/string substitution |
| Tools | fallible copy of registration-order vector | duplicate/null pointers, caller mutation of returned copy leaves original intact | allocation refusal is typed |
| isRegistered | pointer membership in tool-state map | null key, distinct keys, absent keys; independent of active list | none |
| IsContextMenuActive | direct flag | true/false fixtures | none |
| VetoContextMenuMouseWarp | sets warp=false only | repeated veto leaves cursor/menu-active/environment unchanged | none |
| GetMenuCursorPos | VECTOR2D value copy | exact bits: signed zero, subnormal, infinities, qNaN/sNaN; no arithmetic | accepted vector representation |
| RunAction(name) / RunAction(action) | empty any, now=true, commit=null, default API=false; returns callee bool | public production deferrals; separate recording probes return true/false and throw | doRunAction, common.tool.application.ui.p008 |
| RunAction(name,T), both extracted enable_if variants | static_cast<T>(lvalue aParam), construct any, dispatch now=true; excludes convertible **T\*** | genuine-header positive and negative compilation; name COMMIT*/derived*/nullptr accepted; explicit reference removes the named candidate but full calls can select the action overload through implicit TOOL_ACTION construction | doRunAction as above |
| Named RunAction overload-set fallback | when T* cannot be formed (or is convertible to COMMIT*) and T itself remains action-eligible, construct TOOL_ACTION(name), execute action overload, destroy temporary after header locals | genuine unrenamed full-call compile + assembly selection; diagnostic ctor/dispatch/destructor success/failure order; default constructor call defers p007 | TOOL_ACTION::TOOL_ACTION(string,...), ~TOOL_ACTION, common.tool.application.ui.p007 |
| RunAction(action,T), both extracted variants | same lifetime, excludes convertible **T** | action COMMIT*/derived*/nullptr rejected; ordinary values and const references accepted | doRunAction as above |
| RunSynchronousAction(action,commit), templated and empty | now=true, exact commit identity (including null), API=false; same typed parameter lifecycle | separate diagnostic probes preserve commit and bool/throw result; genuine compile instantiations include pointer parameters | doRunAction as above |
| PostAction(name), PostAction(name,T) | now=false, commit=null; name form has no commit exclusion | empty/default/typed and COMMIT* parameter compile cases; callee bool preserved | doRunAction as above |
| PostAction(action,T), both extracted variants | now=false, excludes convertible T, commit=null; returns bool | matching action enable_if evidence and typed lifetime probes | doRunAction as above |
| PostAction(action) | empty any, now=false, commit=null; **void**, discards bool | recording true/false replies both yield null; exceptions still propagate | doRunAction as above |
| PostAPIAction(action,commit) | empty any, now=false, exact commit, API=true; returns bool | separate diagnostic probes, including null commit | doRunAction as above; no fabricated safe queued-commit lifetime |
| TOOLS_HOLDER::~TOOLS_HOLDER | empty body, then reverse member destruction: vector<string> then SELECTION | real header destructor on explicit holder fixture; portable explicit fallible cleanup; noexcept violation→Terminate | actual SELECTION lifecycle source remains host-owned |
| GetToolManager, GetToolDispatcher | direct pointer return | distinct/null fixture identities | real holder construction deferred |
| GetCurrentSelection | mutable reference to stored dummy selection | genuine selection-header hover mutation through returned reference is retained | generic portable S; no synthetic native selection constructor |
| ToolStackIsEmpty | vector emptiness only | empty, repeated names, >3 supplied entries | PushTool/PopTool stack algorithms are source-owned; no header depth truncation |
| GetDoImmediateActions, GetDragAction, GetMoveWarpsCursor | direct member returns | all named drag values and int extremes (enum class fixed underlying int); true/false | no host preference fetch |
| RegisterUIUpdateHandler(int,conditions), UnregisterUIUpdateHandler(int), DisplayToolMsg, SelectToolbarAction, RefreshCanvas | genuine empty default virtual bodies | defaults followed by unchanged getters and selection; real reference arguments, no invalid sentinel references | no invented callbacks |
| ConfigBaseName | empty wxString | empty scalar-unit sequence | accepted wxString storage |
| SCOPED_TOOL_PUSHER constructor | copy whole event member **before** PushTool; hold non-null live holder; failed copy never pushes, failed push destroys copy without popping | diagnostic event member-copy log, successful/failing virtual seams; null guard preserves copy-failure precedence | default PushTool→common.tool.application.ui.p008; event construction/init→common.tool.application.ui.p007 |
| SCOPED_TOOL_PUSHER destructor | PopTool(stored copy), then event destruction; noexcept termination if pop throws; no copy/move construction | normal, temporary scope, nested scopes, body failure, push/copy failure; C++ terminating destructor runs in a child and serializes its actual final event log | explicit `finish`/`with_scope` retain typed deferral rather than Rust Drop swallowing errors; borrow enforces holder lifetime |
| TOOL_MENU::GetSubMenus | mutable reference to actual vector of shared owners | reverse/clear/duplicate owner, empty owner, alias count and release; legal shared_ptr aliases own real int fixtures, no GUI object dereference | TOOL_MENU constructor/destructor and real ACTION_MENU construction remain source-owned |
| ZOOM_MENU::create | allocate fresh ZOOM_MENU using **same m_parent**, return as ACTION_MENU*; release allocation after throwing construction | original-parent null/non-null, fresh identity, allocation failure and constructor deferral; separate diagnostic construction seams | ZOOM_MENU::ZOOM_MENU→common.tool.application.ui.p008; foreign GUI base is explicitly a fixture |

## Parameter representation and lifecycle

`parameter.rs` reuses the accepted `AnyType`, `TypeInfo` and
`use_internal_storage` ABI decision from `kicad-include-pure::ki_any`. It does
not call that module's infallible erased `Box::new`. Instead a statically typed
parameter temporary lives in `Option<T>` when internal, or in a one-element
fallibly reserved vector when external. The host's `Allocation` hook can fail
before construction; the real allocation uses `try_reserve_exact` as well.

The probe TypeInfo uses its actual pinned-oracle GCC mangling N9tool_p0055PROBEE, rather than a synthetic type label.

By-value arguments represent an already constructed C++ function parameter.
`static_cast<T>(aParam)` makes a copy temporary, which is moved into the any;
the moved-from cast temporary dies before dispatch, the contained object dies
after dispatch even on a throwing callee, and the by-value argument dies last.
Explicit reference T keeps the reference cast and any copies directly; the
caller owns the referenced object's lifetime. Host exception type and complete `what` text are retained through the accepted `Thrown` value. The default wrappers construct
an empty any, retaining its absence rather than injecting an action's default
parameter. Numeric/pointer payloads preserve their concrete type.

The production default host calls are unavailable, so no action event is
fabricated, no queue is drained or created, no state is restored prematurely,
and no promise is made that a queued COMMIT remains alive. `doRunAction` owns
those source effects. The header wrappers' own temporary cleanup and return
continuations remain implemented and are observed through diagnostic seams.

## Oracle and refusal boundaries

`tool_framework_p005.cpp` includes the four owned headers unchanged from the
raw source export. All affected tool classes and aliases are renamed in this
TU, isolating their definitions from genuine native names and earlier weak
definitions. Access uses explicit-instantiation member pointers; the pin is
not patched. Foreign ACTION_MENU/CONDITIONAL_MENU/TOOL_INTERACTIVE fixture
interfaces support header state only, and implement no real native methods.
SELECTION uses its actual pinned inline constructor and the real VIEW_GROUP
base; unused renamed out-of-line virtual slots fail closed. TOOL_ACTION's
renamed fixture supplies a defined reference object and no registration.

Manager/holder/menu/zoom fixtures are explicitly tagged state fixtures. Their
adapter-local constructors are never reported as successful native public
construction. `construct` requests and production unavailable calls report
the exact source-owner deferral. Only explicitly whitelisted adapter-local REFERENCE_BOUNDARY throws become labelled result observations, following accepted include_settings_p001.cpp. Each includes exact owner/symbol/actual arguments, prefix events, and separately labelled instrumentation unwind. This is an incomplete prefix observation, never a successful native method output. All 25 such requests remain Rust Unported/deferred; generic oracle UNPORTED, parse errors and genuine/unexpected failures still fail. Constructor-only requests and implicit conversion before an owned body explicitly say no constructor qualification.

The original unrenamed header is separately
compiled for positive/negative instantiation evidence in CTest; it has no
constructor/backend substitutions and needs no GUI execution.

The CMake adapter is last in BOTH kicad-oracle and oracle-dispatch-test. Earlier
archive/link/registration order is unchanged. No additional native library or
reference source archive is needed. A separate adapter-local renamed callback
TU, `reference/tool_framework_calls.cpp`, preserves the real out-of-line
PushTool/PopTool call boundary with IPO disabled; it precedes the adapter in
both executables. It is diagnostic instrumentation, never a co-port of those
source-owned methods. This is compatible with the common shared
oracle profile. Shared transport retains run/head/producer-attempt/checksum,
raw-source, overlay and exact runtime-library verification.

Public cases, diagnostic cases and refusals are three separate files and
separately counted by the comparison script. `*_probe` results are always
marked `diagnostic dependency seam`; successful fixture callbacks do **not**
qualify doRunAction, TOOL_EVENT::init, PushTool, PopTool or native constructors.
No golden is created. Compile-time ill-formed controls carry `ill-formed:`;
runtime UB guards carry `undefined:`; duplicate-map input is separately an invalid fixture (a C++ map cannot have duplicate keys). Neither is silently counted as a native
successful operation. Every native control is followed by a successful state
fixture on the same process. Fixture arrays/step sequences are bounded to 64, strings to 128 bytes, and the identity table to 64 live base-tool objects; these are harness resource bounds, not C++ UB rules. Secondary-base casts return separate derived-pointer identities. The generator uses a fixed 32-bit LCG and literal
IEEE words, never host libm.

## Accepted callers and co-ports

Searches of accepted Rust bodies/findings at the starting base found no
implemented TOOL_MANAGER, TOOLS_HOLDER, TOOL_MENU or ZOOM_MENU caller and no
`UNPORTED` call targeting this unit. The accepted `ToolActionId` in
hotkeys_basic is an opaque action identity and is unchanged. The 214 inventory
hard dependents are scheduling information, not implemented callers.

Accepted AnyType/type/storage and vector/WxString abstractions are reused.
Tool/event/selection host seams are minimum typed interfaces, not new source
ownership. No sibling properties or geometry body changes are made. Live
shared-oracle comparison of accepted ki_any/vector callers remains part of
validation; this does not turn inventory readiness into callee availability.

## Qualification status

The final local native checkpoint is commit
`9528632abfefe32a33053100b4ddc6ba51987a56`, tree
`bcb5248dc27fbf14c725db60a7ffc9cfbf46b734`. It merges only accepted
origin/rust `00d721e0b2e5feb2a8dd6133785c1906219f3d70`; that accepted
planner/docs delta changes no compiled C++ inputs. A clean raw export at this
checkpoint verifies all 1,280 blobs; 354 compilations pass the strict-FP audit.
Final full build and **31/31 CTests** pass, including **26 positive / nine
ill-formed genuine unrenamed header compilations**, assembly evidence of the
TOOL_ACTION constructor/action-overload fallback, and the process regression.

The live C++ comparison has **413 public requests: 388 fixture comparisons,
25 precise source-owner deferrals, zero failures**, no extra replies or
unprocessed cases. Separately, **194 diagnostic programs** and **12 controls
with 12 immediate successful continuations** compare exactly. The original
412 public and 186 diagnostic programs remain unchanged prefixes; the former
false expression refusal is retained unchanged as an ordinary diagnostic
request. Compile-time ill-formed expressions are distinct from runtime UB.
The same **631 ordered requests** execute in import-free wasm against these
new native Rust replies, using Node 22.22.1 / V8 12.4.254.21-node.35.

The initial failed diagnostic stream had 694 replies for 631 requests and is
retained with its hash. An unexpected child exception escaped into inherited
stdin dispatch. Adapter-local catch paths now exit that child with failure;
the parent throws a genuine native failure. The actual-process regression
injects an unexpected throw, requires exactly one failure, and then requires
exactly one clean reply for each of two succeeding requests. No shared
isolation code changes, output dropping or generic exception-to-result
conversion are involved. Separate callback compilation restores the actual
noexcept boundary: pop throws terminate before event member destruction;
nested termination stops outer cleanup. The portable typed Terminate path
preserves that measured order. Boundary-instrumentation unwind is still
labelled separately and does not qualify normal post-callee behavior.

Accepted KiAny callers rerun against this same binary: 817 cases, 804 compared,
13 deferred; vector: 12,230 cases, 11,799 compared, 431 deferred. Both have zero
failures. KiAny's 108 controls pass on both programs; vector's 30 UB controls,
30 following successes and 12 malformed-input controls pass on both. Final
accepted-caller searches still find no implemented caller of this unit.

Windows scoped fmt/clippy-Dwarnings, seven tests, MSRV 1.85 core+shim check,
locked metadata and generator pass. Accepted shared planner/native-member
tests (12), transport tests (14), trigger tests (16), all 47 derived workflow
filters, actionlint, unit accounting and golden policy pass. Evidence and
full compile diagnostics are in `validation/2026-12-05-native-9528632a/`;
binaries, full provenance, raw manifest, native replies and failed stream are
retained in the dedicated Linux root named there. Subsequent evidence/docs
and derived-trigger changes do not modify compiled C++ or Rust bodies.

Actual native tools are GCC 15.2 / glibc 2.43 / wxWidgets 3.2.9, Rust 1.99.1;
these are **local diagnostic results**, not the GCC 13.3 / glibc 2.39 /
wxWidgets 3.2.4 target qualification. Hosted final-tree qualification and
independent review remain pending. Native constructors and source methods
remain unavailable. Unit status stays partial, without a golden.
