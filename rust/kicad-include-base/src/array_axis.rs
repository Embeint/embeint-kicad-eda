// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/array_axis.h`: `ARRAY_AXIS`, the numbering of the items along one array axis.
//!
//! Only `NUMBERING_TYPE` and the inline `TypeIsNumeric` are bodies of this header; the
//! source bodies live in `common/array_axis.cpp`, now wired here. Item numbering
//! retains the actual-owner AlphabeticFromIndex dependency deferral.

use crate::{unscoped_enum, Error, Result};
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

#[cfg(test)]
mod source_tests {
    use super::*;
    #[test]
    fn source_offsets_preserve_failed_mutations_and_lowercase_state() -> Result<()> {
        let mut axis = ArrayAxis::new()?;
        assert_eq!(
            axis.state(),
            (NumberingType::NUMBERING_NUMERIC, 0, 1, false)
        );
        axis.set_axis_type(NumberingType::NUMBERING_ALPHA_FULL)?;
        assert!(axis.set_offset_name(&WxString::from_units(&[97, 97])?)?);
        assert_eq!(
            axis.state(),
            (NumberingType::NUMBERING_ALPHA_FULL, 26, 1, true)
        );
        assert!(!axis.set_offset_name(&WxString::from_units(&[33])?)?);
        assert_eq!(axis.get_offset()?, 26);
        axis.set_offset(7)?;
        axis.set_axis_type(NumberingType::NUMBERING_HEX)?;
        assert!(axis.state().3); // Neither setter changes the retained lowercase flag.
        assert!(axis.set_offset_name(&WxString::from_units(&[70])?)?);
        assert_eq!(axis.state(), (NumberingType::NUMBERING_HEX, 15, 1, false));
        Ok(())
    }
    #[test]
    fn arithmetic_refusal_precedes_the_actual_owner_deferral() -> Result<()> {
        let mut axis = ArrayAxis::new()?;
        axis.set_step(i32::MAX)?;
        assert!(matches!(
            axis.get_item_number(2),
            Err(Error::Undefined { .. })
        ));
        assert_eq!(
            axis.get_item_number(0),
            Err(Error::Unported {
                upstream: "AlphabeticFromIndex",
                unit: "common.application.ui.p023"
            })
        );
        let before = axis.state();
        assert!(axis
            .set_offset_name(&WxString::from_units(&[57; 32])?)
            .is_err());
        assert_eq!(axis.state(), before);
        Ok(())
    }
    #[test]
    fn alphabet_references_are_shared_immutable_values() -> Result<()> {
        let a = ArrayAxis::new()?;
        let b = ArrayAxis::new()?;
        assert!(core::ptr::eq(a.get_alphabet()?, b.get_alphabet()?));
        assert_eq!(
            a.get_alphabet()?,
            &WxString::from_units(&[48, 49, 50, 51, 52, 53, 54, 55, 56, 57])?
        );
        Ok(())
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
        Ok(Self {
            numbering_type: NumberingType::NUMBERING_NUMERIC,
            offset: 0,
            step: 1,
            use_lowercase: false,
        })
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

    /// `const wxString& GetAlphabet() const`: four immutable source-owned values.
    pub fn get_alphabet(&self) -> Result<&'static WxString> {
        static NUMERIC: WxString =
            WxString::from_static_units(&[48, 49, 50, 51, 52, 53, 54, 55, 56, 57]);
        static HEX: WxString = WxString::from_static_units(&[
            48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 65, 66, 67, 68, 69, 70,
        ]);
        static FULL: WxString = WxString::from_static_units(&[
            65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86,
            87, 88, 89, 90,
        ]);
        static RESTRICTED: WxString = WxString::from_static_units(&[
            65, 66, 67, 68, 69, 70, 71, 72, 74, 75, 76, 77, 78, 80, 82, 84, 85, 86, 87, 89,
        ]);
        Ok(match self.numbering_type {
            NumberingType::NUMBERING_HEX => &HEX,
            NumberingType::NUMBERING_ALPHA_FULL => &FULL,
            NumberingType::NUMBERING_ALPHA_NO_IOSQXZ => &RESTRICTED,
            _ => &NUMERIC,
        })
    }

    pub fn set_axis_type(&mut self, numbering_type: NumberingType) -> Result<()> {
        self.numbering_type = numbering_type;
        Ok(())
    }
    pub fn set_offset_name(&mut self, offset_name: &WxString) -> Result<bool> {
        let Some(offset) = self.get_numbering_offset(offset_name)? else {
            return Ok(false);
        };
        self.use_lowercase = !Self::type_is_numeric(self.numbering_type)
            && offset_name
                .units()
                .first()
                .is_some_and(|c| (97..=122).contains(c));
        self.set_offset(offset)?;
        Ok(true)
    }
    pub fn set_offset(&mut self, offset: i32) -> Result<()> {
        self.offset = offset;
        Ok(())
    }
    pub fn get_offset(&self) -> Result<i32> {
        Ok(self.offset)
    }
    pub fn set_step(&mut self, step: i32) -> Result<()> {
        self.step = step;
        Ok(())
    }

    pub fn get_item_number(&self, n: i32) -> Result<WxString> {
        let alphabet = self.get_alphabet()?;
        let start0 = !Self::type_is_numeric(self.numbering_type);
        let n = self
            .step
            .checked_mul(n)
            .and_then(|v| self.offset.checked_add(v))
            .ok_or(Error::Undefined {
                operation: "ARRAY_AXIS item-number arithmetic",
            })?;
        // UNPORTED(common.application.ui.p023): AlphabeticFromIndex
        let result =
            kicad_include_pure::increment::alphabetic_from_index(n as u64, alphabet, start0)
                .map_err(|e| match e {
                    kicad_include_pure::Error::Unported { upstream, unit } => {
                        Error::Unported { upstream, unit }
                    }
                    kicad_include_pure::Error::Undefined { operation } => {
                        Error::Undefined { operation }
                    }
                })?;
        if self.use_lowercase {
            Ok(result.lower_c_locale()?)
        } else {
            Ok(result)
        }
    }

    /// Private parser. Refuse undefined signed overflow at its original evaluation.
    fn get_numbering_offset(&self, text: &WxString) -> Result<Option<i32>> {
        if text.is_empty() {
            return Ok(None);
        }
        let alphabet = self.get_alphabet()?;
        let radix = alphabet.len() as i32;
        let start0 = !Self::type_is_numeric(self.numbering_type);
        let mut offset = 0i32;
        for (i, &unit) in text.units().iter().enumerate() {
            let unit = if start0 && (97..=122).contains(&unit) {
                unit - 97 + 65
            } else {
                unit
            };
            let Some(index) = alphabet.units().iter().position(|&c| c == unit) else {
                return Ok(None);
            };
            let mut index = index as i32;
            if start0 && i < text.len() - 1 {
                index += 1;
            }
            offset = offset
                .checked_mul(radix)
                .and_then(|v| v.checked_add(index))
                .ok_or(Error::Undefined {
                    operation: "ARRAY_AXIS offset arithmetic",
                })?;
        }
        Ok(Some(offset))
    }
}
