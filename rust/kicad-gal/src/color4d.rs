// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/color4d.h`: `EDA_COLOR_T`, `StructColors` and `KIGFX::COLOR4D` with every body
//! the header defines, plus typed deferrals for its out-of-line declarations.
//!
//! # Ported bodies
//!
//! The default and four-component constructors, `Brighten`, `Darken`, `Invert`, `Brightened`,
//! `Darkened`, `Mix`, `WithAlpha`, `Inverted`, `GetBrightness`, the in-class member defaults
//! and `std::hash<KIGFX::COLOR4D>` (`hash_val( r, b, g, a )`, through the accepted
//! `kicad_hash::hash_val`). Every `double` operation runs through the crate's private SSE2
//! helpers in the operand order of the bound reference build (see the private `Dst` and `*_SITES`
//! tables), so a NaN result has the reference's sign and payload natively and in wasm.
//!
//! # Assertions
//!
//! Each `wxASSERT( cond )` of these bodies expands (wx 3.2.4, `wxDEBUG_LEVEL` 1) to
//! `if( cond ) {} else if( wxTheAssertHandler && ( wxOnAssert( __FILE__, __LINE__,
//! __WXFUNCTION__, #cond, (const char*) NULL ), wxTrapInAssert ) ) { ... wxTrap(); }`. The
//! assertion handler is a host effect no unit ports. The `*_with` variants take it as
//! `on_assert`, called with the arguments of that `wxOnAssert` call ([`WxAssert`]) for each
//! failed condition in source order: `Ok` continues as the reference does when the handler
//! returns (wx's default handler does, without a `wxApp`), an error stops the body there with the
//! receiver unchanged by the statements that follow. A host without a handler (no `wxOnAssert`
//! call) is a callee that returns `Ok` without effect. The production callee is
//! [`deferred_assert`]. Every condition is `x >= 0.0 && x <= 1.0`, false for a NaN.
//!
//! # Deferrals
//!
//! The members declared here but defined in `common/gal/color4d.cpp` (unit
//! [`COLOR4D_SOURCE_UNIT`]) return [`GalError::Unported`] naming that unit and their C++
//! symbol: the `EDA_COLOR_T` and string/`wxColour` constructors, `FromCSSRGBA`,
//! `SetFromWxString`, `ToCSSString`, `SetFromHexString`, `ToHexString`, `ToColour`,
//! `LegacyMix`, `ToHSL`, `FromHSL`, `Saturate`, `Desaturate`, `ToHSV`, `FromHSV`, `Distance`,
//! `Compare`, `RelativeLuminance`, `ContrastRatio`, `FindNearestLegacyColor`, the static
//! `UNSPECIFIED`, `WHITE`, `BLACK` and `CLEAR`, `operator==`, `operator!=`, `operator<`,
//! `operator<<`, `to_json`, `from_json` and `colorRefs()`. A `wxColour`, an `std::ostream` and an
//! `nlohmann::json` are host values, as the accepted kiplatform UI host models `wxColour`
//! (an associated `Colour` type): these deferrals are generic over the host's type.

use alloc::rc::Rc;

use kicad_hash::{hash_val, StdHash};
use kicad_map_helpers::wx_string::WxString;

use crate::sse2;

/// This unit.
pub const UNIT: &str = "include.gal.application.ui.p001";

/// The unit owning `common/gal/color4d.cpp`, where the out-of-line members are defined.
pub const COLOR4D_SOURCE_UNIT: &str = "common.gal.application.ui.p001";

/// The upstream symbol of the host assertion effect of `wxASSERT`.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// Why a body did not complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GalError {
    /// The body reached a callee no accepted unit implements.
    Unported {
        /// The C++ symbol.
        upstream: &'static str,
        /// The unit that owns it.
        unit: &'static str,
    },
}

/// The result of a COLOR4D body.
pub type GalResult<T> = Result<T, GalError>;

fn unported<T>(upstream: &'static str) -> GalResult<T> {
    Err(GalError::Unported {
        upstream,
        unit: COLOR4D_SOURCE_UNIT,
    })
}

// ---------------------------------------------------------------------------------------------
// EDA_COLOR_T and StructColors.

/// `EDA_COLOR_T`, the legacy colour enumeration (an unscoped enumeration without a fixed
/// underlying type; GCC gives it `int`). Besides the palette indices it holds
/// `HIGHLIGHT_FLAG` and `MASKCOLOR`, and callers combine them with an index.
///
/// The value of the enumeration is private: [`EdaColor::from_underlying`] accepts exactly the
/// values of the C++ type, those of the smallest two's-complement bit-field holding every
/// enumerator (-1 to 2^19, so 21 bits: [`EdaColor::MIN_VALUE`] to [`EdaColor::MAX_VALUE`],
/// [dcl.enum]/8). Converting any other `int` to `EDA_COLOR_T` is undefined ([expr.static.cast]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdaColor(i32);

impl EdaColor {
    pub const UNSPECIFIED_COLOR: Self = Self(-1);
    pub const BLACK: Self = Self(0);
    pub const DARKDARKGRAY: Self = Self(1);
    pub const DARKGRAY: Self = Self(2);
    pub const LIGHTGRAY: Self = Self(3);
    pub const WHITE: Self = Self(4);
    pub const LIGHTYELLOW: Self = Self(5);
    pub const DARKBLUE: Self = Self(6);
    pub const DARKGREEN: Self = Self(7);
    pub const DARKCYAN: Self = Self(8);
    pub const DARKRED: Self = Self(9);
    pub const DARKMAGENTA: Self = Self(10);
    pub const DARKBROWN: Self = Self(11);
    pub const BLUE: Self = Self(12);
    pub const GREEN: Self = Self(13);
    pub const CYAN: Self = Self(14);
    pub const RED: Self = Self(15);
    pub const MAGENTA: Self = Self(16);
    pub const BROWN: Self = Self(17);
    pub const LIGHTBLUE: Self = Self(18);
    pub const LIGHTGREEN: Self = Self(19);
    pub const LIGHTCYAN: Self = Self(20);
    pub const LIGHTRED: Self = Self(21);
    pub const LIGHTMAGENTA: Self = Self(22);
    pub const YELLOW: Self = Self(23);
    pub const PUREBLUE: Self = Self(24);
    pub const PUREGREEN: Self = Self(25);
    pub const PURECYAN: Self = Self(26);
    pub const PURERED: Self = Self(27);
    pub const PUREMAGENTA: Self = Self(28);
    pub const PUREYELLOW: Self = Self(29);
    pub const LIGHTERORANGE: Self = Self(30);
    pub const DARKORANGE: Self = Self(31);
    pub const ORANGE: Self = Self(32);
    pub const LIGHTORANGE: Self = Self(33);
    pub const PUREORANGE: Self = Self(34);
    /// Number of colors.
    pub const NBCOLORS: Self = Self(35);
    pub const HIGHLIGHT_FLAG: Self = Self(1 << 19);
    /// Mask for color index into `colorRefs()[]`.
    pub const MASKCOLOR: Self = Self(31);

    /// The least value of the enumeration, -2^20.
    pub const MIN_VALUE: i32 = -(1 << 20);
    /// The greatest value of the enumeration, 2^20 - 1.
    pub const MAX_VALUE: i32 = (1 << 20) - 1;

    /// `static_cast<EDA_COLOR_T>( aValue )`: `None` where that is undefined.
    pub const fn from_underlying(value: i32) -> Option<Self> {
        if value >= Self::MIN_VALUE && value <= Self::MAX_VALUE {
            Some(Self(value))
        } else {
            None
        }
    }

    /// The `int` value.
    pub const fn underlying(self) -> i32 {
        self.0
    }
}

/// Every `EDA_COLOR_T` enumerator in declaration order.
pub const EDA_COLORS: [(&str, EdaColor); 39] = [
    ("UNSPECIFIED_COLOR", EdaColor::UNSPECIFIED_COLOR),
    ("BLACK", EdaColor::BLACK),
    ("DARKDARKGRAY", EdaColor::DARKDARKGRAY),
    ("DARKGRAY", EdaColor::DARKGRAY),
    ("LIGHTGRAY", EdaColor::LIGHTGRAY),
    ("WHITE", EdaColor::WHITE),
    ("LIGHTYELLOW", EdaColor::LIGHTYELLOW),
    ("DARKBLUE", EdaColor::DARKBLUE),
    ("DARKGREEN", EdaColor::DARKGREEN),
    ("DARKCYAN", EdaColor::DARKCYAN),
    ("DARKRED", EdaColor::DARKRED),
    ("DARKMAGENTA", EdaColor::DARKMAGENTA),
    ("DARKBROWN", EdaColor::DARKBROWN),
    ("BLUE", EdaColor::BLUE),
    ("GREEN", EdaColor::GREEN),
    ("CYAN", EdaColor::CYAN),
    ("RED", EdaColor::RED),
    ("MAGENTA", EdaColor::MAGENTA),
    ("BROWN", EdaColor::BROWN),
    ("LIGHTBLUE", EdaColor::LIGHTBLUE),
    ("LIGHTGREEN", EdaColor::LIGHTGREEN),
    ("LIGHTCYAN", EdaColor::LIGHTCYAN),
    ("LIGHTRED", EdaColor::LIGHTRED),
    ("LIGHTMAGENTA", EdaColor::LIGHTMAGENTA),
    ("YELLOW", EdaColor::YELLOW),
    ("PUREBLUE", EdaColor::PUREBLUE),
    ("PUREGREEN", EdaColor::PUREGREEN),
    ("PURECYAN", EdaColor::PURECYAN),
    ("PURERED", EdaColor::PURERED),
    ("PUREMAGENTA", EdaColor::PUREMAGENTA),
    ("PUREYELLOW", EdaColor::PUREYELLOW),
    ("LIGHTERORANGE", EdaColor::LIGHTERORANGE),
    ("DARKORANGE", EdaColor::DARKORANGE),
    ("ORANGE", EdaColor::ORANGE),
    ("LIGHTORANGE", EdaColor::LIGHTORANGE),
    ("PUREORANGE", EdaColor::PUREORANGE),
    ("NBCOLORS", EdaColor::NBCOLORS),
    ("HIGHLIGHT_FLAG", EdaColor::HIGHLIGHT_FLAG),
    ("MASKCOLOR", EdaColor::MASKCOLOR),
];

/// `StructColors`, one entry of the legacy colour table. The only instances are the static
/// table `colorRefs()` returns, whose `std::string` names are compile-time literals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructColors {
    pub m_blue: u8,
    pub m_green: u8,
    pub m_red: u8,
    pub m_numcolor: EdaColor,
    pub m_color_name: &'static str,
    pub m_light_color: EdaColor,
}

/// `const StructColors* colorRefs()`: the global list of legacy colours. Deferred.
pub fn color_refs() -> GalResult<&'static [StructColors]> {
    // UNPORTED(common.gal.application.ui.p001): colorRefs
    unported("colorRefs")
}

// ---------------------------------------------------------------------------------------------
// wxASSERT.

/// The arguments of one `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, #cond, msg )` call a
/// failed `wxASSERT( cond )` in this header makes. `__FILE__` is the compiler's spelling of the
/// header path and is left to the host; `msg` is the macro's `(const char*) NULL`, which
/// `wxOnAssert` passes on as an empty `wxString`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxAssert {
    /// `__LINE__` in the pinned `include/gal/color4d.h`.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`: the unqualified member name).
    pub function: &'static str,
    /// `#cond`.
    pub condition: &'static str,
    /// The message.
    pub message: &'static str,
}

const fn site(line: u32, function: &'static str, condition: &'static str) -> WxAssert {
    WxAssert {
        line,
        function,
        condition,
        message: "",
    }
}

/// `wxASSERT( r >= 0.0 && r <= 1.0 )` in `COLOR4D( double, double, double, double )`.
pub const ASSERT_CTOR_RED: WxAssert = site(124, "COLOR4D", "r >= 0.0 && r <= 1.0");
/// `wxASSERT( g >= 0.0 && g <= 1.0 )` in the four-component constructor.
pub const ASSERT_CTOR_GREEN: WxAssert = site(125, "COLOR4D", "g >= 0.0 && g <= 1.0");
/// `wxASSERT( b >= 0.0 && b <= 1.0 )` in the four-component constructor.
pub const ASSERT_CTOR_BLUE: WxAssert = site(126, "COLOR4D", "b >= 0.0 && b <= 1.0");
/// `wxASSERT( a >= 0.0 && a <= 1.0 )` in the four-component constructor.
pub const ASSERT_CTOR_ALPHA: WxAssert = site(127, "COLOR4D", "a >= 0.0 && a <= 1.0");
/// `wxASSERT( aFactor >= 0.0 && aFactor <= 1.0 )` in `Brighten`.
pub const ASSERT_BRIGHTEN: WxAssert = site(208, "Brighten", FACTOR_CONDITION);
/// `wxASSERT( aFactor >= 0.0 && aFactor <= 1.0 )` in `Darken`.
pub const ASSERT_DARKEN: WxAssert = site(225, "Darken", FACTOR_CONDITION);
/// `wxASSERT( aFactor >= 0.0 && aFactor <= 1.0 )` in `Brightened`.
pub const ASSERT_BRIGHTENED: WxAssert = site(267, "Brightened", FACTOR_CONDITION);
/// `wxASSERT( aFactor >= 0.0 && aFactor <= 1.0 )` in `Darkened`.
pub const ASSERT_DARKENED: WxAssert = site(281, "Darkened", FACTOR_CONDITION);
/// `wxASSERT( aFactor >= 0.0 && aFactor <= 1.0 )` in `Mix`.
pub const ASSERT_MIX: WxAssert = site(295, "Mix", FACTOR_CONDITION);
/// `wxASSERT( aAlpha >= 0.0 && aAlpha <= 1.0 )` in `WithAlpha`.
pub const ASSERT_WITH_ALPHA: WxAssert = site(311, "WithAlpha", "aAlpha >= 0.0 && aAlpha <= 1.0");

const FACTOR_CONDITION: &str = "aFactor >= 0.0 && aFactor <= 1.0";

/// The host's `wxOnAssert`: `Ok` when it returns (and did not request `wxTrap()`), an error to
/// stop the body there.
pub type OnAssert<'a> = dyn FnMut(&WxAssert) -> GalResult<()> + 'a;

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the call is
/// reached from this unit's own bodies, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> GalResult<()> {
    // UNPORTED(include.gal.application.ui.p001): wxOnAssert
    Err(GalError::Unported {
        upstream: WX_ON_ASSERT,
        unit: UNIT,
    })
}

/// `x >= 0.0 && x <= 1.0`, the condition of every assertion here (false for a NaN).
fn in_unit_range(x: f64) -> bool {
    (0.0..=1.0).contains(&x)
}

/// `wxASSERT( cond )`: calls the host when `holds` is false.
fn wx_assert(holds: bool, at: &WxAssert, on_assert: &mut OnAssert<'_>) -> GalResult<()> {
    if holds {
        Ok(())
    } else {
        on_assert(at)
    }
}

// ---------------------------------------------------------------------------------------------
// Compiled operand order.

/// Which C++ operand of a commutative `+` or `*` is the destination (first) operand of the
/// SSE2 instruction the reference build executes. It decides which NaN survives when both
/// operands are NaN, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dst {
    /// The left C++ operand.
    Left,
    /// The right C++ operand.
    Right,
}

fn mul(order: Dst, left: f64, right: f64) -> f64 {
    match order {
        Dst::Left => sse2::mul(left, right),
        Dst::Right => sse2::mul(right, left),
    }
}

fn add(order: Dst, left: f64, right: f64) -> f64 {
    match order {
        Dst::Left => sse2::add(left, right),
        Dst::Right => sse2::add(right, left),
    }
}

/// `x * ( 1.0 - aFactor ) + aFactor` (`Brighten`, `Brightened`): the order of the `*` and the
/// `+`. `1.0 - aFactor` is a `subsd` with `1.0` as destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BrightenSite {
    pub(crate) mul: Dst,
    pub(crate) add: Dst,
}

/// `aColor.x * ( 1.0 - aFactor ) + x * aFactor` (`Mix`): both products and the sum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MixSite {
    pub(crate) keep: Dst,
    pub(crate) mix: Dst,
    pub(crate) add: Dst,
}

/// The bound orders, from the disassembly of the reference adapter object (each body in its
/// own `noipa` function of `port/oracle/shims/color4d_p001.cpp`, GCC 13.3 `-O3
/// -ffp-contract=off`, object sha256 `25f65706...`); see `rust/kicad-gal-shim/AUDIT.md`. Each
/// table is indexed r, g, b; r and g share one packed instruction (`mulpd`/`addpd`), b is scalar.
///
/// `Brighten`: `mulsd 0x10(%rbx),%xmm1` and `mulpd %xmm4,%xmm2` have `1.0 - aFactor` as
/// destination, then `addsd %xmm0,%xmm1` and `addpd %xmm3,%xmm2` the products.
pub(crate) const BRIGHTEN_SITES: [BrightenSite; 3] = [BrightenSite {
    mul: Dst::Right,
    add: Dst::Left,
}; 3];
/// `Brightened`: `mulsd %xmm2,%xmm1` and `mulpd %xmm2,%xmm1` have the component as destination;
/// `addpd %xmm3,%xmm1` the r and g products, but `addsd %xmm1,%xmm0` has `aFactor` as
/// destination for b.
pub(crate) const BRIGHTENED_SITES: [BrightenSite; 3] = [
    BrightenSite {
        mul: Dst::Left,
        add: Dst::Left,
    },
    BrightenSite {
        mul: Dst::Left,
        add: Dst::Left,
    },
    BrightenSite {
        mul: Dst::Left,
        add: Dst::Right,
    },
];
/// `x * ( 1.0 - aFactor )` in `Darken`: `mulsd 0x10(%rbx),%xmm1` and `mulpd %xmm2,%xmm0` have
/// `1.0 - aFactor` as destination.
pub(crate) const DARKEN_SITES: [Dst; 3] = [Dst::Right; 3];
/// `Darkened`: `mulsd %xmm1,%xmm4` and `mulpd %xmm1,%xmm0` have the component as destination.
pub(crate) const DARKENED_SITES: [Dst; 3] = [Dst::Left; 3];
/// `Mix`: for r and g, `mulpd %xmm3,%xmm1` has `1.0 - aFactor` as destination, `mulpd
/// %xmm3,%xmm0` this colour's component and `addpd %xmm1,%xmm0` the `x * aFactor` product; for
/// b, `mulsd %xmm1,%xmm2` has `aColor.b`, `mulsd 0x10(%rbp),%xmm0` `aFactor` and `addsd
/// %xmm0,%xmm2` the `aColor.b * ( 1.0 - aFactor )` product as destination.
pub(crate) const MIX_SITES: [MixSite; 3] = [
    MixSite {
        keep: Dst::Right,
        mix: Dst::Left,
        add: Dst::Right,
    },
    MixSite {
        keep: Dst::Right,
        mix: Dst::Left,
        add: Dst::Right,
    },
    MixSite {
        keep: Dst::Left,
        mix: Dst::Right,
        add: Dst::Left,
    },
];
/// `( r * 0.299 + g * 0.587 ) + b * 0.117`: both `addsd %xmm1,%xmm0` have the left sum as
/// destination (a product with a constant has one possible NaN operand, so its order is not
/// observable).
pub(crate) const BRIGHTNESS_SITES: [Dst; 2] = [Dst::Left; 2];

fn brighten_channel(x: f64, keep: f64, factor: f64, site: BrightenSite) -> f64 {
    add(site.add, mul(site.mul, x, keep), factor)
}

// ---------------------------------------------------------------------------------------------
// COLOR4D.

/// `KIGFX::COLOR4D`: red, green, blue and alpha components and the optional text of an evaluated
/// colour (`std::shared_ptr<wxString> m_text`; a copy shares the string, as `Rc` does).
///
/// `Clone` is the implicit copy constructor. There is no `PartialEq`: `operator==` is defined in
/// `color4d.cpp` ([`Color4D::equals`]).
#[derive(Clone, Debug)]
pub struct Color4D {
    /// Red component.
    pub r: f64,
    /// Green component.
    pub g: f64,
    /// Blue component.
    pub b: f64,
    /// Alpha component.
    pub a: f64,
    /// Optional text for evaluated colors.
    pub m_text: Option<Rc<WxString>>,
}

impl Default for Color4D {
    /// `COLOR4D()`, which is also what the in-class member defaults give (`r = g = b = 0.0`,
    /// `a = 1.0`, no text).
    fn default() -> Self {
        Self::new()
    }
}

impl StdHash for Color4D {
    /// `std::hash<KIGFX::COLOR4D>`: `hash_val( aColor.r, aColor.b, aColor.g, aColor.a )`, blue
    /// before green as in the header.
    fn std_hash(&self) -> u64 {
        hash_val(&[&self.r, &self.b, &self.g, &self.a])
    }
}

impl Color4D {
    /// `COLOR4D()`: creates the colour 0, 0, 0 with alpha 1.0.
    pub const fn new() -> Self {
        Self {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
            m_text: None,
        }
    }

    /// `COLOR4D( aRed, aGreen, aBlue, aAlpha )` with the production `wxOnAssert`: defers when a
    /// component is outside `[0.0, 1.0]` or NaN.
    pub fn from_rgba(red: f64, green: f64, blue: f64, alpha: f64) -> GalResult<Self> {
        Self::from_rgba_with(red, green, blue, alpha, &mut deferred_assert)
    }

    /// `COLOR4D( aRed, aGreen, aBlue, aAlpha )`: the members, then the four assertions in order.
    pub fn from_rgba_with(
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
        on_assert: &mut OnAssert<'_>,
    ) -> GalResult<Self> {
        let color = Self {
            r: red,
            g: green,
            b: blue,
            a: alpha,
            m_text: None,
        };
        wx_assert(in_unit_range(color.r), &ASSERT_CTOR_RED, on_assert)?;
        wx_assert(in_unit_range(color.g), &ASSERT_CTOR_GREEN, on_assert)?;
        wx_assert(in_unit_range(color.b), &ASSERT_CTOR_BLUE, on_assert)?;
        wx_assert(in_unit_range(color.a), &ASSERT_CTOR_ALPHA, on_assert)?;
        Ok(color)
    }

    /// `Brighten( aFactor )` with the production `wxOnAssert`.
    pub fn brighten(&mut self, factor: f64) -> GalResult<&mut Self> {
        self.brighten_with(factor, &mut deferred_assert)
    }

    /// `COLOR4D& Brighten( double aFactor )`: `x = x * ( 1.0 - aFactor ) + aFactor` for r, g
    /// and b; returns `*this`.
    pub fn brighten_with(
        &mut self,
        factor: f64,
        on_assert: &mut OnAssert<'_>,
    ) -> GalResult<&mut Self> {
        wx_assert(in_unit_range(factor), &ASSERT_BRIGHTEN, on_assert)?;
        let keep = sse2::sub(1.0, factor);
        let [sr, sg, sb] = BRIGHTEN_SITES;
        self.r = brighten_channel(self.r, keep, factor, sr);
        self.g = brighten_channel(self.g, keep, factor, sg);
        self.b = brighten_channel(self.b, keep, factor, sb);
        Ok(self)
    }

    /// `Darken( aFactor )` with the production `wxOnAssert`.
    pub fn darken(&mut self, factor: f64) -> GalResult<&mut Self> {
        self.darken_with(factor, &mut deferred_assert)
    }

    /// `COLOR4D& Darken( double aFactor )`: `x = x * ( 1.0 - aFactor )` for r, g and b.
    pub fn darken_with(
        &mut self,
        factor: f64,
        on_assert: &mut OnAssert<'_>,
    ) -> GalResult<&mut Self> {
        wx_assert(in_unit_range(factor), &ASSERT_DARKEN, on_assert)?;
        let keep = sse2::sub(1.0, factor);
        let [sr, sg, sb] = DARKEN_SITES;
        self.r = mul(sr, self.r, keep);
        self.g = mul(sg, self.g, keep);
        self.b = mul(sb, self.b, keep);
        Ok(self)
    }

    /// `COLOR4D& Invert()`: `x = ( 1.0 - x )` for r, g and b; alpha remains the same.
    pub fn invert(&mut self) -> &mut Self {
        self.r = sse2::sub(1.0, self.r);
        self.g = sse2::sub(1.0, self.g);
        self.b = sse2::sub(1.0, self.b);
        self
    }

    /// `Brightened( aFactor )` with the production `wxOnAssert`.
    pub fn brightened(&self, factor: f64) -> GalResult<Self> {
        self.brightened_with(factor, &mut deferred_assert)
    }

    /// `COLOR4D Brightened( double aFactor ) const`: the factor assertion, then the
    /// four-component constructor of the brightened r, g, b and the unchanged alpha.
    pub fn brightened_with(&self, factor: f64, on_assert: &mut OnAssert<'_>) -> GalResult<Self> {
        wx_assert(in_unit_range(factor), &ASSERT_BRIGHTENED, on_assert)?;
        let keep = sse2::sub(1.0, factor);
        let [sr, sg, sb] = BRIGHTENED_SITES;
        Self::from_rgba_with(
            brighten_channel(self.r, keep, factor, sr),
            brighten_channel(self.g, keep, factor, sg),
            brighten_channel(self.b, keep, factor, sb),
            self.a,
            on_assert,
        )
    }

    /// `Darkened( aFactor )` with the production `wxOnAssert`.
    pub fn darkened(&self, factor: f64) -> GalResult<Self> {
        self.darkened_with(factor, &mut deferred_assert)
    }

    /// `COLOR4D Darkened( double aFactor ) const`.
    pub fn darkened_with(&self, factor: f64, on_assert: &mut OnAssert<'_>) -> GalResult<Self> {
        wx_assert(in_unit_range(factor), &ASSERT_DARKENED, on_assert)?;
        let keep = sse2::sub(1.0, factor);
        let [sr, sg, sb] = DARKENED_SITES;
        Self::from_rgba_with(
            mul(sr, self.r, keep),
            mul(sg, self.g, keep),
            mul(sb, self.b, keep),
            self.a,
            on_assert,
        )
    }

    /// `Mix( aColor, aFactor )` with the production `wxOnAssert`.
    pub fn mix(&self, color: &Self, factor: f64) -> GalResult<Self> {
        self.mix_with(color, factor, &mut deferred_assert)
    }

    /// `COLOR4D Mix( const COLOR4D& aColor, double aFactor ) const`:
    /// `aColor.x * ( 1.0 - aFactor ) + x * aFactor` for r, g and b, this colour's alpha.
    pub fn mix_with(
        &self,
        color: &Self,
        factor: f64,
        on_assert: &mut OnAssert<'_>,
    ) -> GalResult<Self> {
        wx_assert(in_unit_range(factor), &ASSERT_MIX, on_assert)?;
        let keep = sse2::sub(1.0, factor);
        let channel = |other: f64, this: f64, site: MixSite| {
            add(
                site.add,
                mul(site.keep, other, keep),
                mul(site.mix, this, factor),
            )
        };
        let [sr, sg, sb] = MIX_SITES;
        Self::from_rgba_with(
            channel(color.r, self.r, sr),
            channel(color.g, self.g, sg),
            channel(color.b, self.b, sb),
            self.a,
            on_assert,
        )
    }

    /// `WithAlpha( aAlpha )` with the production `wxOnAssert`.
    pub fn with_alpha(&self, alpha: f64) -> GalResult<Self> {
        self.with_alpha_with(alpha, &mut deferred_assert)
    }

    /// `COLOR4D WithAlpha( double aAlpha ) const`: `COLOR4D( r, g, b, aAlpha )`.
    pub fn with_alpha_with(&self, alpha: f64, on_assert: &mut OnAssert<'_>) -> GalResult<Self> {
        wx_assert(in_unit_range(alpha), &ASSERT_WITH_ALPHA, on_assert)?;
        Self::from_rgba_with(self.r, self.g, self.b, alpha, on_assert)
    }

    /// `Inverted()` with the production `wxOnAssert` (the constructor asserts on components
    /// outside `[0.0, 1.0]`).
    pub fn inverted(&self) -> GalResult<Self> {
        self.inverted_with(&mut deferred_assert)
    }

    /// `COLOR4D Inverted() const`: `COLOR4D( 1.0 - r, 1.0 - g, 1.0 - b, a )`.
    pub fn inverted_with(&self, on_assert: &mut OnAssert<'_>) -> GalResult<Self> {
        Self::from_rgba_with(
            sse2::sub(1.0, self.r),
            sse2::sub(1.0, self.g),
            sse2::sub(1.0, self.b),
            self.a,
            on_assert,
        )
    }

    /// `double GetBrightness() const`: the weighted W3C formula
    /// `r * 0.299 + g * 0.587 + b * 0.117`, evaluated left to right.
    pub fn get_brightness(&self) -> f64 {
        let [first, second] = BRIGHTNESS_SITES;
        add(
            second,
            add(first, sse2::mul(self.r, 0.299), sse2::mul(self.g, 0.587)),
            sse2::mul(self.b, 0.117),
        )
    }

    // -----------------------------------------------------------------------------------------
    // Declared here, defined in common/gal/color4d.cpp.

    /// `COLOR4D( EDA_COLOR_T aColor )`. Deferred.
    pub fn from_eda_color(_color: EdaColor) -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::COLOR4D(EDA_COLOR_T)
        unported("KIGFX::COLOR4D::COLOR4D(EDA_COLOR_T)")
    }

    /// `COLOR4D& FromCSSRGBA( int aRed, int aGreen, int aBlue, double aAlpha = 1.0 )`. Deferred.
    pub fn from_css_rgba(
        &mut self,
        _red: i32,
        _green: i32,
        _blue: i32,
        _alpha: f64,
    ) -> GalResult<&mut Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::FromCSSRGBA
        unported("KIGFX::COLOR4D::FromCSSRGBA")
    }

    /// `COLOR4D( const wxString& aColorStr )`. Deferred.
    pub fn from_wx_string(_color: &WxString) -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::COLOR4D(const wxString&)
        unported("KIGFX::COLOR4D::COLOR4D(const wxString&)")
    }

    /// `COLOR4D( const wxColour& aColor )`, over the host's `wxColour`. Deferred.
    pub fn from_wx_colour<C: ?Sized>(_color: &C) -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::COLOR4D(const wxColour&)
        unported("KIGFX::COLOR4D::COLOR4D(const wxColour&)")
    }

    /// `bool SetFromWxString( const wxString& aColorString )`. Deferred.
    pub fn set_from_wx_string(&mut self, _color: &WxString) -> GalResult<bool> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::SetFromWxString
        unported("KIGFX::COLOR4D::SetFromWxString")
    }

    /// `wxString ToCSSString() const`. Deferred.
    pub fn to_css_string(&self) -> GalResult<WxString> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::ToCSSString
        unported("KIGFX::COLOR4D::ToCSSString")
    }

    /// `bool SetFromHexString( const wxString& aColorString )`. Deferred.
    pub fn set_from_hex_string(&mut self, _color: &WxString) -> GalResult<bool> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::SetFromHexString
        unported("KIGFX::COLOR4D::SetFromHexString")
    }

    /// `wxString ToHexString() const`. Deferred.
    pub fn to_hex_string(&self) -> GalResult<WxString> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::ToHexString
        unported("KIGFX::COLOR4D::ToHexString")
    }

    /// `wxColour ToColour() const`, as the host's `wxColour`. Deferred.
    pub fn to_colour<C>(&self) -> GalResult<C> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::ToColour
        unported("KIGFX::COLOR4D::ToColour")
    }

    /// `COLOR4D LegacyMix( const COLOR4D& aColor ) const`. Deferred.
    pub fn legacy_mix(&self, _color: &Self) -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::LegacyMix
        unported("KIGFX::COLOR4D::LegacyMix")
    }

    /// `void ToHSL( double& aOutHue, double& aOutSaturation, double& aOutLightness ) const`, as
    /// `(hue, saturation, lightness)`. Deferred.
    pub fn to_hsl(&self) -> GalResult<(f64, f64, f64)> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::ToHSL
        unported("KIGFX::COLOR4D::ToHSL")
    }

    /// `void FromHSL( double aInHue, double aInSaturation, double aInLightness )`. Deferred.
    pub fn from_hsl(&mut self, _hue: f64, _saturation: f64, _lightness: f64) -> GalResult<()> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::FromHSL
        unported("KIGFX::COLOR4D::FromHSL")
    }

    /// `COLOR4D& Saturate( double aFactor )`. Deferred.
    pub fn saturate(&mut self, _factor: f64) -> GalResult<&mut Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::Saturate
        unported("KIGFX::COLOR4D::Saturate")
    }

    /// `COLOR4D& Desaturate()`. Deferred.
    pub fn desaturate(&mut self) -> GalResult<&mut Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::Desaturate
        unported("KIGFX::COLOR4D::Desaturate")
    }

    /// `void ToHSV( double& aOutHue, double& aOutSaturation, double& aOutValue,
    /// bool aAlwaysDefineHue = false ) const`, as `(hue, saturation, value)`; pass `false` for
    /// the default argument. Deferred.
    pub fn to_hsv(&self, _always_define_hue: bool) -> GalResult<(f64, f64, f64)> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::ToHSV
        unported("KIGFX::COLOR4D::ToHSV")
    }

    /// `void FromHSV( double aInH, double aInS, double aInV )`. Deferred.
    pub fn from_hsv(&mut self, _hue: f64, _saturation: f64, _value: f64) -> GalResult<()> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::FromHSV
        unported("KIGFX::COLOR4D::FromHSV")
    }

    /// `double Distance( const COLOR4D& other ) const`. Deferred.
    pub fn distance(&self, _other: &Self) -> GalResult<f64> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::Distance
        unported("KIGFX::COLOR4D::Distance")
    }

    /// `int Compare( const COLOR4D& aRhs ) const`. Deferred.
    pub fn compare(&self, _rhs: &Self) -> GalResult<i32> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::Compare
        unported("KIGFX::COLOR4D::Compare")
    }

    /// `double RelativeLuminance() const`. Deferred.
    pub fn relative_luminance(&self) -> GalResult<f64> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::RelativeLuminance
        unported("KIGFX::COLOR4D::RelativeLuminance")
    }

    /// `static double ContrastRatio( const COLOR4D& aLeft, const COLOR4D& aRight )`. Deferred.
    pub fn contrast_ratio(_left: &Self, _right: &Self) -> GalResult<f64> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::ContrastRatio
        unported("KIGFX::COLOR4D::ContrastRatio")
    }

    /// `static EDA_COLOR_T FindNearestLegacyColor( int aR, int aG, int aB )`. Deferred.
    pub fn find_nearest_legacy_color(_red: i32, _green: i32, _blue: i32) -> GalResult<EdaColor> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::FindNearestLegacyColor
        unported("KIGFX::COLOR4D::FindNearestLegacyColor")
    }

    /// `static const COLOR4D UNSPECIFIED`. Deferred: its initializer is in `color4d.cpp`.
    pub fn unspecified() -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::UNSPECIFIED
        unported("KIGFX::COLOR4D::UNSPECIFIED")
    }

    /// `static const COLOR4D WHITE`. Deferred.
    pub fn white() -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::WHITE
        unported("KIGFX::COLOR4D::WHITE")
    }

    /// `static const COLOR4D BLACK`. Deferred.
    pub fn black() -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::BLACK
        unported("KIGFX::COLOR4D::BLACK")
    }

    /// `static const COLOR4D CLEAR`. Deferred.
    pub fn clear() -> GalResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::COLOR4D::CLEAR
        unported("KIGFX::COLOR4D::CLEAR")
    }

    /// `bool operator==( const COLOR4D& lhs, const COLOR4D& rhs )`. Deferred.
    pub fn equals(_lhs: &Self, _rhs: &Self) -> GalResult<bool> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::operator==
        unported("KIGFX::operator==(const COLOR4D&, const COLOR4D&)")
    }

    /// `bool operator!=( const COLOR4D& lhs, const COLOR4D& rhs )`. Deferred.
    pub fn not_equals(_lhs: &Self, _rhs: &Self) -> GalResult<bool> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::operator!=
        unported("KIGFX::operator!=(const COLOR4D&, const COLOR4D&)")
    }

    /// `bool operator<( const COLOR4D& lhs, const COLOR4D& rhs )`. Deferred.
    pub fn less_than(_lhs: &Self, _rhs: &Self) -> GalResult<bool> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::operator<
        unported("KIGFX::operator<(const COLOR4D&, const COLOR4D&)")
    }

    /// `std::ostream& operator<<( std::ostream& aStream, COLOR4D const& aColor )`, over the
    /// host's stream. Deferred.
    pub fn stream_insert<S: ?Sized>(_stream: &mut S, _color: &Self) -> GalResult<()> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::operator<<
        unported("KIGFX::operator<<(std::ostream&, const COLOR4D&)")
    }

    /// `void to_json( nlohmann::json& aJson, const COLOR4D& aColor )`, over the host's JSON
    /// value. Deferred.
    pub fn to_json<J: ?Sized>(_json: &mut J, _color: &Self) -> GalResult<()> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::to_json
        unported("KIGFX::to_json(nlohmann::json&, const COLOR4D&)")
    }

    /// `void from_json( const nlohmann::json& aJson, COLOR4D& aColor )`, over the host's JSON
    /// value. Deferred.
    pub fn from_json<J: ?Sized>(_json: &J, _color: &mut Self) -> GalResult<()> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::from_json
        unported("KIGFX::from_json(const nlohmann::json&, COLOR4D&)")
    }
}
