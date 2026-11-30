# libs.kiplatform.port.wxgtk.application.ui.p001: the wxgtk ui, touchpad and webview bodies

## Scope

`libs/kiplatform/port/wxgtk/ui.cpp`, `touchpad.cpp` and `webview.cpp` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in `rust/kicad-kiplatform-wxgtk`
(`kicad_kiplatform_wxgtk::{ui, touchpad, webview, host}`), with the JSONL adapter
`rust/kicad-kiplatform-wxgtk-ui-shim` and the oracle adapter
`port/oracle/shims/kiplatform_wxgtk_ui_p001.cpp`.

The sources are thin layers over GTK, GDK, GLib, X11, libwayland-client, WebKitGTK and
wxWidgets. KiCad's logic (call order, arguments, branches, file-static state, the Wayland
lock/confine state machine, the canvas overlay class) is ported; every toolkit call is a method of
the typed host boundary `host::WxgtkHost`, whose replies the cases script. The toolkits' own
behaviour is not re-implemented.

Reference build configuration compiled in: GTK 3.24 (`GTK_CHECK_VERSION( 3, 24, 0 )`,
`( 3, 22, 0 )` and `( 3, 24, 22 )` hold), `GDK_WINDOWING_X11` and `GDK_WINDOWING_WAYLAND`,
`KICAD_WAYLAND` (ON for Unix in the root `CMakeLists.txt`), wx 3.2 (`!wxCHECK_VERSION( 3, 3, 3 )`).
The `#else` bodies of those conditions (the non-Wayland `GetMousePosition` and
`InfiniteDrag*Window`, the pre-3.24 info-bar colours) are not part of the reference build.

## How the oracle observes the genuine bodies

The adapter includes every header the three sources include, unchanged, then renames the names
their bodies use and includes the sources:

- C functions (`gtk_*`, `gdk_*`, `g_*`, `X*`, `wl_*`, `dlsym`) become recorders of the same
  signature. The five libwayland-client functions the pinned
  `wayland-pointer-constraints-unstable-v1.h` wrappers call are renamed before that header and
  libwayland's are included, so those genuine wrappers run.
- The wx classes the bodies use (`wxWindow`, `wxWindowGTK`, `wxChoice`, `wxDialog`,
  `wxNonOwnedWindow`, `wxTopLevelWindow`, `wxDataViewColumn`, `wxDataViewCtrl`, `wxWebView`,
  `wxPopupWindow`, `wxDisplay`, `wxSystemSettings`) become recorder classes with the members the
  bodies call. No wx window (which needs a display) is created, and `wxWebView` needs no webview
  library. `wxGetEnv`, `wxGetMousePosition` and `wxColour( const GdkRGBA& )` are recorders;
  `wxLogTrace` keeps its shape (the level test, then a call with the same argument list, so GCC
  evaluates the arguments as in KiCad) and records the raw arguments, so `%p` never formats an
  address. `wxColour`, `wxPoint`, `wxSize`, `wxRect`, `wxString`, `wxKeyEvent` and `wxSizeEvent`
  stay genuine.
- `G_TYPE_CHECK_INSTANCE_TYPE` keeps its null test and records `g_type_check_instance_is_a`; the
  class-pointer fast path, which gives the same answer, folds into that call. The cast check,
  which returns its argument, is the identity. Each `*_get_type()` is a fixed GType.

`nm` of the adapter object shows no GTK, GDK, X11, libwayland-client or `dlsym` reference; the live
workflow checks this. The adapter follows every accepted adapter in both executables and is built
exactly when the wxgtk Wayland adapter is (both need the wayland-client headers). No library
header the sources need is missing on the hosted runner: WebKitGTK is reached only through
`dlsym`, as KiCad does. The reference-environment lock needs no change (libwayland-dev is locked
since candidate-3 as a GTK 3 dependency).

A case is a host script and a sequence of steps against one copy of the file-static state (reset
per case): KIPLATFORM calls, emissions of the signal handlers KiCad connected (as GTK delivers
them), the canvas's `wxEVT_SIZE`, the idle queue (`CallAfter`) and the overlay's deletion.
`wl_display_roundtrip` replies carry the events libwayland-client dispatches to the registered
listeners. The scripted host models only what the toolkits would hand back: wx's `Unbind`
removes the binding it finds and reports it, a deleted handler's queued `CallAfter` is dropped,
and the last listener added to a proxy receives its events.

## Evidence

| Upstream | Ported | Checked successful result | Gap |
| --- | --- | --- | --- |
| `IsDarkTheme`, `GetDialogBGColour` | `ui::is_dark_theme`, `get_dialog_bg_colour` | brightness boundary (127 and 128 grey) and random colours | none |
| `GetInfoBarColours` (GTK 3.24 path) | `ui::get_info_bar_colours` | both paths (opaque, and the transparent revealer/box retry): the widget path, style context, colours and frees, with special doubles | none |
| `CreateCanvasOverlay`, `CANVAS_OVERLAY` (ctor, dtor, `Raise`, `Show`, `onCanvasMap`, `onCanvasSize`, `follow`, `remap`) | `ui::create_canvas_overlay`, `ui::canvas_overlay` | no display, X11, Wayland; overlay creation, raise and idle remap (shown or not, mapped or not), size event (`Skip`), the canvas map signal, `Show`/`Hide`, deletion and the dropped queued remap | none |
| `ForceFocus`, `IsWindowActive`, `StabilizeWindowPosition`, `GetRestorablePosition` | `ui::force_focus`, ... | parent chains of 1 to 4 windows, every early return, the healing arithmetic with every display index (including negative ones cast to unsigned) | none |
| `SetWMClass`, `setWindowClassHint` | `ui::set_wm_class`, `set_window_class_hint` | every early return; UTF-8 of ASCII, embedded NUL, non-BMP and surrogate units; the wx strict-conversion assertion; X11 hint with and without `XAllocClassHint`, the Wayland application id with old and new GTK; the realize and map handlers emitted later | none |
| `IsStockCursorOk`, the empty bodies | `ui::is_stock_cursor_ok`, ... | every `wxStockCursor` | none |
| `LargeChoiceBoxHack`, `disable_area_apply_attributes_cb`, `EllipsizeChoiceBox` | `ui::...` | every early return; 0, 1 and 3 menu items through `gtk_container_foreach`; the cell list with and without a renderer | none |
| `GetPixelScaleFactor`, `GetContentScaleFactor`, `GetDisplayRefreshRate`, `GetUnobscuredSize`, `SetOverlayScrolling`, `AllowIconsInMenus`, `SupportsKeyState` | `ui::...` | int limits, the millihertz division as bits, unset and set `gtk-menu-images` | none |
| `PrepareChoicePopup`, `onChoicePopupEvent`, `onChoicePopupHidden`, `GetNativePopupDismissalEvent` | `ui::...` | every early return, the connected handlers emitted with key events of every relevant type, key and modifier state | none |
| `GetMousePosition`, `WarpPointer`, `wayland_warp_pointer`, `initialize_wayland`, `handle_global`, `handle_global_remove`, the listener slots, `on_frame_clock_after_paint`, `InfiniteDragPrepareWindow`, `InfiniteDragReleaseWindow` | `ui::...` | warps that lock or not, a pending after-paint, a handler id of 0 mod 2^32 leaving the lock to the next warp, confinement suspended and restored, the deferred confinement, the release, the X11 warp with and without cursors, the faked mouse position, the hint at the edges of `wl_fixed_t`, trace on and off | none |
| `ImeNotifyCancelComposition`, `AllowNetworkFileSystems`, `GetColumnWidth`, `CancelPendingScroll` | `ui::...` | every branch | none |
| `GetNativeWindowHandles`, `PrepareForExternalRendering`, `KeepAboveExternalRendering`, `RebindOnRealize`, `rebindRealizedWindow` | `ui::...` | every branch, the trace arguments' calls when tracing, X11 XID 0 and non-zero, Wayland, children of an external window, the realize handler | none |
| `IsNativeTouchpadGestureAvailable`, `CreateTouchpadGestureHandler` | `touchpad::...`, `WxgtkTouchpad` (`TouchpadPlatform`) | both, with and without a window and callback | none |
| `SaveCookies`, `LoadCookies`, `DeleteCookies` | `webview::...` | the not-implemented bodies; every `dlsym` failure (with the trace), no context, no manager, the clear | none |

Counts (local, see the unit record for the hashes): 463 public cases compared exactly, 0
deferred, 0 failures, byte-identical reply streams, blessed as the first golden; 53 controls
refused identically by both programs; the corpus agrees in import-free wasm32.

Refused inputs (controls, never corpus): a null pointer the body dereferences (`aControl` when a
menu holds the grab, `aCanvas` on Wayland, the window arguments read unconditionally), signed
overflow in `GetUnobscuredSize`, `GetRestorablePosition` and the cursor position hint (`aX + wx`
and `wl_fixed_from_int`'s `i * 256`), the coordinates `gtk_widget_translate_coordinates` leaves
indeterminate when it returns FALSE, a null `GdkRGBA` the body reads, and a null proxy or
`Display` libwayland-client or Xlib would dereference (the scripted host's refusal: the registry
announcing no compositor or no pointer constraints).

## Follow-ups

- `kicad_kiplatform::ui::UiPlatform` and `webview::WebviewPlatform` (unit
  `libs.kiplatform.include.kiplatform.application.pure.p001`) have no `Error` type, unlike
  `AppPlatform`, so the fallible bodies here are free functions over `WxgtkHost` and cannot be
  bound to those traits. Adding `type Error` to them (a change to that unit's interface) would
  let a `WxgtkPlatform<H>` implement them. `TouchpadPlatform` is infallible and is implemented.
- The evidence is local (wx 3.2.9 and GTK 3.24.52 headers); the hosted live workflow
  (`rust-kiplatform-wxgtk-ui-live.yml`, wx 3.2.4, GTK 3.24.41) checks the golden.
