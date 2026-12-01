// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/stroke_params.h`: line styles and stroke parameters (unit [`crate::UNIT`]).
//!
//! Ported from the header: `LINE_STYLE`, `WIRE_STYLE`, `LINE_STYLE_DESC`, the three style label
//! macros (through the [`Translate`] boundary) and every inline `STROKE_PARAMS` member (the
//! constructor with its default arguments, the getters and setters, `operator==` and
//! `operator!=`). `lineTypeNames`, `operator<`, `Format`, `GetMsgPanelInfo`,
//! `GetLineStyleToken` and `Stroke` are defined in `common/stroke_params.cpp` and return
//! [`ThinError::Unported`] naming [`STROKE_TEMPLATE_CPP_UNIT`].
//!
//! [`ThinError::Unported`]: crate::ThinError::Unported

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kicad_gal::Color4D;
use kicad_kiplatform::printing::{Msgid, Translate};
use kicad_map_helpers::{WxError, WxString};
use kicad_math::shape::Shape;
use kicad_math::vector::Vector2I;

use crate::deferred::{Bitmaps, EdaIuScale, MsgPanelItem, RenderSettings, UnitsProvider};
use crate::richio::OutputFormatter;
use crate::{unported, ThinResult, STROKE_TEMPLATE_CPP_UNIT};

/// `enum class LINE_STYLE`: dashed line types. The fixed underlying type is `int`, so every
/// `int` is a value, not only the named enumerators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LineStyle(pub i32);

impl LineStyle {
    /// `DEFAULT = -1`.
    pub const DEFAULT: Self = Self(-1);
    /// `SOLID = 0`.
    pub const SOLID: Self = Self(0);
    /// `FIRST_TYPE = SOLID`.
    pub const FIRST_TYPE: Self = Self::SOLID;
    /// `DASH`.
    pub const DASH: Self = Self(1);
    /// `DOT`.
    pub const DOT: Self = Self(2);
    /// `DASHDOT`.
    pub const DASHDOT: Self = Self(3);
    /// `DASHDOTDOT`.
    pub const DASHDOTDOT: Self = Self(4);
    /// `LAST_TYPE = DASHDOTDOT`.
    pub const LAST_TYPE: Self = Self::DASHDOTDOT;
}

/// `struct LINE_STYLE_DESC`.
#[derive(Debug)]
pub struct LineStyleDesc {
    /// `wxString name`.
    pub name: WxString,
    /// `const BITMAPS bitmap`.
    pub bitmap: Bitmaps,
}

/// `enum class WIRE_STYLE`: a cover of `LINE_STYLE` for the properties manager (so that it can
/// have different strings from the normal `LINE_STYLE`). Fixed underlying type `int`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WireStyle(pub i32);

impl WireStyle {
    /// `DEFAULT = -1`.
    pub const DEFAULT: Self = Self(-1);
    /// `SOLID = 0`.
    pub const SOLID: Self = Self(0);
    /// `DASH`.
    pub const DASH: Self = Self(1);
    /// `DOT`.
    pub const DOT: Self = Self(2);
    /// `DASHDOT`.
    pub const DASHDOT: Self = Self(3);
    /// `DASHDOTDOT`.
    pub const DASHDOTDOT: Self = Self(4);
}

/// `extern const std::map<LINE_STYLE, struct LINE_STYLE_DESC> lineTypeNames`: conversion map
/// between `LINE_STYLE` values and style names displayed to the user.
pub fn line_type_names() -> ThinResult<BTreeMap<LineStyle, LineStyleDesc>> {
    // UNPORTED(common.application.ui.p036): lineTypeNames
    unported("lineTypeNames", STROKE_TEMPLATE_CPP_UNIT)
}

/// The message id of `DEFAULT_LINE_STYLE_LABEL`, `_( "Solid" )`.
pub const MSGID_DEFAULT_LINE_STYLE_LABEL: Msgid = Msgid::new("Solid");
/// The message id of `DEFAULT_WIRE_STYLE_LABEL`, `_( "Default" )`.
pub const MSGID_DEFAULT_WIRE_STYLE_LABEL: Msgid = Msgid::new("Default");
/// The message id of `INDETERMINATE_STYLE`, `_( "Leave unchanged" )`.
pub const MSGID_INDETERMINATE_STYLE: Msgid = Msgid::new("Leave unchanged");

/// `#define DEFAULT_LINE_STYLE_LABEL _( "Solid" )`.
pub fn default_line_style_label<T: Translate + ?Sized>(
    translations: &mut T,
) -> Result<WxString, WxError> {
    translations.get_translation(MSGID_DEFAULT_LINE_STYLE_LABEL)
}

/// `#define DEFAULT_WIRE_STYLE_LABEL _( "Default" )`.
pub fn default_wire_style_label<T: Translate + ?Sized>(
    translations: &mut T,
) -> Result<WxString, WxError> {
    translations.get_translation(MSGID_DEFAULT_WIRE_STYLE_LABEL)
}

/// `#define INDETERMINATE_STYLE _( "Leave unchanged" )`.
pub fn indeterminate_style<T: Translate + ?Sized>(
    translations: &mut T,
) -> Result<WxString, WxError> {
    translations.get_translation(MSGID_INDETERMINATE_STYLE)
}

/// `STROKE_PARAMS`: simple container to manage line stroke parameters.
///
/// `Clone` is the implicit copy constructor (the colour's text is shared, as the copied
/// `std::shared_ptr` is). There is no `PartialEq`: `operator==` compares the colours with
/// `COLOR4D`'s out-of-line `operator==` ([`StrokeParams::equals`]).
#[derive(Clone, Debug)]
pub struct StrokeParams {
    /// `int m_width`.
    width: i32,
    /// `LINE_STYLE m_lineStyle`.
    line_style: LineStyle,
    /// `KIGFX::COLOR4D m_color`.
    color: Color4D,
}

impl Default for StrokeParams {
    /// `STROKE_PARAMS()`: every default argument.
    fn default() -> Self {
        Self::new(
            Self::DEFAULT_WIDTH,
            Self::DEFAULT_LINE_STYLE,
            &Color4D::UNSPECIFIED,
        )
    }
}

impl StrokeParams {
    /// The default `aWidth`, `0`.
    pub const DEFAULT_WIDTH: i32 = 0;
    /// The default `aLineStyle`, `LINE_STYLE::DEFAULT`.
    pub const DEFAULT_LINE_STYLE: LineStyle = LineStyle::DEFAULT;

    /// `STROKE_PARAMS( int aWidth = 0, LINE_STYLE aLineStyle = LINE_STYLE::DEFAULT,
    /// const KIGFX::COLOR4D& aColor = KIGFX::COLOR4D::UNSPECIFIED ) : m_width( aWidth ),
    /// m_lineStyle( aLineStyle ), m_color( aColor ) {}` (the colour is copied).
    pub fn new(width: i32, line_style: LineStyle, color: &Color4D) -> Self {
        Self {
            width,
            line_style,
            color: color.clone(),
        }
    }

    /// `int GetWidth() const { return m_width; }`.
    pub fn get_width(&self) -> i32 {
        self.width
    }

    /// `void SetWidth( int aWidth ) { m_width = aWidth; }`.
    pub fn set_width(&mut self, width: i32) {
        self.width = width;
    }

    /// `LINE_STYLE GetLineStyle() const { return m_lineStyle; }`.
    pub fn get_line_style(&self) -> LineStyle {
        self.line_style
    }

    /// `void SetLineStyle( LINE_STYLE aLineStyle ) { m_lineStyle = aLineStyle; }`.
    pub fn set_line_style(&mut self, line_style: LineStyle) {
        self.line_style = line_style;
    }

    /// `KIGFX::COLOR4D GetColor() const { return m_color; }` (a copy).
    pub fn get_color(&self) -> Color4D {
        self.color.clone()
    }

    /// `void SetColor( const KIGFX::COLOR4D& aColor ) { m_color = aColor; }` (copy assignment).
    pub fn set_color(&mut self, color: &Color4D) {
        self.color = color.clone();
    }

    /// The colour member, for reading without a copy.
    pub fn color(&self) -> &Color4D {
        &self.color
    }

    /// `bool operator==( const STROKE_PARAMS& aOther ) const`: the widths, then the line
    /// styles, then the colours (`COLOR4D::operator==`), short-circuiting in that order.
    pub fn equals(&self, other: &Self) -> bool {
        self.width == other.width
            && self.line_style == other.line_style
            && Color4D::equals(&self.color, &other.color)
    }

    /// `bool operator!=( const STROKE_PARAMS& aOther ) const { return !( *this == aOther ); }`.
    pub fn not_equals(&self, other: &Self) -> bool {
        !self.equals(other)
    }

    /// `bool operator<( const STROKE_PARAMS& aOther ) const`.
    pub fn less(&self, other: &Self) -> ThinResult<bool> {
        let _ = other;
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS::operator<
        unported("STROKE_PARAMS::operator<", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void Format( OUTPUTFORMATTER* out, const EDA_IU_SCALE& aIuScale ) const`.
    pub fn format(&self, out: &mut dyn OutputFormatter, iu_scale: &EdaIuScale) -> ThinResult<()> {
        let _ = (out, iu_scale);
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS::Format
        unported("STROKE_PARAMS::Format", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void GetMsgPanelInfo( UNITS_PROVIDER* aUnitsProvider,
    /// std::vector<MSG_PANEL_ITEM>& aList, bool aIncludeStyle = true,
    /// bool aIncludeWidth = true )`.
    pub fn get_msg_panel_info(
        &mut self,
        units_provider: &mut UnitsProvider,
        list: &mut Vec<MsgPanelItem>,
        include_style: bool,
        include_width: bool,
    ) -> ThinResult<()> {
        let _ = (units_provider, list, include_style, include_width);
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS::GetMsgPanelInfo
        unported("STROKE_PARAMS::GetMsgPanelInfo", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `static wxString GetLineStyleToken( LINE_STYLE aStyle )`.
    pub fn get_line_style_token(style: LineStyle) -> ThinResult<WxString> {
        let _ = style;
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS::GetLineStyleToken
        unported("STROKE_PARAMS::GetLineStyleToken", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `static void Stroke( const SHAPE* aShape, LINE_STYLE aLineStyle, int aWidth,
    /// const KIGFX::RENDER_SETTINGS* aRenderSettings,
    /// const std::function<void( const VECTOR2I& a, const VECTOR2I& b )>& aStroker )`.
    pub fn stroke(
        shape: Option<&dyn Shape>,
        line_style: LineStyle,
        width: i32,
        render_settings: Option<&RenderSettings>,
        stroker: &mut dyn FnMut(&Vector2I, &Vector2I),
    ) -> ThinResult<()> {
        let _ = (shape, line_style, width, render_settings, stroker);
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS::Stroke
        unported("STROKE_PARAMS::Stroke", STROKE_TEMPLATE_CPP_UNIT)
    }
}
