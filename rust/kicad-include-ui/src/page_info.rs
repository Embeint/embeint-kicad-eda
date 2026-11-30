// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2007-2013 SoftPLC Corporation, Dick Hollenbeck <dick@softplc.com>
// Copyright (C) 2008-2013 Wayne Stambaugh <stambaughw@gmail.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/page_info.h`: [`PageSizeType`] (`PAGE_SIZE_TYPE`), [`PageInfo`] (`PAGE_INFO`) and
//! the page size limit macros.
//!
//! `PAGE_INFO`'s constructors and its other out-of-line members are `common/page_info.cpp`
//! ([`PAGE_INFO_CPP_UNIT`]) and return [`Error::Unported`]. The header's inline accessors are
//! implemented on a [`PageInfo`] built from its member values by [`PageInfo::from_members`], a
//! fixture standing for an object those constructors made: it is not a constructor port.
//! `PAGE_INFO`'s static members `s_user_width` and `s_user_height`, which `page_info.cpp` defines
//! and initialises, are the caller-held [`PageInfoStatics`] (portable code keeps no global
//! state).

use kicad_map_helpers::wx_string::WxString;
use kicad_math::vector::Vector2D;

use crate::{double_to_int, Error, Result, PAGE_INFO_CPP_UNIT};

/// `MIN_PAGE_SIZE_MILS`: the smallest page dimension, in mils, for clamping.
pub const MIN_PAGE_SIZE_MILS: i32 = 1000;
/// `MAX_PAGE_SIZE_PCBNEW_MILS`.
pub const MAX_PAGE_SIZE_PCBNEW_MILS: i32 = 48000;
/// `MAX_PAGE_SIZE_EESCHEMA_MILS`.
pub const MAX_PAGE_SIZE_EESCHEMA_MILS: i32 = 120_000;
/// `MIN_PAGE_SIZE_MM`.
pub const MIN_PAGE_SIZE_MM: f64 = 25.4;
/// `MAX_PAGE_SIZE_PCBNEW_MM`, the macro `48000*.0254` evaluated as a parenthesised `double`
/// expression. The macro body is not parenthesised, so a C++ use inside a larger expression
/// (`x / MAX_PAGE_SIZE_PCBNEW_MM`) re-associates with its neighbours; such a caller must spell
/// out the expanded expression rather than use this constant.
pub const MAX_PAGE_SIZE_PCBNEW_MM: f64 = 48000.0 * 0.0254;
/// `MAX_PAGE_SIZE_EESCHEMA_MM`, the macro `120000*.0254` (see [`MAX_PAGE_SIZE_PCBNEW_MM`]).
pub const MAX_PAGE_SIZE_EESCHEMA_MM: f64 = 120_000.0 * 0.0254;

/// `enum class PAGE_SIZE_TYPE`: standard paper size nicknames. A scoped enumeration has the
/// fixed underlying type `int`, so every `int` is a value of the type; the enumerators are the
/// associated constants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageSizeType(pub i32);

impl PageSizeType {
    /// `A5`.
    pub const A5: Self = Self(0);
    /// `A4`.
    pub const A4: Self = Self(1);
    /// `A3`.
    pub const A3: Self = Self(2);
    /// `A2`.
    pub const A2: Self = Self(3);
    /// `A1`.
    pub const A1: Self = Self(4);
    /// `A0`.
    pub const A0: Self = Self(5);
    /// `A`.
    pub const A: Self = Self(6);
    /// `B`.
    pub const B: Self = Self(7);
    /// `C`.
    pub const C: Self = Self(8);
    /// `D`.
    pub const D: Self = Self(9);
    /// `E`.
    pub const E: Self = Self(10);
    /// `GERBER`.
    pub const GERBER: Self = Self(11);
    /// `USLetter`.
    pub const US_LETTER: Self = Self(12);
    /// `USLegal`.
    pub const US_LEGAL: Self = Self(13);
    /// `USLedger`.
    pub const US_LEDGER: Self = Self(14);
    /// `User`.
    pub const USER: Self = Self(15);

    /// The enumerators in declaration order, with their C++ names.
    pub const ENUMERATORS: [(&'static str, Self); 16] = [
        ("A5", Self::A5),
        ("A4", Self::A4),
        ("A3", Self::A3),
        ("A2", Self::A2),
        ("A1", Self::A1),
        ("A0", Self::A0),
        ("A", Self::A),
        ("B", Self::B),
        ("C", Self::C),
        ("D", Self::D),
        ("E", Self::E),
        ("GERBER", Self::GERBER),
        ("USLetter", Self::US_LETTER),
        ("USLegal", Self::US_LEGAL),
        ("USLedger", Self::US_LEDGER),
        ("User", Self::USER),
    ];
}

/// wxWidgets 3.2's `enum wxPaperSize`, a host type `PAGE_INFO` stores. It is an unscoped
/// enumeration without a fixed underlying type whose 119 enumerators take the implicit values
/// 0 to 118, so its values are those of the smallest bit-field holding them: 0 to 127.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WxPaperSize(u8);

impl WxPaperSize {
    /// `wxPAPER_NONE`.
    pub const NONE: Self = Self(0);
    /// The largest value of the enumeration's range.
    pub const MAX_VALUE: u8 = 127;

    /// The value with this underlying integer, if it is in the enumeration's range.
    pub fn from_underlying(value: i64) -> Option<Self> {
        u8::try_from(value)
            .ok()
            .filter(|v| *v <= Self::MAX_VALUE)
            .map(Self)
    }

    /// The underlying integer.
    pub const fn underlying(self) -> u8 {
        self.0
    }
}

/// wxWidgets' `enum wxPrintOrientation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WxPrintOrientation {
    /// `wxPORTRAIT = 1`.
    Portrait = 1,
    /// `wxLANDSCAPE`.
    Landscape = 2,
}

/// The values of `PAGE_INFO`'s private members, from which [`PageInfo::from_members`] builds a
/// fixture.
#[derive(Debug, PartialEq)]
pub struct PageInfoMembers {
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

/// `class PAGE_INFO`: the size and orientation of a paper page, in mils.
#[derive(Debug, PartialEq)]
pub struct PageInfo {
    m: PageInfoMembers,
}

/// `PAGE_INFO::s_user_width` and `PAGE_INFO::s_user_height`: the custom page size, in mils, for
/// the next page made with type `User`. `page_info.cpp` defines and initialises them, so the
/// process's initial values come from [`PageInfoStatics::new`], which defers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageInfoStatics {
    /// `s_user_width`.
    pub user_width: f64,
    /// `s_user_height`.
    pub user_height: f64,
}

impl PageInfoStatics {
    /// The statics as a process starts with them.
    pub fn new() -> Result<Self> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::s_user_width, s_user_height
        Err(Error::Unported {
            upstream: "PAGE_INFO::s_user_width",
            unit: PAGE_INFO_CPP_UNIT,
        })
    }

    /// The statics with the given values: a fixture for state set by earlier calls.
    pub const fn from_members(user_width: f64, user_height: f64) -> Self {
        Self {
            user_width,
            user_height,
        }
    }

    /// `static double GetCustomWidthMils()`: `s_user_width`.
    pub const fn get_custom_width_mils(&self) -> f64 {
        self.user_width
    }

    /// `static double GetCustomHeightMils()`: `s_user_height`.
    pub const fn get_custom_height_mils(&self) -> f64 {
        self.user_height
    }

    /// `static void SetCustomWidthMils( double aWidthInMils )`.
    pub fn set_custom_width_mils(&mut self, _width_in_mils: f64) -> Result<()> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::SetCustomWidthMils
        Err(unported("PAGE_INFO::SetCustomWidthMils"))
    }

    /// `static void SetCustomHeightMils( double aHeightInMils )`.
    pub fn set_custom_height_mils(&mut self, _height_in_mils: f64) -> Result<()> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::SetCustomHeightMils
        Err(unported("PAGE_INFO::SetCustomHeightMils"))
    }
}

/// The quiet-bit mask of an IEEE double.
const QUIET_BIT: u64 = 0x0008_0000_0000_0000;

/// `aMils * 25.4 / 1000` as GCC 13.3 compiles it for x86-64 SSE2 (`mulsd`, then `divsd`, each
/// by a finite non-zero constant). Neither operation can create a NaN from a non-NaN operand,
/// and a NaN operand comes out with its sign and payload and the quiet bit set. WebAssembly
/// does not fix NaN payloads, so a NaN is produced from the operand's bits rather than by the
/// arithmetic.
fn mils_to_mm(mils: f64) -> f64 {
    if mils.is_nan() {
        f64::from_bits(mils.to_bits() | QUIET_BIT)
    } else {
        mils * 25.4 / 1000.0
    }
}

fn unported(upstream: &'static str) -> Error {
    Error::Unported {
        upstream,
        unit: PAGE_INFO_CPP_UNIT,
    }
}

impl PageInfo {
    /// `PAGE_INFO( PAGE_SIZE_TYPE aType = PAGE_SIZE_TYPE::A3, bool IsPortrait = false )`.
    /// It reads `s_user_width` and `s_user_height`; the port of `page_info.cpp` adds the
    /// [`PageInfoStatics`] it needs to this signature.
    pub fn new(_page_type: PageSizeType, _is_portrait: bool) -> Result<Self> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::PAGE_INFO( PAGE_SIZE_TYPE, bool )
        Err(unported("PAGE_INFO::PAGE_INFO(PAGE_SIZE_TYPE, bool)"))
    }

    /// `PAGE_INFO( const VECTOR2D& aSizeMils, const PAGE_SIZE_TYPE& aType, wxPaperSize aPaperId,
    /// const wxString& aDescription = wxEmptyString )`, the protected constructor.
    pub fn with_size(
        _size_mils: Vector2D,
        _page_type: PageSizeType,
        _paper_id: WxPaperSize,
        _description: &WxString,
    ) -> Result<Self> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::PAGE_INFO( const VECTOR2D&, ... )
        Err(unported(
            "PAGE_INFO::PAGE_INFO(const VECTOR2D&, const PAGE_SIZE_TYPE&, wxPaperSize, const wxString&)",
        ))
    }

    /// A page whose private members hold `members`: a fixture for an object the deferred
    /// constructors and setters made, not a constructor.
    pub fn from_members(members: PageInfoMembers) -> Self {
        Self { m: members }
    }

    /// The private members, for observation.
    pub fn members(&self) -> &PageInfoMembers {
        &self.m
    }

    /// `bool SetType( PAGE_SIZE_TYPE aPageSize, bool aIsPortrait = false )`.
    /// Like [`PageInfo::new`], it reads the custom size statics.
    pub fn set_type(&mut self, _page_size: PageSizeType, _is_portrait: bool) -> Result<bool> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::SetType( PAGE_SIZE_TYPE, bool )
        Err(unported("PAGE_INFO::SetType(PAGE_SIZE_TYPE, bool)"))
    }

    /// `bool SetType( const wxString& aPageSize, bool aIsPortrait = false )`.
    pub fn set_type_str(&mut self, _page_size: &WxString, _is_portrait: bool) -> Result<bool> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::SetType( const wxString&, bool )
        Err(unported("PAGE_INFO::SetType(const wxString&, bool)"))
    }

    /// `const PAGE_SIZE_TYPE& GetType() const`: `m_type`.
    pub fn get_type(&self) -> &PageSizeType {
        &self.m.page_type
    }

    /// `wxString GetTypeAsString() const`.
    pub fn get_type_as_string(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::GetTypeAsString
        Err(unported("PAGE_INFO::GetTypeAsString"))
    }

    /// `const wxString& GetPageFormatDescription() const`: `m_description`.
    pub fn get_page_format_description(&self) -> &WxString {
        &self.m.description
    }

    /// `bool IsDefault() const`: `m_type == PAGE_SIZE_TYPE::A3 && !m_portrait`.
    pub fn is_default(&self) -> bool {
        self.m.page_type == PageSizeType::A3 && !self.m.portrait
    }

    /// `bool IsCustom() const`.
    pub fn is_custom(&self) -> Result<bool> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::IsCustom
        Err(unported("PAGE_INFO::IsCustom"))
    }

    /// `void SetPortrait( bool aIsPortrait )`.
    pub fn set_portrait(&mut self, _is_portrait: bool) -> Result<()> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::SetPortrait
        Err(unported("PAGE_INFO::SetPortrait"))
    }

    /// `bool IsPortrait() const`: `m_portrait`.
    pub fn is_portrait(&self) -> bool {
        self.m.portrait
    }

    /// `wxPrintOrientation GetWxOrientation() const`:
    /// `IsPortrait() ? wxPORTRAIT : wxLANDSCAPE`.
    pub fn get_wx_orientation(&self) -> WxPrintOrientation {
        if self.is_portrait() {
            WxPrintOrientation::Portrait
        } else {
            WxPrintOrientation::Landscape
        }
    }

    /// `wxPaperSize GetPaperId() const`: `m_paper_id`.
    pub fn get_paper_id(&self) -> WxPaperSize {
        self.m.paper_id
    }

    /// `void SetWidthMM( double aWidthInMM )`: `SetWidthMils( aWidthInMM * 1000 / 25.4 )`. The
    /// argument is evaluated, then the deferred `SetWidthMils` is called.
    pub fn set_width_mm(&mut self, width_in_mm: f64) -> Result<()> {
        let width_in_mils = width_in_mm * 1000.0 / 25.4;
        self.set_width_mils(width_in_mils)
    }

    /// `void SetWidthMils( double aWidthInMils )`.
    pub fn set_width_mils(&mut self, _width_in_mils: f64) -> Result<()> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::SetWidthMils
        Err(unported("PAGE_INFO::SetWidthMils"))
    }

    /// `double GetWidthMils() const`: `m_size.x`.
    pub fn get_width_mils(&self) -> f64 {
        self.m.size.x
    }

    /// `double GetWidthMM() const`: `m_size.x * 25.4 / 1000`.
    pub fn get_width_mm(&self) -> f64 {
        mils_to_mm(self.m.size.x)
    }

    /// `void SetHeightMM( double aHeightInMM )`: `SetHeightMils( aHeightInMM * 1000 / 25.4 )`.
    pub fn set_height_mm(&mut self, height_in_mm: f64) -> Result<()> {
        let height_in_mils = height_in_mm * 1000.0 / 25.4;
        self.set_height_mils(height_in_mils)
    }

    /// `void SetHeightMils( double aHeightInMils )`.
    pub fn set_height_mils(&mut self, _height_in_mils: f64) -> Result<()> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::SetHeightMils
        Err(unported("PAGE_INFO::SetHeightMils"))
    }

    /// `double GetHeightMils() const`: `m_size.y`.
    pub fn get_height_mils(&self) -> f64 {
        self.m.size.y
    }

    /// `double GetHeightMM() const`: `m_size.y * 25.4 / 1000`.
    pub fn get_height_mm(&self) -> f64 {
        mils_to_mm(self.m.size.y)
    }

    /// `const VECTOR2D& GetSizeMils() const`: `m_size`.
    pub fn get_size_mils(&self) -> &Vector2D {
        &self.m.size
    }

    /// `int GetWidthIU( double aIUScale ) const`: `aIUScale * GetWidthMils()` converted to the
    /// `int` return type, refused where that conversion is undefined.
    pub fn get_width_iu(&self, iu_scale: f64) -> Result<i32> {
        double_to_int(iu_scale * self.get_width_mils())
    }

    /// `int GetHeightIU( double aIUScale ) const`.
    pub fn get_height_iu(&self, iu_scale: f64) -> Result<i32> {
        double_to_int(iu_scale * self.get_height_mils())
    }

    /// `const VECTOR2D GetSizeIU( double aIUScale ) const`:
    /// `VECTOR2D( GetWidthIU( aIUScale ), GetHeightIU( aIUScale ) )`. Both calls are free of
    /// side effects, so their unspecified evaluation order is unobservable: the result is
    /// refused if either conversion is undefined.
    pub fn get_size_iu(&self, iu_scale: f64) -> Result<Vector2D> {
        let width = self.get_width_iu(iu_scale)?;
        let height = self.get_height_iu(iu_scale)?;
        Ok(Vector2D::new(f64::from(width), f64::from(height)))
    }

    /// `void Format( OUTPUTFORMATTER* aFormatter ) const`. The formatter is a host object.
    pub fn format(&self) -> Result<()> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::Format
        Err(unported("PAGE_INFO::Format"))
    }

    /// `static const std::vector<PAGE_INFO>& GetPageFormatsList()`.
    pub fn get_page_formats_list() -> Result<&'static [PageInfo]> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::GetPageFormatsList
        Err(unported("PAGE_INFO::GetPageFormatsList"))
    }

    /// `void updatePortrait()`, the protected helper.
    pub fn update_portrait(&mut self) -> Result<()> {
        // UNPORTED(common.application.ui.p029): PAGE_INFO::updatePortrait
        Err(unported("PAGE_INFO::updatePortrait"))
    }
}
