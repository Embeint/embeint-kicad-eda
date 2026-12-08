// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
extern crate alloc;
pub mod evaluator;
pub mod parser;
pub mod tables;
pub use evaluator::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Undefined(&'static str),
    Limit(&'static str),
    Alloc,
    Unported {
        unit: &'static str,
        upstream: &'static str,
    },
}
pub type Result<T> = core::result::Result<T, Error>;
