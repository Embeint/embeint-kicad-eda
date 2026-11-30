// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/kiplatform/port/wxgtk/ui.cpp`: the Linux/GTK bodies of `KIPLATFORM::UI`, the file's
//! static functions and state, and the Wayland canvas overlay class `CANVAS_OVERLAY`.
//!
//! The reference build's configuration is compiled in: GTK 3.24 (so `GTK_CHECK_VERSION( 3, 24,
//! 0 )`, `( 3, 22, 0 )` and `( 3, 24, 22 )` hold), both `GDK_WINDOWING_X11` and
//! `GDK_WINDOWING_WAYLAND`, `KICAD_WAYLAND` (ON for Unix in the root `CMakeLists.txt`) and
//! wxWidgets 3.2 (`!wxCHECK_VERSION( 3, 3, 3 )`). The `#else` bodies of those conditions are not
//! part of the reference build and are not ported.
//!
//! Every GTK/GDK/GLib/X11/Wayland/wx call is a [`WxgtkHost`] method; the header macros the bodies
//! expand are ported as their expansion: `G_TYPE_CHECK_INSTANCE_TYPE` ([`is_a`]: `FALSE` for a
//! null instance, otherwise `g_type_check_instance_is_a`, into which GLib's class-pointer fast
//! path folds), the cast macros (the identity: GLib's cast check returns its argument),
//! `g_signal_connect`/`g_signal_connect_after`, `g_signal_handlers_disconnect_by_func`/`_by_data`
//! and `GDK_WINDOW_XID`/`GDK_WINDOW_XDISPLAY`/`GDK_DISPLAY_XDISPLAY`. The pointer-constraints
//! wrappers are the accepted port in [`crate::pointer_constraints`].
//!
//! Where C++ leaves the order of two calls unspecified (operands of one operator, arguments of one
//! call), the order is the one GCC 13 compiles, as the oracle records it.

use alloc::vec::Vec;

use kicad_kiplatform::ui::{NativeDisplayType, WxPoint, WxSize};
use kicad_map_helpers::WxString;

use crate::host::{
    BindInterface, Colour, GType, GdkEventKey, GdkRgba, Handle, Handler, Method, Ptr,
    RegistryListener, Result, SignalMatch, TraceArg, UiError, WlEvent, WxgtkHost,
};
use crate::pointer_constraints::{
    self as pc, Argument, InterfaceSymbol, WaylandClient, WaylandError, WaylandResult, WlPointer,
    WlRegion, WlSurface, ZwpConfinedPointerV1, ZwpConfinedPointerV1Listener, ZwpLockedPointerV1,
    ZwpLockedPointerV1Listener, ZwpPointerConstraintsV1, ZWP_POINTER_CONSTRAINTS_V1_INTERFACE,
};

/// `traceWayland`: `wxS( "KICAD_WAYLAND" )`.
pub const TRACE_WAYLAND: &str = "KICAD_WAYLAND";
/// `traceRhi`: `wxT( "KICAD_RHI" )`.
pub const TRACE_RHI: &str = "KICAD_RHI";
/// `WM_CLASS_DATA_KEY`.
pub const WM_CLASS_DATA_KEY: &[u8] = b"kicad-wm-class";

/// `wxSYS_COLOUR_WINDOW`.
pub const WX_SYS_COLOUR_WINDOW: i32 = 5;
/// `wxSYS_COLOUR_BTNFACE`.
pub const WX_SYS_COLOUR_BTNFACE: i32 = 15;
/// `wxSYS_HSCROLL_Y`.
pub const WX_SYS_HSCROLL_Y: i32 = 27;
/// `wxSYS_VSCROLL_X`.
pub const WX_SYS_VSCROLL_X: i32 = 28;
/// `wxNOT_FOUND`.
pub const WX_NOT_FOUND: i32 = -1;
/// `wxCURSOR_ARROW`, `wxCURSOR_BULLSEYE`, `wxCURSOR_HAND`, `wxCURSOR_BLANK`.
pub const WX_CURSOR_ARROW: i32 = 1;
pub const WX_CURSOR_BULLSEYE: i32 = 3;
pub const WX_CURSOR_HAND: i32 = 6;
pub const WX_CURSOR_BLANK: i32 = 26;
/// `WXK_RETURN`, `WXK_ESCAPE`, `WXK_NUMPAD_ENTER`.
pub const WXK_RETURN: i32 = 13;
pub const WXK_ESCAPE: i32 = 27;
pub const WXK_NUMPAD_ENTER: i32 = 370;

/// `GTK_STATE_FLAG_NORMAL`.
pub const GTK_STATE_FLAG_NORMAL: i32 = 0;
/// `GDK_WINDOW_TYPE_HINT_NORMAL`.
pub const GDK_WINDOW_TYPE_HINT_NORMAL: i32 = 0;
/// `GDK_GRAVITY_STATIC`.
pub const GDK_GRAVITY_STATIC: i32 = 10;
/// `GDK_BLANK_CURSOR`.
pub const GDK_BLANK_CURSOR: i32 = -2;
/// `PANGO_ELLIPSIZE_END`.
pub const PANGO_ELLIPSIZE_END: i32 = 3;
/// `GDK_KEY_PRESS`.
pub const GDK_KEY_PRESS: i32 = 8;
/// `GDK_KEY_Return`, `GDK_KEY_KP_Enter`, `GDK_KEY_Escape`.
pub const GDK_KEY_RETURN: u32 = 0xff0d;
pub const GDK_KEY_KP_ENTER: u32 = 0xff8d;
pub const GDK_KEY_ESCAPE: u32 = 0xff1b;
/// `GDK_SHIFT_MASK`, `GDK_CONTROL_MASK`, `GDK_MOD1_MASK`, `GDK_META_MASK`.
pub const GDK_SHIFT_MASK: u32 = 1 << 0;
pub const GDK_CONTROL_MASK: u32 = 1 << 2;
pub const GDK_MOD1_MASK: u32 = 1 << 3;
pub const GDK_META_MASK: u32 = 1 << 28;
/// `G_SIGNAL_MATCH_ID`, `G_SIGNAL_MATCH_FUNC`, `G_SIGNAL_MATCH_DATA`.
pub const G_SIGNAL_MATCH_ID: i32 = 1;
pub const G_SIGNAL_MATCH_FUNC: i32 = 8;
pub const G_SIGNAL_MATCH_DATA: i32 = 16;
/// `G_CONNECT_AFTER`.
pub const G_CONNECT_AFTER: i32 = 1;
/// `ZWP_POINTER_CONSTRAINTS_V1_LIFETIME_ONESHOT`.
pub const LIFETIME_ONESHOT: u32 = 1;

/// `registry_listener`.
pub const REGISTRY_LISTENER: RegistryListener = RegistryListener {
    global: Handler::HandleGlobal,
    global_remove: Handler::HandleGlobalRemove,
};
/// `confined_pointer_listener`.
pub const CONFINED_POINTER_LISTENER: ZwpConfinedPointerV1Listener<Handler> =
    ZwpConfinedPointerV1Listener {
        confined: Handler::ConfinedHandler,
        unconfined: Handler::UnconfinedHandler,
    };
/// `locked_pointer_listener`.
pub const LOCKED_POINTER_LISTENER: ZwpLockedPointerV1Listener<Handler> =
    ZwpLockedPointerV1Listener {
        locked: Handler::LockedHandler,
        unlocked: Handler::UnlockedHandler,
    };

/// The file-static state of `ui.cpp`. [`Default`] is the state the process starts with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiState {
    /// `s_warped_from`.
    pub warped_from: WxPoint,
    /// `s_warped_to`.
    pub warped_to: WxPoint,
    /// `s_wl_initialized`.
    pub wl_initialized: bool,
    /// `s_wl_compositor`.
    pub wl_compositor: Handle,
    /// `s_wl_pointer_constraints`.
    pub wl_pointer_constraints: Handle,
    /// `s_wl_confined_pointer`.
    pub wl_confined_pointer: Handle,
    /// `s_wl_confinement_region`.
    pub wl_confinement_region: Handle,
    /// `s_wl_locked_flag`.
    pub wl_locked_flag: bool,
    /// `s_wl_locked_pointer`.
    pub wl_locked_pointer: Handle,
    /// `s_after_paint_handler_id` (an `int`).
    pub after_paint_handler_id: i32,
}

/// A `wxKeyEvent`: the key code and modifier state `GetNativePopupDismissalEvent` sets. The
/// default is `wxKeyEvent()`'s (`WXK_NONE`, no modifier).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyEvent {
    pub key_code: i32,
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub meta: bool,
}

/// A `wxSizeEvent`'s skip flag (`Skip()` is inline in wx/event.h: `m_skipped = true`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeEvent {
    pub skipped: bool,
}

/// What `GetNativeWindowHandles` stores through `aHandle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeHandle {
    /// A pointer the toolkit returned (null included).
    Pointer(Handle),
    /// The X11 branch's `reinterpret_cast<void*>( GDK_WINDOW_XID( gdkWindow ) )`.
    Xid(u64),
}

/// The outputs of `GetNativeWindowHandles`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeWindowHandles {
    pub handle: NativeHandle,
    pub display: Handle,
    /// `*aDisplayType`, when `aDisplayType` is not null.
    pub display_type: Option<i32>,
}

// ---- Header macros ---------------------------------------------------------------------------

/// `G_TYPE_CHECK_INSTANCE_TYPE( instance, type )`.
pub fn is_a<H: WxgtkHost + ?Sized>(host: &mut H, instance: Handle, ty: GType) -> Result<bool> {
    match instance {
        None => Ok(false),
        Some(instance) => host.g_type_check_instance_is_a(instance, ty),
    }
}

fn disconnect_by_func<H: WxgtkHost + ?Sized>(
    host: &mut H,
    instance: Handle,
    func: Handler,
    data: Handle,
) -> Result<u32> {
    host.g_signal_handlers_disconnect_matched(&SignalMatch {
        instance,
        mask: G_SIGNAL_MATCH_FUNC | G_SIGNAL_MATCH_DATA,
        signal_id: 0,
        detail: 0,
        closure: None,
        func: Some(func),
        data,
    })
}

fn disconnect_by_data<H: WxgtkHost + ?Sized>(
    host: &mut H,
    instance: Handle,
    data: Handle,
) -> Result<u32> {
    host.g_signal_handlers_disconnect_matched(&SignalMatch {
        instance,
        mask: G_SIGNAL_MATCH_DATA,
        signal_id: 0,
        detail: 0,
        closure: None,
        func: None,
        data,
    })
}

/// `wxLogTrace( mask, format, args... )`: the arguments are evaluated (by `args`) only when the
/// trace level is enabled.
fn trace<H, F>(host: &mut H, mask: &str, format: &str, args: F) -> Result<()>
where
    H: WxgtkHost + ?Sized,
    F: FnOnce(&mut H) -> Result<Vec<TraceArgOwned>>,
{
    if !host.wx_log_trace_enabled()? {
        return Ok(());
    }
    let owned = args(host)?;
    let mut raw = Vec::new();
    raw.try_reserve(owned.len()).map_err(|_| UiError::Alloc)?;
    raw.extend(owned.iter().map(TraceArgOwned::as_arg));
    host.wx_log_trace(mask, format, &raw)
}

/// A `wxLogTrace` argument computed before the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraceArgOwned {
    Int(i32),
    Uint(u32),
    Ulong(u64),
    Str(Vec<u8>),
    Literal(&'static [u8]),
    Pointer(Handle),
}

impl TraceArgOwned {
    fn as_arg(&self) -> TraceArg<'_> {
        match self {
            Self::Int(v) => TraceArg::Int(*v),
            Self::Uint(v) => TraceArg::Uint(*v),
            Self::Ulong(v) => TraceArg::Ulong(*v),
            Self::Str(v) => TraceArg::Str(v),
            Self::Literal(v) => TraceArg::Str(v),
            Self::Pointer(v) => TraceArg::Pointer(*v),
        }
    }
}

fn plain<H: WxgtkHost + ?Sized>(host: &mut H, mask: &str, format: &str) -> Result<()> {
    trace(host, mask, format, |_| Ok(Vec::new()))
}

fn ints<const N: usize>(values: [i32; N]) -> Vec<TraceArgOwned> {
    values.iter().map(|v| TraceArgOwned::Int(*v)).collect()
}

fn yes_no(value: bool) -> TraceArgOwned {
    TraceArgOwned::Literal(if value { b"yes" } else { b"no" })
}

fn non_null(window: Handle, what: &'static str) -> Result<Ptr> {
    window.ok_or(UiError::Undefined(what))
}

// ---- Colours ---------------------------------------------------------------------------------

/// `bool IsDarkTheme()`: the weighted W3C brightness of the window colour is below 0.5.
pub fn is_dark_theme<H: WxgtkHost + ?Sized>(host: &mut H) -> Result<bool> {
    let bg = host.wx_system_settings_get_colour(WX_SYS_COLOUR_WINDOW)?;
    // ( bg.Red() / 255.0 ) * 0.299 + ( bg.Green() / 255.0 ) * 0.587 + ( bg.Blue() / 255.0 ) * 0.117
    let brightness = (f64::from(bg.red) / 255.0) * 0.299
        + (f64::from(bg.green) / 255.0) * 0.587
        + (f64::from(bg.blue) / 255.0) * 0.117;
    Ok(brightness < 0.5)
}

/// `wxColour GetDialogBGColour()`.
pub fn get_dialog_bg_colour<H: WxgtkHost + ?Sized>(host: &mut H) -> Result<Colour> {
    host.wx_system_settings_get_colour(WX_SYS_COLOUR_BTNFACE)
}

fn style_colour<H: WxgtkHost + ?Sized>(
    host: &mut H,
    context: Handle,
    property: &[u8],
) -> Result<Colour> {
    let rgba = host
        .gtk_style_context_get_rgba(context, GTK_STATE_FLAG_NORMAL, property)?
        .ok_or(UiError::Undefined(
            "gtk_style_context_get stored a null GdkRGBA",
        ))?;
    let colour = host.wx_colour_from_gdk_rgba(&rgba.rgba)?;
    host.gdk_rgba_free(Some(rgba.ptr))?;
    Ok(colour)
}

/// `void GetInfoBarColours( wxColour& aFgColour, wxColour& aBgColour )` (the GTK 3.24 style
/// context path).
pub fn get_info_bar_colours<H: WxgtkHost + ?Sized>(
    host: &mut H,
    fg_colour: &mut Colour,
    bg_colour: &mut Colour,
) -> Result<()> {
    let path = host.gtk_widget_path_new()?;
    let sc = host.gtk_style_context_new()?;

    host.gtk_widget_path_append_type(path, GType::GtkWindow)?;
    host.gtk_widget_path_iter_set_object_name(path, -1, b"infobar")?;
    host.gtk_widget_path_iter_add_class(path, -1, b"info")?;

    host.gtk_style_context_set_path(sc, path)?;
    host.gtk_style_context_set_state(sc, GTK_STATE_FLAG_NORMAL)?;

    *bg_colour = style_colour(host, sc, b"background-color")?;
    *fg_colour = style_colour(host, sc, b"color")?;

    // Some themes use the plain infobar style; otherwise its background alpha is generally 0,
    // and the revealer and box are tried.
    if bg_colour.alpha == 0 {
        host.gtk_widget_path_append_type(path, GType::None)?;
        host.gtk_widget_path_iter_set_object_name(path, -1, b"revealer")?;
        host.gtk_widget_path_append_type(path, GType::None)?;
        host.gtk_widget_path_iter_set_object_name(path, -1, b"box")?;

        host.gtk_style_context_set_path(sc, path)?;
        host.gtk_style_context_set_state(sc, GTK_STATE_FLAG_NORMAL)?;

        *bg_colour = style_colour(host, sc, b"background-color")?;
        *fg_colour = style_colour(host, sc, b"color")?;
    }

    host.gtk_widget_path_free(path)?;
    host.g_object_unref(sc)
}

// ---- CANVAS_OVERLAY ----------------------------------------------------------------------------

/// `CANVAS_OVERLAY`: a `wxPopupWindow` over a canvas whose OpenGL subsurface covers everything
/// GTK draws, remapped after the canvas so it stacks above. The object is the host's (its base
/// class is wx's); these are its members.
pub mod canvas_overlay {
    use super::*;

    /// `CANVAS_OVERLAY( wxWindow* aCanvas )`: the new overlay.
    pub fn new<H: WxgtkHost + ?Sized>(host: &mut H, canvas: Handle) -> Result<Ptr> {
        let this = host.popup_window_new(canvas)?;
        // wx asks for a compositor popup; GDK maps a popup with any other hint as a subsurface.
        let widget = host.window_widget(this)?;
        host.gtk_window_set_type_hint(widget, GDK_WINDOW_TYPE_HINT_NORMAL)?;
        let canvas = non_null(canvas, "null aCanvas")?;
        host.evt_handler_bind_size(canvas, Method::OnCanvasSize, this)?;
        let handle = host.window_get_handle(canvas)?;
        host.g_signal_connect_data(handle, b"map", Handler::OnCanvasMap, Some(this), None, 0)?;
        Ok(this)
    }

    fn parent<H: WxgtkHost + ?Sized>(host: &mut H, this: Ptr) -> Result<Ptr> {
        non_null(host.window_get_parent(this)?, "null overlay parent")
    }

    /// `~CANVAS_OVERLAY()`, then the base destructor.
    pub fn drop<H: WxgtkHost + ?Sized>(host: &mut H, this: Ptr) -> Result<()> {
        let canvas = parent(host, this)?;
        host.evt_handler_unbind_size(canvas, Method::OnCanvasSize, this)?;
        let canvas = parent(host, this)?;
        let handle = host.window_get_handle(canvas)?;
        disconnect_by_data(host, handle, Some(this))?;
        host.popup_window_drop(this)
    }

    /// `void Raise() override`: the canvas maps its surface from a queued event, so wait for it.
    pub fn raise<H: WxgtkHost + ?Sized>(host: &mut H, this: Ptr) -> Result<()> {
        host.evt_handler_call_after(this, Method::Remap)
    }

    /// `bool Show( bool aShow = true ) override`.
    pub fn show<H: WxgtkHost + ?Sized>(host: &mut H, this: Ptr, show: bool) -> Result<bool> {
        if show {
            follow(host, this)?;
        }
        host.popup_window_show(this, show)
    }

    /// `static void onCanvasMap( GtkWidget*, gpointer aOverlay )`.
    pub fn on_canvas_map<H: WxgtkHost + ?Sized>(
        host: &mut H,
        _widget: Handle,
        overlay: Ptr,
    ) -> Result<()> {
        raise(host, overlay)
    }

    /// `void onCanvasSize( wxSizeEvent& aEvent )`.
    pub fn on_canvas_size<H: WxgtkHost + ?Sized>(
        host: &mut H,
        this: Ptr,
        event: &mut SizeEvent,
    ) -> Result<()> {
        follow(host, this)?;
        event.skipped = true;
        Ok(())
    }

    /// `void follow()`: there is no position to follow until the frame is mapped.
    pub fn follow<H: WxgtkHost + ?Sized>(host: &mut H, this: Ptr) -> Result<()> {
        let canvas = parent(host, this)?;
        let handle = host.window_get_handle(canvas)?;
        if host.gtk_widget_get_mapped(handle)? {
            let canvas = parent(host, this)?;
            let origin = host.window_client_to_screen(canvas, WxPoint::new(0, 0))?;
            host.window_move(this, origin)?;
        }
        Ok(())
    }

    /// `void remap()`: `Hide(); Show();` when shown (`Hide()` is `Show( false )`, dispatched to
    /// the override).
    pub fn remap<H: WxgtkHost + ?Sized>(host: &mut H, this: Ptr) -> Result<()> {
        if !host.window_is_shown(this)? {
            return Ok(());
        }
        show(host, this, false)?;
        show(host, this, true)?;
        Ok(())
    }
}

/// `wxWindow* CreateCanvasOverlay( wxWindow* aCanvas )`.
pub fn create_canvas_overlay<H: WxgtkHost + ?Sized>(
    host: &mut H,
    canvas: Handle,
) -> Result<Handle> {
    let display = host.gdk_display_get_default()?;
    if is_a(host, display, GType::GdkWaylandDisplay)? {
        non_null(canvas, "null aCanvas")?;
        return Ok(Some(canvas_overlay::new(host, canvas)?));
    }
    Ok(None)
}

// ---- Windows ---------------------------------------------------------------------------------

/// `void ForceFocus( wxWindow* aWindow )`.
pub fn force_focus<H: WxgtkHost + ?Sized>(host: &mut H, window: Ptr) -> Result<()> {
    host.window_set_focus(window)?;
    // Present the top-level window so it receives keyboard events.
    let mut tlw = Some(window);
    while let Some(current) = tlw {
        if host.window_is_top_level(current)? {
            break;
        }
        tlw = host.window_get_parent(current)?;
    }
    if let Some(tlw) = tlw {
        let widget = host.window_get_handle(tlw)?;
        if widget.is_some() && is_a(host, widget, GType::GtkWindow)? {
            host.gtk_window_present(widget)?;
        }
    }
    Ok(())
}

/// `bool IsWindowActive( wxWindow* aWindow )`.
pub fn is_window_active<H: WxgtkHost + ?Sized>(host: &mut H, window: Handle) -> Result<bool> {
    let Some(window) = window else {
        return Ok(false);
    };
    let gtk_window = host.window_get_handle(window)?;
    if gtk_window.is_some() {
        return host.gtk_window_is_active(gtk_window);
    }
    Ok(false)
}

/// `void StabilizeWindowPosition( wxWindow* aWindow )`.
pub fn stabilize_window_position<H: WxgtkHost + ?Sized>(
    host: &mut H,
    window: Handle,
) -> Result<()> {
    let Some(window) = window else {
        return Ok(());
    };
    let widget = host.window_get_handle(window)?;
    if widget.is_some() && is_a(host, widget, GType::GtkWindow)? {
        host.gtk_window_set_gravity(widget, GDK_GRAVITY_STATIC)?;
    }
    Ok(())
}

fn overflow() -> UiError {
    UiError::Undefined("signed overflow in GetRestorablePosition")
}

/// `wxPoint GetRestorablePosition( wxWindow* aWindow )`.
pub fn get_restorable_position<H: WxgtkHost + ?Sized>(
    host: &mut H,
    window: Ptr,
) -> Result<WxPoint> {
    let widget = host.window_get_handle(window)?;
    if host.window_is_shown(window)?
        && widget.is_some()
        && is_a(host, widget, GType::GtkWindow)?
        && host.gtk_window_get_gravity(widget)? == GDK_GRAVITY_STATIC
    {
        if let Some(gdk_window) = host.gtk_widget_get_window(widget)? {
            let (x, y) = host.gdk_window_get_origin(Some(gdk_window))?;
            let mut origin = WxPoint::new(x, y);
            let frame = host.gdk_window_get_frame_extents(Some(gdk_window))?;

            // Heal a position that crept up before static gravity.
            let display_idx = host.wx_display_get_from_window(window)?;
            if display_idx != WX_NOT_FOUND {
                // ( unsigned int ) displayIdx
                let index = u32::from_ne_bytes(display_idx.to_ne_bytes());
                host.wx_display_new(index)?;
                let work_area = host.wx_display_get_client_area(index)?;
                let dx = work_area.x.checked_sub(frame.x).ok_or_else(overflow)?;
                let dy = work_area.y.checked_sub(frame.y).ok_or_else(overflow)?;
                origin.x = origin.x.checked_add(dx.max(0)).ok_or_else(overflow)?;
                origin.y = origin.y.checked_add(dy.max(0)).ok_or_else(overflow)?;
            }
            return Ok(origin);
        }
    }
    host.window_get_position(window)
}

/// `static void setWindowClassHint( GtkWidget* aWidget, gpointer )`: re-assert the application
/// id stored on the widget, on its X11 window (`WM_CLASS`) and its Wayland surface.
pub fn set_window_class_hint<H: WxgtkHost + ?Sized>(host: &mut H, widget: Handle) -> Result<()> {
    let Some(id) = host.g_object_get_data(widget, WM_CLASS_DATA_KEY)? else {
        return Ok(());
    };
    if id.bytes.is_empty() {
        return Ok(());
    }
    let window = host.gtk_widget_get_window(widget)?;
    if window.is_none() {
        return Ok(());
    }

    if is_a(host, window, GType::GdkX11Window)? {
        if let Some(hints) = host.x_alloc_class_hint()? {
            // XSetClassHint( GDK_WINDOW_XDISPLAY( window ), GDK_WINDOW_XID( window ), hints ),
            // with res_name and res_class both the id; GCC 13 evaluates the XID first.
            let xid = host.gdk_x11_window_get_xid(window)?;
            let display = host.gdk_window_get_display(window)?;
            let xdisplay = host.gdk_x11_display_get_xdisplay(display)?;
            host.x_set_class_hint(xdisplay, xid, hints, &id.bytes, &id.bytes)?;
            host.x_free(Some(hints))?;
        }
    }

    // Covers wx < 3.3.1, which never propagates the class name to the Wayland application id.
    if is_a(host, window, GType::GdkWaylandWindow)? && host.gtk_check_version(3, 24, 22)? {
        host.gdk_wayland_window_set_application_id(window, &id.bytes)?;
    }
    Ok(())
}

/// `void SetWMClass( wxWindow* aWindow, const wxString& aClass )`.
pub fn set_wm_class<H: WxgtkHost + ?Sized>(
    host: &mut H,
    window: Handle,
    class: &WxString,
) -> Result<()> {
    let Some(window) = window else {
        return Ok(());
    };
    if class.units().is_empty() {
        return Ok(());
    }
    let widget = host.window_get_handle(window)?;
    if widget.is_none() {
        return Ok(());
    }

    // g_strdup( aClass.utf8_str() ) reads the buffer up to its first NUL.
    let buffer = host.wx_utf8_str(class)?;
    let text = match buffer.iter().position(|&b| b == 0) {
        Some(end) => buffer.get(..end).unwrap_or(&buffer),
        None => &buffer[..],
    };
    let copy = host.g_strdup(Some(text))?;
    host.g_object_set_data_full(widget, WM_CLASS_DATA_KEY, copy, Some(Handler::GFree))?;

    disconnect_by_func(host, widget, Handler::SetWindowClassHint, None)?;

    host.g_signal_connect_data(
        widget,
        b"realize",
        Handler::SetWindowClassHint,
        None,
        None,
        G_CONNECT_AFTER,
    )?;
    host.g_signal_connect_data(
        widget,
        b"map",
        Handler::SetWindowClassHint,
        None,
        None,
        G_CONNECT_AFTER,
    )?;

    if host.gtk_widget_get_realized(widget)? {
        set_window_class_hint(host, widget)?;
    }
    Ok(())
}

/// `bool IsStockCursorOk( wxStockCursor aCursor )`.
pub fn is_stock_cursor_ok(cursor: i32) -> bool {
    matches!(
        cursor,
        WX_CURSOR_BULLSEYE | WX_CURSOR_HAND | WX_CURSOR_ARROW | WX_CURSOR_BLANK
    )
}

// ---- Choice boxes ------------------------------------------------------------------------------

/// `static void disable_area_apply_attributes_cb( GtkWidget* pItem, gpointer userdata )`.
pub fn disable_area_apply_attributes_cb<H: WxgtkHost + ?Sized>(
    host: &mut H,
    item: Handle,
    userdata: Handle,
) -> Result<()> {
    let child = host.gtk_bin_get_child(item)?;
    let area = host.gtk_cell_layout_get_area(child)?;
    host.g_signal_handlers_block_matched(&SignalMatch {
        instance: area,
        mask: G_SIGNAL_MATCH_DATA,
        signal_id: 0,
        detail: 0,
        closure: None,
        func: None,
        data: userdata,
    })?;
    Ok(())
}

/// `void LargeChoiceBoxHack( wxChoice* aChoice )`.
pub fn large_choice_box_hack<H: WxgtkHost + ?Sized>(host: &mut H, choice: Ptr) -> Result<()> {
    let widget = host.window_widget(choice)?;
    let atk_obj = host.gtk_combo_box_get_popup_accessible(widget)?;
    if atk_obj.is_none() || !is_a(host, atk_obj, GType::GtkAccessible)? {
        return Ok(());
    }
    let widget = host.gtk_accessible_get_widget(atk_obj)?;
    if widget.is_none() || !is_a(host, widget, GType::GtkMenu)? {
        return Ok(());
    }
    let menu = widget;
    host.gtk_container_foreach(
        menu,
        Handler::DisableAreaApplyAttributesCb,
        menu,
        &mut |host: &mut H, child: Ptr| disable_area_apply_attributes_cb(host, Some(child), menu),
    )
}

/// `void EllipsizeChoiceBox( wxChoice* aChoice )`.
pub fn ellipsize_choice_box<H: WxgtkHost + ?Sized>(host: &mut H, choice: Ptr) -> Result<()> {
    let widget = host.window_widget(choice)?;
    let Some(cells) = host.gtk_cell_layout_get_cells(widget)? else {
        return Ok(());
    };
    // A null renderer returns without freeing the list, as the reference does.
    let Some(cell) = cells.data else {
        return Ok(());
    };
    host.g_object_set_enum(Some(cell), b"ellipsize", PANGO_ELLIPSIZE_END)?;
    // Only the list is freed; the renderer isn't ours.
    host.g_list_free(Some(cells.ptr))
}

// ---- Scale, refresh and sizes -----------------------------------------------------------------

/// `double GetPixelScaleFactor( const wxWindow* aWindow )`.
pub fn get_pixel_scale_factor<H: WxgtkHost + ?Sized>(host: &mut H, window: Ptr) -> Result<f64> {
    let mut val = 1.0;
    let widget = host.window_get_handle(window)?;
    if widget.is_some() && host.gtk_check_version(3, 10, 0)? {
        val = f64::from(host.gtk_widget_get_scale_factor(widget)?);
    }
    Ok(val)
}

/// `double GetContentScaleFactor( const wxWindow* aWindow )`.
pub fn get_content_scale_factor<H: WxgtkHost + ?Sized>(host: &mut H, window: Ptr) -> Result<f64> {
    get_pixel_scale_factor(host, window)
}

/// `double GetDisplayRefreshRate( const wxWindow* aWindow )` (GTK 3.22 and later).
pub fn get_display_refresh_rate<H: WxgtkHost + ?Sized>(host: &mut H, window: Ptr) -> Result<f64> {
    let widget = host.window_get_handle(window)?;
    let gdk_window = if widget.is_some() {
        host.gtk_widget_get_window(widget)?
    } else {
        None
    };
    if gdk_window.is_none() {
        return Ok(0.0);
    }
    let display = host.gdk_window_get_display(gdk_window)?;
    let monitor = host.gdk_display_get_monitor_at_window(display, gdk_window)?;
    // GDK reports millihertz, and 0 when it does not know.
    Ok(if monitor.is_some() {
        f64::from(host.gdk_monitor_get_refresh_rate(monitor)?) / 1000.0
    } else {
        0.0
    })
}

fn size_overflow() -> UiError {
    UiError::Undefined("signed overflow in GetUnobscuredSize")
}

/// `wxSize GetUnobscuredSize( const wxWindow* aWindow )`.
pub fn get_unobscured_size<H: WxgtkHost + ?Sized>(host: &mut H, window: Ptr) -> Result<WxSize> {
    // wxSize( GetSize().GetX() - GetMetric( wxSYS_VSCROLL_X ),
    //         GetSize().GetY() - GetMetric( wxSYS_HSCROLL_Y ) ): GCC 13 evaluates the second
    // argument first, each operand left to right.
    let height = host.window_get_size(window)?.y;
    let hscroll = host.wx_system_settings_get_metric(WX_SYS_HSCROLL_Y, None)?;
    let y = height.checked_sub(hscroll).ok_or_else(size_overflow)?;
    let width = host.window_get_size(window)?.x;
    let vscroll = host.wx_system_settings_get_metric(WX_SYS_VSCROLL_X, None)?;
    let x = width.checked_sub(vscroll).ok_or_else(size_overflow)?;
    Ok(WxSize::new(x, y))
}

/// `void SetOverlayScrolling( const wxWindow* aWindow, bool overlay )`.
pub fn set_overlay_scrolling<H: WxgtkHost + ?Sized>(
    host: &mut H,
    window: Ptr,
    overlay: bool,
) -> Result<()> {
    let handle = host.window_get_handle(window)?;
    host.gtk_scrolled_window_set_overlay_scrolling(handle, overlay)
}

/// `bool AllowIconsInMenus()`.
pub fn allow_icons_in_menus<H: WxgtkHost + ?Sized>(host: &mut H) -> Result<bool> {
    let mut allowed: i32 = 1;
    let settings = host.gtk_settings_get_default()?;
    if let Some(value) = host.g_object_get_gboolean(settings, b"gtk-menu-images")? {
        allowed = value;
    }
    Ok(allowed != 0)
}

/// `bool SupportsKeyState()`.
pub fn supports_key_state<H: WxgtkHost + ?Sized>(host: &mut H) -> Result<bool> {
    let display = host.gdk_display_get_default()?;
    Ok(display.is_some() && is_a(host, display, GType::GdkX11Display)?)
}

// ---- Choice popups ---------------------------------------------------------------------------

/// `static gboolean onChoicePopupEvent( GtkWidget* aPopup, GdkEvent* aEvent, gpointer )`.
pub fn on_choice_popup_event<H: WxgtkHost + ?Sized>(
    host: &mut H,
    popup: Handle,
    event: &GdkEventKey,
) -> Result<bool> {
    if event.event_type == GDK_KEY_PRESS
        && (event.keyval == GDK_KEY_RETURN || event.keyval == GDK_KEY_KP_ENTER)
        && (event.state & GDK_SHIFT_MASK) != 0
    {
        let selected = host.gtk_menu_shell_get_selected_item(popup)?;
        if selected.is_some() {
            host.gtk_menu_shell_activate_item(popup, selected, true)?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// `static void onChoicePopupHidden( GtkWidget* aPopup, gpointer )`.
pub fn on_choice_popup_hidden<H: WxgtkHost + ?Sized>(host: &mut H, popup: Handle) -> Result<()> {
    disconnect_by_func(host, popup, Handler::OnChoicePopupEvent, None)?;
    disconnect_by_func(host, popup, Handler::OnChoicePopupHidden, None)?;
    Ok(())
}

/// `bool PrepareChoicePopup( wxWindow* aControl )`.
pub fn prepare_choice_popup<H: WxgtkHost + ?Sized>(host: &mut H, control: Handle) -> Result<bool> {
    let popup = host.gtk_grab_get_current()?;
    if !is_a(host, popup, GType::GtkMenu)? {
        return Ok(false);
    }
    let control = non_null(control, "null aControl")?;
    // gtk_menu_get_attach_widget( ... ) != aControl->GetHandle(): left operand first (GCC 13).
    let attach = host.gtk_menu_get_attach_widget(popup)?;
    if attach != host.window_get_handle(control)? {
        return Ok(false);
    }

    disconnect_by_func(host, popup, Handler::OnChoicePopupEvent, None)?;
    disconnect_by_func(host, popup, Handler::OnChoicePopupHidden, None)?;
    host.g_signal_connect_data(popup, b"event", Handler::OnChoicePopupEvent, None, None, 0)?;
    host.g_signal_connect_data(popup, b"hide", Handler::OnChoicePopupHidden, None, None, 0)?;
    Ok(true)
}

/// `wxKeyEvent GetNativePopupDismissalEvent()`.
pub fn get_native_popup_dismissal_event<H: WxgtkHost + ?Sized>(host: &mut H) -> Result<KeyEvent> {
    let mut key = KeyEvent::default();
    if let Some(event) = host.gtk_get_current_event()? {
        if let Some(keyval) = host.gdk_event_get_keyval(event.ptr)? {
            match keyval {
                GDK_KEY_RETURN => key.key_code = WXK_RETURN,
                GDK_KEY_KP_ENTER => key.key_code = WXK_NUMPAD_ENTER,
                GDK_KEY_ESCAPE => key.key_code = WXK_ESCAPE,
                _ => {}
            }
            key.shift = event.state & GDK_SHIFT_MASK != 0;
            key.control = event.state & GDK_CONTROL_MASK != 0;
            key.alt = event.state & GDK_MOD1_MASK != 0;
            key.meta = event.state & GDK_META_MASK != 0;
        }
        host.gdk_event_free(Some(event.ptr))?;
    }
    Ok(key)
}

// ---- Pointer warping and Wayland -------------------------------------------------------------

/// `wxPoint GetMousePosition()` (the Wayland build): the emulated position after a warp, since
/// GDK does not know the pointer was moved through the pointer constraints.
pub fn get_mouse_position<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
) -> Result<WxPoint> {
    let wx_pos = host.wx_get_mouse_position()?;
    if wx_pos == state.warped_from {
        let to = state.warped_to;
        trace(
            host,
            TRACE_WAYLAND,
            "Faked mouse pos %d %d -> %d %d",
            |_| Ok(ints([wx_pos.x, wx_pos.y, to.x, to.y])),
        )?;
        return Ok(state.warped_to);
    }
    // The mouse has moved.
    state.warped_from = WxPoint::default();
    state.warped_to = WxPoint::default();
    Ok(wx_pos)
}

/// `bool WarpPointer( wxWindow* aWindow, int aX, int aY )`.
pub fn warp_pointer<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    window: Ptr,
    x: i32,
    y: i32,
) -> Result<bool> {
    if !host.wx_get_env("WAYLAND_DISPLAY")? {
        host.window_warp_pointer(window, x, y)?;
        return Ok(true);
    }

    let widget = host.window_get_handle(window)?;
    let disp = host.gtk_widget_get_display(widget)?;
    let seat = host.gdk_display_get_default_seat(disp)?;
    let ptrdev = host.gdk_seat_get_pointer(seat)?;

    if is_a(host, disp, GType::GdkWaylandDisplay)? {
        let initial_pos = host.wx_get_mouse_position()?;
        let win = host.window_gtk_get_drawing_window(window)?;

        if wayland_warp_pointer(host, state, widget, disp, win, ptrdev, x, y)? {
            state.warped_from = initial_pos;
            state.warped_to = host.window_client_to_screen(window, WxPoint::new(x, y))?;
            let (from, to) = (state.warped_from, state.warped_to);
            trace(
                host,
                TRACE_WAYLAND,
                "Set warped from %d %d to %d %d",
                |_| Ok(ints([from.x, from.y, to.x, to.y])),
            )?;
            return Ok(true);
        }

        trace(host, TRACE_WAYLAND, "*** Warp to %d %d failed ***", |_| {
            Ok(ints([x, y]))
        })?;
        return Ok(false);
    }

    if is_a(host, disp, GType::GdkX11Display)? {
        let win = host.gdk_device_get_window_at_position(ptrdev)?;
        if win.is_none() {
            host.window_warp_pointer(window, x, y)?;
            return Ok(true);
        }

        let blank_cursor = host.gdk_cursor_new_for_display(disp, GDK_BLANK_CURSOR)?;
        let cur_cursor = host.gdk_window_get_cursor(win)?;
        if cur_cursor.is_some() {
            host.g_object_ref(cur_cursor)?;
        }
        host.gdk_window_set_cursor(win, blank_cursor)?;
        host.window_warp_pointer(window, x, y)?;
        host.gdk_window_set_cursor(win, cur_cursor)?;
        if cur_cursor.is_some() {
            host.g_object_unref(cur_cursor)?;
        }
        if blank_cursor.is_some() {
            host.g_object_unref(blank_cursor)?;
        }
        return Ok(true);
    }
    Ok(false)
}

/// `void ImmControl( wxWindow* aWindow, bool aEnable )`: an empty body.
pub fn imm_control(_window: Handle, _enable: bool) {}

/// `void ImeNotifyCancelComposition( wxWindow* aWindow )`.
pub fn ime_notify_cancel_composition<H: WxgtkHost + ?Sized>(
    host: &mut H,
    window: Handle,
) -> Result<()> {
    // static_cast<wxWindowGTK*>( aWindow ): null stays null.
    if let Some(win) = window {
        let im_context = host.window_im_context(win)?;
        if im_context.is_some() {
            host.gtk_im_context_focus_out(im_context)?;
        }
    }
    Ok(())
}

/// `void SetFloatLevel( wxWindow* aWindow )`: an empty body.
pub fn set_float_level(_window: Handle) {}

/// `void ReparentModal( wxNonOwnedWindow* )`, `ReparentWindow( wxNonOwnedWindow*,
/// wxTopLevelWindow* )`, `FixupCancelButtonCmdKeyCollision( wxWindow* )` and
/// `ReleaseChildWindow( wxNonOwnedWindow* )`: not needed on this platform, empty bodies.
pub fn reparent_modal(_window: Handle) {}
/// See [`reparent_modal`].
pub fn reparent_window(_window: Handle, _parent: Handle) {}
/// See [`reparent_modal`].
pub fn fixup_cancel_button_cmd_key_collision(_window: Handle) {}
/// See [`reparent_modal`].
pub fn release_child_window(_window: Handle) {}

/// `void AllowNetworkFileSystems( wxDialog* aDialog )`.
pub fn allow_network_file_systems<H: WxgtkHost + ?Sized>(host: &mut H, dialog: Ptr) -> Result<()> {
    let widget = host.window_get_handle(dialog)?;
    if widget.is_some() && is_a(host, widget, GType::GtkFileChooser)? {
        host.gtk_file_chooser_set_local_only(widget, false)?;
    }
    Ok(())
}

/// `int GetColumnWidth( const wxDataViewColumn* aColumn )`.
pub fn get_column_width<H: WxgtkHost + ?Sized>(host: &mut H, column: Ptr) -> Result<i32> {
    let handle = host.data_view_column_get_gtk_handle(column)?;
    let requested = host.gtk_tree_view_column_get_fixed_width(handle)?;
    // A column never given a width has no request to report.
    if requested > 0 {
        Ok(requested)
    } else {
        host.data_view_column_get_width(column)
    }
}

/// `void CancelPendingScroll( wxDataViewCtrl* aCtrl )`.
pub fn cancel_pending_scroll<H: WxgtkHost + ?Sized>(host: &mut H, ctrl: Handle) -> Result<()> {
    let Some(ctrl) = ctrl else {
        return Ok(());
    };
    let widget = host.data_view_ctrl_gtk_get_tree_view(ctrl)?;
    if widget.is_none() || !is_a(host, widget, GType::GtkTreeView)? {
        return Ok(());
    }
    let view = widget;
    // A live model and rbtree are needed for the assertions in scroll_to_cell.
    if host.gtk_tree_view_get_model(view)?.is_none() {
        return Ok(());
    }
    let column = host.gtk_tree_view_get_column(view, 0)?;
    if column.is_none() {
        return Ok(());
    }
    // A column-only scroll_to_cell takes GTK's deferred-scroll path, which clears the stale row
    // reference; queue_resize forces that path for a steady-state widget too.
    host.gtk_widget_queue_resize(widget)?;
    host.gtk_tree_view_scroll_to_cell(view, None, column, false, 0.0, 0.0)
}

/// `static void handle_global( void* data, wl_registry* registry, uint32_t name, const char*
/// interface, uint32_t version )`.
pub fn handle_global<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    registry: Ptr,
    name: u32,
    interface: &[u8],
    version: u32,
) -> Result<()> {
    trace(
        host,
        TRACE_WAYLAND,
        "handle_global received %s name %u version %u",
        |_| {
            let mut bytes = Vec::new();
            bytes
                .try_reserve(interface.len())
                .map_err(|_| UiError::Alloc)?;
            bytes.extend_from_slice(interface);
            Ok(alloc::vec![
                TraceArgOwned::Str(bytes),
                TraceArgOwned::Uint(name),
                TraceArgOwned::Uint(version),
            ])
        },
    )?;

    // strcmp against wl_compositor_interface.name and zwp_pointer_constraints_v1_interface.name.
    if interface == b"wl_compositor" {
        state.wl_compositor =
            host.wl_registry_bind(Some(registry), name, BindInterface::WlCompositor, version)?;
    } else if interface == ZWP_POINTER_CONSTRAINTS_V1_INTERFACE.name.as_bytes() {
        state.wl_pointer_constraints = host.wl_registry_bind(
            Some(registry),
            name,
            BindInterface::ZwpPointerConstraintsV1,
            version,
        )?;
    }
    Ok(())
}

/// `static void handle_global_remove( void*, wl_registry*, uint32_t name )`.
pub fn handle_global_remove<H: WxgtkHost + ?Sized>(host: &mut H, name: u32) -> Result<()> {
    trace(host, TRACE_WAYLAND, "handle_global_remove name %u", |_| {
        Ok(alloc::vec![TraceArgOwned::Uint(name)])
    })
}

/// The pointer-constraints listener slots: `confined_handler`, `unconfined_handler`,
/// `locked_handler` (which sets `s_wl_locked_flag`) and `unlocked_handler`.
pub fn pointer_event<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    handler: Handler,
) -> Result<()> {
    match handler {
        Handler::ConfinedHandler => plain(host, TRACE_WAYLAND, "Pointer confined"),
        Handler::UnconfinedHandler => plain(host, TRACE_WAYLAND, "Pointer unconfined"),
        Handler::LockedHandler => {
            state.wl_locked_flag = true;
            plain(host, TRACE_WAYLAND, "Pointer locked")
        }
        Handler::UnlockedHandler => plain(host, TRACE_WAYLAND, "Pointer unlocked"),
        _ => Err(UiError::Undefined(
            "not a pointer-constraints listener slot",
        )),
    }
}

/// Delivers one event of a roundtrip to the KiCad listener it names.
fn dispatch<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    event: WlEvent,
) -> Result<()> {
    match event {
        WlEvent::Global {
            registry,
            name,
            interface,
            version,
            ..
        } => handle_global(host, state, registry, name, &interface, version),
        WlEvent::GlobalRemove { name, .. } => handle_global_remove(host, name),
        WlEvent::Slot { handler, .. } => pointer_event(host, state, handler),
    }
}

fn roundtrip<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    display: Handle,
) -> Result<i32> {
    host.wl_display_roundtrip(display, &mut |host: &mut H, event: WlEvent| {
        dispatch(host, state, event)
    })
}

/// `static void initialize_wayland( wl_display* wldisp )`: binds the compositor and the pointer
/// constraints once.
pub fn initialize_wayland<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    wldisp: Handle,
) -> Result<()> {
    if state.wl_initialized {
        return Ok(());
    }
    let registry = host.wl_display_get_registry(wldisp)?;
    host.wl_registry_add_listener(registry, Some(&REGISTRY_LISTENER), None)?;
    roundtrip(host, state, wldisp)?;
    state.wl_initialized = true;
    Ok(())
}

/// The libwayland-client calls of the accepted pointer-constraints wrappers, made through this
/// host. A host failure is kept here (the wrappers' error type only carries a deferral) and
/// returned in its place.
struct Wl<'a, H: ?Sized> {
    host: &'a mut H,
    failure: Option<UiError>,
}

const HOST_FAILED: WaylandError = WaylandError::Unported {
    upstream: "host call failed",
    unit: crate::UI_UNIT,
};

impl<H: WxgtkHost + ?Sized> Wl<'_, H> {
    fn keep<T>(&mut self, result: Result<T>) -> WaylandResult<T> {
        result.map_err(|error| {
            self.failure.get_or_insert(error);
            HOST_FAILED
        })
    }
}

impl<H: WxgtkHost + ?Sized> WaylandClient for Wl<'_, H> {
    type Proxy = Handle;
    type UserData = Handle;
    type Callback = Handler;

    fn wl_proxy_set_user_data(&mut self, proxy: Handle, user_data: Handle) -> WaylandResult<()> {
        let result = self.host.wl_proxy_set_user_data(proxy, user_data);
        self.keep(result)
    }

    fn wl_proxy_get_user_data(&mut self, proxy: Handle) -> WaylandResult<Handle> {
        let result = self.host.wl_proxy_get_user_data(proxy);
        self.keep(result)
    }

    fn wl_proxy_get_version(&mut self, proxy: Handle) -> WaylandResult<u32> {
        let result = self.host.wl_proxy_get_version(proxy);
        self.keep(result)
    }

    fn wl_proxy_marshal_flags(
        &mut self,
        proxy: Handle,
        opcode: u32,
        interface: Option<InterfaceSymbol>,
        version: u32,
        flags: u32,
        args: &[Argument<Handle>],
    ) -> WaylandResult<Handle> {
        let result = self
            .host
            .wl_proxy_marshal_flags(proxy, opcode, interface, version, flags, args);
        self.keep(result)
    }

    fn wl_proxy_add_listener(
        &mut self,
        proxy: Handle,
        implementation: Option<&[Handler]>,
        data: Handle,
    ) -> WaylandResult<i32> {
        let result = self.host.wl_proxy_add_listener(proxy, implementation, data);
        self.keep(result)
    }
}

/// Runs one pointer-constraints wrapper against the host.
fn wl<H, T, F>(host: &mut H, call: F) -> Result<T>
where
    H: WxgtkHost + ?Sized,
    F: FnOnce(&mut Wl<'_, H>) -> WaylandResult<T>,
{
    let mut client = Wl {
        host,
        failure: None,
    };
    let result = call(&mut client);
    match client.failure {
        Some(failure) => Err(failure),
        None => result.map_err(UiError::from),
    }
}

fn confine<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    wlsurf: Handle,
    wlptr: Handle,
    wldisp: Handle,
) -> Result<()> {
    let (constraints, region) = (state.wl_pointer_constraints, state.wl_confinement_region);
    let confined = wl(host, |client| {
        pc::zwp_pointer_constraints_v1_confine_pointer(
            client,
            ZwpPointerConstraintsV1(constraints),
            WlSurface(wlsurf),
            WlPointer(wlptr),
            WlRegion(region),
            LIFETIME_ONESHOT,
        )
    })?;
    state.wl_confined_pointer = confined.0;
    wl(host, |client| {
        pc::zwp_confined_pointer_v1_add_listener(
            client,
            ZwpConfinedPointerV1(confined.0),
            Some(&CONFINED_POINTER_LISTENER),
            None,
        )
    })?;
    roundtrip(host, state, wldisp)?;
    Ok(())
}

/// `static void on_frame_clock_after_paint( GdkFrameClock* clock, GtkWidget* widget )`: once GDK
/// has committed the surface, destroy the warp's locked pointer and restore the confinement.
pub fn on_frame_clock_after_paint<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    clock: Handle,
    widget: Handle,
) -> Result<()> {
    let Some(locked) = state.wl_locked_pointer else {
        return Ok(());
    };
    wl(host, |client| {
        pc::zwp_locked_pointer_v1_destroy(client, ZwpLockedPointerV1(Some(locked)))
    })?;
    state.wl_locked_pointer = None;

    plain(host, TRACE_WAYLAND, "after-paint: locked_pointer destroyed")?;

    // ( gpointer ) clock, s_after_paint_handler_id: the int converted to gulong.
    let id = i64::from(state.after_paint_handler_id);
    host.g_signal_handler_disconnect(clock, u64::from_ne_bytes(id.to_ne_bytes()))?;
    state.after_paint_handler_id = 0;

    // Restore the confinement.
    if state.wl_confinement_region.is_some() {
        plain(host, TRACE_WAYLAND, "after-paint: Restoring confinement")?;

        let disp = host.gtk_widget_get_display(widget)?;
        let seat = host.gdk_display_get_default_seat(disp)?;
        let ptrdev = host.gdk_seat_get_pointer(seat)?;
        let window = host.gtk_widget_get_window(widget)?;

        let wldisp = host.gdk_wayland_display_get_wl_display(disp)?;
        let wlsurf = host.gdk_wayland_window_get_wl_surface(window)?;
        let wlptr = host.gdk_wayland_device_get_wl_pointer(ptrdev)?;

        confine(host, state, wlsurf, wlptr, wldisp)?;
    }
    Ok(())
}

fn hint_overflow() -> UiError {
    UiError::Undefined("signed overflow in the cursor position hint")
}

/// `wl_fixed_from_int( a + b )` (wayland-util.h: `i * 256`).
fn fixed_from_sum(a: i32, b: i32) -> Result<i32> {
    a.checked_add(b)
        .and_then(|sum| sum.checked_mul(256))
        .ok_or_else(hint_overflow)
}

/// `static bool wayland_warp_pointer( GtkWidget* aWidget, GdkDisplay* aDisplay, GdkWindow*
/// aWindow, GdkDevice* aPtrDev, int aX, int aY )`: lock the pointer with a position hint, which
/// the compositor applies when the lock is destroyed after the next paint.
#[allow(clippy::too_many_arguments)]
pub fn wayland_warp_pointer<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    widget: Handle,
    display: Handle,
    window: Handle,
    ptr_dev: Handle,
    x: i32,
    y: i32,
) -> Result<bool> {
    let wldisp = host.gdk_wayland_display_get_wl_display(display)?;
    let wlsurf = host.gdk_wayland_window_get_wl_surface(window)?;
    let wlptr = host.gdk_wayland_device_get_wl_pointer(ptr_dev)?;

    if state.after_paint_handler_id != 0 {
        // The previous paint is not done yet.
        plain(host, TRACE_WAYLAND, "Not warping: after-paint pending")?;
        return Ok(false);
    }

    initialize_wayland(host, state, wldisp)?;

    if let Some(locked) = state.wl_locked_pointer {
        // This shouldn't happen but let's be safe.
        plain(
            host,
            TRACE_WAYLAND,
            "** Destroying previous locked_pointer **",
        )?;
        wl(host, |client| {
            pc::zwp_locked_pointer_v1_destroy(client, ZwpLockedPointerV1(Some(locked)))
        })?;
        roundtrip(host, state, wldisp)?;
        state.wl_locked_pointer = None;
    }

    // wl_surface_commit asserts on GNOME but is needed on KDE before the locked pointer is
    // destroyed, so wait until GDK commits the surface.
    let frame_clock = host.gdk_window_get_frame_clock(window)?;
    let id = host.g_signal_connect_data(
        frame_clock,
        b"after-paint",
        Handler::OnFrameClockAfterPaint,
        widget,
        None,
        G_CONNECT_AFTER,
    )?;
    // gulong to int: modulo 2^32.
    state.after_paint_handler_id = i32::from_ne_bytes((id as u32).to_ne_bytes());

    // Temporarily disable the confinement to allow the warp.
    if state.wl_confinement_region.is_some() {
        if let Some(confined) = state.wl_confined_pointer {
            wl(host, |client| {
                pc::zwp_confined_pointer_v1_destroy(client, ZwpConfinedPointerV1(Some(confined)))
            })?;
            roundtrip(host, state, wldisp)?;
            state.wl_confined_pointer = None;
        }
    }

    state.wl_locked_flag = false;

    let constraints = state.wl_pointer_constraints;
    let locked = wl(host, |client| {
        pc::zwp_pointer_constraints_v1_lock_pointer(
            client,
            ZwpPointerConstraintsV1(constraints),
            WlSurface(wlsurf),
            WlPointer(wlptr),
            WlRegion(None),
            LIFETIME_ONESHOT,
        )
    })?;
    state.wl_locked_pointer = locked.0;

    wl(host, |client| {
        pc::zwp_locked_pointer_v1_add_listener(
            client,
            ZwpLockedPointerV1(locked.0),
            Some(&LOCKED_POINTER_LISTENER),
            None,
        )
    })?;

    let toplevel = host.gtk_widget_get_toplevel(widget)?;
    let (wx, wy) = host
        .gtk_widget_translate_coordinates(widget, toplevel, 0, 0)?
        .ok_or(UiError::Undefined(
            "gtk_widget_translate_coordinates left the coordinates indeterminate",
        ))?;

    let hint_x = fixed_from_sum(x, wx)?;
    let hint_y = fixed_from_sum(y, wy)?;
    wl(host, |client| {
        pc::zwp_locked_pointer_v1_set_cursor_position_hint(
            client,
            ZwpLockedPointerV1(locked.0),
            hint_x,
            hint_y,
        )
    })?;

    // Don't call wl_surface_commit; wait for GDK. The roundtrip receives the "locked" event.
    roundtrip(host, state, wldisp)?;
    // Needed on some GNOME environments to trigger the after-paint handler.
    host.gtk_widget_queue_draw(widget)?;

    Ok(state.wl_locked_flag)
}

/// `bool InfiniteDragPrepareWindow( wxWindow* aWindow )` (the Wayland build).
pub fn infinite_drag_prepare_window<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
    window: Ptr,
) -> Result<bool> {
    plain(host, TRACE_WAYLAND, "InfiniteDragPrepareWindow")?;

    let widget = host.window_get_handle(window)?;
    let disp = host.gtk_widget_get_display(widget)?;

    if is_a(host, disp, GType::GdkWaylandDisplay)? {
        infinite_drag_release_window(host, state)?;

        let seat = host.gdk_display_get_default_seat(disp)?;
        let ptrdev = host.gdk_seat_get_pointer(seat)?;
        let win = host.window_gtk_get_drawing_window(window)?;

        let wldisp = host.gdk_wayland_display_get_wl_display(disp)?;
        let wlsurf = host.gdk_wayland_window_get_wl_surface(win)?;
        let wlptr = host.gdk_wayland_device_get_wl_pointer(ptrdev)?;

        initialize_wayland(host, state, wldisp)?;

        let toplevel = host.gdk_window_get_toplevel(win)?;
        let geometry = host.gdk_window_get_geometry(toplevel)?;

        trace(host, TRACE_WAYLAND, "Confine region: %d %d %d %d", |_| {
            Ok(ints([
                geometry.x,
                geometry.y,
                geometry.width,
                geometry.height,
            ]))
        })?;

        state.wl_confinement_region = host.wl_compositor_create_region(state.wl_compositor)?;
        host.wl_region_add(
            state.wl_confinement_region,
            geometry.x,
            geometry.y,
            geometry.width,
            geometry.height,
        )?;

        // One constraint per surface, so after-paint confines once the lock is gone.
        if state.wl_locked_pointer.is_some() {
            plain(
                host,
                TRACE_WAYLAND,
                "Deferring confinement: warp lock pending",
            )?;
            return Ok(true);
        }

        confine(host, state, wlsurf, wlptr, wldisp)?;
    } else if host.wx_get_env("WAYLAND_DISPLAY")? {
        // Not working under XWayland.
        return Ok(false);
    }
    Ok(true)
}

/// `void InfiniteDragReleaseWindow()` (the Wayland build).
pub fn infinite_drag_release_window<H: WxgtkHost + ?Sized>(
    host: &mut H,
    state: &mut UiState,
) -> Result<()> {
    plain(host, TRACE_WAYLAND, "InfiniteDragReleaseWindow")?;

    if let Some(confined) = state.wl_confined_pointer {
        wl(host, |client| {
            pc::zwp_confined_pointer_v1_destroy(client, ZwpConfinedPointerV1(Some(confined)))
        })?;
        state.wl_confined_pointer = None;
    }

    if state.wl_confinement_region.is_some() {
        host.wl_region_destroy(state.wl_confinement_region)?;
        state.wl_confinement_region = None;
    }
    Ok(())
}

// ---- Native handles and external rendering ------------------------------------------------------

/// `void GetNativeWindowHandles( wxWindow* aWindow, void** aHandle, void** aDisplay, int*
/// aDisplayType )` with non-null `aHandle` and `aDisplay` (which the body always stores
/// through); `want_display_type` is whether `aDisplayType` is not null.
pub fn get_native_window_handles<H: WxgtkHost + ?Sized>(
    host: &mut H,
    window: Handle,
    want_display_type: bool,
) -> Result<NativeWindowHandles> {
    let mut out = NativeWindowHandles {
        handle: NativeHandle::Pointer(None),
        display: None,
        display_type: want_display_type.then_some(NativeDisplayType::Unknown.value()),
    };

    let Some(window) = window else {
        return Ok(out);
    };
    let gtk_widget = host.window_get_handle(window)?;
    if gtk_widget.is_none() {
        return Ok(out);
    }

    host.gtk_widget_realize(gtk_widget)?;
    let gdk_window = host.gtk_widget_get_window(gtk_widget)?;
    if gdk_window.is_none() {
        return Ok(out);
    }

    if !host.gdk_window_ensure_native(gdk_window)? {
        trace(
            host,
            TRACE_RHI,
            "GetNativeWindowHandles: gdk_window_ensure_native failed widget=%p window=%p",
            |_| {
                Ok(alloc::vec![
                    TraceArgOwned::Pointer(gtk_widget),
                    TraceArgOwned::Pointer(gdk_window),
                ])
            },
        )?;
        return Ok(out);
    }

    if !host.gdk_window_is_viewable(gdk_window)? {
        // Hide() unmaps the GDK window; mapping it anyway would put a hidden preview canvas back
        // on screen over its replacement.
        if !host.gtk_widget_get_visible(gtk_widget)? {
            trace(
                host,
                TRACE_RHI,
                "GetNativeWindowHandles: widget hidden, skipping native window map widget=%p \
                 window=%p",
                |_| {
                    Ok(alloc::vec![
                        TraceArgOwned::Pointer(gtk_widget),
                        TraceArgOwned::Pointer(gdk_window),
                    ])
                },
            )?;
            return Ok(out);
        }

        trace(
            host,
            TRACE_RHI,
            "GetNativeWindowHandles: mapping native window widget=%p window=%p mapped=%s \
             viewable=%s",
            |host| {
                // GCC 13 evaluates these arguments last to first.
                let viewable = host.gdk_window_is_viewable(gdk_window)?;
                let mapped = host.gtk_widget_get_mapped(gtk_widget)?;
                Ok(alloc::vec![
                    TraceArgOwned::Pointer(gtk_widget),
                    TraceArgOwned::Pointer(gdk_window),
                    yes_no(mapped),
                    yes_no(viewable),
                ])
            },
        )?;

        host.gdk_window_show_unraised(gdk_window)?;

        trace(
            host,
            TRACE_RHI,
            "GetNativeWindowHandles: native window map result window=%p viewable=%s",
            |host| {
                let viewable = host.gdk_window_is_viewable(gdk_window)?;
                Ok(alloc::vec![
                    TraceArgOwned::Pointer(gdk_window),
                    yes_no(viewable),
                ])
            },
        )?;
    }

    let gdk_display = host.gtk_widget_get_display(gtk_widget)?;

    // The render thread uses its own display connection and must see the window first.
    host.gdk_display_flush(gdk_display)?;

    if is_a(host, gdk_display, GType::GdkX11Display)? {
        let xid = host.gdk_x11_window_get_xid(gdk_window)?;
        out.handle = if xid == 0 {
            NativeHandle::Pointer(None)
        } else {
            NativeHandle::Xid(xid)
        };
        out.display = host.gdk_x11_display_get_xdisplay(gdk_display)?;
        if want_display_type {
            out.display_type = Some(NativeDisplayType::X11.value());
        }
        let display = out.display;
        trace(
            host,
            TRACE_RHI,
            "GetNativeWindowHandles: X11 widget=%p window=%p xid=0x%lx display=%p",
            |host| {
                let xid = host.gdk_x11_window_get_xid(gdk_window)?;
                Ok(alloc::vec![
                    TraceArgOwned::Pointer(gtk_widget),
                    TraceArgOwned::Pointer(gdk_window),
                    TraceArgOwned::Ulong(xid),
                    TraceArgOwned::Pointer(display),
                ])
            },
        )?;
        return Ok(out);
    }

    if is_a(host, gdk_display, GType::GdkWaylandDisplay)? {
        let surface = host.gdk_wayland_window_get_wl_surface(gdk_window)?;
        out.handle = NativeHandle::Pointer(surface);
        out.display = host.gdk_wayland_display_get_wl_display(gdk_display)?;
        if want_display_type {
            out.display_type = Some(NativeDisplayType::Wayland.value());
        }
        let display = out.display;
        trace(
            host,
            TRACE_RHI,
            "GetNativeWindowHandles: Wayland widget=%p window=%p surface=%p display=%p",
            |_| {
                Ok(alloc::vec![
                    TraceArgOwned::Pointer(gtk_widget),
                    TraceArgOwned::Pointer(gdk_window),
                    TraceArgOwned::Pointer(surface),
                    TraceArgOwned::Pointer(display),
                ])
            },
        )?;
    }
    Ok(out)
}

/// `void PrepareForExternalRendering( wxWindow* aWindow )`.
pub fn prepare_for_external_rendering<H: WxgtkHost + ?Sized>(
    host: &mut H,
    window: Handle,
) -> Result<()> {
    let Some(window) = window else {
        return Ok(());
    };
    let gtk_widget = host.window_get_handle(window)?;
    if gtk_widget.is_none() {
        plain(
            host,
            TRACE_RHI,
            "PrepareForExternalRendering: no GtkWidget handle",
        )?;
        return Ok(());
    }

    let realized = host.gtk_widget_get_realized(gtk_widget)?;
    trace(
        host,
        TRACE_RHI,
        "PrepareForExternalRendering: widget=%p realized=%s",
        |_| {
            Ok(alloc::vec![
                TraceArgOwned::Pointer(gtk_widget),
                yes_no(realized)
            ])
        },
    )?;

    // Not realized here: before layout that creates a 1x1 X11 window and poisons Vulkan's
    // surface capabilities, so GetNativeWindowHandles() realizes it on the first paint.

    // GTK3's cairo backing surface would otherwise blit over the GPU output after every draw.
    host.gtk_widget_set_double_buffered(gtk_widget, false)?;
    // Otherwise GTK clears to the GDK background before every draw and flashes black.
    host.gtk_widget_set_app_paintable(gtk_widget, true)?;

    plain(
        host,
        TRACE_RHI,
        "PrepareForExternalRendering: double-buffering disabled, app-paintable enabled",
    )?;

    // Keep areas not yet presented from showing the GTK theme; this needs a realized widget.
    if realized {
        let gdk_window = host.gtk_widget_get_window(gtk_widget)?;
        if gdk_window.is_some() {
            let default = host.gdk_display_get_default()?;
            if is_a(host, default, GType::GdkX11Display)? {
                // The X server repaints exposed regions with the BackgroundPixmap before the
                // client presents; None leaves the previous frame in place.
                let default = host.gdk_display_get_default()?;
                let x_display = host.gdk_x11_display_get_xdisplay(default)?;
                let x_window = host.gdk_x11_window_get_xid(gdk_window)?;
                host.x_set_window_background_pixmap(x_display, x_window, 0)?;
                plain(
                    host,
                    TRACE_RHI,
                    "PrepareForExternalRendering: X11 BackgroundPixmap set to None",
                )?;
            } else {
                let black = GdkRgba {
                    red: 0.0,
                    green: 0.0,
                    blue: 0.0,
                    alpha: 1.0,
                };
                host.gdk_window_set_background_rgba(gdk_window, &black)?;
                plain(
                    host,
                    TRACE_RHI,
                    "PrepareForExternalRendering: GDK background set to black",
                )?;
            }
        } else {
            plain(host, TRACE_RHI, "PrepareForExternalRendering: no GdkWindow")?;
        }
    }

    // Children shown earlier have been painting into the window the GPU now presents to.
    for child in host.window_get_children(window)? {
        keep_above_external_rendering(host, Some(child))?;
    }
    Ok(())
}

/// `void KeepAboveExternalRendering( wxWindow* aChild )`.
pub fn keep_above_external_rendering<H: WxgtkHost + ?Sized>(
    host: &mut H,
    child: Handle,
) -> Result<()> {
    let Some(child) = child else {
        return Ok(());
    };
    if host.window_get_parent(child)?.is_none() {
        return Ok(());
    }

    let child_widget = host.window_get_handle(child)?;
    let parent = non_null(host.window_get_parent(child)?, "null aChild parent")?;
    let parent_widget = host.window_get_handle(parent)?;

    if child_widget.is_none() || parent_widget.is_none() {
        return Ok(());
    }
    let display = host.gtk_widget_get_display(child_widget)?;
    if !is_a(host, display, GType::GdkX11Display)? {
        return Ok(());
    }

    // PrepareForExternalRendering() is what turns double buffering off.
    let external = !host.gtk_widget_get_double_buffered(parent_widget)?;
    if !external {
        return Ok(());
    }

    let window = host.gtk_widget_get_window(child_widget)?;
    // A widget without a window of its own reports its parent's.
    if window.is_none() || window == host.gtk_widget_get_window(parent_widget)? {
        return Ok(());
    }

    if !host.gdk_window_ensure_native(window)? {
        plain(
            host,
            TRACE_RHI,
            "KeepAboveExternalRendering: gdk_window_ensure_native failed",
        )?;
    }
    Ok(())
}

/// `static void rebindRealizedWindow( GtkWidget*, wxWindow* aWindow )`.
pub fn rebind_realized_window<H: WxgtkHost + ?Sized>(host: &mut H, window: Ptr) -> Result<()> {
    host.window_gtk_handle_realized(window)
}

/// `void RebindOnRealize( wxWindow* aWindow )` (X11, wx before 3.3.3).
pub fn rebind_on_realize<H: WxgtkHost + ?Sized>(host: &mut H, window: Ptr) -> Result<()> {
    let widget = host.window_get_connect_widget(window)?;

    // Only X11 binds a surface to the native window.
    if widget.is_none() {
        return Ok(());
    }
    let display = host.gtk_widget_get_display(widget)?;
    if !is_a(host, display, GType::GdkX11Display)? {
        return Ok(());
    }

    let realize = host.g_signal_lookup(b"realize", GType::GtkWidget)?;

    // wx connects its own handler, keyed on the window, when the widget was unrealized.
    if host.g_signal_handler_find(&SignalMatch {
        instance: widget,
        mask: G_SIGNAL_MATCH_ID | G_SIGNAL_MATCH_DATA,
        signal_id: realize,
        detail: 0,
        closure: None,
        func: None,
        data: Some(window),
    })? != 0
    {
        return Ok(());
    }

    host.g_signal_connect_data(
        widget,
        b"realize",
        Handler::RebindRealizedWindow,
        Some(window),
        None,
        0,
    )?;
    Ok(())
}
