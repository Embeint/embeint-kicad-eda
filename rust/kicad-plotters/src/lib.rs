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

//! Portable port of KiCad's plotter engine headers at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! This crate starts with unit `include.plotters.application.ui.p001`: `include/plotters/plotter.h`
//! ([`plotter`]: the plot enumerations, `PLOT_PARAMS`, and `PLOTTER` as the object-safe
//! [`plotter::Plotter`] trait over [`plotter::PlotterState`]), `plotter_dxf.h` ([`dxf`]),
//! `plotter_gerber.h` ([`gerber`]) and `plotter_png.h` ([`png`]). The later plotter units
//! (`common/plotters/*.cpp`, `plotters_pslike.h`) add their bodies here.
//!
//! # Shape
//!
//! `PLOTTER` is an abstract C++ base with protected members, pure virtual functions, virtual
//! functions with inline or out-of-line defaults, and non-virtual helpers. Its Rust form:
//!
//! - the protected members are one [`plotter::PlotterState`] value each plotter owns and
//!   exposes through [`plotter::Plotter::plotter`] and [`plotter::Plotter::plotter_mut`];
//! - every virtual function is a [`plotter::Plotter`] method: pure virtual functions are
//!   required methods, virtual functions with a default are provided methods whose body is that
//!   default (the header's inline body, or a typed [`PlotError::Unported`] naming the unit that
//!   owns the out-of-line body), so a format plotter overrides exactly what its C++ class
//!   overrides;
//! - the non-virtual members are the blanket-implemented [`plotter::PlotterExt`], which no
//!   plotter can override, so they keep C++'s static binding;
//! - each format plotter ([`dxf::DxfPlotter`], [`gerber::GerberPlotter`], [`png::PngPlotter`])
//!   is a struct holding a `PlotterState` and its own members, implementing `Plotter`; its
//!   non-virtual members are inherent methods;
//! - `dyn Plotter` is the `PLOTTER*` every caller holds (the trait is object safe: no method has
//!   a type parameter or returns `Self`).
//!
//! # Hosts and deferrals
//!
//! The crate does no I/O. `FILE*`, `cairo_surface_t*`, `cairo_t*`, `RENDER_SETTINGS*`,
//! `PROJECT*` and `FOOTPRINT*` are identity handles the host assigns (`None` is the null
//! pointer): the header bodies only store, compare and return those pointers. File output of the
//! later units goes through typed host callees.
//!
//! Every body out-of-line in `common/plotters/*.cpp` (or elsewhere) returns
//! [`PlotError::Unported`] naming the owning unit, with a `// UNPORTED(<unit>): <symbol>` tag.
//! C++ types no accepted unit ports yet that appear only in deferred signatures are opaque
//! placeholders in [`deferred`] that cannot be constructed; their owning units replace them.

extern crate alloc;

pub mod deferred;
pub mod dxf;
pub mod gerber;
pub mod page_info;
pub mod plotter;
pub mod png;

#[cfg(test)]
mod tests;

/// The unit this crate ports so far.
pub const UNIT: &str = "include.plotters.application.ui.p001";

/// The unit owning `common/plotters/plotter.cpp` (the `PLOTTER` constructor and destructor,
/// `OpenFile`, the generic `Arc`, `BezierCurve`, `PlotPoly`, `PlotImage`, `Thick*`, `Text`,
/// `PlotText`, `Marker`, `polyArc`, the marker helpers, the coordinate conversions and the
/// dash length helpers).
pub const PLOTTER_CPP_UNIT: &str = "common.plotters.application.ui.p008";

/// The unit owning most of `common/plotters/DXF_plotter.cpp`.
pub const DXF_PLOTTER_CPP_UNIT: &str = "common.plotters.application.ui.p001";

/// The unit owning `DXF_PLOTTER::PlotText` and `plotOneLineOfText` (`DXF_plotter.cpp`).
pub const DXF_PLOTTER_TEXT_UNIT: &str = "common.plotters.application.ui.p002";

/// The unit owning `common/plotters/GERBER_plotter.cpp`.
pub const GERBER_PLOTTER_CPP_UNIT: &str = "common.plotters.application.ui.p003";

/// The unit owning `common/plotters/PNG_plotter.cpp` (with `PDF_plotter.cpp`).
pub const PNG_PLOTTER_CPP_UNIT: &str = "common.plotters.application.ui.p005";

/// The unit owning `common/plotters/common_plot_functions.cpp` (`PlotDrawingSheet`,
/// `GetDefaultPlotExtension`).
pub const COMMON_PLOT_FUNCTIONS_UNIT: &str = "common.plotters.application.ui.p007";

/// The unit owning `common/page_info.cpp`, whose protected `PAGE_INFO` constructor and
/// `updatePortrait` are co-ported in [`page_info`].
pub const PAGE_INFO_CPP_UNIT: &str = "common.application.ui.p029";

/// The unit owning `include/page_info.h`, whose members and inline getters are co-ported in
/// [`page_info`].
pub const PAGE_INFO_H_UNIT: &str = "include.application.ui.p010";

/// The upstream symbol of the host assertion effect of `wxFAIL`.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// The unit record's `rust_module`.
pub mod include_plotters {
    pub use crate::{dxf, gerber, plotter, png};
}

/// Why a plotter body did not produce the reference result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlotError {
    /// The port could not allocate a copy the reference would allocate (where the reference
    /// would throw `std::bad_alloc`).
    Alloc { upstream: &'static str },
    /// The reference evaluation is undefined for this state (a `double` result converted to
    /// `int` out of range, for example); the port refuses it.
    Undefined { upstream: &'static str },
    /// The body is out-of-line in a unit whose port is not available yet.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl core::fmt::Display for PlotError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Alloc { upstream } => write!(formatter, "{upstream} could not allocate"),
            Self::Undefined { upstream } => write!(formatter, "{upstream} is undefined here"),
            Self::Unported { upstream, unit } => {
                write!(formatter, "{upstream} is unported ({unit})")
            }
        }
    }
}

/// The result of a plotter body.
pub type PlotResult<T> = Result<T, PlotError>;

impl From<kicad_gal::GalError> for PlotError {
    fn from(error: kicad_gal::GalError) -> Self {
        match error {
            kicad_gal::GalError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}

/// A typed deferral of `upstream`, out-of-line in `unit`.
pub(crate) const fn unported<T>(upstream: &'static str, unit: &'static str) -> PlotResult<T> {
    Err(PlotError::Unported { upstream, unit })
}

/// A copy of `text`, the `wxString` copy constructor or assignment.
pub(crate) fn clone_text(
    text: &kicad_map_helpers::wx_string::WxString,
    upstream: &'static str,
) -> PlotResult<kicad_map_helpers::wx_string::WxString> {
    text.try_clone().map_err(|_| PlotError::Alloc { upstream })
}

/// `wxString( wxT( aAscii ) )` for the static extension literals.
pub(crate) fn ascii_text(
    ascii: &[u8],
    upstream: &'static str,
) -> PlotResult<kicad_map_helpers::wx_string::WxString> {
    let mut units = alloc::vec::Vec::new();
    units
        .try_reserve_exact(ascii.len())
        .map_err(|_| PlotError::Alloc { upstream })?;
    units.extend(ascii.iter().map(|&byte| i32::from(byte)));
    kicad_map_helpers::wx_string::WxString::from_units(&units)
        .map_err(|_| PlotError::Alloc { upstream })
}
