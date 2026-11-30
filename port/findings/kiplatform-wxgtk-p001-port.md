# libs.kiplatform.port.wxgtk.application.pure.p001: the Wayland pointer-constraints protocol code

## Scope

`libs/kiplatform/port/wxgtk/wayland-pointer-constraints-unstable-v1.c` (wayland-scanner 1.21.0)
and `.h` (wayland-scanner 1.20.0) at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in
`rust/kicad-kiplatform-wxgtk` (`kicad_kiplatform_wxgtk::pointer_constraints`), with the JSONL
adapter `rust/kicad-kiplatform-wxgtk-shim` and the oracle adapter
`port/oracle/shims/kiplatform_wxgtk_p001.cpp`.

The files are generated protocol glue. What they define is observable directly: the interface
tables, the enums and macros, and the libwayland-client calls each inline wrapper makes. What
those calls then do is libwayland-client's behaviour (an external system library no unit ports),
so it is a typed host boundary, not a re-implementation.

## Evidence

| Upstream | Ported | Checked successful result | Gap |
| --- | --- | --- | --- |
| `pointer_constraints_unstable_v1_types` (14 entries) | `POINTER_CONSTRAINTS_UNSTABLE_V1_TYPES` | `tables`: every message's window of the array, by interface identity (the libwayland ones compared with the linked `wl_*_interface`); the windows cover all 14 entries | none |
| five `wl_message` arrays | `ZWP_*_REQUESTS`, `ZWP_*_EVENTS` | `tables`: name, signature, `types` offset of every message | none |
| three `wl_interface` tables | `ZWP_*_INTERFACE` | `tables`: name, version, counts, `NULL` events of `zwp_pointer_constraints_v1` | none |
| enums `error`, `lifetime`; 20 opcode and since-version macros | enums with `value()`, `u32` constants | `constants`: every value | none |
| 19 inline wrappers | functions of the same names over `WaylandClient` | 727 wrapper cases (every one of the 19): every call, its order and every argument, and the return value | none |
| `wl_proxy_set_user_data`, `wl_proxy_get_user_data`, `wl_proxy_get_version`, `wl_proxy_marshal_flags`, `wl_proxy_add_listener` | `WaylandClient` trait; `NoLibwayland` defers with `Unported{<symbol>, this unit}` | recorded through both adapters' scripted host; deferral covered by a unit test | libwayland-client's own behaviour (marshalling, proxy lifetime, dispatch) is not ported, by design |

Wrapper details compared: `get_version` is read before marshalling and passed as the version;
destroy passes opcode 0, a null interface and `WL_MARSHAL_FLAG_DESTROY` (1) and ignores the
returned proxy; `lock_pointer` and `confine_pointer` pass opcodes 1 and 2, the created interface,
flags 0 and `NULL, surface, pointer, region, lifetime`, and return the marshalled proxy;
`set_cursor_position_hint` passes two `wl_fixed_t`; the `set_region` opcodes are 2 (locked) and 1
(confined); `add_listener` passes the listener's slots in declaration order and the data and
returns the library's `int`. A null listener pointer is forwarded unread as a null
implementation (`Option<&Listener>` in the wrappers, `Option<&[Callback]>` in `WaylandClient`),
distinct from a listener whose two slots are null; 30 cases cover it for both wrappers, and the
recorders report it as `null` without reading a slot. Null handles everywhere, values a wrapper must ignore, `-0`, and the
`uint32_t`/`int32_t` bounds are in the corpus.

No input is refused for undefined behaviour: with the scripted host, every wrapper is defined for
every pointer and integer, a null listener pointer included. The 216 controls are malformed
requests only.

## Oracle and packages

The adapter includes the pinned header (as C++, the way `ui.cpp` uses it) with the five
`wl_proxy_*` declarations renamed to recording functions, so the inline bodies are compiled
unchanged and libwayland-client is never called. The executable compiles the pinned `.c`
unchanged and links the system libwayland-client, whose `wl_pointer_interface`,
`wl_region_interface` and `wl_surface_interface` the type table points to. `pin.py` stages both
files; `audit.py` requires the adapter, the `.c` compilation and the libwayland-client link
together or none of them.

The headers, `wayland-client.pc` and the link library come from `libwayland-dev`. When this unit
was ported the locked reference environment (candidate-2) had only `libwayland-client0`, and the
shared apt list does not install the dev package (on the hosted runner it arrives only with
`libgtk-3-dev`). Adding it to the image lock is a shared policy change, so it was not done here.
candidate-3 then requested `libgtk-3-dev` for another unit, and its closure locks
`libwayland-dev` `1.22.0-2.1build1` (see `port/reference-env/README.md`). Instead:

- CMake builds this adapter only when pkg-config finds `wayland-client`; otherwise the oracle omits
  this unit and every other adapter and build is unchanged.
- `.github/workflows/rust-kiplatform-wxgtk-live.yml` installs `libwayland-dev` explicitly, records
  its version, and fails unless the adapter, the pinned tables and the libwayland-client link are
  present and no real `wl_proxy_*` function is referenced.
- `.github/workflows/rust-port.yml` installs `libwayland-dev` in its oracle step, because that
  gate compares every unit's corpus against one oracle.
- A reference-image difftest (`rust-port-reference-env` with `with_difftest`) of candidate-2
  built the oracle without this adapter, so its all-corpus goldens policy check failed on this
  unit (every request is an oracle error); it does not pass by leaving the unit out. The
  candidate-3 and candidate-4 images include `libwayland-dev`, and the candidate-3 oracle
  configured this adapter (wayland-client 1.22.0) in
  [run 46324151602](https://github.com/Embeint/embeint-kicad-eda/actions/runs/46324151602); that
  run stopped at the kinng header unit before reaching this one.

## Local results

Own WSL tree (`~/kicad-port-wxgtk-p001`), Ubuntu 26.04 with the extracted Ubuntu g++-13 13.3.0
and the hosted `GLIBC_TUNABLES`; local libwayland-client headers and library 1.24.0 and wx 3.2.9,
not the hosted 1.22.0 / wx 3.2.4 target. Oracle sha256
`bea4880ec8f34897b7ceb43e7609b37b4f60802e389f031c2e42838226a1724a`, exported from the committed
overlay `28762411aa908343b79380b3eb402e0176f05523` (the null-listener fix), clean at export. The
hosted run is the evidence that counts.

- `kicad-difftest compare --partial`: 731 cases, 731 compared exactly, 0 deferred, 0 failures.
- Reply streams byte-identical, sha256 `2d81afd4cbde93caa77937ef5c6aa9a86f7c4ddf07388e5e13bc43d354541775`.
  The first 701 replies (the cases before the null-listener fix) still hash to the earlier
  stream's `17fd4847a3b6d44902ae183a3dcc331de2d0be491fc7594e3950c6c7f618579a`; the 30 appended
  null-listener replies record `"implementation":null`.
- 216 controls refused identically by both programs, each followed by a successful
  `lock_pointer` (also run by the oracle's ctest).
- Import-free wasm32 equals the native C++ replies on every case.
- `check_goldens_policy.py --ci` with this oracle over all 48 live corpora: exit 0, this unit
  731 cases compared, 0 deferred (the trig units ran with the locked glibc 2.39 `fma`
  preload this glibc 2.43 host needs, as their own records describe).
- `nm`: the three zwp interface tables and the five recording functions are defined; no real
  `wl_proxy_*` function is referenced; the `wl_*_interface` entries bind to libwayland-client.

Earlier run (overlay `e73ccf2`, oracle `5bfdeb0e...1c90`, before the null-listener fix): 701
cases, 701 compared, 215 controls; historical.

## Callers

No accepted deferral names this unit (`git grep libs.kiplatform.port.wxgtk` finds only
`depends_on` entries), so there is nothing to rewire. The consumer is
`libs.kiplatform.port.wxgtk.application.ui.p001` (`ui.cpp`), which can call these wrappers with
its own `WaylandClient` host.

## Status

Partial: no deferred or failed case, but no golden is supplied, and green awaits the hosted live
run and independent review.
