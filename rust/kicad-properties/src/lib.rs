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

//! Portable port of KiCad's property system at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! This crate starts with unit `include.properties.application.ui.p002`, the inline bodies of
//! `include/properties/property_mgr.h`, `property_validators.h` and `std_optional_variants.h`:
//!
//! - [`type_id`]: `TYPE_ID` and how its values arise (`typeid( T ).hash_code()` of the
//!   reference's libstdc++), reproduced from the Itanium type-info names;
//! - [`property_mgr`]: `PROPERTY_MANAGER` (its private constructor, `Instance()` and the
//!   forwarding `TypeCast`), its type registry shape, `PROPERTY_LISTENER_SUBSCRIPTION`'s inline
//!   constructors, and all source bodies of `common/properties/property_mgr.cpp`;
//! - [`property_validators`]: `VALIDATION_ERROR_TOO_LARGE`, `VALIDATION_ERROR_TOO_SMALL`,
//!   `VALIDATION_ERROR_MSG` and `PROPERTY_VALIDATORS`;
//! - [`std_optional_variants`]: the `wxVariantData` wrappers of `std::optional<int>` and
//!   `std::optional<double>`;
//! - [`wx_any`]: the accepted `wxAny` model (wxWidgets 3.2) those bodies inspect;
//! - [`wx_any_utils`]: the source helper `KiWxAnyEquals`, using those exact value classes.
//!
//! Unit `include.properties.application.ui.p001` adds the inline bodies of
//! `include/properties/property.h`, `color4d_variant.h`, `eda_angle_variant.h`,
//! `pg_cell_renderer.h`, `pg_editors.h` and `pg_properties.h`:
//!
//! - [`property`]: `PROPERTY_BASE`, `PROPERTY`, `DUMMY_PROPERTY`, `PROPERTY_ENUM`, `GETTER`,
//!   `SETTER`, `METHOD`, `TYPE_CAST`, `ENUM_MAP` and the `ENUM_TO_WXANY` conversion;
//! - [`variant_data`]: `COLOR4D_VARIANT_DATA`, `EDA_ANGLE_VARIANT_DATA` and the minimum
//!   `wxVariant` model;
//! - [`pg_choices`]: the minimum `wxPGChoices` model;
//! - [`pg_ui`]: the property-grid renderer, editors and property classes.
//!
//! The crate does no I/O and holds no global state: the `PROPERTY_MANAGER` singleton is a
//! value the host owns ([`property_mgr::PropertyManagerSlot`]), and `EDA_ITEM*`, `void*`,
//! `INSPECTABLE*` and `COMMIT*` are host identity handles.

extern crate alloc;

pub mod pg_choices;
pub mod pg_ui;
pub mod property;
pub mod property_mgr;
pub mod property_validators;
mod registry_storage;
pub mod std_optional_variants;
pub mod type_id;
pub mod variant_data;
pub mod wx_any;
pub mod wx_any_utils;

pub use kicad_map_helpers::wx_string::{WChar, WxError, WxString};

/// The unit this crate ports so far.
pub const UNIT: &str = "include.properties.application.ui.p002";

/// The unit porting `include/properties/property.h` and the property-grid headers.
pub const P001_UNIT: &str = "include.properties.application.ui.p001";

/// The unit owning `common/properties/color4d_variant.cpp`, `eda_angle_variant.cpp`,
/// `pg_cell_renderer.cpp`, `pg_editors.cpp` and `pg_properties.cpp`.
pub const COMMON_PROPERTIES_P001_UNIT: &str = "common.properties.application.ui.p001";

/// The unit owning `common/properties/property_mgr.cpp` and `std_optional_variants.cpp`.
pub const PROPERTIES_CPP_UNIT: &str = "common.properties.application.ui.p002";

/// The unit owning `include/units_provider.h` (`UNITS_PROVIDER`).
pub const UNITS_PROVIDER_UNIT: &str = "include.application.ui.p013";

/// The unit owning `include/properties/property_validator.h`, whose `VALIDATION_ERROR`,
/// `VALIDATOR_RESULT` and `PROPERTY_VALIDATOR_FN` are co-ported in [`property_validators`].
pub const PROPERTY_VALIDATOR_UNIT: &str = "include.properties.application.pure.p001";

/// The unit owning `include/eda_units.h`, whose `EDA_DATA_TYPE` is co-ported as
/// [`property_validators::EdaDataType`].
pub const EDA_UNITS_UNIT: &str = "include.application.pure.p002";

/// The unit record's `rust_module`.
pub mod include_properties {
    pub use crate::{property_mgr, property_validators, std_optional_variants, type_id, wx_any};

    /// Unit `include.properties.application.ui.p001`'s modules.
    pub mod p001 {
        pub use crate::{pg_choices, pg_ui, property, variant_data, wx_any};
    }
}

/// Why a property-system body did not produce the reference result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertiesError {
    /// A C++ exception, preserving its exact class and message.
    Exception {
        kind: &'static str,
        message: &'static str,
    },
    /// The body reached a callee no accepted unit implements.
    Unported {
        /// The C++ symbol.
        upstream: &'static str,
        /// The unit that owns it.
        unit: &'static str,
    },
    /// The reference's evaluation is not defined here (a call through a null pointer, or
    /// `wxAny::As<T>` of a value of another type, which reads its buffer as `T`).
    Undefined {
        /// The operation that is not defined.
        upstream: &'static str,
    },
    /// The port could not allocate a copy the reference would allocate (where the reference
    /// would throw `std::bad_alloc`).
    Alloc {
        /// The allocating operation.
        upstream: &'static str,
    },
}

impl core::fmt::Display for PropertiesError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Exception { kind, message } => write!(formatter, "{kind}: {message}"),
            Self::Unported { upstream, unit } => {
                write!(formatter, "{upstream} is unported ({unit})")
            }
            Self::Undefined { upstream } => write!(formatter, "{upstream} is undefined here"),
            Self::Alloc { upstream } => write!(formatter, "{upstream} could not allocate"),
        }
    }
}

/// The result of a property-system body.
pub type PropertiesResult<T> = Result<T, PropertiesError>;

/// A deferral to `unit`.
pub(crate) fn unported<T>(upstream: &'static str, unit: &'static str) -> PropertiesResult<T> {
    Err(PropertiesError::Unported { upstream, unit })
}

/// A wide-character literal (`wxT( "..." )`, `wxS( "..." )` or a narrow ASCII literal) as a
/// `wxString`.
pub(crate) fn literal(text: &'static str, upstream: &'static str) -> PropertiesResult<WxString> {
    let mut units = alloc::vec::Vec::new();
    units
        .try_reserve_exact(text.len())
        .map_err(|_| PropertiesError::Alloc { upstream })?;
    units.extend(text.chars().map(|c| c as WChar));
    WxString::from_units(&units).map_err(|_| PropertiesError::Alloc { upstream })
}

/// A non-null `EDA_ITEM*`: a host identity handle (null is `None`). The validators receive
/// one and never dereference it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdaItemId(pub u64);

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_p001;
