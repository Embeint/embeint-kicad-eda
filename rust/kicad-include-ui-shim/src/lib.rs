// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.application.ui.p010` (the `include/page_info.h`, `printout.h` and
//! `logging.h` bodies). It mirrors `port/oracle/shims/include_ui_p010.cpp`: `double` values as
//! exact IEEE bits, texts as their `wchar_t` units, a page as the values of `PAGE_INFO`'s private
//! members, one operation per request, with the C++ adapter's validation order and messages.
//!
//! The `page_info.cpp` members (constructors, setters, the custom size statics) are typed
//! `unported` deferrals; the oracle runs them genuinely. The two wxWidgets calls of
//! `WX_LOG_TRACE_ONLY` go to a recording [`LogHost`] whose records are the oracle's.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_include_ui::logging::{
    LogHost, LogRecordInfoHandle, LogTargetHandle, WxLogLevel, WxLogTraceOnly,
};
use kicad_include_ui::page_info::{
    PageInfo, PageInfoMembers, PageInfoStatics, PageSizeType, WxPaperSize, WxPrintOrientation,
    MAX_PAGE_SIZE_EESCHEMA_MILS, MAX_PAGE_SIZE_EESCHEMA_MM, MAX_PAGE_SIZE_PCBNEW_MILS,
    MAX_PAGE_SIZE_PCBNEW_MM, MIN_PAGE_SIZE_MILS, MIN_PAGE_SIZE_MM,
};
use kicad_include_ui::printout::{ColorSettingsHandle, PrintoutSettings};
use kicad_include_ui::{Error as PortError, UNIT};
use kicad_map_helpers::wx_string::{WChar, WxString};
use kicad_math::vector::Vector2D;
use serde_json::{json, Map, Value};

/// Request bounds, identical in the C++ adapter.
const MAX_UNITS: usize = 4096;
const MAX_RECORDS: usize = 16;
const HANDLES: i64 = 4;

enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
impl From<String> for Error {
    fn from(v: String) -> Self {
        Self::Invalid(v)
    }
}
impl From<&str> for Error {
    fn from(v: &str) -> Self {
        Self::Invalid(v.into())
    }
}
impl From<PortError> for Error {
    fn from(e: PortError) -> Self {
        match e {
            PortError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            PortError::Undefined(what) => Self::Invalid(format!("undefined: {what}")),
            PortError::Wx(_) => Self::Invalid("wxString allocation refused".into()),
            PortError::Host(what) => Self::Invalid(format!("host: {what}")),
        }
    }
}
type Result<T> = std::result::Result<T, Error>;

fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn get<'a>(v: &'a Value, name: &str) -> &'a Value {
    v.get(name).unwrap_or(&Value::Null)
}
fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v.as_str()
        .ok_or_else(|| format!("expected string: {name}").into())
}
fn boolean(v: &Value, name: &str) -> Result<bool> {
    v.as_bool()
        .ok_or_else(|| format!("expected bool: {name}").into())
}
fn integer(v: &Value, min: i64, max: i64, name: &str) -> Result<i64> {
    v.as_number()
        .and_then(serde_json::Number::as_i64)
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| format!("expected integer: {name}").into())
}
/// A JSON integer that is not negative: nlohmann's unsigned numbers, or a signed integer (such
/// as `-0`) whose value is not negative.
fn unsigned(v: &Value, name: &str) -> Result<u64> {
    let number = v.as_number();
    number
        .and_then(serde_json::Number::as_u64)
        .or_else(|| {
            number
                .and_then(serde_json::Number::as_i64)
                .and_then(|n| u64::try_from(n).ok())
        })
        .ok_or_else(|| format!("expected unsigned: {name}").into())
}
fn bits(v: &Value, name: &str) -> Result<f64> {
    let message = || -> Error { format!("expected bits: {name}").into() };
    let s = v.as_str().ok_or_else(message)?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(message());
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| message())
}
fn bits_of(v: f64) -> Value {
    json!(format!("{:016x}", v.to_bits()))
}
fn units(v: &Value, name: &str) -> Result<WxString> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_UNITS)
        .ok_or_else(|| format!("expected units: {name}"))?;
    let mut out: Vec<WChar> = Vec::with_capacity(items.len());
    for item in items {
        let unit = integer(item, i64::from(i32::MIN), i64::from(i32::MAX), name)?;
        out.push(WChar::try_from(unit).map_err(|_| format!("expected integer: {name}"))?);
    }
    WxString::from_units(&out).map_err(|_| "wxString allocation refused".into())
}
fn units_of(s: &WxString) -> Value {
    json!(s.units())
}
fn int32(v: i64) -> i32 {
    // Callers pass values already bounded to the i32 range.
    i32::try_from(v).unwrap_or_default()
}

/// `wxPaperSize` values 0 to 127; anything else cannot be stored in `m_paper_id`.
fn paper_id(v: &Value) -> Result<WxPaperSize> {
    if !v.is_i64() && !v.is_u64() {
        return Err("expected integer: paper_id".into());
    }
    let value = integer(v, i64::MIN, i64::MAX, "paper_id")?;
    WxPaperSize::from_underlying(value)
        .ok_or_else(|| "undefined: wxPaperSize value outside the enumeration's range".into())
}

/// A page whose private members hold the request's values (the oracle assigns them to a
/// genuine `PAGE_INFO()`).
fn read_page(v: &Value) -> Result<PageInfo> {
    keys(
        v,
        &[
            "type",
            "width",
            "height",
            "portrait",
            "paper_id",
            "description",
        ],
    )?;
    let page_type = PageSizeType(int32(integer(
        get(v, "type"),
        i64::from(i32::MIN),
        i64::from(i32::MAX),
        "type",
    )?));
    let width = bits(get(v, "width"), "width")?;
    let height = bits(get(v, "height"), "height")?;
    let portrait = boolean(get(v, "portrait"), "portrait")?;
    let paper_id = paper_id(get(v, "paper_id"))?;
    let description = units(get(v, "description"), "description")?;
    Ok(PageInfo::from_members(PageInfoMembers {
        page_type,
        size: Vector2D::new(width, height),
        portrait,
        paper_id,
        description,
    }))
}

fn page_of(page: &PageInfo) -> Value {
    let m = page.members();
    json!({"type": m.page_type.0, "width": bits_of(m.size.x), "height": bits_of(m.size.y),
           "portrait": m.portrait, "paper_id": m.paper_id.underlying(),
           "description": units_of(&m.description)})
}

fn size_of(v: &Vector2D) -> Value {
    json!([bits_of(v.x), bits_of(v.y)])
}

fn page_type_arg(v: &Value) -> Result<PageSizeType> {
    Ok(PageSizeType(int32(integer(
        v,
        i64::from(i32::MIN),
        i64::from(i32::MAX),
        "type",
    )?)))
}

fn run_page(input: &Value) -> Result<Value> {
    keys(input, &["op", "page", "call", "arg"])?;
    let mut page = read_page(get(input, "page"))?;
    let call = text(get(input, "call"), "call")?;
    let arg = get(input, "arg");
    let no_arg = || -> Result<()> {
        if arg.is_null() {
            Ok(())
        } else {
            Err("expected null: arg".into())
        }
    };
    // The arguments of a deferred page_info.cpp member are validated before the deferral, in the
    // oracle's order.
    let value = match call {
        "get_type" => {
            no_arg()?;
            json!(page.get_type().0)
        }
        "get_page_format_description" => {
            no_arg()?;
            units_of(page.get_page_format_description())
        }
        "is_default" => {
            no_arg()?;
            json!(page.is_default())
        }
        "is_portrait" => {
            no_arg()?;
            json!(page.is_portrait())
        }
        "get_wx_orientation" => {
            no_arg()?;
            json!(page.get_wx_orientation() as i32)
        }
        "get_paper_id" => {
            no_arg()?;
            json!(page.get_paper_id().underlying())
        }
        "get_width_mils" => {
            no_arg()?;
            bits_of(page.get_width_mils())
        }
        "get_width_mm" => {
            no_arg()?;
            bits_of(page.get_width_mm())
        }
        "get_height_mils" => {
            no_arg()?;
            bits_of(page.get_height_mils())
        }
        "get_height_mm" => {
            no_arg()?;
            bits_of(page.get_height_mm())
        }
        "get_size_mils" => {
            no_arg()?;
            size_of(page.get_size_mils())
        }
        "get_width_iu" => json!(page.get_width_iu(bits(arg, "arg")?)?),
        "get_height_iu" => json!(page.get_height_iu(bits(arg, "arg")?)?),
        "get_size_iu" => size_of(&page.get_size_iu(bits(arg, "arg")?)?),
        "set_width_mm" => {
            page.set_width_mm(bits(arg, "arg")?)?;
            Value::Null
        }
        "set_height_mm" => {
            page.set_height_mm(bits(arg, "arg")?)?;
            Value::Null
        }
        "set_width_mils" => {
            page.set_width_mils(bits(arg, "arg")?)?;
            Value::Null
        }
        "set_height_mils" => {
            page.set_height_mils(bits(arg, "arg")?)?;
            Value::Null
        }
        "set_type" => {
            keys(arg, &["type", "portrait"])?;
            let page_type = page_type_arg(get(arg, "type"))?;
            let portrait = boolean(get(arg, "portrait"), "portrait")?;
            json!(page.set_type(page_type, portrait)?)
        }
        "set_type_str" => {
            keys(arg, &["name", "portrait"])?;
            let name = units(get(arg, "name"), "name")?;
            let portrait = boolean(get(arg, "portrait"), "portrait")?;
            json!(page.set_type_str(&name, portrait)?)
        }
        "get_type_as_string" => {
            no_arg()?;
            units_of(&page.get_type_as_string()?)
        }
        "is_custom" => {
            no_arg()?;
            json!(page.is_custom()?)
        }
        "set_portrait" => {
            page.set_portrait(boolean(arg, "arg")?)?;
            Value::Null
        }
        _ => return Err("unknown call".into()),
    };
    Ok(json!({"value": value, "page": page_of(&page)}))
}

fn run_page_new(op: &str, input: &Value) -> Result<Value> {
    let page = match op {
        "page_new_default" => {
            keys(input, &["op"])?;
            PageInfo::new(PageSizeType::A3, false)?
        }
        "page_new" => {
            keys(input, &["op", "type", "portrait"])?;
            let page_type = page_type_arg(get(input, "type"))?;
            let portrait = boolean(get(input, "portrait"), "portrait")?;
            PageInfo::new(page_type, portrait)?
        }
        _ => {
            keys(
                input,
                &["op", "width", "height", "type", "paper_id", "description"],
            )?;
            let width = bits(get(input, "width"), "width")?;
            let height = bits(get(input, "height"), "height")?;
            let page_type = page_type_arg(get(input, "type"))?;
            let paper = paper_id(get(input, "paper_id"))?;
            let description = units(get(input, "description"), "description")?;
            PageInfo::with_size(Vector2D::new(width, height), page_type, paper, &description)?
        }
    };
    Ok(json!({"page": page_of(&page)}))
}

fn run_page_statics(input: &Value) -> Result<Value> {
    keys(input, &["op", "statics", "call", "arg"])?;
    let statics_value = get(input, "statics");
    let call = text(get(input, "call"), "call")?;
    let arg = get(input, "arg");
    let given = if statics_value.is_null() {
        None
    } else {
        keys(statics_value, &["user_width", "user_height"])?;
        let width = bits(get(statics_value, "user_width"), "user_width")?;
        let height = bits(get(statics_value, "user_height"), "user_height")?;
        Some(PageInfoStatics::from_members(width, height))
    };
    // null: the statics as a process starts with them, which page_info.cpp defines.
    let current = |given: Option<PageInfoStatics>| -> Result<PageInfoStatics> {
        match given {
            Some(statics) => Ok(statics),
            None => Ok(PageInfoStatics::new()?),
        }
    };
    let (value, statics) = match call {
        "get_custom_width_mils" | "get_custom_height_mils" => {
            if !arg.is_null() {
                return Err("expected null: arg".into());
            }
            let statics = current(given)?;
            let value = if call == "get_custom_width_mils" {
                statics.get_custom_width_mils()
            } else {
                statics.get_custom_height_mils()
            };
            (bits_of(value), statics)
        }
        "set_custom_width_mils" | "set_custom_height_mils" => {
            let value = bits(arg, "arg")?;
            let mut statics = current(given)?;
            if call == "set_custom_width_mils" {
                statics.set_custom_width_mils(value)?;
            } else {
                statics.set_custom_height_mils(value)?;
            }
            (Value::Null, statics)
        }
        _ => return Err("unknown call".into()),
    };
    Ok(
        json!({"value": value, "statics": {"user_width": bits_of(statics.user_width),
                                           "user_height": bits_of(statics.user_height)}}),
    )
}

fn run_page_constants(input: &Value) -> Result<Value> {
    keys(input, &["op"])?;
    let types: Vec<Value> = PageSizeType::ENUMERATORS
        .iter()
        .map(|(name, value)| json!([name, value.0]))
        .collect();
    Ok(json!({
        "mils": [MIN_PAGE_SIZE_MILS, MAX_PAGE_SIZE_PCBNEW_MILS, MAX_PAGE_SIZE_EESCHEMA_MILS],
        "mm": [bits_of(MIN_PAGE_SIZE_MM), bits_of(MAX_PAGE_SIZE_PCBNEW_MM),
               bits_of(MAX_PAGE_SIZE_EESCHEMA_MM)],
        "page_size_types": types,
        "orientations": [WxPrintOrientation::Portrait as i32, WxPrintOrientation::Landscape as i32],
    }))
}

fn color_settings(v: &Value) -> Result<Option<ColorSettingsHandle>> {
    if v.is_null() {
        return Ok(None);
    }
    let handle = integer(v, 0, HANDLES - 1, "color_settings")?;
    Ok(Some(ColorSettingsHandle(handle.unsigned_abs())))
}

const WRITES: [&str; 6] = [
    "scale",
    "title_block",
    "black_white",
    "page_count",
    "background",
    "color_settings",
];

/// Public member writes after construction, in the oracle's fixed order. The first unknown key
/// in byte order (nlohmann's `std::map` iteration) is reported first.
fn apply_writes(writes: &Value, settings: &mut PrintoutSettings<'_>) -> Result<()> {
    let object: &Map<String, Value> = writes.as_object().ok_or("expected object: writes")?;
    let mut names: Vec<&String> = object.keys().collect();
    names.sort();
    if let Some(unknown) = names.iter().find(|k| !WRITES.contains(&k.as_str())) {
        return Err(format!("unknown write: {unknown}").into());
    }
    if let Some(v) = object.get("scale") {
        settings.scale = bits(v, "scale")?;
    }
    if let Some(v) = object.get("title_block") {
        settings.title_block = boolean(v, "title_block")?;
    }
    if let Some(v) = object.get("black_white") {
        settings.black_white = boolean(v, "black_white")?;
    }
    if let Some(v) = object.get("page_count") {
        settings.page_count = int32(integer(
            v,
            i64::from(i32::MIN),
            i64::from(i32::MAX),
            "page_count",
        )?);
    }
    if let Some(v) = object.get("background") {
        settings.background = boolean(v, "background")?;
    }
    if let Some(v) = object.get("color_settings") {
        settings.color_settings = color_settings(v)?;
    }
    Ok(())
}

fn settings_of(settings: &PrintoutSettings<'_>, page: &PageInfo) -> Value {
    json!({
        "scale": bits_of(settings.scale),
        "title_block": settings.title_block,
        "black_white": settings.black_white,
        "page_count": settings.page_count,
        "background": settings.background,
        "page_info_is_argument": std::ptr::eq(settings.page_info, page),
        "page": page_of(settings.page_info),
        "color_settings": settings.color_settings.map(|h| h.0),
    })
}

fn run_printout(input: &Value) -> Result<Value> {
    keys(input, &["op", "page", "writes", "call"])?;
    let page = read_page(get(input, "page"))?;
    let writes = get(input, "writes");
    let call = text(get(input, "call"), "call")?;
    let mut settings = PrintoutSettings::new(&page);
    apply_writes(writes, &mut settings)?;
    if call == "destroy" {
        // The empty virtual destructor runs as `settings` leaves scope: nothing observable.
        return Ok(json!({"value": null, "settings": null}));
    }
    let value = match call {
        "print_border_and_title_block" => json!(settings.print_border_and_title_block()),
        "construct" => Value::Null,
        _ => return Err("unknown call".into()),
    };
    Ok(json!({"value": value, "settings": settings_of(&settings, &page)}))
}

/// The recording wxWidgets host of `WX_LOG_TRACE_ONLY`: the calls the oracle's --wrap recorders
/// report, in order.
struct RecordingLog {
    calls: Vec<Value>,
}

/// The handle the recording host gives the one object a case constructs.
const SELF: LogTargetHandle = LogTargetHandle(1);

impl LogHost for RecordingLog {
    fn log_interposer_temp_construct(&mut self) -> kicad_include_ui::Result<LogTargetHandle> {
        self.calls
            .push(json!({"fn": "wxLogInterposerTemp::wxLogInterposerTemp"}));
        Ok(SELF)
    }

    fn log_interposer_temp_do_log_record(
        &mut self,
        this: LogTargetHandle,
        level: WxLogLevel,
        msg: &WxString,
        info: LogRecordInfoHandle,
    ) -> kicad_include_ui::Result<()> {
        self.calls.push(json!({
            "fn": "wxLogInterposerTemp::DoLogRecord",
            "this": if this == SELF { "self" } else { "other" },
            "level": level,
            "msg": units_of(msg),
            "info": info.0,
        }));
        Ok(())
    }
}

fn run_log_trace_only(input: &Value) -> Result<Value> {
    keys(input, &["op", "records"])?;
    let list = get(input, "records")
        .as_array()
        .filter(|a| a.len() <= MAX_RECORDS)
        .ok_or("expected 0 to 16 records")?;
    let mut records = Vec::with_capacity(list.len());
    for entry in list {
        keys(entry, &["level", "msg", "info"])?;
        let level = unsigned(get(entry, "level"), "level")?;
        let msg = units(get(entry, "msg"), "msg")?;
        let info = integer(get(entry, "info"), 0, HANDLES - 1, "info")?;
        records.push((level, msg, LogRecordInfoHandle(info.unsigned_abs())));
    }
    let mut host = RecordingLog { calls: Vec::new() };
    let logger = WxLogTraceOnly::new(&mut host)?;
    for (level, msg, info) in &records {
        logger.do_log_record(&mut host, *level, msg, *info)?;
    }
    Ok(json!({"calls": host.calls}))
}

fn run(input: &Value) -> Result<Value> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected string: op")?;
    match op {
        "page" => run_page(input),
        "page_new" | "page_new_default" | "page_with_size" => run_page_new(op, input),
        "page_statics" => run_page_statics(input),
        "page_constants" => run_page_constants(input),
        "printout" => run_printout(input),
        "log_trace_only" => run_log_trace_only(input),
        _ => Err("unknown operation".into()),
    }
}

/// One request line to one reply value, in the shared shim protocol.
pub fn dispatch(line: &str) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"case":case,"error":{"kind":kind,"message":message},"unit":unit});
    let request = match kicad_difftest::request::parse(line) {
        Ok(request) => request,
        Err(_) => {
            return failure(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    if let Some(value) = request.get("unit").filter(|v| v.is_string()) {
        unit = value.clone();
    }
    if let Some(value) = request.get("case").filter(|v| v.is_string()) {
        case = value.clone();
    }
    let shaped = request.as_object().is_some_and(|o| {
        o.len() == 3 && o.contains_key("unit") && o.contains_key("case") && o.contains_key("input")
    });
    if !shaped
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !request["input"].is_object()
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&request["input"]) {
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
        Err(Error::Invalid(message)) => failure(unit, case, "invalid_input", &message),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream},"unit":unit})
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
