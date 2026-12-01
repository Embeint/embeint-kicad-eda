// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright 2012 Torsten Hueter, torstenhtr <at> gmx.de
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Unit `common.gal.application.ui.p001`, `common/gal/color4d.cpp`: every out-of-line member of
//! `KIGFX::COLOR4D` that `include/gal/color4d.h` declares, the static colours and `colorRefs()`.
//!
//! # Floating point
//!
//! Every `double` operation runs through the crate's private SSE2 helpers. A `-`, `/`,
//! comparison, `std::min`/`std::max` (a conditional select) or `std::abs` (`andpd`) has one
//! possible result. For a `+` or `*` with two operands that may both be NaN, the operand the
//! reference instruction keeps as its destination decides which NaN survives; those sites name
//! their order (the `*_SITES` constants and [`Dst`] arguments), taken from the disassembly of the
//! pinned `color4d.cpp` as the oracle's `font-reference` archive compiles it (GCC 13.3, `-O3
//! -ffp-contract=off -fno-fast-math`); see `rust/kicad-gal-common-shim/AUDIT.md`. A `+` or `*` with
//! a constant operand has at most one NaN operand and needs no order. Where GCC rewrote an
//! expression (`x / 2.0` as `x * 0.5`, `2.0 * x` as `x + x`) both forms give the same bits for
//! every input, NaNs included.
//!
//! `FromHSL`'s `std::fmod( scaled_hue, 2.0 )` is the inline x87 `fprem` loop: an exact remainder
//! for a finite dividend, the quieted NaN for a NaN and the x87 default NaN for an infinity
//! ([`fprem_by_two`]). When that result is a NaN the compiled code also calls the C library's
//! `fmod`, only for its `errno`, and discards the value; `errno` is not modelled. `std::pow` is
//! `kicad_math::reference_libm::pow` (glibc 2.39 `__ieee754_pow_sse2`).
//!
//! # Host values and calls
//!
//! A `wxColour` is the accepted wxgtk unit's [`Colour`] value (its four channels). The one
//! toolkit service these bodies use, `wxColour::FromString` (which `wxColour::Set( const
//! wxString& )` calls in `SetFromWxString`), is a [`WxColourHost`] callee. `KiROUND`'s overflow
//! report goes to the accepted `KimathLog` host. `wxConvLibc` is the C library's converter in
//! the reference process's C locale, which converts ASCII only (as the accepted font and math
//! units model it), and the conversion assertion of `operator<<` is the font unit's `OnAssert`.
//! A stream is the accepted [`OStream`] model.
//!
//! # Undefined inputs
//!
//! [`GalError::Undefined`] refuses exactly the inputs whose C++ evaluation is undefined: a
//! `double` converted to `unsigned char` (`ToColour` and its callers), `unsigned` (`LegacyMix`)
//! or `int` (`FromHSV`, `Saturate`) outside the target's range or NaN, a signed overflow in
//! `FindNearestLegacyColor`, and a hue loop that never terminates. A terminating hue loop
//! above [`HUE_LOOP_BOUND`] is a port bound ([`GalError::Limit`]).

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use kicad_font::font_stream::{insert_wx_string, FontStreamError};
use kicad_font::wx_conv::OnAssert as ConvOnAssert;
use kicad_kiplatform_wxgtk::host::Colour;
use kicad_map_helpers::wx_string::{WChar, WxString};
use kicad_math::math_util::{KimathLog, PINNED_LOG};
use kicad_math::reference_libm;
use kicad_math::util::ki_round_with;
use kicad_math::vector::VectorDomainError;
use kicad_wx_stl_compat::ostream::{check_resources, CallContext, OStream, StreamHost};

use crate::color4d::{add, mul, Color4D, Dst, EdaColor, GalError, GalResult, StructColors};
use crate::sse2;

/// This unit.
pub const UNIT: &str = crate::color4d::COLOR4D_SOURCE_UNIT;

/// The port's bound on the hue of `FromHSV`'s `while( hh >= 360.0 ) hh -= 360.0` loop:
/// 360 * 2^24, so the loop runs at most 2^24 times. Larger finite hues terminate in C++ and are
/// refused as [`GalError::Limit`].
pub const HUE_LOOP_BOUND: f64 = 6_039_797_760.0;

// ---------------------------------------------------------------------------------------------
// colorRefs().

const fn entry(
    m_blue: u8,
    m_green: u8,
    m_red: u8,
    m_numcolor: EdaColor,
    m_color_name: &'static str,
    m_light_color: EdaColor,
) -> StructColors {
    StructColors {
        m_blue,
        m_green,
        m_red,
        m_numcolor,
        m_color_name,
        m_light_color,
    }
}

/// `s_ColorRefs[NBCOLORS]`, the table `colorRefs()` returns, in source order. Each name is
/// `TS( string )`, `wxString( _HKI( string ) ).ToStdString()`: `_HKI` only marks the literal for
/// translation, and the ASCII literal converts to the same bytes.
pub static COLOR_REFS: [StructColors; 35] = [
    entry(0, 0, 0, EdaColor::BLACK, "Black", EdaColor::DARKDARKGRAY),
    entry(
        72,
        72,
        72,
        EdaColor::DARKDARKGRAY,
        "Gray 1",
        EdaColor::DARKGRAY,
    ),
    entry(
        132,
        132,
        132,
        EdaColor::DARKGRAY,
        "Gray 2",
        EdaColor::LIGHTGRAY,
    ),
    entry(
        194,
        194,
        194,
        EdaColor::LIGHTGRAY,
        "Gray 3",
        EdaColor::WHITE,
    ),
    entry(255, 255, 255, EdaColor::WHITE, "White", EdaColor::WHITE),
    entry(
        194,
        255,
        255,
        EdaColor::LIGHTYELLOW,
        "L.Yellow",
        EdaColor::WHITE,
    ),
    entry(
        191,
        229,
        255,
        EdaColor::LIGHTERORANGE,
        "L.Orange",
        EdaColor::WHITE,
    ),
    entry(72, 0, 0, EdaColor::DARKBLUE, "Blue 1", EdaColor::BLUE),
    entry(0, 72, 0, EdaColor::DARKGREEN, "Green 1", EdaColor::GREEN),
    entry(72, 72, 0, EdaColor::DARKCYAN, "Cyan 1", EdaColor::CYAN),
    entry(0, 0, 72, EdaColor::DARKRED, "Red 1", EdaColor::RED),
    entry(
        72,
        0,
        72,
        EdaColor::DARKMAGENTA,
        "Magenta 1",
        EdaColor::MAGENTA,
    ),
    entry(0, 72, 72, EdaColor::DARKBROWN, "Brown 1", EdaColor::BROWN),
    entry(
        0,
        77,
        128,
        EdaColor::DARKORANGE,
        "Orange 1",
        EdaColor::ORANGE,
    ),
    entry(132, 0, 0, EdaColor::BLUE, "Blue 2", EdaColor::LIGHTBLUE),
    entry(0, 132, 0, EdaColor::GREEN, "Green 2", EdaColor::LIGHTGREEN),
    entry(132, 132, 0, EdaColor::CYAN, "Cyan 2", EdaColor::LIGHTCYAN),
    entry(0, 0, 132, EdaColor::RED, "Red 2", EdaColor::LIGHTRED),
    entry(
        132,
        0,
        132,
        EdaColor::MAGENTA,
        "Magenta 2",
        EdaColor::LIGHTMAGENTA,
    ),
    entry(0, 132, 132, EdaColor::BROWN, "Brown 2", EdaColor::YELLOW),
    entry(
        0,
        102,
        204,
        EdaColor::ORANGE,
        "Orange 2",
        EdaColor::LIGHTORANGE,
    ),
    entry(194, 0, 0, EdaColor::LIGHTBLUE, "Blue 3", EdaColor::PUREBLUE),
    entry(
        0,
        194,
        0,
        EdaColor::LIGHTGREEN,
        "Green 3",
        EdaColor::PUREGREEN,
    ),
    entry(
        194,
        194,
        0,
        EdaColor::LIGHTCYAN,
        "Cyan 3",
        EdaColor::PURECYAN,
    ),
    entry(0, 0, 194, EdaColor::LIGHTRED, "Red 3", EdaColor::PURERED),
    entry(
        194,
        0,
        194,
        EdaColor::LIGHTMAGENTA,
        "Magenta 3",
        EdaColor::PUREMAGENTA,
    ),
    entry(
        0,
        194,
        194,
        EdaColor::YELLOW,
        "Yellow 3",
        EdaColor::PUREYELLOW,
    ),
    entry(
        0,
        133,
        221,
        EdaColor::LIGHTORANGE,
        "Orange 3",
        EdaColor::PUREORANGE,
    ),
    entry(255, 0, 0, EdaColor::PUREBLUE, "Blue 4", EdaColor::WHITE),
    entry(0, 255, 0, EdaColor::PUREGREEN, "Green 4", EdaColor::WHITE),
    entry(255, 255, 0, EdaColor::PURECYAN, "Cyan 4", EdaColor::WHITE),
    entry(0, 0, 255, EdaColor::PURERED, "Red 4", EdaColor::WHITE),
    entry(
        255,
        0,
        255,
        EdaColor::PUREMAGENTA,
        "Magenta 4",
        EdaColor::WHITE,
    ),
    entry(
        0,
        255,
        255,
        EdaColor::PUREYELLOW,
        "Yellow 4",
        EdaColor::WHITE,
    ),
    entry(
        0,
        153,
        255,
        EdaColor::PUREORANGE,
        "Orange 4",
        EdaColor::WHITE,
    ),
];

/// `const StructColors* colorRefs()`: the global list of legacy colours, `NBCOLORS` entries.
pub fn color_refs() -> &'static [StructColors; 35] {
    &COLOR_REFS
}

// ---------------------------------------------------------------------------------------------
// Hosts.

/// The toolkit service of `SetFromWxString`.
pub trait WxColourHost {
    /// `wxColour::FromString( aColorString )` on a default-constructed `wxColour` (the call
    /// `wxColour::Set( const wxString& )` makes): `Some` with the channels `Red()`, `Green()`,
    /// `Blue()` and `Alpha()` then return when it returns true, `None` when it returns false.
    fn wx_colour_from_string(&mut self, text: &WxString) -> GalResult<Option<Colour>>;
}

/// Why `operator<<` stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamInsertError<E> {
    /// `ToCSSString` was undefined or deferred before anything was inserted.
    Gal(GalError),
    /// The stream threw or refused, or the conversion assertion did not return (see
    /// [`FontStreamError`]); the stream keeps what was done.
    Stream(FontStreamError<E>),
}

/// The `nlohmann::json` value `from_json` reads: its type, and the bytes of a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonValue<'a> {
    Null,
    Object,
    Array,
    /// A string, as the bytes of its `std::string`.
    String(&'a [u8]),
    Boolean,
    NumberInteger,
    NumberUnsigned,
    NumberFloat,
    Binary,
    Discarded,
}

impl JsonValue<'_> {
    /// `basic_json::type_name()`.
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Object => "object",
            Self::Array => "array",
            Self::String(_) => "string",
            Self::Boolean => "boolean",
            Self::Binary => "binary",
            Self::Discarded => "discarded",
            Self::NumberInteger | Self::NumberUnsigned | Self::NumberFloat => "number",
        }
    }
}

/// The `nlohmann::json::type_error` that `from_json` throws for a value that is not a string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonTypeError {
    /// The exception id (302).
    pub id: i32,
    /// `what()`.
    pub what: String,
}

// ---------------------------------------------------------------------------------------------
// Compiled operand orders.

/// `aOutLightness = ( max + min ) / 2.0` in `ToHSL`: `addsd %xmm1,%xmm0` keeps `min` as the
/// destination (both operands are the same NaN whenever both are NaN: only `r` reaches them).
const TO_HSL_SUM: Dst = Dst::Right;
/// `P = ( 1.0 - std::abs( 2.0 * aInLightness - 1.0 ) ) * aInSaturation` in `FromHSL`:
/// `mulsd %xmm1,%xmm4` keeps the parenthesis.
const FROM_HSL_P: Dst = Dst::Left;
/// `Q = P * ( 1.0 - std::abs( std::fmod( scaled_hue, 2.0 ) - 1.0 ) )`: `mulsd %xmm4,%xmm0`
/// keeps the parenthesis.
const FROM_HSL_Q: Dst = Dst::Right;
/// `r += P` and the other channel sums of `FromHSL`: `addpd %xmm1,%xmm3` and `addpd
/// %xmm1,%xmm0` keep `P` or `Q`, not the channel.
const FROM_HSL_CHANNEL: Dst = Dst::Right;
/// `aInV * ( 1.0 - ... )` (`p`, `q` and `t`) in `FromHSV`: `mulsd %xmm2,%xmm4`, `%xmm2,%xmm6` and
/// `%xmm2,%xmm3` keep the parenthesis.
const FROM_HSV_VALUE: Dst = Dst::Right;
/// `aInS * ff` in `FromHSV`: `mulsd %xmm0,%xmm6` keeps `aInS` (`ff` is never NaN there).
const FROM_HSV_S_FF: Dst = Dst::Left;
/// `aInS * ( 1.0 - ff )`: `mulsd %xmm1,%xmm5` keeps the parenthesis.
const FROM_HSV_S_ONE_MINUS_FF: Dst = Dst::Right;
/// `( aColor.a + a ) / 2` in `LegacyMix`: `addsd 0x18(%rcx),%xmm0` keeps `aColor.a`.
const LEGACY_MIX_ALPHA: Dst = Dst::Left;
/// The two sums of `Distance`: both `addsd` keep the left sum.
const DISTANCE_SITES: [Dst; 2] = [Dst::Left, Dst::Left];
/// `0.2126 * cr + 0.7152 * cg + 0.0722 * cb` in the out-of-line `RelativeLuminance`: `addsd
/// %xmm3,%xmm1` keeps the red term, then `addsd %xmm1,%xmm0` keeps the blue term.
const RELATIVE_LUMINANCE_SITES: [Dst; 2] = [Dst::Left, Dst::Right];
/// The same sums in `ContrastRatio`'s inline copy of `RelativeLuminance` for `aRight`: both
/// `addsd` keep the left sum.
const CONTRAST_INLINE_LUMINANCE_SITES: [Dst; 2] = [Dst::Left, Dst::Left];

// ---------------------------------------------------------------------------------------------
// Helpers.

const SIGN: u64 = 1 << 63;
const FRACTION: u64 = (1 << 52) - 1;
const HIDDEN: u64 = 1 << 52;

/// `std::min( a, b )`: `( b < a ) ? b : a`.
fn std_min(a: f64, b: f64) -> f64 {
    if b < a {
        b
    } else {
        a
    }
}

/// `std::max( a, b )`: `( a < b ) ? b : a`.
fn std_max(a: f64, b: f64) -> f64 {
    if a < b {
        b
    } else {
        a
    }
}

/// `std::fmod( x, 2.0 )` as the reference computes it: the x87 `fprem` of `x` by 2.0, loaded
/// with `fldl` and stored with `fstpl`. A finite dividend gives the exact remainder with the
/// dividend's sign (a zero remainder included); a NaN is quieted on load and returned; an
/// infinity is an invalid operation and gives the x87 default NaN, stored as
/// `0xfff8_0000_0000_0000`.
pub(crate) fn fprem_by_two(x: f64) -> f64 {
    if x.is_nan() {
        return sse2::quieted(x);
    }
    if x.is_infinite() {
        return f64::from_bits(sse2::DEFAULT_NAN_BITS);
    }
    let bits = x.to_bits();
    let magnitude = bits & !SIGN;
    if f64::from_bits(magnitude) < 2.0 {
        return x;
    }
    // |x| = mantissa * 2^shift with the biased exponent at least 1024 (|x| >= 2).
    let exponent = (magnitude >> 52) as i32;
    let mantissa = (magnitude & FRACTION) | HIDDEN;
    let shift = exponent - 1075;
    let remainder = if shift >= 1 {
        // |x| is an even integer.
        0.0
    } else {
        // 2.0 is 2^(1 - shift) units of the last place, with 1 - shift in 1..=52.
        let places = (1 - shift) as u32;
        let low = mantissa & ((1u64 << places) - 1);
        // low < 2^52 and shift >= -51: the product is exact.
        (low as f64) * f64::from_bits(((shift + 1023) as u64) << 52)
    };
    f64::from_bits(remainder.to_bits() | (bits & SIGN))
}

/// `(int) x`, defined when the truncated value fits `int`.
fn to_int(x: f64, operation: &'static str) -> GalResult<i32> {
    if x > -2_147_483_649.0 && x < 2_147_483_648.0 {
        Ok(x as i32)
    } else {
        Err(GalError::Undefined { operation })
    }
}

/// `(unsigned) x`, defined when the truncated value fits `unsigned int`.
fn to_unsigned(x: f64, operation: &'static str) -> GalResult<u32> {
    if x > -1.0 && x < 4_294_967_296.0 {
        Ok(x as u32)
    } else {
        Err(GalError::Undefined { operation })
    }
}

/// `static_cast<unsigned char>( x )`, defined when the truncated value fits `unsigned char`.
fn to_channel(x: f64, operation: &'static str) -> GalResult<u8> {
    if x > -1.0 && x < 256.0 {
        Ok(x as u8)
    } else {
        Err(GalError::Undefined { operation })
    }
}

/// `KiROUND( value )` (an `int`, not quiet) with `log` as its overflow host.
pub(crate) fn ki_round(value: f64, log: &dyn KimathLog) -> GalResult<i32> {
    ki_round_with::<f64, i32>(value, false, log).map_err(|error| match error {
        VectorDomainError::Unported { upstream, unit } => GalError::Unported { upstream, unit },
        _ => GalError::Undefined {
            operation: "KiROUND",
        },
    })
}

/// A `wxString` of ASCII text (a formatted result).
fn ascii(text: &str) -> GalResult<WxString> {
    let units: Vec<WChar> = text.bytes().map(WChar::from).collect();
    WxString::from_units(&units).map_err(|_| GalError::Alloc)
}

/// `wxSafeIsspace( ch )`: `ch < 127 && wxIsspace( ch )`, the C locale's ASCII white space.
fn is_safe_space(unit: WChar) -> bool {
    matches!(unit, 9..=13 | 32)
}

/// `iswspace( c )` in the C locale.
fn is_c_space(unit: WChar) -> bool {
    matches!(unit, 9..=13 | 32)
}

/// `str.Trim( true ); str.Trim( false );` on a copy's units.
fn trimmed(units: &[WChar]) -> &[WChar] {
    let end = units
        .iter()
        .rposition(|&u| !is_safe_space(u))
        .map_or(0, |last| last + 1);
    let units = units.get(..end).unwrap_or_default();
    let start = units
        .iter()
        .position(|&u| !is_safe_space(u))
        .unwrap_or(units.len());
    units.get(start..).unwrap_or_default()
}

/// The value of an ASCII hexadecimal digit (`iswxdigit` in the C locale).
fn hex_digit(unit: WChar) -> Option<u64> {
    let value = match unit {
        0x30..=0x39 => unit - 0x30,
        0x41..=0x46 => unit - 0x41 + 10,
        0x61..=0x66 => unit - 0x61 + 10,
        _ => return None,
    };
    u64::try_from(value).ok()
}

/// `wxSscanf( text, wxT( "%lx" ), &tmp ) == 1` (glibc `swscanf`), returning `tmp`. The input
/// ends at the first NUL unit. As glibc's `vfscanf-internal.c` does for `%x`: white space is
/// skipped (input ending there is an input failure); an optional sign and a leading `0` enter the
/// conversion buffer; an `x` or `X` after that `0` is consumed without entering it; then every
/// hexadecimal digit. A buffer without a digit is a matching failure. The buffer is converted with
/// `wcstoul( buffer, &end, 16 )`: `ULONG_MAX` on overflow whatever the sign, otherwise the
/// magnitude, negated modulo 2^64 after a `-`.
pub(crate) fn scan_hex(units: &[WChar]) -> Option<u64> {
    let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
    let input = units.get(..end).unwrap_or_default();
    let mut pos = input.iter().position(|&u| !is_c_space(u))?;
    let mut negative = false;
    if let Some(&sign) = input.get(pos).filter(|&&c| c == 0x2D || c == 0x2B) {
        negative = sign == 0x2D;
        pos += 1;
    }
    let mut digits = 0usize;
    let mut magnitude: u64 = 0;
    let mut overflow = false;
    if input.get(pos) == Some(&0x30) {
        digits += 1;
        pos += 1;
        if matches!(input.get(pos), Some(&(0x58 | 0x78))) {
            pos += 1;
        }
    }
    while let Some(value) = input.get(pos).copied().and_then(hex_digit) {
        digits += 1;
        pos += 1;
        match magnitude.checked_mul(16).and_then(|m| m.checked_add(value)) {
            Some(m) => magnitude = m,
            None => overflow = true,
        }
    }
    if digits == 0 {
        return None;
    }
    Some(if overflow {
        u64::MAX
    } else if negative {
        magnitude.wrapping_neg()
    } else {
        magnitude
    })
}

/// `std::string ToStdString()` (`wxConvLibc`, explicit length): in the C locale every unit
/// 0-0x7F becomes one byte (NUL units included); any other unit fails the conversion, which
/// gives an empty string.
pub(crate) fn to_std_string(units: &[WChar]) -> Vec<u8> {
    if units.iter().all(|&u| (0..=0x7F).contains(&u)) {
        units.iter().map(|&u| u as u8).collect()
    } else {
        Vec::new()
    }
}

/// `wxString( const std::string& )`: `assign( str.c_str(), str.length() )` through
/// `wxConvLibc` with an explicit length. In the C locale every byte 0-0x7F becomes one unit (NUL
/// bytes included); any other byte fails the conversion, which gives an empty string.
pub(crate) fn from_std_string(bytes: &[u8]) -> GalResult<WxString> {
    if bytes.is_ascii() {
        // Bound and reserve before widening: a caller-sized string must give a typed
        // allocation error, never an allocation panic (the wxString bound applies too late).
        if bytes.len() > kicad_map_helpers::MAX_UNITS {
            return Err(GalError::Alloc);
        }
        let mut units: Vec<WChar> = Vec::new();
        units
            .try_reserve_exact(bytes.len())
            .map_err(|_| GalError::Alloc)?;
        units.extend(bytes.iter().map(|&b| WChar::from(b)));
        WxString::from_units(&units).map_err(|_| GalError::Alloc)
    } else {
        Ok(WxString::new())
    }
}

/// `x / 255.0` of a channel or a byte.
fn over_255(x: u64) -> f64 {
    sse2::div(x as f64, 255.0)
}

/// `cr`, `cg` or `cb` of `RelativeLuminance`: `c <= 0.04045 ? c / 12.92 :
/// std::pow( ( c + 0.055 ) / 1.055, 2.4 )`.
fn linear(c: f64) -> f64 {
    if c <= 0.040_45 {
        sse2::div(c, 12.92)
    } else {
        reference_libm::pow(sse2::div(sse2::add(c, 0.055), 1.055), 2.4)
    }
}

impl Color4D {
    /// A colour without text.
    const fn constant(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self {
            r,
            g,
            b,
            a,
            m_text: None,
        }
    }

    /// `static const COLOR4D UNSPECIFIED`: `COLOR4D( 0, 0, 0, 0 )` (its assertions hold).
    pub const UNSPECIFIED: Self = Self::constant(0.0, 0.0, 0.0, 0.0);
    /// `static const COLOR4D WHITE`: `COLOR4D( 1, 1, 1, 1 )`.
    pub const WHITE: Self = Self::constant(1.0, 1.0, 1.0, 1.0);
    /// `static const COLOR4D BLACK`: `COLOR4D( 0, 0, 0, 1 )`.
    pub const BLACK: Self = Self::constant(0.0, 0.0, 0.0, 1.0);
    /// `static const COLOR4D CLEAR`: `COLOR4D( 1, 0, 1, 0 )`.
    pub const CLEAR: Self = Self::constant(1.0, 0.0, 1.0, 0.0);

    /// A copy of [`Color4D::UNSPECIFIED`].
    pub const fn unspecified() -> Self {
        Self::UNSPECIFIED
    }

    /// A copy of [`Color4D::WHITE`].
    pub const fn white() -> Self {
        Self::WHITE
    }

    /// A copy of [`Color4D::BLACK`].
    pub const fn black() -> Self {
        Self::BLACK
    }

    /// A copy of [`Color4D::CLEAR`].
    pub const fn clear() -> Self {
        Self::CLEAR
    }

    /// `COLOR4D( EDA_COLOR_T aColor )`: `UNSPECIFIED` outside `( UNSPECIFIED_COLOR, NBCOLORS )`,
    /// otherwise the channels of the first `colorRefs()` entry whose `m_Numcolor` is `aColor`
    /// over 255.0, alpha 1.0 and no text (`UNSPECIFIED` if none matches).
    pub fn from_eda_color(color: EdaColor) -> Self {
        if color <= EdaColor::UNSPECIFIED_COLOR || color >= EdaColor::NBCOLORS {
            return Self::UNSPECIFIED;
        }
        match COLOR_REFS.iter().find(|c| c.m_numcolor == color) {
            None => Self::UNSPECIFIED,
            Some(c) => Self::constant(
                over_255(u64::from(c.m_red)),
                over_255(u64::from(c.m_green)),
                over_255(u64::from(c.m_blue)),
                1.0,
            ),
        }
    }

    /// `COLOR4D( const wxString& aColorStr )`: the default members, then `SetFromHexString`,
    /// then `SetFromWxString`; when both return false, `m_text` holds a copy of the string.
    pub fn from_wx_string(color: &WxString, host: &mut dyn WxColourHost) -> GalResult<Self> {
        let mut out = Self::new();
        if !out.set_from_hex_string(color)? && !out.set_from_wx_string(color, host)? {
            out.m_text = Some(Rc::new(color.try_clone().map_err(|_| GalError::Alloc)?));
        }
        Ok(out)
    }

    /// `COLOR4D( const wxColour& aColor )`: each channel over 255.0, no text.
    pub fn from_wx_colour(colour: &Colour) -> Self {
        Self::constant(
            over_255(u64::from(colour.red)),
            over_255(u64::from(colour.green)),
            over_255(u64::from(colour.blue)),
            over_255(u64::from(colour.alpha)),
        )
    }

    /// `bool SetFromWxString( const wxString& aColorString )`: when `wxColour::Set` accepts the
    /// string, the channels over 255.0 and no text, and true; otherwise false and no change.
    pub fn set_from_wx_string(
        &mut self,
        color: &WxString,
        host: &mut dyn WxColourHost,
    ) -> GalResult<bool> {
        match host.wx_colour_from_string(color)? {
            None => Ok(false),
            Some(c) => {
                self.r = over_255(u64::from(c.red));
                self.g = over_255(u64::from(c.green));
                self.b = over_255(u64::from(c.blue));
                self.a = over_255(u64::from(c.alpha));
                self.m_text = None;
                Ok(true)
            }
        }
    }

    /// `wxString ToCSSString() const`: `rgb(%d, %d, %d)` of `ToColour()`'s channels when its
    /// alpha is `wxALPHA_OPAQUE` (255), otherwise `rgba(%d, %d, %d, %s)` with
    /// `wxString::FromCDouble( alpha / 255.0, 3 )` (fixed, three decimals, classic locale; its
    /// `Replace( ",", "." )` finds no comma).
    pub fn to_css_string(&self) -> GalResult<WxString> {
        let c = self.to_colour()?;
        let text = if c.alpha == 255 {
            format!("rgb({}, {}, {})", c.red, c.green, c.blue)
        } else {
            let alpha = f64::from(c.alpha) / 255.0;
            format!("rgba({}, {}, {}, {alpha:.3})", c.red, c.green, c.blue)
        };
        ascii(&text)
    }

    /// `bool SetFromHexString( const wxString& aColorString )`: the trimmed string must have at
    /// least seven units and start with `#`, and `%lx` must convert what follows; then the four
    /// low bytes of the value (eight or more units: `RRGGBBAA`) or the three low bytes with
    /// alpha 1.0, each over 255.0, no text, and true. Otherwise false and no change.
    pub fn set_from_hex_string(&mut self, color: &WxString) -> GalResult<bool> {
        let units = trimmed(color.units());
        if units.len() < 7 || units.first() != Some(&0x23) {
            return Ok(false);
        }
        let Some(tmp) = scan_hex(units.get(1..).unwrap_or_default()) else {
            return Ok(false);
        };
        if units.len() >= 9 {
            self.r = over_255((tmp >> 24) & 0xFF);
            self.g = over_255((tmp >> 16) & 0xFF);
            self.b = over_255((tmp >> 8) & 0xFF);
            self.a = over_255(tmp & 0xFF);
        } else {
            self.r = over_255((tmp >> 16) & 0xFF);
            self.g = over_255((tmp >> 8) & 0xFF);
            self.b = over_255(tmp & 0xFF);
            self.a = 1.0;
        }
        self.m_text = None;
        Ok(true)
    }

    /// `wxString ToHexString() const` with the production `KiROUND` overflow host.
    pub fn to_hex_string(&self) -> GalResult<WxString> {
        self.to_hex_string_with(&PINNED_LOG)
    }

    /// `wxString ToHexString() const`: `#%02X%02X%02X%02X` of `KiROUND( x * 255.0 )` for r, g, b
    /// and a. The reference evaluates the four arguments right to left (a, b, g, then r), so an
    /// overflow report of `a` comes first. `%X` prints the `int` as `unsigned`.
    pub fn to_hex_string_with(&self, log: &dyn KimathLog) -> GalResult<WxString> {
        let a = ki_round(sse2::mul(self.a, 255.0), log)?;
        let b = ki_round(sse2::mul(self.b, 255.0), log)?;
        let g = ki_round(sse2::mul(self.g, 255.0), log)?;
        let r = ki_round(sse2::mul(self.r, 255.0), log)?;
        let hex = |v: i32| u32::from_ne_bytes(v.to_ne_bytes());
        ascii(&format!(
            "#{:02X}{:02X}{:02X}{:02X}",
            hex(r),
            hex(g),
            hex(b),
            hex(a)
        ))
    }

    /// `wxColour ToColour() const`: `static_cast<wxColourBase::ChannelType>( x * 255 + 0.5 )` for
    /// r, g, b and a; undefined when a value is not within `( -1, 256 )`.
    pub fn to_colour(&self) -> GalResult<Colour> {
        let channel = |x: f64| {
            to_channel(
                sse2::add(sse2::mul(x, 255.0), 0.5),
                "static_cast<wxColourBase::ChannelType>( x * 255 + 0.5 )",
            )
        };
        Ok(Colour {
            red: channel(self.r)?,
            green: channel(self.g)?,
            blue: channel(self.b)?,
            alpha: channel(self.a)?,
        })
    }

    /// `COLOR4D LegacyMix( const COLOR4D& aColor ) const`: for r, g and b,
    /// `( (unsigned) ( 255.0 * x ) | (unsigned) ( 255.0 * aColor.x ) ) / 255.0` (undefined when
    /// a product is not within `( -1, 2^32 )`), and alpha `( aColor.a + a ) / 2`, in a
    /// default-constructed colour.
    pub fn legacy_mix(&self, color: &Self) -> GalResult<Self> {
        const OPERATION: &str = "(unsigned) ( 255.0 * x )";
        let channel = |this: f64, other: f64| -> GalResult<f64> {
            let left = to_unsigned(sse2::mul(255.0, this), OPERATION)?;
            let right = to_unsigned(sse2::mul(255.0, other), OPERATION)?;
            Ok(over_255(u64::from(left | right)))
        };
        let mut candidate = Self::new();
        candidate.r = channel(self.r, color.r)?;
        candidate.g = channel(self.g, color.g)?;
        candidate.b = channel(self.b, color.b)?;
        // `/ 2` is compiled as `* 0.5`, the same value.
        candidate.a = sse2::mul(add(LEGACY_MIX_ALPHA, color.a, self.a), 0.5);
        Ok(candidate)
    }

    /// `void ToHSL( double& aOutHue, double& aOutSaturation, double& aOutLightness ) const`, as
    /// `(hue, saturation, lightness)`.
    ///
    /// The final `while( aOutHue < 0.0 ) aOutHue += 360.0` never repeats: the hue before it is
    /// NaN or at least 300. It is ported with the same refusals as `FromHSV`'s loop anyway.
    pub fn to_hsl(&self) -> GalResult<(f64, f64, f64)> {
        let min = std_min(self.r, std_min(self.g, self.b));
        let max = std_max(self.r, std_max(self.g, self.b));
        let diff = sse2::sub(max, min);
        // `/ 2.0` is compiled as `* 0.5`, the same value.
        let lightness = sse2::mul(add(TO_HSL_SUM, max, min), 0.5);
        let saturation = if lightness == 0.0 || lightness >= 1.0 {
            0.0
        } else {
            // `2.0 * aOutLightness` is compiled as `aOutLightness + aOutLightness`.
            let twice = sse2::add(lightness, lightness);
            sse2::div(diff, sse2::sub(1.0, sse2::abs(sse2::sub(twice, 1.0))))
        };
        let hue = if diff <= 0.0 {
            0.0
        } else if max == self.r {
            sse2::div(sse2::sub(self.g, self.b), diff)
        } else if max == self.g {
            sse2::add(sse2::div(sse2::sub(self.b, self.r), diff), 2.0)
        } else {
            sse2::add(sse2::div(sse2::sub(self.r, self.g), diff), 4.0)
        };
        let degrees = sse2::mul(hue, 60.0);
        let mut out_hue = if hue > 0.0 {
            degrees
        } else {
            sse2::add(degrees, 360.0)
        };
        if out_hue < 0.0 && sse2::add(out_hue, 360.0) == out_hue {
            return Err(GalError::Undefined {
                operation: "while( aOutHue < 0.0 ) aOutHue += 360.0",
            });
        }
        if out_hue < -HUE_LOOP_BOUND {
            return Err(GalError::Limit {
                operation: "while( aOutHue < 0.0 ) aOutHue += 360.0",
            });
        }
        while out_hue < 0.0 {
            out_hue = sse2::add(out_hue, 360.0);
        }
        Ok((out_hue, saturation, lightness))
    }

    /// `void FromHSL( double aInHue, double aInSaturation, double aInLightness )`: defined for
    /// every input.
    pub fn from_hsl(&mut self, hue: f64, saturation: f64, lightness: f64) {
        // `2.0 * aInLightness` is compiled as `aInLightness + aInLightness`.
        let twice = sse2::add(lightness, lightness);
        let p = mul(
            FROM_HSL_P,
            sse2::sub(1.0, sse2::abs(sse2::sub(twice, 1.0))),
            saturation,
        );
        let scaled_hue = sse2::div(hue, 60.0);
        let q = mul(
            FROM_HSL_Q,
            p,
            sse2::sub(1.0, sse2::abs(sse2::sub(fprem_by_two(scaled_hue), 1.0))),
        );
        // `P / 2.0` is compiled as `0.5 * P`, the same value.
        let base = sse2::sub(lightness, sse2::mul(0.5, p));
        let plus = |term: f64| add(FROM_HSL_CHANNEL, base, term);
        let (r, g, b) = if scaled_hue < 1.0 {
            (plus(p), plus(q), base)
        } else if scaled_hue < 2.0 {
            (plus(q), plus(p), base)
        } else if scaled_hue < 3.0 {
            (base, plus(p), plus(q))
        } else if scaled_hue < 4.0 {
            (base, plus(q), plus(p))
        } else if scaled_hue < 5.0 {
            (plus(q), base, plus(p))
        } else {
            (plus(p), base, plus(q))
        };
        self.r = r;
        self.g = g;
        self.b = b;
        self.m_text = None;
    }

    /// `COLOR4D& Saturate( double aFactor )`: unchanged when r, g and b are equal, otherwise
    /// `ToHSV( h, s, v, true )` and `FromHSV( h, aFactor, 1.0 )`.
    pub fn saturate(&mut self, factor: f64) -> GalResult<&mut Self> {
        if self.r == self.g && self.r == self.b {
            return Ok(self);
        }
        let (hue, _, _) = self.to_hsv(true);
        self.from_hsv(hue, factor, 1.0)?;
        Ok(self)
    }

    /// `COLOR4D& Desaturate()`: unchanged when r, g and b are equal, otherwise `ToHSL( h, s, l )`
    /// and `FromHSL( h, 0.0, l )`.
    pub fn desaturate(&mut self) -> GalResult<&mut Self> {
        if self.r == self.g && self.r == self.b {
            return Ok(self);
        }
        let (hue, _, lightness) = self.to_hsl()?;
        self.from_hsl(hue, 0.0, lightness);
        Ok(self)
    }

    /// `void ToHSV( double& aOutHue, double& aOutSaturation, double& aOutValue,
    /// bool aAlwaysDefineHue = false ) const`, as `(hue, saturation, value)`; pass `false` for
    /// the default argument. An undefined hue is `NAN` (`0x7ff8_0000_0000_0000`) unless
    /// `aAlwaysDefineHue`, then 0.0.
    pub fn to_hsv(&self, always_define_hue: bool) -> (f64, f64, f64) {
        let undefined_hue = if always_define_hue {
            0.0
        } else {
            f64::from_bits(0x7ff8_0000_0000_0000)
        };
        let (r, g, b) = (self.r, self.g, self.b);
        let mut min = if r < g { r } else { g };
        min = if min < b { min } else { b };
        let mut max = if r > g { r } else { g };
        max = if max > b { max } else { b };
        let value = max;
        let delta = sse2::sub(max, min);
        let positive = max > 0.0;
        if !positive {
            // For black (r = g = b = 0) the saturation is 0.
            return (undefined_hue, 0.0, value);
        }
        let saturation = sse2::div(delta, max);
        let hue = if delta != 0.0 {
            let mut hue = if r >= max {
                sse2::div(sse2::sub(g, b), delta)
            } else if g >= max {
                sse2::add(sse2::div(sse2::sub(b, r), delta), 2.0)
            } else {
                sse2::add(sse2::div(sse2::sub(r, g), delta), 4.0)
            };
            hue = sse2::mul(hue, 60.0);
            if hue < 0.0 {
                hue = sse2::add(hue, 360.0);
            }
            hue
        } else {
            undefined_hue
        };
        (hue, saturation, value)
    }

    /// `void FromHSV( double aInH, double aInS, double aInV )`. With `aInS <= 0.0` r, g and b
    /// become `aInV` and the text is kept; otherwise the hue is reduced below 360 by repeated
    /// subtraction, divided by 60 and truncated to `int` (undefined out of range or NaN), and the
    /// channels follow the sextant; the text is cleared.
    pub fn from_hsv(&mut self, hue: f64, saturation: f64, value: f64) -> GalResult<()> {
        if saturation <= 0.0 {
            self.r = value;
            self.g = value;
            self.b = value;
            return Ok(());
        }
        let mut hh = hue;
        if hh >= 360.0 {
            if sse2::sub(hh, 360.0) == hh {
                return Err(GalError::Undefined {
                    operation: "while( hh >= 360.0 ) hh -= 360.0",
                });
            }
            if hh > HUE_LOOP_BOUND {
                return Err(GalError::Limit {
                    operation: "while( hh >= 360.0 ) hh -= 360.0",
                });
            }
            while hh >= 360.0 {
                hh = sse2::sub(hh, 360.0);
            }
        }
        hh = sse2::div(hh, 60.0);
        let i = to_int(hh, "(int) hh")?;
        let ff = sse2::sub(hh, f64::from(i));
        let p = mul(FROM_HSV_VALUE, value, sse2::sub(1.0, saturation));
        let q = mul(
            FROM_HSV_VALUE,
            value,
            sse2::sub(1.0, mul(FROM_HSV_S_FF, saturation, ff)),
        );
        let t = mul(
            FROM_HSV_VALUE,
            value,
            sse2::sub(
                1.0,
                mul(FROM_HSV_S_ONE_MINUS_FF, saturation, sse2::sub(1.0, ff)),
            ),
        );
        let (r, g, b) = match i {
            0 => (value, t, p),
            1 => (q, value, p),
            2 => (p, value, t),
            3 => (p, q, value),
            4 => (t, p, value),
            _ => (value, p, q),
        };
        self.r = r;
        self.g = g;
        self.b = b;
        self.m_text = None;
        Ok(())
    }

    /// `double Distance( const COLOR4D& other ) const`: the sum of the squared channel
    /// differences, r, g, then b.
    pub fn distance(&self, other: &Self) -> f64 {
        let square = |x: f64, y: f64| {
            let d = sse2::sub(x, y);
            sse2::mul(d, d)
        };
        let [first, second] = DISTANCE_SITES;
        add(
            second,
            add(first, square(self.r, other.r), square(self.g, other.g)),
            square(self.b, other.b),
        )
    }

    /// `int Compare( const COLOR4D& aRhs ) const`: with a text on either side, -1 when this
    /// text (empty without one) is less than the other's and 1 otherwise; else -1 or 1 at the
    /// first unequal channel of r, g, b, a, and 0.
    pub fn compare(&self, rhs: &Self) -> i32 {
        if self.m_text.is_some() || rhs.m_text.is_some() {
            return if text_of(self) < text_of(rhs) { -1 } else { 1 };
        }
        for (x, y) in [
            (self.r, rhs.r),
            (self.g, rhs.g),
            (self.b, rhs.b),
            (self.a, rhs.a),
        ] {
            if x != y {
                return if x < y { -1 } else { 1 };
            }
        }
        0
    }

    /// `double RelativeLuminance() const` (WCAG 2.1).
    pub fn relative_luminance(&self) -> f64 {
        self.luminance(RELATIVE_LUMINANCE_SITES)
    }

    fn luminance(&self, sites: [Dst; 2]) -> f64 {
        let cr = linear(self.r);
        let cg = linear(self.g);
        let cb = linear(self.b);
        let [first, second] = sites;
        add(
            second,
            add(first, sse2::mul(0.2126, cr), sse2::mul(0.7152, cg)),
            sse2::mul(0.0722, cb),
        )
    }

    /// `static double ContrastRatio( const COLOR4D& aLeft, const COLOR4D& aRight )` (WCAG 2.1):
    /// the larger relative luminance plus 0.05 over the smaller plus 0.05. `aLeft`'s luminance is
    /// the out-of-line `RelativeLuminance`; `aRight`'s is the compiler's inline copy.
    pub fn contrast_ratio(left: &Self, right: &Self) -> f64 {
        let a = left.relative_luminance();
        let b = right.luminance(CONTRAST_INLINE_LUMINANCE_SITES);
        if a > b {
            sse2::div(sse2::add(a, 0.05), sse2::add(b, 0.05))
        } else {
            sse2::div(sse2::add(b, 0.05), sse2::add(a, 0.05))
        }
    }

    /// `static EDA_COLOR_T FindNearestLegacyColor( int aR, int aG, int aB )`: the index of the
    /// first `colorRefs()` entry with the least squared distance among those no channel of
    /// which is below the target's (`BLACK` if none). Undefined when an `int` operation of the
    /// distance overflows for any entry.
    pub fn find_nearest_legacy_color(red: i32, green: i32, blue: i32) -> GalResult<EdaColor> {
        const OPERATION: &str = "int distance in FindNearestLegacyColor";
        let overflow = GalError::Undefined {
            operation: OPERATION,
        };
        let square = |target: i32, channel: u8| -> GalResult<i32> {
            let d = target.checked_sub(i32::from(channel)).ok_or(overflow)?;
            d.checked_mul(d).ok_or(overflow)
        };
        let mut candidate = EdaColor::BLACK;
        let mut nearest_distance = 255 * 255 * 3 + 1;
        for (index, c) in COLOR_REFS.iter().enumerate() {
            let distance = square(red, c.m_red)?
                .checked_add(square(green, c.m_green)?)
                .ok_or(overflow)?
                .checked_add(square(blue, c.m_blue)?)
                .ok_or(overflow)?;
            if distance < nearest_distance
                && i32::from(c.m_red) >= red
                && i32::from(c.m_green) >= green
                && i32::from(c.m_blue) >= blue
            {
                nearest_distance = distance;
                candidate = i32::try_from(index)
                    .ok()
                    .and_then(EdaColor::from_underlying)
                    .ok_or(overflow)?;
            }
        }
        Ok(candidate)
    }

    /// `COLOR4D& FromCSSRGBA( int aRed, int aGreen, int aBlue, double aAlpha = 1.0 )`: each
    /// channel clamped to 0-255 over 255.0, alpha `std::clamp( aAlpha, 0.0, 1.0 )` (a NaN is
    /// kept), no text; returns `*this`.
    pub fn from_css_rgba(&mut self, red: i32, green: i32, blue: i32, alpha: f64) -> &mut Self {
        let channel = |x: i32| sse2::div(f64::from(x.clamp(0, 255)), 255.0);
        self.r = channel(red);
        self.g = channel(green);
        self.b = channel(blue);
        // std::clamp( v, lo, hi ) is ( v < lo ) ? lo : ( hi < v ) ? hi : v, which f64::clamp
        // evaluates in the same order: a NaN (signalling or not) and -0.0 are returned unchanged.
        self.a = alpha.clamp(0.0, 1.0);
        self.m_text = None;
        self
    }

    /// `bool operator==( const COLOR4D& lhs, const COLOR4D& rhs )`: with a text on either side,
    /// the texts (empty without one) are equal; else a, r, g and b are equal.
    pub fn equals(lhs: &Self, rhs: &Self) -> bool {
        if lhs.m_text.is_some() || rhs.m_text.is_some() {
            return text_of(lhs) == text_of(rhs);
        }
        lhs.a == rhs.a && lhs.r == rhs.r && lhs.g == rhs.g && lhs.b == rhs.b
    }

    /// `bool operator!=( const COLOR4D& lhs, const COLOR4D& rhs )`: `!( lhs == rhs )`.
    pub fn not_equals(lhs: &Self, rhs: &Self) -> bool {
        !Self::equals(lhs, rhs)
    }

    /// `bool operator<( const COLOR4D& lhs, const COLOR4D& rhs )`: with a text on either side,
    /// the texts' `wxString` order; else at the first unequal channel of r, g, b, its `<`, and
    /// finally `lhs.a < rhs.a`.
    pub fn less_than(lhs: &Self, rhs: &Self) -> bool {
        if lhs.m_text.is_some() || rhs.m_text.is_some() {
            return text_of(lhs) < text_of(rhs);
        }
        for (x, y) in [(lhs.r, rhs.r), (lhs.g, rhs.g), (lhs.b, rhs.b)] {
            if x != y {
                return x < y;
            }
        }
        lhs.a < rhs.a
    }

    /// `std::ostream& operator<<( std::ostream& aStream, COLOR4D const& aColor )`: the text
    /// when there is one, otherwise `ToCSSString()`, through wxWidgets' `operator<<( ostream&,
    /// const wxString& )` (the accepted [`insert_wx_string`]), in `context`.
    pub fn stream_insert<H: StreamHost>(
        out: &mut OStream<H>,
        color: &Self,
        context: CallContext,
        on_assert: &mut ConvOnAssert<'_>,
    ) -> Result<(), StreamInsertError<H::Exception>> {
        check_resources(out).map_err(|e| StreamInsertError::Stream(FontStreamError::Stream(e)))?;
        match &color.m_text {
            Some(text) => insert_wx_string(out, text, context, on_assert),
            None => {
                let css = color.to_css_string().map_err(StreamInsertError::Gal)?;
                insert_wx_string(out, &css, context, on_assert)
            }
        }
        .map_err(StreamInsertError::Stream)
    }

    /// `void to_json( nlohmann::json& aJson, const COLOR4D& aColor )`: `aJson` becomes the
    /// string `m_text->ToStdString()` when there is a text, otherwise
    /// `ToCSSString().ToStdString()`. Returns the bytes of that `std::string`.
    pub fn to_json(&self) -> GalResult<Vec<u8>> {
        Ok(match &self.m_text {
            Some(text) => to_std_string(text.units()),
            None => to_std_string(self.to_css_string()?.units()),
        })
    }

    /// `void from_json( const nlohmann::json& aJson, COLOR4D& aColor )`:
    /// `aColor.SetFromWxString( aJson.get<std::string>() )`, its result ignored. A value that is
    /// not a string throws `type_error` 302 ("type must be string, but is ..."), returned as the
    /// inner error with `aColor` unchanged.
    pub fn from_json(
        json: &JsonValue<'_>,
        color: &mut Self,
        host: &mut dyn WxColourHost,
    ) -> GalResult<Result<(), JsonTypeError>> {
        let JsonValue::String(bytes) = json else {
            return Ok(Err(JsonTypeError {
                id: 302,
                what: format!(
                    "[json.exception.type_error.302] type must be string, but is {}",
                    json.type_name()
                ),
            }));
        };
        let text = from_std_string(bytes)?;
        color.set_from_wx_string(&text, host)?;
        Ok(Ok(()))
    }
}

/// `( c.m_text ? *c.m_text : wxString() )` as units.
fn text_of(color: &Color4D) -> &[WChar] {
    color.m_text.as_deref().map_or(&[], WxString::units)
}

#[cfg(test)]
#[path = "color4d_source_tests.rs"]
mod tests;

#[cfg(test)]
mod from_std_string_bound_tests {
    use super::*;

    /// A caller-sized ASCII string past the wxString bound is a typed allocation error, not a
    /// panic (review of PR #144: the widening allocation ran before the bound).
    #[test]
    fn an_oversized_ascii_string_is_an_allocation_error() {
        let Ok(bytes) = (|| -> Result<Vec<u8>, alloc::collections::TryReserveError> {
            let mut v = Vec::new();
            v.try_reserve_exact(kicad_map_helpers::MAX_UNITS + 1)?;
            v.resize(kicad_map_helpers::MAX_UNITS + 1, b'a');
            Ok(v)
        })() else {
            return;
        };
        assert!(matches!(from_std_string(&bytes), Err(GalError::Alloc)));
        let at_bound = bytes
            .get(..kicad_map_helpers::MAX_UNITS)
            .unwrap_or_default();
        assert!(from_std_string(at_bound).is_ok());
    }
}
