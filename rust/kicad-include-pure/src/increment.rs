// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/increment.h`: `STRING_INCREMENTER`'s members, default member initializers and
//! inline setters. `Increment`, `incrementPart` and the free functions `IncrementString`,
//! `IndexFromAlphabetic` and `AlphabeticFromIndex` are defined in `common/increment.cpp`
//! ([`HASH_HOTKEYS_INCREMENT_UNIT`]).

use kicad_map_helpers::wx_string::WxString;

use crate::{unported, Result, HASH_HOTKEYS_INCREMENT_UNIT};

/// `STRING_INCREMENTER::STRING_PART_TYPE` (private `enum class`, underlying `int`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StringPartType {
    /// `ALPHABETIC`.
    Alphabetic = 0,
    /// `INTEGER`.
    Integer = 1,
    /// `SKIP`.
    Skip = 2,
}

/// `STRING_INCREMENTER`: heuristically increments a string's n'th part from the right.
///
/// `Clone` is the implicit copy constructor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StringIncrementer {
    /// `m_SkipIOSQXZ` (default member initializer `true`).
    pub m_skip_iosqxz: bool,
    /// `m_AlphabeticMaxIndex` (default member initializer `50`).
    pub m_alphabetic_max_index: i32,
}

impl Default for StringIncrementer {
    /// The implicit default constructor: the default member initializers.
    fn default() -> Self {
        Self::new()
    }
}

impl StringIncrementer {
    /// The implicit default constructor (`m_SkipIOSQXZ = true`, `m_AlphabeticMaxIndex = 50`).
    pub const fn new() -> Self {
        Self {
            m_skip_iosqxz: true,
            m_alphabetic_max_index: 50,
        }
    }

    /// `SetSkipIOSQXZ( bool aSkip )`: `m_SkipIOSQXZ = aSkip`.
    pub fn set_skip_iosqxz(&mut self, skip: bool) {
        self.m_skip_iosqxz = skip;
    }

    /// `SetAlphabeticMaxIndex( int aMaxIndex )`: `m_AlphabeticMaxIndex = aMaxIndex` (below
    /// zero disables the limit).
    pub fn set_alphabetic_max_index(&mut self, max_index: i32) {
        self.m_alphabetic_max_index = max_index;
    }

    /// `std::optional<wxString> Increment( const wxString& aStr, int aDelta,
    /// size_t aRightIndex ) const` (`size_t` is the 64-bit type of the pinned build).
    pub fn increment(
        &self,
        _str: &WxString,
        _delta: i32,
        _right_index: u64,
    ) -> Result<Option<WxString>> {
        // UNPORTED(common.application.ui.p023): STRING_INCREMENTER::Increment
        unported("STRING_INCREMENTER::Increment", HASH_HOTKEYS_INCREMENT_UNIT)
    }

    /// `bool incrementPart( wxString& aPart, STRING_PART_TYPE aType, int aDelta ) const`
    /// (private).
    #[allow(dead_code)]
    fn increment_part(
        &self,
        _part: &mut WxString,
        _type: StringPartType,
        _delta: i32,
    ) -> Result<bool> {
        // UNPORTED(common.application.ui.p023): STRING_INCREMENTER::incrementPart
        unported(
            "STRING_INCREMENTER::incrementPart",
            HASH_HOTKEYS_INCREMENT_UNIT,
        )
    }
}

/// `bool IncrementString( wxString& aStr, int aDelta )`.
pub fn increment_string(_str: &mut WxString, _delta: i32) -> Result<bool> {
    // UNPORTED(common.application.ui.p023): IncrementString
    unported("IncrementString", HASH_HOTKEYS_INCREMENT_UNIT)
}

/// `int IndexFromAlphabetic( const wxString& aStr, const wxString& aAlphabet )`.
pub fn index_from_alphabetic(_str: &WxString, _alphabet: &WxString) -> Result<i32> {
    // UNPORTED(common.application.ui.p023): IndexFromAlphabetic
    unported("IndexFromAlphabetic", HASH_HOTKEYS_INCREMENT_UNIT)
}

/// `wxString AlphabeticFromIndex( size_t aIndex, const wxString& aAlphabet,
/// bool aZeroBasedNonUnitCols )`.
pub fn alphabetic_from_index(
    _index: u64,
    _alphabet: &WxString,
    _zero_based_non_unit_cols: bool,
) -> Result<WxString> {
    // UNPORTED(common.application.ui.p023): AlphabeticFromIndex
    unported("AlphabeticFromIndex", HASH_HOTKEYS_INCREMENT_UNIT)
}
