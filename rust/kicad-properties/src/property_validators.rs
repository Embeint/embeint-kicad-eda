// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/properties/property_validators.h`: the standard validation errors and
//! `PROPERTY_VALIDATORS`, with the minimum co-ports they need.
//!
//! # Ported bodies
//!
//! Every body of the header: the constructors (with their default `EDA_DATA_TYPE`) and
//! `Format` of `VALIDATION_ERROR_TOO_LARGE<T>`, `VALIDATION_ERROR_TOO_SMALL<T>` and
//! `VALIDATION_ERROR_MSG`, and `PROPERTY_VALIDATORS::RangeIntValidator<Min, Max>`,
//! `PositiveIntValidator` and `PositiveRatioValidator`.
//!
//! `VALIDATION_ERROR_TOO_LARGE<T>::Format` and `VALIDATION_ERROR_TOO_SMALL<T>::Format` call
//! `UNITS_PROVIDER::StringFromValue`, an inline member of `include/units_provider.h` (unit
//! [`UNITS_PROVIDER_UNIT`]). `UNITS_PROVIDER` is the uninhabited placeholder [`UnitsProvider`]
//! until that unit ports it, so its constructor ([`UnitsProvider::new`]) is the deferral and
//! the continuation (the `wxString::Format` of the message) is written but never reached.
//! Both read the limit through `aUnits`, which is undefined for a null `UNITS_PROVIDER*`
//! ([`PropertiesError::Undefined`]); `VALIDATION_ERROR_MSG::Format` ignores `aUnits`, so a null
//! one is defined there.
//!
//! # Co-ports
//!
//! From `include/properties/property_validator.h` (unit [`PROPERTY_VALIDATOR_UNIT`]):
//! `VALIDATION_ERROR` ([`ValidationError`], with `as_any` for the `dynamic_cast` its users
//! make), `VALIDATOR_RESULT` ([`ValidatorResult`]) and `PROPERTY_VALIDATOR_FN`
//! ([`PropertyValidatorFn`]). From `include/eda_units.h` (unit [`EDA_UNITS_UNIT`]):
//! `EDA_DATA_TYPE` ([`EdaDataType`]). No body of theirs is ported.
//!
//! # Assertions
//!
//! Each `wxASSERT_MSG( cond, msg )` here (wx 3.2.4, `wxDEBUG_LEVEL` 1) calls
//! `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, #cond, msg )` when `cond` is false and an
//! assertion handler is installed, and continues when the handler returns. The `*_with`
//! validators take the handler as `on_assert`, called with that call's arguments
//! ([`WxAssert`]): `Ok` continues as the reference does, an error stops the body there. The
//! production handler is [`deferred_assert`]; no unit ports wx's assertion handler.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;

use crate::type_id::KicadType;
use crate::wx_any::WxAny;
use crate::{
    literal, unported, EdaItemId, PropertiesError, PropertiesResult, WChar, WxString,
    EDA_UNITS_UNIT, PROPERTY_VALIDATOR_UNIT, UNIT, UNITS_PROVIDER_UNIT,
};

/// The upstream symbol of the host assertion effect of `wxASSERT_MSG`.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

// ---------------------------------------------------------------------------------------------
// Co-ports.

/// `enum class EDA_DATA_TYPE` (`include/eda_units.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdaDataType {
    Distance = 0,
    Area = 1,
    Volume = 2,
    Unitless = 3,
    Time = 4,
    LengthDelay = 5,
    /// Angles are unscaled, but not unitless.
    Angle = 6,
}

impl EdaDataType {
    /// Every enumerator in declaration order, with its C++ name.
    pub const ALL: [(&'static str, Self); 7] = [
        ("DISTANCE", Self::Distance),
        ("AREA", Self::Area),
        ("VOLUME", Self::Volume),
        ("UNITLESS", Self::Unitless),
        ("TIME", Self::Time),
        ("LENGTH_DELAY", Self::LengthDelay),
        ("ANGLE", Self::Angle),
    ];

    /// The enumerator's C++ name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Distance => "DISTANCE",
            Self::Area => "AREA",
            Self::Volume => "VOLUME",
            Self::Unitless => "UNITLESS",
            Self::Time => "TIME",
            Self::LengthDelay => "LENGTH_DELAY",
            Self::Angle => "ANGLE",
        }
    }
}

/// `UNITS_PROVIDER` (`include/units_provider.h`), not ported yet: an uninhabited placeholder,
/// so that no body here can produce a result from one.
#[derive(Debug)]
pub enum UnitsProvider {}

impl UnitsProvider {
    /// `UNITS_PROVIDER( const EDA_IU_SCALE& aIuScale, EDA_UNITS aUnits )`. Deferred; the
    /// arguments are not modelled until the provider is ported.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(include.application.ui.p013): UNITS_PROVIDER::UNITS_PROVIDER
        unported(
            "UNITS_PROVIDER::UNITS_PROVIDER(const EDA_IU_SCALE&, EDA_UNITS)",
            UNITS_PROVIDER_UNIT,
        )
    }

    /// `StringFromValue( double aValue, bool aAddUnitLabel = false, EDA_DATA_TYPE aType =
    /// EDA_DATA_TYPE::DISTANCE ) const`.
    pub fn string_from_value(
        &self,
        _value: f64,
        _add_unit_label: bool,
        _data_type: EdaDataType,
    ) -> PropertiesResult<WxString> {
        match *self {}
    }
}

/// `class VALIDATION_ERROR` (`include/properties/property_validator.h`): the error a validator
/// returns, with enough data to format a message.
pub trait ValidationError: Any {
    /// `virtual wxString Format( UNITS_PROVIDER* aUnits ) const = 0` (null is `None`).
    fn format(&self, units: Option<&UnitsProvider>) -> PropertiesResult<WxString>;

    /// The object, for the `dynamic_cast` of a `VALIDATION_ERROR*` to its class.
    fn as_any(&self) -> &dyn Any;
}

/// `VALIDATOR_RESULT`: `std::optional<std::unique_ptr<VALIDATION_ERROR>>`; `None` means the
/// value is valid.
pub type ValidatorResult = Option<Box<dyn ValidationError>>;

/// `PROPERTY_VALIDATOR_FN`: `std::function<VALIDATOR_RESULT( const wxAny&&, EDA_ITEM* )>`, with
/// the assertion handler of its body.
pub type PropertyValidatorFn =
    dyn Fn(&WxAny, Option<EdaItemId>, &mut OnAssert<'_>) -> PropertiesResult<ValidatorResult>;

/// The owners of the co-ported declarations.
pub const CO_PORT_UNITS: [&str; 2] = [PROPERTY_VALIDATOR_UNIT, EDA_UNITS_UNIT];

// ---------------------------------------------------------------------------------------------
// Errors.

/// A `T` of `VALIDATION_ERROR_TOO_LARGE<T>` / `VALIDATION_ERROR_TOO_SMALL<T>`: the types KiCad
/// instantiates them with, `int` and `double`.
pub trait LimitValue: Copy + core::fmt::Debug + PartialEq + 'static {
    /// The C++ type name.
    const NAME: &'static str;
    /// The `double` argument of `StringFromValue( Maximum, ... )` (an exact conversion).
    fn to_f64(self) -> f64;
}

impl LimitValue for i32 {
    const NAME: &'static str = "int";
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl LimitValue for f64 {
    const NAME: &'static str = "double";
    fn to_f64(self) -> f64 {
        self
    }
}

/// `wxString::Format( wxS( "<prefix>%s" ), aText )`: the prefix and the argument's units up to
/// its first NUL (the `%s` conversion reads a terminated `wchar_t` string).
fn format_with_text(prefix: &'static str, text: &WxString) -> PropertiesResult<WxString> {
    const UPSTREAM: &str = "wxString::Format";
    let head = literal(prefix, UPSTREAM)?;
    let tail = text.units().split(|&unit| unit == 0).next().unwrap_or(&[]);
    let mut units: Vec<WChar> = Vec::new();
    units
        .try_reserve_exact(head.len().saturating_add(tail.len()))
        .map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })?;
    units.extend_from_slice(head.units());
    units.extend_from_slice(tail);
    WxString::from_units(&units).map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })
}

/// `"Value must be less than or equal to %s"` without its `%s`.
pub const TOO_LARGE_PREFIX: &str = "Value must be less than or equal to ";
/// `"Value must be greater than or equal to %s"` without its `%s`.
pub const TOO_SMALL_PREFIX: &str = "Value must be greater than or equal to ";

/// The shared `Format` of both limit errors: `bool addUnit = DataType !=
/// EDA_DATA_TYPE::UNITLESS;` and `aUnits->StringFromValue( limit, addUnit )`, whose third
/// argument is its default, `DISTANCE`, whatever `DataType` is.
fn format_limit(
    prefix: &'static str,
    limit: f64,
    data_type: EdaDataType,
    units: Option<&UnitsProvider>,
    upstream: &'static str,
) -> PropertiesResult<WxString> {
    let add_unit = data_type != EdaDataType::Unitless;
    let units = units.ok_or(PropertiesError::Undefined { upstream })?;
    let text = units.string_from_value(limit, add_unit, EdaDataType::Distance)?;
    format_with_text(prefix, &text)
}

/// `VALIDATION_ERROR_TOO_LARGE<T>`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValidationErrorTooLarge<T: LimitValue> {
    /// `Actual`.
    pub actual: T,
    /// `Maximum`.
    pub maximum: T,
    /// `DataType`.
    pub data_type: EdaDataType,
}

impl<T: LimitValue> ValidationErrorTooLarge<T> {
    /// `VALIDATION_ERROR_TOO_LARGE( aActual, aMaximum )`: `aType` defaults to `DISTANCE`.
    pub fn new(actual: T, maximum: T) -> Self {
        Self::with_type(actual, maximum, EdaDataType::Distance)
    }

    /// `VALIDATION_ERROR_TOO_LARGE( aActual, aMaximum, aType )`.
    pub fn with_type(actual: T, maximum: T, data_type: EdaDataType) -> Self {
        Self {
            actual,
            maximum,
            data_type,
        }
    }
}

impl<T: LimitValue> ValidationError for ValidationErrorTooLarge<T> {
    fn format(&self, units: Option<&UnitsProvider>) -> PropertiesResult<WxString> {
        format_limit(
            TOO_LARGE_PREFIX,
            self.maximum.to_f64(),
            self.data_type,
            units,
            "VALIDATION_ERROR_TOO_LARGE::Format through a null UNITS_PROVIDER*",
        )
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `VALIDATION_ERROR_TOO_SMALL<T>`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValidationErrorTooSmall<T: LimitValue> {
    /// `Actual`.
    pub actual: T,
    /// `Minimum`.
    pub minimum: T,
    /// `DataType`.
    pub data_type: EdaDataType,
}

impl<T: LimitValue> ValidationErrorTooSmall<T> {
    /// `VALIDATION_ERROR_TOO_SMALL( aActual, aMinimum )`: `aType` defaults to `DISTANCE`.
    pub fn new(actual: T, minimum: T) -> Self {
        Self::with_type(actual, minimum, EdaDataType::Distance)
    }

    /// `VALIDATION_ERROR_TOO_SMALL( aActual, aMinimum, aType )`.
    pub fn with_type(actual: T, minimum: T, data_type: EdaDataType) -> Self {
        Self {
            actual,
            minimum,
            data_type,
        }
    }
}

impl<T: LimitValue> ValidationError for ValidationErrorTooSmall<T> {
    fn format(&self, units: Option<&UnitsProvider>) -> PropertiesResult<WxString> {
        format_limit(
            TOO_SMALL_PREFIX,
            self.minimum.to_f64(),
            self.data_type,
            units,
            "VALIDATION_ERROR_TOO_SMALL::Format through a null UNITS_PROVIDER*",
        )
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `VALIDATION_ERROR_MSG`: an error that is only a message.
#[derive(Debug, PartialEq)]
pub struct ValidationErrorMsg {
    /// `Message`.
    pub message: WxString,
}

impl ValidationErrorMsg {
    /// `VALIDATION_ERROR_MSG( const wxString& aMessage )`: a copy of the message.
    pub fn new(message: &WxString) -> PropertiesResult<Self> {
        let message = message.try_clone().map_err(|_| PropertiesError::Alloc {
            upstream: "VALIDATION_ERROR_MSG::VALIDATION_ERROR_MSG",
        })?;
        Ok(Self { message })
    }
}

impl ValidationError for ValidationErrorMsg {
    /// `return Message;`: `aUnits` is not read.
    fn format(&self, _units: Option<&UnitsProvider>) -> PropertiesResult<WxString> {
        self.message
            .try_clone()
            .map_err(|_| PropertiesError::Alloc {
                upstream: "VALIDATION_ERROR_MSG::Format",
            })
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

// ---------------------------------------------------------------------------------------------
// wxASSERT_MSG.

/// The arguments of one `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, #cond, msg )` call a
/// failed `wxASSERT_MSG( cond, msg )` in this header makes. `__FILE__` is the compiler's
/// spelling of the header path and is left to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxAssert {
    /// `__LINE__` in the pinned `include/properties/property_validators.h`.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`: the unqualified member name).
    pub function: &'static str,
    /// `#cond`.
    pub condition: &'static str,
    /// `msg`.
    pub message: &'static str,
}

const INT_CONDITION: &str = "aValue.CheckType<int>() || aValue.CheckType<std::optional<int>>()";
const INT_MESSAGE: &str = "Expecting int-containing value";

/// The assertion of `RangeIntValidator<Min, Max>`.
pub const ASSERT_RANGE_INT: WxAssert = WxAssert {
    line: 107,
    function: "RangeIntValidator",
    condition: INT_CONDITION,
    message: INT_MESSAGE,
};

/// The assertion of `PositiveIntValidator`.
pub const ASSERT_POSITIVE_INT: WxAssert = WxAssert {
    line: 134,
    function: "PositiveIntValidator",
    condition: INT_CONDITION,
    message: INT_MESSAGE,
};

/// The assertion of `PositiveRatioValidator`.
pub const ASSERT_POSITIVE_RATIO: WxAssert = WxAssert {
    line: 159,
    function: "PositiveRatioValidator",
    condition: "aValue.CheckType<double>()",
    message: "Expecting double-containing value",
};

/// The host's `wxOnAssert`: `Ok` when it returns (and did not request `wxTrap()`), an error to
/// stop the body there.
pub type OnAssert<'a> = dyn FnMut(&WxAssert) -> PropertiesResult<()> + 'a;

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the call is
/// reached from this unit's own bodies, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> PropertiesResult<()> {
    // UNPORTED(include.properties.application.ui.p002): wxOnAssert
    unported(WX_ON_ASSERT, UNIT)
}

fn wx_assert(holds: bool, at: &WxAssert, on_assert: &mut OnAssert<'_>) -> PropertiesResult<()> {
    if holds {
        Ok(())
    } else {
        on_assert(at)
    }
}

// ---------------------------------------------------------------------------------------------
// PROPERTY_VALIDATORS.

/// The shared reading of the int validators:
///
/// ```text
/// int val = 0;
/// if( aValue.CheckType<int>() )
///     val = aValue.As<int>();
/// else if( aValue.CheckType<std::optional<int>>() )
/// {
///     if( aValue.As<std::optional<int>>().has_value() )
///         val = aValue.As<std::optional<int>>().value();
///     else
///         return std::nullopt;
/// }
/// ```
///
/// `None` is the early `return std::nullopt`. The two `As<std::optional<int>>()` calls read the
/// same value without side effects, so one read stands for both.
fn read_int(value: &WxAny) -> PropertiesResult<Option<i32>> {
    let mut val = 0;
    if value.check_type::<i32>() {
        val = value.as_::<i32>()?;
    } else if value.check_type::<Option<i32>>() {
        match value.as_::<Option<i32>>()? {
            Some(held) => val = held,
            // No value for a std::optional is always valid.
            None => return Ok(None),
        }
    }
    Ok(Some(val))
}

/// `PROPERTY_VALIDATORS::RangeIntValidator<Min, Max>( aValue, aItem )`, with assertions
/// deferred.
pub fn range_int_validator<const MIN: i32, const MAX: i32>(
    value: &WxAny,
    item: Option<EdaItemId>,
) -> PropertiesResult<ValidatorResult> {
    range_int_validator_with::<MIN, MAX>(value, item, &mut deferred_assert)
}

/// `PROPERTY_VALIDATORS::RangeIntValidator<Min, Max>( aValue, aItem )`.
pub fn range_int_validator_with<const MIN: i32, const MAX: i32>(
    value: &WxAny,
    _item: Option<EdaItemId>,
    on_assert: &mut OnAssert<'_>,
) -> PropertiesResult<ValidatorResult> {
    wx_assert(
        value.check_type::<i32>() || value.check_type::<Option<i32>>(),
        &ASSERT_RANGE_INT,
        on_assert,
    )?;
    let Some(val) = read_int(value)? else {
        return Ok(None);
    };
    if val > MAX {
        Ok(Some(Box::new(ValidationErrorTooLarge::<i32>::new(
            val, MAX,
        ))))
    } else if val < MIN {
        Ok(Some(Box::new(ValidationErrorTooSmall::<i32>::new(
            val, MIN,
        ))))
    } else {
        Ok(None)
    }
}

/// `PROPERTY_VALIDATORS::PositiveIntValidator( aValue, aItem )`, with assertions deferred.
pub fn positive_int_validator(
    value: &WxAny,
    item: Option<EdaItemId>,
) -> PropertiesResult<ValidatorResult> {
    positive_int_validator_with(value, item, &mut deferred_assert)
}

/// `PROPERTY_VALIDATORS::PositiveIntValidator( aValue, aItem )`.
pub fn positive_int_validator_with(
    value: &WxAny,
    _item: Option<EdaItemId>,
    on_assert: &mut OnAssert<'_>,
) -> PropertiesResult<ValidatorResult> {
    wx_assert(
        value.check_type::<i32>() || value.check_type::<Option<i32>>(),
        &ASSERT_POSITIVE_INT,
        on_assert,
    )?;
    let Some(val) = read_int(value)? else {
        return Ok(None);
    };
    if val < 0 {
        Ok(Some(Box::new(ValidationErrorTooSmall::<i32>::new(val, 0))))
    } else {
        Ok(None)
    }
}

/// `PROPERTY_VALIDATORS::PositiveRatioValidator( aValue, aItem )`, with assertions deferred.
pub fn positive_ratio_validator(
    value: &WxAny,
    item: Option<EdaItemId>,
) -> PropertiesResult<ValidatorResult> {
    positive_ratio_validator_with(value, item, &mut deferred_assert)
}

/// `PROPERTY_VALIDATORS::PositiveRatioValidator( aValue, aItem )`. A value that is not a
/// `double` (or `float`) passes the assertion's handler and is then undefined
/// (`As<double>()`); a NaN is neither above 1 nor below 0 and is valid.
pub fn positive_ratio_validator_with(
    value: &WxAny,
    _item: Option<EdaItemId>,
    on_assert: &mut OnAssert<'_>,
) -> PropertiesResult<ValidatorResult> {
    wx_assert(value.check_type::<f64>(), &ASSERT_POSITIVE_RATIO, on_assert)?;
    let val = value.as_::<f64>()?;
    if val > 1.0 {
        Ok(Some(Box::new(ValidationErrorTooLarge::<f64>::with_type(
            val,
            1.0,
            EdaDataType::Unitless,
        ))))
    } else if val < 0.0 {
        Ok(Some(Box::new(ValidationErrorTooSmall::<f64>::with_type(
            val,
            0.0,
            EdaDataType::Unitless,
        ))))
    } else {
        Ok(None)
    }
}

/// `PROPERTY_VALIDATORS`, the class holding the validators (no members).
pub struct PropertyValidators;

impl KicadType for PropertyValidators {
    const TYPE_INFO_NAME: &'static str = "19PROPERTY_VALIDATORS";
}

impl KicadType for dyn ValidationError {
    const TYPE_INFO_NAME: &'static str = "16VALIDATION_ERROR";
}

impl KicadType for ValidationErrorMsg {
    const TYPE_INFO_NAME: &'static str = "20VALIDATION_ERROR_MSG";
}

impl KicadType for ValidationErrorTooLarge<i32> {
    const TYPE_INFO_NAME: &'static str = "26VALIDATION_ERROR_TOO_LARGEIiE";
}

impl KicadType for ValidationErrorTooLarge<f64> {
    const TYPE_INFO_NAME: &'static str = "26VALIDATION_ERROR_TOO_LARGEIdE";
}

impl KicadType for ValidationErrorTooSmall<i32> {
    const TYPE_INFO_NAME: &'static str = "26VALIDATION_ERROR_TOO_SMALLIiE";
}

impl KicadType for ValidationErrorTooSmall<f64> {
    const TYPE_INFO_NAME: &'static str = "26VALIDATION_ERROR_TOO_SMALLIdE";
}

impl KicadType for EdaDataType {
    const TYPE_INFO_NAME: &'static str = "13EDA_DATA_TYPE";
}
