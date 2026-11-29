# kicad-kiplatform-wxgtk-shim

Native JSONL adapter for unit `libs.kiplatform.port.wxgtk.application.pure.p001`: the
wayland-scanner output `libs/kiplatform/port/wxgtk/wayland-pointer-constraints-unstable-v1.c`
and `.h` at KiCad pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in
`rust/kicad-kiplatform-wxgtk` (`pointer_constraints`). The C++ side is
`port/oracle/shims/kiplatform_wxgtk_p001.cpp`, which compiles the pinned header and links the
pinned, unchanged `.c` against the system libwayland-client headers and library.

## The libwayland-client host

Every wrapper body is a call into libwayland-client. Both adapters replace those calls by a
scripted host that records each call and answers from the request's `host` object; neither
calls or models libwayland-client. On the C++ side the five declarations
(`wl_proxy_set_user_data`, `wl_proxy_get_user_data`, `wl_proxy_get_version`,
`wl_proxy_marshal_flags`, `wl_proxy_add_listener`) are renamed in the adapter's translation
unit, so the pinned inline wrappers call recording functions; `wl_proxy_marshal_flags` reads
its variadic arguments by the signature of the request's message in the wrapper's own
interface table, as libwayland-client does from the proxy. The Rust shim implements
`pointer_constraints::WaylandClient` with the same records. Without a host the portable crate
defers every call (`NoLibwayland`, `Unported{wl_proxy_*, this unit}`); no case uses it.

## Operations

`{"op":"tables"}` replies `{"interfaces":[I, I, I]}` for `zwp_pointer_constraints_v1`,
`zwp_locked_pointer_v1` and `zwp_confined_pointer_v1`. `I` is `symbol`, `name`, `version`,
`method_count`, `methods`, `event_count`, `events`; a list is `null` for a `NULL` pointer and
otherwise each message's `name`, `signature`, `types_offset` (its `types` pointer minus the
start of `pointer_constraints_unstable_v1_types`) and `types`: the interface symbol (or
`null`) of each of the signature's arguments. Together the windows cover all 14 entries.

`{"op":"constants"}` replies `enums` (the three enumerators) and `macros` (every opcode and
since-version macro), by C name.

Every other operation is one wrapper, named after its C function, with the wrapper's
arguments and `host`:

| Fields | Operations |
| --- | --- |
| `proxy`, `user_data` | `*_set_user_data` |
| `proxy` | `*_get_user_data`, `*_get_version`, `*_destroy` |
| `proxy`, `surface`, `pointer`, `region`, `lifetime` (uint32) | `zwp_pointer_constraints_v1_lock_pointer`, `..._confine_pointer` |
| `proxy`, `surface_x`, `surface_y` (int32 `wl_fixed_t`) | `zwp_locked_pointer_v1_set_cursor_position_hint` |
| `proxy`, `region` | `zwp_locked_pointer_v1_set_region`, `zwp_confined_pointer_v1_set_region` |
| `proxy`, `listener` (`null`, `{locked, unlocked}` or `{confined, unconfined}`), `data` | `*_add_listener` |

Objects and user data are handles: `null` (the null pointer) or `0`..`7` (the addresses of
eight adapter objects). `listener: null` is the null listener pointer, which both wrappers
forward unread; it is distinct from a listener whose slots are null. A listener slot is `null` or
one of two distinct handlers, `"a"` and `"b"`. `host` is `version` (uint32, returned by `wl_proxy_get_version`), `user_data` (handle,
returned by `wl_proxy_get_user_data`), `returns` (handle, returned by `wl_proxy_marshal_flags`)
and `listener_result` (int32, returned by `wl_proxy_add_listener`).

The reply is `calls`, every libwayland-client call in order with its arguments
(`wl_proxy_marshal_flags`: `proxy`, `opcode`, `interface` symbol or `null`, `version`,
`flags` and `args` as `[kind, value]` pairs: `new_id`, `object`, `uint`, `fixed`;
`wl_proxy_add_listener`: `proxy`, `implementation` (`null` for a null listener pointer, else
its slots in event order) and `data`), and
`returned`, the wrapper's return value, absent for a `void` wrapper.

## Refusals

Validation order: `op` (`expected string: op`, `unknown operation`); exact keys
(`unexpected or missing field`); `proxy`; the operation's fields in the order above (handles
`expected handle: <field>`, integers `integer out of range: <field>`, a non-null listener's keys
`unexpected or missing field: listener` and slots `expected callback: listener.<slot>`); then
`host` (`unexpected or missing field: host`) and its fields in order (`host.<field>`). Every
JSON integer in range is accepted, `-0` included; non-integers are refused. The 216 controls in
`port/oracle/fixtures/kiplatform-wxgtk-p001-controls.jsonl` are replayed on both programs by
`port/oracle/test_kiplatform_wxgtk_p001_inputs.py`, each followed by a successful
`lock_pointer`.

## Corpus

`generate_cases.py` writes 731 fixed-seed public cases (`--check` verifies them): the tables and
constants, every wrapper over every handle (null included), host versions, results and listener
results at their bounds, `lifetime` and `wl_fixed_t` boundaries, every listener slot pair, script
values a wrapper must ignore, 240 splitmix64 requests over all 19 wrappers, and a null listener
pointer for both `add_listener` wrappers over every proxy/data handle and listener result. No case defers.
