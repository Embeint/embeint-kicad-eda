<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# kicad-kiplatform-common-shim

JSONL adapter for unit `libs.kiplatform.os.common.application.ui.p001`: the Linux (`!_WIN32`)
configuration of `libs/kiplatform/os/common/io.cpp`, ported in
`kicad_kiplatform_unix::common_io` and reached through `UnixPlatform`'s `IoPlatform` members.
It mirrors `port/oracle/shims/kiplatform_os_common_ui_p001.cpp` field for field, including
validation order and refusal messages.

The pinned `os/common/io.cpp` is compiled into the oracle's `kiplatform-unix-ui-reference`
archive with the `os/unix` bodies it calls, and its C library and wx file calls reach the
`--wrap` fakes of `libs.kiplatform.os.unix.application.ui.p001`. This shim therefore uses that
unit's scripted host (`kicad_kiplatform_unix_shim::host::ScriptedHost`) and request decoding;
its host script keys are described in `rust/kicad-kiplatform-unix-shim/README.md`.

## Request

```json
{"unit": "libs.kiplatform.os.common.application.ui.p001", "case": "<id>",
 "input": {"op": "<operation>", "args": {...}, "host": {...}}}
```

The arguments are decoded before the host script. `wxString`s are arrays of signed 32-bit
`wchar_t` units, bytes lower-case hex; a `wxString*` out-parameter is `null` (a null pointer)
or the units it holds before the call.

| Operation | Arguments | Reply besides `calls` |
| --- | --- | --- |
| `make_sibling_temp_path` | `targets` (1 to 8, one process) | `returned`: the paths |
| `open_unique_sibling_temp_file` | `target`, `mode`, `temp_out`, `error` | `returned` (`FILE#n` or null), `temp_out`, `error` |
| `resolve_symlink_target` | `path` | `returned` |
| `flush_directory` | `dir` | `returned` |
| `atomic_rename` | `src`, `dst`, `error` | `returned`, `error` |
| `commit_temp_file` | `temp`, `target`, `error` | `returned`, `error` |
| `atomic_write_file` | `target`, `data`, `error` | `returned`, `error` |
| `mapped_file` | `name` | the `MAPPED_FILE` members, or `exception` |
| `file_lock` | `steps` (1 to 32) | `steps`: each step's reply and the three slots' `m_fd`, `m_state` |

`file_lock` steps act on three `FILE_LOCK` slots: `new`, `move_new` (`from`), `acquire` and
`inspect` (`path`), `is_open`, `read_all` (`contents`, the string before the call),
`rewrite` (`data`), `release`, `move_assign` (`from`, another slot), `move_assign_self` (the
`this == &aOther` branch) and `destroy`. Slot use is checked before any step runs; the slots
still alive are destroyed at the end in reverse order.

Each case runs from the process state the reference starts with: `MakeSiblingTempPath`'s
`s_counter` is zero (the oracle runs every case in a forked child) and `errno` is zero.

## Refusals

Malformed requests and host replies no real call can give are `invalid_input` with the
adapter's message. The controls are in
`port/oracle/fixtures/kiplatform-os-common-ui-p001-controls.jsonl`, replayed against both
programs by `port/oracle/test_kiplatform_os_common_ui_p001_inputs.py`. No input of this unit
has an undefined reference evaluation within the request bounds.

## Files

- `generate_cases.py`: the fixed corpus, the controls and `expected-replies.json` (`--check`
  verifies them; byte-identical on Windows and Linux).
- `tests/corpus.rs`: Rust-only counts, control refusals and decoded-value checks.
- `examples/corpus_parity.rs` and `wasm-test.mjs`: the corpus in import-free wasm32 against a
  run's native C++ replies.
