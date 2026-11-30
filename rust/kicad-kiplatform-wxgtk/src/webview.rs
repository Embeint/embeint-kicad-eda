// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/kiplatform/port/wxgtk/webview.cpp`: cookie storage is not implemented on GTK (libsoup
//! 2/3 ABI); deleting cookies goes to WebKitGTK through `dlsym`, so no WebKit header or library
//! is needed at build time.

use kicad_map_helpers::WxString;

use crate::host::{Handle, Result, WxgtkHost};

/// `WEBKIT_WEBSITE_DATA_COOKIES = 1 << 8`.
pub const WEBKIT_WEBSITE_DATA_COOKIES: i32 = 1 << 8;

/// `bool SaveCookies( wxWebView*, const wxString& )`: `false`.
pub fn save_cookies(_web_view: Handle, _target_file: &WxString) -> bool {
    false
}

/// `bool LoadCookies( wxWebView*, const wxString& )`: `false`.
pub fn load_cookies(_web_view: Handle, _source_file: &WxString) -> bool {
    false
}

/// `bool DeleteCookies( wxWebView* aWebView )`.
pub fn delete_cookies<H: WxgtkHost + ?Sized>(host: &mut H, web_view: Handle) -> Result<bool> {
    let Some(web_view) = web_view else {
        return Ok(false);
    };
    let Some(native_backend) = host.web_view_get_native_backend(web_view)? else {
        return Ok(false);
    };

    // Load the symbols.
    let get_context = host.dlsym_default(b"webkit_web_view_get_context")?;
    let get_data_manager = host.dlsym_default(b"webkit_web_context_get_website_data_manager")?;
    let clear_data = host.dlsym_default(b"webkit_website_data_manager_clear")?;

    let (Some(get_context), Some(get_data_manager), Some(clear_data)) =
        (get_context, get_data_manager, clear_data)
    else {
        if host.wx_log_trace_enabled()? {
            host.wx_log_trace("webview", "Failed to load WebKit symbols", &[])?;
        }
        return Ok(false);
    };

    let Some(context) = host.webkit_web_view_get_context(get_context, native_backend)? else {
        return Ok(false);
    };
    let Some(data_manager) =
        host.webkit_web_context_get_website_data_manager(get_data_manager, context)?
    else {
        return Ok(false);
    };

    host.webkit_website_data_manager_clear(
        clear_data,
        data_manager,
        WEBKIT_WEBSITE_DATA_COOKIES,
        0,
    )?;
    Ok(true)
}
