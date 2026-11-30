// SPDX-License-Identifier: GPL-3.0-or-later
//! The `defaults` request: calls of the `build_version.h`, `clipboard.h` and `common.h`
//! functions that have default arguments, each with or without its trailing arguments, on a
//! recording host. The provided methods of `BuildVersionApi`, `ClipboardApi` and `CommonApi`
//! supply the header's defaults; the host records the full argument list it receives. The C++
//! side is `port/oracle/reference/include_pure_p001_defaults.cpp`, which renames the declarations
//! while including the pinned headers and defines recording bodies (no genuine symbol).
//!
//! Pointers are host tokens: an index `0..4` or `null`.

use crate::{array, boolean, get, int, keys, list, object, string, wx, wx_out, Obj, Res};
use core::cell::RefCell;
use kicad_include_base::build_version::BuildVersionApi;
use kicad_include_base::clipboard::{ClipboardApi, ClipboardMimeData, WxMemoryBuffer};
use kicad_include_base::common::{CommonApi, ResolutionContext, TextVarRefKey};
use kicad_include_base::host::{
    BitmapId, DataObjectId, FileNameId, ImageId, ProjectId, ReporterId, ResolverId,
};
use kicad_include_base::{Error as PortError, Result};
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Value};

const TOKENS: i32 = 4;

/// A declaration these requests never call on the recording host.
fn unused<T>() -> Result<T> {
    Err(PortError::Undefined {
        operation: "not called by the defaults requests",
    })
}

/// A recording host: every call of a declaration with default arguments appends its full
/// argument list; every other declaration is never called by these requests.
#[derive(Default)]
struct Recorder {
    events: RefCell<Vec<Value>>,
}

impl Recorder {
    fn record(&self, event: Value) -> Result<WxString> {
        self.events.borrow_mut().push(event);
        Ok(WxString::default())
    }
}

fn token<T>(id: Option<T>, raw: impl Fn(T) -> u64) -> Value {
    id.map_or(Value::Null, |t| json!(raw(t)))
}

impl BuildVersionApi for Recorder {
    fn get_build_version(&self) -> Result<WxString> {
        unused()
    }
    fn get_base_version(&self) -> Result<WxString> {
        unused()
    }
    fn get_platform_get_bitness_name(&self) -> Result<WxString> {
        unused()
    }
    fn get_semantic_version(&self) -> Result<WxString> {
        unused()
    }
    fn get_major_minor_version(&self) -> Result<WxString> {
        unused()
    }
    fn get_major_minor_patch_version(&self) -> Result<WxString> {
        unused()
    }
    fn get_build_date(&self) -> Result<WxString> {
        unused()
    }
    fn get_commit_hash(&self) -> Result<WxString> {
        unused()
    }
    fn get_major_minor_patch_tuple(&self) -> Result<(i32, i32, i32)> {
        unused()
    }
    fn is_nightly_version(&self) -> Result<bool> {
        unused()
    }
    fn set_open_gl_info(&self, _renderer: &str, _vendor: &str, _version: &str) -> Result<()> {
        unused()
    }
    fn set_open_gl_backend_info(&self, _backend: WxString) -> Result<()> {
        unused()
    }
    fn get_version_info_data_with(
        &self,
        title: &WxString,
        html: bool,
        brief: bool,
    ) -> Result<WxString> {
        self.record(json!(["GetVersionInfoData", wx_out(title), html, brief]))
    }
}

impl ClipboardApi for Recorder {
    fn save_clipboard(&self, _text_utf8: &str) -> Result<bool> {
        unused()
    }
    fn save_clipboard_mime(
        &self,
        _text_utf8: &str,
        _mime_data: &[ClipboardMimeData],
    ) -> Result<bool> {
        unused()
    }
    fn save_tabular_data_to_clipboard(&self, _data: &[Vec<WxString>]) -> Result<bool> {
        unused()
    }
    fn get_tabular_data_from_clipboard(&self, _data: &mut Vec<Vec<WxString>>) -> Result<bool> {
        unused()
    }
    fn get_clipboard_utf8(&self) -> Result<String> {
        unused()
    }
    fn get_image_from_clipboard(&self) -> Result<Option<BitmapId>> {
        unused()
    }
    fn encode_image_to_png(&self, _image: ImageId, _output: &mut WxMemoryBuffer) -> Result<bool> {
        unused()
    }
    fn add_png_to_clipboard_data_with(
        &self,
        data: Option<DataObjectId>,
        png_data: &WxMemoryBuffer,
        fallback_image: Option<ImageId>,
    ) -> Result<bool> {
        self.record(json!([
            "AddPngToClipboardData",
            token(data, |t| t.0),
            png_data.get_data_len(),
            token(fallback_image, |t| t.0)
        ]))?;
        Ok(true)
    }
    fn add_transparent_image_to_clipboard_data(
        &self,
        _data: Option<DataObjectId>,
        _image: ImageId,
    ) -> Result<bool> {
        unused()
    }
}

impl CommonApi for Recorder {
    fn search_help_file_full_path(&self, _base_name: &WxString) -> Result<WxString> {
        unused()
    }
    fn ensure_file_directory_exists_with(
        &self,
        target_full_file_name: Option<FileNameId>,
        base_filename: &WxString,
        reporter: Option<ReporterId>,
    ) -> Result<bool> {
        self.record(json!([
            "EnsureFileDirectoryExists",
            token(target_full_file_name, |t| t.0),
            wx_out(base_filename),
            token(reporter, |t| t.0)
        ]))?;
        Ok(true)
    }
    fn ensure_file_extension(
        &self,
        _filename: &WxString,
        _extension: &WxString,
    ) -> Result<WxString> {
        unused()
    }
    fn join_extensions(&self, _exts: &[String]) -> Result<WxString> {
        unused()
    }
    fn expand_env_var_substitutions_with(
        &self,
        string: &WxString,
        project: Option<ProjectId>,
        allow_escapes: bool,
    ) -> Result<WxString> {
        self.record(json!([
            "ExpandEnvVarSubstitutions",
            wx_out(string),
            token(project, |t| t.0),
            allow_escapes
        ]))
    }
    fn finalize_text_var_expansion(
        &self,
        _text: &mut WxString,
        _context: ResolutionContext,
    ) -> Result<()> {
        unused()
    }
    fn expand_text_vars_resolver_with(
        &self,
        source: &WxString,
        resolver: Option<ResolverId>,
        context: ResolutionContext,
        depth: i32,
    ) -> Result<WxString> {
        self.record(json!([
            "ExpandTextVars",
            wx_out(source),
            token(resolver, |t| t.0),
            context.value(),
            depth
        ]))
    }
    fn expand_text_vars_project(
        &self,
        _source: &WxString,
        _project: Option<ProjectId>,
        _context: ResolutionContext,
    ) -> Result<WxString> {
        unused()
    }
    fn normalize_file_path_for_text_vars(&self, _path: &WxString) -> Result<WxString> {
        unused()
    }
    fn extract_text_var_references(&self, _source: &WxString) -> Result<Vec<TextVarRefKey>> {
        unused()
    }
    fn resolve_text_vars(
        &self,
        _source: &WxString,
        _resolver: Option<ResolverId>,
        _depth: &mut i32,
    ) -> Result<WxString> {
        unused()
    }
    fn get_generated_field_display_name(&self, _source: &WxString) -> Result<WxString> {
        unused()
    }
    fn is_generated_field(&self, _field_name: &WxString) -> Result<bool> {
        unused()
    }
    fn is_generated_value(&self, _value: &WxString) -> Result<bool> {
        unused()
    }
    fn describe_ref(&self, _reference: &WxString) -> Result<WxString> {
        unused()
    }
    fn resolve_uri_by_env_vars(
        &self,
        _uri: &WxString,
        _project: Option<ProjectId>,
    ) -> Result<WxString> {
        unused()
    }
    fn expand_path_variables_with(
        &self,
        path: &WxString,
        project: Option<ProjectId>,
        text_resolver: Option<ResolverId>,
    ) -> Result<WxString> {
        self.record(json!([
            "ExpandPathVariables",
            wx_out(path),
            token(project, |t| t.0),
            token(text_resolver, |t| t.0)
        ]))
    }
    fn resolve_project_path_with(
        &self,
        path: &WxString,
        project: Option<ProjectId>,
        text_resolver: Option<ResolverId>,
    ) -> Result<WxString> {
        self.record(json!([
            "ResolveProjectPath",
            wx_out(path),
            token(project, |t| t.0),
            token(text_resolver, |t| t.0)
        ]))
    }
    fn warn_user_if_operating_system_unsupported(&self) -> Result<bool> {
        unused()
    }
}

/// A host token: an index below [`TOKENS`], or `null`.
fn pointer(v: &Value) -> Res<Option<u64>> {
    if v.is_null() {
        return Ok(None);
    }
    let n = int(v)?;
    if !(0..TOKENS).contains(&n) {
        return Err("integer out of range".into());
    }
    Ok(u64::try_from(n).ok())
}

fn call(host: &Recorder, c: &Obj) -> Res<()> {
    keys(c, &["fn", "args"])?;
    let name = string(get(c, "fn")?)?;
    let args = array(get(c, "args")?)?;
    let arity = |lo: usize, hi: usize| -> Res<()> {
        if args.len() < lo || args.len() > hi {
            return Err("wrong argument count".into());
        }
        Ok(())
    };
    let arg = |i: usize| -> Res<&Value> {
        args.get(i)
            .ok_or_else(|| crate::Error::from("wrong argument count"))
    };
    match name {
        "GetVersionInfoData" => {
            arity(1, 3)?;
            let title = wx(arg(0)?)?;
            match args.len() {
                1 => host.get_version_info_data(&title)?,
                2 => host.get_version_info_data_html(&title, boolean(arg(1)?)?)?,
                _ => {
                    host.get_version_info_data_with(&title, boolean(arg(1)?)?, boolean(arg(2)?)?)?
                }
            };
        }
        "AddPngToClipboardData" => {
            arity(1, 2)?;
            let data = pointer(arg(0)?)?.map(DataObjectId);
            let png = WxMemoryBuffer::new(WxMemoryBuffer::DEF_BUF_SIZE)?;
            if args.len() == 1 {
                host.add_png_to_clipboard_data(data, &png)?;
            } else {
                let fallback = pointer(arg(1)?)?.map(ImageId);
                host.add_png_to_clipboard_data_with(data, &png, fallback)?;
            }
        }
        "EnsureFileDirectoryExists" => {
            arity(2, 3)?;
            let file = pointer(arg(0)?)?.map(FileNameId);
            let base = wx(arg(1)?)?;
            if args.len() == 2 {
                host.ensure_file_directory_exists(file, &base)?;
            } else {
                let reporter = pointer(arg(2)?)?.map(ReporterId);
                host.ensure_file_directory_exists_with(file, &base, reporter)?;
            }
        }
        "ExpandEnvVarSubstitutions" => {
            arity(2, 3)?;
            let s = wx(arg(0)?)?;
            let project = pointer(arg(1)?)?.map(ProjectId);
            if args.len() == 2 {
                host.expand_env_var_substitutions(&s, project)?;
            } else {
                host.expand_env_var_substitutions_with(&s, project, boolean(arg(2)?)?)?;
            }
        }
        "ExpandTextVars" => {
            arity(3, 4)?;
            let source = wx(arg(0)?)?;
            let resolver = pointer(arg(1)?)?.map(ResolverId);
            let context = ResolutionContext::try_new(int(arg(2)?)?)?;
            if args.len() == 3 {
                host.expand_text_vars_resolver(&source, resolver, context)?;
            } else {
                host.expand_text_vars_resolver_with(&source, resolver, context, int(arg(3)?)?)?;
            }
        }
        "ExpandPathVariables" | "ResolveProjectPath" => {
            arity(2, 3)?;
            let path = wx(arg(0)?)?;
            let project = pointer(arg(1)?)?.map(ProjectId);
            let resolver = if args.len() == 3 {
                Some(pointer(arg(2)?)?.map(ResolverId))
            } else {
                None
            };
            match (name, resolver) {
                ("ExpandPathVariables", None) => host.expand_path_variables(&path, project)?,
                ("ExpandPathVariables", Some(r)) => {
                    host.expand_path_variables_with(&path, project, r)?
                }
                (_, None) => host.resolve_project_path(&path, project)?,
                (_, Some(r)) => host.resolve_project_path_with(&path, project, r)?,
            };
        }
        _ => return Err("unknown function".into()),
    }
    Ok(())
}

pub(crate) fn run(input: &Obj) -> Res<Value> {
    keys(input, &["op", "calls"])?;
    let host = Recorder::default();
    for c in list(get(input, "calls")?)? {
        call(&host, object(c)?)?;
    }
    Ok(Value::Array(host.events.into_inner()))
}
