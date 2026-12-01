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

//! Portable port of KiCad's thin-replacement include headers at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! This crate starts with unit `include.application.thin.replacement.p004`:
//!
//! - `include/richio.h` ([`richio`]): the line reader limits, `LINE_READER` as the object-safe
//!   [`richio::LineReader`] trait over [`richio::LineReaderState`], the file, string and input
//!   stream readers, `OUTPUTFORMATTER` as [`richio::OutputFormatter`] over
//!   [`richio::OutputFormatterState`] (its inline constructor included) and the string, file and
//!   prettified file formatters;
//! - `include/stroke_params.h` ([`stroke_params`]): `LINE_STYLE`, `WIRE_STYLE`,
//!   `LINE_STYLE_DESC`, the style label macros and `STROKE_PARAMS`;
//! - `include/stroke_params_parser.h` ([`stroke_params_parser`]): `STROKE_PARAMS_PARSER`;
//! - `include/template_fieldnames.h` ([`template_fieldnames`]): `FIELD_T`, the mandatory field
//!   lists, `TRANSLATION`, `TEMPLATE_FIELDNAME` and `TEMPLATES`.
//!
//! Later thin-replacement header units may add their headers here.
//!
//! # Shape
//!
//! An abstract C++ base with protected members (`LINE_READER`, `OUTPUTFORMATTER`) is a state
//! struct each implementation owns plus an object-safe trait: pure virtual functions are required
//! methods, virtual functions with a header default are provided methods with that default body,
//! virtual functions defined out of line are provided methods returning a typed
//! [`ThinError::Unported`], and non-virtual members are a blanket-implemented extension trait no
//! implementation can override (C++'s static binding).
//!
//! # Hosts and deferrals
//!
//! The crate does no I/O. `FILE*`, `wxInputStream*` and `SIBLING_TEMP_FILE` are identity
//! handles the host assigns; the one C library call an inline body makes, `rewind( m_fp )`, goes
//! through [`richio::FileHost`]. `_()` in the label macros is the accepted
//! [`kicad_kiplatform::printing::Translate`] boundary.
//!
//! Every body defined out of line (`common/richio.cpp`, `common/stroke_params.cpp`,
//! `common/template_fieldnames.cpp`, the generated `stroke_params_lexer.h`) returns
//! [`ThinError::Unported`] naming the owning unit, with a `// UNPORTED(<unit>): <symbol>` tag.
//! C++ types no accepted unit ports yet that appear only in deferred signatures are opaque
//! placeholders in [`deferred`].

extern crate alloc;

pub mod deferred;
pub mod richio;
pub mod stroke_params;
pub mod stroke_params_parser;
pub mod template_fieldnames;

#[cfg(test)]
mod tests;

/// The unit this crate ports so far.
pub const UNIT: &str = "include.application.thin.replacement.p004";

/// The unit owning `common/richio.cpp` (with `render_settings.cpp`, `render_utils.cpp` and
/// `reporter.cpp`): the `LINE_READER` constructors, destructors and `ReadLine` overrides, the
/// `OUTPUTFORMATTER` printing and quoting bodies and the file formatters.
pub const RICHIO_CPP_UNIT: &str = "common.application.ui.p033";

/// The unit owning `common/stroke_params.cpp` and `common/template_fieldnames.cpp`.
pub const STROKE_TEMPLATE_CPP_UNIT: &str = "common.application.ui.p036";

/// The unit owning the generated `stroke_params_lexer.h` (`STROKE_PARAMS_LEXER`'s inline
/// constructors).
pub const STROKE_LEXER_UNIT: &str = "build.common.generated.ui.p001";

/// The unit owning the generated `template_fieldnames_lexer.h`.
pub const TEMPLATE_LEXER_UNIT: &str = "build.common.generated.ui.p002";

/// The unit record's `rust_module`.
pub mod include_thin {
    pub use crate::{richio, stroke_params, stroke_params_parser, template_fieldnames};
}

/// What `std::vector`'s size check throws (`std::length_error`) in libstdc++ 13
/// (`_S_check_init_len`).
pub const VECTOR_LENGTH_ERROR: &str = "cannot create std::vector larger than max_size()";

/// Why a body did not produce the reference result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThinError {
    /// The reference throws `std::bad_alloc`: an allocation the port could not make.
    Alloc { upstream: &'static str },
    /// The reference throws `std::length_error` with this `what()`: a container size above its
    /// `max_size()`.
    LengthError {
        upstream: &'static str,
        what: &'static str,
    },
    /// The reference evaluation is undefined for this state; the port refuses it.
    Undefined { upstream: &'static str },
    /// The body is out-of-line in a unit whose port is not available yet.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl core::fmt::Display for ThinError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Alloc { upstream } => write!(formatter, "{upstream} could not allocate"),
            Self::LengthError { upstream, what } => write!(formatter, "{upstream}: {what}"),
            Self::Undefined { upstream } => write!(formatter, "{upstream} is undefined here"),
            Self::Unported { upstream, unit } => {
                write!(formatter, "{upstream} is unported ({unit})")
            }
        }
    }
}

/// The result of a header body.
pub type ThinResult<T> = Result<T, ThinError>;

/// A typed deferral of `upstream`, out-of-line in `unit`.
pub(crate) const fn unported<T>(upstream: &'static str, unit: &'static str) -> ThinResult<T> {
    Err(ThinError::Unported { upstream, unit })
}

/// A copy of `text`, the `wxString` copy constructor or assignment.
pub(crate) fn clone_text(
    text: &kicad_map_helpers::WxString,
    upstream: &'static str,
) -> ThinResult<kicad_map_helpers::WxString> {
    text.try_clone().map_err(|_| ThinError::Alloc { upstream })
}
