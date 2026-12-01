# include.api.application.pure.p001: the include/api headers

Unit `include.api.application.pure.p001` owns seven headers of KiCad's IPC API layer:
`api_enums.h`, `api_operation_log.h`, `api_task_scheduler.h`, `api_utils.h`,
`cross_probe_client.h`, `plugin_action_scope.h` and `serializable.h`. The Rust port is the
portable crate `rust/kicad-api` (`kicad_api::include_api`); the shim is `rust/kicad-api-shim`
and the oracle adapter `port/oracle/shims/include_api_p001.cpp`.

## Two source revisions

The extractor read fork source `3cd2c9afc6d2749b7d3a79fd1deaa86ac51cb3a7`; the own-library
oracle builds the upstream pin `4cf939778df04d2b747bb2c4714fc5014a7565c7` (`port/oracle/pin.py`).
For this unit the two differ:

- `include/api/api_operation_log.h` (77 lines) exists only in the fork (Embeint commit
  50e36b4a77, "add document revisions, operation ids and commit leases"). Two of the unit's four
  owned USRs are in it: `API_OPERATION_LOG::API_OPERATION_LOG()` (private, `= default`) and the
  inline `Contains`.
- `include/api/api_task_scheduler.h` gains `TaskActivity()` (out-of-line, owned by
  `common.api.application.ui.p004`) and the member `uint64_t m_taskActivity = 0` in the fork.
- The other five headers are byte-identical at both revisions.

The pinned oracle therefore cannot compile `API_OPERATION_LOG` at all, and the fork header also
includes the generated `api/common/commands/editor_commands.pb.h` (protobuf), which the oracle
does not build. The constructor and `Contains` are ported faithfully to the fork source and
checked by Rust unit tests only; they are **not** compared with a C++ oracle. The same holds for
the fork-only scheduler member. This is why the unit is `partial`, not a deferral: no owned body
calls another unit.

Next step to close it: an oracle stage for fork-only sources (a second, recorded source
revision in `prepare.py`/`pin.py` with its own manifest and audit), plus the generated
`editor_commands.pb.h` and a protobuf runtime in the reference environment, or a decision that
fork-only headers are verified by their Rust tests and the native MCP parity harness instead.
Either is a plan decision outside this unit.

## What is compared with the pinned oracle

- `PLUGIN_ACTION_SCOPE`: the seven enumerators' underlying values in declaration order, and
  for 96 `int` values (all enumerators, neighbours, `INT_MIN`/`INT_MAX`, powers of two and 24
  fixed-seed values) the value cast through the enumeration and back plus its equality with
  every enumerator. The enumeration has the implicit `int` underlying type, so every `int` is a
  value; Rust models non-enumerators as `PluginActionScope::Other`.
- `PLUGIN_ACTION_SCOPE` ordering: the built-in `<`, `<=`, `>`, `>=`, `==`, `!=` and `<=>` of a
  scoped enumeration compare the underlying `int`s, so `static_cast<PLUGIN_ACTION_SCOPE>(-1) <
  PLUGIN_ACTION_SCOPE::INVALID`. `PluginActionScope` implements `PartialOrd` and `Ord` through
  `to_int()` (a derived ordering would compare variant positions first and put every negative
  non-enumerator after `FOOTPRINT_WIZARD`). `from_int` is the only constructor of `Other` and
  never wraps 0 to 6, so each `int` has one representation and the derived `Eq` and `Hash` agree.
  257 cases compare pairs: every ordered pair of `INT_MIN`, `INT_MIN + 1`, -2 to 8 (each
  enumerator and its neighbours), `INT_MAX - 1` and `INT_MAX` (225), 16 random full-range pairs
  and 16 random pairs in -8 to 8. 14 more give a list (empty to 64 values, with duplicates) in
  `std::sort` order and in `std::set` iteration order. They come from their own seed, so the
  earlier cases are unchanged. The crate's other enum-like types (`ApiUtilsDeclaration`, which
  names header declarations and models no C++ value, and `ApiError`) do not model a C++
  enumeration's ordering.
- `API_TASK_SCHEDULER::MAX_FINISHED_TASKS` (32).
- `virtual ~API_TASK() = default` and `virtual ~SERIALIZABLE() = default`: fixture subclasses
  with one recording member, owned by `std::shared_ptr<BASE>` (Rust `Rc`) or a raw `BASE*`
  deleted through the base (Rust `Box<dyn Trait>`), with `API_TASK::Run` dispatched through the
  base. The event logs show the derived destructor body, then its member, at the point the last
  owner goes away. The fixture class and its member order are the adapter's, not the header's:
  what these cases check is that destruction through the base reaches the derived destructor
  exactly once, at the right step.

`SERIALIZABLE`'s key function is `Serialize`, in `common/api/serializable.cpp`; that unchanged
pinned file is the new audited `serializable-reference` archive, which supplies the vtable and
typeinfo the inline constructor installs. The fixture overrides `Serialize` and `Deserialize`,
so neither out-of-line body (owned by `common.api.application.ui.p005`) runs. `FillStatus`,
`Serialize` and `Deserialize` take incomplete protobuf types and are never called.

## Not compared (and why)

- `TASK_ENTRY`'s implicit default constructor (`finished = false`, `failed = false`, empty
  strings, null task) is private; it is ported as `TaskEntry::new` and unit-tested only.
- `api_enums.h` declares the `FromProtoEnum` / `ToProtoEnum` primary templates without a
  definition; they become the traits `FromProtoEnum<P>` / `ToProtoEnum<P>`, implemented by the
  specialisation owners. There is nothing to execute.
- `api_utils.h` and `cross_probe_client.h` declare only out-of-line functions and variables.
  Their parameter types (generated messages, `LIB_ID`, `SHAPE_POLY_SET`, `STROKE_PARAMS`,
  `FRAME_T`...) are not ported, so `api_utils::ApiUtilsDeclaration` records each declaration's
  C++ name and header default arguments (`aScale = pcbIUScale` on 16 functions,
  `aMessage = ""` on `MakeResponseStatus`) and returns its deferral; `CrossProbeClient<F>` holds
  the static peer map as host-owned state.
- `API_TASK_SCHEDULER`'s mutex and `wxEvtHandler` pump are host execution; the portable crate
  models no thread or event timing and claims no parity for it.

## Deferrals

| Owner | Symbols |
| --- | --- |
| `common.api.application.pure.p001` | `API_OPERATION_LOG::Instance`, `CheckId`, `Record`, `Resolve`, `Find`, `Clear` |
| `common.api.application.ui.p004` | every `API_TASK_SCHEDULER` member: `Instance`, the constructor and destructor, `StartTask`, `GetStatus`, `GetFinishedTask`, `AnyTaskRunning`, `TaskActivity`, `Pump`, `onTaskRunEvent`, `runTask` |
| `common.api.application.ui.p005` | `SERIALIZABLE::Serialize`, `SERIALIZABLE::Deserialize`, every `api_utils.h` declaration (31 functions, `traceApi`, `KiwayClientName`, `StandaloneCrossProbeClientName`), every `CROSS_PROBE_CLIENT` member and the `s_peers`/`s_mutex` definitions |
| specialisation units (`common.api.application.ui.p001`, `eeschema.api.application.ui.p004`, `pcbnew.api.application.ui.p006`, `pcbnew.api.application.ui.p007`) | the `FromProtoEnum` / `ToProtoEnum` specialisations, as trait implementations |

No owned body reaches a deferral, so no case is deferred. No accepted unit had deferred to
this unit or co-ported its types (`git grep include.api.application.pure.p001 -- rust port/units`
finds only dependency lists of `todo` units), so no caller was rewired.
