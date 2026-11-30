// SPDX-License-Identifier: GPL-3.0-or-later
//! The requests for `common/gal/gal_display_options.cpp`, `bitmap_texture.cpp` and
//! `cursors.cpp`, mirroring the same section of `port/oracle/shims/common_gal_p001.cpp`:
//!
//! - `display_options_new`: every member after `GAL_DISPLAY_OPTIONS()`;
//! - `notify_changed`: a program of `SubscribeUnmanaged` (eight recording observers or
//!   `nullptr`), `Unsubscribe` and `NotifyChanged` steps on one options object, each observer
//!   with a scripted action (none, throw, or unsubscribe an observer), and the
//!   `KICAD_GAL_DISPLAY_OPTIONS` trace mask allowed or not; the reply lists the trace records,
//!   each observer call (with whether it received the notifying object and the member it read)
//!   and each notification's outcome;
//! - `fit_image_to_texture`: an image of the request's size; `wxImage::Scale` is recorded and
//!   returns a distinct image, as the oracle's `--wrap` fake does;
//! - `rgb_to_rgba` and `image_to_rgba`: byte buffers (lower-case hex) and an image's data,
//!   alpha and mask colour;
//! - `get_stock_cursor` and `get_cursor` (with `hidpi` null for the default argument):
//!   `GetCursor` runs the production store, which constructs its static store through a
//!   toolkit host and defers at `Pgm()`.
//!
//! Inputs whose C++ evaluation is undefined are refused with `undefined: <operation>`: an
//! `Unsubscribe` before the options have a subscription list (outside a notification, the list
//! exists from the first subscription to the end of the next notification), and an `RgbToRgba`
//! whose loop would access outside its buffers.

use kicad_core::observable::{ArenaId, ObservableArena, ObserverId};
use kicad_core::observable_template::NotifyError;
use kicad_gal::bitmap_texture::WxImage;
use kicad_gal::bitmap_texture_source::{
    fit_image_to_texture, image_to_rgba, rgb_to_rgba, WxImageHost, WxImageResizeQuality,
};
use kicad_gal::cursors::{CursorStoreApi, KiCursor, WxCursor, WxStockCursor, XpmId};
use kicad_gal::cursors_source::{
    get_stock_cursor, CursorAssert, CursorHost, CursorStore, DeferredPgm,
};
use kicad_gal::gal_display_options::{GalDisplayOptions, GalDisplayOptionsMembers};
use kicad_gal::gal_display_options_source::{NotifyChangedError, NotifyChangedHost};
use kicad_gal::{GalError, GalResult, HeaderError, HeaderResult};
use kicad_math::math_util::KimathLog;
use serde_json::{json, Value};

use super::{bits, boolean, decode_bits, field, hex_bytes, integer, keys, Error, Result};

const OBSERVER_COUNT: usize = 8;
const MAX_STEPS: usize = 64;
const MAX_IMAGE_PIXELS: i64 = 1 << 22;
const MAX_DATA_PIXELS: usize = 4096;
const TRACE_MASK: &str = "KICAD_GAL_DISPLAY_OPTIONS";
const REMOVE_WITHOUT_LIST: &str = "OBSERVABLE_BASE::remove_observer without a list";

fn options_json(m: &GalDisplayOptionsMembers) -> Value {
    json!({
        "antialiasing_mode": m.antialiasing_mode.value(),
        "grid_style": m.m_grid_style.value(),
        "grid_snapping": m.m_grid_snapping.value(),
        "grid_line_width": bits(m.m_grid_line_width),
        "grid_min_spacing": bits(m.m_grid_min_spacing),
        "grid_show_major": m.m_grid_show_major,
        "axes_enabled": m.m_axes_enabled,
        "cross_hair_mode": m.m_cross_hair_mode.value(),
        "force_display_cursor": m.m_force_display_cursor,
        "scale_factor": bits(m.m_scale_factor),
    })
}

fn observer(v: &Value, name: &str) -> Result<u32> {
    let max = i64::try_from(OBSERVER_COUNT - 1).map_err(|_| "observer count")?;
    u32::try_from(integer(v, 0, max, name)?)
        .map_err(|_| format!("integer out of range: {name}").into())
}

#[derive(Clone, Copy)]
enum Action {
    None,
    Throw,
    Unsubscribe(u32),
}

enum Step {
    Subscribe(u32),
    SubscribeNull,
    Unsubscribe(u32),
    Notify,
}

/// Why an observer call failed: the recording observer's scripted exception, or a refused
/// `Unsubscribe`.
enum ObserverFailure {
    Threw(u32),
    Observable(String),
}

/// The options, their observers' arena and the request's script.
struct NotifyFixture {
    arena: ObservableArena,
    options: Option<GalDisplayOptions>,
    actions: [Action; OBSERVER_COUNT],
    trace: bool,
    events: Vec<Value>,
}

impl NotifyChangedHost for NotifyFixture {
    type Error = ObserverFailure;

    fn wx_log_trace(&mut self, mask: &str, message: &str) -> core::result::Result<(), Self::Error> {
        // wxLog::IsAllowedTraceMask( mask ), then the recording target, which receives the
        // message wxLog prefixes with its mask: "(mask) ".
        if self.trace && mask == TRACE_MASK {
            self.events
                .push(json!({"trace": {"mask": mask, "message": format!("({mask}) {message}")}}));
        }
        Ok(())
    }

    fn parts(&mut self) -> (&mut ObservableArena, Option<&mut GalDisplayOptions>) {
        (&mut self.arena, self.options.as_mut())
    }

    fn on_gal_display_options_changed(
        &mut self,
        id: ObserverId,
    ) -> core::result::Result<(), Self::Error> {
        let Some(options) = self.options.as_mut() else {
            return Err(ObserverFailure::Observable("options destroyed".into()));
        };
        // The host hands every observer the notifying object itself.
        self.events.push(json!({"observer": id.0, "same": true,
                                "grid_line_width": bits(options.m_grid_line_width)}));
        let action = usize::try_from(id.0)
            .ok()
            .and_then(|i| self.actions.get(i).copied())
            .unwrap_or(Action::None);
        match action {
            Action::None => Ok(()),
            Action::Throw => Err(ObserverFailure::Threw(id.0)),
            Action::Unsubscribe(other) => options
                .observable
                .unsubscribe(&mut self.arena, Some(ObserverId(other)))
                .map_err(|e| ObserverFailure::Observable(format!("{e:?}"))),
        }
    }
}

fn run_notify_changed(v: &Value) -> Result<Value> {
    keys(v, &["op", "trace", "grid_line_width", "actions", "program"])?;
    let trace = boolean(v, "trace")?;
    let grid_line_width = decode_bits(field(v, "grid_line_width")?)?;
    let actions_in = field(v, "actions")?
        .as_array()
        .filter(|a| a.len() == OBSERVER_COUNT)
        .ok_or("expected actions")?;
    let program_in = field(v, "program")?
        .as_array()
        .filter(|a| a.len() <= MAX_STEPS)
        .ok_or("expected program")?;

    let mut actions = [Action::None; OBSERVER_COUNT];
    for (slot, action) in actions.iter_mut().zip(actions_in) {
        *slot = match action {
            Value::String(s) if s == "none" => Action::None,
            Value::String(s) if s == "throw" => Action::Throw,
            Value::Object(o) if o.len() == 1 && o.contains_key("unsubscribe") => {
                Action::Unsubscribe(observer(field(action, "unsubscribe")?, "unsubscribe")?)
            }
            _ => return Err("expected action".into()),
        };
    }

    // Validate the whole program, refusing an undefined step, before running anything.
    let mut program = Vec::with_capacity(program_in.len());
    let mut has_list = false;
    for step in program_in {
        let o = step
            .as_object()
            .filter(|o| o.len() == 1)
            .ok_or("expected step")?;
        let is_true = |name: &str| o.get(name).and_then(Value::as_bool) == Some(true);
        program.push(if let Some(k) = o.get("subscribe") {
            has_list = true;
            Step::Subscribe(observer(k, "subscribe")?)
        } else if o.contains_key("subscribe_null") {
            if !is_true("subscribe_null") {
                return Err("expected step".into());
            }
            has_list = true;
            Step::SubscribeNull
        } else if let Some(k) = o.get("unsubscribe") {
            let k = observer(k, "unsubscribe")?;
            if !has_list {
                return Err(format!("undefined: {REMOVE_WITHOUT_LIST}").into());
            }
            Step::Unsubscribe(k)
        } else if o.contains_key("notify") {
            if !is_true("notify") {
                return Err("expected step".into());
            }
            has_list = false;
            Step::Notify
        } else {
            return Err("expected step".into());
        });
    }

    let mut options = GalDisplayOptions::new();
    options.m_grid_line_width = grid_line_width;
    let mut fixture = NotifyFixture {
        arena: ObservableArena::new(ArenaId(1)),
        options: Some(options),
        actions,
        trace,
        events: Vec::new(),
    };
    let harness = |e: String| Error::Invalid(format!("harness: {e}"));

    for step in program {
        let (arena, options) = fixture.parts();
        let options = options.ok_or("options destroyed")?;
        match step {
            Step::Subscribe(k) => options
                .observable
                .subscribe_unmanaged(arena, Some(ObserverId(k)))
                .map_err(|e| harness(format!("{e:?}")))?,
            Step::SubscribeNull => options
                .observable
                .subscribe_unmanaged(arena, None)
                .map_err(|e| harness(format!("{e:?}")))?,
            Step::Unsubscribe(k) => options
                .observable
                .unsubscribe(arena, Some(ObserverId(k)))
                .map_err(|e| harness(format!("{e:?}")))?,
            Step::Notify => {
                let outcome = match GalDisplayOptions::notify_changed(&mut fixture) {
                    Ok(()) => json!({"notify": "returned"}),
                    Err(NotifyChangedError::Notify(NotifyError::Observer(
                        ObserverFailure::Threw(id),
                    ))) => json!({"notify": "threw", "observer": id}),
                    Err(NotifyChangedError::Notify(NotifyError::Observer(
                        ObserverFailure::Observable(e),
                    ))) => return Err(harness(e)),
                    Err(NotifyChangedError::Trace(_)) => return Err(harness("trace".into())),
                    Err(NotifyChangedError::Notify(other)) => {
                        return Err(harness(format!("notify {}", notify_error(&other))))
                    }
                };
                fixture.events.push(outcome);
            }
        }
    }

    let options = fixture.options.take().ok_or("options destroyed")?;
    let snapshot = options_json(&options.members());
    options
        .destroy(&mut fixture.arena)
        .map_err(|e| harness(format!("{e:?}")))?;
    Ok(json!({"events": fixture.events, "options": snapshot}))
}

fn notify_error(e: &NotifyError<ObserverFailure>) -> String {
    match e {
        NotifyError::Observer(_) | NotifyError::UnwoundDestroyed(_) => "observer".into(),
        NotifyError::Observable(o) => format!("{o:?}"),
        NotifyError::ListInvalidated => "list invalidated".into(),
        NotifyError::Destroyed => "destroyed".into(),
    }
}

// Images --------------------------------------------------------------------------------------

const INPUT: WxImage = WxImage(1);
const SCALED: WxImage = WxImage(2);

/// One host image (the request's) and the images `Scale` returns.
#[derive(Default)]
struct Images {
    width: i32,
    height: i32,
    data: Vec<u8>,
    alpha: Option<Vec<u8>>,
    mask: Option<[u8; 3]>,
    scale_calls: Vec<Value>,
}

impl WxImageHost for Images {
    fn get_width(&self, image: WxImage) -> i32 {
        if image == INPUT {
            self.width
        } else {
            1
        }
    }
    fn get_height(&self, image: WxImage) -> i32 {
        if image == INPUT {
            self.height
        } else {
            1
        }
    }
    fn get_data(&self, _: WxImage) -> Option<&[u8]> {
        Some(&self.data)
    }
    fn has_alpha(&self, _: WxImage) -> bool {
        self.alpha.is_some()
    }
    fn get_alpha(&self, _: WxImage) -> Option<&[u8]> {
        self.alpha.as_deref()
    }
    fn has_mask(&self, _: WxImage) -> bool {
        self.mask.is_some()
    }
    fn get_mask_red(&self, _: WxImage) -> u8 {
        self.mask.map_or(0, |m| m[0])
    }
    fn get_mask_green(&self, _: WxImage) -> u8 {
        self.mask.map_or(0, |m| m[1])
    }
    fn get_mask_blue(&self, _: WxImage) -> u8 {
        self.mask.map_or(0, |m| m[2])
    }
    fn scale(
        &mut self,
        _: WxImage,
        width: i32,
        height: i32,
        quality: WxImageResizeQuality,
    ) -> GalResult<WxImage> {
        self.scale_calls.push(json!([width, height, quality.0]));
        Ok(SCALED)
    }
}

fn read_bytes(v: &Value, max: usize, name: &str) -> Result<Vec<u8>> {
    let message = || Error::Invalid(format!("expected bytes: {name}"));
    let text = v.as_str().ok_or_else(message)?;
    if text.len() % 2 != 0
        || text.len() / 2 > max
        || !text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(message());
    }
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            core::str::from_utf8(pair)
                .ok()
                .and_then(|p| u8::from_str_radix(p, 16).ok())
                .ok_or_else(message)
        })
        .collect()
}

/// The request's image size, as the oracle allocates it (`1 <= width * height <= max`).
fn image_size(v: &Value, max_pixels: i64) -> Result<(i32, i32)> {
    let width = integer(field(v, "width")?, 1, i64::from(i32::MAX), "width")?;
    let height = integer(field(v, "height")?, 1, i64::from(i32::MAX), "height")?;
    if width.saturating_mul(height) > max_pixels {
        return Err("harness limit: image pixels".into());
    }
    let narrow = |n: i64| i32::try_from(n).map_err(|_| Error::Invalid("image size".into()));
    Ok((narrow(width)?, narrow(height)?))
}

fn rgba_result(outcome: GalResult<Vec<u8>>) -> Result<Value> {
    match outcome {
        Ok(rgba) => Ok(json!({"rgba": hex_bytes(&rgba)})),
        Err(GalError::Length { what }) => Ok(json!({"length_error": what})),
        Err(GalError::Alloc) => Ok(json!({"bad_alloc": true})),
        Err(other) => Err(other.into()),
    }
}

// Cursors -------------------------------------------------------------------------------------

/// The toolkit of `CURSOR_STORE`'s constructor: identities only (the oracle's cursors are
/// genuine images and the empty cursors of its `--wrap` fake, never part of a reply).
#[derive(Default)]
struct Toolkit {
    next: u64,
}

impl Toolkit {
    fn fresh(&mut self) -> u64 {
        self.next = self.next.saturating_add(1);
        self.next
    }
}

impl CursorHost for Toolkit {
    fn wx_image_from_xpm(&mut self, _: XpmId) -> HeaderResult<WxImage> {
        Ok(WxImage(self.fresh()))
    }
    fn wx_image_set_option(&mut self, _: WxImage, _: &'static str, _: i32) -> HeaderResult<()> {
        Ok(())
    }
    fn wx_cursor_from_image(&mut self, _: WxImage) -> HeaderResult<WxCursor> {
        Ok(WxCursor(self.fresh()))
    }
    fn wx_image_destroy(&mut self, _: WxImage) -> HeaderResult<()> {
        Ok(())
    }
    fn wx_cursor_from_stock(&mut self, _: WxStockCursor) -> HeaderResult<WxCursor> {
        Ok(WxCursor(self.fresh()))
    }
    fn wx_null_cursor(&mut self) -> WxCursor {
        WxCursor(0)
    }
    fn wx_on_assert(&mut self, _: &CursorAssert) -> HeaderResult<()> {
        Ok(())
    }
}

impl From<HeaderError> for Error {
    fn from(e: HeaderError) -> Self {
        match e {
            HeaderError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            HeaderError::Undefined { operation } => {
                Self::Invalid(format!("undefined: {operation}"))
            }
        }
    }
}

/// The requests of this section; `None` when `op` is none of them.
pub(super) fn run_rest(op: &str, v: &Value, log: &dyn KimathLog) -> Option<Result<Value>> {
    Some(match op {
        "display_options_new" => keys(v, &["op"]).map(|()| {
            let options = GalDisplayOptions::new();
            let snapshot = options_json(&options.members());
            // GAL_DISPLAY_OPTIONS has no observers here; its destruction cannot fail.
            let _ = options.destroy(&mut ObservableArena::new(ArenaId(1)));
            json!({ "options": snapshot })
        }),
        "notify_changed" => run_notify_changed(v),
        "fit_image_to_texture" => run_fit(v, log),
        "rgb_to_rgba" => run_rgb_to_rgba(v),
        "image_to_rgba" => run_image_to_rgba(v),
        "get_stock_cursor" => keys(v, &["op", "cursor"]).and_then(|()| {
            let cursor = cursor(v)?;
            Ok(json!({"value": get_stock_cursor(cursor).0}))
        }),
        "get_cursor" => run_get_cursor(v),
        _ => return None,
    })
}

fn cursor(v: &Value) -> Result<KiCursor> {
    let value = integer(
        field(v, "cursor")?,
        i64::from(i32::MIN),
        i64::from(i32::MAX),
        "cursor",
    )?;
    i32::try_from(value)
        .map(KiCursor::new)
        .map_err(|_| "integer out of range: cursor".into())
}

fn run_fit(v: &Value, log: &dyn KimathLog) -> Result<Value> {
    keys(v, &["op", "width", "height", "max"])?;
    let (width, height) = image_size(v, MAX_IMAGE_PIXELS)?;
    let max = i32::try_from(integer(
        field(v, "max")?,
        i64::from(i32::MIN),
        i64::from(i32::MAX),
        "max",
    )?)
    .map_err(|_| "integer out of range: max")?;
    let mut host = Images {
        width,
        height,
        ..Images::default()
    };
    let fitted = fit_image_to_texture(&mut host, INPUT, max, log)?;
    let which = if fitted == INPUT {
        "input"
    } else if fitted == SCALED {
        "scaled"
    } else {
        "other"
    };
    Ok(json!({"image": which, "scale_calls": host.scale_calls}))
}

fn run_rgb_to_rgba(v: &Value) -> Result<Value> {
    keys(v, &["op", "rgb", "alpha", "count"])?;
    let rgb = read_bytes(field(v, "rgb")?, 3 * MAX_DATA_PIXELS, "rgb")?;
    let alpha_in = field(v, "alpha")?;
    let alpha = if alpha_in.is_null() {
        None
    } else {
        Some(read_bytes(alpha_in, MAX_DATA_PIXELS, "alpha")?)
    };
    let count = field(v, "count")?
        .as_u64()
        .ok_or("integer out of range: count")?;
    rgba_result(rgb_to_rgba(&rgb, alpha.as_deref(), count))
}

fn run_image_to_rgba(v: &Value) -> Result<Value> {
    keys(v, &["op", "width", "height", "data", "alpha", "mask"])?;
    let max = i64::try_from(MAX_DATA_PIXELS).map_err(|_| "pixel bound")?;
    let (width, height) = image_size(v, max)?;
    let pixels = usize::try_from(i64::from(width) * i64::from(height)).map_err(|_| "pixels")?;
    let data = read_bytes(field(v, "data")?, 3 * MAX_DATA_PIXELS, "data")?;
    if data.len() != 3 * pixels {
        return Err("expected bytes: data".into());
    }
    let alpha_in = field(v, "alpha")?;
    let alpha = if alpha_in.is_null() {
        None
    } else {
        let alpha = read_bytes(alpha_in, MAX_DATA_PIXELS, "alpha")?;
        if alpha.len() != pixels {
            return Err("expected bytes: alpha".into());
        }
        Some(alpha)
    };
    let mask_in = field(v, "mask")?;
    let mask = if mask_in.is_null() {
        None
    } else {
        let list = mask_in
            .as_array()
            .filter(|m| m.len() == 3)
            .ok_or("expected mask")?;
        let mut mask = [0u8; 3];
        for (slot, c) in mask.iter_mut().zip(list) {
            *slot = u8::try_from(integer(c, 0, 255, "mask")?)
                .map_err(|_| "integer out of range: mask")?;
        }
        Some(mask)
    };
    let host = Images {
        width,
        height,
        data,
        alpha,
        mask,
        scale_calls: Vec::new(),
    };
    rgba_result(image_to_rgba(&host, INPUT))
}

fn run_get_cursor(v: &Value) -> Result<Value> {
    keys(v, &["op", "cursor", "hidpi"])?;
    let cursor = cursor(v)?;
    let hidpi = field(v, "hidpi")?;
    if !hidpi.is_null() && !hidpi.is_boolean() {
        return Err("expected boolean: hidpi".into());
    }
    let mut store = CursorStore::new(Toolkit::default(), DeferredPgm);
    let returned = match hidpi.as_bool() {
        None => store.get_cursor_default(cursor),
        Some(hidpi) => store.get_cursor(cursor, hidpi),
    };
    // Past Pgm() a reply would need COMMON_SETTINGS; the production store never gets there.
    returned?;
    Err("harness: GetCursor returned past Pgm()".into())
}
