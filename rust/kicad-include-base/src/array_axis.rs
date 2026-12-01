// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/array_axis.h`: `ARRAY_AXIS`, the numbering of the items along one array axis.
//!
//! Only `NUMBERING_TYPE` and the inline `TypeIsNumeric` are bodies of this header; the
//! constructor and every other member are defined in `common/array_axis.cpp` (unit
//! [`ARRAY_AXIS_UNIT`]) and are deferred.

use crate::{unported, unscoped_enum, Result, ARRAY_AXIS_UNIT};
use kicad_map_helpers::wx_string::WxString;

unscoped_enum! {
    /// `ARRAY_AXIS::NUMBERING_TYPE` (unscoped, no fixed underlying type: values `0..=3`).
    NumberingType (0, 3) {
        /// Arabic numerals: 0,1,2,3,4,5,6,7,8,9,10,11...
        NUMBERING_NUMERIC = 0,
        NUMBERING_HEX = 1,
        /// Alphabet, excluding IOSQXZ (ASME Y14.35M-1997 sec. 5.2).
        NUMBERING_ALPHA_NO_IOSQXZ = 2,
        /// Full 26-character alphabet.
        NUMBERING_ALPHA_FULL = 3,
    }
}

/// `ARRAY_AXIS`. Its members are private in C++; [`ArrayAxis::state`] reads them for state
/// comparisons. The implicit copy constructor and assignment are `Clone`/`Copy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayAxis {
    numbering_type: NumberingType,
    offset: i32,
    /// Skip every 'n' numbers.
    step: i32,
    /// Output lowercase letters when true (for alphabetic types).
    use_lowercase: bool,
}

/// The members of an [`ArrayAxis`] in declaration order: `m_type`, `m_offset`, `m_step`,
/// `m_useLowercase`.
pub type ArrayAxisState = (NumberingType, i32, i32, bool);

impl ArrayAxis {
    /// `static bool TypeIsNumeric( NUMBERING_TYPE type )`.
    pub fn type_is_numeric(numbering_type: NumberingType) -> bool {
        numbering_type == NumberingType::NUMBERING_NUMERIC
            || numbering_type == NumberingType::NUMBERING_HEX
    }

    /// `ARRAY_AXIS()`, defined in `common/array_axis.cpp`.
    pub fn new() -> Result<Self> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::ARRAY_AXIS
        unported("ARRAY_AXIS::ARRAY_AXIS", ARRAY_AXIS_UNIT)
    }

    /// A value holding the given member state. This is a fixture standing in for the deferred
    /// constructor (for state comparisons of the classes that contain an axis); it is not a
    /// port of any C++ constructor.
    pub fn from_state(state: ArrayAxisState) -> Self {
        let (numbering_type, offset, step, use_lowercase) = state;
        Self {
            numbering_type,
            offset,
            step,
            use_lowercase,
        }
    }

    /// The private members, in declaration order.
    pub fn state(&self) -> ArrayAxisState {
        (
            self.numbering_type,
            self.offset,
            self.step,
            self.use_lowercase,
        )
    }

    /// `const wxString& GetAlphabet() const`.
    pub fn get_alphabet(&self) -> Result<&'static WxString> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::GetAlphabet
        unported("ARRAY_AXIS::GetAlphabet", ARRAY_AXIS_UNIT)
    }

    /// `void SetAxisType( NUMBERING_TYPE aType )`.
    pub fn set_axis_type(&mut self, _numbering_type: NumberingType) -> Result<()> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::SetAxisType
        unported("ARRAY_AXIS::SetAxisType", ARRAY_AXIS_UNIT)
    }

    /// `bool SetOffset( const wxString& aOffsetName )`.
    pub fn set_offset_name(&mut self, _offset_name: &WxString) -> Result<bool> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::SetOffset
        unported("ARRAY_AXIS::SetOffset(const wxString&)", ARRAY_AXIS_UNIT)
    }

    /// `void SetOffset( int aOffset )`.
    pub fn set_offset(&mut self, _offset: i32) -> Result<()> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::SetOffset
        unported("ARRAY_AXIS::SetOffset(int)", ARRAY_AXIS_UNIT)
    }

    /// `int GetOffset() const`.
    pub fn get_offset(&self) -> Result<i32> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::GetOffset
        unported("ARRAY_AXIS::GetOffset", ARRAY_AXIS_UNIT)
    }

    /// `void SetStep( int aStep )`.
    pub fn set_step(&mut self, _step: i32) -> Result<()> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::SetStep
        unported("ARRAY_AXIS::SetStep", ARRAY_AXIS_UNIT)
    }

    /// `wxString GetItemNumber( int n ) const`.
    pub fn get_item_number(&self, _n: i32) -> Result<WxString> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::GetItemNumber
        unported("ARRAY_AXIS::GetItemNumber", ARRAY_AXIS_UNIT)
    }

    /// `std::optional<int> getNumberingOffset( const wxString& str ) const` (private).
    #[allow(dead_code)]
    fn get_numbering_offset(&self, _str: &WxString) -> Result<Option<i32>> {
        // UNPORTED(common.application.thin.replacement.p001): ARRAY_AXIS::getNumberingOffset
        unported("ARRAY_AXIS::getNumberingOffset", ARRAY_AXIS_UNIT)
    }
}
