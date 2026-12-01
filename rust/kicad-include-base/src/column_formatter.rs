// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/column_formatter.h`: `COLUMN_FORMATTER`, the base of the table exporters.
//!
//! The constructor and the defaulted virtual destructor are this header's bodies. The
//! `UNITS_PROVIDER&` and `REPORTER&` members are references to objects the caller owns
//! (`include.application.ui.p013` and `include.application.ui.p012` port those classes), so the
//! formatter borrows host values of any type. `stringFromBool`, `boolFromString` and
//! `MatchTranslationOrNative` are defined in `common/column_formatter.cpp` (unit
//! [`CLIPBOARD_COMMON_UNIT`]) and are deferred.

use crate::{scoped_enum, unported, Result, CLIPBOARD_COMMON_UNIT};
use kicad_map_helpers::wx_string::WxString;

scoped_enum! {
    /// `COLUMN_FORMATTER::BOOL_FORMAT`.
    BoolFormat {
        ZERO_ONE = 0,
        TRUE_FALSE = 1,
    }
}

/// `COLUMN_FORMATTER`, its protected members public (a derived formatter reads them).
#[derive(Debug)]
pub struct ColumnFormatter<'a, U: ?Sized, R: ?Sized> {
    pub units_provider: &'a U,
    pub include_units: bool,
    pub bool_format: BoolFormat,
    pub reporter: &'a R,
}

impl<'a, U: ?Sized, R: ?Sized> ColumnFormatter<'a, U, R> {
    /// `COLUMN_FORMATTER( UNITS_PROVIDER& aUnitsProvider, bool aIncludeUnits, BOOL_FORMAT
    /// aBoolFormat, REPORTER& aReporter )`.
    pub fn new(
        units_provider: &'a U,
        include_units: bool,
        bool_format: BoolFormat,
        reporter: &'a R,
    ) -> Self {
        Self {
            units_provider,
            include_units,
            bool_format,
            reporter,
        }
    }

    /// `wxString stringFromBool( bool aValue ) const` (protected).
    pub fn string_from_bool(&self, _value: bool) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): COLUMN_FORMATTER::stringFromBool
        unported("COLUMN_FORMATTER::stringFromBool", CLIPBOARD_COMMON_UNIT)
    }

    /// `bool boolFromString( const wxString& aValue, REPORTER& aReporter ) const` (protected).
    pub fn bool_from_string(&self, _value: &WxString, _reporter: &R) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): COLUMN_FORMATTER::boolFromString
        unported("COLUMN_FORMATTER::boolFromString", CLIPBOARD_COMMON_UNIT)
    }
}

/// `bool MatchTranslationOrNative( const wxString& aStr, const wxString& aNativeLabel, bool
/// aCaseSensitive )`.
pub fn match_translation_or_native(
    _str: &WxString,
    _native_label: &WxString,
    _case_sensitive: bool,
) -> Result<bool> {
    // UNPORTED(common.application.ui.p003): MatchTranslationOrNative
    unported("MatchTranslationOrNative", CLIPBOARD_COMMON_UNIT)
}
