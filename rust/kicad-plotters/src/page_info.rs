// SPDX-License-Identifier: GPL-3.0-or-later
//! Minimum co-port of `PAGE_INFO` for `PLOTTER::SetPageSettings` and `PageSettings`.
//!
//! The members and the inline getters the plotter's state is compared through come from
//! `include/page_info.h` (unit [`crate::PAGE_INFO_H_UNIT`]); the protected constructor
//! `PAGE_INFO( const VECTOR2D&, const PAGE_SIZE_TYPE&, wxPaperSize, const wxString& )` and the
//! `updatePortrait` it calls from `common/page_info.cpp` (unit [`crate::PAGE_INFO_CPP_UNIT`]).
//! Those units own everything else (the public constructor and `SetType` with the standard page
//! table, `SetPortrait`, the custom sizes, `Format`); they replace this module when they port.

use kicad_map_helpers::wx_string::WxString;
use kicad_math::vector::Vector2D;

use crate::{clone_text, PlotResult};

/// `enum class PAGE_SIZE_TYPE` (fixed underlying type `int`: every `int` is a value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSizeType(pub i32);

impl PageSizeType {
    pub const A5: Self = Self(0);
    pub const A4: Self = Self(1);
    pub const A3: Self = Self(2);
    pub const A2: Self = Self(3);
    pub const A1: Self = Self(4);
    pub const A0: Self = Self(5);
    pub const A: Self = Self(6);
    pub const B: Self = Self(7);
    pub const C: Self = Self(8);
    pub const D: Self = Self(9);
    pub const E: Self = Self(10);
    pub const GERBER: Self = Self(11);
    pub const US_LETTER: Self = Self(12);
    pub const US_LEGAL: Self = Self(13);
    pub const US_LEDGER: Self = Self(14);
    pub const USER: Self = Self(15);
}

/// `wxPaperSize` (`wx/defs.h`, wxWidgets 3.2): an unscoped enumeration without a fixed underlying
/// type whose enumerators run from `wxPAPER_NONE` (0) to `wxPAPER_A1`, so its values are those of
/// a 7-bit bit-field, [`WxPaperSize::MIN`] to [`WxPaperSize::MAX`] ([dcl.enum]/8). Converting
/// any other `int` is undefined, so the value is private.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxPaperSize(i32);

impl WxPaperSize {
    /// The smallest value.
    pub const MIN: i32 = 0;
    /// The largest value.
    pub const MAX: i32 = 127;
    /// `wxPAPER_NONE`.
    pub const NONE: Self = Self(0);

    /// The value, if `value` is one of the enumeration's.
    pub const fn from_underlying(value: i32) -> Option<Self> {
        if value >= Self::MIN && value <= Self::MAX {
            Some(Self(value))
        } else {
            None
        }
    }

    /// The underlying value.
    pub const fn underlying(self) -> i32 {
        self.0
    }
}

/// `PAGE_INFO`: the paper type, size in mils, orientation, wx paper id and description.
#[derive(Debug)]
pub struct PageInfo {
    /// `m_type`.
    pub page_type: PageSizeType,
    /// `m_size`, in mils.
    pub size: Vector2D,
    /// `m_portrait`.
    pub portrait: bool,
    /// `m_paper_id`.
    pub paper_id: WxPaperSize,
    /// `m_description`.
    pub description: WxString,
}

impl PageInfo {
    /// The protected `PAGE_INFO( aSizeMils, aType, aPaperId, aDescription )`: the members, then
    /// `updatePortrait()`.
    pub fn from_parts(
        size_mils: Vector2D,
        page_type: PageSizeType,
        paper_id: WxPaperSize,
        description: &WxString,
    ) -> PlotResult<Self> {
        let mut page = Self {
            page_type,
            size: size_mils,
            portrait: false,
            paper_id,
            description: clone_text(description, "PAGE_INFO::PAGE_INFO")?,
        };
        page.update_portrait();
        Ok(page)
    }

    /// `updatePortrait()`: `m_portrait = ( m_size.y > m_size.x )` (false if either is a NaN).
    fn update_portrait(&mut self) {
        self.portrait = self.size.y > self.size.x;
    }

    /// The implicit copy constructor and assignment.
    pub fn try_clone(&self) -> PlotResult<Self> {
        Ok(Self {
            page_type: self.page_type,
            size: self.size,
            portrait: self.portrait,
            paper_id: self.paper_id,
            description: clone_text(&self.description, "PAGE_INFO::operator=")?,
        })
    }

    /// `GetType()`.
    pub fn get_type(&self) -> PageSizeType {
        self.page_type
    }

    /// `GetPageFormatDescription()`.
    pub fn get_page_format_description(&self) -> &WxString {
        &self.description
    }

    /// `IsPortrait()`.
    pub fn is_portrait(&self) -> bool {
        self.portrait
    }

    /// `GetPaperId()`.
    pub fn get_paper_id(&self) -> WxPaperSize {
        self.paper_id
    }

    /// `GetWidthMils()`.
    pub fn get_width_mils(&self) -> f64 {
        self.size.x
    }

    /// `GetHeightMils()`.
    pub fn get_height_mils(&self) -> f64 {
        self.size.y
    }
}
