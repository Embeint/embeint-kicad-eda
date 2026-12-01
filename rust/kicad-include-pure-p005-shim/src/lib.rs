// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.application.pure.p005` (`include/navlib_safe_init.h`,
//! `newstroke_font.h`, `notifications_manager.h`, `occ_failure_message.h`,
//! `origin_transforms.h`, `panel_text_variables.h`, `paths.h`, `pcb_display_options.h`,
//! `pcb_screen.h`, `policy_keys.h`, `progress_reporter.h`, `project_pcb.h`, `property_holder.h`,
//! `pth_hole_size.h`, `ptree.h`, `r_divider_solver.h` and `refdes_utils.h`). It mirrors
//! `port/oracle/shims/include_pure_p005.cpp` and its probe
//! (`port/oracle/reference/include_pure_p005_probe.cpp`) request for request, with the same
//! validation order and messages:
//!
//! - `constants`: every enumerator and macro, `MAGIC_VALUE` and the property type names;
//! - `defaults`: default member initializers and the inline default constructors;
//! - `default_args`: the default arguments of `notifications_manager.h`, `paths.h` and
//!   `project_pcb.h` on recording hosts;
//! - `origin_static`: `ORIGIN_TRANSFORMS`'s protected static templates (signed overflow refused);
//! - `origin`: the public templates on a recording host, or on the base class (deferred);
//! - `progress`: `PROGRESS_REPORTER` on a recording implementation;
//! - `pth_standard`: `PTH_HOLE_SIZE_STANDARD` on a recording implementation;
//! - `r_divider_eq`: the defaulted `operator==` of `R_DIVIDER_LEG` and `R_DIVIDER`;
//! - `property`: a `PROPERTY_HOLDER`/`PROPERTY_MIXIN` program ([`property`]).
//!
//! Doubles are 16 lower-case hex digits of their bits, floats 8; byte strings are hex; wxStrings
//! are arrays of `wchar_t` units.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

mod property;

use kicad_include_pure_p005::notifications_manager::{
    Notification, NotificationsManagerApi, StatusBarRef, WindowRef,
};
use kicad_include_pure_p005::origin_transforms::{
    from_display_abs, from_display_abs_value, from_display_rel, from_display_rel_value,
    to_display_abs, to_display_abs_value, to_display_rel, to_display_rel_value, CoordTypes,
    OriginScalar, OriginTransforms, OriginTransformsBase,
};
use kicad_include_pure_p005::paths::{
    kicad_path_str, FileNameRef, PathsApi, WxPort, UNIX_STRING_DIR_SEP, WIN_STRING_DIR_SEP,
};
use kicad_include_pure_p005::pcb_display_options::{
    HighContrastMode, NetColorMode, PcbDisplayOptions, ZoneDisplayMode,
};
use kicad_include_pure_p005::policy_keys::{
    PolicyCurlSslRevoke, POLICY_KEY_DATACOLLECTION, POLICY_KEY_PCM, POLICY_KEY_REQUESTS_CURL_REVOKE,
};
use kicad_include_pure_p005::progress_reporter::ProgressReporter;
use kicad_include_pure_p005::project_pcb::{
    FilenameResolverRef, FootprintLibraryAdapterRef, ProjectPcbApi, ProjectRef, S3dCacheRef,
};
use kicad_include_pure_p005::property_holder::PropertyHolder;
use kicad_include_pure_p005::pth_hole_size::{
    PthHoleRounding, PthHoleSizeResult, PthHoleSizeStandard, PthLeadDef, PthLeadShape,
};
use kicad_include_pure_p005::r_divider_solver::{
    RDivider, RDividerImpedance, RDividerLeg, RDividerTarget,
};
use kicad_include_pure_p005::std_any::{CStrPtr, StdAny, StdString, StdType, Void};
use kicad_include_pure_p005::{Error as PortError, Result as PortResult, UNIT};
use kicad_map_helpers::{WChar, WxString};
use kicad_math::eda_angle::EdaAngle;
use kicad_math::vector2wx::WxPoint;
use kicad_math::Vector2;
use serde_json::{json, Map, Value};
use std::cell::{Cell, RefCell};

/// Most steps, list elements or bytes in one request (shared with the C++ adapter).
pub const LIMIT: usize = 4096;
pub(crate) const UNDEFINED: &str = "undefined include operation";

pub(crate) enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
    Execution(String),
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
            PortError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
            PortError::BadAlloc => Self::Execution("std::bad_alloc".into()),
            PortError::Invariant => Self::Execution("model invariant".into()),
        }
    }
}

pub(crate) type Obj = Map<String, Value>;
pub(crate) type Res<T> = Result<T, Error>;

pub(crate) fn keys(v: &Value, fields: &[&str]) -> Res<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
pub(crate) fn field<'a>(v: &'a Value, name: &str) -> Res<&'a Value> {
    v.as_object()
        .and_then(|o| o.get(name))
        .ok_or_else(|| "unexpected or missing field".into())
}
/// The member `name` of an object whose fields were checked.
pub(crate) fn at<'a>(v: &'a Value, name: &str) -> &'a Value {
    v.get(name).unwrap_or(&Value::Null)
}
pub(crate) fn string(v: &Value) -> Res<&str> {
    v.as_str().ok_or_else(|| "expected string".into())
}
pub(crate) fn boolean(v: &Value) -> Res<bool> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
pub(crate) fn int64(v: &Value) -> Res<i64> {
    v.as_i64().ok_or_else(|| "integer out of range".into())
}
pub(crate) fn int(v: &Value) -> Res<i32> {
    i32::try_from(int64(v)?).map_err(|_| "integer out of range".into())
}
pub(crate) fn unsigned(v: &Value) -> Res<u32> {
    u32::try_from(int64(v)?).map_err(|_| "integer out of range".into())
}
pub(crate) fn list(v: &Value) -> Res<&Vec<Value>> {
    let l = v.as_array().ok_or("expected array")?;
    if l.len() > LIMIT {
        return Err("too many steps".into());
    }
    Ok(l)
}
fn hex_digit(c: u8) -> Option<u64> {
    match c {
        b'0'..=b'9' => Some(u64::from(c - b'0')),
        b'a'..=b'f' => Some(u64::from(c - b'a') + 10),
        _ => None,
    }
}
pub(crate) fn hex_bits(v: &Value, digits: usize) -> Res<u64> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != digits {
        return Err("expected hex".into());
    }
    let mut bits = 0u64;
    for c in s.bytes() {
        bits = (bits << 4) | hex_digit(c).ok_or("expected hex")?;
    }
    Ok(bits)
}
pub(crate) fn double(v: &Value) -> Res<f64> {
    Ok(f64::from_bits(hex_bits(v, 16)?))
}
pub(crate) fn float(v: &Value) -> Res<f32> {
    let bits = u32::try_from(hex_bits(v, 8)?).map_err(|_| "expected hex")?;
    Ok(f32::from_bits(bits))
}
pub(crate) fn bytes(v: &Value) -> Res<Vec<u8>> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() % 2 != 0 || s.len() / 2 > LIMIT {
        return Err("expected hex".into());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for pair in s.as_bytes().chunks_exact(2) {
        let mut value = 0u64;
        for c in pair {
            value = value * 16 + hex_digit(*c).ok_or("expected hex")?;
        }
        out.push(u8::try_from(value).map_err(|_| "expected hex")?);
    }
    Ok(out)
}
pub(crate) fn text(v: &Value) -> Res<WxString> {
    let units = list(v)?;
    let mut out = Vec::with_capacity(units.len());
    for unit in units {
        out.push(int(unit)?);
    }
    WxString::from_units(&out).map_err(|_| Error::Execution("std::bad_alloc".into()))
}
pub(crate) fn hex_of(bits: u64, digits: usize) -> String {
    let full = format!("{bits:016x}");
    full[16 - digits..].to_string()
}
pub(crate) fn hex(v: f64) -> String {
    hex_of(v.to_bits(), 16)
}
pub(crate) fn hex_f32(v: f32) -> String {
    hex_of(u64::from(v.to_bits()), 8)
}
pub(crate) fn hex_bytes(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}
pub(crate) fn units(s: &WxString) -> Value {
    Value::from(s.units().to_vec())
}
fn wide(s: &[WChar]) -> Value {
    Value::from(s.to_vec())
}

// ------------------------------------------------------------------------------------------
// constants and defaults

fn pairs<T: Copy>(named: &[(&str, T)], value: impl Fn(T) -> i64) -> Value {
    Value::Array(
        named
            .iter()
            .map(|(name, v)| json!([name, value(*v)]))
            .collect(),
    )
}

fn type_name<T: StdType>() -> Value {
    Value::from(String::from_utf8_lossy(
        kicad_include_pure_p005::std_any::TypeInfo::of::<T>().name(),
    ))
}

fn constants() -> Value {
    json!({
        "HIGH_CONTRAST_MODE": pairs(HighContrastMode::NAMED, |v| i64::from(v.value())),
        "ZONE_DISPLAY_MODE": pairs(ZoneDisplayMode::NAMED, |v| i64::from(v.value())),
        "NET_COLOR_MODE": pairs(NetColorMode::NAMED, |v| i64::from(v.value())),
        "COORD_TYPES_T": pairs(CoordTypes::NAMED, |v| i64::from(v.value())),
        "PTH_LEAD_SHAPE": pairs(PthLeadShape::NAMED, |v| i64::from(v.value())),
        "PTH_HOLE_ROUNDING": pairs(PthHoleRounding::NAMED, |v| i64::from(v.value())),
        "R_DIVIDER_IMPEDANCE": pairs(RDividerImpedance::NAMED, |v| i64::from(v.value())),
        "R_DIVIDER_TARGET": pairs(RDividerTarget::NAMED, |v| i64::from(v.value())),
        "POLICY_CURL_SSL_REVOKE": pairs(PolicyCurlSslRevoke::NAMED, |v| i64::from(v.value())),
        "MAGIC_VALUE": hex_of(PropertyHolder::MAGIC_VALUE, 16),
        "UNIX_STRING_DIR_SEP": wide(UNIX_STRING_DIR_SEP),
        "WIN_STRING_DIR_SEP": wide(WIN_STRING_DIR_SEP),
        "KICAD_PATH_STR": wide(kicad_path_str(WxPort::LINUX_GTK)),
        "POLICY_KEY_DATACOLLECTION": wide(POLICY_KEY_DATACOLLECTION),
        "POLICY_KEY_PCM": wide(POLICY_KEY_PCM),
        "POLICY_KEY_REQUESTS_CURL_REVOKE": wide(POLICY_KEY_REQUESTS_CURL_REVOKE),
        "type_names": {
            "bool": type_name::<bool>(),
            "int": type_name::<i32>(),
            "unsigned": type_name::<u32>(),
            "long long": type_name::<i64>(),
            "double": type_name::<f64>(),
            "float": type_name::<f32>(),
            "string": type_name::<StdString>(),
            "cstr": type_name::<CStrPtr>(),
            "any": type_name::<StdAny>(),
            "void": type_name::<Void>(),
        },
    })
}

fn leg(l: &RDividerLeg) -> Value {
    json!({"Value": hex(l.value), "A": hex(l.a), "B": hex(l.b), "Parallel": l.parallel})
}

fn defaults() -> Value {
    let lead = PthLeadDef::default();
    let range = PthHoleSizeResult::default();
    let l = RDividerLeg::default();
    let d = RDivider::default();
    let n = Notification::default();
    let o = PcbDisplayOptions::new();
    json!({
        "PTH_LEAD_DEF": {"m_shape": lead.shape.value(), "m_minX": lead.min_x, "m_maxX": lead.max_x,
                         "m_minY": lead.min_y, "m_maxY": lead.max_y},
        "PTH_HOLE_SIZE_RESULT": {"m_leadMin": range.lead_min, "m_leadMax": range.lead_max,
                                 "m_holeMin": range.hole_min, "m_holeMax": range.hole_max},
        "R_DIVIDER_LEG": leg(&l),
        "R_DIVIDER": {"Top": leg(&d.top), "Bottom": leg(&d.bottom), "Impedance": hex(d.impedance),
                      "TargetError": hex(d.target_error), "ImpedanceError": hex(d.impedance_error)},
        "NOTIFICATION": {"title": units(&n.title), "description": units(&n.description),
                         "href": units(&n.href), "key": units(&n.key), "date": units(&n.date)},
        "PCB_DISPLAY_OPTIONS": {
            "m_ZoneDisplayMode": o.zone_display_mode.value(),
            "m_ContrastModeDisplay": o.contrast_mode_display.value(),
            "m_NetColorMode": o.net_color_mode.value(),
            "m_TrackOpacity": hex(o.track_opacity),
            "m_ViaOpacity": hex(o.via_opacity),
            "m_PadOpacity": hex(o.pad_opacity),
            "m_ZoneOpacity": hex(o.zone_opacity),
            "m_ImageOpacity": hex(o.image_opacity),
            "m_FilledShapeOpacity": hex(o.filled_shape_opacity),
            "m_OutsideGroupOpacity": hex(o.outside_group_opacity),
            "m_FlipBoardView": o.flip_board_view,
        },
    })
}

// ------------------------------------------------------------------------------------------
// default arguments: recording hosts standing for the probe's renamed classes

#[derive(Default)]
struct Recorder {
    recorded: Value,
}

fn record_only<T>(r: &mut Recorder, value: Value, reply: T) -> PortResult<T> {
    r.recorded = value;
    Ok(reply)
}

fn unexpected<T>() -> PortResult<T> {
    Err(PortError::Invariant)
}

impl NotificationsManagerApi for Recorder {
    fn create_or_update(
        &mut self,
        key: &WxString,
        title: &WxString,
        description: &WxString,
        href: &WxString,
    ) -> PortResult<()> {
        let value = json!({"key": units(key), "title": units(title),
                           "description": units(description), "href": units(href)});
        record_only(self, value, ())
    }
    fn remove(&mut self, _: &WxString) -> PortResult<()> {
        unexpected()
    }
    fn load(&mut self) -> PortResult<()> {
        unexpected()
    }
    fn save(&mut self) -> PortResult<()> {
        unexpected()
    }
    fn show_list(&mut self, _: Option<WindowRef>, _: WxPoint) -> PortResult<()> {
        unexpected()
    }
    fn register_status_bar(&mut self, _: Option<StatusBarRef>) -> PortResult<()> {
        unexpected()
    }
    fn unregister_status_bar(&mut self, _: Option<StatusBarRef>) -> PortResult<()> {
        unexpected()
    }
}

macro_rules! no_path {
    ($($name:ident),* $(,)?) => {
        $(fn $name(&mut self) -> PortResult<WxString> {
            unexpected()
        })*
    };
}

impl PathsApi for Recorder {
    no_path!(
        get_user_scripting_path,
        get_user_templates_path,
        get_user_plugins_path,
        get_default_user_projects_path,
        get_default_user_symbols_path,
        get_default_user_footprints_path,
        get_default_user_design_blocks_path,
        get_default_user_3d_models_path,
        get_stock_eda_library_path,
        get_default_3rd_party_path,
        get_stock_symbols_path,
        get_stock_footprints_path,
        get_stock_design_blocks_path,
        get_stock_3dmodels_path,
        get_stock_scripting_path,
        get_stock_plugins_path,
        get_stock_plugins_3d_path,
        get_stock_demos_path,
        get_stock_templates_path,
        get_locale_data_path,
        get_user_cache_path,
        get_documentation_path,
        get_logs_path,
        get_osx_kicad_user_data_dir,
        get_osx_kicad_machine_data_dir,
        get_osx_kicad_data_dir,
        get_windows_font_config_dir,
        get_windows_base_share_path,
        get_user_settings_path,
        get_executable_path,
        get_build_root,
        get_executable_dir,
        get_windows_kicad_root,
    );
    fn get_stock_data_path(&mut self, respect: bool) -> PortResult<WxString> {
        record_only(
            self,
            json!({"aRespectRunFromBuildDir": respect}),
            WxString::new(),
        )
    }
    fn ensure_path_exists(&mut self, path: &WxString, to_file: bool) -> PortResult<bool> {
        let value = json!({"aPath": units(path), "aPathToFile": to_file});
        record_only(self, value, false)
    }
    fn ensure_user_paths_exist(&mut self) -> PortResult<()> {
        unexpected()
    }
    fn calculate_user_settings_path(&mut self, ver: bool, env: bool) -> PortResult<WxString> {
        let value = json!({"aIncludeVer": ver, "aUseEnv": env});
        record_only(self, value, WxString::new())
    }
    fn resolve_sibling_executable(&mut self, _: &WxString) -> PortResult<WxString> {
        unexpected()
    }
    fn find_kicad_build_root(&mut self, _: &WxString) -> PortResult<WxString> {
        unexpected()
    }
    fn running_from_build_dir(&mut self) -> PortResult<bool> {
        unexpected()
    }
    fn get_tool_directories(&mut self, _: &WxString) -> PortResult<Vec<WxString>> {
        unexpected()
    }
    fn get_user_document_path(&mut self, _: &mut FileNameRef) -> PortResult<()> {
        unexpected()
    }
}

impl ProjectPcbApi for Recorder {
    fn footprint_lib_adapter(
        &mut self,
        _: Option<ProjectRef>,
    ) -> PortResult<Option<FootprintLibraryAdapterRef>> {
        unexpected()
    }
    fn get_3d_cache_manager(
        &mut self,
        project: Option<ProjectRef>,
        update: bool,
    ) -> PortResult<Option<S3dCacheRef>> {
        let project = project.map_or(Value::Null, |_| json!("non-null"));
        let value = json!({"aProject": project, "updateProjDir": update});
        record_only(self, value, None)
    }
    fn cleanup_3d_cache(&mut self, _: Option<ProjectRef>) -> PortResult<()> {
        unexpected()
    }
    fn get_3d_filename_resolver(
        &mut self,
        _: Option<ProjectRef>,
    ) -> PortResult<Option<FilenameResolverRef>> {
        unexpected()
    }
}

fn default_args(input: &Value) -> Res<Value> {
    let call = string(field(input, "call")?)?;
    let mut recorder = Recorder::default();
    match call {
        "CreateOrUpdate" => {
            keys(input, &["op", "call", "key", "title", "description"])?;
            let key = text(at(input, "key"))?;
            let title = text(at(input, "title"))?;
            let description = text(at(input, "description"))?;
            recorder.create_or_update_default_href(&key, &title, &description)?;
        }
        "GetStockDataPath" => {
            keys(input, &["op", "call"])?;
            recorder.get_stock_data_path_default()?;
        }
        "EnsurePathExists" => {
            keys(input, &["op", "call", "path"])?;
            let path = text(at(input, "path"))?;
            recorder.ensure_path_exists_default(&path)?;
        }
        "CalculateUserSettingsPath" => {
            if input.get("aIncludeVer").is_some() {
                keys(input, &["op", "call", "aIncludeVer"])?;
                let include_ver = boolean(at(input, "aIncludeVer"))?;
                recorder.calculate_user_settings_path_default_use_env(include_ver)?;
            } else {
                keys(input, &["op", "call"])?;
                recorder.calculate_user_settings_path_default()?;
            }
        }
        "Get3DCacheManager" => {
            keys(input, &["op", "call"])?;
            recorder.get_3d_cache_manager_default(None)?;
        }
        _ => return Err("unknown call".into()),
    }
    Ok(recorder.recorded)
}

// ------------------------------------------------------------------------------------------
// origin transforms

#[derive(Clone, Copy)]
enum Scalar {
    Int(i32),
    LongLong(i64),
    Double(f64),
}

impl Scalar {
    fn kind(self) -> usize {
        match self {
            Self::Int(_) => 0,
            Self::LongLong(_) => 1,
            Self::Double(_) => 2,
        }
    }
    fn encode(self) -> Value {
        match self {
            Self::Int(v) => json!(v),
            Self::LongLong(v) => json!(v),
            Self::Double(v) => json!(hex(v)),
        }
    }
}

fn scalar(kind: usize, v: &Value) -> Res<Scalar> {
    Ok(match kind {
        0 => Scalar::Int(int(v)?),
        1 => Scalar::LongLong(int64(v)?),
        _ => Scalar::Double(double(v)?),
    })
}

/// `ORIGIN_TRANSFORMS` with every virtual member logged and answered from the replies.
struct RecordingOrigin {
    replies: Vec<Scalar>,
    next: Cell<usize>,
    calls: RefCell<Vec<Value>>,
}

impl RecordingOrigin {
    fn next(&self, method: &str, value: Scalar, coord: CoordTypes) -> PortResult<Scalar> {
        const TYPES: [&str; 3] = ["int", "long long", "double"];
        let index = self.next.get();
        let reply = *self.replies.get(index).ok_or(PortError::Invariant)?;
        if reply.kind() != value.kind() {
            return Err(PortError::Invariant);
        }
        self.calls.borrow_mut().push(json!({
            "method": method, "type": TYPES.get(value.kind()).copied().unwrap_or(""),
            "value": value.encode(), "coord": coord.value(),
        }));
        self.next.set(index + 1);
        Ok(reply)
    }
}

impl OriginTransforms for RecordingOrigin {
    fn to_display_int(&self, v: i32, c: CoordTypes) -> PortResult<i32> {
        match self.next("ToDisplay", Scalar::Int(v), c)? {
            Scalar::Int(r) => Ok(r),
            _ => Err(PortError::Invariant),
        }
    }
    fn to_display_long_long(&self, v: i64, c: CoordTypes) -> PortResult<i64> {
        match self.next("ToDisplay", Scalar::LongLong(v), c)? {
            Scalar::LongLong(r) => Ok(r),
            _ => Err(PortError::Invariant),
        }
    }
    fn to_display_double(&self, v: f64, c: CoordTypes) -> PortResult<f64> {
        match self.next("ToDisplay", Scalar::Double(v), c)? {
            Scalar::Double(r) => Ok(r),
            _ => Err(PortError::Invariant),
        }
    }
    fn to_display_angle(&self, _: &EdaAngle, _: CoordTypes) -> PortResult<f64> {
        // The templates never pass an angle.
        Err(PortError::Invariant)
    }
    fn from_display_int(&self, v: i32, c: CoordTypes) -> PortResult<i32> {
        match self.next("FromDisplay", Scalar::Int(v), c)? {
            Scalar::Int(r) => Ok(r),
            _ => Err(PortError::Invariant),
        }
    }
    fn from_display_long_long(&self, v: i64, c: CoordTypes) -> PortResult<i64> {
        match self.next("FromDisplay", Scalar::LongLong(v), c)? {
            Scalar::LongLong(r) => Ok(r),
            _ => Err(PortError::Invariant),
        }
    }
    fn from_display_double(&self, v: f64, c: CoordTypes) -> PortResult<f64> {
        match self.next("FromDisplay", Scalar::Double(v), c)? {
            Scalar::Double(r) => Ok(r),
            _ => Err(PortError::Invariant),
        }
    }
    fn from_display_angle(&self, _: &EdaAngle, _: CoordTypes) -> PortResult<EdaAngle> {
        Err(PortError::Invariant)
    }
}

fn origin_static_typed<S: OriginScalar>(
    function: &str,
    value: S,
    origin: i32,
    invert: bool,
) -> PortResult<S> {
    match function {
        "ToDisplayRel" => to_display_rel_value(value, invert),
        "FromDisplayRel" => from_display_rel_value(value, invert),
        "ToDisplayAbs" => to_display_abs_value(value, origin, invert),
        _ => from_display_abs_value(value, origin, invert),
    }
}

fn origin_static(input: &Value) -> Res<Value> {
    let function = string(field(input, "fn")?)?;
    let absolute = match function {
        "ToDisplayRel" | "FromDisplayRel" => false,
        "ToDisplayAbs" | "FromDisplayAbs" => true,
        _ => return Err("unknown fn".into()),
    };
    if absolute {
        keys(input, &["op", "fn", "type", "value", "origin", "invert"])?;
    } else {
        keys(input, &["op", "fn", "type", "value", "invert"])?;
    }
    let type_name = string(at(input, "type"))?;
    let origin = if absolute {
        int(at(input, "origin"))?
    } else {
        0
    };
    let invert = boolean(at(input, "invert"))?;
    let value = match type_name {
        "int" => json!(origin_static_typed(
            function,
            int(at(input, "value"))?,
            origin,
            invert
        )?),
        "long long" => json!(origin_static_typed(
            function,
            int64(at(input, "value"))?,
            origin,
            invert
        )?),
        "double" => json!(hex(origin_static_typed(
            function,
            double(at(input, "value"))?,
            origin,
            invert
        )?)),
        _ => return Err("unknown type".into()),
    };
    Ok(json!({ "value": value }))
}

fn origin_typed<O: OriginTransforms, S: OriginScalar + Default>(
    transforms: &O,
    function: &str,
    x: S,
    y: S,
    encode: impl Fn(S) -> Value,
) -> Res<Value> {
    let value = Vector2::new(x, y);
    let result = match function {
        "ToDisplayAbs" => to_display_abs(transforms, &value)?,
        "ToDisplayRel" => to_display_rel(transforms, &value)?,
        "FromDisplayAbs" => from_display_abs(transforms, &value)?,
        _ => from_display_rel(transforms, &value)?,
    };
    Ok(json!({"x": encode(result.x), "y": encode(result.y)}))
}

fn origin_with<O: OriginTransforms>(
    transforms: &O,
    function: &str,
    x: Scalar,
    y: Scalar,
) -> Res<Value> {
    match (x, y) {
        (Scalar::Int(x), Scalar::Int(y)) => origin_typed(transforms, function, x, y, |v| json!(v)),
        (Scalar::LongLong(x), Scalar::LongLong(y)) => {
            origin_typed(transforms, function, x, y, |v| json!(v))
        }
        (Scalar::Double(x), Scalar::Double(y)) => {
            origin_typed(transforms, function, x, y, |v| json!(hex(v)))
        }
        _ => Err(Error::Execution("mixed scalar types".into())),
    }
}

fn origin(input: &Value) -> Res<Value> {
    let recording = match string(field(input, "host")?)? {
        "recording" => true,
        "base" => false,
        _ => return Err("unknown host".into()),
    };
    if recording {
        keys(input, &["op", "host", "fn", "type", "x", "y", "replies"])?;
    } else {
        keys(input, &["op", "host", "fn", "type", "x", "y"])?;
    }
    let function = string(at(input, "fn"))?;
    if !matches!(
        function,
        "ToDisplayAbs" | "ToDisplayRel" | "FromDisplayAbs" | "FromDisplayRel"
    ) {
        return Err("unknown fn".into());
    }
    let kind = match string(at(input, "type"))? {
        "int" => 0,
        "long long" => 1,
        "double" => 2,
        _ => return Err("unknown type".into()),
    };
    let x = scalar(kind, at(input, "x"))?;
    let y = scalar(kind, at(input, "y"))?;
    let mut replies = Vec::new();
    if recording {
        let l = list(at(input, "replies"))?;
        if l.len() != 2 {
            return Err("expected 2 replies".into());
        }
        for reply in l {
            replies.push(scalar(kind, reply)?);
        }
    }
    if recording {
        let recorder = RecordingOrigin {
            replies,
            next: Cell::new(0),
            calls: RefCell::new(Vec::new()),
        };
        let value = origin_with(&recorder, function, x, y)?;
        let calls = recorder.calls.into_inner();
        return Ok(json!({"value": value, "calls": calls}));
    }
    let value = origin_with(&OriginTransformsBase, function, x, y)?;
    Ok(json!({ "value": value }))
}

// ------------------------------------------------------------------------------------------
// PROGRESS_REPORTER and PTH_HOLE_SIZE_STANDARD

/// Every pure virtual member logged; `set_indeterminate` is the trait's (the base body).
struct RecordingProgress<'a> {
    log: &'a RefCell<Vec<Value>>,
}

impl RecordingProgress<'_> {
    fn push(&self, entry: Value) {
        self.log.borrow_mut().push(entry);
    }
}

impl Drop for RecordingProgress<'_> {
    fn drop(&mut self) {
        self.push(json!(["~RECORDING_PROGRESS"]));
    }
}

impl ProgressReporter for RecordingProgress<'_> {
    fn set_num_phases(&mut self, n: i32) -> PortResult<()> {
        self.push(json!(["SetNumPhases", n]));
        Ok(())
    }
    fn add_phases(&mut self, n: i32) -> PortResult<()> {
        self.push(json!(["AddPhases", n]));
        Ok(())
    }
    fn begin_phase(&mut self, n: i32) -> PortResult<()> {
        self.push(json!(["BeginPhase", n]));
        Ok(())
    }
    fn advance_phase(&mut self) -> PortResult<()> {
        self.push(json!(["AdvancePhase"]));
        Ok(())
    }
    fn advance_phase_message(&mut self, m: &WxString) -> PortResult<()> {
        self.push(json!(["AdvancePhaseMessage", units(m)]));
        Ok(())
    }
    fn report(&mut self, m: &WxString) -> PortResult<()> {
        self.push(json!(["Report", units(m)]));
        Ok(())
    }
    fn set_current_progress(&mut self, p: f64) -> PortResult<()> {
        self.push(json!(["SetCurrentProgress", hex(p)]));
        Ok(())
    }
    fn set_max_progress(&mut self, m: i32) -> PortResult<()> {
        self.push(json!(["SetMaxProgress", m]));
        Ok(())
    }
    fn advance_progress(&mut self) -> PortResult<()> {
        self.push(json!(["AdvanceProgress"]));
        Ok(())
    }
    fn keep_refreshing(&mut self, wait: bool) -> PortResult<bool> {
        self.push(json!(["KeepRefreshing", wait]));
        Ok(!wait)
    }
    fn set_title(&mut self, t: &WxString) -> PortResult<()> {
        self.push(json!(["SetTitle", units(t)]));
        Ok(())
    }
    fn is_cancelled(&self) -> PortResult<bool> {
        self.push(json!(["IsCancelled"]));
        Ok(self.log.borrow().len() % 2 == 1)
    }
}

fn progress(input: &Value) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    let steps = list(at(input, "steps"))?;
    // Validate every step before the reporter exists.
    for step in steps {
        match string(field(step, "do")?)? {
            "SetNumPhases" | "AddPhases" | "BeginPhase" | "SetMaxProgress" => {
                keys(step, &["do", "v"])?;
                int(at(step, "v"))?;
            }
            "SetIndeterminate" => {
                keys(step, &["do", "v"])?;
                boolean(at(step, "v"))?;
            }
            "SetCurrentProgress" => {
                keys(step, &["do", "v"])?;
                double(at(step, "v"))?;
            }
            "AdvancePhaseMessage" | "Report" | "SetTitle" => {
                keys(step, &["do", "text"])?;
                text(at(step, "text"))?;
            }
            "KeepRefreshing" => {
                if step.get("wait").is_some() {
                    keys(step, &["do", "wait"])?;
                    boolean(at(step, "wait"))?;
                } else {
                    keys(step, &["do"])?;
                }
            }
            "AdvancePhase" | "AdvanceProgress" | "IsCancelled" => keys(step, &["do"])?,
            _ => return Err("unknown step".into()),
        }
    }

    let log = RefCell::new(Vec::new());
    let mut results = Vec::new();
    {
        let mut reporter: Box<dyn ProgressReporter + '_> =
            Box::new(RecordingProgress { log: &log });
        for step in steps {
            let mut result = Value::Null;
            match string(at(step, "do"))? {
                "SetNumPhases" => reporter.set_num_phases(int(at(step, "v"))?)?,
                "AddPhases" => reporter.add_phases(int(at(step, "v"))?)?,
                "BeginPhase" => reporter.begin_phase(int(at(step, "v"))?)?,
                "SetMaxProgress" => reporter.set_max_progress(int(at(step, "v"))?)?,
                "SetIndeterminate" => reporter.set_indeterminate(boolean(at(step, "v"))?)?,
                "SetCurrentProgress" => reporter.set_current_progress(double(at(step, "v"))?)?,
                "AdvancePhaseMessage" => {
                    reporter.advance_phase_message(&text(at(step, "text"))?)?
                }
                "Report" => reporter.report(&text(at(step, "text"))?)?,
                "SetTitle" => reporter.set_title(&text(at(step, "text"))?)?,
                "KeepRefreshing" => {
                    result = json!(if step.get("wait").is_some() {
                        reporter.keep_refreshing(boolean(at(step, "wait"))?)?
                    } else {
                        reporter.keep_refreshing_default()?
                    });
                }
                "AdvancePhase" => reporter.advance_phase()?,
                "AdvanceProgress" => reporter.advance_progress()?,
                _ => result = json!(reporter.is_cancelled()?),
            }
            results.push(result);
        }
        // `delete reporter` through the base pointer.
        drop(reporter);
    }
    Ok(json!({"results": results, "log": log.into_inner()}))
}

/// Every pure virtual member logged, answering with values taken from its arguments.
struct RecordingPth<'a> {
    log: &'a RefCell<Vec<Value>>,
    id: WxString,
    name: WxString,
}

impl RecordingPth<'_> {
    fn push(&self, entry: Value) {
        self.log.borrow_mut().push(entry);
    }
}

impl Drop for RecordingPth<'_> {
    fn drop(&mut self) {
        self.push(json!(["~RECORDING_PTH"]));
    }
}

impl PthHoleSizeStandard for RecordingPth<'_> {
    fn get_id(&self) -> &WxString {
        self.push(json!(["GetID"]));
        &self.id
    }
    fn get_display_name(&self) -> &WxString {
        self.push(json!(["GetDisplayName"]));
        &self.name
    }
    fn get_level_count(&self) -> i32 {
        self.push(json!(["GetLevelCount"]));
        3
    }
    fn get_level_name(&self, level: i32) -> PortResult<WxString> {
        self.push(json!(["GetLevelName", level]));
        let source = if level < 0 { &self.name } else { &self.id };
        source.try_clone().map_err(|_| PortError::BadAlloc)
    }
    fn get_min_hole_addend(&self, level: i32) -> PortResult<i32> {
        self.push(json!(["GetMinHoleAddend", level]));
        Ok(level)
    }
    fn get_max_hole_addend(&self, level: i32) -> PortResult<i32> {
        self.push(json!(["GetMaxHoleAddend", level]));
        Ok(!level)
    }
    fn compute_hole_size(&self, level: i32, lead: &PthLeadDef) -> PortResult<PthHoleSizeResult> {
        self.push(json!(["ComputeHoleSize", level, lead.shape.value()]));
        Ok(PthHoleSizeResult {
            lead_min: lead.min_x,
            lead_max: lead.max_x,
            hole_min: lead.min_y,
            hole_max: lead.max_y,
        })
    }
}

fn ascii(text: &str) -> Res<WxString> {
    let units: Vec<WChar> = text.bytes().map(WChar::from).collect();
    WxString::from_units(&units).map_err(|_| Error::Execution("std::bad_alloc".into()))
}

fn pth_standard(input: &Value) -> Res<Value> {
    keys(input, &["op", "level", "lead"])?;
    let level = int(at(input, "level"))?;
    let lead_input = at(input, "lead");
    keys(
        lead_input,
        &["m_shape", "m_minX", "m_maxX", "m_minY", "m_maxY"],
    )?;
    let lead = PthLeadDef {
        shape: PthLeadShape::from_value(int(at(lead_input, "m_shape"))?),
        min_x: int(at(lead_input, "m_minX"))?,
        max_x: int(at(lead_input, "m_maxX"))?,
        min_y: int(at(lead_input, "m_minY"))?,
        max_y: int(at(lead_input, "m_maxY"))?,
    };

    let log = RefCell::new(Vec::new());
    let mut result = Obj::new();
    {
        let standard: Box<dyn PthHoleSizeStandard + '_> = Box::new(RecordingPth {
            log: &log,
            id: ascii("REC-ID")?,
            name: ascii("Recording standard")?,
        });
        result.insert("id".into(), units(standard.get_id()));
        result.insert("name".into(), units(standard.get_display_name()));
        result.insert("levels".into(), json!(standard.get_level_count()));
        result.insert("level_name".into(), units(&standard.get_level_name(level)?));
        result.insert("min".into(), json!(standard.get_min_hole_addend(level)?));
        result.insert("max".into(), json!(standard.get_max_hole_addend(level)?));
        let range = standard.compute_hole_size(level, &lead)?;
        result.insert(
            "range".into(),
            json!({"m_leadMin": range.lead_min, "m_leadMax": range.lead_max,
                   "m_holeMin": range.hole_min, "m_holeMax": range.hole_max}),
        );
        drop(standard);
    }
    result.insert("log".into(), Value::Array(log.into_inner()));
    Ok(Value::Object(result))
}

// ------------------------------------------------------------------------------------------
// R_DIVIDER

fn parse_leg(v: &Value) -> Res<RDividerLeg> {
    keys(v, &["Value", "A", "B", "Parallel"])?;
    let value = double(at(v, "Value"))?;
    let a = double(at(v, "A"))?;
    let b = double(at(v, "B"))?;
    let parallel = boolean(at(v, "Parallel"))?;
    Ok(RDividerLeg {
        value,
        a,
        b,
        parallel,
    })
}

fn parse_divider(v: &Value) -> Res<RDivider> {
    keys(
        v,
        &[
            "Top",
            "Bottom",
            "Impedance",
            "TargetError",
            "ImpedanceError",
        ],
    )?;
    let top = parse_leg(at(v, "Top"))?;
    let bottom = parse_leg(at(v, "Bottom"))?;
    let impedance = double(at(v, "Impedance"))?;
    let target_error = double(at(v, "TargetError"))?;
    let impedance_error = double(at(v, "ImpedanceError"))?;
    Ok(RDivider {
        top,
        bottom,
        impedance,
        target_error,
        impedance_error,
    })
}

fn r_divider_eq(input: &Value) -> Res<Value> {
    keys(input, &["op", "a", "b"])?;
    let a = parse_divider(at(input, "a"))?;
    let b = parse_divider(at(input, "b"))?;
    Ok(json!({
        "top": a.top.eq(&b.top),
        "bottom": a.bottom.eq(&b.bottom),
        "divider": a.eq(&b),
        "reversed": b.eq(&a),
    }))
}

fn run(input: &Value) -> Res<Value> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected op string")?;
    match op {
        "constants" => {
            keys(input, &["op"])?;
            Ok(constants())
        }
        "defaults" => {
            keys(input, &["op"])?;
            Ok(defaults())
        }
        "default_args" => default_args(input),
        "origin_static" => origin_static(input),
        "origin" => origin(input),
        "progress" => progress(input),
        "pth_standard" => pth_standard(input),
        "r_divider_eq" => r_divider_eq(input),
        "property" => property::property(input),
        _ => Err("unknown op".into()),
    }
}

/// One protocol line in, one reply out.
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
    let shaped = keys(&request, &["unit", "case", "input"]).is_ok();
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
        Err(Error::Execution(message)) => failure(unit, case, "execution_error", &message),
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
