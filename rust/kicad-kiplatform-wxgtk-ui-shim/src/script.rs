// SPDX-License-Identifier: GPL-3.0-or-later
//! The scripted host: the Rust counterpart of the recorders in
//! `port/oracle/shims/kiplatform_wxgtk_ui_p001.cpp`. Every call records itself with the same
//! keys and answers from the case's `replies` queue (or the wx object's description), validating
//! each reply when it is consumed, with the same messages. It never models the toolkits.

use std::collections::BTreeMap;

use kicad_kiplatform::ui::{WxPoint, WxSize};
use kicad_kiplatform_wxgtk::host::{
    BindInterface, CStrRef, CellList, Colour, Each, GType, GdkEventKey, GdkRgba, Handle, Handler,
    Method, Ptr, Rect, RegistryListener, Result, RgbaRef, SignalMatch, TraceArg, UiError, WlEvent,
    WxgtkHost,
};
use kicad_kiplatform_wxgtk::pointer_constraints::{
    Argument, InterfaceSymbol, WL_MARSHAL_FLAG_DESTROY,
};
use kicad_kiplatform_wxgtk::ui::REGISTRY_LISTENER;
use kicad_map_helpers::WxString;
use serde_json::{json, Value};

use crate::json::{bits, hex, integer, object};

/// Handles: 1 to `MAX_HANDLE`.
pub const MAX_HANDLE: i64 = 99_999;
/// wx object identities.
pub const MIN_OBJECT: i64 = 100_000;
pub const MAX_OBJECT: i64 = 199_999;
/// Longest byte string a reply may hold.
pub const MAX_BYTES: usize = 256;

/// A wx object of the script.
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub widget: Handle,
    pub im_context: Handle,
    pub parent: Option<i64>,
    pub children: Vec<i64>,
    pub top_level: bool,
    /// Created by `wxPopupWindow( parent )` (a `CANVAS_OVERLAY`).
    pub overlay: bool,
}

/// A signal connection KiCad made.
#[derive(Clone, Copy, Debug)]
pub struct Connection {
    pub instance: Handle,
    pub handler: Handler,
    pub data: Handle,
}

/// The listener registered on a Wayland proxy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listener {
    Registry,
    LockedPointer,
    ConfinedPointer,
}

impl Listener {
    fn name(self) -> &'static str {
        match self {
            Self::Registry => "registry_listener",
            Self::LockedPointer => "locked_pointer_listener",
            Self::ConfinedPointer => "confined_pointer_listener",
        }
    }
}

/// The case's host script and what the calls have done with it.
#[derive(Default)]
pub struct Script {
    pub calls: Vec<Value>,
    pub replies: BTreeMap<String, Vec<Value>>,
    pub used: BTreeMap<String, usize>,
    pub trace: bool,
    pub objects: BTreeMap<i64, Object>,
    pub connections: BTreeMap<u64, Connection>,
    /// `wxEVT_SIZE` bindings: (window, handler).
    pub bindings: Vec<(i64, i64)>,
    /// Queued `CallAfter` calls: (window, method).
    pub pending: Vec<(i64, Method)>,
    pub listeners: BTreeMap<u64, (Listener, Handle)>,
}

fn host<T>(message: impl Into<String>) -> Result<T> {
    Err(UiError::Host(message.into()))
}

fn bad<T>(function: &str) -> Result<T> {
    host(format!("invalid reply: {function}"))
}

/// An integer in `min..=max`, or `invalid <what>`.
pub fn integer_in(value: &Value, min: i64, max: i64, what: &str) -> Result<i64> {
    match integer(value) {
        Some(n) if n >= i128::from(min) && n <= i128::from(max) => Ok(n as i64),
        _ => host(format!("invalid {what}")),
    }
}

/// An unsigned integer up to `max`, or `invalid <what>`.
pub fn unsigned_in(value: &Value, max: u64, what: &str) -> Result<u64> {
    match integer(value) {
        Some(n) if n >= 0 && n <= i128::from(max) => Ok(n as u64),
        _ => host(format!("invalid {what}")),
    }
}

pub fn handle_of(value: &Value, what: &str) -> Result<Ptr> {
    Ok(Ptr(integer_in(value, 1, MAX_HANDLE, what)? as u64))
}

/// Lower-case hex bytes without a NUL.
pub fn bytes_of(value: &Value, what: &str) -> Result<Vec<u8>> {
    let invalid = || host(format!("invalid {what}"));
    let Some(text) = value.as_str() else {
        return invalid();
    };
    if text.len() % 2 != 0 || text.len() / 2 > MAX_BYTES {
        return invalid();
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let mut bytes = Vec::new();
    for pair in text.as_bytes().chunks(2) {
        let (Some(high), Some(low)) = (digit(pair[0]), pair.get(1).copied().and_then(digit)) else {
            return invalid();
        };
        if high == 0 && low == 0 {
            return invalid();
        }
        bytes.push(high * 16 + low);
    }
    Ok(bytes)
}

/// A double from the 16 hex digits of its bits.
pub fn double_of(value: &Value, what: &str) -> Result<f64> {
    let invalid = || host(format!("invalid {what}"));
    let Some(text) = value.as_str() else {
        return invalid();
    };
    if text.len() != 16 {
        return invalid();
    }
    let mut word = 0u64;
    for c in text.bytes() {
        let d = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            _ => return invalid(),
        };
        word = word * 16 + u64::from(d);
    }
    Ok(f64::from_bits(word))
}

pub fn colour_of(value: &Value, what: &str) -> Result<Colour> {
    let Some(items) = value.as_array().filter(|a| a.len() == 4) else {
        return host(format!("invalid {what}"));
    };
    let mut channel = [0u8; 4];
    for (slot, item) in channel.iter_mut().zip(items) {
        *slot = integer_in(item, 0, 255, what)? as u8;
    }
    Ok(Colour {
        red: channel[0],
        green: channel[1],
        blue: channel[2],
        alpha: channel[3],
    })
}

pub fn colour_json(colour: Colour) -> Value {
    json!([colour.red, colour.green, colour.blue, colour.alpha])
}

/// An event description `{handle, type, keyval, state}`.
pub fn event_of(value: &Value, what: &str) -> Result<GdkEventKey> {
    let ok = value.as_object().is_some_and(|o| {
        o.len() == 4
            && ["handle", "type", "keyval", "state"]
                .iter()
                .all(|k| o.contains_key(*k))
    });
    if !ok {
        return host(format!("invalid {what}"));
    }
    let ptr = handle_of(&value["handle"], what)?;
    let event_type = integer_in(&value["type"], -1, 47, what)? as i32;
    let keyval = unsigned_in(&value["keyval"], u64::from(u32::MAX), what)? as u32;
    let state = unsigned_in(&value["state"], u64::from(u32::MAX), what)? as u32;
    Ok(GdkEventKey {
        ptr,
        event_type,
        keyval,
        state,
    })
}

fn label(handle: Handle) -> Value {
    match handle {
        Some(Ptr(n)) => json!(n),
        None => Value::Null,
    }
}

fn callback(handler: Option<Handler>) -> Value {
    handler.map_or(Value::Null, |h| json!(h.name()))
}

fn flag(value: bool) -> i32 {
    i32::from(value)
}

/// The strict UTF-8 encoding `wxString::utf8_str()` performs (wxMBConvStrictUTF8::FromWChar
/// over every unit, the terminating NUL's included): `None` after the assertion a code above
/// U+10FFFF raises.
fn strict_utf8(units: &[i32]) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for &unit in units {
        let code = u32::from_ne_bytes(unit.to_ne_bytes()) & 0x7FFF_FFFF;
        if code <= 0x7F {
            bytes.push(code as u8);
        } else if code <= 0x07FF {
            bytes.push(0xC0 | (code >> 6) as u8);
            bytes.push(0x80 | (code & 0x3F) as u8);
        } else if code <= 0xFFFF {
            bytes.push(0xE0 | (code >> 12) as u8);
            bytes.push(0x80 | ((code >> 6) & 0x3F) as u8);
            bytes.push(0x80 | (code & 0x3F) as u8);
        } else if code <= 0x10_FFFF {
            bytes.push(0xF0 | (code >> 18) as u8);
            bytes.push(0x80 | ((code >> 12) & 0x3F) as u8);
            bytes.push(0x80 | ((code >> 6) & 0x3F) as u8);
            bytes.push(0x80 | (code & 0x3F) as u8);
        } else {
            return None;
        }
    }
    Some(bytes)
}

impl Script {
    fn record(&mut self, pairs: Vec<(&str, Value)>) {
        self.calls.push(object(pairs));
    }

    fn call0(&mut self, function: &str) {
        self.record(vec![("fn", json!(function))]);
    }

    fn call1(&mut self, function: &str, key: &str, handle: Handle) {
        self.record(vec![("fn", json!(function)), (key, label(handle))]);
    }

    /// The next reply of `function`.
    pub fn next(&mut self, function: &str) -> Result<Value> {
        let used = self.used.entry(function.to_owned()).or_insert(0);
        match self
            .replies
            .get(function)
            .and_then(|queue| queue.get(*used))
        {
            Some(reply) => {
                *used += 1;
                Ok(reply.clone())
            }
            None => host(format!("missing reply: {function}")),
        }
    }

    fn reply_int(&mut self, function: &str) -> Result<i32> {
        let reply = self.next(function)?;
        if integer(&reply).is_none() {
            return bad(function);
        }
        Ok(integer_in(&reply, i64::from(i32::MIN), i64::from(i32::MAX), "reply")? as i32)
    }

    fn reply_uint(&mut self, function: &str) -> Result<u32> {
        let reply = self.next(function)?;
        match integer(&reply).and_then(|n| u32::try_from(n).ok()) {
            Some(value) => Ok(value),
            None => bad(function),
        }
    }

    fn reply_ulong(&mut self, function: &str) -> Result<u64> {
        let reply = self.next(function)?;
        match integer(&reply).and_then(|n| u64::try_from(n).ok()) {
            Some(value) => Ok(value),
            None => bad(function),
        }
    }

    fn reply_bool(&mut self, function: &str) -> Result<bool> {
        match self.next(function)? {
            Value::Bool(value) => Ok(value),
            _ => bad(function),
        }
    }

    fn reply_handle(&mut self, function: &str) -> Result<Handle> {
        let reply = self.next(function)?;
        if reply.is_null() {
            return Ok(None);
        }
        match integer(&reply) {
            Some(n) if (1..=i128::from(MAX_HANDLE)).contains(&n) => Ok(Some(Ptr(n as u64))),
            _ => bad(function),
        }
    }

    fn reply_ints<const N: usize>(&mut self, function: &str) -> Result<[i32; N]> {
        let reply = self.next(function)?;
        let Some(items) = reply.as_array().filter(|a| a.len() == N) else {
            return bad(function);
        };
        let mut values = [0i32; N];
        for (slot, item) in values.iter_mut().zip(items) {
            if integer(item).is_none() {
                return bad(function);
            }
            *slot = integer_in(item, i64::from(i32::MIN), i64::from(i32::MAX), "reply")? as i32;
        }
        Ok(values)
    }

    fn handle_call(&mut self, function: &str, key: &str, arg: Handle) -> Result<Handle> {
        self.call1(function, key, arg);
        self.reply_handle(function)
    }

    fn bool_call(&mut self, function: &str, key: &str, arg: Handle) -> Result<bool> {
        self.call1(function, key, arg);
        self.reply_bool(function)
    }

    fn void_call(&mut self, function: &str, key: &str, arg: Handle) -> Result<()> {
        self.call1(function, key, arg);
        Ok(())
    }

    fn object(&self, window: Ptr) -> Result<&Object> {
        i64::try_from(window.0)
            .ok()
            .and_then(|id| self.objects.get(&id))
            .map_or_else(|| host("undefined: pointer the script did not supply"), Ok)
    }

    fn member(&mut self, function: &str, window: Ptr) {
        self.record(vec![("fn", json!(function)), ("window", json!(window.0))]);
    }

    fn require_proxy(proxy: Handle, function: &str) -> Result<()> {
        if proxy.is_none() {
            return host(format!("undefined: {function} on a null proxy"));
        }
        Ok(())
    }

    fn matched(&mut self, function: &str, m: &SignalMatch) {
        self.record(vec![
            ("fn", json!(function)),
            ("instance", label(m.instance)),
            ("mask", json!(m.mask)),
            ("signal_id", json!(m.signal_id)),
            ("detail", json!(m.detail)),
            ("closure", label(m.closure)),
            ("func", callback(m.func)),
            ("data", label(m.data)),
        ]);
    }

    /// Delivers one scripted roundtrip event to the listener registered on its proxy.
    fn dispatch_event(
        &mut self,
        event: &Value,
        dispatch: &mut Each<'_, Self, WlEvent>,
    ) -> Result<()> {
        let function = "wl_display_roundtrip";
        let Some(map) = event.as_object() else {
            return bad(function);
        };
        if !map.contains_key("proxy") || !event.get("event").is_some_and(Value::is_string) {
            return bad(function);
        }
        let proxy = handle_of(&event["proxy"], "reply")?;
        let name = event["event"].as_str().unwrap_or_default().to_owned();
        let Some(&(listener, data)) = self.listeners.get(&proxy.0) else {
            return bad(function);
        };
        let size = map.len();
        let wl_event = match listener {
            Listener::Registry => {
                if name == "global"
                    && size == 5
                    && ["name", "interface", "version"]
                        .iter()
                        .all(|k| map.contains_key(*k))
                {
                    let global = unsigned_in(&event["name"], u64::from(u32::MAX), "reply")? as u32;
                    let interface = bytes_of(&event["interface"], "reply")?;
                    let version =
                        unsigned_in(&event["version"], u64::from(u32::MAX), "reply")? as u32;
                    WlEvent::Global {
                        data,
                        registry: proxy,
                        name: global,
                        interface,
                        version,
                    }
                } else if name == "global_remove" && size == 3 && map.contains_key("name") {
                    let global = unsigned_in(&event["name"], u64::from(u32::MAX), "reply")? as u32;
                    WlEvent::GlobalRemove {
                        data,
                        registry: proxy,
                        name: global,
                    }
                } else {
                    return bad(function);
                }
            }
            _ if size != 2 => return bad(function),
            Listener::LockedPointer => match name.as_str() {
                "locked" => WlEvent::Slot {
                    handler: Handler::LockedHandler,
                    data,
                    proxy,
                },
                "unlocked" => WlEvent::Slot {
                    handler: Handler::UnlockedHandler,
                    data,
                    proxy,
                },
                _ => return bad(function),
            },
            Listener::ConfinedPointer => match name.as_str() {
                "confined" => WlEvent::Slot {
                    handler: Handler::ConfinedHandler,
                    data,
                    proxy,
                },
                "unconfined" => WlEvent::Slot {
                    handler: Handler::UnconfinedHandler,
                    data,
                    proxy,
                },
                _ => return bad(function),
            },
        };
        dispatch(self, wl_event)
    }
}

impl WxgtkHost for Script {
    fn wx_system_settings_get_colour(&mut self, index: i32) -> Result<Colour> {
        self.record(vec![
            ("fn", json!("wxSystemSettings::GetColour")),
            ("index", json!(index)),
        ]);
        let reply = self.next("wxSystemSettings::GetColour")?;
        colour_of(&reply, "reply")
    }

    fn wx_system_settings_get_metric(&mut self, index: i32, window: Handle) -> Result<i32> {
        self.record(vec![
            ("fn", json!("wxSystemSettings::GetMetric")),
            ("index", json!(index)),
            ("window", label(window)),
        ]);
        self.reply_int("wxSystemSettings::GetMetric")
    }

    fn wx_colour_from_gdk_rgba(&mut self, rgba: &GdkRgba) -> Result<Colour> {
        self.record(vec![
            ("fn", json!("wxColour::wxColour(GdkRGBA)")),
            (
                "rgba",
                json!([
                    bits(rgba.red),
                    bits(rgba.green),
                    bits(rgba.blue),
                    bits(rgba.alpha)
                ]),
            ),
        ]);
        let reply = self.next("wxColour::wxColour(GdkRGBA)")?;
        colour_of(&reply, "reply")
    }

    fn wx_get_mouse_position(&mut self) -> Result<WxPoint> {
        self.call0("wxGetMousePosition");
        let [x, y] = self.reply_ints::<2>("wxGetMousePosition")?;
        Ok(WxPoint::new(x, y))
    }

    fn wx_get_env(&mut self, var: &str) -> Result<bool> {
        self.record(vec![
            ("fn", json!("wxGetEnv")),
            ("var", json!(var)),
            ("value", json!(false)),
        ]);
        self.reply_bool("wxGetEnv")
    }

    fn wx_log_trace_enabled(&mut self) -> Result<bool> {
        Ok(self.trace)
    }

    fn wx_log_trace(&mut self, mask: &str, format: &str, args: &[TraceArg<'_>]) -> Result<()> {
        let args: Vec<Value> = args
            .iter()
            .map(|arg| match arg {
                TraceArg::Int(v) => json!({"int": v}),
                TraceArg::Uint(v) => json!({"uint": v}),
                TraceArg::Ulong(v) => json!({"ulong": v}),
                TraceArg::Str(v) => json!({"str": hex(v)}),
                TraceArg::Pointer(v) => json!({"ptr": label(*v)}),
            })
            .collect();
        self.record(vec![
            ("fn", json!("wxLogTrace")),
            ("mask", json!(mask)),
            ("format", json!(format)),
            ("args", Value::Array(args)),
        ]);
        Ok(())
    }

    fn wx_utf8_str(&mut self, text: &WxString) -> Result<Vec<u8>> {
        // utf8_str() converts the terminating NUL too; the result excludes it.
        match strict_utf8(text.units()) {
            Some(bytes) => Ok(bytes),
            None => {
                self.record(vec![
                    ("fn", json!("wxOnAssert")),
                    ("function", json!("FromWChar")),
                    ("condition", json!("\"Assert failure\"")),
                    (
                        "message",
                        json!("trying to encode undefined Unicode character"),
                    ),
                ]);
                Ok(Vec::new())
            }
        }
    }

    fn wx_display_get_from_window(&mut self, window: Ptr) -> Result<i32> {
        self.member("wxDisplay::GetFromWindow", window);
        self.reply_int("wxDisplay::GetFromWindow")
    }

    fn wx_display_new(&mut self, index: u32) -> Result<()> {
        self.record(vec![
            ("fn", json!("wxDisplay::wxDisplay")),
            ("index", json!(index)),
        ]);
        Ok(())
    }

    fn wx_display_get_client_area(&mut self, index: u32) -> Result<Rect> {
        self.record(vec![
            ("fn", json!("wxDisplay::GetClientArea")),
            ("index", json!(index)),
        ]);
        let [x, y, width, height] = self.reply_ints::<4>("wxDisplay::GetClientArea")?;
        Ok(Rect {
            x,
            y,
            width,
            height,
        })
    }

    fn window_get_handle(&mut self, window: Ptr) -> Result<Handle> {
        self.member("wxWindow::GetHandle", window);
        Ok(self.object(window)?.widget)
    }

    fn window_widget(&mut self, window: Ptr) -> Result<Handle> {
        Ok(self.object(window)?.widget)
    }

    fn window_im_context(&mut self, window: Ptr) -> Result<Handle> {
        Ok(self.object(window)?.im_context)
    }

    fn window_is_top_level(&mut self, window: Ptr) -> Result<bool> {
        self.member("wxWindow::IsTopLevel", window);
        Ok(self.object(window)?.top_level)
    }

    fn window_get_parent(&mut self, window: Ptr) -> Result<Handle> {
        self.member("wxWindow::GetParent", window);
        Ok(self.object(window)?.parent.map(|id| Ptr(id as u64)))
    }

    fn window_is_shown(&mut self, window: Ptr) -> Result<bool> {
        self.member("wxWindow::IsShown", window);
        self.reply_bool("wxWindow::IsShown")
    }

    fn window_get_position(&mut self, window: Ptr) -> Result<WxPoint> {
        self.member("wxWindow::GetPosition", window);
        let [x, y] = self.reply_ints::<2>("wxWindow::GetPosition")?;
        Ok(WxPoint::new(x, y))
    }

    fn window_get_size(&mut self, window: Ptr) -> Result<WxSize> {
        self.member("wxWindow::GetSize", window);
        let [x, y] = self.reply_ints::<2>("wxWindow::GetSize")?;
        Ok(WxSize::new(x, y))
    }

    fn window_client_to_screen(&mut self, window: Ptr, point: WxPoint) -> Result<WxPoint> {
        self.record(vec![
            ("fn", json!("wxWindow::ClientToScreen")),
            ("window", json!(window.0)),
            ("x", json!(point.x)),
            ("y", json!(point.y)),
        ]);
        let [x, y] = self.reply_ints::<2>("wxWindow::ClientToScreen")?;
        Ok(WxPoint::new(x, y))
    }

    fn window_warp_pointer(&mut self, window: Ptr, x: i32, y: i32) -> Result<()> {
        self.record(vec![
            ("fn", json!("wxWindow::WarpPointer")),
            ("window", json!(window.0)),
            ("x", json!(x)),
            ("y", json!(y)),
        ]);
        Ok(())
    }

    fn window_set_focus(&mut self, window: Ptr) -> Result<()> {
        self.member("wxWindow::SetFocus", window);
        Ok(())
    }

    fn window_gtk_get_drawing_window(&mut self, window: Ptr) -> Result<Handle> {
        self.member("wxWindow::GTKGetDrawingWindow", window);
        self.reply_handle("wxWindow::GTKGetDrawingWindow")
    }

    fn window_get_connect_widget(&mut self, window: Ptr) -> Result<Handle> {
        self.member("wxWindow::GetConnectWidget", window);
        self.reply_handle("wxWindow::GetConnectWidget")
    }

    fn window_gtk_handle_realized(&mut self, window: Ptr) -> Result<()> {
        self.member("wxWindow::GTKHandleRealized", window);
        Ok(())
    }

    fn window_get_children(&mut self, window: Ptr) -> Result<Vec<Ptr>> {
        self.member("wxWindow::GetChildren", window);
        Ok(self
            .object(window)?
            .children
            .iter()
            .map(|id| Ptr(*id as u64))
            .collect())
    }

    fn window_move(&mut self, window: Ptr, point: WxPoint) -> Result<()> {
        self.record(vec![
            ("fn", json!("wxWindow::Move")),
            ("window", json!(window.0)),
            ("x", json!(point.x)),
            ("y", json!(point.y)),
        ]);
        Ok(())
    }

    fn data_view_column_get_gtk_handle(&mut self, column: Ptr) -> Result<Handle> {
        self.member("wxDataViewColumn::GetGtkHandle", column);
        Ok(self.object(column)?.widget)
    }

    fn data_view_column_get_width(&mut self, column: Ptr) -> Result<i32> {
        self.member("wxDataViewColumn::GetWidth", column);
        self.reply_int("wxDataViewColumn::GetWidth")
    }

    fn data_view_ctrl_gtk_get_tree_view(&mut self, ctrl: Ptr) -> Result<Handle> {
        self.member("wxDataViewCtrl::GtkGetTreeView", ctrl);
        Ok(self.object(ctrl)?.widget)
    }

    fn web_view_get_native_backend(&mut self, web_view: Ptr) -> Result<Handle> {
        self.member("wxWebView::GetNativeBackend", web_view);
        self.reply_handle("wxWebView::GetNativeBackend")
    }

    fn evt_handler_bind_size(&mut self, window: Ptr, method: Method, handler: Ptr) -> Result<()> {
        self.record(vec![
            ("fn", json!("wxEvtHandler::Bind")),
            ("window", json!(window.0)),
            ("event", json!("wxEVT_SIZE")),
            ("method", json!(method.name())),
            ("handler", json!(handler.0)),
        ]);
        self.bindings.push((window.0 as i64, handler.0 as i64));
        Ok(())
    }

    fn evt_handler_unbind_size(
        &mut self,
        window: Ptr,
        method: Method,
        handler: Ptr,
    ) -> Result<bool> {
        self.record(vec![
            ("fn", json!("wxEvtHandler::Unbind")),
            ("window", json!(window.0)),
            ("event", json!("wxEVT_SIZE")),
            ("method", json!(method.name())),
            ("handler", json!(handler.0)),
        ]);
        let key = (window.0 as i64, handler.0 as i64);
        match self.bindings.iter().position(|b| *b == key) {
            Some(index) => {
                self.bindings.remove(index);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    fn evt_handler_call_after(&mut self, window: Ptr, method: Method) -> Result<()> {
        self.record(vec![
            ("fn", json!("wxEvtHandler::CallAfter")),
            ("window", json!(window.0)),
            ("method", json!(method.name())),
        ]);
        self.pending.push((window.0 as i64, method));
        Ok(())
    }

    fn popup_window_new(&mut self, parent: Handle) -> Result<Ptr> {
        let function = "wxPopupWindow::wxPopupWindow";
        self.record(vec![("fn", json!(function)), ("parent", label(parent))]);
        let reply = self.next(function)?;
        let ok = reply
            .as_object()
            .is_some_and(|o| o.len() == 2 && o.contains_key("id") && o.contains_key("widget"));
        if !ok {
            return bad(function);
        }
        let id = integer_in(&reply["id"], MIN_OBJECT, MAX_OBJECT, "reply")?;
        if self.objects.contains_key(&id) {
            return bad(function);
        }
        let widget = if reply["widget"].is_null() {
            None
        } else {
            Some(handle_of(&reply["widget"], "reply")?)
        };
        self.objects.insert(
            id,
            Object {
                widget,
                im_context: None,
                parent: parent.map(|p| p.0 as i64),
                children: Vec::new(),
                top_level: true,
                overlay: true,
            },
        );
        Ok(Ptr(id as u64))
    }

    fn popup_window_drop(&mut self, window: Ptr) -> Result<()> {
        self.member("wxPopupWindow::~wxPopupWindow", window);
        Ok(())
    }

    fn popup_window_show(&mut self, window: Ptr, show: bool) -> Result<bool> {
        self.record(vec![
            ("fn", json!("wxPopupWindow::Show")),
            ("window", json!(window.0)),
            ("show", json!(show)),
        ]);
        self.reply_bool("wxPopupWindow::Show")
    }

    fn g_type_check_instance_is_a(&mut self, instance: Ptr, ty: GType) -> Result<bool> {
        self.record(vec![
            ("fn", json!("g_type_check_instance_is_a")),
            ("instance", json!(instance.0)),
            ("type", json!(ty.name())),
        ]);
        self.reply_bool("g_type_check_instance_is_a")
    }

    fn g_object_get_data(&mut self, object: Handle, key: &[u8]) -> Result<Option<CStrRef>> {
        let function = "g_object_get_data";
        self.record(vec![
            ("fn", json!(function)),
            ("object", label(object)),
            ("key", json!(hex(key))),
        ]);
        let reply = self.next(function)?;
        if reply.is_null() {
            return Ok(None);
        }
        let ok = reply.as_object().is_some_and(|o| {
            o.len() == 2 && o.contains_key("handle") && o.get("bytes").is_some_and(Value::is_string)
        });
        if !ok {
            return bad(function);
        }
        let ptr = handle_of(&reply["handle"], "reply")?;
        let bytes = if reply["bytes"].as_str().is_some_and(str::is_empty) {
            Vec::new()
        } else {
            bytes_of(&reply["bytes"], "reply")?
        };
        Ok(Some(CStrRef { ptr, bytes }))
    }

    fn g_object_set_data_full(
        &mut self,
        object: Handle,
        key: &[u8],
        data: Handle,
        destroy: Option<Handler>,
    ) -> Result<()> {
        self.record(vec![
            ("fn", json!("g_object_set_data_full")),
            ("object", label(object)),
            ("key", json!(hex(key))),
            ("data", label(data)),
            ("destroy", callback(destroy)),
        ]);
        Ok(())
    }

    fn g_strdup(&mut self, text: Option<&[u8]>) -> Result<Handle> {
        self.record(vec![
            ("fn", json!("g_strdup")),
            ("text", text.map_or(Value::Null, |t| json!(hex(t)))),
        ]);
        if text.is_none() {
            return Ok(None);
        }
        let reply = self.next("g_strdup")?;
        Ok(Some(handle_of(&reply, "reply")?))
    }

    fn g_signal_connect_data(
        &mut self,
        instance: Handle,
        signal: &[u8],
        handler: Handler,
        data: Handle,
        destroy: Option<Handler>,
        flags: i32,
    ) -> Result<u64> {
        self.record(vec![
            ("fn", json!("g_signal_connect_data")),
            ("instance", label(instance)),
            ("signal", json!(hex(signal))),
            ("handler", json!(handler.name())),
            ("data", label(data)),
            ("destroy", callback(destroy)),
            ("flags", json!(flags)),
        ]);
        let id = self.reply_ulong("g_signal_connect_data")?;
        self.connections.insert(
            id,
            Connection {
                instance,
                handler,
                data,
            },
        );
        Ok(id)
    }

    fn g_signal_handlers_disconnect_matched(&mut self, matched: &SignalMatch) -> Result<u32> {
        self.matched("g_signal_handlers_disconnect_matched", matched);
        self.reply_uint("g_signal_handlers_disconnect_matched")
    }

    fn g_signal_handlers_block_matched(&mut self, matched: &SignalMatch) -> Result<u32> {
        self.matched("g_signal_handlers_block_matched", matched);
        self.reply_uint("g_signal_handlers_block_matched")
    }

    fn g_signal_handler_disconnect(&mut self, instance: Handle, id: u64) -> Result<()> {
        self.record(vec![
            ("fn", json!("g_signal_handler_disconnect")),
            ("instance", label(instance)),
            ("handler_id", json!(id)),
        ]);
        Ok(())
    }

    fn g_signal_handler_find(&mut self, matched: &SignalMatch) -> Result<u64> {
        self.matched("g_signal_handler_find", matched);
        self.reply_ulong("g_signal_handler_find")
    }

    fn g_signal_lookup(&mut self, name: &[u8], ty: GType) -> Result<u32> {
        self.record(vec![
            ("fn", json!("g_signal_lookup")),
            ("name", json!(hex(name))),
            ("type", json!(ty.name())),
        ]);
        self.reply_uint("g_signal_lookup")
    }

    fn g_object_unref(&mut self, object: Handle) -> Result<()> {
        self.void_call("g_object_unref", "object", object)
    }

    fn g_object_ref(&mut self, object: Handle) -> Result<()> {
        self.void_call("g_object_ref", "object", object)
    }

    fn g_object_get_gboolean(&mut self, object: Handle, property: &[u8]) -> Result<Option<i32>> {
        self.record(vec![
            ("fn", json!("g_object_get")),
            ("object", label(object)),
            ("properties", json!([hex(property)])),
        ]);
        let reply = self.next("g_object_get")?;
        if reply.is_null() {
            return Ok(None);
        }
        Ok(Some(
            integer_in(&reply, i64::from(i32::MIN), i64::from(i32::MAX), "reply")? as i32,
        ))
    }

    fn g_object_set_enum(&mut self, object: Handle, property: &[u8], value: i32) -> Result<()> {
        self.record(vec![
            ("fn", json!("g_object_set")),
            ("object", label(object)),
            ("properties", json!([object_value(property, value)])),
        ]);
        Ok(())
    }

    fn g_list_free(&mut self, list: Handle) -> Result<()> {
        self.void_call("g_list_free", "list", list)
    }

    fn gtk_widget_path_new(&mut self) -> Result<Handle> {
        self.call0("gtk_widget_path_new");
        self.reply_handle("gtk_widget_path_new")
    }

    fn gtk_style_context_new(&mut self) -> Result<Handle> {
        self.call0("gtk_style_context_new");
        self.reply_handle("gtk_style_context_new")
    }

    fn gtk_widget_path_append_type(&mut self, path: Handle, ty: GType) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_widget_path_append_type")),
            ("path", label(path)),
            ("type", json!(ty.name())),
        ]);
        Ok(())
    }

    fn gtk_widget_path_iter_set_object_name(
        &mut self,
        path: Handle,
        pos: i32,
        name: &[u8],
    ) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_widget_path_iter_set_object_name")),
            ("path", label(path)),
            ("pos", json!(pos)),
            ("name", json!(hex(name))),
        ]);
        Ok(())
    }

    fn gtk_widget_path_iter_add_class(
        &mut self,
        path: Handle,
        pos: i32,
        name: &[u8],
    ) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_widget_path_iter_add_class")),
            ("path", label(path)),
            ("pos", json!(pos)),
            ("name", json!(hex(name))),
        ]);
        Ok(())
    }

    fn gtk_style_context_set_path(&mut self, context: Handle, path: Handle) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_style_context_set_path")),
            ("context", label(context)),
            ("path", label(path)),
        ]);
        Ok(())
    }

    fn gtk_style_context_set_state(&mut self, context: Handle, flags: i32) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_style_context_set_state")),
            ("context", label(context)),
            ("flags", json!(flags)),
        ]);
        Ok(())
    }

    fn gtk_style_context_get_rgba(
        &mut self,
        context: Handle,
        state: i32,
        property: &[u8],
    ) -> Result<Option<RgbaRef>> {
        let function = "gtk_style_context_get";
        self.record(vec![
            ("fn", json!(function)),
            ("context", label(context)),
            ("state", json!(state)),
            ("properties", json!([hex(property)])),
        ]);
        let reply = self.next(function)?;
        if reply.is_null() {
            return Ok(None);
        }
        let ok = reply.as_object().is_some_and(|o| {
            o.len() == 2
                && o.contains_key("handle")
                && o.get("rgba")
                    .and_then(Value::as_array)
                    .is_some_and(|a| a.len() == 4)
        });
        if !ok {
            return bad(function);
        }
        let ptr = handle_of(&reply["handle"], "reply")?;
        let rgba = GdkRgba {
            red: double_of(&reply["rgba"][0], "reply")?,
            green: double_of(&reply["rgba"][1], "reply")?,
            blue: double_of(&reply["rgba"][2], "reply")?,
            alpha: double_of(&reply["rgba"][3], "reply")?,
        };
        Ok(Some(RgbaRef { ptr, rgba }))
    }

    fn gdk_rgba_free(&mut self, rgba: Handle) -> Result<()> {
        self.void_call("gdk_rgba_free", "rgba", rgba)
    }

    fn gtk_widget_path_free(&mut self, path: Handle) -> Result<()> {
        self.void_call("gtk_widget_path_free", "path", path)
    }

    fn gtk_window_set_type_hint(&mut self, window: Handle, hint: i32) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_window_set_type_hint")),
            ("window", label(window)),
            ("hint", json!(hint)),
        ]);
        Ok(())
    }

    fn gtk_widget_get_mapped(&mut self, widget: Handle) -> Result<bool> {
        self.bool_call("gtk_widget_get_mapped", "widget", widget)
    }

    fn gtk_window_present(&mut self, window: Handle) -> Result<()> {
        self.void_call("gtk_window_present", "window", window)
    }

    fn gtk_window_is_active(&mut self, window: Handle) -> Result<bool> {
        self.bool_call("gtk_window_is_active", "window", window)
    }

    fn gtk_window_set_gravity(&mut self, window: Handle, gravity: i32) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_window_set_gravity")),
            ("window", label(window)),
            ("gravity", json!(gravity)),
        ]);
        Ok(())
    }

    fn gtk_window_get_gravity(&mut self, window: Handle) -> Result<i32> {
        self.call1("gtk_window_get_gravity", "window", window);
        self.reply_int("gtk_window_get_gravity")
    }

    fn gtk_widget_get_window(&mut self, widget: Handle) -> Result<Handle> {
        self.handle_call("gtk_widget_get_window", "widget", widget)
    }

    fn gtk_widget_get_realized(&mut self, widget: Handle) -> Result<bool> {
        self.bool_call("gtk_widget_get_realized", "widget", widget)
    }

    fn gtk_check_version(&mut self, major: u32, minor: u32, micro: u32) -> Result<bool> {
        self.record(vec![
            ("fn", json!("gtk_check_version")),
            ("major", json!(major)),
            ("minor", json!(minor)),
            ("micro", json!(micro)),
        ]);
        self.reply_bool("gtk_check_version")
    }

    fn gtk_bin_get_child(&mut self, bin: Handle) -> Result<Handle> {
        self.handle_call("gtk_bin_get_child", "bin", bin)
    }

    fn gtk_cell_layout_get_area(&mut self, cell_layout: Handle) -> Result<Handle> {
        self.handle_call("gtk_cell_layout_get_area", "cell_layout", cell_layout)
    }

    fn gtk_combo_box_get_popup_accessible(&mut self, combo_box: Handle) -> Result<Handle> {
        self.handle_call("gtk_combo_box_get_popup_accessible", "combo_box", combo_box)
    }

    fn gtk_accessible_get_widget(&mut self, accessible: Handle) -> Result<Handle> {
        self.handle_call("gtk_accessible_get_widget", "accessible", accessible)
    }

    fn gtk_container_foreach(
        &mut self,
        container: Handle,
        callback_handler: Handler,
        data: Handle,
        each: &mut Each<'_, Self, Ptr>,
    ) -> Result<()> {
        let function = "gtk_container_foreach";
        self.record(vec![
            ("fn", json!(function)),
            ("container", label(container)),
            ("callback", json!(callback_handler.name())),
            ("data", label(data)),
        ]);
        let reply = self.next(function)?;
        let Some(children) = reply.as_array().filter(|a| a.len() <= 8).cloned() else {
            return bad(function);
        };
        for child in &children {
            let child = handle_of(child, "reply")?;
            each(self, child)?;
        }
        Ok(())
    }

    fn gtk_cell_layout_get_cells(&mut self, cell_layout: Handle) -> Result<Option<CellList>> {
        let function = "gtk_cell_layout_get_cells";
        self.call1(function, "cell_layout", cell_layout);
        let reply = self.next(function)?;
        if reply.is_null() {
            return Ok(None);
        }
        let ok = reply
            .as_object()
            .is_some_and(|o| o.len() == 2 && o.contains_key("handle") && o.contains_key("data"));
        if !ok {
            return bad(function);
        }
        let ptr = handle_of(&reply["handle"], "reply")?;
        let data = if reply["data"].is_null() {
            None
        } else {
            Some(handle_of(&reply["data"], "reply")?)
        };
        Ok(Some(CellList { ptr, data }))
    }

    fn gtk_widget_get_scale_factor(&mut self, widget: Handle) -> Result<i32> {
        self.call1("gtk_widget_get_scale_factor", "widget", widget);
        self.reply_int("gtk_widget_get_scale_factor")
    }

    fn gtk_scrolled_window_set_overlay_scrolling(
        &mut self,
        window: Handle,
        overlay: bool,
    ) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_scrolled_window_set_overlay_scrolling")),
            ("scrolled_window", label(window)),
            ("overlay", json!(flag(overlay))),
        ]);
        Ok(())
    }

    fn gtk_settings_get_default(&mut self) -> Result<Handle> {
        self.call0("gtk_settings_get_default");
        self.reply_handle("gtk_settings_get_default")
    }

    fn gtk_menu_shell_get_selected_item(&mut self, menu_shell: Handle) -> Result<Handle> {
        self.handle_call("gtk_menu_shell_get_selected_item", "menu_shell", menu_shell)
    }

    fn gtk_menu_shell_activate_item(
        &mut self,
        menu_shell: Handle,
        menu_item: Handle,
        force_deactivate: bool,
    ) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_menu_shell_activate_item")),
            ("menu_shell", label(menu_shell)),
            ("menu_item", label(menu_item)),
            ("force_deactivate", json!(flag(force_deactivate))),
        ]);
        Ok(())
    }

    fn gtk_grab_get_current(&mut self) -> Result<Handle> {
        self.call0("gtk_grab_get_current");
        self.reply_handle("gtk_grab_get_current")
    }

    fn gtk_menu_get_attach_widget(&mut self, menu: Handle) -> Result<Handle> {
        self.handle_call("gtk_menu_get_attach_widget", "menu", menu)
    }

    fn gtk_get_current_event(&mut self) -> Result<Option<GdkEventKey>> {
        self.call0("gtk_get_current_event");
        let reply = self.next("gtk_get_current_event")?;
        if reply.is_null() {
            return Ok(None);
        }
        Ok(Some(event_of(&reply, "reply")?))
    }

    fn gtk_widget_get_display(&mut self, widget: Handle) -> Result<Handle> {
        self.handle_call("gtk_widget_get_display", "widget", widget)
    }

    fn gtk_im_context_focus_out(&mut self, context: Handle) -> Result<()> {
        self.void_call("gtk_im_context_focus_out", "context", context)
    }

    fn gtk_file_chooser_set_local_only(&mut self, chooser: Handle, local_only: bool) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_file_chooser_set_local_only")),
            ("chooser", label(chooser)),
            ("local_only", json!(flag(local_only))),
        ]);
        Ok(())
    }

    fn gtk_tree_view_column_get_fixed_width(&mut self, column: Handle) -> Result<i32> {
        self.call1("gtk_tree_view_column_get_fixed_width", "column", column);
        self.reply_int("gtk_tree_view_column_get_fixed_width")
    }

    fn gtk_tree_view_get_model(&mut self, tree_view: Handle) -> Result<Handle> {
        self.handle_call("gtk_tree_view_get_model", "tree_view", tree_view)
    }

    fn gtk_tree_view_get_column(&mut self, tree_view: Handle, n: i32) -> Result<Handle> {
        self.record(vec![
            ("fn", json!("gtk_tree_view_get_column")),
            ("tree_view", label(tree_view)),
            ("n", json!(n)),
        ]);
        self.reply_handle("gtk_tree_view_get_column")
    }

    fn gtk_widget_queue_resize(&mut self, widget: Handle) -> Result<()> {
        self.void_call("gtk_widget_queue_resize", "widget", widget)
    }

    fn gtk_tree_view_scroll_to_cell(
        &mut self,
        tree_view: Handle,
        path: Handle,
        column: Handle,
        use_align: bool,
        row_align: f32,
        col_align: f32,
    ) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_tree_view_scroll_to_cell")),
            ("tree_view", label(tree_view)),
            ("path", label(path)),
            ("column", label(column)),
            ("use_align", json!(flag(use_align))),
            ("row_align", json!(row_align.to_bits())),
            ("col_align", json!(col_align.to_bits())),
        ]);
        Ok(())
    }

    fn gtk_widget_translate_coordinates(
        &mut self,
        src_widget: Handle,
        dest_widget: Handle,
        src_x: i32,
        src_y: i32,
    ) -> Result<Option<(i32, i32)>> {
        let function = "gtk_widget_translate_coordinates";
        self.record(vec![
            ("fn", json!(function)),
            ("src_widget", label(src_widget)),
            ("dest_widget", label(dest_widget)),
            ("src_x", json!(src_x)),
            ("src_y", json!(src_y)),
        ]);
        let reply = self.next(function)?;
        if reply == Value::Bool(false) {
            return Ok(None);
        }
        let Some(items) = reply.as_array().filter(|a| a.len() == 2) else {
            return bad(function);
        };
        let x = integer_in(&items[0], i64::from(i32::MIN), i64::from(i32::MAX), "reply")? as i32;
        let y = integer_in(&items[1], i64::from(i32::MIN), i64::from(i32::MAX), "reply")? as i32;
        Ok(Some((x, y)))
    }

    fn gtk_widget_get_toplevel(&mut self, widget: Handle) -> Result<Handle> {
        self.handle_call("gtk_widget_get_toplevel", "widget", widget)
    }

    fn gtk_widget_queue_draw(&mut self, widget: Handle) -> Result<()> {
        self.void_call("gtk_widget_queue_draw", "widget", widget)
    }

    fn gtk_widget_realize(&mut self, widget: Handle) -> Result<()> {
        self.void_call("gtk_widget_realize", "widget", widget)
    }

    fn gtk_widget_get_visible(&mut self, widget: Handle) -> Result<bool> {
        self.bool_call("gtk_widget_get_visible", "widget", widget)
    }

    fn gtk_widget_set_double_buffered(
        &mut self,
        widget: Handle,
        double_buffered: bool,
    ) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_widget_set_double_buffered")),
            ("widget", label(widget)),
            ("double_buffered", json!(flag(double_buffered))),
        ]);
        Ok(())
    }

    fn gtk_widget_set_app_paintable(&mut self, widget: Handle, app_paintable: bool) -> Result<()> {
        self.record(vec![
            ("fn", json!("gtk_widget_set_app_paintable")),
            ("widget", label(widget)),
            ("app_paintable", json!(flag(app_paintable))),
        ]);
        Ok(())
    }

    fn gtk_widget_get_double_buffered(&mut self, widget: Handle) -> Result<bool> {
        self.bool_call("gtk_widget_get_double_buffered", "widget", widget)
    }

    fn gdk_display_get_default(&mut self) -> Result<Handle> {
        self.call0("gdk_display_get_default");
        self.reply_handle("gdk_display_get_default")
    }

    fn gdk_window_get_origin(&mut self, window: Handle) -> Result<(i32, i32)> {
        self.call1("gdk_window_get_origin", "window", window);
        let [x, y] = self.reply_ints::<2>("gdk_window_get_origin")?;
        Ok((x, y))
    }

    fn gdk_window_get_frame_extents(&mut self, window: Handle) -> Result<Rect> {
        self.call1("gdk_window_get_frame_extents", "window", window);
        let [x, y, width, height] = self.reply_ints::<4>("gdk_window_get_frame_extents")?;
        Ok(Rect {
            x,
            y,
            width,
            height,
        })
    }

    fn gdk_x11_window_get_xid(&mut self, window: Handle) -> Result<u64> {
        self.call1("gdk_x11_window_get_xid", "window", window);
        self.reply_ulong("gdk_x11_window_get_xid")
    }

    fn gdk_x11_display_get_xdisplay(&mut self, display: Handle) -> Result<Handle> {
        self.handle_call("gdk_x11_display_get_xdisplay", "display", display)
    }

    fn gdk_window_get_display(&mut self, window: Handle) -> Result<Handle> {
        self.handle_call("gdk_window_get_display", "window", window)
    }

    fn gdk_wayland_window_set_application_id(&mut self, window: Handle, id: &[u8]) -> Result<()> {
        self.record(vec![
            ("fn", json!("gdk_wayland_window_set_application_id")),
            ("window", label(window)),
            ("application_id", json!(hex(id))),
        ]);
        Ok(())
    }

    fn gdk_display_get_monitor_at_window(
        &mut self,
        display: Handle,
        window: Handle,
    ) -> Result<Handle> {
        self.record(vec![
            ("fn", json!("gdk_display_get_monitor_at_window")),
            ("display", label(display)),
            ("window", label(window)),
        ]);
        self.reply_handle("gdk_display_get_monitor_at_window")
    }

    fn gdk_monitor_get_refresh_rate(&mut self, monitor: Handle) -> Result<i32> {
        self.call1("gdk_monitor_get_refresh_rate", "monitor", monitor);
        self.reply_int("gdk_monitor_get_refresh_rate")
    }

    fn gdk_event_get_keyval(&mut self, event: Ptr) -> Result<Option<u32>> {
        self.call1("gdk_event_get_keyval", "event", Some(event));
        let reply = self.next("gdk_event_get_keyval")?;
        if reply.is_null() {
            return Ok(None);
        }
        Ok(Some(
            unsigned_in(&reply, u64::from(u32::MAX), "reply")? as u32
        ))
    }

    fn gdk_event_free(&mut self, event: Handle) -> Result<()> {
        self.void_call("gdk_event_free", "event", event)
    }

    fn gdk_display_get_default_seat(&mut self, display: Handle) -> Result<Handle> {
        self.handle_call("gdk_display_get_default_seat", "display", display)
    }

    fn gdk_seat_get_pointer(&mut self, seat: Handle) -> Result<Handle> {
        self.handle_call("gdk_seat_get_pointer", "seat", seat)
    }

    fn gdk_device_get_window_at_position(&mut self, device: Handle) -> Result<Handle> {
        self.record(vec![
            ("fn", json!("gdk_device_get_window_at_position")),
            ("device", label(device)),
            ("win_x", json!(false)),
            ("win_y", json!(false)),
        ]);
        self.reply_handle("gdk_device_get_window_at_position")
    }

    fn gdk_cursor_new_for_display(&mut self, display: Handle, cursor_type: i32) -> Result<Handle> {
        self.record(vec![
            ("fn", json!("gdk_cursor_new_for_display")),
            ("display", label(display)),
            ("cursor_type", json!(cursor_type)),
        ]);
        self.reply_handle("gdk_cursor_new_for_display")
    }

    fn gdk_window_get_cursor(&mut self, window: Handle) -> Result<Handle> {
        self.handle_call("gdk_window_get_cursor", "window", window)
    }

    fn gdk_window_set_cursor(&mut self, window: Handle, cursor: Handle) -> Result<()> {
        self.record(vec![
            ("fn", json!("gdk_window_set_cursor")),
            ("window", label(window)),
            ("cursor", label(cursor)),
        ]);
        Ok(())
    }

    fn gdk_wayland_display_get_wl_display(&mut self, display: Handle) -> Result<Handle> {
        self.handle_call("gdk_wayland_display_get_wl_display", "display", display)
    }

    fn gdk_wayland_window_get_wl_surface(&mut self, window: Handle) -> Result<Handle> {
        self.handle_call("gdk_wayland_window_get_wl_surface", "window", window)
    }

    fn gdk_wayland_device_get_wl_pointer(&mut self, device: Handle) -> Result<Handle> {
        self.handle_call("gdk_wayland_device_get_wl_pointer", "device", device)
    }

    fn gdk_window_get_frame_clock(&mut self, window: Handle) -> Result<Handle> {
        self.handle_call("gdk_window_get_frame_clock", "window", window)
    }

    fn gdk_window_get_geometry(&mut self, window: Handle) -> Result<Rect> {
        self.call1("gdk_window_get_geometry", "window", window);
        let [x, y, width, height] = self.reply_ints::<4>("gdk_window_get_geometry")?;
        Ok(Rect {
            x,
            y,
            width,
            height,
        })
    }

    fn gdk_window_get_toplevel(&mut self, window: Handle) -> Result<Handle> {
        self.handle_call("gdk_window_get_toplevel", "window", window)
    }

    fn gdk_window_ensure_native(&mut self, window: Handle) -> Result<bool> {
        self.bool_call("gdk_window_ensure_native", "window", window)
    }

    fn gdk_window_is_viewable(&mut self, window: Handle) -> Result<bool> {
        self.bool_call("gdk_window_is_viewable", "window", window)
    }

    fn gdk_window_show_unraised(&mut self, window: Handle) -> Result<()> {
        self.void_call("gdk_window_show_unraised", "window", window)
    }

    fn gdk_display_flush(&mut self, display: Handle) -> Result<()> {
        self.void_call("gdk_display_flush", "display", display)
    }

    fn gdk_window_set_background_rgba(&mut self, window: Handle, rgba: &GdkRgba) -> Result<()> {
        self.record(vec![
            ("fn", json!("gdk_window_set_background_rgba")),
            ("window", label(window)),
            (
                "rgba",
                json!([
                    bits(rgba.red),
                    bits(rgba.green),
                    bits(rgba.blue),
                    bits(rgba.alpha)
                ]),
            ),
        ]);
        Ok(())
    }

    fn x_alloc_class_hint(&mut self) -> Result<Handle> {
        self.call0("XAllocClassHint");
        let reply = self.next("XAllocClassHint")?;
        if reply.is_null() {
            return Ok(None);
        }
        Ok(Some(handle_of(&reply, "reply")?))
    }

    fn x_set_class_hint(
        &mut self,
        display: Handle,
        window: u64,
        hints: Ptr,
        res_name: &[u8],
        res_class: &[u8],
    ) -> Result<()> {
        if display.is_none() {
            return host("undefined: XSetClassHint on a null Display");
        }
        self.record(vec![
            ("fn", json!("XSetClassHint")),
            ("display", label(display)),
            ("window", json!(window)),
            ("hints", json!(hints.0)),
            ("res_name", json!(hex(res_name))),
            ("res_class", json!(hex(res_class))),
        ]);
        Ok(())
    }

    fn x_free(&mut self, data: Handle) -> Result<()> {
        self.void_call("XFree", "data", data)
    }

    fn x_set_window_background_pixmap(
        &mut self,
        display: Handle,
        window: u64,
        pixmap: u64,
    ) -> Result<()> {
        if display.is_none() {
            return host("undefined: XSetWindowBackgroundPixmap on a null Display");
        }
        self.record(vec![
            ("fn", json!("XSetWindowBackgroundPixmap")),
            ("display", label(display)),
            ("window", json!(window)),
            ("pixmap", json!(pixmap)),
        ]);
        Ok(())
    }

    fn dlsym_default(&mut self, symbol: &[u8]) -> Result<Handle> {
        self.record(vec![
            ("fn", json!("dlsym")),
            ("handle", json!("RTLD_DEFAULT")),
            ("symbol", json!(hex(symbol))),
        ]);
        if !self.reply_bool("dlsym")? {
            return Ok(None);
        }
        // The address of the WebKit function: one recorder per symbol.
        match symbol {
            b"webkit_web_view_get_context" => Ok(Some(Ptr(1))),
            b"webkit_web_context_get_website_data_manager" => Ok(Some(Ptr(2))),
            b"webkit_website_data_manager_clear" => Ok(Some(Ptr(3))),
            _ => host("undefined: unknown symbol"),
        }
    }

    fn webkit_web_view_get_context(&mut self, function: Ptr, web_view: Ptr) -> Result<Handle> {
        if function != Ptr(1) {
            return host("undefined: wrong function pointer");
        }
        self.call1("webkit_web_view_get_context", "web_view", Some(web_view));
        self.reply_handle("webkit_web_view_get_context")
    }

    fn webkit_web_context_get_website_data_manager(
        &mut self,
        function: Ptr,
        context: Ptr,
    ) -> Result<Handle> {
        if function != Ptr(2) {
            return host("undefined: wrong function pointer");
        }
        self.call1(
            "webkit_web_context_get_website_data_manager",
            "context",
            Some(context),
        );
        self.reply_handle("webkit_web_context_get_website_data_manager")
    }

    fn webkit_website_data_manager_clear(
        &mut self,
        function: Ptr,
        manager: Ptr,
        types: i32,
        timespan: i64,
    ) -> Result<()> {
        if function != Ptr(3) {
            return host("undefined: wrong function pointer");
        }
        self.record(vec![
            ("fn", json!("webkit_website_data_manager_clear")),
            ("manager", json!(manager.0)),
            ("types", json!(types)),
            ("timespan", json!(timespan)),
            ("cancellable", Value::Null),
            ("callback", Value::Null),
            ("user_data", Value::Null),
        ]);
        Ok(())
    }

    fn wl_display_roundtrip(
        &mut self,
        display: Handle,
        dispatch: &mut Each<'_, Self, WlEvent>,
    ) -> Result<i32> {
        let function = "wl_display_roundtrip";
        Self::require_proxy(display, function)?;
        self.call1(function, "display", display);
        let reply = self.next(function)?;
        let ok = reply.as_object().is_some_and(|o| {
            o.len() == 2
                && o.contains_key("result")
                && o.get("events")
                    .and_then(Value::as_array)
                    .is_some_and(|e| e.len() <= 8)
        });
        if !ok {
            return bad(function);
        }
        let result = integer_in(
            &reply["result"],
            i64::from(i32::MIN),
            i64::from(i32::MAX),
            "reply",
        )? as i32;
        for event in reply["events"].as_array().cloned().unwrap_or_default() {
            self.dispatch_event(&event, dispatch)?;
        }
        Ok(result)
    }

    fn wl_display_get_registry(&mut self, display: Handle) -> Result<Handle> {
        Self::require_proxy(display, "wl_display_get_registry")?;
        self.handle_call("wl_display_get_registry", "display", display)
    }

    fn wl_registry_add_listener(
        &mut self,
        registry: Handle,
        listener: Option<&RegistryListener>,
        data: Handle,
    ) -> Result<i32> {
        Self::require_proxy(registry, "wl_registry_add_listener")?;
        let name = match listener {
            None => Value::Null,
            Some(l) if *l == REGISTRY_LISTENER => json!("registry_listener"),
            Some(_) => return host("undefined: unknown listener"),
        };
        self.record(vec![
            ("fn", json!("wl_registry_add_listener")),
            ("registry", label(registry)),
            ("listener", name),
            ("data", label(data)),
        ]);
        let result = self.reply_int("wl_registry_add_listener")?;
        if let (Some(registry), Some(_)) = (registry, listener) {
            self.listeners
                .insert(registry.0, (Listener::Registry, data));
        }
        Ok(result)
    }

    fn wl_registry_bind(
        &mut self,
        registry: Handle,
        name: u32,
        interface: BindInterface,
        version: u32,
    ) -> Result<Handle> {
        Self::require_proxy(registry, "wl_registry_bind")?;
        self.record(vec![
            ("fn", json!("wl_registry_bind")),
            ("registry", label(registry)),
            ("name", json!(name)),
            ("interface", json!(interface.symbol())),
            ("version", json!(version)),
        ]);
        self.reply_handle("wl_registry_bind")
    }

    fn wl_compositor_create_region(&mut self, compositor: Handle) -> Result<Handle> {
        Self::require_proxy(compositor, "wl_compositor_create_region")?;
        self.handle_call("wl_compositor_create_region", "compositor", compositor)
    }

    fn wl_region_add(
        &mut self,
        region: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> Result<()> {
        Self::require_proxy(region, "wl_region_add")?;
        self.record(vec![
            ("fn", json!("wl_region_add")),
            ("region", label(region)),
            ("x", json!(x)),
            ("y", json!(y)),
            ("width", json!(width)),
            ("height", json!(height)),
        ]);
        Ok(())
    }

    fn wl_region_destroy(&mut self, region: Handle) -> Result<()> {
        Self::require_proxy(region, "wl_region_destroy")?;
        self.void_call("wl_region_destroy", "region", region)
    }

    fn wl_proxy_set_user_data(&mut self, proxy: Handle, data: Handle) -> Result<()> {
        Self::require_proxy(proxy, "wl_proxy_set_user_data")?;
        self.record(vec![
            ("fn", json!("wl_proxy_set_user_data")),
            ("proxy", label(proxy)),
            ("user_data", label(data)),
        ]);
        Ok(())
    }

    fn wl_proxy_get_user_data(&mut self, proxy: Handle) -> Result<Handle> {
        Self::require_proxy(proxy, "wl_proxy_get_user_data")?;
        self.handle_call("wl_proxy_get_user_data", "proxy", proxy)
    }

    fn wl_proxy_get_version(&mut self, proxy: Handle) -> Result<u32> {
        Self::require_proxy(proxy, "wl_proxy_get_version")?;
        self.call1("wl_proxy_get_version", "proxy", proxy);
        self.reply_uint("wl_proxy_get_version")
    }

    fn wl_proxy_marshal_flags(
        &mut self,
        proxy: Handle,
        opcode: u32,
        interface: Option<InterfaceSymbol>,
        version: u32,
        flags: u32,
        args: &[Argument<Handle>],
    ) -> Result<Handle> {
        Self::require_proxy(proxy, "wl_proxy_marshal_flags")?;
        let value = |arg: &Argument<Handle>| match arg {
            Argument::NewId => json!("new_id"),
            Argument::Object(object) => json!({"object": label(*object)}),
            Argument::Uint(v) => json!({"uint": v}),
            Argument::Fixed(v) => json!({"fixed": v}),
        };
        let destroy = flags & WL_MARSHAL_FLAG_DESTROY != 0;
        let request = match interface {
            Some(InterfaceSymbol::ZwpLockedPointerV1) => "lock_pointer",
            Some(InterfaceSymbol::ZwpConfinedPointerV1) => "confine_pointer",
            _ if opcode == 1 && !destroy => "set_cursor_position_hint",
            _ if opcode == 0 && destroy => "destroy",
            _ => return host("undefined: unexpected wl_proxy_marshal_flags request"),
        };
        self.record(vec![
            ("fn", json!("wl_proxy_marshal_flags")),
            ("proxy", label(proxy)),
            ("opcode", json!(opcode)),
            (
                "interface",
                interface.map_or(Value::Null, |i| json!(i.symbol())),
            ),
            ("version", json!(version)),
            ("flags", json!(flags)),
            ("request", json!(request)),
            ("args", Value::Array(args.iter().map(value).collect())),
        ]);
        if destroy {
            return Ok(None);
        }
        self.reply_handle("wl_proxy_marshal_flags")
    }

    fn wl_proxy_add_listener(
        &mut self,
        proxy: Handle,
        implementation: Option<&[Handler]>,
        data: Handle,
    ) -> Result<i32> {
        Self::require_proxy(proxy, "wl_proxy_add_listener")?;
        let listener = match implementation {
            None => None,
            Some([Handler::LockedHandler, Handler::UnlockedHandler]) => {
                Some(Listener::LockedPointer)
            }
            Some([Handler::ConfinedHandler, Handler::UnconfinedHandler]) => {
                Some(Listener::ConfinedPointer)
            }
            Some(_) => return host("undefined: unknown listener"),
        };
        self.record(vec![
            ("fn", json!("wl_proxy_add_listener")),
            ("proxy", label(proxy)),
            (
                "implementation",
                listener.map_or(Value::Null, |l| json!(l.name())),
            ),
            ("data", label(data)),
        ]);
        let result = self.reply_int("wl_proxy_add_listener")?;
        if let (Some(proxy), Some(listener)) = (proxy, listener) {
            self.listeners.insert(proxy.0, (listener, data));
        }
        Ok(result)
    }
}

fn object_value(property: &[u8], value: i32) -> Value {
    json!({"name": hex(property), "value": value})
}
