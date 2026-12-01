// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gr_basic.h`: the `GR_DRAWMODE` compositing modes with their inline operators,
//! `GRLineStypeType`, and the `GR*` device-context drawing functions, which are defined in
//! `common/gr_basic.cpp` ([`GR_BASIC_UNIT`]).
//!
//! The functions are the required methods of [`GrBasicApi`]; the header's default arguments
//! are its provided methods, which pass the defaults on. The production implementation
//! [`GrBasic`] defers every function.

use kicad_gal::Color4D;
use kicad_math::Vector2I;

use crate::{unported, unscoped_enum, Result, GR_BASIC_UNIT};

/// `enum GR_DRAWMODE : unsigned int`: a fixed underlying type, so every `unsigned int` is a
/// value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GrDrawMode(u32);

impl GrDrawMode {
    /// `GR_OR`.
    pub const GR_OR: Self = Self(0x0100_0000);
    /// `GR_XOR`.
    pub const GR_XOR: Self = Self(0x0200_0000);
    /// `GR_AND`.
    pub const GR_AND: Self = Self(0x0400_0000);
    /// `GR_NXOR`.
    pub const GR_NXOR: Self = Self(0x0800_0000);
    /// `GR_INVERT`.
    pub const GR_INVERT: Self = Self(0x1000_0000);
    /// `GR_ALLOW_HIGHCONTRAST`.
    pub const GR_ALLOW_HIGHCONTRAST: Self = Self(0x2000_0000);
    /// `GR_COPY`.
    pub const GR_COPY: Self = Self(0x4000_0000);
    /// `GR_HIGHLIGHT`.
    pub const GR_HIGHLIGHT: Self = Self(0x8000_0000);

    /// The enumerators in declaration order, with their names.
    pub const NAMED: &'static [(&'static str, Self)] = &[
        ("GR_OR", Self::GR_OR),
        ("GR_XOR", Self::GR_XOR),
        ("GR_AND", Self::GR_AND),
        ("GR_NXOR", Self::GR_NXOR),
        ("GR_INVERT", Self::GR_INVERT),
        ("GR_ALLOW_HIGHCONTRAST", Self::GR_ALLOW_HIGHCONTRAST),
        ("GR_COPY", Self::GR_COPY),
        ("GR_HIGHLIGHT", Self::GR_HIGHLIGHT),
    ];

    /// `static_cast<GR_DRAWMODE>( aValue )` of an `unsigned int`.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// The underlying `unsigned int`.
    pub const fn value(self) -> u32 {
        self.0
    }

    /// `int( a )`: the conversion to `int` of the underlying `unsigned int`, modulo 2^32.
    const fn as_int(self) -> i32 {
        self.0 as i32
    }

    /// `static_cast<GR_DRAWMODE>( v )` of an `int`: the conversion to the underlying
    /// `unsigned int`, modulo 2^32.
    const fn from_int(value: i32) -> Self {
        Self(value as u32)
    }

    /// `operator~( const GR_DRAWMODE& a )`: `static_cast<GR_DRAWMODE>( ~int( a ) )`.
    #[allow(clippy::should_implement_trait)]
    pub const fn not(self) -> Self {
        Self::from_int(!self.as_int())
    }

    /// `operator|( a, b )`: `static_cast<GR_DRAWMODE>( int( a ) | int( b ) )`.
    pub const fn or(self, b: Self) -> Self {
        Self::from_int(self.as_int() | b.as_int())
    }

    /// `operator&( a, b )`: `static_cast<GR_DRAWMODE>( int( a ) & int( b ) )`.
    pub const fn and(self, b: Self) -> Self {
        Self::from_int(self.as_int() & b.as_int())
    }
}

unscoped_enum! {
    /// `GRLineStypeType` (an unnamed unscoped enumeration without a fixed underlying type):
    /// the enumerators span 0..=3, which are its values.
    GrLineStypeType(0, 3) {
        GR_SOLID_LINE = 0,
        GR_DOTTED_LINE = 1,
        GR_DASHED_LINE = 3,
    }
}

/// A `wxDC*` handed to the drawing functions (`None` is the null pointer). The drawing
/// context is the host's; the port only passes its identity on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WxDcId(pub u64);

/// wxWidgets 3.2's `wxPenStyle` (`wx/defs.h`), an unscoped enumeration whose enumerators span
/// -1..=116, so its values are -128..=127.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WxPenStyle(i32);

impl WxPenStyle {
    /// `wxPENSTYLE_SOLID` (`wxSOLID`, 100).
    pub const SOLID: Self = Self(100);
    /// The smallest value of the enumeration.
    pub const MIN: i32 = -128;
    /// The largest value of the enumeration.
    pub const MAX: i32 = 127;

    /// `static_cast<wxPenStyle>( aValue )`, refused outside the enumeration's values.
    pub fn try_new(value: i32) -> Result<Self> {
        if (Self::MIN..=Self::MAX).contains(&value) {
            Ok(Self(value))
        } else {
            Err(crate::Error::Undefined {
                operation: "static_cast<wxPenStyle>",
            })
        }
    }

    /// The value as an `int`.
    pub const fn value(self) -> i32 {
        self.0
    }
}

/// `GRSetColorPen`'s default `width`.
pub const GR_SET_COLOR_PEN_DEFAULT_WIDTH: i32 = 1;
/// The default `wxPenStyle` of `GRSetColorPen` and both `GRLine`s.
pub const GR_DEFAULT_PEN_STYLE: WxPenStyle = WxPenStyle::SOLID;
/// `GRSetBrush`'s default `fill`.
pub const GR_SET_BRUSH_DEFAULT_FILL: bool = false;

/// The functions `gr_basic.h` declares (defined in `common/gr_basic.cpp`), with the header's
/// default arguments as provided methods.
pub trait GrBasicApi {
    /// `GRResetPenAndBrush( wxDC* DC )`.
    fn gr_reset_pen_and_brush(&mut self, dc: Option<WxDcId>) -> Result<()>;
    /// `GRSetColorPen( wxDC* DC, const COLOR4D& Color, int width, wxPenStyle stype )`.
    fn gr_set_color_pen(
        &mut self,
        dc: Option<WxDcId>,
        color: &Color4D,
        width: i32,
        stype: WxPenStyle,
    ) -> Result<()>;
    /// `GRSetBrush( wxDC* DC, const COLOR4D& Color, bool fill )`.
    fn gr_set_brush(&mut self, dc: Option<WxDcId>, color: &Color4D, fill: bool) -> Result<()>;
    /// `GRForceBlackPen( bool flagforce )`.
    fn gr_force_black_pen(&mut self, flagforce: bool) -> Result<()>;
    /// `GetGRForceBlackPenState()`.
    fn get_gr_force_black_pen_state(&mut self) -> Result<bool>;
    /// `GRLine( wxDC*, const VECTOR2I& aStart, const VECTOR2I& aEnd, int aWidth,
    /// const COLOR4D& aColor, wxPenStyle aStyle )`.
    fn gr_line(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        width: i32,
        color: &Color4D,
        style: WxPenStyle,
    ) -> Result<()>;
    /// `GRLine( wxDC*, int x1, int y1, int x2, int y2, int width, const COLOR4D& Color,
    /// wxPenStyle aStyle )`.
    #[allow(clippy::too_many_arguments)]
    fn gr_line_xy(
        &mut self,
        dc: Option<WxDcId>,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        width: i32,
        color: &Color4D,
        style: WxPenStyle,
    ) -> Result<()>;
    /// `GRMoveTo( int x, int y )`.
    fn gr_move_to(&mut self, x: i32, y: i32) -> Result<()>;
    /// `GRLineTo( wxDC*, int x, int y, int width, const COLOR4D& Color )`.
    fn gr_line_to(
        &mut self,
        dc: Option<WxDcId>,
        x: i32,
        y: i32,
        width: i32,
        color: &Color4D,
    ) -> Result<()>;
    /// `GRPoly( wxDC*, int n, const VECTOR2I* Points, bool Fill, int width,
    /// const COLOR4D& Color, const COLOR4D& BgColor )` (`points` holds the `n` points).
    #[allow(clippy::too_many_arguments)]
    fn gr_poly(
        &mut self,
        dc: Option<WxDcId>,
        points: &[Vector2I],
        fill: bool,
        width: i32,
        color: &Color4D,
        bg_color: &Color4D,
    ) -> Result<()>;
    /// `GRClosedPoly( wxDC*, int aPointCount, const VECTOR2I* aPoints, bool doFill,
    /// const COLOR4D& aColor )`.
    fn gr_closed_poly(
        &mut self,
        dc: Option<WxDcId>,
        points: &[Vector2I],
        do_fill: bool,
        color: &Color4D,
    ) -> Result<()>;
    /// `GRFilledCircle( wxDC*, const VECTOR2I& aPos, int aRadius, int aWidth,
    /// const COLOR4D& aStrokeColor, const COLOR4D& aFillColor )`.
    fn gr_filled_circle(
        &mut self,
        dc: Option<WxDcId>,
        pos: Vector2I,
        radius: i32,
        width: i32,
        stroke_color: &Color4D,
        fill_color: &Color4D,
    ) -> Result<()>;
    /// `GRCircle( wxDC*, const VECTOR2I& aPos, int aRadius, int aWidth,
    /// const COLOR4D& aColor )`.
    fn gr_circle(
        &mut self,
        dc: Option<WxDcId>,
        pos: Vector2I,
        radius: i32,
        width: i32,
        color: &Color4D,
    ) -> Result<()>;
    /// `GRArc( wxDC*, const VECTOR2I& aStart, const VECTOR2I& aEnd, const VECTOR2I& aCenter,
    /// int aWidth, const COLOR4D& aColor )`.
    fn gr_arc(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        center: Vector2I,
        width: i32,
        color: &Color4D,
    ) -> Result<()>;
    /// `GRFilledArc( wxDC*, const VECTOR2I& aStart, const VECTOR2I& aEnd,
    /// const VECTOR2I& aCenter, int width, const COLOR4D& Color, const COLOR4D& BgColor )`.
    #[allow(clippy::too_many_arguments)]
    fn gr_filled_arc(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        center: Vector2I,
        width: i32,
        color: &Color4D,
        bg_color: &Color4D,
    ) -> Result<()>;
    /// `GRFilledSegment( wxDC*, const VECTOR2I& aStart, const VECTOR2I& aEnd, int aWidth,
    /// const COLOR4D& aColor )`.
    fn gr_filled_segment(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        width: i32,
        color: &Color4D,
    ) -> Result<()>;
    /// `GRCSegm( wxDC*, const VECTOR2I& aStart, const VECTOR2I& aEnd, int aWidth,
    /// const COLOR4D& aColor )`.
    fn gr_csegm(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        width: i32,
        color: &Color4D,
    ) -> Result<()>;
    /// `GRFilledRect( wxDC*, const VECTOR2I& aStart, const VECTOR2I& aEnd, int aWidth,
    /// const COLOR4D& aColor, const COLOR4D& aBgColor )`.
    fn gr_filled_rect(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        width: i32,
        color: &Color4D,
        bg_color: &Color4D,
    ) -> Result<()>;
    /// `GRRect( wxDC*, const VECTOR2I& aStart, const VECTOR2I& aEnd, int aWidth,
    /// const COLOR4D& aColor )`.
    fn gr_rect(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        width: i32,
        color: &Color4D,
    ) -> Result<()>;
    /// `GRSFilledRect( wxDC*, int x1, int y1, int x2, int y2, int width,
    /// const COLOR4D& Color, const COLOR4D& BgColor )`.
    #[allow(clippy::too_many_arguments)]
    fn gr_sfilled_rect(
        &mut self,
        dc: Option<WxDcId>,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        width: i32,
        color: &Color4D,
        bg_color: &Color4D,
    ) -> Result<()>;
    /// Reads `extern GR_DRAWMODE g_XorMode` (defined in `common/gr_basic.cpp`).
    fn g_xor_mode(&self) -> Result<GrDrawMode>;

    /// `GRSetColorPen( DC, Color )`: the default `width = 1` and
    /// `stype = wxPENSTYLE_SOLID`.
    fn gr_set_color_pen_default(&mut self, dc: Option<WxDcId>, color: &Color4D) -> Result<()> {
        self.gr_set_color_pen(
            dc,
            color,
            GR_SET_COLOR_PEN_DEFAULT_WIDTH,
            GR_DEFAULT_PEN_STYLE,
        )
    }

    /// `GRSetColorPen( DC, Color, width )`: the default `stype = wxPENSTYLE_SOLID`.
    fn gr_set_color_pen_width(
        &mut self,
        dc: Option<WxDcId>,
        color: &Color4D,
        width: i32,
    ) -> Result<()> {
        self.gr_set_color_pen(dc, color, width, GR_DEFAULT_PEN_STYLE)
    }

    /// `GRSetBrush( DC, Color )`: the default `fill = false`.
    fn gr_set_brush_default(&mut self, dc: Option<WxDcId>, color: &Color4D) -> Result<()> {
        self.gr_set_brush(dc, color, GR_SET_BRUSH_DEFAULT_FILL)
    }

    /// `GRLine( aDC, aStart, aEnd, aWidth, aColor )`: the default
    /// `aStyle = wxPENSTYLE_SOLID`.
    fn gr_line_default(
        &mut self,
        dc: Option<WxDcId>,
        start: Vector2I,
        end: Vector2I,
        width: i32,
        color: &Color4D,
    ) -> Result<()> {
        self.gr_line(dc, start, end, width, color, GR_DEFAULT_PEN_STYLE)
    }

    /// `GRLine( DC, x1, y1, x2, y2, width, Color )`: the default
    /// `aStyle = wxPENSTYLE_SOLID`.
    #[allow(clippy::too_many_arguments)]
    fn gr_line_xy_default(
        &mut self,
        dc: Option<WxDcId>,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        width: i32,
        color: &Color4D,
    ) -> Result<()> {
        self.gr_line_xy(dc, x1, y1, x2, y2, width, color, GR_DEFAULT_PEN_STYLE)
    }
}

/// The production drawing functions: every body is in `common/gr_basic.cpp`, not yet ported.
#[derive(Clone, Copy, Debug, Default)]
pub struct GrBasic;

impl GrBasicApi for GrBasic {
    fn gr_reset_pen_and_brush(&mut self, _dc: Option<WxDcId>) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRResetPenAndBrush
        unported("GRResetPenAndBrush", GR_BASIC_UNIT)
    }
    fn gr_set_color_pen(
        &mut self,
        _dc: Option<WxDcId>,
        _color: &Color4D,
        _width: i32,
        _stype: WxPenStyle,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRSetColorPen
        unported("GRSetColorPen", GR_BASIC_UNIT)
    }
    fn gr_set_brush(&mut self, _dc: Option<WxDcId>, _color: &Color4D, _fill: bool) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRSetBrush
        unported("GRSetBrush", GR_BASIC_UNIT)
    }
    fn gr_force_black_pen(&mut self, _flagforce: bool) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRForceBlackPen
        unported("GRForceBlackPen", GR_BASIC_UNIT)
    }
    fn get_gr_force_black_pen_state(&mut self) -> Result<bool> {
        // UNPORTED(common.application.ui.p021): GetGRForceBlackPenState
        unported("GetGRForceBlackPenState", GR_BASIC_UNIT)
    }
    fn gr_line(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
        _style: WxPenStyle,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRLine(wxDC*, const VECTOR2I&, const VECTOR2I&, int, const COLOR4D&, wxPenStyle)
        unported(
            "GRLine(wxDC*, const VECTOR2I&, const VECTOR2I&, int, const COLOR4D&, wxPenStyle)",
            GR_BASIC_UNIT,
        )
    }
    fn gr_line_xy(
        &mut self,
        _dc: Option<WxDcId>,
        _x1: i32,
        _y1: i32,
        _x2: i32,
        _y2: i32,
        _width: i32,
        _color: &Color4D,
        _style: WxPenStyle,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRLine(wxDC*, int, int, int, int, int, const COLOR4D&, wxPenStyle)
        unported(
            "GRLine(wxDC*, int, int, int, int, int, const COLOR4D&, wxPenStyle)",
            GR_BASIC_UNIT,
        )
    }
    fn gr_move_to(&mut self, _x: i32, _y: i32) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRMoveTo
        unported("GRMoveTo", GR_BASIC_UNIT)
    }
    fn gr_line_to(
        &mut self,
        _dc: Option<WxDcId>,
        _x: i32,
        _y: i32,
        _width: i32,
        _color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRLineTo
        unported("GRLineTo", GR_BASIC_UNIT)
    }
    fn gr_poly(
        &mut self,
        _dc: Option<WxDcId>,
        _points: &[Vector2I],
        _fill: bool,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRPoly
        unported("GRPoly", GR_BASIC_UNIT)
    }
    fn gr_closed_poly(
        &mut self,
        _dc: Option<WxDcId>,
        _points: &[Vector2I],
        _do_fill: bool,
        _color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRClosedPoly
        unported("GRClosedPoly", GR_BASIC_UNIT)
    }
    fn gr_filled_circle(
        &mut self,
        _dc: Option<WxDcId>,
        _pos: Vector2I,
        _radius: i32,
        _width: i32,
        _stroke_color: &Color4D,
        _fill_color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRFilledCircle
        unported("GRFilledCircle", GR_BASIC_UNIT)
    }
    fn gr_circle(
        &mut self,
        _dc: Option<WxDcId>,
        _pos: Vector2I,
        _radius: i32,
        _width: i32,
        _color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRCircle
        unported("GRCircle", GR_BASIC_UNIT)
    }
    fn gr_arc(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _center: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRArc
        unported("GRArc", GR_BASIC_UNIT)
    }
    fn gr_filled_arc(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _center: Vector2I,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRFilledArc
        unported("GRFilledArc", GR_BASIC_UNIT)
    }
    fn gr_filled_segment(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRFilledSegment
        unported("GRFilledSegment", GR_BASIC_UNIT)
    }
    fn gr_csegm(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRCSegm
        unported("GRCSegm", GR_BASIC_UNIT)
    }
    fn gr_filled_rect(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRFilledRect
        unported("GRFilledRect", GR_BASIC_UNIT)
    }
    fn gr_rect(
        &mut self,
        _dc: Option<WxDcId>,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRRect
        unported("GRRect", GR_BASIC_UNIT)
    }
    fn gr_sfilled_rect(
        &mut self,
        _dc: Option<WxDcId>,
        _x1: i32,
        _y1: i32,
        _x2: i32,
        _y2: i32,
        _width: i32,
        _color: &Color4D,
        _bg_color: &Color4D,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p021): GRSFilledRect
        unported("GRSFilledRect", GR_BASIC_UNIT)
    }
    fn g_xor_mode(&self) -> Result<GrDrawMode> {
        // UNPORTED(common.application.ui.p021): g_XorMode
        unported("g_XorMode", GR_BASIC_UNIT)
    }
}
