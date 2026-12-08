// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{ascii, host::Host, push, wide, Result, WxString};
use alloc::vec::Vec;
fn starts(text: &WxString, prefix: &str) -> bool {
    text.units().starts_with(&ascii(prefix))
}
fn append(prefix: &str, text: &WxString) -> Result<WxString> {
    let mut out = ascii(prefix);
    push(&mut out, text.units())?;
    wide(&out)
}
pub fn normalize_file_uri(text: &WxString, host: &mut dyn Host) -> Result<WxString> {
    let valid = starts(text, "file://");
    if !valid {
        host.check_uri_prefix(false)?;
        return Ok(text.try_clone()?);
    }
    let mut tmp = text
        .units()
        .get(7..)
        .unwrap_or_default()
        .iter()
        .copied()
        .filter(|&c| c != 58)
        .map(|c| if c == 92 { 47 } else { c })
        .collect::<Vec<_>>();
    if !tmp.is_empty() && tmp.first() != Some(&47) {
        tmp.insert(0, 47);
    }
    append("file://", &wide(&tmp)?)
}
/// Project identities are borrowed host handles. This does not construct a
/// PROJECT or fabricate its private path/environment state.
pub fn path_to_file_uri(
    path: &WxString,
    project: Option<usize>,
    host: &mut dyn Host,
) -> Result<WxString> {
    if path.is_empty() || path.units() == [126] {
        return Ok(path.try_clone()?);
    }
    let mut looks =
        starts(path, "/") || starts(path, "${") || starts(path, "./") || starts(path, "../");
    if host.windows() {
        looks = looks
            || (path.len() >= 2
                && host_is_alpha(path.units()[0] as u32, host)?
                && path.units()[1] == 58)
            || starts(path, "\\\\")
            || starts(path, ".\\")
            || starts(path, "..\\");
    }
    if !looks {
        let _ = host.has_uri_scheme(path)?;
        return Ok(path.try_clone()?);
    }
    let mut resolved = if let Some(project) = project {
        host.resolve_uri_vars(path, project)?
    } else {
        path.try_clone()?
    };
    // fname is the source's wxFileName object: its spelling changes only on a
    // reached MakeAbsolute call, and the test order preserves short circuiting.
    let mut fname = resolved.try_clone()?;
    if !host.filename_absolute(&fname)? {
        if let Some(project) = project {
            let base = host.project_path(project)?;
            if !base.is_empty() {
                // The source calls GetProjectPath again after its emptiness test.
                let base = host.project_path(project)?;
                fname = host.make_absolute(&fname, Some(&base))?;
                resolved = fname.try_clone()?;
            }
        }
    }
    if host.windows() && !host.filename_absolute(&fname)? && starts(path, "/") {
        fname = host.make_absolute(&fname, None)?;
        resolved = fname;
    }
    let unc = starts(&resolved, "\\\\");
    if !unc && !host.file_exists(&resolved)? && !host.dir_exists(&resolved)? {
        return Ok(path.try_clone()?);
    }
    if !host.windows() && starts(path, "/") {
        return append("file://", path);
    }
    if starts(path, "${") || starts(path, "./") || starts(path, "../") {
        return append("file://", path);
    }
    if host.windows() {
        if starts(path, "\\\\") {
            let units = path
                .units()
                .get(2..)
                .unwrap_or_default()
                .iter()
                .copied()
                .map(|c| if c == 92 { 47 } else { c })
                .collect::<Vec<_>>();
            return append("file://", &wide(&units)?);
        }
        if starts(path, "/")
            || (path.len() >= 2
                && host_is_alpha(path.units()[0] as u32, host)?
                && path.units()[1] == 58)
        {
            let chosen = if starts(path, "/") { &resolved } else { path };
            let units = chosen
                .units()
                .iter()
                .copied()
                .map(|c| if c == 92 { 47 } else { c })
                .collect::<Vec<_>>();
            return append("file:///", &wide(&units)?);
        }
        if starts(path, ".\\") || starts(path, "..\\") {
            let units = path
                .units()
                .iter()
                .copied()
                .map(|c| if c == 92 { 47 } else { c })
                .collect::<Vec<_>>();
            return append("file://", &wide(&units)?);
        }
    }
    Ok(path.try_clone()?)
}
fn host_is_alpha(c: u32, host: &mut dyn Host) -> Result<bool> {
    host.alpha(c)
}

pub fn path_to_file_uri_default(text: &WxString, host: &mut dyn Host) -> Result<WxString> {
    path_to_file_uri(text, None, host)
}
