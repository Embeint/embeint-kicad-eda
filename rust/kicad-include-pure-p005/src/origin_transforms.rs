// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/origin_transforms.h`: `ORIGIN_TRANSFORMS`, the display origin transforms of one axis.
//!
//! - `COORD_TYPES_T` is [`CoordTypes`].
//! - The eight virtual `ToDisplay`/`FromDisplay` overloads are the methods of
//!   [`OriginTransforms`]; their base bodies are in `common/origin_transforms.cpp`
//!   ([`COMMON_UI_P029`]), so [`OriginTransformsBase`] (the class itself) defers them.
//! - The public member templates `ToDisplayAbs`, `ToDisplayRel`, `FromDisplayAbs` and
//!   `FromDisplayRel( const T& )` are [`to_display_abs`], [`to_display_rel`],
//!   [`from_display_abs`] and [`from_display_rel`]: each default-constructs a `T`, then sets `x`
//!   and `y` (in that order) through the virtual overload chosen by the component type.
//! - The protected static templates (`ToDisplayRel( T, bool )`, `FromDisplayRel( T, bool )`,
//!   `ToDisplayAbs( T, int, bool )`, `FromDisplayAbs( T, int, bool )`) are
//!   [`to_display_rel_value`], [`from_display_rel_value`], [`to_display_abs_value`] and
//!   [`from_display_abs_value`], for the component types KiCad instantiates them with (`int`,
//!   `long long int`, `double`). A signed overflow of the subtraction or addition, and the
//!   negation of the most negative value, are undefined and refused.
//!
//! The destructor is defaulted and non-virtual; it has no effect.

use crate::{undefined, unported, Result, COMMON_UI_P029};
use kicad_math::eda_angle::EdaAngle;
use kicad_math::Vector2;

/// `enum COORD_TYPES_T`: unscoped, no fixed underlying type. Its enumerators are 0 to 4, so its
/// values are those of a 3-bit field, 0 to 7 ([dcl.enum]/8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CoordTypes(i32);

impl CoordTypes {
    /// `NOT_A_COORD`: a non-coordinate value, never transformed.
    pub const NOT_A_COORD: Self = Self(0);
    /// `ABS_X_COORD`: an absolute X coordinate.
    pub const ABS_X_COORD: Self = Self(1);
    /// `ABS_Y_COORD`: an absolute Y coordinate.
    pub const ABS_Y_COORD: Self = Self(2);
    /// `REL_X_COORD`: a relative X coordinate.
    pub const REL_X_COORD: Self = Self(3);
    /// `REL_Y_COORD`: a relative Y coordinate.
    pub const REL_Y_COORD: Self = Self(4);

    /// The enumerators in declaration order, with their names.
    pub const NAMED: &'static [(&'static str, Self)] = &[
        ("NOT_A_COORD", Self::NOT_A_COORD),
        ("ABS_X_COORD", Self::ABS_X_COORD),
        ("ABS_Y_COORD", Self::ABS_Y_COORD),
        ("REL_X_COORD", Self::REL_X_COORD),
        ("REL_Y_COORD", Self::REL_Y_COORD),
    ];

    /// The smallest value of the enumeration.
    pub const MIN: i32 = 0;
    /// The largest value of the enumeration.
    pub const MAX: i32 = 7;

    /// `static_cast<COORD_TYPES_T>( aValue )`, refused outside the enumeration's values.
    pub fn try_new(value: i32) -> Result<Self> {
        if (Self::MIN..=Self::MAX).contains(&value) {
            Ok(Self(value))
        } else {
            undefined("static_cast<ORIGIN_TRANSFORMS::COORD_TYPES_T>")
        }
    }

    /// The value as an `int` (the integral promotion).
    pub const fn value(self) -> i32 {
        self.0
    }
}

/// The virtual members of `ORIGIN_TRANSFORMS`. A subclass overrides some of them; the base
/// class's bodies are [`OriginTransformsBase`]'s. The `from_display_*` names keep the C++
/// `FromDisplay` overloads, which are member functions.
#[allow(clippy::wrong_self_convention)]
pub trait OriginTransforms {
    /// `virtual int ToDisplay( int aValue, COORD_TYPES_T aCoordType ) const`.
    fn to_display_int(&self, value: i32, coord_type: CoordTypes) -> Result<i32>;
    /// `virtual long long int ToDisplay( long long int aValue, COORD_TYPES_T aCoordType ) const`.
    fn to_display_long_long(&self, value: i64, coord_type: CoordTypes) -> Result<i64>;
    /// `virtual double ToDisplay( double aValue, COORD_TYPES_T aCoordType ) const`.
    fn to_display_double(&self, value: f64, coord_type: CoordTypes) -> Result<f64>;
    /// `virtual double ToDisplay( const EDA_ANGLE& aValue, COORD_TYPES_T aCoordType ) const`.
    fn to_display_angle(&self, value: &EdaAngle, coord_type: CoordTypes) -> Result<f64>;
    /// `virtual int FromDisplay( int aValue, COORD_TYPES_T aCoordType ) const`.
    fn from_display_int(&self, value: i32, coord_type: CoordTypes) -> Result<i32>;
    /// `virtual long long int FromDisplay( long long int aValue, COORD_TYPES_T aCoordType )
    /// const`.
    fn from_display_long_long(&self, value: i64, coord_type: CoordTypes) -> Result<i64>;
    /// `virtual double FromDisplay( double aValue, COORD_TYPES_T aCoordType ) const`.
    fn from_display_double(&self, value: f64, coord_type: CoordTypes) -> Result<f64>;
    /// `virtual EDA_ANGLE FromDisplay( const EDA_ANGLE& aValue, COORD_TYPES_T aCoordType )
    /// const`.
    fn from_display_angle(&self, value: &EdaAngle, coord_type: CoordTypes) -> Result<EdaAngle>;
}

/// `ORIGIN_TRANSFORMS` itself: the base bodies, defined in `common/origin_transforms.cpp`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OriginTransformsBase;

impl OriginTransforms for OriginTransformsBase {
    fn to_display_int(&self, _value: i32, _coord_type: CoordTypes) -> Result<i32> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::ToDisplay(int, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::ToDisplay(int, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }

    fn to_display_long_long(&self, _value: i64, _coord_type: CoordTypes) -> Result<i64> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::ToDisplay(long long, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::ToDisplay(long long, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }

    fn to_display_double(&self, _value: f64, _coord_type: CoordTypes) -> Result<f64> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::ToDisplay(double, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::ToDisplay(double, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }

    fn to_display_angle(&self, _value: &EdaAngle, _coord_type: CoordTypes) -> Result<f64> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::ToDisplay(const EDA_ANGLE&, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::ToDisplay(const EDA_ANGLE&, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }

    fn from_display_int(&self, _value: i32, _coord_type: CoordTypes) -> Result<i32> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::FromDisplay(int, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::FromDisplay(int, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }

    fn from_display_long_long(&self, _value: i64, _coord_type: CoordTypes) -> Result<i64> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::FromDisplay(long long, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::FromDisplay(long long, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }

    fn from_display_double(&self, _value: f64, _coord_type: CoordTypes) -> Result<f64> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::FromDisplay(double, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::FromDisplay(double, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }

    fn from_display_angle(&self, _value: &EdaAngle, _coord_type: CoordTypes) -> Result<EdaAngle> {
        // UNPORTED(common.application.ui.p029): ORIGIN_TRANSFORMS::FromDisplay(const EDA_ANGLE&, COORD_TYPES_T) const
        unported(
            "ORIGIN_TRANSFORMS::FromDisplay(const EDA_ANGLE&, COORD_TYPES_T) const",
            COMMON_UI_P029,
        )
    }
}

/// A component type of the templates: `int`, `long long int` or `double`.
pub trait OriginScalar: Copy {
    /// The `ToDisplay` overload overload resolution picks for this type.
    fn to_display<O: OriginTransforms + ?Sized>(
        transforms: &O,
        value: Self,
        coord_type: CoordTypes,
    ) -> Result<Self>;

    /// The `FromDisplay` overload overload resolution picks for this type.
    fn from_display<O: OriginTransforms + ?Sized>(
        transforms: &O,
        value: Self,
        coord_type: CoordTypes,
    ) -> Result<Self>;

    /// `aValue != static_cast<T>( 0 )`.
    fn is_nonzero(self) -> bool;

    /// `-aValue`, refused where it overflows.
    fn negate(self) -> Result<Self>;

    /// `aValue -= aUserOrigin` (the `int` converted to `T`), refused where it overflows.
    fn sub_origin(self, origin: i32) -> Result<Self>;

    /// `aValue += aUserOrigin` (the `int` converted to `T`), refused where it overflows.
    fn add_origin(self, origin: i32) -> Result<Self>;
}

impl OriginScalar for i32 {
    fn to_display<O: OriginTransforms + ?Sized>(t: &O, v: Self, c: CoordTypes) -> Result<Self> {
        t.to_display_int(v, c)
    }
    fn from_display<O: OriginTransforms + ?Sized>(t: &O, v: Self, c: CoordTypes) -> Result<Self> {
        t.from_display_int(v, c)
    }
    fn is_nonzero(self) -> bool {
        self != 0
    }
    fn negate(self) -> Result<Self> {
        match self.checked_neg() {
            Some(v) => Ok(v),
            None => undefined("-int overflow"),
        }
    }
    fn sub_origin(self, origin: i32) -> Result<Self> {
        match self.checked_sub(origin) {
            Some(v) => Ok(v),
            None => undefined("int -= int overflow"),
        }
    }
    fn add_origin(self, origin: i32) -> Result<Self> {
        match self.checked_add(origin) {
            Some(v) => Ok(v),
            None => undefined("int += int overflow"),
        }
    }
}

impl OriginScalar for i64 {
    fn to_display<O: OriginTransforms + ?Sized>(t: &O, v: Self, c: CoordTypes) -> Result<Self> {
        t.to_display_long_long(v, c)
    }
    fn from_display<O: OriginTransforms + ?Sized>(t: &O, v: Self, c: CoordTypes) -> Result<Self> {
        t.from_display_long_long(v, c)
    }
    fn is_nonzero(self) -> bool {
        self != 0
    }
    fn negate(self) -> Result<Self> {
        match self.checked_neg() {
            Some(v) => Ok(v),
            None => undefined("-long long overflow"),
        }
    }
    fn sub_origin(self, origin: i32) -> Result<Self> {
        match self.checked_sub(i64::from(origin)) {
            Some(v) => Ok(v),
            None => undefined("long long -= int overflow"),
        }
    }
    fn add_origin(self, origin: i32) -> Result<Self> {
        match self.checked_add(i64::from(origin)) {
            Some(v) => Ok(v),
            None => undefined("long long += int overflow"),
        }
    }
}

impl OriginScalar for f64 {
    fn to_display<O: OriginTransforms + ?Sized>(t: &O, v: Self, c: CoordTypes) -> Result<Self> {
        t.to_display_double(v, c)
    }
    fn from_display<O: OriginTransforms + ?Sized>(t: &O, v: Self, c: CoordTypes) -> Result<Self> {
        t.from_display_double(v, c)
    }
    fn is_nonzero(self) -> bool {
        // IEEE comparison: -0.0 equals 0.0, NaN differs from it.
        self != 0.0
    }
    fn negate(self) -> Result<Self> {
        // Negation flips the sign bit, of a NaN too.
        Ok(-self)
    }
    fn sub_origin(self, origin: i32) -> Result<Self> {
        // The int converts to double exactly.
        Ok(self - f64::from(origin))
    }
    fn add_origin(self, origin: i32) -> Result<Self> {
        Ok(self + f64::from(origin))
    }
}

/// `template<class T> T ToDisplayAbs( const T& aValue ) const`, for `T = VECTOR2<S>`.
pub fn to_display_abs<O: OriginTransforms + ?Sized, S: OriginScalar>(
    transforms: &O,
    value: &Vector2<S>,
) -> Result<Vector2<S>> {
    // `T displayValue;` default-constructs the vector; x is then set before y.
    let x = S::to_display(transforms, value.x, CoordTypes::ABS_X_COORD)?;
    let y = S::to_display(transforms, value.y, CoordTypes::ABS_Y_COORD)?;
    Ok(Vector2::new(x, y))
}

/// `template<class T> T ToDisplayRel( const T& aValue ) const`, for `T = VECTOR2<S>`.
pub fn to_display_rel<O: OriginTransforms + ?Sized, S: OriginScalar>(
    transforms: &O,
    value: &Vector2<S>,
) -> Result<Vector2<S>> {
    // `T displayValue;` default-constructs the vector; x is then set before y.
    let x = S::to_display(transforms, value.x, CoordTypes::REL_X_COORD)?;
    let y = S::to_display(transforms, value.y, CoordTypes::REL_Y_COORD)?;
    Ok(Vector2::new(x, y))
}

/// `template<class T> T FromDisplayAbs( const T& aValue ) const`, for `T = VECTOR2<S>`.
pub fn from_display_abs<O: OriginTransforms + ?Sized, S: OriginScalar>(
    transforms: &O,
    value: &Vector2<S>,
) -> Result<Vector2<S>> {
    // `T displayValue;` default-constructs the vector; x is then set before y.
    let x = S::from_display(transforms, value.x, CoordTypes::ABS_X_COORD)?;
    let y = S::from_display(transforms, value.y, CoordTypes::ABS_Y_COORD)?;
    Ok(Vector2::new(x, y))
}

/// `template<class T> T FromDisplayRel( const T& aValue ) const`, for `T = VECTOR2<S>`.
pub fn from_display_rel<O: OriginTransforms + ?Sized, S: OriginScalar>(
    transforms: &O,
    value: &Vector2<S>,
) -> Result<Vector2<S>> {
    // `T displayValue;` default-constructs the vector; x is then set before y.
    let x = S::from_display(transforms, value.x, CoordTypes::REL_X_COORD)?;
    let y = S::from_display(transforms, value.y, CoordTypes::REL_Y_COORD)?;
    Ok(Vector2::new(x, y))
}

/// `template<class T> inline static T ToDisplayRel( T aInternalValue, bool aInvertAxis )`
/// (protected).
pub fn to_display_rel_value<S: OriginScalar>(internal_value: S, invert_axis: bool) -> Result<S> {
    let mut display_value = internal_value;

    // Invert the direction if needed
    if invert_axis && display_value.is_nonzero() {
        display_value = display_value.negate()?;
    }

    Ok(display_value)
}

/// `template<class T> inline static T FromDisplayRel( T aDisplayValue, bool aInvertAxis )`
/// (protected).
pub fn from_display_rel_value<S: OriginScalar>(display_value: S, invert_axis: bool) -> Result<S> {
    let mut internal_value = display_value;

    // Invert the direction if needed
    if invert_axis && internal_value.is_nonzero() {
        internal_value = internal_value.negate()?;
    }

    Ok(internal_value)
}

/// `template<class T> inline static T ToDisplayAbs( T aInternalValue, int aUserOrigin,
/// bool aInvertAxis )` (protected).
pub fn to_display_abs_value<S: OriginScalar>(
    internal_value: S,
    user_origin: i32,
    invert_axis: bool,
) -> Result<S> {
    let mut display_value = internal_value;

    // Make the value relative to the internal origin
    display_value = display_value.sub_origin(user_origin)?;

    // Invert the direction if needed
    if invert_axis && display_value.is_nonzero() {
        display_value = display_value.negate()?;
    }

    Ok(display_value)
}

/// `template<class T> inline static T FromDisplayAbs( T aDisplayValue, int aUserOrigin,
/// bool aInvertAxis )` (protected).
pub fn from_display_abs_value<S: OriginScalar>(
    display_value: S,
    user_origin: i32,
    invert_axis: bool,
) -> Result<S> {
    let mut internal_value = display_value;

    // Invert the direction if needed
    if invert_axis && internal_value.is_nonzero() {
        internal_value = internal_value.negate()?;
    }

    // Make the value relative to the internal origin
    internal_value = internal_value.add_origin(user_origin)?;

    Ok(internal_value)
}
