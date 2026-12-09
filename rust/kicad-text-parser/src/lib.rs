// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad's mapped Lemon output and text_eval.lemon, copyright The KiCad Developers.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
pub mod number;
pub mod parser;
pub mod tables;
pub const UNIT: &str = "build.common.text_eval.generated.pure.p001";
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Undefined(&'static str),
    Limit(&'static str),
    Alloc,
}
pub type Result<T> = core::result::Result<T, Error>;
