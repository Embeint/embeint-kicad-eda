// SPDX-License-Identifier: GPL-3.0-or-later
//! Minimum `wxAny` model (wxWidgets 3.2, `include/wx/any.h`) for the property bodies.
//!
//! A `wxAny` holds its value in a buffer together with a value type, `m_type`. Several C++
//! types share one value type and are stored converted to its base type:
//!
//! | C++ type stored | value type | held as |
//! | --- | --- | --- |
//! | `signed char`, `short`, `int`, `long`, `long long` | `wxAnyValueTypeImplInt` | `wxAnyBaseIntType` (`long long`) |
//! | `unsigned char`, ..., `unsigned long long` | `wxAnyValueTypeImplUint` | `wxAnyBaseUintType` (`unsigned long long`) |
//! | `float`, `double` | `wxAnyValueTypeImplDouble` | `double` |
//! | `bool`, `wxString`, `std::optional<int>`, `std::optional<double>` | one each | themselves |
//! | `EDA_ANGLE`, `KIGFX::COLOR4D`, an enum (`ENUM_TO_WXANY`) | one each | themselves |
//!
//! `CheckType<T>()` is `wxAnyValueTypeImpl<T>::IsSameClass( m_type )`, which compares the
//! value types' `typeid`, so it is true for every C++ type sharing `T`'s value type: a `wxAny`
//! holding a `long` passes `CheckType<int>()`, and one holding a `float` passes
//! `CheckType<double>()`. `As<T>()` (`RawAs<T>()` for every type but `wxString`) reads the
//! buffer as `T`'s value type and casts it to `T`; for a value of another value type it calls
//! `wxFAIL_MSG` and then reads the buffer as the wrong type, which is undefined, so
//! [`WxAny::as_`] refuses it with [`PropertiesError::Undefined`].
//!
//! Only the value types the property bodies here can meet are modelled ([`WxAny`]); a
//! `wxAny` holding anything else (`const char*`, a `wxVariantData`, another class) is not
//! represented. The `long` row is the LP64 reference (64-bit `long`).
//!
//! # Conversions
//!
//! `GetAs( T* )` ([`WxAny::get_as`]) copies a value of `T`'s value type and otherwise asks the
//! held value type's `ConvertValue` for one ([`WxAny::convert_value`], ported from wx 3.2.4
//! `src/common/any.cpp` and, for an enum, the `DECLARE_ENUM_TO_WXANY` body of
//! `include/properties/property.h`). The formatting and parsing a few conversions call
//! (`wxString::FromCDouble`, `ToLongLong`, `ToULongLong`, `ToCDouble`) are wx library code
//! no unit ports; those conversions return a typed deferral naming [`WX_INTERNALS_UNIT`].

use kicad_gal::color4d::Color4D;
use kicad_math::eda_angle::EdaAngle;

use crate::pg_choices::PgChoices;
use crate::{unported, PropertiesError, PropertiesResult, WChar, WxString};

/// The owner named by a deferred wx library internal (`wxString::FromCDouble` and the string
/// parsers): no unit ports wxWidgets, and the call is reached from this unit's own bodies, as
/// the accepted `wxOnAssert` host deferral of unit p002 is.
pub const WX_INTERNALS_UNIT: &str = crate::P001_UNIT;

/// A `KIGFX::COLOR4D` held by a `wxAny` (heap storage; a copy shares `m_text`).
///
/// Equality compares the components' bits and the text, for observation only (COLOR4D's own
/// `operator==` is not this).
#[derive(Clone, Debug)]
pub struct AnyColor4D(pub Color4D);

impl PartialEq for AnyColor4D {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.0, &other.0);
        a.r.to_bits() == b.r.to_bits()
            && a.g.to_bits() == b.g.to_bits()
            && a.b.to_bits() == b.b.to_bits()
            && a.a.to_bits() == b.a.to_bits()
            && a.m_text.as_deref() == b.m_text.as_deref()
    }
}

/// A value of an enum type registered with `ENUM_TO_WXANY( type )`, which gives the enum its own
/// value type: the type (by its type-info name) and the value in the underlying type, widened
/// to `i64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumAny {
    /// The enum's type-info name (its identity, as `typeid` of its value type).
    pub type_name: &'static str,
    /// The value, `static_cast<long long>( value )`.
    pub value: i64,
}

/// One enum type's `ENUM_MAP<T>::Instance()`, as the `DECLARE_ENUM_TO_WXANY` conversion reads
/// it.
pub trait ErasedEnumMap {
    /// `IsValueDefined( value )`.
    fn is_value_defined(&self, value: i64) -> bool;
    /// `GetUndefined()`, widened.
    fn get_undefined(&self) -> i64;
    /// `ToString( value )`, copied.
    fn to_string(&self, value: i64) -> PropertiesResult<WxString>;
    /// `static_cast<int>( value )`.
    fn to_int(&self, value: i64) -> i32;
    /// `Choices()`.
    fn choices(&self) -> &PgChoices;
}

/// The host's `ENUM_MAP<T>::Instance()` function-local statics (a portable crate holds no
/// statics), by the type-info name of `T`.
pub trait EnumMaps {
    /// `ENUM_MAP<T>::Instance()`, constructed on its first call; `None` for a type the host
    /// does not provide.
    fn instance(&mut self, type_name: &'static str) -> Option<&dyn ErasedEnumMap>;
    /// Whether `T`'s `wxAny` value type is the one `ENUM_TO_WXANY( T )` declares (otherwise it
    /// is the generic `wxAnyValueTypeImplBase<T>`, which converts to nothing).
    fn converts(&self, type_name: &'static str) -> bool;
}

/// No `ENUM_MAP` and no `ENUM_TO_WXANY` type.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEnums;

impl EnumMaps for NoEnums {
    fn instance(&mut self, _type_name: &'static str) -> Option<&dyn ErasedEnumMap> {
        None
    }
    fn converts(&self, _type_name: &'static str) -> bool {
        false
    }
}

/// A `wxAny` value type (`wxAnyValueType`), the identity `CheckType` compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueClass {
    /// `wxAnyNullValueType`.
    Null,
    /// `wxAnyValueTypeImplInt`.
    Int,
    /// `wxAnyValueTypeImplUint`.
    Uint,
    /// `wxAnyValueTypeImplDouble`.
    Double,
    /// `wxAnyValueTypeImpl<bool>`.
    Bool,
    /// `wxAnyValueTypeImplwxString`.
    String,
    /// `wxAnyValueTypeImpl<std::optional<int>>`.
    OptionalInt,
    /// `wxAnyValueTypeImpl<std::optional<double>>`.
    OptionalDouble,
    /// `wxAnyValueTypeImpl<EDA_ANGLE>`.
    EdaAngle,
    /// `wxAnyValueTypeImpl<KIGFX::COLOR4D>`.
    Color4D,
    /// `wxAnyValueTypeImpl<E>` of an enum `E`, by its type-info name.
    Enum(&'static str),
}

/// The value of a `wxAny`, by value type.
#[derive(Debug, PartialEq)]
pub enum WxAny {
    /// `wxAny()`: the null value type (`IsNull()`).
    Null,
    /// A signed integer of any width, held as `long long`.
    Int(i64),
    /// An unsigned integer of any width, held as `unsigned long long`.
    Uint(u64),
    /// A `float` or `double`, held as `double`.
    Double(f64),
    /// A `bool`.
    Bool(bool),
    /// A `wxString`.
    String(WxString),
    /// A `std::optional<int>`.
    OptionalInt(Option<i32>),
    /// A `std::optional<double>`.
    OptionalDouble(Option<f64>),
    /// An `EDA_ANGLE`.
    EdaAngle(EdaAngle),
    /// A `KIGFX::COLOR4D`.
    Color4D(AnyColor4D),
    /// An enum registered with `ENUM_TO_WXANY`.
    Enum(EnumAny),
}

impl WxAny {
    /// `wxAny( float )`: `wxAnyValueTypeImpl<float>::SetValue` stores
    /// `static_cast<double>( value )`, the x86-64 `cvtss2sd` conversion. It is exact for every
    /// non-NaN value; a NaN keeps its sign and payload (shifted into the double's fraction)
    /// and becomes quiet. That is written out on the bits because Rust leaves the NaN payload
    /// of a float conversion unspecified.
    pub fn from_f32(value: f32) -> Self {
        Self::Double(widen_f32(value))
    }

    /// The held value type.
    pub fn class(&self) -> ValueClass {
        match self {
            Self::Null => ValueClass::Null,
            Self::Int(_) => ValueClass::Int,
            Self::Uint(_) => ValueClass::Uint,
            Self::Double(_) => ValueClass::Double,
            Self::Bool(_) => ValueClass::Bool,
            Self::String(_) => ValueClass::String,
            Self::OptionalInt(_) => ValueClass::OptionalInt,
            Self::OptionalDouble(_) => ValueClass::OptionalDouble,
            Self::EdaAngle(_) => ValueClass::EdaAngle,
            Self::Color4D(_) => ValueClass::Color4D,
            Self::Enum(e) => ValueClass::Enum(e.type_name),
        }
    }

    /// The copy constructor (`wxAny( const wxAny& )`), with a refused string copy reported.
    pub fn try_clone(&self) -> PropertiesResult<Self> {
        Ok(match self {
            Self::Null => Self::Null,
            Self::Int(v) => Self::Int(*v),
            Self::Uint(v) => Self::Uint(*v),
            Self::Double(v) => Self::Double(*v),
            Self::Bool(v) => Self::Bool(*v),
            Self::String(v) => Self::String(v.try_clone().map_err(|_| PropertiesError::Alloc {
                upstream: "wxAny::wxAny(const wxAny&)",
            })?),
            Self::OptionalInt(v) => Self::OptionalInt(*v),
            Self::OptionalDouble(v) => Self::OptionalDouble(*v),
            Self::EdaAngle(v) => Self::EdaAngle(*v),
            Self::Color4D(v) => Self::Color4D(v.clone()),
            Self::Enum(v) => Self::Enum(*v),
        })
    }

    /// `m_type->ConvertValue( m_buffer, dstType, dst )`: the value converted to the value type
    /// `dst`, or `None` where `ConvertValue` returns false. [`Self::get_as`] calls it for a
    /// `dst` other than the held value type.
    pub fn convert_value(
        &self,
        dst: ValueClass,
        enums: &mut dyn EnumMaps,
    ) -> PropertiesResult<Option<Self>> {
        Ok(match self {
            // wxAnyValueTypeImplInt::ConvertValue.
            Self::Int(value) => match dst {
                ValueClass::String => {
                    Some(Self::String(decimal(value.unsigned_abs(), *value < 0)?))
                }
                ValueClass::Uint => u64::try_from(*value).ok().map(Self::Uint),
                // static_cast<double>( long long ): round to nearest, as Rust's `as`.
                ValueClass::Double => Some(Self::Double(*value as f64)),
                ValueClass::Bool => Some(Self::Bool(*value != 0)),
                _ => None,
            },
            // wxAnyValueTypeImplUint::ConvertValue.
            Self::Uint(value) => match dst {
                ValueClass::String => Some(Self::String(decimal(*value, false)?)),
                ValueClass::Int => i64::try_from(*value).ok().map(Self::Int),
                ValueClass::Double => Some(Self::Double(*value as f64)),
                ValueClass::Bool => Some(Self::Bool(*value != 0)),
                _ => None,
            },
            // wxAnyValueTypeImpl<bool>::ConvertValue.
            Self::Bool(value) => match dst {
                ValueClass::Int => Some(Self::Int(i64::from(*value))),
                ValueClass::Uint => Some(Self::Uint(u64::from(*value))),
                ValueClass::String => Some(Self::String(crate::literal(
                    if *value { "true" } else { "false" },
                    "wxAnyValueTypeImpl<bool>::ConvertValue",
                )?)),
                _ => None,
            },
            // wxAnyValueTypeImplDouble::ConvertValue.
            Self::Double(value) => match dst {
                ValueClass::Int => {
                    // UseIntMinF and UseIntMaxF are -2^63 and 2^63; NaN passes both tests.
                    if *value < -9_223_372_036_854_775_808.0
                        || *value > 9_223_372_036_854_775_808.0
                    {
                        None
                    } else {
                        // wxAnyValueTypeImplUint::SetValue( static_cast<wxAnyBaseUintType>(
                        // value ), dst ), then read as long long: the same 64 bits.
                        Some(Self::Int(double_to_u64(*value)? as i64))
                    }
                }
                ValueClass::Uint => {
                    // UseUintMaxF is 2^64.
                    if *value < 0.0 || *value > 18_446_744_073_709_551_616.0 {
                        None
                    } else {
                        Some(Self::Uint(double_to_u64(*value)?))
                    }
                }
                ValueClass::String => {
                    // UNPORTED(include.properties.application.ui.p001): wxString::FromCDouble
                    return unported("wxString::FromCDouble(double, int)", WX_INTERNALS_UNIT);
                }
                _ => None,
            },
            // wxAnyConvertString.
            Self::String(value) => match dst {
                ValueClass::Int => {
                    // UNPORTED(include.properties.application.ui.p001): wxString::ToLongLong
                    return unported(
                        "wxString::ToLongLong(wxLongLong_t*, int)",
                        WX_INTERNALS_UNIT,
                    );
                }
                ValueClass::Uint => {
                    // UNPORTED(include.properties.application.ui.p001): wxString::ToULongLong
                    return unported(
                        "wxString::ToULongLong(wxULongLong_t*, int)",
                        WX_INTERNALS_UNIT,
                    );
                }
                ValueClass::Double => {
                    // UNPORTED(include.properties.application.ui.p001): wxString::ToCDouble
                    return unported("wxString::ToCDouble(double*)", WX_INTERNALS_UNIT);
                }
                ValueClass::Bool => string_to_bool(value),
                _ => None,
            },
            // DECLARE_ENUM_TO_WXANY( type )::ConvertValue (include/properties/property.h).
            Self::Enum(e) if !enums.converts(e.type_name) => None,
            Self::Enum(e) => match enums.instance(e.type_name) {
                None => {
                    return Err(PropertiesError::Undefined {
                        upstream: "ENUM_MAP<T>::Instance() of a type the host does not provide",
                    })
                }
                Some(conv) => {
                    if !conv.is_value_defined(e.value) && e.value != conv.get_undefined() {
                        None
                    } else if dst == ValueClass::String {
                        Some(Self::String(conv.to_string(e.value)?))
                    } else if dst == ValueClass::Int {
                        Some(Self::Int(i64::from(conv.to_int(e.value))))
                    } else {
                        None
                    }
                }
            },
            // wxAnyNullValueType and wxAnyValueTypeImplBase<T>: no conversion.
            Self::Null
            | Self::OptionalInt(_)
            | Self::OptionalDouble(_)
            | Self::EdaAngle(_)
            | Self::Color4D(_) => None,
        })
    }

    /// `GetAs( T* )` for a `T` of value type `dst`: a copy of the held value when it has that
    /// value type (the caller casts it to `T`), otherwise [`Self::convert_value`]. `None` is
    /// `false`. No `T` has the null value type, so a null `wxAny` always converts.
    pub fn get_as(
        &self,
        dst: ValueClass,
        enums: &mut dyn EnumMaps,
    ) -> PropertiesResult<Option<Self>> {
        if self.class() == dst && dst != ValueClass::Null {
            self.try_clone().map(Some)
        } else {
            self.convert_value(dst, enums)
        }
    }

    /// `CheckType<T>()`.
    pub fn check_type<T: WxAnyType>(&self) -> bool {
        T::is_same_class(self)
    }

    /// `As<T>()`, refused where it would read the buffer as another type.
    pub fn as_<T: WxAnyType>(&self) -> PropertiesResult<T> {
        T::raw_as(self).ok_or(PropertiesError::Undefined {
            upstream: T::AS_SYMBOL,
        })
    }
}

/// `wxLongLong( value ).ToString()` / `wxULongLong( value ).ToString()`: the decimal digits,
/// `'-'` first for a negative value, `"0"` for zero.
fn decimal(magnitude: u64, negative: bool) -> PropertiesResult<WxString> {
    const UPSTREAM: &str = "wxLongLong::ToString";
    let mut digits: alloc::vec::Vec<WChar> = alloc::vec::Vec::new();
    digits
        .try_reserve_exact(21)
        .map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })?;
    let mut rest = magnitude;
    loop {
        digits.push(WChar::from(b'0') + (rest % 10) as WChar);
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if negative {
        digits.push(WChar::from(b'-'));
    }
    digits.reverse();
    WxString::from_units(&digits).map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })
}

/// `static_cast<wxAnyBaseUintType>( value )`, defined only when the truncated value is in
/// `[0, 2^64)` ([conv.fpint]); NaN and every other value are undefined.
fn double_to_u64(value: f64) -> PropertiesResult<u64> {
    if value > -1.0 && value < 18_446_744_073_709_551_616.0 {
        Ok(value as u64)
    } else {
        Err(PropertiesError::Undefined {
            upstream: "static_cast<wxAnyBaseUintType>( double ) of a value out of range",
        })
    }
}

/// The `bool` branch of `wxAnyConvertString`: `MakeLower()`, then "true", "yes", "1" or
/// "false", "no", "0". Only ASCII letters lower-case to those words' letters (the characters
/// lower-casing into ASCII are U+0130 and U+212A, to 'i' and 'k'), so ASCII lower-casing
/// decides the comparison exactly.
fn string_to_bool(value: &WxString) -> Option<WxAny> {
    let lower = |c: WChar| -> WChar {
        if (0x41..=0x5a).contains(&c) {
            c + 0x20
        } else {
            c
        }
    };
    let is = |word: &str| -> bool {
        value.len() == word.len()
            && value
                .units()
                .iter()
                .zip(word.bytes())
                .all(|(&unit, byte)| lower(unit) == WChar::from(byte))
    };
    if is("true") || is("yes") || is("1") {
        Some(WxAny::Bool(true))
    } else if is("false") || is("no") || is("0") {
        Some(WxAny::Bool(false))
    } else {
        None
    }
}

/// `static_cast<double>( float )` on x86-64.
fn widen_f32(value: f32) -> f64 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u64::from(bits >> 31) << 63;
        let fraction = u64::from(bits & 0x007f_ffff) << 29;
        // The exponent is all ones; cvtss2sd sets the quiet bit of a signalling NaN.
        f64::from_bits(sign | 0x7ff8_0000_0000_0000 | fraction)
    } else {
        f64::from(value)
    }
}

/// A C++ type `T` for `wxAny::CheckType<T>()` and `wxAny::As<T>()`.
pub trait WxAnyType: Sized {
    /// The upstream `As<T>` refused when the value has another value type.
    const AS_SYMBOL: &'static str;
    /// `wxAnyValueTypeImpl<T>::IsSameClass( m_type )`.
    fn is_same_class(any: &WxAny) -> bool;
    /// `As<T>()` for a value of `T`'s value type, `None` for another.
    fn raw_as(any: &WxAny) -> Option<Self>;
}

impl WxAnyType for i32 {
    const AS_SYMBOL: &'static str = "wxAny::As<int> of a value that is not a signed integer";
    fn is_same_class(any: &WxAny) -> bool {
        matches!(any, WxAny::Int(_))
    }
    fn raw_as(any: &WxAny) -> Option<Self> {
        match any {
            // static_cast<int>( long long ): modulo 2^32 since C++20 ([conv.integral]).
            WxAny::Int(value) => Some(*value as i32),
            _ => None,
        }
    }
}

impl WxAnyType for f64 {
    const AS_SYMBOL: &'static str = "wxAny::As<double> of a value that is not a float or double";
    fn is_same_class(any: &WxAny) -> bool {
        matches!(any, WxAny::Double(_))
    }
    fn raw_as(any: &WxAny) -> Option<Self> {
        match any {
            WxAny::Double(value) => Some(*value),
            _ => None,
        }
    }
}

impl WxAnyType for Option<i32> {
    const AS_SYMBOL: &'static str =
        "wxAny::As<std::optional<int>> of a value that is not a std::optional<int>";
    fn is_same_class(any: &WxAny) -> bool {
        matches!(any, WxAny::OptionalInt(_))
    }
    fn raw_as(any: &WxAny) -> Option<Self> {
        match any {
            WxAny::OptionalInt(value) => Some(*value),
            _ => None,
        }
    }
}

impl WxAnyType for Option<f64> {
    const AS_SYMBOL: &'static str =
        "wxAny::As<std::optional<double>> of a value that is not a std::optional<double>";
    fn is_same_class(any: &WxAny) -> bool {
        matches!(any, WxAny::OptionalDouble(_))
    }
    fn raw_as(any: &WxAny) -> Option<Self> {
        match any {
            WxAny::OptionalDouble(value) => Some(*value),
            _ => None,
        }
    }
}
