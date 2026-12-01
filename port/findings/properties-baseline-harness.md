# Property registry baseline in the shared oracle

Units: `include.properties.application.ui.p002` (registry contract change) and
`include.properties.application.ui.p001` (checked, unchanged). Harness: `port/oracle`.
Pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Design: option (c) of the #147 review
(`rust/validation/2026-12-01-preview147-review/review-912d.md`, "Oracle design
recommendation"), approved by the user.

## Problem

Pinned `common/eda_item.cpp` (line 581, `_EDA_ITEM_DESC`) registers `EDA_ITEM`, its `Type`
property and `ENUM_MAP<KICAD_T>` with `PROPERTY_MANAGER::Instance()` during static
initialisation, and every EDA_ITEM-derived source does the same for its class. The p002
adapter's `instance` request reported the singleton's absolute contents (class, class-name and
listener counts, dirty flag, managed commit, next listener handle) and assumed nothing was
registered; the Rust shim constructs an empty host-owned `PropertyManagerSlot`. So the shared
oracle could not link `eda_item.cpp` or any EDA_ITEM-derived source without changing p002's
replies, which blocked comparing every EDA_ITEM-based unit (#147's preview items were
Rust-unit-tested only).

## Contract (option c)

One shared oracle keeps KiCad's genuine static initialisers. A request that reaches the
property registry observes request-local effects relative to the post-static-initialisation
baseline: singleton identity, the deltas it causes, and the classes it names.

- **Baseline.** `RegisterPropertiesP002` calls `PROPERTY_MANAGER::Instance()` after static
  initialisation, so the manager exists with whatever the linked initialisers registered.
- **Isolation.** `instance`, `subscription` and `type_cast` (every p002 request that reaches the
  manager) run through `oracle::RunIsolated` (`port/oracle/isolation.h`): a forked child of the
  initialised oracle writes one outcome object over a pipe and leaves with `_exit`. The parent
  rethrows it exactly (result, `UNPORTED`, `invalid_input`, `execution_error`); a child killed by
  a signal, exiting nonzero or writing anything malformed is an `execution_error`, which the
  difftest treats as a failure, never a pass or deferral. Fork is sufficient because the
  registry is ordinary process memory (no files, sockets or threads); a scoped teardown would
  need the private destructor or to clear the live registry, which is ruled out.
- **Bootstrap.** The absolute constructor state moves to `oracle-properties-bootstrap`
  (`port/oracle/properties_baseline/properties_p002_bootstrap.cpp`), compiled from the driver,
  `registry.cpp` with `ORACLE_SUBSET_REGISTRY` and that adapter only, linked only to the
  properties foundation (`properties-reference` and what it needs). `PROPERTY_MANAGER`'s
  constructor and destructor are private (`include/properties/property_mgr.h:298`), so a fresh
  manager per request comes from process isolation, not the class: each request runs in a fork
  of a parent that never called `Instance()`. That is checked, not assumed: the Itanium guard of
  `Instance()`'s function-local static (`_ZGVZN16PROPERTY_MANAGER8InstanceEvE2pm`, read in
  `instance_guard.cpp`, a TU that never calls `Instance()`) must be clear before the request and
  set after its first call, and clear when the registry is built. Nothing fakes the constructor,
  patches the pinned class or clears the registry.
- **Rust.** Each request owns a `PropertyManagerSlot`; its first `Instance()` call constructs the
  request's baseline (no class registers at static initialisation in the port yet), and the shim
  reports the same deltas and named lookups (`PropertyManager::has_class`, a new observation
  accessor for `m_classes.count`). `bootstrap_instance` reports the absolute constructed state.

## Before and after, every changed case

Every request is unchanged (the corpus `port/cases/include.properties.application.ui.p002.jsonl`
is byte-identical; `generate_cases.py --check` passes). Replaying all 74 unit corpora and both
properties control sets through the base oracle (`origin/rust` 62f2992b53) and the new one
changed exactly 38 replies, all in p002; every other reply of every unit is byte-identical.

| Case ids | Before (absolute) | After (relative) | What the case tests, kept |
| --- | --- | --- | --- |
| `instance-00000` .. `instance-00007` (`calls` 1..8) | `{"same":true,"dirty":false,"managed_commit_null":true,"next_listener_handle":"0000000000000000","class_names":0,"classes":0,"listeners":0}` | `{"same":true,"delta":{"class_names":0,"classes":0,"listeners":0,"next_listener_handle":"0000000000000000","dirty_changed":false,"managed_commit_changed":false}}` | Identity across calls (`same`), and now explicitly that `Instance()` changes nothing. The constructor's absolute state is compared by `bootstrap-instance-00000` .. `00007` against the bootstrap executable, whose replies are the old replies byte for byte. |
| `type-cast-00000` .. `type-cast-00029` | `{"result":R}` | `{"base_registered":false,"result":R}` | The returned pointer `R` is unchanged in all 30 (6 each of null, 0, 1, 2, 3). `base_registered` states the named lookup the result depends on (`TypeCast` returns its source for an unregistered base), so a baseline that registered a case's base would change the reply visibly instead of silently. All 30 remain Rust-deferred at the const `TypeCast` (`common.properties.application.ui.p002`). |

No registration behaviour a case was meant to test is concealed: no reply is computed by
subtracting a baseline total from an absolute one, no case was dropped or renamed, and the only
removed fields (`dirty`, `managed_commit_null`, `next_listener_handle` and the three counts of
`instance`) are compared absolutely in the bootstrap executable. `subscription` replies report
only the subscriptions' own members, which no registry state influences; they are isolated
because their destructors reach `UnregisterListener`. p001 has no request that reaches
`PROPERTY_MANAGER` (its `ENUM_MAP` programs already restore the three harness maps per request),
so its contract and replies are unchanged.

## Evidence

- `oracle-properties-bootstrap` + `test_properties_bootstrap.py` (ctest): only p002 registered;
  the 8 bootstrap requests forward, reversed and repeated all observe the constructed state; the
  8 bootstrap controls and other operations are refused exactly.
- `compare_bootstrap.py` (p002 live job): the bootstrap requests compare exactly between the
  bootstrap executable and the Rust shim; the controls are refused identically.
- `oracle-properties-probe` + `test_properties_baseline.py` (ctest on the overlay fixtures and
  registry requests; the p002 job on both full corpora and control sets, the p001 job on its
  own): the probe links the same adapter files with a class registered at static
  initialisation (two types, a property, an inheritance edge and a listener, so the baseline is
  dirty, has classes and an advanced listener handle). Results: identical replies from
  `kicad-oracle` and the probe; identical again with an isolated registering request before
  every request; the probe's lookups find its classes; and the leak control (the same
  registration made in the oracle process) flips `base_registered` of the base-0x5 `type_cast`
  requests, so the replay detects a registration leaked into the next request. Local run on
  both full corpora and control sets: 5758 requests identical, 20 leak-control requests
  detected the leak.
- Local runs of the rest of the p002 job: `kicad-difftest compare --partial` 3021 cases, 2140
  compared exactly, 881 deferred, 0 failures (the counts before the change); 388 controls and
  the 8 bootstrap controls refused identically by both programs; the import-free wasm replay
  of every case and control, bootstrap requests included, agrees with the native shim. p001:
  2136 cases, 1884 compared, 252 deferred, 0 failures.
- Audit (`check_properties_baseline`): both executables compile exactly their sources with the
  subset registry; the bootstrap links `properties-reference` and no whole archive.

## eda_item.cpp outcome

The link closure is small, so the pinned `common/eda_item.cpp` is now linked, unchanged, into
`kicad-oracle`, `oracle-dispatch-test` and the probe as a reference dependency (no unit ports it):

- Source closure: two exported files, `common/eda_item.cpp` and `common/eda_group.h` (included
  as `<eda_group.h>`, so the new `eda-item-reference` archive adds `common/` to its private
  include path). Every other header it includes was already in the exported `include/` tree.
- Link: nothing references the object, so a normal archive link would drop it with its
  initialiser; the executables link it whole (CMake `WHOLE_ARCHIVE`:
  `-Wl,--push-state,--whole-archive libeda-item-reference.a -Wl,--pop-state`) after every other
  archive, so none of its weak copies is selected ahead of an earlier object's. With
  `-ffunction-sections -fdata-sections` and `--gc-sections` the kept code is the initialiser and
  what it reaches (`EDA_ITEM_DESC`, `PROPERTY_ENUM<EDA_ITEM, KICAD_T>`, its getter and the
  `EDA_ITEM` type-info name); no fail-closed stub or new system library was needed. The
  bootstrap executable does not link it, and the audit enforces both
  (`check_eda_item_reference`, `check_properties_baseline`).
- Effect, checked at run time: the probe (which links it too) finds class `8EDA_ITEM`
  registered under its `TYPE_HASH` with the property `Type` (`test_properties_baseline.py
  --expect-eda-item`, ctest).
- Replies: all 74 unit corpora and both properties control sets through the oracle with
  `eda_item.cpp` linked equal the oracle without it byte for byte, so the 38 changes listed
  above are the only differences from `origin/rust`. The per-unit live difftest of all 74 units
  (each corpus through its Rust shim) passes, apart from the 12 `#0x` `common.gal` colour cases
  that fail only under the local WSL glibc 2.43 (their oracle replies are byte-identical to the
  base oracle's).

What the first EDA_ITEM-based unit still adds: its own adapter and cases (observing named
registrations and request-local effects, isolated where they register), and, where it calls
out-of-line `EDA_ITEM` members, whatever those members reach (the current link keeps only the
static initialiser's closure; a body such as `EDA_ITEM::Matches` reaches `EDA_PATTERN_MATCH`,
`wxRegEx` and the find-replace data, which then need their sources exported or a reviewed
fail-closed boundary).

## Remaining work for EDA_ITEM-based units

- A unit that observes a registered class compares the named class, its properties and the
  request's effects, never registry totals, and runs registering requests isolated.
- The Rust shim must seed its request-owned registry with the classes the oracle's baseline
  holds for the lookups a case names (EDA_ITEM's `Type` property once property_mgr.cpp and
  eda_item.cpp are ported); until then such a lookup defers.
- `TYPE_ID` order of `m_classes`/`m_classNames` (libstdc++ buckets) and the address order of
  `m_allProperties` stay open, as recorded in `properties-p002-port.md`.

Confirmation state: implemented and verified locally (WSL, extracted Ubuntu g++-13 13.3.0,
hosted `GLIBC_TUNABLES`, libm 2.39 preload, wx 3.2.9); hosted CI pending on the PR.
