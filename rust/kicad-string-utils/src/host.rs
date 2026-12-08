// SPDX-License-Identifier: GPL-3.0-or-later
//! External wx/C-library services stay explicit; algorithm bodies retain their
//! call order and continuations when a production service is unavailable.
use crate::{Error, Result, WxString, UNIT};
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regex {
    HtmlEntity,
    HtmlTags,
    Link,
    Url,
}
pub struct Match {
    pub start: usize,
    pub len: usize,
    pub groups: Vec<WxString>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    FmtFixed16,
    FmtGeneral10,
    WxCDecimal(i32),
}
pub trait Host {
    fn windows(&self) -> bool;
    fn decimal_separator(&mut self) -> Result<i32>;
    fn upper(&mut self, c: u32) -> Result<u32>;
    fn lower(&mut self, c: u32) -> Result<u32>;
    fn digit(&mut self, c: u32) -> Result<bool>;
    fn alpha(&mut self, c: u32) -> Result<bool>;
    fn space(&mut self, c: u32) -> Result<bool>;
    fn narrow_char(&mut self, c: u32) -> Result<i8>;
    fn cmp_no_case(&mut self, left: &WxString, right: &WxString) -> Result<i32>;
    fn forbidden_filename_chars(&mut self) -> Result<WxString>;
    fn unicode_extender(&mut self, c: u32) -> Result<bool>;
    fn unicode_virama(&mut self, c: u32) -> Result<bool>;
    fn current_decode(&mut self, bytes: &[u8]) -> Result<WxString>;
    fn current_decode_null(&mut self) -> Result<WxString>;
    fn regex_match(&mut self, kind: Regex, text: &WxString) -> Result<Option<Match>>;
    fn regex_replace_all(
        &mut self,
        kind: Regex,
        text: &WxString,
        replacement: &WxString,
    ) -> Result<WxString>;
    fn to_c_ulong(&mut self, text: &WxString, radix: u32) -> Result<u64>;
    fn to_long(&mut self, text: &WxString) -> Result<i64>;
    /// Status and output are independent: callers sometimes ignore the status.
    fn to_c_double(&mut self, text: &WxString, value: &mut f64) -> Result<bool>;
    fn format(&mut self, kind: Format, value: f64) -> Result<WxString>;
    fn check_uri_prefix(&mut self, valid: bool) -> Result<()>;
    fn has_uri_scheme(&mut self, text: &WxString) -> Result<bool>;
    fn resolve_uri_vars(&mut self, path: &WxString, project: usize) -> Result<WxString>;
    fn filename_absolute(&mut self, path: &WxString) -> Result<bool>;
    fn project_path(&mut self, project: usize) -> Result<WxString>;
    fn make_absolute(&mut self, path: &WxString, base: Option<&WxString>) -> Result<WxString>;
    fn file_exists(&mut self, path: &WxString) -> Result<bool>;
    fn dir_exists(&mut self, path: &WxString) -> Result<bool>;
    fn now(&mut self) -> Result<u64>;
    fn format_iso_combined(&mut self, instant: u64, separator: i32) -> Result<WxString>;
}
pub fn unavailable<T>(upstream: &'static str) -> Result<T> {
    // UNPORTED(common.application.ui.p035): external string/locale service host.
    Err(Error::Unported {
        unit: UNIT,
        upstream,
    })
}

/// A FILE plus its caller-owned line allocation. fgets mutates that same buffer
/// and returns its pointer/null status; the source's strtok mutation and returned
/// pointer identity remain observable through the borrowed allocation.
pub trait LineReader {
    fn fgets(&mut self, size: i32) -> Result<bool>;
    fn line(&self) -> &[u8];
    fn line_mut(&mut self) -> &mut [u8];
}
