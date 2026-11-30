// SPDX-License-Identifier: GPL-3.0-or-later
//! The case runner: request validation (order and messages as the C++ adapter's `run` and
//! `call`), the steps, and the calls into `kicad-kiplatform-wxgtk`.

use std::collections::BTreeMap;

use kicad_kiplatform::touchpad::TouchpadGestureCallback;
use kicad_kiplatform_wxgtk::host::{Colour, Handle, Handler, Method, Ptr, UiError};
use kicad_kiplatform_wxgtk::ui::{self, canvas_overlay, NativeHandle, SizeEvent, UiState};
use kicad_kiplatform_wxgtk::{touchpad, webview};
use kicad_map_helpers::WxString;
use serde_json::{json, Value};

use crate::json::{bits, object};
use crate::script::{
    colour_json, colour_of, event_of, handle_of, integer_in, unsigned_in, Object, Script,
    MAX_OBJECT, MIN_OBJECT,
};

const MAX_STEPS: usize = 32;
const MAX_OBJECTS: usize = 32;
const MAX_REPLIES: usize = 64;
const MAX_UNITS: usize = 256;
/// `wxCURSOR_MAX`.
const WX_CURSOR_MAX: i64 = 29;

/// Why a request produced no result.
#[derive(Debug)]
pub enum Refusal {
    /// A malformed request or an undefined evaluation (`invalid_input`).
    Input(String),
    /// A call into code no accepted unit implements.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl From<UiError> for Refusal {
    fn from(error: UiError) -> Self {
        match error {
            UiError::Undefined(message) => Self::Input(format!("undefined: {message}")),
            UiError::Host(message) => Self::Input(message),
            UiError::Alloc => Self::Input("std::bad_alloc".to_owned()),
            UiError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}

type Result<T> = core::result::Result<T, Refusal>;

fn refuse<T>(message: impl Into<String>) -> Result<T> {
    Err(Refusal::Input(message.into()))
}

fn has_keys(value: &Value, fields: &[&str]) -> bool {
    value.as_object().is_some_and(|object| {
        object.len() == fields.len() && fields.iter().all(|f| object.contains_key(*f))
    })
}

fn require_keys(value: &Value, fields: &[&str], place: &str) -> Result<()> {
    if has_keys(value, fields) {
        Ok(())
    } else {
        refuse(format!("unexpected or missing field: {place}"))
    }
}

fn bool_of(value: &Value, what: &str) -> Result<bool> {
    value
        .as_bool()
        .map_or_else(|| refuse(format!("invalid {what}")), Ok)
}

fn int_of(value: &Value, what: &str) -> Result<i32> {
    Ok(integer_in(value, i64::from(i32::MIN), i64::from(i32::MAX), what)? as i32)
}

fn units_of(value: &Value, what: &str) -> Result<WxString> {
    let Some(items) = value.as_array().filter(|a| a.len() <= MAX_UNITS) else {
        return refuse(format!("invalid {what}"));
    };
    let mut units = Vec::new();
    for item in items {
        units.push(int_of(item, what)?);
    }
    WxString::from_units(&units).map_err(|_| Refusal::Input("std::bad_alloc".to_owned()))
}

/// The runner: the scripted host and ui.cpp's file-static state.
struct Runner {
    host: Script,
    state: UiState,
}

impl Runner {
    fn object_of(&self, value: &Value, what: &str, nullable: bool) -> Result<Handle> {
        if value.is_null() {
            if !nullable {
                return refuse(format!("undefined: null {what}"));
            }
            return Ok(None);
        }
        let id = integer_in(value, MIN_OBJECT, MAX_OBJECT, what)?;
        if !self.host.objects.contains_key(&id) {
            return refuse(format!("unknown object: {what}"));
        }
        Ok(Some(Ptr(id as u64)))
    }

    fn window(&self, value: &Value, what: &str) -> Result<Ptr> {
        match self.object_of(value, what, false)? {
            Some(window) => Ok(window),
            None => refuse(format!("undefined: null {what}")),
        }
    }

    fn is_overlay(&self, window: Ptr) -> bool {
        self.host
            .objects
            .get(&(window.0 as i64))
            .is_some_and(|o| o.overlay)
    }

    fn is_live(&self, data: Handle) -> bool {
        data.is_some_and(|d| self.host.objects.contains_key(&(d.0 as i64)))
    }

    /// One step.
    fn call(&mut self, name: &str, args: &Value) -> Result<Vec<(&'static str, Value)>> {
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        let returned: Value;

        match name {
            "IsDarkTheme" => {
                require_keys(args, &[], "args")?;
                returned = json!(ui::is_dark_theme(&mut self.host)?);
            }
            "GetDialogBGColour" => {
                require_keys(args, &[], "args")?;
                returned = colour_json(ui::get_dialog_bg_colour(&mut self.host)?);
            }
            "GetInfoBarColours" => {
                require_keys(args, &["fg", "bg"], "args")?;
                let mut fg = colour_of(&args["fg"], "fg")?;
                let mut bg = colour_of(&args["bg"], "bg")?;
                ui::get_info_bar_colours(&mut self.host, &mut fg, &mut bg)?;
                returned = Value::Null;
                out.push(("fg", colour_json(fg)));
                out.push(("bg", colour_json(bg)));
            }
            "CreateCanvasOverlay" => {
                require_keys(args, &["canvas"], "args")?;
                let canvas = self.object_of(&args["canvas"], "aCanvas", true)?;
                let overlay = ui::create_canvas_overlay(&mut self.host, canvas)?;
                returned = overlay.map_or(Value::Null, |o| json!(o.0));
            }
            "ForceFocus"
            | "GetRestorablePosition"
            | "GetPixelScaleFactor"
            | "GetContentScaleFactor"
            | "GetDisplayRefreshRate"
            | "GetUnobscuredSize"
            | "RebindOnRealize"
            | "InfiniteDragPrepareWindow" => {
                require_keys(args, &["window"], "args")?;
                let window = self.window(&args["window"], "aWindow")?;
                let host = &mut self.host;
                returned = match name {
                    "ForceFocus" => {
                        ui::force_focus(host, window)?;
                        Value::Null
                    }
                    "GetRestorablePosition" => {
                        let p = ui::get_restorable_position(host, window)?;
                        json!([p.x, p.y])
                    }
                    "GetPixelScaleFactor" => json!(bits(ui::get_pixel_scale_factor(host, window)?)),
                    "GetContentScaleFactor" => {
                        json!(bits(ui::get_content_scale_factor(host, window)?))
                    }
                    "GetDisplayRefreshRate" => {
                        json!(bits(ui::get_display_refresh_rate(host, window)?))
                    }
                    "GetUnobscuredSize" => {
                        let s = ui::get_unobscured_size(host, window)?;
                        json!([s.x, s.y])
                    }
                    "RebindOnRealize" => {
                        ui::rebind_on_realize(host, window)?;
                        Value::Null
                    }
                    _ => json!(ui::infinite_drag_prepare_window(
                        host,
                        &mut self.state,
                        window
                    )?),
                };
            }
            "IsWindowActive"
            | "StabilizeWindowPosition"
            | "ImeNotifyCancelComposition"
            | "PrepareForExternalRendering"
            | "KeepAboveExternalRendering"
            | "CancelPendingScroll"
            | "ReparentModal"
            | "FixupCancelButtonCmdKeyCollision"
            | "SetFloatLevel"
            | "ReleaseChildWindow" => {
                require_keys(args, &["window"], "args")?;
                let window = self.object_of(&args["window"], "aWindow", true)?;
                let host = &mut self.host;
                returned = match name {
                    "IsWindowActive" => json!(ui::is_window_active(host, window)?),
                    "StabilizeWindowPosition" => {
                        ui::stabilize_window_position(host, window)?;
                        Value::Null
                    }
                    "ImeNotifyCancelComposition" => {
                        ui::ime_notify_cancel_composition(host, window)?;
                        Value::Null
                    }
                    "PrepareForExternalRendering" => {
                        ui::prepare_for_external_rendering(host, window)?;
                        Value::Null
                    }
                    "KeepAboveExternalRendering" => {
                        ui::keep_above_external_rendering(host, window)?;
                        Value::Null
                    }
                    "CancelPendingScroll" => {
                        ui::cancel_pending_scroll(host, window)?;
                        Value::Null
                    }
                    "ReparentModal" => {
                        ui::reparent_modal(window);
                        Value::Null
                    }
                    "FixupCancelButtonCmdKeyCollision" => {
                        ui::fixup_cancel_button_cmd_key_collision(window);
                        Value::Null
                    }
                    "SetFloatLevel" => {
                        ui::set_float_level(window);
                        Value::Null
                    }
                    _ => {
                        ui::release_child_window(window);
                        Value::Null
                    }
                };
            }
            "ReparentWindow" => {
                require_keys(args, &["window", "parent"], "args")?;
                let window = self.object_of(&args["window"], "aWindow", true)?;
                let parent = self.object_of(&args["parent"], "aParent", true)?;
                ui::reparent_window(window, parent);
                returned = Value::Null;
            }
            "ImmControl" => {
                require_keys(args, &["window", "enable"], "args")?;
                let window = self.object_of(&args["window"], "aWindow", true)?;
                ui::imm_control(window, bool_of(&args["enable"], "enable")?);
                returned = Value::Null;
            }
            "SetOverlayScrolling" => {
                require_keys(args, &["window", "overlay"], "args")?;
                let window = self.window(&args["window"], "aWindow")?;
                let overlay = bool_of(&args["overlay"], "overlay")?;
                ui::set_overlay_scrolling(&mut self.host, window, overlay)?;
                returned = Value::Null;
            }
            "SetWMClass" => {
                require_keys(args, &["window", "class"], "args")?;
                let window = self.object_of(&args["window"], "aWindow", true)?;
                let class = units_of(&args["class"], "class")?;
                ui::set_wm_class(&mut self.host, window, &class)?;
                returned = Value::Null;
            }
            "IsStockCursorOk" => {
                require_keys(args, &["cursor"], "args")?;
                let cursor = integer_in(&args["cursor"], 0, WX_CURSOR_MAX - 1, "cursor")? as i32;
                returned = json!(ui::is_stock_cursor_ok(cursor));
            }
            "LargeChoiceBoxHack" | "EllipsizeChoiceBox" => {
                require_keys(args, &["choice"], "args")?;
                let choice = self.window(&args["choice"], "aChoice")?;
                if name == "LargeChoiceBoxHack" {
                    ui::large_choice_box_hack(&mut self.host, choice)?;
                } else {
                    ui::ellipsize_choice_box(&mut self.host, choice)?;
                }
                returned = Value::Null;
            }
            "AllowIconsInMenus"
            | "SupportsKeyState"
            | "GetMousePosition"
            | "InfiniteDragReleaseWindow"
            | "GetNativePopupDismissalEvent"
            | "IsNativeTouchpadGestureAvailable" => {
                require_keys(args, &[], "args")?;
                let host = &mut self.host;
                returned = match name {
                    "AllowIconsInMenus" => json!(ui::allow_icons_in_menus(host)?),
                    "SupportsKeyState" => json!(ui::supports_key_state(host)?),
                    "GetMousePosition" => {
                        let p = ui::get_mouse_position(host, &mut self.state)?;
                        json!([p.x, p.y])
                    }
                    "InfiniteDragReleaseWindow" => {
                        ui::infinite_drag_release_window(host, &mut self.state)?;
                        Value::Null
                    }
                    "GetNativePopupDismissalEvent" => {
                        let key = ui::get_native_popup_dismissal_event(host)?;
                        object(vec![
                            ("key_code", json!(key.key_code)),
                            ("shift", json!(key.shift)),
                            ("control", json!(key.control)),
                            ("alt", json!(key.alt)),
                            ("meta", json!(key.meta)),
                        ])
                    }
                    _ => json!(touchpad::is_native_touchpad_gesture_available()),
                };
            }
            "PrepareChoicePopup" => {
                require_keys(args, &["control"], "args")?;
                let control = self.object_of(&args["control"], "aControl", true)?;
                returned = json!(ui::prepare_choice_popup(&mut self.host, control)?);
            }
            "WarpPointer" => {
                require_keys(args, &["window", "x", "y"], "args")?;
                let window = self.window(&args["window"], "aWindow")?;
                let x = int_of(&args["x"], "x")?;
                let y = int_of(&args["y"], "y")?;
                returned = json!(ui::warp_pointer(
                    &mut self.host,
                    &mut self.state,
                    window,
                    x,
                    y
                )?);
            }
            "AllowNetworkFileSystems" => {
                require_keys(args, &["dialog"], "args")?;
                let dialog = self.window(&args["dialog"], "aDialog")?;
                ui::allow_network_file_systems(&mut self.host, dialog)?;
                returned = Value::Null;
            }
            "GetColumnWidth" => {
                require_keys(args, &["column"], "args")?;
                let column = self.window(&args["column"], "aColumn")?;
                returned = json!(ui::get_column_width(&mut self.host, column)?);
            }
            "GetNativeWindowHandles" => {
                require_keys(args, &["window", "display_type"], "args")?;
                let window = self.object_of(&args["window"], "aWindow", true)?;
                let want = bool_of(&args["display_type"], "display_type")?;
                let handles = ui::get_native_window_handles(&mut self.host, window, want)?;
                returned = Value::Null;
                out.push((
                    "handle",
                    match handles.handle {
                        NativeHandle::Pointer(None) => Value::Null,
                        NativeHandle::Pointer(Some(p)) => json!(p.0),
                        NativeHandle::Xid(xid) => json!({"value": xid}),
                    },
                ));
                out.push((
                    "display",
                    handles.display.map_or(Value::Null, |d| json!(d.0)),
                ));
                out.push((
                    "display_type",
                    handles.display_type.map_or(Value::Null, |t| json!(t)),
                ));
            }
            "CreateTouchpadGestureHandler" => {
                require_keys(args, &["window", "callback"], "args")?;
                let window = self.object_of(&args["window"], "aInputWindow", true)?;
                let callback = if bool_of(&args["callback"], "callback")? {
                    TouchpadGestureCallback::new(|_| {})
                } else {
                    TouchpadGestureCallback::empty()
                };
                let handler = touchpad::create_touchpad_gesture_handler(window, callback);
                returned = if handler.is_some() {
                    json!("handler")
                } else {
                    Value::Null
                };
            }
            "SaveCookies" | "LoadCookies" => {
                require_keys(args, &["webview", "file"], "args")?;
                let view = self.object_of(&args["webview"], "aWebView", true)?;
                let file = units_of(&args["file"], "file")?;
                returned = json!(if name == "SaveCookies" {
                    webview::save_cookies(view, &file)
                } else {
                    webview::load_cookies(view, &file)
                });
            }
            "DeleteCookies" => {
                require_keys(args, &["webview"], "args")?;
                let view = self.object_of(&args["webview"], "aWebView", true)?;
                returned = json!(webview::delete_cookies(&mut self.host, view)?);
            }
            "Raise" => {
                require_keys(args, &["window"], "args")?;
                let window = self.window(&args["window"], "window")?;
                if self.is_overlay(window) {
                    canvas_overlay::raise(&mut self.host, window)?;
                } else {
                    self.host.calls.push(object(vec![
                        ("fn", json!("wxWindow::Raise")),
                        ("window", json!(window.0)),
                    ]));
                }
                returned = Value::Null;
            }
            "Show" => {
                require_keys(args, &["window", "show"], "args")?;
                let window = self.window(&args["window"], "window")?;
                let show = bool_of(&args["show"], "show")?;
                returned = json!(if self.is_overlay(window) {
                    canvas_overlay::show(&mut self.host, window, show)?
                } else {
                    self.host.calls.push(object(vec![
                        ("fn", json!("wxWindow::Show")),
                        ("window", json!(window.0)),
                        ("show", json!(show)),
                    ]));
                    match self.host.next("wxWindow::Show")? {
                        Value::Bool(b) => b,
                        _ => return refuse("invalid reply: wxWindow::Show"),
                    }
                });
            }
            "emit" => {
                require_keys(args, &["handler_id", "event"], "args")?;
                let id = unsigned_in(&args["handler_id"], u64::MAX, "handler_id")?;
                let Some(connection) = self.host.connections.get(&id).copied() else {
                    return refuse("unknown handler_id");
                };
                let is_event = connection.handler == Handler::OnChoicePopupEvent;
                if is_event == args["event"].is_null() {
                    return refuse("invalid event");
                }
                returned = match connection.handler {
                    Handler::SetWindowClassHint => {
                        ui::set_window_class_hint(&mut self.host, connection.instance)?;
                        Value::Null
                    }
                    Handler::OnChoicePopupEvent => {
                        let event = event_of(&args["event"], "event")?;
                        json!(ui::on_choice_popup_event(
                            &mut self.host,
                            connection.instance,
                            &event
                        )?)
                    }
                    Handler::OnChoicePopupHidden => {
                        ui::on_choice_popup_hidden(&mut self.host, connection.instance)?;
                        Value::Null
                    }
                    Handler::OnFrameClockAfterPaint => {
                        ui::on_frame_clock_after_paint(
                            &mut self.host,
                            &mut self.state,
                            connection.instance,
                            connection.data,
                        )?;
                        Value::Null
                    }
                    Handler::RebindRealizedWindow => {
                        let Some(window) =
                            connection.data.filter(|_| self.is_live(connection.data))
                        else {
                            return refuse("undefined: handler data is not a live window");
                        };
                        ui::rebind_realized_window(&mut self.host, window)?;
                        Value::Null
                    }
                    Handler::OnCanvasMap => {
                        let Some(overlay) =
                            connection.data.filter(|_| self.is_live(connection.data))
                        else {
                            return refuse("undefined: handler data is not a live window");
                        };
                        canvas_overlay::on_canvas_map(
                            &mut self.host,
                            connection.instance,
                            overlay,
                        )?;
                        Value::Null
                    }
                    _ => return refuse("unknown handler_id"),
                };
            }
            "size_event" => {
                require_keys(args, &["window"], "args")?;
                let window = self.window(&args["window"], "window")?.0 as i64;
                let found: Vec<(i64, i64)> = self
                    .host
                    .bindings
                    .iter()
                    .copied()
                    .filter(|b| b.0 == window)
                    .collect();
                if found.len() != 1 {
                    return refuse("invalid size_event");
                }
                let mut event = SizeEvent::default();
                canvas_overlay::on_canvas_size(&mut self.host, Ptr(found[0].1 as u64), &mut event)?;
                returned = Value::Null;
                out.push(("skipped", json!(event.skipped)));
            }
            "idle" => {
                require_keys(args, &[], "args")?;
                // wx runs the queued calls in order; a call queued meanwhile waits.
                let pending = std::mem::take(&mut self.host.pending);
                let mut ran = 0;
                for (window, method) in pending {
                    if !self.host.objects.contains_key(&window) {
                        continue;
                    }
                    match method {
                        Method::Remap => canvas_overlay::remap(&mut self.host, Ptr(window as u64))?,
                        Method::OnCanvasSize => return refuse("unknown call"),
                    }
                    ran += 1;
                }
                returned = json!(ran);
            }
            "delete" => {
                require_keys(args, &["window"], "args")?;
                let window = self.window(&args["window"], "window")?;
                if !self.is_overlay(window) {
                    return refuse("invalid delete");
                }
                canvas_overlay::drop(&mut self.host, window)?;
                let id = window.0 as i64;
                self.host.objects.remove(&id);
                // wx drops the pending events of a destroyed handler.
                self.host.pending.retain(|p| p.0 != id);
                returned = Value::Null;
            }
            _ => return refuse("unknown call"),
        }

        out.push(("returned", returned));
        Ok(out)
    }
}

fn read_objects(host: &mut Script, objects: &Value) -> Result<()> {
    let Some(map) = objects.as_object().filter(|m| m.len() <= MAX_OBJECTS) else {
        return refuse("invalid objects");
    };
    // nlohmann iterates the keys in sorted order.
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    let mut ids = BTreeMap::new();
    for key in &keys {
        let bytes = key.as_bytes();
        if bytes.is_empty()
            || bytes.len() > 6
            || bytes[0] == b'0'
            || !bytes.iter().all(u8::is_ascii_digit)
        {
            return refuse("invalid objects");
        }
        let id: i64 = key
            .parse()
            .map_err(|_| Refusal::Input("invalid objects".to_owned()))?;
        if !(MIN_OBJECT..=MAX_OBJECT).contains(&id) {
            return refuse("invalid objects");
        }
        let value = &map[key.as_str()];
        require_keys(
            value,
            &["widget", "parent", "children", "top_level", "im_context"],
            "object",
        )?;
        let widget = if value["widget"].is_null() {
            None
        } else {
            Some(handle_of(&value["widget"], "object")?)
        };
        let im_context = if value["im_context"].is_null() {
            None
        } else {
            Some(handle_of(&value["im_context"], "object")?)
        };
        let top_level = bool_of(&value["top_level"], "object")?;
        host.objects.insert(
            id,
            Object {
                widget,
                im_context,
                top_level,
                ..Object::default()
            },
        );
        ids.insert(id, value);
    }
    for (id, value) in ids {
        let parent = object_ref(host, &value["parent"], true)?;
        let Some(children) = value["children"].as_array().filter(|c| c.len() <= 8) else {
            return refuse("invalid object");
        };
        let mut list = Vec::new();
        for child in children {
            match object_ref(host, child, false)? {
                Some(child) => list.push(child),
                None => return refuse("undefined: null object"),
            }
        }
        if let Some(object) = host.objects.get_mut(&id) {
            object.parent = parent;
            object.children = list;
        }
    }
    Ok(())
}

fn object_ref(host: &Script, value: &Value, nullable: bool) -> Result<Option<i64>> {
    if value.is_null() {
        if !nullable {
            return refuse("undefined: null object");
        }
        return Ok(None);
    }
    let id = integer_in(value, MIN_OBJECT, MAX_OBJECT, "object")?;
    if !host.objects.contains_key(&id) {
        return refuse("unknown object: object");
    }
    Ok(Some(id))
}

fn read_replies(host: &mut Script, replies: &Value) -> Result<()> {
    let Some(map) = replies.as_object() else {
        return refuse("invalid replies");
    };
    for queue in map.values() {
        if !queue.as_array().is_some_and(|q| q.len() <= MAX_REPLIES) {
            return refuse("invalid replies");
        }
    }
    for (name, queue) in map {
        host.replies
            .insert(name.clone(), queue.as_array().cloned().unwrap_or_default());
    }
    Ok(())
}

fn statics(state: &UiState) -> Value {
    let handle = |h: Handle| h.map_or(Value::Null, |p| json!(p.0));
    object(vec![
        (
            "warped_from",
            json!([state.warped_from.x, state.warped_from.y]),
        ),
        ("warped_to", json!([state.warped_to.x, state.warped_to.y])),
        ("wl_initialized", json!(state.wl_initialized)),
        ("wl_compositor", handle(state.wl_compositor)),
        (
            "wl_pointer_constraints",
            handle(state.wl_pointer_constraints),
        ),
        ("wl_confined_pointer", handle(state.wl_confined_pointer)),
        ("wl_confinement_region", handle(state.wl_confinement_region)),
        ("wl_locked_flag", json!(state.wl_locked_flag)),
        ("wl_locked_pointer", handle(state.wl_locked_pointer)),
        (
            "after_paint_handler_id",
            json!(state.after_paint_handler_id),
        ),
    ])
}

/// Runs one request's `input`.
pub fn run(input: &Value) -> Result<Value> {
    require_keys(input, &["op", "host", "steps"], "input")?;
    if input["op"] != "run" {
        return refuse("unknown op");
    }
    let host_script = &input["host"];
    require_keys(host_script, &["objects", "replies", "trace"], "host")?;
    let Some(steps) = input["steps"]
        .as_array()
        .filter(|s| !s.is_empty() && s.len() <= MAX_STEPS)
    else {
        return refuse("invalid steps");
    };

    let mut runner = Runner {
        host: Script::default(),
        state: UiState::default(),
    };
    runner.host.trace = bool_of(&host_script["trace"], "trace")?;
    read_objects(&mut runner.host, &host_script["objects"])?;
    read_replies(&mut runner.host, &host_script["replies"])?;

    for step in steps {
        require_keys(step, &["call", "args"], "step")?;
        if !step["call"].is_string() || !step["args"].is_object() {
            return refuse("unexpected or missing field: step");
        }
    }

    let mut results = Vec::new();
    for step in steps {
        runner.host.calls.clear();
        let name = step["call"].as_str().unwrap_or_default();
        let mut out = runner.call(name, &step["args"])?;
        out.push((
            "calls",
            Value::Array(std::mem::take(&mut runner.host.calls)),
        ));
        results.push(object(out));
    }

    for (name, queue) in &runner.host.replies {
        if runner.host.used.get(name).copied().unwrap_or(0) != queue.len() {
            return refuse(format!("unused reply: {name}"));
        }
    }

    Ok(object(vec![
        ("steps", Value::Array(results)),
        ("state", statics(&runner.state)),
    ]))
}

/// Colours in a request, for the generator's checks.
pub fn colour(value: &Value) -> Option<Colour> {
    colour_of(value, "colour").ok()
}
