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

use crate::{PropertiesError, PropertiesResult, WxString};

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
