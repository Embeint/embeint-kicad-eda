// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
extern crate alloc;
use alloc::vec::Vec;
pub use kicad_map_helpers::WxString;

pub mod escaping;
pub mod host;
pub mod numeric;
pub mod pins;
pub mod text;
pub mod uri;

pub const UNIT: &str = "common.application.ui.p035";
pub const MAX_OUTPUT: usize = 1 << 20;
pub const MAX_RECURSION: usize = 128;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Alloc,
    Undefined(&'static str),
    Limit(&'static str),
    Unported {
        unit: &'static str,
        upstream: &'static str,
    },
}
pub type Result<T> = core::result::Result<T, Error>;
impl From<kicad_map_helpers::wx_string::WxError> for Error {
    fn from(_: kicad_map_helpers::wx_string::WxError) -> Self {
        Self::Alloc
    }
}
pub(crate) fn wide(units: &[i32]) -> Result<WxString> {
    if units.len() > MAX_OUTPUT {
        return Err(Error::Limit("string output limit"));
    }
    Ok(WxString::from_units(units)?)
}
pub(crate) fn ascii(s: &str) -> Vec<i32> {
    s.bytes().map(i32::from).collect()
}
pub(crate) fn push(out: &mut Vec<i32>, units: &[i32]) -> Result<()> {
    let n = out
        .len()
        .checked_add(units.len())
        .ok_or(Error::Limit("string output limit"))?;
    if n > MAX_OUTPUT {
        return Err(Error::Limit("string output limit"));
    }
    out.try_reserve(units.len()).map_err(|_| Error::Alloc)?;
    out.extend_from_slice(units);
    Ok(())
}
pub(crate) fn zero_end<T: Default + PartialEq>(v: &[T]) -> &[T] {
    v.get(..v.iter().position(|c| *c == T::default()).unwrap_or(v.len()))
        .unwrap_or(v)
}
