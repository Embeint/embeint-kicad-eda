// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! Portable port of KiCad's `libs/snap` at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `libs.snap.include.snap.application.pure.p001` owns [`snap_resolver`]
//! (`snap/snap_resolver.h`) and [`snap_inference`] (`snap/snap_inference.h`): the constants,
//! enumerations and value types, their default member initializers, the defaulted
//! `SNAP_STABLE_ID::operator==` and the header lambda that is `SNAP_RESOLVER`'s default clock.
//! Every function the headers only declare is defined in `snap_resolver.cpp` or
//! `snap_inference.cpp` (unit `libs.snap.application.ui.p001`) and returns
//! [`SnapError::Unported`] naming that unit until it is ported.
//!
//! Geometry reuses the accepted `kicad_math` types (`VECTOR2I`, `VECTOR2D`, `BOX2I` and
//! `INTERSECTABLE_GEOM`); the steady clock is the host's, through `kicad_core`'s
//! [`SteadyClock`](kicad_core::throttle::SteadyClock).

pub mod snap_inference;
pub mod snap_resolver;

/// This unit.
pub const UNIT: &str = "libs.snap.include.snap.application.pure.p001";

/// The unit that owns `snap_resolver.cpp` and `snap_inference.cpp`.
pub const SOURCE_UNIT: &str = "libs.snap.application.ui.p001";

/// Why a snap operation produced no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapError {
    /// A body that is not yet ported.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

/// The result of a snap operation.
pub type SnapFallible<T> = Result<T, SnapError>;

/// The deferral of an out-of-line body of `snap_resolver.cpp` or `snap_inference.cpp`.
pub(crate) fn unported<T>(upstream: &'static str) -> SnapFallible<T> {
    Err(SnapError::Unported {
        upstream,
        unit: SOURCE_UNIT,
    })
}
