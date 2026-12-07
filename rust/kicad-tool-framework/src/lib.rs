// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]
//! Owned inline bodies of include.tool.application.ui.p005 at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7. State fixtures are explicitly separate
//! from constructors. Out-of-line calls are host interfaces whose default is an exact
//! source-owner deferral. No event pump, queue, native constructor or GUI is fabricated.
extern crate alloc;
pub mod holder;
pub mod manager;
pub mod menu;
pub mod parameter;
pub mod toolbar_registry;

pub const UNIT: &str = "include.tool.application.ui.p005";
pub const SOURCE_UNIT: &str = "common.tool.application.ui.p008";
pub const EVENT_SOURCE_UNIT: &str = "common.tool.application.ui.p007";

/// An opaque host pointer identity. Zero is null; comparing an identity never dereferences it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pointer(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
    Undefined(&'static str),
    /// The supplied fixture cannot represent an actual C++ container state.
    InvalidState(&'static str),
    Resource(&'static str),
    /// A portable host exception. The static tag identifies the host's exception type.
    Thrown(kicad_include_pure::ki_any::Thrown),
    /// Native termination, including a throwing noexcept operation. It stops
    /// modeled C++ caller cleanup rather than following ordinary error unwinding.
    Terminate,
    /// A C++ overload rejected by enable_if; this is a compile-time diagnostic, not UB.
    IllFormed(&'static str),
}
pub type Result<T> = core::result::Result<T, Error>;
pub fn unavailable<T>(upstream: &'static str, unit: &'static str) -> Result<T> {
    Err(Error::Unported { upstream, unit })
}

pub(crate) fn copy_slice<T: Copy>(s: &[T], operation: &'static str) -> Result<alloc::vec::Vec<T>> {
    let mut result = alloc::vec::Vec::new();
    result
        .try_reserve_exact(s.len())
        .map_err(|_| Error::Resource(operation))?;
    result.extend_from_slice(s);
    Ok(result)
}
