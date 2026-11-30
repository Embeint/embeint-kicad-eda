<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# kicad-kiplatform-wxgtk-ui-shim

JSONL adapter for unit `libs.kiplatform.port.wxgtk.application.ui.p001`: the Linux/GTK bodies of
`libs/kiplatform/port/wxgtk/{ui,touchpad,webview}.cpp`, ported in `kicad-kiplatform-wxgtk`
(`ui`, `touchpad`, `webview`). It mirrors `port/oracle/shims/kiplatform_wxgtk_ui_p001.cpp` field
for field, including validation order and refusal messages.

## Request

```json
{"unit": "libs.kiplatform.port.wxgtk.application.ui.p001", "case": "<id>",
 "input": {"op": "run", "host": {"objects": {...}, "replies": {...}, "trace": false},
           "steps": [{"call": "<name>", "args": {...}}, ...]}}
```

A case runs its steps in order against one copy of `ui.cpp`'s file-static state
(`s_warped_from`, `s_wl_*`, `s_after_paint_handler_id`), which starts as the process does.

`host` scripts the toolkits:

| Key | Meaning |
| --- | --- |
| `objects` | the wx objects the case passes (`wxWindow`, `wxChoice`, `wxDialog`, `wxDataViewColumn`, `wxDataViewCtrl`, `wxWebView`): id (`"100000"` to `"199999"`) to `{widget, parent, children, top_level, im_context}`. `widget` is `m_widget` (what `GetHandle()`, `GetGtkHandle()` and `GtkGetTreeView()` return), `im_context` is `m_imContext`. |
| `replies` | per function, the queue of replies its calls consume in order (GTK/GDK/GLib/X11/libwayland-client/dlsym/WebKit functions by C name, wx members as `wxWindow::IsShown`, `wxSystemSettings::GetColour`, `wxColour::wxColour(GdkRGBA)`, ...) |
| `trace` | whether wxLog's trace level is enabled, so `wxLogTrace` evaluates its arguments and records them |

Handles (GTK/GDK/X11/Wayland objects) are integers 1 to 99999; `null` is a null pointer. A call
whose queue is empty refuses the request (`missing reply: <function>`); a reply left unused
refuses it too (`unused reply: <function>`).

Steps: every `KIPLATFORM::UI` and `KIPLATFORM::WEBVIEW` function of the three sources by its C++
name (`IsDarkTheme`, `GetInfoBarColours`, `WarpPointer`, `GetNativeWindowHandles`, ...), the
canvas overlay's `Raise` and `Show`, and the events the toolkit delivers: `emit` (call the
signal handler connected with that `handler_id`, as GTK does; `event` is the `GdkEvent` of an
`"event"` signal), `size_event` (the canvas's `wxEVT_SIZE`), `idle` (wx runs the `CallAfter`
queue) and `delete` (destroy a canvas overlay). `wl_display_roundtrip` replies carry the events
libwayland-client dispatches to the listeners KiCad registered.

## Reply

`{"steps": [{"calls": [...], "returned": ..., ...}], "state": {...}}`: per step every recorded
call in order, the return value and the outputs (the info bar colours, the native handles), and
the file-static state after the last step. Doubles are the 16 hex digits of their bits, byte
strings lower-case hex.

## Refusals

Malformed requests are `invalid_input` with the adapter's message. Inputs whose reference
evaluation is undefined are refused too, with `undefined: ...`: a null pointer the body
dereferences (`aControl` when a menu holds the grab, `aCanvas` on Wayland, the window arguments
read unconditionally), a signed overflow (`GetUnobscuredSize`, `GetRestorablePosition`, the
cursor position hint), the coordinates `gtk_widget_translate_coordinates` leaves indeterminate,
a null `GdkRGBA` the body reads, and a null proxy or `Display` a library dereferences. The
controls are in `port/oracle/fixtures/kiplatform-wxgtk-ui-p001-controls.jsonl`, replayed against
both programs by `port/oracle/test_kiplatform_wxgtk_ui_p001_inputs.py`.

## Files

- `generate_cases.py`: the fixed-seed corpus, the controls and `expected-replies.json`
  (`--check` verifies them; byte-identical on Windows and Linux).
- `tests/corpus.rs`: Rust-only counts, control refusals and a few decoded-value checks.
- `examples/corpus_parity.rs` and `wasm-test.mjs`: the corpus in import-free wasm32 against a
  run's native C++ replies.
