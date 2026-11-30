// SPDX-License-Identifier: GPL-3.0-or-later
// Unit libs.kiplatform.port.wxgtk.application.ui.p001: the pinned libs/kiplatform/port/wxgtk
// touchpad.cpp, ui.cpp and webview.cpp, compiled unchanged in this translation unit by inclusion.
//
// KiCad's code calls GTK, GDK, GLib, X11, libwayland-client, WebKitGTK (through dlsym) and
// wxWidgets. None of that may run here (there is no display, and the toolkit's behaviour is not
// KiCad's), so every such call is bound to a recorder: each records its arguments and answers
// from the case's host script. Every header those files include is included first, unchanged;
// then the names their bodies use are renamed by macros, so only the three pinned bodies (and
// the macros of the system headers they expand, such as G_TYPE_CHECK_INSTANCE_TYPE) see the
// recorders:
//
// - C functions (gtk_*, gdk_*, g_*, X*, wl_*, dlsym) are renamed to recorders with the same
//   signature. The five libwayland-client functions the pinned
//   wayland-pointer-constraints-unstable-v1.h wrappers call are renamed before that header and
//   libwayland's are included, so those genuine wrappers (unit
//   libs.kiplatform.port.wxgtk.application.pure.p001) run and call recorders.
// - The wx classes the bodies use (wxWindow, wxWindowGTK, wxChoice, wxDialog, wxNonOwnedWindow,
//   wxTopLevelWindow, wxDataViewColumn, wxDataViewCtrl, wxWebView, wxPopupWindow, wxDisplay,
//   wxSystemSettings) are renamed to recorder classes with the members the bodies call, so no
//   wx window, which needs a display, is created. wxGetEnv, wxGetMousePosition and the
//   wxColour( const GdkRGBA& ) conversion are recorders; wxLogTrace keeps its shape (a
//   log-level test, then a logger call with the same argument list) and records its raw
//   arguments. wxColour, wxPoint, wxSize, wxRect, wxString, wxKeyEvent and wxSizeEvent remain the
//   genuine wx 3.2 value types.
// - GLib's instance type check keeps its null test and records g_type_check_instance_is_a for a
//   non-null instance (folding GLib's class-pointer fast path, which gives the same answer); its
//   cast check, which returns its argument, is the identity. Each *_get_type() returns a fixed
//   GType that the records name.
//
// The bodies' file-static state (s_warped_from, s_wl_*, s_after_paint_handler_id) is reset to
// its initial values before each case. A case is a sequence of steps against that state: a
// KIPLATFORM call, the emission of a signal handler KiCad connected, a size event, the idle
// queue (CallAfter) or the deletion of a canvas overlay. The schema is in
// rust/kicad-kiplatform-wxgtk-ui-shim/README.md; validation order and messages match the Rust
// adapter.

// ---- libwayland-client functions called by the genuine pointer-constraints wrappers ----------
#define wl_proxy_set_user_data oracle_wxgtk_ui_wl_proxy_set_user_data
#define wl_proxy_get_user_data oracle_wxgtk_ui_wl_proxy_get_user_data
#define wl_proxy_get_version oracle_wxgtk_ui_wl_proxy_get_version
#define wl_proxy_marshal_flags oracle_wxgtk_ui_wl_proxy_marshal_flags
#define wl_proxy_add_listener oracle_wxgtk_ui_wl_proxy_add_listener

#include "registry.h"

// ---- Every header the three sources include, unchanged, before any class rename ---------------
#include <algorithm>
#include <functional>
#include <memory>
#include <dlfcn.h>
#include <nlohmann/json.hpp>
#include <wx/choice.h>
#include <wx/cursor.h>
#include <wx/dataview.h>
#include <wx/dialog.h>
#include <wx/display.h>
#include <wx/ffile.h>
#include <wx/filename.h>
#include <wx/gdicmn.h>
#include <wx/log.h>
#include <wx/nonownedwnd.h>
#include <wx/popupwin.h>
#include <wx/settings.h>
#include <wx/string.h>
#include <wx/webview.h>
#include <wx/window.h>

#include <gtk/gtk.h>
#include <gdk/gdk.h>
#include <gdk/gdkx.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <gdk/gdkwayland.h>
#include <wayland-pointer-constraints-unstable-v1.h>

#include <cstdarg>
#include <cstdint>
#include <cstring>
#include <limits>
#include <map>
#include <stdexcept>
#include <string>
#include <vector>

#if !defined( GDK_WINDOWING_X11 ) || !defined( GDK_WINDOWING_WAYLAND ) || !GTK_CHECK_VERSION( 3, 24, 22 )
#error "The reference build has GTK 3.24.22 or later with the X11 and Wayland backends"
#endif

#ifndef KICAD_WAYLAND
// The reference build's configuration: KICAD_WAYLAND is ON for Unix (root CMakeLists.txt).
#define KICAD_WAYLAND
#endif

// The recorder classes are global, as the wx classes they stand for are.
class ORACLE_WINDOW;

// ---- Recorder declarations (defined after the pinned sources) --------------------------------

// libwayland-client (wayland-client-core.h, renamed above).
// (declared, renamed, by wayland-client-core.h).
// libwayland-client calls and wayland-client-protocol.h wrappers ui.cpp makes itself.
static int                 rec_wl_display_roundtrip( struct wl_display* );
static struct wl_registry* rec_wl_display_get_registry( struct wl_display* );
static int  rec_wl_registry_add_listener( struct wl_registry*, const struct wl_registry_listener*,
                                          void* );
static void* rec_wl_registry_bind( struct wl_registry*, uint32_t, const struct wl_interface*,
                                   uint32_t );
static struct wl_region* rec_wl_compositor_create_region( struct wl_compositor* );
static void rec_wl_region_add( struct wl_region*, int32_t, int32_t, int32_t, int32_t );
static void rec_wl_region_destroy( struct wl_region* );

// GLib/GObject.
static gboolean rec_type_is_a( const void* aInstance, GType aType );
static gpointer rec_g_object_get_data( GObject*, const gchar* );
static void     rec_g_object_set_data_full( GObject*, const gchar*, gpointer, GDestroyNotify );
static gchar*   rec_g_strdup( const gchar* );
static gulong   rec_g_signal_connect_data( gpointer, const gchar*, GCallback, gpointer,
                                           GClosureNotify, GConnectFlags );
static guint    rec_g_signal_handlers_disconnect_matched( gpointer, GSignalMatchType, guint, GQuark,
                                                          GClosure*, gpointer, gpointer );
static guint    rec_g_signal_handlers_block_matched( gpointer, GSignalMatchType, guint, GQuark,
                                                     GClosure*, gpointer, gpointer );
static void     rec_g_signal_handler_disconnect( gpointer, gulong );
static gulong   rec_g_signal_handler_find( gpointer, GSignalMatchType, guint, GQuark, GClosure*,
                                           gpointer, gpointer );
static guint    rec_g_signal_lookup( const gchar*, GType );
static void     rec_g_object_unref( gpointer );
static gpointer rec_g_object_ref( gpointer );
static void     rec_g_object_get( gpointer, const gchar*, ... );
static void     rec_g_object_set( gpointer, const gchar*, ... );
static void     rec_g_list_free( GList* );

// GTK.
static GtkWidgetPath*   rec_gtk_widget_path_new();
static GtkStyleContext* rec_gtk_style_context_new();
static gint  rec_gtk_widget_path_append_type( GtkWidgetPath*, GType );
static void  rec_gtk_widget_path_iter_set_object_name( GtkWidgetPath*, gint, const char* );
static void  rec_gtk_widget_path_iter_add_class( GtkWidgetPath*, gint, const gchar* );
static void  rec_gtk_style_context_set_path( GtkStyleContext*, GtkWidgetPath* );
static void  rec_gtk_style_context_set_state( GtkStyleContext*, GtkStateFlags );
static void  rec_gtk_style_context_get( GtkStyleContext*, GtkStateFlags, ... );
static void  rec_gdk_rgba_free( GdkRGBA* );
static void  rec_gtk_widget_path_free( GtkWidgetPath* );
static void  rec_gtk_window_set_type_hint( GtkWindow*, GdkWindowTypeHint );
static gboolean rec_gtk_widget_get_mapped( GtkWidget* );
static void  rec_gtk_window_present( GtkWindow* );
static gboolean rec_gtk_window_is_active( GtkWindow* );
static void  rec_gtk_window_set_gravity( GtkWindow*, GdkGravity );
static GdkGravity rec_gtk_window_get_gravity( GtkWindow* );
static GdkWindow* rec_gtk_widget_get_window( GtkWidget* );
static gboolean   rec_gtk_widget_get_realized( GtkWidget* );
static const gchar* rec_gtk_check_version( guint, guint, guint );
static GtkWidget* rec_gtk_bin_get_child( GtkBin* );
static GtkCellArea* rec_gtk_cell_layout_get_area( GtkCellLayout* );
static AtkObject* rec_gtk_combo_box_get_popup_accessible( GtkComboBox* );
static GtkWidget* rec_gtk_accessible_get_widget( GtkAccessible* );
static void  rec_gtk_container_foreach( GtkContainer*, GtkCallback, gpointer );
static GList* rec_gtk_cell_layout_get_cells( GtkCellLayout* );
static gint  rec_gtk_widget_get_scale_factor( GtkWidget* );
static void  rec_gtk_scrolled_window_set_overlay_scrolling( GtkScrolledWindow*, gboolean );
static GtkSettings* rec_gtk_settings_get_default();
static GtkWidget* rec_gtk_menu_shell_get_selected_item( GtkMenuShell* );
static void  rec_gtk_menu_shell_activate_item( GtkMenuShell*, GtkWidget*, gboolean );
static GtkWidget* rec_gtk_grab_get_current();
static GtkWidget* rec_gtk_menu_get_attach_widget( GtkMenu* );
static GdkEvent*  rec_gtk_get_current_event();
static GdkDisplay* rec_gtk_widget_get_display( GtkWidget* );
static void  rec_gtk_im_context_focus_out( GtkIMContext* );
static void  rec_gtk_file_chooser_set_local_only( GtkFileChooser*, gboolean );
static gint  rec_gtk_tree_view_column_get_fixed_width( GtkTreeViewColumn* );
static GtkTreeModel* rec_gtk_tree_view_get_model( GtkTreeView* );
static GtkTreeViewColumn* rec_gtk_tree_view_get_column( GtkTreeView*, gint );
static void  rec_gtk_widget_queue_resize( GtkWidget* );
static void  rec_gtk_tree_view_scroll_to_cell( GtkTreeView*, GtkTreePath*, GtkTreeViewColumn*,
                                               gboolean, gfloat, gfloat );
static gboolean rec_gtk_widget_translate_coordinates( GtkWidget*, GtkWidget*, gint, gint, gint*,
                                                      gint* );
static GtkWidget* rec_gtk_widget_get_toplevel( GtkWidget* );
static void  rec_gtk_widget_queue_draw( GtkWidget* );
static void  rec_gtk_widget_realize( GtkWidget* );
static gboolean rec_gtk_widget_get_visible( GtkWidget* );
static void  rec_gtk_widget_set_double_buffered( GtkWidget*, gboolean );
static void  rec_gtk_widget_set_app_paintable( GtkWidget*, gboolean );
static gboolean rec_gtk_widget_get_double_buffered( GtkWidget* );

// GDK.
static GdkDisplay* rec_gdk_display_get_default();
static gint  rec_gdk_window_get_origin( GdkWindow*, gint*, gint* );
static void  rec_gdk_window_get_frame_extents( GdkWindow*, GdkRectangle* );
static Window rec_gdk_x11_window_get_xid( GdkWindow* );
static Display* rec_gdk_x11_display_get_xdisplay( GdkDisplay* );
static GdkDisplay* rec_gdk_window_get_display( GdkWindow* );
static void  rec_gdk_wayland_window_set_application_id( GdkWindow*, const char* );
static GdkMonitor* rec_gdk_display_get_monitor_at_window( GdkDisplay*, GdkWindow* );
static int   rec_gdk_monitor_get_refresh_rate( GdkMonitor* );
static gboolean rec_gdk_event_get_keyval( const GdkEvent*, guint* );
static void  rec_gdk_event_free( GdkEvent* );
static GdkSeat* rec_gdk_display_get_default_seat( GdkDisplay* );
static GdkDevice* rec_gdk_seat_get_pointer( GdkSeat* );
static GdkWindow* rec_gdk_device_get_window_at_position( GdkDevice*, gint*, gint* );
static GdkCursor* rec_gdk_cursor_new_for_display( GdkDisplay*, GdkCursorType );
static GdkCursor* rec_gdk_window_get_cursor( GdkWindow* );
static void  rec_gdk_window_set_cursor( GdkWindow*, GdkCursor* );
static struct wl_display* rec_gdk_wayland_display_get_wl_display( GdkDisplay* );
static struct wl_surface* rec_gdk_wayland_window_get_wl_surface( GdkWindow* );
static struct wl_pointer* rec_gdk_wayland_device_get_wl_pointer( GdkDevice* );
static GdkFrameClock* rec_gdk_window_get_frame_clock( GdkWindow* );
static void  rec_gdk_window_get_geometry( GdkWindow*, gint*, gint*, gint*, gint* );
static GdkWindow* rec_gdk_window_get_toplevel( GdkWindow* );
static gboolean rec_gdk_window_ensure_native( GdkWindow* );
static gboolean rec_gdk_window_is_viewable( GdkWindow* );
static void  rec_gdk_window_show_unraised( GdkWindow* );
static void  rec_gdk_display_flush( GdkDisplay* );
static void  rec_gdk_window_set_background_rgba( GdkWindow*, const GdkRGBA* );

// X11.
static XClassHint* rec_XAllocClassHint();
static int   rec_XSetClassHint( Display*, Window, XClassHint* );
static int   rec_XFree( void* );
static int   rec_XSetWindowBackgroundPixmap( Display*, Window, Pixmap );

// dlfcn.
static void* rec_dlsym( void*, const char* );

// The fixed GTypes of the renamed *_get_type() functions.
namespace oracle_wxgtk_ui
{
enum : GType
{
    TYPE_BASE = 0x10000,
    TYPE_GTK_WINDOW = TYPE_BASE,
    TYPE_GTK_WIDGET,
    TYPE_GTK_MENU_ITEM,
    TYPE_GTK_BIN,
    TYPE_GTK_CELL_VIEW,
    TYPE_GTK_CELL_LAYOUT,
    TYPE_GTK_COMBO_BOX,
    TYPE_GTK_ACCESSIBLE,
    TYPE_GTK_MENU,
    TYPE_GTK_CONTAINER,
    TYPE_GTK_SCROLLED_WINDOW,
    TYPE_GTK_MENU_SHELL,
    TYPE_GTK_FILE_CHOOSER,
    TYPE_GTK_TREE_VIEW_COLUMN,
    TYPE_GTK_TREE_VIEW,
    TYPE_GDK_X11_WINDOW,
    TYPE_GDK_X11_DISPLAY,
    TYPE_GDK_WAYLAND_DISPLAY,
    TYPE_GDK_WAYLAND_WINDOW,
    TYPE_END
};

// ---- wxLogTrace ------------------------------------------------------------------------------

bool TraceEnabled();

/// One raw wxLogTrace argument.
void TraceArg( nlohmann::json& aArgs, int aValue );
void TraceArg( nlohmann::json& aArgs, unsigned int aValue );
void TraceArg( nlohmann::json& aArgs, unsigned long aValue );
void TraceArg( nlohmann::json& aArgs, const char* aValue );
void TraceArg( nlohmann::json& aArgs, const void* aValue );
void TraceRecord( const wxString& aMask, const wxString& aFormat, nlohmann::json aArgs );

/// Takes wxLogger::LogTrace's arguments by value, as wx's vararg overloads do, and records them.
struct TRACE_LOGGER
{
    template <typename... ARGS>
    void LogTrace( const wxString& aMask, const wxFormatString& aFormat, ARGS... aArgs )
    {
        nlohmann::json args = nlohmann::json::array();
        ( TraceArg( args, aArgs ), ... );
        TraceRecord( aMask, aFormat.InputAsString(), std::move( args ) );
    }
};

// ---- wx recorders ----------------------------------------------------------------------------

wxColour ColourFromRgba( const GdkRGBA& aRgba );
wxPoint  GetMousePosition();
bool     GetEnv( const wxString& aVar, wxString* aValue );

/// The recorded name of a member function pointer of the canvas overlay (by its bytes).
const char* MethodName( const void* aBytes, size_t aSize );

} // namespace oracle_wxgtk_ui

/// Every wx window object the bodies receive (wxWindow, wxChoice, wxDialog, wxDataViewColumn,
/// wxDataViewCtrl, wxWebView, ...): an object of the case's script. Each member call the bodies
/// make records itself and answers from the object's description or the case's replies; data
/// members (m_widget, m_imContext) are read directly, as the bodies read them.
class ORACLE_WINDOW
{
public:
    ORACLE_WINDOW() = default;
    virtual ~ORACLE_WINDOW();

    // wxWindow / wxWindowGTK.
    WXWidget       GetHandle() const;
    bool           IsTopLevel() const;
    ORACLE_WINDOW* GetParent() const;
    bool           IsShown() const;
    wxPoint        GetPosition() const;
    wxSize         GetSize() const;
    wxPoint        ClientToScreen( const wxPoint& aPoint ) const;
    void           WarpPointer( int aX, int aY );
    void           SetFocus();
    GdkWindow*     GTKGetDrawingWindow() const;
    GtkWidget*     GetConnectWidget();
    void           GTKHandleRealized();
    const std::vector<ORACLE_WINDOW*>& GetChildren() const;
    void           Move( const wxPoint& aPoint );
    virtual void   Raise();
    virtual bool   Show( bool aShow = true );

    // wxDataViewColumn, wxDataViewCtrl, wxWebView.
    GtkWidget* GetGtkHandle() const;
    int        GetWidth() const;
    GtkWidget* GtkGetTreeView();
    void*      GetNativeBackend() const;

    // wxEvtHandler.
    template <typename TAG, typename CLASS, typename ARG, typename HANDLER>
    void Bind( const TAG& aType, void ( CLASS::*aMethod )( ARG& ), HANDLER* aHandler )
    {
        static_assert( std::is_same_v<ARG, wxSizeEvent> );
        recordBind( "wxEvtHandler::Bind", aType, &aMethod, sizeof( aMethod ), aHandler,
                    [aHandler, aMethod]( wxSizeEvent& aEvent ) { ( aHandler->*aMethod )( aEvent ); } );
    }

    template <typename TAG, typename CLASS, typename ARG, typename HANDLER>
    bool Unbind( const TAG& aType, void ( CLASS::*aMethod )( ARG& ), HANDLER* aHandler )
    {
        static_assert( std::is_same_v<ARG, wxSizeEvent> );
        return recordUnbind( aType, &aMethod, sizeof( aMethod ), aHandler );
    }

    template <typename CLASS>
    void CallAfter( void ( CLASS::*aMethod )() )
    {
        CLASS* self = static_cast<CLASS*>( this );
        recordCallAfter( &aMethod, sizeof( aMethod ), [self, aMethod]() { ( self->*aMethod )(); } );
    }

    /// The case's object identity.
    int64_t                     m_id = 0;
    /// wxWindowGTK::m_widget (also what GetHandle() returns).
    GtkWidget*                  m_widget = nullptr;
    /// wxWindowGTK::m_imContext.
    GtkIMContext*               m_imContext = nullptr;
    ORACLE_WINDOW*              m_parent = nullptr;
    std::vector<ORACLE_WINDOW*> m_children;
    bool                        m_topLevel = false;

private:
    void recordBind( const char* aFunction, wxEventType aType, const void* aMethod, size_t aSize,
                     const void* aHandler, std::function<void( wxSizeEvent& )> aCall );
    bool recordUnbind( wxEventType aType, const void* aMethod, size_t aSize, const void* aHandler );
    void recordCallAfter( const void* aMethod, size_t aSize, std::function<void()> aCall );
};

/// wxPopupWindow, the canvas overlay's base: its constructor records the parent and takes the
/// new object's identity and widget from the case's replies.
class ORACLE_POPUP_WINDOW : public ORACLE_WINDOW
{
public:
    explicit ORACLE_POPUP_WINDOW( ORACLE_WINDOW* aParent );
    ~ORACLE_POPUP_WINDOW() override;

    bool Show( bool aShow = true ) override;
    /// wxWindowBase::Hide(), inline in wx/window.h: Show( false ), dispatched virtually.
    bool Hide() { return Show( false ); }
};

/// wxDisplay.
class ORACLE_DISPLAY
{
public:
    explicit ORACLE_DISPLAY( unsigned int aIndex );
    static int GetFromWindow( const ORACLE_WINDOW* aWindow );
    wxRect     GetClientArea() const;

private:
    unsigned int m_index;
};

/// wxSystemSettings.
struct ORACLE_SYSTEM_SETTINGS
{
    static wxColour GetColour( wxSystemColour aIndex );
    static int      GetMetric( wxSystemMetric aIndex, const ORACLE_WINDOW* aWindow = nullptr );
};

// ---- The renames -----------------------------------------------------------------------------
#undef _G_TYPE_CIT
#define _G_TYPE_CIT( ip, gt ) ( rec_type_is_a( (const void*) ( ip ), ( gt ) ) )
#undef _G_TYPE_CIC
#define _G_TYPE_CIC( ip, gt, ct ) ( (ct*) (void*) ( ip ) )

#define gtk_window_get_type() ::oracle_wxgtk_ui::TYPE_GTK_WINDOW
#define gtk_widget_get_type() ::oracle_wxgtk_ui::TYPE_GTK_WIDGET
#define gtk_menu_item_get_type() ::oracle_wxgtk_ui::TYPE_GTK_MENU_ITEM
#define gtk_bin_get_type() ::oracle_wxgtk_ui::TYPE_GTK_BIN
#define gtk_cell_view_get_type() ::oracle_wxgtk_ui::TYPE_GTK_CELL_VIEW
#define gtk_cell_layout_get_type() ::oracle_wxgtk_ui::TYPE_GTK_CELL_LAYOUT
#define gtk_combo_box_get_type() ::oracle_wxgtk_ui::TYPE_GTK_COMBO_BOX
#define gtk_accessible_get_type() ::oracle_wxgtk_ui::TYPE_GTK_ACCESSIBLE
#define gtk_menu_get_type() ::oracle_wxgtk_ui::TYPE_GTK_MENU
#define gtk_container_get_type() ::oracle_wxgtk_ui::TYPE_GTK_CONTAINER
#define gtk_scrolled_window_get_type() ::oracle_wxgtk_ui::TYPE_GTK_SCROLLED_WINDOW
#define gtk_menu_shell_get_type() ::oracle_wxgtk_ui::TYPE_GTK_MENU_SHELL
#define gtk_file_chooser_get_type() ::oracle_wxgtk_ui::TYPE_GTK_FILE_CHOOSER
#define gtk_tree_view_column_get_type() ::oracle_wxgtk_ui::TYPE_GTK_TREE_VIEW_COLUMN
#define gtk_tree_view_get_type() ::oracle_wxgtk_ui::TYPE_GTK_TREE_VIEW
#define gdk_x11_window_get_type() ::oracle_wxgtk_ui::TYPE_GDK_X11_WINDOW
#define gdk_x11_display_get_type() ::oracle_wxgtk_ui::TYPE_GDK_X11_DISPLAY
#define gdk_wayland_display_get_type() ::oracle_wxgtk_ui::TYPE_GDK_WAYLAND_DISPLAY
#define gdk_wayland_window_get_type() ::oracle_wxgtk_ui::TYPE_GDK_WAYLAND_WINDOW

#define wl_display_roundtrip rec_wl_display_roundtrip
#define wl_display_get_registry rec_wl_display_get_registry
#define wl_registry_add_listener rec_wl_registry_add_listener
#define wl_registry_bind rec_wl_registry_bind
#define wl_compositor_create_region rec_wl_compositor_create_region
#define wl_region_add rec_wl_region_add
#define wl_region_destroy rec_wl_region_destroy

#define g_object_get_data rec_g_object_get_data
#define g_object_set_data_full rec_g_object_set_data_full
#undef g_strdup
#define g_strdup rec_g_strdup
#define g_signal_connect_data rec_g_signal_connect_data
#define g_signal_handlers_disconnect_matched rec_g_signal_handlers_disconnect_matched
#define g_signal_handlers_block_matched rec_g_signal_handlers_block_matched
#define g_signal_handler_disconnect rec_g_signal_handler_disconnect
#define g_signal_handler_find rec_g_signal_handler_find
#define g_signal_lookup rec_g_signal_lookup
#define g_object_unref rec_g_object_unref
#undef g_object_ref
#define g_object_ref rec_g_object_ref
#define g_object_get rec_g_object_get
#define g_object_set rec_g_object_set
#define g_list_free rec_g_list_free

#define gtk_widget_path_new rec_gtk_widget_path_new
#define gtk_style_context_new rec_gtk_style_context_new
#define gtk_widget_path_append_type rec_gtk_widget_path_append_type
#define gtk_widget_path_iter_set_object_name rec_gtk_widget_path_iter_set_object_name
#define gtk_widget_path_iter_add_class rec_gtk_widget_path_iter_add_class
#define gtk_style_context_set_path rec_gtk_style_context_set_path
#define gtk_style_context_set_state rec_gtk_style_context_set_state
#define gtk_style_context_get rec_gtk_style_context_get
#define gdk_rgba_free rec_gdk_rgba_free
#define gtk_widget_path_free rec_gtk_widget_path_free
#define gtk_window_set_type_hint rec_gtk_window_set_type_hint
#define gtk_widget_get_mapped rec_gtk_widget_get_mapped
#define gtk_window_present rec_gtk_window_present
#define gtk_window_is_active rec_gtk_window_is_active
#define gtk_window_set_gravity rec_gtk_window_set_gravity
#define gtk_window_get_gravity rec_gtk_window_get_gravity
#define gtk_widget_get_window rec_gtk_widget_get_window
#define gtk_widget_get_realized rec_gtk_widget_get_realized
#define gtk_check_version rec_gtk_check_version
#define gtk_bin_get_child rec_gtk_bin_get_child
#define gtk_cell_layout_get_area rec_gtk_cell_layout_get_area
#define gtk_combo_box_get_popup_accessible rec_gtk_combo_box_get_popup_accessible
#define gtk_accessible_get_widget rec_gtk_accessible_get_widget
#define gtk_container_foreach rec_gtk_container_foreach
#define gtk_cell_layout_get_cells rec_gtk_cell_layout_get_cells
#define gtk_widget_get_scale_factor rec_gtk_widget_get_scale_factor
#define gtk_scrolled_window_set_overlay_scrolling rec_gtk_scrolled_window_set_overlay_scrolling
#define gtk_settings_get_default rec_gtk_settings_get_default
#define gtk_menu_shell_get_selected_item rec_gtk_menu_shell_get_selected_item
#define gtk_menu_shell_activate_item rec_gtk_menu_shell_activate_item
#define gtk_grab_get_current rec_gtk_grab_get_current
#define gtk_menu_get_attach_widget rec_gtk_menu_get_attach_widget
#define gtk_get_current_event rec_gtk_get_current_event
#define gtk_widget_get_display rec_gtk_widget_get_display
#define gtk_im_context_focus_out rec_gtk_im_context_focus_out
#define gtk_file_chooser_set_local_only rec_gtk_file_chooser_set_local_only
#define gtk_tree_view_column_get_fixed_width rec_gtk_tree_view_column_get_fixed_width
#define gtk_tree_view_get_model rec_gtk_tree_view_get_model
#define gtk_tree_view_get_column rec_gtk_tree_view_get_column
#define gtk_widget_queue_resize rec_gtk_widget_queue_resize
#define gtk_tree_view_scroll_to_cell rec_gtk_tree_view_scroll_to_cell
#define gtk_widget_translate_coordinates rec_gtk_widget_translate_coordinates
#define gtk_widget_get_toplevel rec_gtk_widget_get_toplevel
#define gtk_widget_queue_draw rec_gtk_widget_queue_draw
#define gtk_widget_realize rec_gtk_widget_realize
#define gtk_widget_get_visible rec_gtk_widget_get_visible
#define gtk_widget_set_double_buffered rec_gtk_widget_set_double_buffered
#define gtk_widget_set_app_paintable rec_gtk_widget_set_app_paintable
#define gtk_widget_get_double_buffered rec_gtk_widget_get_double_buffered

#define gdk_display_get_default rec_gdk_display_get_default
#define gdk_window_get_origin rec_gdk_window_get_origin
#define gdk_window_get_frame_extents rec_gdk_window_get_frame_extents
#define gdk_x11_window_get_xid rec_gdk_x11_window_get_xid
#define gdk_x11_display_get_xdisplay rec_gdk_x11_display_get_xdisplay
#define gdk_window_get_display rec_gdk_window_get_display
#define gdk_wayland_window_set_application_id rec_gdk_wayland_window_set_application_id
#define gdk_display_get_monitor_at_window rec_gdk_display_get_monitor_at_window
#define gdk_monitor_get_refresh_rate rec_gdk_monitor_get_refresh_rate
#define gdk_event_get_keyval rec_gdk_event_get_keyval
#define gdk_event_free rec_gdk_event_free
#define gdk_display_get_default_seat rec_gdk_display_get_default_seat
#define gdk_seat_get_pointer rec_gdk_seat_get_pointer
#define gdk_device_get_window_at_position rec_gdk_device_get_window_at_position
#define gdk_cursor_new_for_display rec_gdk_cursor_new_for_display
#define gdk_window_get_cursor rec_gdk_window_get_cursor
#define gdk_window_set_cursor rec_gdk_window_set_cursor
#define gdk_wayland_display_get_wl_display rec_gdk_wayland_display_get_wl_display
#define gdk_wayland_window_get_wl_surface rec_gdk_wayland_window_get_wl_surface
#define gdk_wayland_device_get_wl_pointer rec_gdk_wayland_device_get_wl_pointer
#define gdk_window_get_frame_clock rec_gdk_window_get_frame_clock
#define gdk_window_get_geometry rec_gdk_window_get_geometry
#define gdk_window_get_toplevel rec_gdk_window_get_toplevel
#define gdk_window_ensure_native rec_gdk_window_ensure_native
#define gdk_window_is_viewable rec_gdk_window_is_viewable
#define gdk_window_show_unraised rec_gdk_window_show_unraised
#define gdk_display_flush rec_gdk_display_flush
#define gdk_window_set_background_rgba rec_gdk_window_set_background_rgba

#define XAllocClassHint rec_XAllocClassHint
#define XSetClassHint rec_XSetClassHint
#define XFree rec_XFree
#define XSetWindowBackgroundPixmap rec_XSetWindowBackgroundPixmap

#define dlsym rec_dlsym

#define wxGetEnv ::oracle_wxgtk_ui::GetEnv
#define wxGetMousePosition ::oracle_wxgtk_ui::GetMousePosition
#undef wxLogTrace
#define wxLogTrace( ... )                                                                          \
    if( !::oracle_wxgtk_ui::TraceEnabled() )                                                       \
    {                                                                                              \
    }                                                                                              \
    else                                                                                           \
        ::oracle_wxgtk_ui::TRACE_LOGGER().LogTrace( __VA_ARGS__ )
#define wxColour( ... ) ::oracle_wxgtk_ui::ColourFromRgba( __VA_ARGS__ )

#define wxWindow ORACLE_WINDOW
#undef wxWindowGTK
#define wxWindowGTK ORACLE_WINDOW
#define wxChoice ORACLE_WINDOW
#define wxDialog ORACLE_WINDOW
#define wxNonOwnedWindow ORACLE_WINDOW
#define wxTopLevelWindow ORACLE_WINDOW
#define wxDataViewColumn ORACLE_WINDOW
#define wxDataViewCtrl ORACLE_WINDOW
#define wxWebView ORACLE_WINDOW
#define wxPopupWindow ORACLE_POPUP_WINDOW
#define wxDisplay ORACLE_DISPLAY
#define wxSystemSettings ORACLE_SYSTEM_SETTINGS

#include <ui.cpp>
#include <touchpad.cpp>
#include <webview.cpp>

#undef wxWindow
#undef wxWindowGTK
#undef wxChoice
#undef wxDialog
#undef wxNonOwnedWindow
#undef wxTopLevelWindow
#undef wxDataViewColumn
#undef wxDataViewCtrl
#undef wxWebView
#undef wxPopupWindow
#undef wxDisplay
#undef wxSystemSettings
#undef wxColour
#undef wxLogTrace
#undef wxGetEnv
#undef wxGetMousePosition
#undef dlsym
#undef g_object_unref
#undef g_object_ref
#undef g_strdup
#undef g_object_get
#undef g_object_set

// =============================================================================================
// The recorders and the case runner.
// =============================================================================================

namespace oracle_wxgtk_ui
{
using JSON = nlohmann::json;

constexpr const char* WXGTK_UI_UNIT = "libs.kiplatform.port.wxgtk.application.ui.p001";
/// Handles name GTK/GDK/GLib/X11/Wayland objects: 1 to MAX_HANDLE.
constexpr int64_t MAX_HANDLE = 99999;
/// wx object identities: MIN_OBJECT to MAX_OBJECT.
constexpr int64_t MIN_OBJECT = 100000;
constexpr int64_t MAX_OBJECT = 199999;
constexpr size_t  MAX_STEPS = 32;
constexpr size_t  MAX_OBJECTS = 32;
constexpr size_t  MAX_REPLIES = 64;
constexpr size_t  MAX_UNITS = 256;
constexpr size_t  MAX_BYTES = 256;

[[noreturn]] void refuse( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}

/// The addresses that stand for handles: KiCad's code only passes them on (the structures it
/// reads through are allocated separately and named by their reply's handle).
alignas( 16 ) char g_arena[MAX_HANDLE + 1];

struct STATE
{
    JSON  calls = JSON::array();
    JSON  replies = JSON::object();
    std::map<std::string, size_t> used;
    bool  trace = false;
    std::map<int64_t, std::unique_ptr<ORACLE_WINDOW>> objects;
    std::map<const void*, int64_t> labels;     ///< allocated structures -> handles
    std::vector<std::unique_ptr<char[]>> blocks;
    struct CONNECTION
    {
        gpointer    instance;
        std::string handler;
        void*       callback;
        gpointer    data;
    };
    std::map<gulong, CONNECTION> connections;
    struct BINDING
    {
        int64_t     window;
        int64_t     handler;
        std::function<void( wxSizeEvent& )> call;
    };
    std::vector<BINDING> bindings;
    struct PENDING
    {
        int64_t               window;
        std::function<void()> call;
    };
    std::vector<PENDING> pending;
    struct LISTENER
    {
        std::string name;   ///< registry_listener, locked_pointer_listener, ...
        const void* listener;
        void*       data;
    };
    std::map<const void*, LISTENER> listeners;
    bool        quiet = false;      ///< in a destructor: refusals are deferred
    std::string deferred;

    // Guards for undefined continuations, armed by the step that can reach them.
    bool nullControl = false;  ///< PrepareChoicePopup( nullptr )
    bool nullCanvas = false;   ///< CreateCanvasOverlay( nullptr )
    bool warping = false;      ///< WarpPointer( aWindow, aX, aY )
    int  warpX = 0;
    int  warpY = 0;
    bool restoring = false;    ///< GetRestorablePosition
    int  originX = 0, originY = 0, frameX = 0, frameY = 0;
    bool unobscuring = false;  ///< GetUnobscuredSize
    int  sizeX = 0, sizeY = 0;
};

STATE g;

[[noreturn]] void refuseNow( const std::string& aMessage )
{
    refuse( aMessage );
}

/// A refusal raised where C++ cannot throw (a destructor) is kept and raised after it.
void refuseOrDefer( const std::string& aMessage )
{
    if( g.quiet )
    {
        if( g.deferred.empty() )
            g.deferred = aMessage;

        return;
    }

    refuse( aMessage );
}

void record( JSON aCall )
{
    g.calls.push_back( std::move( aCall ) );
}

/// The handle or object identity of a pointer the code passes on; null is JSON null.
JSON label( const void* aPointer )
{
    if( !aPointer )
        return nullptr;

    const uintptr_t address = reinterpret_cast<uintptr_t>( aPointer );
    const uintptr_t arena = reinterpret_cast<uintptr_t>( g_arena );

    if( address > arena && address <= arena + MAX_HANDLE )
        return static_cast<int64_t>( address - arena );

    if( auto it = g.labels.find( aPointer ); it != g.labels.end() )
        return it->second;

    refuseOrDefer( "undefined: pointer the script did not supply" );
    return nullptr;
}

void* pointer( int64_t aHandle )
{
    return g_arena + aHandle;
}

/// The next reply of aFunction.
const JSON& next( const char* aFunction )
{
    static const JSON none;
    const auto it = g.replies.find( aFunction );
    size_t&    used = g.used[aFunction];

    if( it == g.replies.end() || used >= it->size() )
    {
        refuseOrDefer( std::string( "missing reply: " ) + aFunction );
        return none;
    }

    return ( *it )[used++];
}

[[noreturn]] void badReply( const char* aFunction )
{
    refuse( std::string( "invalid reply: " ) + aFunction );
}

int64_t integerIn( const JSON& aValue, int64_t aMin, int64_t aMax, const char* aWhat )
{
    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();

        if( aMax >= 0 && number <= static_cast<uint64_t>( aMax )
            && static_cast<int64_t>( number ) >= aMin )
        {
            return static_cast<int64_t>( number );
        }
    }
    else if( aValue.is_number_integer() )
    {
        const int64_t number = aValue.get<int64_t>();

        if( number >= aMin && number <= aMax )
            return number;
    }

    refuse( std::string( "invalid " ) + aWhat );
}

uint64_t unsignedIn( const JSON& aValue, uint64_t aMax, const char* aWhat )
{
    if( aValue.is_number_unsigned() && aValue.get<uint64_t>() <= aMax )
        return aValue.get<uint64_t>();

    if( aValue.is_number_integer() && aValue.get<int64_t>() >= 0
        && static_cast<uint64_t>( aValue.get<int64_t>() ) <= aMax )
    {
        return static_cast<uint64_t>( aValue.get<int64_t>() );
    }

    refuse( std::string( "invalid " ) + aWhat );
}

int replyInt( const char* aFunction )
{
    const JSON& reply = next( aFunction );

    if( reply.is_null() && g.quiet )
        return 0;

    if( !reply.is_number_integer() )
        badReply( aFunction );

    return static_cast<int>( integerIn( reply, INT32_MIN, INT32_MAX, "reply" ) );
}

unsigned int replyUint( const char* aFunction )
{
    const JSON& reply = next( aFunction );

    if( reply.is_null() && g.quiet )
        return 0;

    if( !reply.is_number_integer() || reply.get<int64_t>() < 0
        || reply.get<uint64_t>() > UINT32_MAX )
    {
        badReply( aFunction );
    }

    return static_cast<unsigned int>( reply.get<uint64_t>() );
}

uint64_t replyUlong( const char* aFunction )
{
    const JSON& reply = next( aFunction );

    if( reply.is_null() && g.quiet )
        return 0;

    if( !reply.is_number_unsigned() && !( reply.is_number_integer() && reply.get<int64_t>() >= 0 ) )
        badReply( aFunction );

    return reply.get<uint64_t>();
}

bool replyBool( const char* aFunction )
{
    const JSON& reply = next( aFunction );

    if( reply.is_null() && g.quiet )
        return false;

    if( !reply.is_boolean() )
        badReply( aFunction );

    return reply.get<bool>();
}

/// A handle reply (null or 1..MAX_HANDLE) as its address.
void* replyHandle( const char* aFunction )
{
    const JSON& reply = next( aFunction );

    if( reply.is_null() )
        return nullptr;

    if( !reply.is_number_integer() || reply.get<int64_t>() < 1 || reply.get<int64_t>() > MAX_HANDLE )
        badReply( aFunction );

    return pointer( reply.get<int64_t>() );
}

std::vector<int> replyInts( const char* aFunction, size_t aCount )
{
    const JSON& reply = next( aFunction );

    if( !reply.is_array() || reply.size() != aCount )
        badReply( aFunction );

    std::vector<int> values;

    for( const JSON& item : reply )
    {
        if( !item.is_number_integer() )
            badReply( aFunction );

        values.push_back( static_cast<int>( integerIn( item, INT32_MIN, INT32_MAX, "reply" ) ) );
    }

    return values;
}

int digit( char aChar )
{
    if( aChar >= '0' && aChar <= '9' )
        return aChar - '0';

    if( aChar >= 'a' && aChar <= 'f' )
        return aChar - 'a' + 10;

    return -1;
}

/// Lower-case hex bytes, no NUL among them.
std::string bytesOf( const JSON& aValue, const char* aWhat )
{
    if( !aValue.is_string() )
        refuse( std::string( "invalid " ) + aWhat );

    const std::string& text = aValue.get_ref<const std::string&>();

    if( text.size() % 2 || text.size() / 2 > MAX_BYTES )
        refuse( std::string( "invalid " ) + aWhat );

    std::string bytes;

    for( size_t i = 0; i < text.size(); i += 2 )
    {
        const int high = digit( text[i] );
        const int low = digit( text[i + 1] );

        if( high < 0 || low < 0 || ( high == 0 && low == 0 ) )
            refuse( std::string( "invalid " ) + aWhat );

        bytes.push_back( static_cast<char>( high * 16 + low ) );
    }

    return bytes;
}

std::string hex( const char* aBytes )
{
    static const char digits[] = "0123456789abcdef";
    std::string       text;

    for( const char* p = aBytes; *p; ++p )
    {
        const unsigned char byte = static_cast<unsigned char>( *p );
        text.push_back( digits[byte >> 4] );
        text.push_back( digits[byte & 15] );
    }

    return text;
}

/// A double as the 16 lower-case hex digits of its bits.
std::string bits( double aValue )
{
    uint64_t word;
    std::memcpy( &word, &aValue, sizeof( word ) );
    char text[17];
    std::snprintf( text, sizeof( text ), "%016llx", static_cast<unsigned long long>( word ) );
    return text;
}

double doubleOf( const JSON& aValue, const char* aWhat )
{
    if( !aValue.is_string() || aValue.get_ref<const std::string&>().size() != 16 )
        refuse( std::string( "invalid " ) + aWhat );

    uint64_t word = 0;

    for( char c : aValue.get_ref<const std::string&>() )
    {
        const int d = digit( c );

        if( d < 0 )
            refuse( std::string( "invalid " ) + aWhat );

        word = word * 16 + static_cast<uint64_t>( d );
    }

    double value;
    std::memcpy( &value, &word, sizeof( value ) );
    return value;
}

/// A copy the code may read through, named by aHandle.
template <typename T>
T* allocate( int64_t aHandle )
{
    auto block = std::make_unique<char[]>( sizeof( T ) + 1 );
    std::memset( block.get(), 0, sizeof( T ) + 1 );
    T* object = reinterpret_cast<T*>( block.get() );
    g.labels[object] = aHandle;
    g.blocks.push_back( std::move( block ) );
    return object;
}

char* allocateString( const std::string& aBytes, int64_t aHandle )
{
    auto block = std::make_unique<char[]>( aBytes.size() + 1 );
    std::memcpy( block.get(), aBytes.data(), aBytes.size() );
    block[aBytes.size()] = 0;
    char* text = block.get();
    g.labels[text] = aHandle;
    g.blocks.push_back( std::move( block ) );
    return text;
}

int64_t handleOf( const JSON& aValue, const char* aWhat )
{
    return integerIn( aValue, 1, MAX_HANDLE, aWhat );
}

const char* typeName( GType aType )
{
    switch( aType )
    {
    case G_TYPE_NONE: return "G_TYPE_NONE";
    case TYPE_GTK_WINDOW: return "GtkWindow";
    case TYPE_GTK_WIDGET: return "GtkWidget";
    case TYPE_GTK_MENU_ITEM: return "GtkMenuItem";
    case TYPE_GTK_BIN: return "GtkBin";
    case TYPE_GTK_CELL_VIEW: return "GtkCellView";
    case TYPE_GTK_CELL_LAYOUT: return "GtkCellLayout";
    case TYPE_GTK_COMBO_BOX: return "GtkComboBox";
    case TYPE_GTK_ACCESSIBLE: return "GtkAccessible";
    case TYPE_GTK_MENU: return "GtkMenu";
    case TYPE_GTK_CONTAINER: return "GtkContainer";
    case TYPE_GTK_SCROLLED_WINDOW: return "GtkScrolledWindow";
    case TYPE_GTK_MENU_SHELL: return "GtkMenuShell";
    case TYPE_GTK_FILE_CHOOSER: return "GtkFileChooser";
    case TYPE_GTK_TREE_VIEW_COLUMN: return "GtkTreeViewColumn";
    case TYPE_GTK_TREE_VIEW: return "GtkTreeView";
    case TYPE_GDK_X11_WINDOW: return "GdkX11Window";
    case TYPE_GDK_X11_DISPLAY: return "GdkX11Display";
    case TYPE_GDK_WAYLAND_DISPLAY: return "GdkWaylandDisplay";
    case TYPE_GDK_WAYLAND_WINDOW: return "GdkWaylandWindow";
    default: refuse( "undefined: unknown GType" );
    }
}

/// The name of a callback KiCad passes to GLib or GTK.
std::string callbackName( const void* aCallback );

ORACLE_WINDOW* objectOf( const JSON& aValue, const char* aWhat, bool aNullable )
{
    if( aValue.is_null() )
    {
        if( !aNullable )
            refuse( std::string( "undefined: null " ) + aWhat );

        return nullptr;
    }

    const int64_t id = integerIn( aValue, MIN_OBJECT, MAX_OBJECT, aWhat );
    const auto    it = g.objects.find( id );

    if( it == g.objects.end() )
        refuse( std::string( "unknown object: " ) + aWhat );

    return it->second.get();
}

JSON window( const ORACLE_WINDOW* aWindow )
{
    return aWindow->m_id;
}

const char* eventName( wxEventType aType );
wxColour    colourOf( const JSON& aValue, const char* aWhat );
} // namespace oracle_wxgtk_ui

// ---- wx recorders ----------------------------------------------------------------------------

using namespace oracle_wxgtk_ui;

ORACLE_WINDOW::~ORACLE_WINDOW() = default;

WXWidget ORACLE_WINDOW::GetHandle() const
{
    record( { { "fn", "wxWindow::GetHandle" }, { "window", window( this ) } } );
    return m_widget;
}

bool ORACLE_WINDOW::IsTopLevel() const
{
    record( { { "fn", "wxWindow::IsTopLevel" }, { "window", window( this ) } } );
    return m_topLevel;
}

ORACLE_WINDOW* ORACLE_WINDOW::GetParent() const
{
    record( { { "fn", "wxWindow::GetParent" }, { "window", window( this ) } } );
    return m_parent;
}

bool ORACLE_WINDOW::IsShown() const
{
    record( { { "fn", "wxWindow::IsShown" }, { "window", window( this ) } } );
    return replyBool( "wxWindow::IsShown" );
}

wxPoint ORACLE_WINDOW::GetPosition() const
{
    record( { { "fn", "wxWindow::GetPosition" }, { "window", window( this ) } } );
    const std::vector<int> point = replyInts( "wxWindow::GetPosition", 2 );
    return wxPoint( point[0], point[1] );
}

wxSize ORACLE_WINDOW::GetSize() const
{
    record( { { "fn", "wxWindow::GetSize" }, { "window", window( this ) } } );
    const std::vector<int> size = replyInts( "wxWindow::GetSize", 2 );
    g.sizeX = size[0];
    g.sizeY = size[1];
    return wxSize( size[0], size[1] );
}

wxPoint ORACLE_WINDOW::ClientToScreen( const wxPoint& aPoint ) const
{
    record( { { "fn", "wxWindow::ClientToScreen" }, { "window", window( this ) },
              { "x", aPoint.x }, { "y", aPoint.y } } );
    const std::vector<int> point = replyInts( "wxWindow::ClientToScreen", 2 );
    return wxPoint( point[0], point[1] );
}

void ORACLE_WINDOW::WarpPointer( int aX, int aY )
{
    record( { { "fn", "wxWindow::WarpPointer" }, { "window", window( this ) }, { "x", aX },
              { "y", aY } } );
}

void ORACLE_WINDOW::SetFocus()
{
    record( { { "fn", "wxWindow::SetFocus" }, { "window", window( this ) } } );
}

GdkWindow* ORACLE_WINDOW::GTKGetDrawingWindow() const
{
    record( { { "fn", "wxWindow::GTKGetDrawingWindow" }, { "window", window( this ) } } );
    return static_cast<GdkWindow*>( replyHandle( "wxWindow::GTKGetDrawingWindow" ) );
}

GtkWidget* ORACLE_WINDOW::GetConnectWidget()
{
    record( { { "fn", "wxWindow::GetConnectWidget" }, { "window", window( this ) } } );
    return static_cast<GtkWidget*>( replyHandle( "wxWindow::GetConnectWidget" ) );
}

void ORACLE_WINDOW::GTKHandleRealized()
{
    record( { { "fn", "wxWindow::GTKHandleRealized" }, { "window", window( this ) } } );
}

const std::vector<ORACLE_WINDOW*>& ORACLE_WINDOW::GetChildren() const
{
    record( { { "fn", "wxWindow::GetChildren" }, { "window", window( this ) } } );
    return m_children;
}

void ORACLE_WINDOW::Move( const wxPoint& aPoint )
{
    record( { { "fn", "wxWindow::Move" }, { "window", window( this ) }, { "x", aPoint.x },
              { "y", aPoint.y } } );
}

void ORACLE_WINDOW::Raise()
{
    record( { { "fn", "wxWindow::Raise" }, { "window", window( this ) } } );
}

bool ORACLE_WINDOW::Show( bool aShow )
{
    record( { { "fn", "wxWindow::Show" }, { "window", window( this ) }, { "show", aShow } } );
    return replyBool( "wxWindow::Show" );
}

GtkWidget* ORACLE_WINDOW::GetGtkHandle() const
{
    record( { { "fn", "wxDataViewColumn::GetGtkHandle" }, { "window", window( this ) } } );
    return m_widget;
}

int ORACLE_WINDOW::GetWidth() const
{
    record( { { "fn", "wxDataViewColumn::GetWidth" }, { "window", window( this ) } } );
    return replyInt( "wxDataViewColumn::GetWidth" );
}

GtkWidget* ORACLE_WINDOW::GtkGetTreeView()
{
    record( { { "fn", "wxDataViewCtrl::GtkGetTreeView" }, { "window", window( this ) } } );
    return m_widget;
}

void* ORACLE_WINDOW::GetNativeBackend() const
{
    record( { { "fn", "wxWebView::GetNativeBackend" }, { "window", window( this ) } } );
    return replyHandle( "wxWebView::GetNativeBackend" );
}

void ORACLE_WINDOW::recordBind( const char* aFunction, wxEventType aType, const void* aMethod,
                                size_t aSize, const void* aHandler,
                                std::function<void( wxSizeEvent& )> aCall )
{
    record( { { "fn", aFunction }, { "window", window( this ) }, { "event", eventName( aType ) },
              { "method", MethodName( aMethod, aSize ) }, { "handler", label( aHandler ) } } );
    g.bindings.push_back( { m_id, label( aHandler ).get<int64_t>(), std::move( aCall ) } );
}

bool ORACLE_WINDOW::recordUnbind( wxEventType aType, const void* aMethod, size_t aSize,
                                  const void* aHandler )
{
    record( { { "fn", "wxEvtHandler::Unbind" }, { "window", window( this ) },
              { "event", eventName( aType ) }, { "method", MethodName( aMethod, aSize ) },
              { "handler", label( aHandler ) } } );
    // wx removes the matching dynamic binding and reports whether it found one.
    const int64_t handler = label( aHandler ).get<int64_t>();

    for( auto it = g.bindings.begin(); it != g.bindings.end(); ++it )
    {
        if( it->window == m_id && it->handler == handler )
        {
            g.bindings.erase( it );
            return true;
        }
    }

    return false;
}

void ORACLE_WINDOW::recordCallAfter( const void* aMethod, size_t aSize, std::function<void()> aCall )
{
    record( { { "fn", "wxEvtHandler::CallAfter" }, { "window", window( this ) },
              { "method", MethodName( aMethod, aSize ) } } );
    g.pending.push_back( { m_id, std::move( aCall ) } );
}

ORACLE_POPUP_WINDOW::ORACLE_POPUP_WINDOW( ORACLE_WINDOW* aParent )
{
    record( { { "fn", "wxPopupWindow::wxPopupWindow" },
              { "parent", aParent ? JSON( aParent->m_id ) : JSON() } } );
    const JSON& reply = next( "wxPopupWindow::wxPopupWindow" );

    if( !reply.is_object() || reply.size() != 2 || !reply.contains( "id" )
        || !reply.contains( "widget" ) )
    {
        badReply( "wxPopupWindow::wxPopupWindow" );
    }

    const int64_t id = integerIn( reply["id"], MIN_OBJECT, MAX_OBJECT, "reply" );

    if( g.objects.count( id ) )
        badReply( "wxPopupWindow::wxPopupWindow" );

    m_id = id;
    g.labels[this] = id;
    m_widget = reply["widget"].is_null()
                       ? nullptr
                       : static_cast<GtkWidget*>( pointer( handleOf( reply["widget"], "reply" ) ) );
    m_parent = aParent;
    m_topLevel = true;
}

ORACLE_POPUP_WINDOW::~ORACLE_POPUP_WINDOW()
{
    record( { { "fn", "wxPopupWindow::~wxPopupWindow" }, { "window", m_id } } );
}

bool ORACLE_POPUP_WINDOW::Show( bool aShow )
{
    record( { { "fn", "wxPopupWindow::Show" }, { "window", window( this ) }, { "show", aShow } } );
    return replyBool( "wxPopupWindow::Show" );
}

ORACLE_DISPLAY::ORACLE_DISPLAY( unsigned int aIndex ) : m_index( aIndex )
{
    record( { { "fn", "wxDisplay::wxDisplay" }, { "index", aIndex } } );
}

int ORACLE_DISPLAY::GetFromWindow( const ORACLE_WINDOW* aWindow )
{
    record( { { "fn", "wxDisplay::GetFromWindow" }, { "window", window( aWindow ) } } );
    return replyInt( "wxDisplay::GetFromWindow" );
}

wxRect ORACLE_DISPLAY::GetClientArea() const
{
    record( { { "fn", "wxDisplay::GetClientArea" }, { "index", m_index } } );
    const std::vector<int> rect = replyInts( "wxDisplay::GetClientArea", 4 );

    // origin.x += std::max( 0, workArea.x - frame.x ), then the same for y.
    if( g.restoring )
    {
        const int64_t origins[2] = { g.originX, g.originY };
        const int64_t areas[2] = { rect[0], rect[1] };
        const int64_t frames[2] = { g.frameX, g.frameY };

        for( int i = 0; i < 2; ++i )
        {
            const int64_t difference = areas[i] - frames[i];

            if( difference < INT32_MIN || difference > INT32_MAX
                || origins[i] + std::max<int64_t>( 0, difference ) > INT32_MAX )
            {
                refuse( "undefined: signed overflow in GetRestorablePosition" );
            }
        }
    }

    return wxRect( rect[0], rect[1], rect[2], rect[3] );
}

namespace oracle_wxgtk_ui
{
const char* eventName( wxEventType aType )
{
    if( aType == wxEVT_SIZE )
        return "wxEVT_SIZE";

    refuse( "undefined: unknown event type" );
}

wxColour colourOf( const JSON& aValue, const char* aWhat )
{
    if( !aValue.is_array() || aValue.size() != 4 )
        refuse( std::string( "invalid " ) + aWhat );

    unsigned char channel[4];

    for( size_t i = 0; i < 4; ++i )
        channel[i] = static_cast<unsigned char>( integerIn( aValue[i], 0, 255, aWhat ) );

    return ::wxColour( channel[0], channel[1], channel[2], channel[3] );
}

JSON colourJson( const ::wxColour& aColour )
{
    return JSON::array( { aColour.Red(), aColour.Green(), aColour.Blue(), aColour.Alpha() } );
}
} // namespace oracle_wxgtk_ui

wxColour ORACLE_SYSTEM_SETTINGS::GetColour( wxSystemColour aIndex )
{
    record( { { "fn", "wxSystemSettings::GetColour" }, { "index", static_cast<int>( aIndex ) } } );
    return colourOf( next( "wxSystemSettings::GetColour" ), "reply" );
}

int ORACLE_SYSTEM_SETTINGS::GetMetric( wxSystemMetric aIndex, const ORACLE_WINDOW* aWindow )
{
    record( { { "fn", "wxSystemSettings::GetMetric" }, { "index", static_cast<int>( aIndex ) },
              { "window", aWindow ? JSON( aWindow->m_id ) : JSON() } } );
    const int metric = replyInt( "wxSystemSettings::GetMetric" );

    // GetSize().GetY() - GetMetric( wxSYS_HSCROLL_Y ) and GetSize().GetX() - GetMetric(
    // wxSYS_VSCROLL_X ), each after its own GetSize() call.
    if( g.unobscuring )
    {
        const int64_t operand = aIndex == wxSYS_HSCROLL_Y ? g.sizeY : g.sizeX;
        const int64_t difference = operand - static_cast<int64_t>( metric );

        if( difference < INT32_MIN || difference > INT32_MAX )
            refuse( "undefined: signed overflow in GetUnobscuredSize" );
    }

    return metric;
}

namespace oracle_wxgtk_ui
{
wxColour ColourFromRgba( const GdkRGBA& aRgba )
{
    record( { { "fn", "wxColour::wxColour(GdkRGBA)" },
              { "rgba", { bits( aRgba.red ), bits( aRgba.green ), bits( aRgba.blue ),
                          bits( aRgba.alpha ) } } } );
    return colourOf( next( "wxColour::wxColour(GdkRGBA)" ), "reply" );
}

wxPoint GetMousePosition()
{
    record( { { "fn", "wxGetMousePosition" } } );
    const std::vector<int> point = replyInts( "wxGetMousePosition", 2 );
    return wxPoint( point[0], point[1] );
}

bool GetEnv( const wxString& aVar, wxString* aValue )
{
    record( { { "fn", "wxGetEnv" }, { "var", std::string( aVar.utf8_str() ) },
              { "value", aValue != nullptr } } );

    if( aValue )
        refuse( "undefined: wxGetEnv value requested" );

    return replyBool( "wxGetEnv" );
}

bool TraceEnabled()
{
    return g.trace;
}

void TraceArg( JSON& aArgs, int aValue )
{
    aArgs.push_back( { { "int", aValue } } );
}

void TraceArg( JSON& aArgs, unsigned int aValue )
{
    aArgs.push_back( { { "uint", aValue } } );
}

void TraceArg( JSON& aArgs, unsigned long aValue )
{
    aArgs.push_back( { { "ulong", aValue } } );
}

void TraceArg( JSON& aArgs, const char* aValue )
{
    aArgs.push_back( { { "str", hex( aValue ) } } );
}

void TraceArg( JSON& aArgs, const void* aValue )
{
    aArgs.push_back( { { "ptr", label( aValue ) } } );
}

void TraceRecord( const wxString& aMask, const wxString& aFormat, JSON aArgs )
{
    record( { { "fn", "wxLogTrace" }, { "mask", std::string( aMask.utf8_str() ) },
              { "format", std::string( aFormat.utf8_str() ) }, { "args", std::move( aArgs ) } } );
}

// ---- Private members of the canvas overlay (named, never called, from here) --------------------

template <typename TAG, typename TAG::TYPE MEMBER>
struct ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};

struct ON_CANVAS_SIZE
{
    using TYPE = void ( CANVAS_OVERLAY::* )( wxSizeEvent& );
    friend TYPE Get( ON_CANVAS_SIZE );
};
struct REMAP
{
    using TYPE = void ( CANVAS_OVERLAY::* )();
    friend TYPE Get( REMAP );
};
struct ON_CANVAS_MAP
{
    using TYPE = void ( * )( GtkWidget*, gpointer );
    friend TYPE Get( ON_CANVAS_MAP );
};

template struct ACCESS<ON_CANVAS_SIZE, &CANVAS_OVERLAY::onCanvasSize>;
template struct ACCESS<REMAP, &CANVAS_OVERLAY::remap>;
template struct ACCESS<ON_CANVAS_MAP, &CANVAS_OVERLAY::onCanvasMap>;

const char* MethodName( const void* aBytes, size_t aSize )
{
    const auto onSize = Get( ON_CANVAS_SIZE{} );
    const auto remap = Get( REMAP{} );

    if( aSize == sizeof( onSize ) && !std::memcmp( aBytes, &onSize, aSize ) )
        return "CANVAS_OVERLAY::onCanvasSize";

    if( aSize == sizeof( remap ) && !std::memcmp( aBytes, &remap, aSize ) )
        return "CANVAS_OVERLAY::remap";

    refuse( "undefined: unknown member function" );
}

std::string callbackName( const void* aCallback )
{
    if( !aCallback )
        return "";

    if( aCallback == reinterpret_cast<const void*>( setWindowClassHint ) )
        return "setWindowClassHint";

    if( aCallback == reinterpret_cast<const void*>( onChoicePopupEvent ) )
        return "onChoicePopupEvent";

    if( aCallback == reinterpret_cast<const void*>( onChoicePopupHidden ) )
        return "onChoicePopupHidden";

    if( aCallback == reinterpret_cast<const void*>( on_frame_clock_after_paint ) )
        return "on_frame_clock_after_paint";

    if( aCallback == reinterpret_cast<const void*>( rebindRealizedWindow ) )
        return "rebindRealizedWindow";

    if( aCallback == reinterpret_cast<const void*>( Get( ON_CANVAS_MAP{} ) ) )
        return "CANVAS_OVERLAY::onCanvasMap";

    if( aCallback == reinterpret_cast<const void*>( disable_area_apply_attributes_cb ) )
        return "disable_area_apply_attributes_cb";

    if( aCallback == reinterpret_cast<const void*>( &g_free ) )
        return "g_free";

    refuse( "undefined: unknown callback" );
}

JSON callbackJson( const void* aCallback )
{
    if( !aCallback )
        return nullptr;

    return callbackName( aCallback );
}

// ---- WebKit functions dlsym returns ----------------------------------------------------------

using KIPLATFORM::WEBVIEW::WebKitWebContext;
using KIPLATFORM::WEBVIEW::WebKitWebsiteDataManager;
using KIPLATFORM::WEBVIEW::WebKitWebsiteDataTypes;
using KIPLATFORM::WEBVIEW::WebKitWebView;

WebKitWebContext* webkitGetContext( WebKitWebView* aView )
{
    record( { { "fn", "webkit_web_view_get_context" }, { "web_view", label( aView ) } } );
    return static_cast<WebKitWebContext*>( replyHandle( "webkit_web_view_get_context" ) );
}

WebKitWebsiteDataManager* webkitGetDataManager( WebKitWebContext* aContext )
{
    record( { { "fn", "webkit_web_context_get_website_data_manager" },
              { "context", label( aContext ) } } );
    return static_cast<WebKitWebsiteDataManager*>(
            replyHandle( "webkit_web_context_get_website_data_manager" ) );
}

void webkitClear( WebKitWebsiteDataManager* aManager, WebKitWebsiteDataTypes aTypes,
                  int64_t aTimespan, void* aCancellable, void* aCallback, void* aData )
{
    record( { { "fn", "webkit_website_data_manager_clear" }, { "manager", label( aManager ) },
              { "types", static_cast<int>( aTypes ) }, { "timespan", aTimespan },
              { "cancellable", label( aCancellable ) }, { "callback", label( aCallback ) },
              { "user_data", label( aData ) } } );
}
} // namespace oracle_wxgtk_ui

using namespace oracle_wxgtk_ui;

// ---- libwayland-client ------------------------------------------------------------------------

static void requireProxy( const void* aProxy, const char* aFunction )
{
    if( !aProxy )
        refuseOrDefer( std::string( "undefined: " ) + aFunction + " on a null proxy" );
}

void oracle_wxgtk_ui_wl_proxy_set_user_data( struct wl_proxy* aProxy, void* aData )
{
    requireProxy( aProxy, "wl_proxy_set_user_data" );
    record( { { "fn", "wl_proxy_set_user_data" }, { "proxy", label( aProxy ) },
              { "user_data", label( aData ) } } );
}

void* oracle_wxgtk_ui_wl_proxy_get_user_data( struct wl_proxy* aProxy )
{
    requireProxy( aProxy, "wl_proxy_get_user_data" );
    record( { { "fn", "wl_proxy_get_user_data" }, { "proxy", label( aProxy ) } } );
    return replyHandle( "wl_proxy_get_user_data" );
}

uint32_t oracle_wxgtk_ui_wl_proxy_get_version( struct wl_proxy* aProxy )
{
    requireProxy( aProxy, "wl_proxy_get_version" );
    record( { { "fn", "wl_proxy_get_version" }, { "proxy", label( aProxy ) } } );
    return replyUint( "wl_proxy_get_version" );
}

static const char* interfaceName( const struct wl_interface* aInterface )
{
    if( !aInterface )
        return nullptr;

    if( aInterface == &zwp_locked_pointer_v1_interface )
        return "zwp_locked_pointer_v1_interface";

    if( aInterface == &zwp_confined_pointer_v1_interface )
        return "zwp_confined_pointer_v1_interface";

    if( aInterface == &zwp_pointer_constraints_v1_interface )
        return "zwp_pointer_constraints_v1_interface";

    if( aInterface == &wl_compositor_interface )
        return "wl_compositor_interface";

    refuse( "undefined: unknown wl_interface" );
}

struct wl_proxy* oracle_wxgtk_ui_wl_proxy_marshal_flags( struct wl_proxy* aProxy,
                                                                uint32_t aOpcode,
                                                                const struct wl_interface* aInterface,
                                                                uint32_t aVersion, uint32_t aFlags,
                                                                ... )
{
    requireProxy( aProxy, "wl_proxy_marshal_flags" );

    // The variadic arguments follow the signature of the request in the proxy's own interface,
    // which the genuine wrappers pass for their own requests: the opcode identifies it.
    va_list args;
    va_start( args, aFlags );
    JSON values = JSON::array();
    const char* name = nullptr;

    // Every request the pointer-constraints wrappers marshal: destroy (none), lock_pointer and
    // confine_pointer (n o o ?o u), set_cursor_position_hint (f f), set_region (?o). The proxy's
    // interface is not known here, so the opcode and the created interface identify the request.
    if( aInterface == &zwp_locked_pointer_v1_interface || aInterface == &zwp_confined_pointer_v1_interface )
    {
        name = aInterface == &zwp_locked_pointer_v1_interface ? "lock_pointer" : "confine_pointer";
        void* id = va_arg( args, void* );
        values.push_back( id ? JSON( "new_id?" ) : JSON( "new_id" ) );

        for( int i = 0; i < 3; ++i )
            values.push_back( { { "object", label( va_arg( args, void* ) ) } } );

        values.push_back( { { "uint", va_arg( args, uint32_t ) } } );
    }
    else if( aOpcode == ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT && !( aFlags & WL_MARSHAL_FLAG_DESTROY ) )
    {
        name = "set_cursor_position_hint";
        values.push_back( { { "fixed", va_arg( args, wl_fixed_t ) } } );
        values.push_back( { { "fixed", va_arg( args, wl_fixed_t ) } } );
    }
    else if( aOpcode == 0 && ( aFlags & WL_MARSHAL_FLAG_DESTROY ) )
    {
        name = "destroy";
    }
    else
    {
        va_end( args );
        refuse( "undefined: unexpected wl_proxy_marshal_flags request" );
    }

    va_end( args );
    record( { { "fn", "wl_proxy_marshal_flags" }, { "proxy", label( aProxy ) },
              { "opcode", aOpcode },
              { "interface", aInterface ? JSON( interfaceName( aInterface ) ) : JSON() },
              { "version", aVersion }, { "flags", aFlags }, { "request", name },
              { "args", values } } );

    if( aFlags & WL_MARSHAL_FLAG_DESTROY )
        return nullptr;

    return static_cast<struct wl_proxy*>( replyHandle( "wl_proxy_marshal_flags" ) );
}

static const char* listenerName( const void* aListener )
{
    if( aListener == &locked_pointer_listener )
        return "locked_pointer_listener";

    if( aListener == &confined_pointer_listener )
        return "confined_pointer_listener";

    if( aListener == &registry_listener )
        return "registry_listener";

    refuse( "undefined: unknown listener" );
}

int oracle_wxgtk_ui_wl_proxy_add_listener( struct wl_proxy* aProxy,
                                                  void ( **aImplementation )( void ), void* aData )
{
    requireProxy( aProxy, "wl_proxy_add_listener" );
    record( { { "fn", "wl_proxy_add_listener" }, { "proxy", label( aProxy ) },
              { "implementation", aImplementation ? JSON( listenerName( aImplementation ) ) : JSON() },
              { "data", label( aData ) } } );
    const int result = replyInt( "wl_proxy_add_listener" );

    if( aImplementation )
        g.listeners[aProxy] = { listenerName( aImplementation ), aImplementation, aData };

    return result;
}

static struct wl_registry* rec_wl_display_get_registry( struct wl_display* aDisplay )
{
    requireProxy( aDisplay, "wl_display_get_registry" );
    record( { { "fn", "wl_display_get_registry" }, { "display", label( aDisplay ) } } );
    return static_cast<struct wl_registry*>( replyHandle( "wl_display_get_registry" ) );
}

static int rec_wl_registry_add_listener( struct wl_registry* aRegistry,
                                         const struct wl_registry_listener* aListener, void* aData )
{
    requireProxy( aRegistry, "wl_registry_add_listener" );
    record( { { "fn", "wl_registry_add_listener" }, { "registry", label( aRegistry ) },
              { "listener", aListener ? JSON( listenerName( aListener ) ) : JSON() },
              { "data", label( aData ) } } );
    const int result = replyInt( "wl_registry_add_listener" );

    if( aListener )
        g.listeners[aRegistry] = { listenerName( aListener ), aListener, aData };

    return result;
}

static void* rec_wl_registry_bind( struct wl_registry* aRegistry, uint32_t aName,
                                   const struct wl_interface* aInterface, uint32_t aVersion )
{
    requireProxy( aRegistry, "wl_registry_bind" );
    record( { { "fn", "wl_registry_bind" }, { "registry", label( aRegistry ) }, { "name", aName },
              { "interface", interfaceName( aInterface ) }, { "version", aVersion } } );
    return replyHandle( "wl_registry_bind" );
}

static struct wl_region* rec_wl_compositor_create_region( struct wl_compositor* aCompositor )
{
    requireProxy( aCompositor, "wl_compositor_create_region" );
    record( { { "fn", "wl_compositor_create_region" }, { "compositor", label( aCompositor ) } } );
    return static_cast<struct wl_region*>( replyHandle( "wl_compositor_create_region" ) );
}

static void rec_wl_region_add( struct wl_region* aRegion, int32_t aX, int32_t aY, int32_t aWidth,
                               int32_t aHeight )
{
    requireProxy( aRegion, "wl_region_add" );
    record( { { "fn", "wl_region_add" }, { "region", label( aRegion ) }, { "x", aX }, { "y", aY },
              { "width", aWidth }, { "height", aHeight } } );
}

static void rec_wl_region_destroy( struct wl_region* aRegion )
{
    requireProxy( aRegion, "wl_region_destroy" );
    record( { { "fn", "wl_region_destroy" }, { "region", label( aRegion ) } } );
}

/// Delivers one scripted event to the listener KiCad registered on its proxy, as
/// libwayland-client's dispatch does during a roundtrip.
static void dispatchEvent( const JSON& aEvent )
{
    if( !aEvent.is_object() || !aEvent.contains( "proxy" ) || !aEvent.contains( "event" )
        || !aEvent["event"].is_string() )
    {
        badReply( "wl_display_roundtrip" );
    }

    void*             proxy = pointer( handleOf( aEvent["proxy"], "reply" ) );
    const std::string event = aEvent["event"].get<std::string>();
    const auto        it = g.listeners.find( proxy );

    if( it == g.listeners.end() )
        badReply( "wl_display_roundtrip" );

    const STATE::LISTENER listener = it->second;

    if( listener.name == "registry_listener" )
    {
        auto* registryListener = static_cast<const struct wl_registry_listener*>( listener.listener );
        auto* registry = static_cast<struct wl_registry*>( proxy );

        if( event == "global" && aEvent.size() == 5 && aEvent.contains( "name" )
            && aEvent.contains( "interface" ) && aEvent.contains( "version" ) )
        {
            const uint32_t    name = static_cast<uint32_t>( unsignedIn( aEvent["name"], UINT32_MAX, "reply" ) );
            const std::string interface = bytesOf( aEvent["interface"], "reply" );
            const uint32_t    version = static_cast<uint32_t>( unsignedIn( aEvent["version"], UINT32_MAX, "reply" ) );
            registryListener->global( listener.data, registry, name, interface.c_str(), version );
            return;
        }

        if( event == "global_remove" && aEvent.size() == 3 && aEvent.contains( "name" ) )
        {
            const uint32_t name = static_cast<uint32_t>( unsignedIn( aEvent["name"], UINT32_MAX, "reply" ) );
            registryListener->global_remove( listener.data, registry, name );
            return;
        }

        badReply( "wl_display_roundtrip" );
    }

    if( aEvent.size() != 2 )
        badReply( "wl_display_roundtrip" );

    if( listener.name == "locked_pointer_listener" )
    {
        auto* locked = static_cast<const struct zwp_locked_pointer_v1_listener*>( listener.listener );
        auto* object = static_cast<struct zwp_locked_pointer_v1*>( proxy );

        if( event == "locked" )
            return locked->locked( listener.data, object );

        if( event == "unlocked" )
            return locked->unlocked( listener.data, object );
    }
    else if( listener.name == "confined_pointer_listener" )
    {
        auto* confined = static_cast<const struct zwp_confined_pointer_v1_listener*>( listener.listener );
        auto* object = static_cast<struct zwp_confined_pointer_v1*>( proxy );

        if( event == "confined" )
            return confined->confined( listener.data, object );

        if( event == "unconfined" )
            return confined->unconfined( listener.data, object );
    }

    badReply( "wl_display_roundtrip" );
}

static int rec_wl_display_roundtrip( struct wl_display* aDisplay )
{
    requireProxy( aDisplay, "wl_display_roundtrip" );
    record( { { "fn", "wl_display_roundtrip" }, { "display", label( aDisplay ) } } );
    const JSON reply = next( "wl_display_roundtrip" );

    if( !reply.is_object() || reply.size() != 2 || !reply.contains( "result" )
        || !reply.contains( "events" ) || !reply["events"].is_array() || reply["events"].size() > 8 )
    {
        badReply( "wl_display_roundtrip" );
    }

    const int result = static_cast<int>( integerIn( reply["result"], INT32_MIN, INT32_MAX, "reply" ) );

    for( const JSON& event : reply["events"] )
        dispatchEvent( event );

    return result;
}

// ---- GLib/GObject -------------------------------------------------------------------------------

static gboolean rec_type_is_a( const void* aInstance, GType aType )
{
    // G_TYPE_CHECK_INSTANCE_TYPE: FALSE for a null instance without a call.
    if( !aInstance )
        return FALSE;

    record( { { "fn", "g_type_check_instance_is_a" }, { "instance", label( aInstance ) },
              { "type", typeName( aType ) } } );
    const bool result = replyBool( "g_type_check_instance_is_a" );

    // The next statement dereferences the null argument.
    if( result && aType == TYPE_GTK_MENU && g.nullControl )
        refuse( "undefined: null aControl" );

    if( result && aType == TYPE_GDK_WAYLAND_DISPLAY && g.nullCanvas )
        refuse( "undefined: null aCanvas" );

    return result ? TRUE : FALSE;
}

static gpointer rec_g_object_get_data( GObject* aObject, const gchar* aKey )
{
    record( { { "fn", "g_object_get_data" }, { "object", label( aObject ) }, { "key", hex( aKey ) } } );
    const JSON& reply = next( "g_object_get_data" );

    if( reply.is_null() )
        return nullptr;

    if( !reply.is_object() || reply.size() != 2 || !reply.contains( "handle" )
        || !reply.contains( "bytes" ) || !reply["bytes"].is_string() )
    {
        badReply( "g_object_get_data" );
    }

    const int64_t handle = handleOf( reply["handle"], "reply" );
    // Empty bytes are an empty C string; the bytes never contain a NUL.
    std::string bytes;

    if( !reply["bytes"].get_ref<const std::string&>().empty() )
        bytes = bytesOf( reply["bytes"], "reply" );

    return allocateString( bytes, handle );
}

static void rec_g_object_set_data_full( GObject* aObject, const gchar* aKey, gpointer aData,
                                        GDestroyNotify aDestroy )
{
    record( { { "fn", "g_object_set_data_full" }, { "object", label( aObject ) },
              { "key", hex( aKey ) }, { "data", label( aData ) },
              { "destroy", callbackJson( reinterpret_cast<const void*>( aDestroy ) ) } } );
}

static gchar* rec_g_strdup( const gchar* aText )
{
    record( { { "fn", "g_strdup" }, { "text", aText ? JSON( hex( aText ) ) : JSON() } } );

    if( !aText )
        return nullptr;

    const int64_t handle = handleOf( next( "g_strdup" ), "reply" );
    return allocateString( aText, handle );
}

static gulong rec_g_signal_connect_data( gpointer aInstance, const gchar* aSignal,
                                         GCallback aHandler, gpointer aData,
                                         GClosureNotify aDestroy, GConnectFlags aFlags )
{
    const std::string handler = callbackName( reinterpret_cast<const void*>( aHandler ) );
    record( { { "fn", "g_signal_connect_data" }, { "instance", label( aInstance ) },
              { "signal", hex( aSignal ) }, { "handler", handler }, { "data", label( aData ) },
              { "destroy", callbackJson( reinterpret_cast<const void*>( aDestroy ) ) },
              { "flags", static_cast<int>( aFlags ) } } );
    const gulong id = static_cast<gulong>( replyUlong( "g_signal_connect_data" ) );
    g.connections[id] = { aInstance, handler, reinterpret_cast<void*>( aHandler ), aData };
    return id;
}

static JSON matched( const char* aFunction, gpointer aInstance, GSignalMatchType aMask,
                     guint aSignal, GQuark aDetail, GClosure* aClosure, gpointer aFunc,
                     gpointer aData )
{
    return { { "fn", aFunction },
             { "instance", label( aInstance ) },
             { "mask", static_cast<int>( aMask ) },
             { "signal_id", aSignal },
             { "detail", aDetail },
             { "closure", label( aClosure ) },
             { "func", callbackJson( aFunc ) },
             { "data", label( aData ) } };
}

static guint rec_g_signal_handlers_disconnect_matched( gpointer aInstance, GSignalMatchType aMask,
                                                       guint aSignal, GQuark aDetail,
                                                       GClosure* aClosure, gpointer aFunc,
                                                       gpointer aData )
{
    record( matched( "g_signal_handlers_disconnect_matched", aInstance, aMask, aSignal, aDetail,
                     aClosure, aFunc, aData ) );
    return replyUint( "g_signal_handlers_disconnect_matched" );
}

static guint rec_g_signal_handlers_block_matched( gpointer aInstance, GSignalMatchType aMask,
                                                  guint aSignal, GQuark aDetail, GClosure* aClosure,
                                                  gpointer aFunc, gpointer aData )
{
    record( matched( "g_signal_handlers_block_matched", aInstance, aMask, aSignal, aDetail,
                     aClosure, aFunc, aData ) );
    return replyUint( "g_signal_handlers_block_matched" );
}

static void rec_g_signal_handler_disconnect( gpointer aInstance, gulong aId )
{
    record( { { "fn", "g_signal_handler_disconnect" }, { "instance", label( aInstance ) },
              { "handler_id", static_cast<uint64_t>( aId ) } } );
}

static gulong rec_g_signal_handler_find( gpointer aInstance, GSignalMatchType aMask, guint aSignal,
                                         GQuark aDetail, GClosure* aClosure, gpointer aFunc,
                                         gpointer aData )
{
    record( matched( "g_signal_handler_find", aInstance, aMask, aSignal, aDetail, aClosure, aFunc,
                     aData ) );
    return static_cast<gulong>( replyUlong( "g_signal_handler_find" ) );
}

static guint rec_g_signal_lookup( const gchar* aName, GType aType )
{
    record( { { "fn", "g_signal_lookup" }, { "name", hex( aName ) }, { "type", typeName( aType ) } } );
    return replyUint( "g_signal_lookup" );
}

static void rec_g_object_unref( gpointer aObject )
{
    record( { { "fn", "g_object_unref" }, { "object", label( aObject ) } } );
}

static gpointer rec_g_object_ref( gpointer aObject )
{
    // KiCad ignores the result, which GLib returns as its argument.
    record( { { "fn", "g_object_ref" }, { "object", label( aObject ) } } );
    return aObject;
}

static void rec_g_object_get( gpointer aObject, const gchar* aFirst, ... )
{
    va_list args;
    va_start( args, aFirst );
    JSON names = JSON::array();
    std::vector<gboolean*> outputs;

    // KiCad reads one gboolean property per call.
    for( const gchar* name = aFirst; name; name = va_arg( args, const gchar* ) )
    {
        names.push_back( hex( name ) );
        outputs.push_back( va_arg( args, gboolean* ) );
    }

    va_end( args );
    record( { { "fn", "g_object_get" }, { "object", label( aObject ) }, { "properties", names } } );

    for( gboolean* output : outputs )
    {
        // null: the property is not set (GLib warns and leaves the location unchanged).
        const JSON& reply = next( "g_object_get" );

        if( !reply.is_null() )
            *output = static_cast<gboolean>( integerIn( reply, INT32_MIN, INT32_MAX, "reply" ) );
    }
}

static void rec_g_object_set( gpointer aObject, const gchar* aFirst, ... )
{
    va_list args;
    va_start( args, aFirst );
    JSON values = JSON::array();

    // KiCad sets one enum property ("ellipsize") per call.
    for( const gchar* name = aFirst; name; name = va_arg( args, const gchar* ) )
        values.push_back( { { "name", hex( name ) }, { "value", va_arg( args, int ) } } );

    va_end( args );
    record( { { "fn", "g_object_set" }, { "object", label( aObject ) }, { "properties", values } } );
}

static void rec_g_list_free( GList* aList )
{
    record( { { "fn", "g_list_free" }, { "list", label( aList ) } } );
}

// ---- GTK ---------------------------------------------------------------------------------------

#define RECORD_HANDLE_0( NAME, TYPE )                                                              \
    static TYPE rec_##NAME()                                                                       \
    {                                                                                              \
        record( { { "fn", #NAME } } );                                                             \
        return static_cast<TYPE>( replyHandle( #NAME ) );                                          \
    }

#define RECORD_HANDLE_1( NAME, TYPE, ARG, KEY )                                                    \
    static TYPE rec_##NAME( ARG aArg )                                                             \
    {                                                                                              \
        record( { { "fn", #NAME }, { KEY, label( aArg ) } } );                                     \
        return static_cast<TYPE>( replyHandle( #NAME ) );                                          \
    }

#define RECORD_BOOL_1( NAME, ARG, KEY )                                                            \
    static gboolean rec_##NAME( ARG aArg )                                                         \
    {                                                                                              \
        record( { { "fn", #NAME }, { KEY, label( aArg ) } } );                                     \
        return replyBool( #NAME ) ? TRUE : FALSE;                                                  \
    }

#define RECORD_VOID_1( NAME, ARG, KEY )                                                            \
    static void rec_##NAME( ARG aArg ) { record( { { "fn", #NAME }, { KEY, label( aArg ) } } ); }

RECORD_HANDLE_0( gtk_widget_path_new, GtkWidgetPath* )
RECORD_HANDLE_0( gtk_style_context_new, GtkStyleContext* )
RECORD_HANDLE_0( gtk_settings_get_default, GtkSettings* )
RECORD_HANDLE_0( gtk_grab_get_current, GtkWidget* )
RECORD_HANDLE_0( gdk_display_get_default, GdkDisplay* )
RECORD_HANDLE_1( gtk_widget_get_window, GdkWindow*, GtkWidget*, "widget" )
RECORD_HANDLE_1( gtk_bin_get_child, GtkWidget*, GtkBin*, "bin" )
RECORD_HANDLE_1( gtk_cell_layout_get_area, GtkCellArea*, GtkCellLayout*, "cell_layout" )
RECORD_HANDLE_1( gtk_combo_box_get_popup_accessible, AtkObject*, GtkComboBox*, "combo_box" )
RECORD_HANDLE_1( gtk_accessible_get_widget, GtkWidget*, GtkAccessible*, "accessible" )
RECORD_HANDLE_1( gtk_menu_shell_get_selected_item, GtkWidget*, GtkMenuShell*, "menu_shell" )
RECORD_HANDLE_1( gtk_menu_get_attach_widget, GtkWidget*, GtkMenu*, "menu" )
RECORD_HANDLE_1( gtk_widget_get_display, GdkDisplay*, GtkWidget*, "widget" )
RECORD_HANDLE_1( gtk_tree_view_get_model, GtkTreeModel*, GtkTreeView*, "tree_view" )
RECORD_HANDLE_1( gtk_widget_get_toplevel, GtkWidget*, GtkWidget*, "widget" )
RECORD_HANDLE_1( gdk_x11_display_get_xdisplay, Display*, GdkDisplay*, "display" )
RECORD_HANDLE_1( gdk_window_get_display, GdkDisplay*, GdkWindow*, "window" )
RECORD_HANDLE_1( gdk_display_get_default_seat, GdkSeat*, GdkDisplay*, "display" )
RECORD_HANDLE_1( gdk_seat_get_pointer, GdkDevice*, GdkSeat*, "seat" )
RECORD_HANDLE_1( gdk_window_get_cursor, GdkCursor*, GdkWindow*, "window" )
RECORD_HANDLE_1( gdk_wayland_display_get_wl_display, struct wl_display*, GdkDisplay*, "display" )
RECORD_HANDLE_1( gdk_wayland_window_get_wl_surface, struct wl_surface*, GdkWindow*, "window" )
RECORD_HANDLE_1( gdk_wayland_device_get_wl_pointer, struct wl_pointer*, GdkDevice*, "device" )
RECORD_HANDLE_1( gdk_window_get_frame_clock, GdkFrameClock*, GdkWindow*, "window" )
RECORD_HANDLE_1( gdk_window_get_toplevel, GdkWindow*, GdkWindow*, "window" )

RECORD_BOOL_1( gtk_widget_get_mapped, GtkWidget*, "widget" )
RECORD_BOOL_1( gtk_window_is_active, GtkWindow*, "window" )
RECORD_BOOL_1( gtk_widget_get_realized, GtkWidget*, "widget" )
RECORD_BOOL_1( gtk_widget_get_visible, GtkWidget*, "widget" )
RECORD_BOOL_1( gtk_widget_get_double_buffered, GtkWidget*, "widget" )
RECORD_BOOL_1( gdk_window_ensure_native, GdkWindow*, "window" )
RECORD_BOOL_1( gdk_window_is_viewable, GdkWindow*, "window" )

RECORD_VOID_1( gdk_rgba_free, GdkRGBA*, "rgba" )
RECORD_VOID_1( gtk_widget_path_free, GtkWidgetPath*, "path" )
RECORD_VOID_1( gtk_window_present, GtkWindow*, "window" )
RECORD_VOID_1( gtk_im_context_focus_out, GtkIMContext*, "context" )
RECORD_VOID_1( gtk_widget_queue_resize, GtkWidget*, "widget" )
RECORD_VOID_1( gtk_widget_queue_draw, GtkWidget*, "widget" )
RECORD_VOID_1( gtk_widget_realize, GtkWidget*, "widget" )
RECORD_VOID_1( gdk_event_free, GdkEvent*, "event" )
RECORD_VOID_1( gdk_window_show_unraised, GdkWindow*, "window" )
RECORD_VOID_1( gdk_display_flush, GdkDisplay*, "display" )

static gint rec_gtk_widget_path_append_type( GtkWidgetPath* aPath, GType aType )
{
    // KiCad ignores the returned position.
    record( { { "fn", "gtk_widget_path_append_type" }, { "path", label( aPath ) },
              { "type", typeName( aType ) } } );
    return 0;
}

static void rec_gtk_widget_path_iter_set_object_name( GtkWidgetPath* aPath, gint aPos,
                                                      const char* aName )
{
    record( { { "fn", "gtk_widget_path_iter_set_object_name" }, { "path", label( aPath ) },
              { "pos", aPos }, { "name", hex( aName ) } } );
}

static void rec_gtk_widget_path_iter_add_class( GtkWidgetPath* aPath, gint aPos, const gchar* aName )
{
    record( { { "fn", "gtk_widget_path_iter_add_class" }, { "path", label( aPath ) },
              { "pos", aPos }, { "name", hex( aName ) } } );
}

static void rec_gtk_style_context_set_path( GtkStyleContext* aContext, GtkWidgetPath* aPath )
{
    record( { { "fn", "gtk_style_context_set_path" }, { "context", label( aContext ) },
              { "path", label( aPath ) } } );
}

static void rec_gtk_style_context_set_state( GtkStyleContext* aContext, GtkStateFlags aFlags )
{
    record( { { "fn", "gtk_style_context_set_state" }, { "context", label( aContext ) },
              { "flags", static_cast<int>( aFlags ) } } );
}

static void rec_gtk_style_context_get( GtkStyleContext* aContext, GtkStateFlags aState, ... )
{
    va_list args;
    va_start( args, aState );
    JSON names = JSON::array();
    std::vector<GdkRGBA**> outputs;

    // KiCad reads one GdkRGBA property per call.
    for( const char* name = va_arg( args, const char* ); name; name = va_arg( args, const char* ) )
    {
        names.push_back( hex( name ) );
        outputs.push_back( va_arg( args, GdkRGBA** ) );
    }

    va_end( args );
    record( { { "fn", "gtk_style_context_get" }, { "context", label( aContext ) },
              { "state", static_cast<int>( aState ) }, { "properties", names } } );

    for( GdkRGBA** output : outputs )
    {
        const JSON& reply = next( "gtk_style_context_get" );

        // KiCad dereferences the boxed copy GTK stores, so a null one is undefined.
        if( reply.is_null() )
            refuse( "undefined: gtk_style_context_get stored a null GdkRGBA" );

        if( !reply.is_object() || reply.size() != 2 || !reply.contains( "handle" )
            || !reply.contains( "rgba" ) || !reply["rgba"].is_array() || reply["rgba"].size() != 4 )
        {
            badReply( "gtk_style_context_get" );
        }

        GdkRGBA* rgba = allocate<GdkRGBA>( handleOf( reply["handle"], "reply" ) );
        rgba->red = doubleOf( reply["rgba"][0], "reply" );
        rgba->green = doubleOf( reply["rgba"][1], "reply" );
        rgba->blue = doubleOf( reply["rgba"][2], "reply" );
        rgba->alpha = doubleOf( reply["rgba"][3], "reply" );
        *output = rgba;
    }
}

static void rec_gtk_window_set_type_hint( GtkWindow* aWindow, GdkWindowTypeHint aHint )
{
    record( { { "fn", "gtk_window_set_type_hint" }, { "window", label( aWindow ) },
              { "hint", static_cast<int>( aHint ) } } );
}

static void rec_gtk_window_set_gravity( GtkWindow* aWindow, GdkGravity aGravity )
{
    record( { { "fn", "gtk_window_set_gravity" }, { "window", label( aWindow ) },
              { "gravity", static_cast<int>( aGravity ) } } );
}

static GdkGravity rec_gtk_window_get_gravity( GtkWindow* aWindow )
{
    record( { { "fn", "gtk_window_get_gravity" }, { "window", label( aWindow ) } } );
    return static_cast<GdkGravity>( replyInt( "gtk_window_get_gravity" ) );
}

static const gchar* rec_gtk_check_version( guint aMajor, guint aMinor, guint aMicro )
{
    record( { { "fn", "gtk_check_version" }, { "major", aMajor }, { "minor", aMinor },
              { "micro", aMicro } } );
    // null: compatible; otherwise GTK's message (KiCad only tests for null).
    return replyBool( "gtk_check_version" ) ? nullptr : "GTK version too old";
}

static void rec_gtk_container_foreach( GtkContainer* aContainer, GtkCallback aCallback,
                                       gpointer aData )
{
    record( { { "fn", "gtk_container_foreach" }, { "container", label( aContainer ) },
              { "callback", callbackJson( reinterpret_cast<const void*>( aCallback ) ) },
              { "data", label( aData ) } } );
    const JSON& reply = next( "gtk_container_foreach" );

    if( !reply.is_array() || reply.size() > 8 )
        badReply( "gtk_container_foreach" );

    // GTK calls the callback for each child, in order.
    for( const JSON& child : reply )
        aCallback( static_cast<GtkWidget*>( pointer( handleOf( child, "reply" ) ) ), aData );
}

static GList* rec_gtk_cell_layout_get_cells( GtkCellLayout* aLayout )
{
    record( { { "fn", "gtk_cell_layout_get_cells" }, { "cell_layout", label( aLayout ) } } );
    const JSON& reply = next( "gtk_cell_layout_get_cells" );

    if( reply.is_null() )
        return nullptr;

    if( !reply.is_object() || reply.size() != 2 || !reply.contains( "handle" )
        || !reply.contains( "data" ) )
    {
        badReply( "gtk_cell_layout_get_cells" );
    }

    GList* list = allocate<GList>( handleOf( reply["handle"], "reply" ) );
    list->data = reply["data"].is_null() ? nullptr : pointer( handleOf( reply["data"], "reply" ) );
    return list;
}

static gint rec_gtk_widget_get_scale_factor( GtkWidget* aWidget )
{
    record( { { "fn", "gtk_widget_get_scale_factor" }, { "widget", label( aWidget ) } } );
    return replyInt( "gtk_widget_get_scale_factor" );
}

static void rec_gtk_scrolled_window_set_overlay_scrolling( GtkScrolledWindow* aWindow,
                                                           gboolean aOverlay )
{
    record( { { "fn", "gtk_scrolled_window_set_overlay_scrolling" },
              { "scrolled_window", label( aWindow ) }, { "overlay", aOverlay } } );
}

static void rec_gtk_menu_shell_activate_item( GtkMenuShell* aShell, GtkWidget* aItem,
                                              gboolean aForceDeactivate )
{
    record( { { "fn", "gtk_menu_shell_activate_item" }, { "menu_shell", label( aShell ) },
              { "menu_item", label( aItem ) }, { "force_deactivate", aForceDeactivate } } );
}

static GdkEvent* eventOf( const JSON& aValue, const char* aWhat )
{
    if( !aValue.is_object() || aValue.size() != 4 || !aValue.contains( "handle" )
        || !aValue.contains( "type" ) || !aValue.contains( "keyval" ) || !aValue.contains( "state" ) )
    {
        refuse( std::string( "invalid " ) + aWhat );
    }

    GdkEvent* event = allocate<GdkEvent>( handleOf( aValue["handle"], aWhat ) );
    // The GdkEventKey members KiCad reads, written through that member of the union.
    event->key.type = static_cast<GdkEventType>( integerIn( aValue["type"], -1, 47, aWhat ) );
    event->key.keyval = static_cast<guint>( unsignedIn( aValue["keyval"], UINT32_MAX, aWhat ) );
    event->key.state = static_cast<guint>( unsignedIn( aValue["state"], UINT32_MAX, aWhat ) );
    return event;
}

static GdkEvent* rec_gtk_get_current_event()
{
    record( { { "fn", "gtk_get_current_event" } } );
    const JSON& reply = next( "gtk_get_current_event" );

    if( reply.is_null() )
        return nullptr;

    return eventOf( reply, "reply" );
}

static void rec_gtk_file_chooser_set_local_only( GtkFileChooser* aChooser, gboolean aLocalOnly )
{
    record( { { "fn", "gtk_file_chooser_set_local_only" }, { "chooser", label( aChooser ) },
              { "local_only", aLocalOnly } } );
}

static gint rec_gtk_tree_view_column_get_fixed_width( GtkTreeViewColumn* aColumn )
{
    record( { { "fn", "gtk_tree_view_column_get_fixed_width" }, { "column", label( aColumn ) } } );
    return replyInt( "gtk_tree_view_column_get_fixed_width" );
}

static GtkTreeViewColumn* rec_gtk_tree_view_get_column( GtkTreeView* aView, gint aIndex )
{
    record( { { "fn", "gtk_tree_view_get_column" }, { "tree_view", label( aView ) },
              { "n", aIndex } } );
    return static_cast<GtkTreeViewColumn*>( replyHandle( "gtk_tree_view_get_column" ) );
}

static void rec_gtk_tree_view_scroll_to_cell( GtkTreeView* aView, GtkTreePath* aPath,
                                              GtkTreeViewColumn* aColumn, gboolean aUseAlign,
                                              gfloat aRowAlign, gfloat aColAlign )
{
    uint32_t row, col;
    std::memcpy( &row, &aRowAlign, sizeof( row ) );
    std::memcpy( &col, &aColAlign, sizeof( col ) );
    record( { { "fn", "gtk_tree_view_scroll_to_cell" }, { "tree_view", label( aView ) },
              { "path", label( aPath ) }, { "column", label( aColumn ) },
              { "use_align", aUseAlign }, { "row_align", row }, { "col_align", col } } );
}

static gboolean rec_gtk_widget_translate_coordinates( GtkWidget* aSource, GtkWidget* aDest,
                                                      gint aX, gint aY, gint* aDestX, gint* aDestY )
{
    record( { { "fn", "gtk_widget_translate_coordinates" }, { "src_widget", label( aSource ) },
              { "dest_widget", label( aDest ) }, { "src_x", aX }, { "src_y", aY } } );
    const JSON& reply = next( "gtk_widget_translate_coordinates" );

    // false: no common ancestor; GTK returns FALSE without storing, and KiCad then reads its
    // uninitialised wx, wy.
    if( reply.is_boolean() && !reply.get<bool>() )
        refuse( "undefined: gtk_widget_translate_coordinates left the coordinates indeterminate" );

    if( !reply.is_array() || reply.size() != 2 )
        badReply( "gtk_widget_translate_coordinates" );

    *aDestX = static_cast<gint>( integerIn( reply[0], INT32_MIN, INT32_MAX, "reply" ) );
    *aDestY = static_cast<gint>( integerIn( reply[1], INT32_MIN, INT32_MAX, "reply" ) );

    // wl_fixed_from_int( aX + wx ) and ( aY + wy ): int additions, then i * 256.
    if( g.warping )
    {
        for( const auto& [a, b] : { std::pair<int, int>{ g.warpX, *aDestX }, std::pair<int, int>{ g.warpY, *aDestY } } )
        {
            const int64_t sum = static_cast<int64_t>( a ) + b;

            if( sum < INT32_MIN || sum > INT32_MAX || sum * 256 < INT32_MIN || sum * 256 > INT32_MAX )
                refuse( "undefined: signed overflow in the cursor position hint" );
        }
    }

    return TRUE;
}

static void rec_gtk_widget_set_double_buffered( GtkWidget* aWidget, gboolean aValue )
{
    record( { { "fn", "gtk_widget_set_double_buffered" }, { "widget", label( aWidget ) },
              { "double_buffered", aValue } } );
}

static void rec_gtk_widget_set_app_paintable( GtkWidget* aWidget, gboolean aValue )
{
    record( { { "fn", "gtk_widget_set_app_paintable" }, { "widget", label( aWidget ) },
              { "app_paintable", aValue } } );
}

// ---- GDK ---------------------------------------------------------------------------------------

static gint rec_gdk_window_get_origin( GdkWindow* aWindow, gint* aX, gint* aY )
{
    // KiCad ignores the returned value; GDK stores both coordinates.
    record( { { "fn", "gdk_window_get_origin" }, { "window", label( aWindow ) } } );
    const std::vector<int> point = replyInts( "gdk_window_get_origin", 2 );
    *aX = point[0];
    *aY = point[1];
    g.originX = point[0];
    g.originY = point[1];
    return 1;
}

static void rec_gdk_window_get_frame_extents( GdkWindow* aWindow, GdkRectangle* aRect )
{
    record( { { "fn", "gdk_window_get_frame_extents" }, { "window", label( aWindow ) } } );
    const std::vector<int> rect = replyInts( "gdk_window_get_frame_extents", 4 );
    *aRect = { rect[0], rect[1], rect[2], rect[3] };
    g.frameX = rect[0];
    g.frameY = rect[1];
}

static Window rec_gdk_x11_window_get_xid( GdkWindow* aWindow )
{
    record( { { "fn", "gdk_x11_window_get_xid" }, { "window", label( aWindow ) } } );
    return static_cast<Window>( replyUlong( "gdk_x11_window_get_xid" ) );
}

static void rec_gdk_wayland_window_set_application_id( GdkWindow* aWindow, const char* aId )
{
    record( { { "fn", "gdk_wayland_window_set_application_id" }, { "window", label( aWindow ) },
              { "application_id", hex( aId ) } } );
}

static GdkMonitor* rec_gdk_display_get_monitor_at_window( GdkDisplay* aDisplay, GdkWindow* aWindow )
{
    record( { { "fn", "gdk_display_get_monitor_at_window" }, { "display", label( aDisplay ) },
              { "window", label( aWindow ) } } );
    return static_cast<GdkMonitor*>( replyHandle( "gdk_display_get_monitor_at_window" ) );
}

static int rec_gdk_monitor_get_refresh_rate( GdkMonitor* aMonitor )
{
    record( { { "fn", "gdk_monitor_get_refresh_rate" }, { "monitor", label( aMonitor ) } } );
    return replyInt( "gdk_monitor_get_refresh_rate" );
}

static gboolean rec_gdk_event_get_keyval( const GdkEvent* aEvent, guint* aKeyval )
{
    record( { { "fn", "gdk_event_get_keyval" }, { "event", label( aEvent ) } } );
    // null: not a key event (FALSE, nothing stored); otherwise the key value stored.
    const JSON& reply = next( "gdk_event_get_keyval" );

    if( reply.is_null() )
        return FALSE;

    *aKeyval = static_cast<guint>( unsignedIn( reply, UINT32_MAX, "reply" ) );
    return TRUE;
}

static GdkWindow* rec_gdk_device_get_window_at_position( GdkDevice* aDevice, gint* aX, gint* aY )
{
    record( { { "fn", "gdk_device_get_window_at_position" }, { "device", label( aDevice ) },
              { "win_x", aX != nullptr }, { "win_y", aY != nullptr } } );
    return static_cast<GdkWindow*>( replyHandle( "gdk_device_get_window_at_position" ) );
}

static GdkCursor* rec_gdk_cursor_new_for_display( GdkDisplay* aDisplay, GdkCursorType aType )
{
    record( { { "fn", "gdk_cursor_new_for_display" }, { "display", label( aDisplay ) },
              { "cursor_type", static_cast<int>( aType ) } } );
    return static_cast<GdkCursor*>( replyHandle( "gdk_cursor_new_for_display" ) );
}

static void rec_gdk_window_set_cursor( GdkWindow* aWindow, GdkCursor* aCursor )
{
    record( { { "fn", "gdk_window_set_cursor" }, { "window", label( aWindow ) },
              { "cursor", label( aCursor ) } } );
}

static void rec_gdk_window_get_geometry( GdkWindow* aWindow, gint* aX, gint* aY, gint* aWidth,
                                         gint* aHeight )
{
    record( { { "fn", "gdk_window_get_geometry" }, { "window", label( aWindow ) } } );
    const std::vector<int> rect = replyInts( "gdk_window_get_geometry", 4 );
    *aX = rect[0];
    *aY = rect[1];
    *aWidth = rect[2];
    *aHeight = rect[3];
}

static void rec_gdk_window_set_background_rgba( GdkWindow* aWindow, const GdkRGBA* aRgba )
{
    record( { { "fn", "gdk_window_set_background_rgba" }, { "window", label( aWindow ) },
              { "rgba", { bits( aRgba->red ), bits( aRgba->green ), bits( aRgba->blue ),
                          bits( aRgba->alpha ) } } } );
}

// ---- X11 ---------------------------------------------------------------------------------------

static XClassHint* rec_XAllocClassHint()
{
    record( { { "fn", "XAllocClassHint" } } );
    const JSON& reply = next( "XAllocClassHint" );

    if( reply.is_null() )
        return nullptr;

    return allocate<XClassHint>( handleOf( reply, "reply" ) );
}

static int rec_XSetClassHint( Display* aDisplay, Window aWindow, XClassHint* aHints )
{
    if( !aDisplay )
        refuse( "undefined: XSetClassHint on a null Display" );

    record( { { "fn", "XSetClassHint" }, { "display", label( aDisplay ) },
              { "window", static_cast<uint64_t>( aWindow ) }, { "hints", label( aHints ) },
              { "res_name", hex( aHints->res_name ) }, { "res_class", hex( aHints->res_class ) } } );
    // KiCad ignores the result.
    return 1;
}

static int rec_XFree( void* aData )
{
    record( { { "fn", "XFree" }, { "data", label( aData ) } } );
    return 1;
}

static int rec_XSetWindowBackgroundPixmap( Display* aDisplay, Window aWindow, Pixmap aPixmap )
{
    if( !aDisplay )
        refuse( "undefined: XSetWindowBackgroundPixmap on a null Display" );

    record( { { "fn", "XSetWindowBackgroundPixmap" }, { "display", label( aDisplay ) },
              { "window", static_cast<uint64_t>( aWindow ) },
              { "pixmap", static_cast<uint64_t>( aPixmap ) } } );
    return 1;
}

// ---- dlfcn ------------------------------------------------------------------------------------

static void* rec_dlsym( void* aHandle, const char* aSymbol )
{
    record( { { "fn", "dlsym" }, { "handle", aHandle == RTLD_DEFAULT ? JSON( "RTLD_DEFAULT" ) : JSON() },
              { "symbol", hex( aSymbol ) } } );

    if( !replyBool( "dlsym" ) )
        return nullptr;

    const std::string symbol = aSymbol;

    if( symbol == "webkit_web_view_get_context" )
        return reinterpret_cast<void*>( &webkitGetContext );

    if( symbol == "webkit_web_context_get_website_data_manager" )
        return reinterpret_cast<void*>( &webkitGetDataManager );

    if( symbol == "webkit_website_data_manager_clear" )
        return reinterpret_cast<void*>( &webkitClear );

    refuse( "undefined: unknown symbol" );
}

// ---- The case runner ---------------------------------------------------------------------------

namespace
{
bool hasKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    bool ok = aInput.is_object() && aInput.size() == aFields.size();

    for( const char* field : aFields )
        ok = ok && aInput.contains( field );

    return ok;
}

void requireKeys( const JSON& aInput, std::initializer_list<const char*> aFields, const char* aWhere )
{
    if( !hasKeys( aInput, aFields ) )
        refuse( std::string( "unexpected or missing field: " ) + aWhere );
}

bool boolOf( const JSON& aValue, const char* aWhat )
{
    if( !aValue.is_boolean() )
        refuse( std::string( "invalid " ) + aWhat );

    return aValue.get<bool>();
}

int intOf( const JSON& aValue, const char* aWhat )
{
    return static_cast<int>( integerIn( aValue, INT32_MIN, INT32_MAX, aWhat ) );
}

wxString unitsOf( const JSON& aValue, const char* aWhat )
{
    if( !aValue.is_array() || aValue.size() > MAX_UNITS )
        refuse( std::string( "invalid " ) + aWhat );

    std::wstring text;

    for( const JSON& unit : aValue )
        text.push_back( static_cast<wchar_t>( integerIn( unit, INT32_MIN, INT32_MAX, aWhat ) ) );

    return wxString( text.data(), text.size() );
}

JSON point( const wxPoint& aPoint )
{
    return JSON::array( { aPoint.x, aPoint.y } );
}

JSON handleJson( const void* aPointer )
{
    return label( aPointer );
}

/// *aHandle: a handle the script supplied (the Wayland surface), or the X11 branch's XID cast
/// to a pointer, reported as its value.
JSON nativeHandle( const void* aPointer )
{
    if( !aPointer )
        return nullptr;

    const uintptr_t address = reinterpret_cast<uintptr_t>( aPointer );
    const uintptr_t arena = reinterpret_cast<uintptr_t>( g_arena );

    if( address > arena && address <= arena + MAX_HANDLE )
        return static_cast<int64_t>( address - arena );

    return { { "value", static_cast<uint64_t>( address ) } };
}

/// Ends a case. A canvas overlay the case did not delete is released, not destroyed: its
/// destructor's calls belong to no step.
void discard()
{
    for( auto& [id, object] : g.objects )
    {
        if( dynamic_cast<CANVAS_OVERLAY*>( object.get() ) )
            (void) object.release();
    }

    g.quiet = true;
    g = STATE();
}

/// The file-static state of ui.cpp, as the process starts.
void resetStatics()
{
    s_warped_from = wxPoint();
    s_warped_to = wxPoint();
    s_wl_initialized = false;
    s_wl_compositor = NULL;
    s_wl_pointer_constraints = NULL;
    s_wl_confined_pointer = NULL;
    s_wl_confinement_region = NULL;
    s_wl_locked_flag = false;
    s_wl_locked_pointer = NULL;
    s_after_paint_handler_id = 0;
}

JSON statics()
{
    return { { "warped_from", point( s_warped_from ) },
             { "warped_to", point( s_warped_to ) },
             { "wl_initialized", s_wl_initialized },
             { "wl_compositor", handleJson( s_wl_compositor ) },
             { "wl_pointer_constraints", handleJson( s_wl_pointer_constraints ) },
             { "wl_confined_pointer", handleJson( s_wl_confined_pointer ) },
             { "wl_confinement_region", handleJson( s_wl_confinement_region ) },
             { "wl_locked_flag", s_wl_locked_flag },
             { "wl_locked_pointer", handleJson( s_wl_locked_pointer ) },
             { "after_paint_handler_id", s_after_paint_handler_id } };
}

void recordAssert( const wxString&, int, const wxString& aFunction, const wxString& aCondition,
                   const wxString& aMessage )
{
    record( { { "fn", "wxOnAssert" },
              { "function", std::string( aFunction.utf8_str() ) },
              { "condition", std::string( aCondition.utf8_str() ) },
              { "message", std::string( aMessage.utf8_str() ) } } );
}

void readObjects( const JSON& aObjects )
{
    if( !aObjects.is_object() || aObjects.size() > MAX_OBJECTS )
        refuse( "invalid objects" );

    for( const auto& [key, value] : aObjects.items() )
    {
        int64_t id = 0;

        if( key.empty() || key.size() > 6 || key[0] == '0' )
            refuse( "invalid objects" );

        for( char c : key )
        {
            if( c < '0' || c > '9' )
                refuse( "invalid objects" );

            id = id * 10 + ( c - '0' );
        }

        if( id < MIN_OBJECT || id > MAX_OBJECT )
            refuse( "invalid objects" );

        requireKeys( value, { "widget", "parent", "children", "top_level", "im_context" }, "object" );
        auto object = std::make_unique<ORACLE_WINDOW>();
        object->m_id = id;
        object->m_widget = value["widget"].is_null()
                                   ? nullptr
                                   : static_cast<GtkWidget*>( pointer( handleOf( value["widget"], "object" ) ) );
        object->m_imContext = value["im_context"].is_null()
                                      ? nullptr
                                      : static_cast<GtkIMContext*>( pointer( handleOf( value["im_context"], "object" ) ) );
        object->m_topLevel = boolOf( value["top_level"], "object" );
        g.labels[object.get()] = id;
        g.objects[id] = std::move( object );
    }

    // Parents and children name objects of the script.
    for( const auto& [key, value] : aObjects.items() )
    {
        ORACLE_WINDOW* object = g.objects[std::stoll( key )].get();
        object->m_parent = objectOf( value["parent"], "object", true );

        if( !value["children"].is_array() || value["children"].size() > 8 )
            refuse( "invalid object" );

        for( const JSON& child : value["children"] )
            object->m_children.push_back( objectOf( child, "object", false ) );
    }
}

void readReplies( const JSON& aReplies )
{
    if( !aReplies.is_object() )
        refuse( "invalid replies" );

    for( const auto& [name, queue] : aReplies.items() )
    {
        if( !queue.is_array() || queue.size() > MAX_REPLIES )
            refuse( "invalid replies" );
    }

    g.replies = aReplies;
}

JSON colourInput( const JSON& aArgs, const char* aKey )
{
    return aArgs[aKey];
}

/// One KIPLATFORM call.
JSON call( const std::string& aName, const JSON& aArgs )
{
    using namespace KIPLATFORM;
    JSON out = JSON::object();

    if( aName == "IsDarkTheme" )
    {
        requireKeys( aArgs, {}, "args" );
        out["returned"] = UI::IsDarkTheme();
    }
    else if( aName == "GetDialogBGColour" )
    {
        requireKeys( aArgs, {}, "args" );
        out["returned"] = colourJson( UI::GetDialogBGColour() );
    }
    else if( aName == "GetInfoBarColours" )
    {
        requireKeys( aArgs, { "fg", "bg" }, "args" );
        ::wxColour fg = colourOf( aArgs["fg"], "fg" );
        ::wxColour bg = colourOf( aArgs["bg"], "bg" );
        UI::GetInfoBarColours( fg, bg );
        out["returned"] = nullptr;
        out["fg"] = colourJson( fg );
        out["bg"] = colourJson( bg );
    }
    else if( aName == "CreateCanvasOverlay" )
    {
        requireKeys( aArgs, { "canvas" }, "args" );
        ORACLE_WINDOW* canvas = objectOf( aArgs["canvas"], "aCanvas", true );
        g.nullCanvas = !canvas;
        ORACLE_WINDOW* overlay = UI::CreateCanvasOverlay( canvas );

        if( overlay )
        {
            const int64_t id = overlay->m_id;
            g.objects[id].reset( overlay );
            out["returned"] = id;
        }
        else
        {
            out["returned"] = nullptr;
        }
    }
    else if( aName == "ForceFocus" || aName == "GetRestorablePosition" || aName == "GetPixelScaleFactor"
             || aName == "GetContentScaleFactor" || aName == "GetDisplayRefreshRate"
             || aName == "GetUnobscuredSize" || aName == "RebindOnRealize"
             || aName == "InfiniteDragPrepareWindow" )
    {
        requireKeys( aArgs, { "window" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "aWindow", false );

        if( aName == "ForceFocus" )
        {
            UI::ForceFocus( window );
            out["returned"] = nullptr;
        }
        else if( aName == "GetRestorablePosition" )
        {
            g.restoring = true;
            out["returned"] = point( UI::GetRestorablePosition( window ) );
        }
        else if( aName == "GetPixelScaleFactor" )
        {
            out["returned"] = bits( UI::GetPixelScaleFactor( window ) );
        }
        else if( aName == "GetContentScaleFactor" )
        {
            out["returned"] = bits( UI::GetContentScaleFactor( window ) );
        }
        else if( aName == "GetDisplayRefreshRate" )
        {
            out["returned"] = bits( UI::GetDisplayRefreshRate( window ) );
        }
        else if( aName == "GetUnobscuredSize" )
        {
            g.unobscuring = true;
            const wxSize size = UI::GetUnobscuredSize( window );
            out["returned"] = JSON::array( { size.x, size.y } );
        }
        else if( aName == "RebindOnRealize" )
        {
            UI::RebindOnRealize( window );
            out["returned"] = nullptr;
        }
        else
        {
            out["returned"] = UI::InfiniteDragPrepareWindow( window );
        }
    }
    else if( aName == "IsWindowActive" || aName == "StabilizeWindowPosition"
             || aName == "ImeNotifyCancelComposition" || aName == "PrepareForExternalRendering"
             || aName == "KeepAboveExternalRendering" || aName == "CancelPendingScroll"
             || aName == "ReparentModal" || aName == "FixupCancelButtonCmdKeyCollision"
             || aName == "SetFloatLevel" || aName == "ReleaseChildWindow" )
    {
        requireKeys( aArgs, { "window" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "aWindow", true );
        out["returned"] = nullptr;

        if( aName == "IsWindowActive" )
            out["returned"] = UI::IsWindowActive( window );
        else if( aName == "StabilizeWindowPosition" )
            UI::StabilizeWindowPosition( window );
        else if( aName == "ImeNotifyCancelComposition" )
            UI::ImeNotifyCancelComposition( window );
        else if( aName == "PrepareForExternalRendering" )
            UI::PrepareForExternalRendering( window );
        else if( aName == "KeepAboveExternalRendering" )
            UI::KeepAboveExternalRendering( window );
        else if( aName == "CancelPendingScroll" )
            UI::CancelPendingScroll( window );
        else if( aName == "ReparentModal" )
            UI::ReparentModal( window );
        else if( aName == "FixupCancelButtonCmdKeyCollision" )
            UI::FixupCancelButtonCmdKeyCollision( window );
        else if( aName == "SetFloatLevel" )
            UI::SetFloatLevel( window );
        else
            UI::ReleaseChildWindow( window );
    }
    else if( aName == "ReparentWindow" )
    {
        requireKeys( aArgs, { "window", "parent" }, "args" );
        UI::ReparentWindow( objectOf( aArgs["window"], "aWindow", true ),
                            objectOf( aArgs["parent"], "aParent", true ) );
        out["returned"] = nullptr;
    }
    else if( aName == "ImmControl" )
    {
        requireKeys( aArgs, { "window", "enable" }, "args" );
        UI::ImmControl( objectOf( aArgs["window"], "aWindow", true ), boolOf( aArgs["enable"], "enable" ) );
        out["returned"] = nullptr;
    }
    else if( aName == "SetOverlayScrolling" )
    {
        requireKeys( aArgs, { "window", "overlay" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "aWindow", false );
        UI::SetOverlayScrolling( window, boolOf( aArgs["overlay"], "overlay" ) );
        out["returned"] = nullptr;
    }
    else if( aName == "SetWMClass" )
    {
        requireKeys( aArgs, { "window", "class" }, "args" );
        ORACLE_WINDOW*  window = objectOf( aArgs["window"], "aWindow", true );
        const wxString text = unitsOf( aArgs["class"], "class" );
        UI::SetWMClass( window, text );
        out["returned"] = nullptr;
    }
    else if( aName == "IsStockCursorOk" )
    {
        requireKeys( aArgs, { "cursor" }, "args" );
        const int cursor = static_cast<int>( integerIn( aArgs["cursor"], wxCURSOR_NONE, wxCURSOR_MAX - 1, "cursor" ) );
        out["returned"] = UI::IsStockCursorOk( static_cast<wxStockCursor>( cursor ) );
    }
    else if( aName == "LargeChoiceBoxHack" || aName == "EllipsizeChoiceBox" )
    {
        requireKeys( aArgs, { "choice" }, "args" );
        ORACLE_WINDOW* choice = objectOf( aArgs["choice"], "aChoice", false );

        if( aName == "LargeChoiceBoxHack" )
            UI::LargeChoiceBoxHack( choice );
        else
            UI::EllipsizeChoiceBox( choice );

        out["returned"] = nullptr;
    }
    else if( aName == "AllowIconsInMenus" || aName == "SupportsKeyState" || aName == "GetMousePosition"
             || aName == "InfiniteDragReleaseWindow" || aName == "GetNativePopupDismissalEvent"
             || aName == "IsNativeTouchpadGestureAvailable" )
    {
        requireKeys( aArgs, {}, "args" );

        if( aName == "AllowIconsInMenus" )
        {
            out["returned"] = UI::AllowIconsInMenus();
        }
        else if( aName == "SupportsKeyState" )
        {
            out["returned"] = UI::SupportsKeyState();
        }
        else if( aName == "GetMousePosition" )
        {
            out["returned"] = point( UI::GetMousePosition() );
        }
        else if( aName == "InfiniteDragReleaseWindow" )
        {
            UI::InfiniteDragReleaseWindow();
            out["returned"] = nullptr;
        }
        else if( aName == "GetNativePopupDismissalEvent" )
        {
            const wxKeyEvent key = UI::GetNativePopupDismissalEvent();
            out["returned"] = { { "key_code", key.m_keyCode },
                                { "shift", key.ShiftDown() },
                                { "control", key.RawControlDown() },
                                { "alt", key.AltDown() },
                                { "meta", key.MetaDown() } };
        }
        else
        {
            out["returned"] = UI::IsNativeTouchpadGestureAvailable();
        }
    }
    else if( aName == "PrepareChoicePopup" )
    {
        requireKeys( aArgs, { "control" }, "args" );
        ORACLE_WINDOW* control = objectOf( aArgs["control"], "aControl", true );
        g.nullControl = !control;
        out["returned"] = UI::PrepareChoicePopup( control );
    }
    else if( aName == "WarpPointer" )
    {
        requireKeys( aArgs, { "window", "x", "y" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "aWindow", false );
        g.warping = true;
        g.warpX = intOf( aArgs["x"], "x" );
        g.warpY = intOf( aArgs["y"], "y" );
        out["returned"] = UI::WarpPointer( window, g.warpX, g.warpY );
    }
    else if( aName == "AllowNetworkFileSystems" )
    {
        requireKeys( aArgs, { "dialog" }, "args" );
        UI::AllowNetworkFileSystems( objectOf( aArgs["dialog"], "aDialog", false ) );
        out["returned"] = nullptr;
    }
    else if( aName == "GetColumnWidth" )
    {
        requireKeys( aArgs, { "column" }, "args" );
        out["returned"] = UI::GetColumnWidth( objectOf( aArgs["column"], "aColumn", false ) );
    }
    else if( aName == "GetNativeWindowHandles" )
    {
        requireKeys( aArgs, { "window", "display_type" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "aWindow", true );
        const bool     wantType = boolOf( aArgs["display_type"], "display_type" );
        void*          handle = pointer( 1 );
        void*          display = pointer( 1 );
        int            type = -1;
        UI::GetNativeWindowHandles( window, &handle, &display, wantType ? &type : nullptr );
        out["returned"] = nullptr;
        out["handle"] = nativeHandle( handle );
        out["display"] = handleJson( display );
        out["display_type"] = wantType ? JSON( type ) : JSON();
    }
    else if( aName == "CreateTouchpadGestureHandler" )
    {
        requireKeys( aArgs, { "window", "callback" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "aInputWindow", true );
        UI::TOUCHPAD_GESTURE_CALLBACK callback;

        if( boolOf( aArgs["callback"], "callback" ) )
            callback = []( const UI::TOUCHPAD_GESTURE& ) {};

        std::unique_ptr<UI::TOUCHPAD_GESTURE_HANDLER> handler =
                UI::CreateTouchpadGestureHandler( window, callback );
        out["returned"] = handler ? JSON( "handler" ) : JSON();
    }
    else if( aName == "SaveCookies" || aName == "LoadCookies" )
    {
        requireKeys( aArgs, { "webview", "file" }, "args" );
        ORACLE_WINDOW* view = objectOf( aArgs["webview"], "aWebView", true );
        const wxString file = unitsOf( aArgs["file"], "file" );
        out["returned"] = aName == "SaveCookies" ? WEBVIEW::SaveCookies( view, file )
                                                 : WEBVIEW::LoadCookies( view, file );
    }
    else if( aName == "DeleteCookies" )
    {
        requireKeys( aArgs, { "webview" }, "args" );
        out["returned"] = WEBVIEW::DeleteCookies( objectOf( aArgs["webview"], "aWebView", true ) );
    }
    else if( aName == "Raise" )
    {
        requireKeys( aArgs, { "window" }, "args" );
        objectOf( aArgs["window"], "window", false )->Raise();
        out["returned"] = nullptr;
    }
    else if( aName == "Show" )
    {
        requireKeys( aArgs, { "window", "show" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "window", false );
        out["returned"] = window->Show( boolOf( aArgs["show"], "show" ) );
    }
    else if( aName == "emit" )
    {
        requireKeys( aArgs, { "handler_id", "event" }, "args" );
        const gulong id = static_cast<gulong>( unsignedIn( aArgs["handler_id"], UINT64_MAX, "handler_id" ) );
        const auto   it = g.connections.find( id );

        if( it == g.connections.end() )
            refuse( "unknown handler_id" );

        const STATE::CONNECTION connection = it->second;
        const bool              isEvent = connection.handler == "onChoicePopupEvent";

        if( isEvent == aArgs["event"].is_null() )
            refuse( "invalid event" );

        out["returned"] = nullptr;
        auto* widget = static_cast<GtkWidget*>( connection.instance );

        if( connection.handler == "setWindowClassHint" )
        {
            setWindowClassHint( widget, connection.data );
        }
        else if( connection.handler == "onChoicePopupEvent" )
        {
            out["returned"] = onChoicePopupEvent( widget, eventOf( aArgs["event"], "event" ), connection.data ) != FALSE;
        }
        else if( connection.handler == "onChoicePopupHidden" )
        {
            onChoicePopupHidden( widget, connection.data );
        }
        else if( connection.handler == "on_frame_clock_after_paint" )
        {
            on_frame_clock_after_paint( static_cast<GdkFrameClock*>( connection.instance ),
                                        static_cast<GtkWidget*>( connection.data ) );
        }
        else if( connection.handler == "rebindRealizedWindow" )
        {
            ORACLE_WINDOW* window = nullptr;

            for( const auto& [objectId, object] : g.objects )
            {
                if( object.get() == connection.data )
                    window = object.get();
            }

            if( !window )
                refuse( "undefined: handler data is not a live window" );

            rebindRealizedWindow( widget, window );
        }
        else if( connection.handler == "CANVAS_OVERLAY::onCanvasMap" )
        {
            bool live = false;

            for( const auto& [objectId, object] : g.objects )
                live = live || object.get() == connection.data;

            if( !live )
                refuse( "undefined: handler data is not a live window" );

            Get( ON_CANVAS_MAP{} )( widget, connection.data );
        }
        else
        {
            refuse( "unknown handler_id" );
        }
    }
    else if( aName == "size_event" )
    {
        requireKeys( aArgs, { "window" }, "args" );
        const int64_t window = objectOf( aArgs["window"], "window", false )->m_id;
        std::vector<size_t> found;

        for( size_t i = 0; i < g.bindings.size(); ++i )
        {
            if( g.bindings[i].window == window )
                found.push_back( i );
        }

        if( found.size() != 1 )
            refuse( "invalid size_event" );

        wxSizeEvent event;
        std::function<void( wxSizeEvent& )> handler = g.bindings[found[0]].call;
        handler( event );
        out["returned"] = nullptr;
        out["skipped"] = event.GetSkipped();
    }
    else if( aName == "idle" )
    {
        requireKeys( aArgs, {}, "args" );
        // wx runs the queued calls in order; a call queued meanwhile waits for the next idle.
        std::vector<STATE::PENDING> pending = std::move( g.pending );
        g.pending.clear();
        int ran = 0;

        for( size_t i = 0; i < pending.size(); ++i )
        {
            if( !g.objects.count( pending[i].window ) )
                continue;

            pending[i].call();
            ++ran;
        }

        out["returned"] = ran;
    }
    else if( aName == "delete" )
    {
        requireKeys( aArgs, { "window" }, "args" );
        ORACLE_WINDOW* window = objectOf( aArgs["window"], "window", false );

        if( !dynamic_cast<CANVAS_OVERLAY*>( window ) )
            refuse( "invalid delete" );

        const int64_t  id = window->m_id;
        ORACLE_WINDOW* owned = g.objects[id].release();
        g.objects.erase( id );
        // The destructor's calls record the object's own identity, so its label stays until the
        // object is gone; a refusal raised there is kept and raised afterwards.
        g.quiet = true;
        delete owned;
        g.quiet = false;
        g.labels.erase( owned );

        // wx drops the pending events of a destroyed handler.
        g.pending.erase( std::remove_if( g.pending.begin(), g.pending.end(),
                                         [id]( const STATE::PENDING& p ) { return p.window == id; } ),
                         g.pending.end() );

        if( !g.deferred.empty() )
            refuse( g.deferred );

        out["returned"] = nullptr;
    }
    else
    {
        refuse( "unknown call" );
    }

    return out;
}

JSON run( const JSON& aInput )
{
    requireKeys( aInput, { "op", "host", "steps" }, "input" );

    if( aInput["op"] != "run" )
        refuse( "unknown op" );

    const JSON& host = aInput["host"];
    requireKeys( host, { "objects", "replies", "trace" }, "host" );

    if( !aInput["steps"].is_array() || aInput["steps"].empty() || aInput["steps"].size() > MAX_STEPS )
        refuse( "invalid steps" );

    discard();
    resetStatics();
    g.trace = boolOf( host["trace"], "trace" );
    readObjects( host["objects"] );
    readReplies( host["replies"] );

    for( const JSON& step : aInput["steps"] )
    {
        requireKeys( step, { "call", "args" }, "step" );

        if( !step["call"].is_string() || !step["args"].is_object() )
            refuse( "unexpected or missing field: step" );
    }

    JSON steps = JSON::array();
    wxAssertHandler_t previous = wxSetAssertHandler( recordAssert );

    try
    {
        for( const JSON& step : aInput["steps"] )
        {
            g.calls = JSON::array();
            g.nullControl = g.nullCanvas = g.warping = g.restoring = g.unobscuring = false;
            JSON out = call( step["call"].get<std::string>(), step["args"] );
            out["calls"] = std::move( g.calls );
            steps.push_back( std::move( out ) );
        }
    }
    catch( ... )
    {
        wxSetAssertHandler( previous );
        discard();
        resetStatics();
        throw;
    }

    wxSetAssertHandler( previous );

    for( const auto& [name, queue] : g.replies.items() )
    {
        if( g.used[name] != queue.size() )
        {
            discard();
            resetStatics();
            refuse( "unused reply: " + name );
        }
    }

    JSON result = { { "steps", std::move( steps ) }, { "state", statics() } };
    discard();
    resetStatics();
    return result;
}
} // namespace

namespace oracle
{
void RegisterKiplatformWxgtkUiP001( REGISTRY& aRegistry )
{
    aRegistry.Add( oracle_wxgtk_ui::WXGTK_UI_UNIT, "libs/kiplatform/port/wxgtk/ui.cpp", run );
}
} // namespace oracle
