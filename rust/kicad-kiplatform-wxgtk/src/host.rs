// SPDX-License-Identifier: GPL-3.0-or-later
//! The typed host boundary of `ui.cpp`, `touchpad.cpp` and `webview.cpp`: every GTK, GDK, GLib,
//! X11, libwayland-client, `dlsym`/WebKitGTK and wxWidgets call the pinned bodies make.
//!
//! Each method is one C call, one wx member call or one wx free function, with its C arguments:
//! a pointer is a [`Handle`] (`None` is null), a `const char*` is the bytes before its NUL, and an
//! out-parameter is part of the return value. A data member the bodies read (`m_widget`,
//! `m_imContext`) is a method too, which a recording host does not record. What the call does is
//! the host's: the portable bodies make the calls in the reference order with the reference
//! arguments and port everything around them. Header macros that expand to calls in the bodies
//! (`g_signal_connect`, `G_TYPE_CHECK_INSTANCE_TYPE`, `GDK_WINDOW_XID`, ...) are ported in
//! [`crate::ui`] as their expansion.

use alloc::string::String;
use alloc::vec::Vec;

use kicad_kiplatform::ui::{WxPoint, WxSize};
use kicad_map_helpers::WxString;

use crate::pointer_constraints::{Argument, InterfaceSymbol, WaylandError};

/// A non-null pointer the host handed out or the caller supplied: a GTK/GDK/GLib/X11/Wayland
/// object, a wx object, or a function pointer `dlsym` returned. Portable code only passes it on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ptr(pub u64);

/// A pointer that may be null.
pub type Handle = Option<Ptr>;

/// Why a body did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiError {
    /// A call into code no accepted unit implements (`// UNPORTED(<unit>): <symbol>`).
    Unported {
        /// The C++ symbol.
        upstream: &'static str,
        /// The unit that owns it.
        unit: &'static str,
    },
    /// The reference evaluation is undefined here (a null or dangling pointer dereferenced, a
    /// signed overflow, an indeterminate value read); the port refuses instead of choosing.
    Undefined(&'static str),
    /// The host could not answer a call (a scripted host without a reply, or a call the real
    /// library would crash in). A native host reports its own failures here.
    Host(String),
    /// A refused allocation (`std::bad_alloc`).
    Alloc,
}

impl From<WaylandError> for UiError {
    fn from(error: WaylandError) -> Self {
        match error {
            WaylandError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}

/// Shorthand for this module's results.
pub type Result<T> = core::result::Result<T, UiError>;

/// A `wxColour` value: the channels `Red()`, `Green()`, `Blue()` and `Alpha()` return.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Colour {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

/// `GdkRGBA`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GdkRgba {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}

/// A `wxRect` or `GdkRectangle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// A `GdkEvent*` the host returned or emitted, with the `GdkEventKey` members the bodies read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GdkEventKey {
    /// The pointer, as passed to `gdk_event_free` and `gdk_event_get_keyval`.
    pub ptr: Ptr,
    /// `event->type`.
    pub event_type: i32,
    /// `event->key.keyval`.
    pub keyval: u32,
    /// `event->key.state`.
    pub state: u32,
}

/// A NUL-terminated C string the host owns: its address and the bytes before the NUL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CStrRef {
    pub ptr: Ptr,
    pub bytes: Vec<u8>,
}

/// The boxed `GdkRGBA*` `gtk_style_context_get` stores.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RgbaRef {
    pub ptr: Ptr,
    pub rgba: GdkRgba,
}

/// The `GList*` `gtk_cell_layout_get_cells` returns: its head and the head's `data`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellList {
    pub ptr: Ptr,
    pub data: Handle,
}

/// The GTypes of the `G_TYPE_CHECK_INSTANCE_*` macros and type arguments the bodies use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GType {
    /// `G_TYPE_NONE`.
    None,
    GtkWindow,
    GtkWidget,
    GtkMenuItem,
    GtkBin,
    GtkCellView,
    GtkCellLayout,
    GtkComboBox,
    GtkAccessible,
    GtkMenu,
    GtkContainer,
    GtkScrolledWindow,
    GtkMenuShell,
    GtkFileChooser,
    GtkTreeViewColumn,
    GtkTreeView,
    GdkX11Window,
    GdkX11Display,
    GdkWaylandDisplay,
    GdkWaylandWindow,
}

impl GType {
    /// The type's name (`G_TYPE_NONE` for the fundamental none type).
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "G_TYPE_NONE",
            Self::GtkWindow => "GtkWindow",
            Self::GtkWidget => "GtkWidget",
            Self::GtkMenuItem => "GtkMenuItem",
            Self::GtkBin => "GtkBin",
            Self::GtkCellView => "GtkCellView",
            Self::GtkCellLayout => "GtkCellLayout",
            Self::GtkComboBox => "GtkComboBox",
            Self::GtkAccessible => "GtkAccessible",
            Self::GtkMenu => "GtkMenu",
            Self::GtkContainer => "GtkContainer",
            Self::GtkScrolledWindow => "GtkScrolledWindow",
            Self::GtkMenuShell => "GtkMenuShell",
            Self::GtkFileChooser => "GtkFileChooser",
            Self::GtkTreeViewColumn => "GtkTreeViewColumn",
            Self::GtkTreeView => "GtkTreeView",
            Self::GdkX11Window => "GdkX11Window",
            Self::GdkX11Display => "GdkX11Display",
            Self::GdkWaylandDisplay => "GdkWaylandDisplay",
            Self::GdkWaylandWindow => "GdkWaylandWindow",
        }
    }
}

/// A function KiCad passes to GLib, GTK or libwayland-client as a callback: the file-static
/// functions of `ui.cpp`, `CANVAS_OVERLAY::onCanvasMap`, and GLib's `g_free`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Handler {
    SetWindowClassHint,
    OnChoicePopupEvent,
    OnChoicePopupHidden,
    OnFrameClockAfterPaint,
    RebindRealizedWindow,
    OnCanvasMap,
    DisableAreaApplyAttributesCb,
    /// `g_free`, the destroy notifier of the WM-class object data.
    GFree,
    HandleGlobal,
    HandleGlobalRemove,
    ConfinedHandler,
    UnconfinedHandler,
    LockedHandler,
    UnlockedHandler,
}

impl Handler {
    /// The function's name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::SetWindowClassHint => "setWindowClassHint",
            Self::OnChoicePopupEvent => "onChoicePopupEvent",
            Self::OnChoicePopupHidden => "onChoicePopupHidden",
            Self::OnFrameClockAfterPaint => "on_frame_clock_after_paint",
            Self::RebindRealizedWindow => "rebindRealizedWindow",
            Self::OnCanvasMap => "CANVAS_OVERLAY::onCanvasMap",
            Self::DisableAreaApplyAttributesCb => "disable_area_apply_attributes_cb",
            Self::GFree => "g_free",
            Self::HandleGlobal => "handle_global",
            Self::HandleGlobalRemove => "handle_global_remove",
            Self::ConfinedHandler => "confined_handler",
            Self::UnconfinedHandler => "unconfined_handler",
            Self::LockedHandler => "locked_handler",
            Self::UnlockedHandler => "unlocked_handler",
        }
    }
}

/// A `CANVAS_OVERLAY` member function KiCad hands to wx (`Bind`, `CallAfter`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// `&CANVAS_OVERLAY::onCanvasSize`.
    OnCanvasSize,
    /// `&CANVAS_OVERLAY::remap`.
    Remap,
}

impl Method {
    /// The member's name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::OnCanvasSize => "CANVAS_OVERLAY::onCanvasSize",
            Self::Remap => "CANVAS_OVERLAY::remap",
        }
    }
}

/// The arguments of a `g_signal_handler*_matched` or `g_signal_handler_find` call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignalMatch {
    pub instance: Handle,
    /// `GSignalMatchType`.
    pub mask: i32,
    pub signal_id: u32,
    pub detail: u32,
    pub closure: Handle,
    pub func: Option<Handler>,
    pub data: Handle,
}

/// One raw `wxLogTrace` argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceArg<'a> {
    Int(i32),
    Uint(u32),
    Ulong(u64),
    /// A `const char*`: the bytes before its NUL.
    Str(&'a [u8]),
    /// A `void*`.
    Pointer(Handle),
}

/// The `const struct wl_interface*` arguments of `wl_registry_bind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindInterface {
    /// `&wl_compositor_interface` (libwayland-client).
    WlCompositor,
    /// `&zwp_pointer_constraints_v1_interface`.
    ZwpPointerConstraintsV1,
}

impl BindInterface {
    /// The C symbol.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::WlCompositor => "wl_compositor_interface",
            Self::ZwpPointerConstraintsV1 => "zwp_pointer_constraints_v1_interface",
        }
    }
}

/// An event libwayland-client dispatches to a listener KiCad registered, during
/// `wl_display_roundtrip`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WlEvent {
    /// `wl_registry_listener::global`.
    Global {
        data: Handle,
        registry: Ptr,
        name: u32,
        /// `interface`, the bytes before its NUL.
        interface: Vec<u8>,
        version: u32,
    },
    /// `wl_registry_listener::global_remove`.
    GlobalRemove {
        data: Handle,
        registry: Ptr,
        name: u32,
    },
    /// A one-argument slot of a pointer-constraints listener (`locked`, `unlocked`,
    /// `confined`, `unconfined`) with its `data` and the proxy.
    Slot {
        handler: Handler,
        data: Handle,
        proxy: Ptr,
    },
}

/// The listener `wl_registry_add_listener` registers (`&registry_listener`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegistryListener {
    pub global: Handler,
    pub global_remove: Handler,
}

/// A callback the host calls back into during a call (`gtk_container_foreach`'s callback for
/// each child, the listeners `wl_display_roundtrip` dispatches to).
pub type Each<'a, H, T> = dyn FnMut(&mut H, T) -> Result<()> + 'a;

/// Every effect of the pinned bodies. A native host makes the real calls; the shim's scripted
/// host and the C++ oracle's recorders answer them from a case script.
pub trait WxgtkHost {
    // ---- wxWidgets free functions and static members --------------------------------------

    /// `wxSystemSettings::GetColour( index )` (`wxSystemColour`).
    fn wx_system_settings_get_colour(&mut self, index: i32) -> Result<Colour>;
    /// `wxSystemSettings::GetMetric( index, win )` (`wxSystemMetric`).
    fn wx_system_settings_get_metric(&mut self, index: i32, window: Handle) -> Result<i32>;
    /// `wxColour( const GdkRGBA& )`.
    fn wx_colour_from_gdk_rgba(&mut self, rgba: &GdkRgba) -> Result<Colour>;
    /// `wxGetMousePosition()`.
    fn wx_get_mouse_position(&mut self) -> Result<WxPoint>;
    /// `wxGetEnv( var, nullptr )`: whether the variable is set.
    fn wx_get_env(&mut self, var: &str) -> Result<bool>;
    /// `wxLog::IsLevelEnabled( wxLOG_Trace, component )`: whether `wxLogTrace` evaluates its
    /// arguments and logs.
    fn wx_log_trace_enabled(&mut self) -> Result<bool>;
    /// `wxLogTrace( mask, format, args... )` with the raw arguments (wx formats them and delivers
    /// the message if the mask is enabled).
    fn wx_log_trace(&mut self, mask: &str, format: &str, args: &[TraceArg<'_>]) -> Result<()>;
    /// `wxString::utf8_str()`: every unit converted (embedded NULs included), or the empty buffer
    /// when the conversion fails.
    fn wx_utf8_str(&mut self, text: &WxString) -> Result<Vec<u8>>;
    /// `wxDisplay::GetFromWindow( window )`.
    fn wx_display_get_from_window(&mut self, window: Ptr) -> Result<i32>;
    /// `wxDisplay( unsigned int n )`.
    fn wx_display_new(&mut self, index: u32) -> Result<()>;
    /// `wxDisplay( n ).GetClientArea()`.
    fn wx_display_get_client_area(&mut self, index: u32) -> Result<Rect>;

    // ---- wx object members --------------------------------------------------------------------

    /// `window->GetHandle()`.
    fn window_get_handle(&mut self, window: Ptr) -> Result<Handle>;
    /// `window->m_widget` (a data member read, not a call).
    fn window_widget(&mut self, window: Ptr) -> Result<Handle>;
    /// `window->m_imContext` (a data member read).
    fn window_im_context(&mut self, window: Ptr) -> Result<Handle>;
    /// `window->IsTopLevel()`.
    fn window_is_top_level(&mut self, window: Ptr) -> Result<bool>;
    /// `window->GetParent()`.
    fn window_get_parent(&mut self, window: Ptr) -> Result<Handle>;
    /// `window->IsShown()`.
    fn window_is_shown(&mut self, window: Ptr) -> Result<bool>;
    /// `window->GetPosition()`.
    fn window_get_position(&mut self, window: Ptr) -> Result<WxPoint>;
    /// `window->GetSize()`.
    fn window_get_size(&mut self, window: Ptr) -> Result<WxSize>;
    /// `window->ClientToScreen( point )`.
    fn window_client_to_screen(&mut self, window: Ptr, point: WxPoint) -> Result<WxPoint>;
    /// `window->WarpPointer( x, y )`.
    fn window_warp_pointer(&mut self, window: Ptr, x: i32, y: i32) -> Result<()>;
    /// `window->SetFocus()`.
    fn window_set_focus(&mut self, window: Ptr) -> Result<()>;
    /// `window->GTKGetDrawingWindow()`.
    fn window_gtk_get_drawing_window(&mut self, window: Ptr) -> Result<Handle>;
    /// `window->GetConnectWidget()`.
    fn window_get_connect_widget(&mut self, window: Ptr) -> Result<Handle>;
    /// `window->GTKHandleRealized()`.
    fn window_gtk_handle_realized(&mut self, window: Ptr) -> Result<()>;
    /// `window->GetChildren()`, in list order.
    fn window_get_children(&mut self, window: Ptr) -> Result<Vec<Ptr>>;
    /// `window->Move( point )`.
    fn window_move(&mut self, window: Ptr, point: WxPoint) -> Result<()>;
    /// `column->GetGtkHandle()` (`wxDataViewColumn`).
    fn data_view_column_get_gtk_handle(&mut self, column: Ptr) -> Result<Handle>;
    /// `column->GetWidth()`.
    fn data_view_column_get_width(&mut self, column: Ptr) -> Result<i32>;
    /// `ctrl->GtkGetTreeView()` (`wxDataViewCtrl`).
    fn data_view_ctrl_gtk_get_tree_view(&mut self, ctrl: Ptr) -> Result<Handle>;
    /// `webView->GetNativeBackend()` (`wxWebView`).
    fn web_view_get_native_backend(&mut self, web_view: Ptr) -> Result<Handle>;
    /// `window->Bind( wxEVT_SIZE, method, handler )`.
    fn evt_handler_bind_size(&mut self, window: Ptr, method: Method, handler: Ptr) -> Result<()>;
    /// `window->Unbind( wxEVT_SIZE, method, handler )`.
    fn evt_handler_unbind_size(
        &mut self,
        window: Ptr,
        method: Method,
        handler: Ptr,
    ) -> Result<bool>;
    /// `window->CallAfter( method )`.
    fn evt_handler_call_after(&mut self, window: Ptr, method: Method) -> Result<()>;
    /// `wxPopupWindow( parent )`, the base-class constructor: the new object.
    fn popup_window_new(&mut self, parent: Handle) -> Result<Ptr>;
    /// `wxPopupWindow::~wxPopupWindow()`.
    fn popup_window_drop(&mut self, window: Ptr) -> Result<()>;
    /// `wxPopupWindow::Show( show )`.
    fn popup_window_show(&mut self, window: Ptr, show: bool) -> Result<bool>;

    // ---- GLib / GObject -----------------------------------------------------------------------

    /// `g_type_check_instance_is_a( instance, type )`.
    fn g_type_check_instance_is_a(&mut self, instance: Ptr, ty: GType) -> Result<bool>;
    /// `g_object_get_data( object, key )`.
    fn g_object_get_data(&mut self, object: Handle, key: &[u8]) -> Result<Option<CStrRef>>;
    /// `g_object_set_data_full( object, key, data, destroy )`.
    fn g_object_set_data_full(
        &mut self,
        object: Handle,
        key: &[u8],
        data: Handle,
        destroy: Option<Handler>,
    ) -> Result<()>;
    /// `g_strdup( text )`.
    fn g_strdup(&mut self, text: Option<&[u8]>) -> Result<Handle>;
    /// `g_signal_connect_data( instance, signal, handler, data, destroy, flags )`.
    fn g_signal_connect_data(
        &mut self,
        instance: Handle,
        signal: &[u8],
        handler: Handler,
        data: Handle,
        destroy: Option<Handler>,
        flags: i32,
    ) -> Result<u64>;
    /// `g_signal_handlers_disconnect_matched( ... )`.
    fn g_signal_handlers_disconnect_matched(&mut self, matched: &SignalMatch) -> Result<u32>;
    /// `g_signal_handlers_block_matched( ... )`.
    fn g_signal_handlers_block_matched(&mut self, matched: &SignalMatch) -> Result<u32>;
    /// `g_signal_handler_disconnect( instance, id )`.
    fn g_signal_handler_disconnect(&mut self, instance: Handle, id: u64) -> Result<()>;
    /// `g_signal_handler_find( ... )`.
    fn g_signal_handler_find(&mut self, matched: &SignalMatch) -> Result<u64>;
    /// `g_signal_lookup( name, type )`.
    fn g_signal_lookup(&mut self, name: &[u8], ty: GType) -> Result<u32>;
    /// `g_object_unref( object )`.
    fn g_object_unref(&mut self, object: Handle) -> Result<()>;
    /// `g_object_ref( object )` (KiCad ignores the result).
    fn g_object_ref(&mut self, object: Handle) -> Result<()>;
    /// `g_object_get( object, property, &value, NULL )` for one `gboolean`: the stored value,
    /// or `None` when GLib leaves the location unchanged.
    fn g_object_get_gboolean(&mut self, object: Handle, property: &[u8]) -> Result<Option<i32>>;
    /// `g_object_set( object, property, value, NULL )` for one enum value.
    fn g_object_set_enum(&mut self, object: Handle, property: &[u8], value: i32) -> Result<()>;
    /// `g_list_free( list )`.
    fn g_list_free(&mut self, list: Handle) -> Result<()>;

    // ---- GTK ------------------------------------------------------------------------------------

    fn gtk_widget_path_new(&mut self) -> Result<Handle>;
    fn gtk_style_context_new(&mut self) -> Result<Handle>;
    /// `gtk_widget_path_append_type( path, type )` (KiCad ignores the position returned).
    fn gtk_widget_path_append_type(&mut self, path: Handle, ty: GType) -> Result<()>;
    fn gtk_widget_path_iter_set_object_name(
        &mut self,
        path: Handle,
        pos: i32,
        name: &[u8],
    ) -> Result<()>;
    fn gtk_widget_path_iter_add_class(&mut self, path: Handle, pos: i32, name: &[u8])
        -> Result<()>;
    fn gtk_style_context_set_path(&mut self, context: Handle, path: Handle) -> Result<()>;
    fn gtk_style_context_set_state(&mut self, context: Handle, flags: i32) -> Result<()>;
    /// `gtk_style_context_get( context, state, property, &rgba, NULL )` for one `GdkRGBA*`
    /// property: the boxed copy stored (`None` when GTK stores null).
    fn gtk_style_context_get_rgba(
        &mut self,
        context: Handle,
        state: i32,
        property: &[u8],
    ) -> Result<Option<RgbaRef>>;
    fn gdk_rgba_free(&mut self, rgba: Handle) -> Result<()>;
    fn gtk_widget_path_free(&mut self, path: Handle) -> Result<()>;
    fn gtk_window_set_type_hint(&mut self, window: Handle, hint: i32) -> Result<()>;
    fn gtk_widget_get_mapped(&mut self, widget: Handle) -> Result<bool>;
    fn gtk_window_present(&mut self, window: Handle) -> Result<()>;
    fn gtk_window_is_active(&mut self, window: Handle) -> Result<bool>;
    fn gtk_window_set_gravity(&mut self, window: Handle, gravity: i32) -> Result<()>;
    fn gtk_window_get_gravity(&mut self, window: Handle) -> Result<i32>;
    fn gtk_widget_get_window(&mut self, widget: Handle) -> Result<Handle>;
    fn gtk_widget_get_realized(&mut self, widget: Handle) -> Result<bool>;
    /// `gtk_check_version( major, minor, micro ) == nullptr`.
    fn gtk_check_version(&mut self, major: u32, minor: u32, micro: u32) -> Result<bool>;
    fn gtk_bin_get_child(&mut self, bin: Handle) -> Result<Handle>;
    fn gtk_cell_layout_get_area(&mut self, cell_layout: Handle) -> Result<Handle>;
    fn gtk_combo_box_get_popup_accessible(&mut self, combo_box: Handle) -> Result<Handle>;
    fn gtk_accessible_get_widget(&mut self, accessible: Handle) -> Result<Handle>;
    /// `gtk_container_foreach( container, callback, data )`: GTK calls `each` for every child.
    fn gtk_container_foreach(
        &mut self,
        container: Handle,
        callback: Handler,
        data: Handle,
        each: &mut Each<'_, Self, Ptr>,
    ) -> Result<()>;
    fn gtk_cell_layout_get_cells(&mut self, cell_layout: Handle) -> Result<Option<CellList>>;
    fn gtk_widget_get_scale_factor(&mut self, widget: Handle) -> Result<i32>;
    fn gtk_scrolled_window_set_overlay_scrolling(
        &mut self,
        window: Handle,
        overlay: bool,
    ) -> Result<()>;
    fn gtk_settings_get_default(&mut self) -> Result<Handle>;
    fn gtk_menu_shell_get_selected_item(&mut self, menu_shell: Handle) -> Result<Handle>;
    fn gtk_menu_shell_activate_item(
        &mut self,
        menu_shell: Handle,
        menu_item: Handle,
        force_deactivate: bool,
    ) -> Result<()>;
    fn gtk_grab_get_current(&mut self) -> Result<Handle>;
    fn gtk_menu_get_attach_widget(&mut self, menu: Handle) -> Result<Handle>;
    fn gtk_get_current_event(&mut self) -> Result<Option<GdkEventKey>>;
    fn gtk_widget_get_display(&mut self, widget: Handle) -> Result<Handle>;
    fn gtk_im_context_focus_out(&mut self, context: Handle) -> Result<()>;
    fn gtk_file_chooser_set_local_only(&mut self, chooser: Handle, local_only: bool) -> Result<()>;
    fn gtk_tree_view_column_get_fixed_width(&mut self, column: Handle) -> Result<i32>;
    fn gtk_tree_view_get_model(&mut self, tree_view: Handle) -> Result<Handle>;
    fn gtk_tree_view_get_column(&mut self, tree_view: Handle, n: i32) -> Result<Handle>;
    fn gtk_widget_queue_resize(&mut self, widget: Handle) -> Result<()>;
    /// `gtk_tree_view_scroll_to_cell( view, path, column, use_align, row_align, col_align )`.
    fn gtk_tree_view_scroll_to_cell(
        &mut self,
        tree_view: Handle,
        path: Handle,
        column: Handle,
        use_align: bool,
        row_align: f32,
        col_align: f32,
    ) -> Result<()>;
    /// `gtk_widget_translate_coordinates( src, dest, x, y, &dx, &dy )`: the coordinates stored,
    /// or `None` when GTK returns FALSE without storing them.
    fn gtk_widget_translate_coordinates(
        &mut self,
        src_widget: Handle,
        dest_widget: Handle,
        src_x: i32,
        src_y: i32,
    ) -> Result<Option<(i32, i32)>>;
    fn gtk_widget_get_toplevel(&mut self, widget: Handle) -> Result<Handle>;
    fn gtk_widget_queue_draw(&mut self, widget: Handle) -> Result<()>;
    fn gtk_widget_realize(&mut self, widget: Handle) -> Result<()>;
    fn gtk_widget_get_visible(&mut self, widget: Handle) -> Result<bool>;
    fn gtk_widget_set_double_buffered(
        &mut self,
        widget: Handle,
        double_buffered: bool,
    ) -> Result<()>;
    fn gtk_widget_set_app_paintable(&mut self, widget: Handle, app_paintable: bool) -> Result<()>;
    fn gtk_widget_get_double_buffered(&mut self, widget: Handle) -> Result<bool>;

    // ---- GDK ------------------------------------------------------------------------------------

    fn gdk_display_get_default(&mut self) -> Result<Handle>;
    /// `gdk_window_get_origin( window, &x, &y )` (KiCad ignores the value returned).
    fn gdk_window_get_origin(&mut self, window: Handle) -> Result<(i32, i32)>;
    fn gdk_window_get_frame_extents(&mut self, window: Handle) -> Result<Rect>;
    fn gdk_x11_window_get_xid(&mut self, window: Handle) -> Result<u64>;
    fn gdk_x11_display_get_xdisplay(&mut self, display: Handle) -> Result<Handle>;
    fn gdk_window_get_display(&mut self, window: Handle) -> Result<Handle>;
    fn gdk_wayland_window_set_application_id(&mut self, window: Handle, id: &[u8]) -> Result<()>;
    fn gdk_display_get_monitor_at_window(
        &mut self,
        display: Handle,
        window: Handle,
    ) -> Result<Handle>;
    fn gdk_monitor_get_refresh_rate(&mut self, monitor: Handle) -> Result<i32>;
    /// `gdk_event_get_keyval( event, &keyval )`: the key value stored, or `None` when it returns
    /// FALSE.
    fn gdk_event_get_keyval(&mut self, event: Ptr) -> Result<Option<u32>>;
    fn gdk_event_free(&mut self, event: Handle) -> Result<()>;
    fn gdk_display_get_default_seat(&mut self, display: Handle) -> Result<Handle>;
    fn gdk_seat_get_pointer(&mut self, seat: Handle) -> Result<Handle>;
    /// `gdk_device_get_window_at_position( device, nullptr, nullptr )`.
    fn gdk_device_get_window_at_position(&mut self, device: Handle) -> Result<Handle>;
    fn gdk_cursor_new_for_display(&mut self, display: Handle, cursor_type: i32) -> Result<Handle>;
    fn gdk_window_get_cursor(&mut self, window: Handle) -> Result<Handle>;
    fn gdk_window_set_cursor(&mut self, window: Handle, cursor: Handle) -> Result<()>;
    fn gdk_wayland_display_get_wl_display(&mut self, display: Handle) -> Result<Handle>;
    fn gdk_wayland_window_get_wl_surface(&mut self, window: Handle) -> Result<Handle>;
    fn gdk_wayland_device_get_wl_pointer(&mut self, device: Handle) -> Result<Handle>;
    fn gdk_window_get_frame_clock(&mut self, window: Handle) -> Result<Handle>;
    /// `gdk_window_get_geometry( window, &x, &y, &width, &height )`.
    fn gdk_window_get_geometry(&mut self, window: Handle) -> Result<Rect>;
    fn gdk_window_get_toplevel(&mut self, window: Handle) -> Result<Handle>;
    fn gdk_window_ensure_native(&mut self, window: Handle) -> Result<bool>;
    fn gdk_window_is_viewable(&mut self, window: Handle) -> Result<bool>;
    fn gdk_window_show_unraised(&mut self, window: Handle) -> Result<()>;
    fn gdk_display_flush(&mut self, display: Handle) -> Result<()>;
    fn gdk_window_set_background_rgba(&mut self, window: Handle, rgba: &GdkRgba) -> Result<()>;

    // ---- X11 --------------------------------------------------------------------------------------

    fn x_alloc_class_hint(&mut self) -> Result<Handle>;
    /// `XSetClassHint( display, window, hints )` with the hint's `res_name` and `res_class`.
    fn x_set_class_hint(
        &mut self,
        display: Handle,
        window: u64,
        hints: Ptr,
        res_name: &[u8],
        res_class: &[u8],
    ) -> Result<()>;
    fn x_free(&mut self, data: Handle) -> Result<()>;
    fn x_set_window_background_pixmap(
        &mut self,
        display: Handle,
        window: u64,
        pixmap: u64,
    ) -> Result<()>;

    // ---- dlfcn and WebKitGTK through the pointers dlsym returns ---------------------------------

    /// `dlsym( RTLD_DEFAULT, symbol )`.
    fn dlsym_default(&mut self, symbol: &[u8]) -> Result<Handle>;
    /// `get_context( webView )`, through the pointer `dlsym` returned.
    fn webkit_web_view_get_context(&mut self, function: Ptr, web_view: Ptr) -> Result<Handle>;
    /// `get_data_manager( context )`.
    fn webkit_web_context_get_website_data_manager(
        &mut self,
        function: Ptr,
        context: Ptr,
    ) -> Result<Handle>;
    /// `clear_data( manager, types, timespan, nullptr, nullptr, nullptr )`.
    fn webkit_website_data_manager_clear(
        &mut self,
        function: Ptr,
        manager: Ptr,
        types: i32,
        timespan: i64,
    ) -> Result<()>;

    // ---- libwayland-client --------------------------------------------------------------------

    /// `wl_display_roundtrip( display )`: libwayland-client dispatches the events that arrive to
    /// the listeners KiCad registered, through `dispatch`.
    fn wl_display_roundtrip(
        &mut self,
        display: Handle,
        dispatch: &mut Each<'_, Self, WlEvent>,
    ) -> Result<i32>;
    /// `wl_display_get_registry( display )` (wayland-client-protocol.h).
    fn wl_display_get_registry(&mut self, display: Handle) -> Result<Handle>;
    /// `wl_registry_add_listener( registry, listener, data )`.
    fn wl_registry_add_listener(
        &mut self,
        registry: Handle,
        listener: Option<&RegistryListener>,
        data: Handle,
    ) -> Result<i32>;
    /// `wl_registry_bind( registry, name, interface, version )`.
    fn wl_registry_bind(
        &mut self,
        registry: Handle,
        name: u32,
        interface: BindInterface,
        version: u32,
    ) -> Result<Handle>;
    fn wl_compositor_create_region(&mut self, compositor: Handle) -> Result<Handle>;
    fn wl_region_add(
        &mut self,
        region: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> Result<()>;
    fn wl_region_destroy(&mut self, region: Handle) -> Result<()>;
    /// `wl_proxy_set_user_data`, for the pointer-constraints wrappers.
    fn wl_proxy_set_user_data(&mut self, proxy: Handle, data: Handle) -> Result<()>;
    /// `wl_proxy_get_user_data`.
    fn wl_proxy_get_user_data(&mut self, proxy: Handle) -> Result<Handle>;
    /// `wl_proxy_get_version`.
    fn wl_proxy_get_version(&mut self, proxy: Handle) -> Result<u32>;
    /// `wl_proxy_marshal_flags( proxy, opcode, interface, version, flags, ... )`.
    fn wl_proxy_marshal_flags(
        &mut self,
        proxy: Handle,
        opcode: u32,
        interface: Option<InterfaceSymbol>,
        version: u32,
        flags: u32,
        args: &[Argument<Handle>],
    ) -> Result<Handle>;
    /// `wl_proxy_add_listener( proxy, implementation, data )`.
    fn wl_proxy_add_listener(
        &mut self,
        proxy: Handle,
        implementation: Option<&[Handler]>,
        data: Handle,
    ) -> Result<i32>;
}
