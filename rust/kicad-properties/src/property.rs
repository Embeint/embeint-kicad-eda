// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/properties/property.h`: `PROPERTY_BASE`, `PROPERTY`, `DUMMY_PROPERTY`,
//! `PROPERTY_ENUM`, `GETTER`, `SETTER`, `METHOD`, `TYPE_CAST`, `ENUM_MAP` and the
//! `ENUM_TO_WXANY` conversion. Every body in the header is inline and ported here.
//!
//! # Rust shape
//!
//! - **Objects.** A property reads and writes an object passed as `void*` and
//!   `reinterpret_cast` to `Owner*`. Rust passes `&dyn Any` / `&mut dyn Any` and downcasts to
//!   `Owner`; an object of another type is the reference's undefined cast and is refused
//!   ([`PropertiesError::Undefined`]).
//! - **Member function pointers.** `GETTER` and `SETTER` hold `T (Base::*)() const`-style
//!   pointers called on the owner. Rust holds `fn( &Owner ) -> T` and `fn( &mut Owner, T )`
//!   (`None` is the null pointer). `METHOD::Wrap`'s overloads differ only in the pointer's
//!   signature; each wraps a getter in a `GETTER` and a non-null setter in a `SETTER`
//!   ([`Method`]).
//! - **Virtual functions.** `PROPERTY_BASE`'s virtual interface is the [`Property`] trait; the
//!   shared state and the non-virtual members are [`PropertyBase`].
//! - **Statics.** `ENUM_MAP<T>::Instance()` is a function-local static: the host owns one
//!   [`EnumMapSlot`] per type and provides them through [`EnumMaps`]. The other statics
//!   (`PROPERTY_BASE::Choices`'s empty list, `ENUM_MAP::ToString`'s `"UNDEFINED"`) are
//!   constants.
//! - **Host effects.** `wxASSERT_MSG`, `wxCHECK` and `wxFAIL` call `wxOnAssert` (when an
//!   assertion handler is installed, wx 3.2.4 with `wxDEBUG_LEVEL` 1), and `TranslateChoices`
//!   calls `wxGetTranslation`; both go through the [`PropertyContext`] the caller passes.
//! - **Exceptions.** `std::invalid_argument` and the `std::bad_function_call` of calling an
//!   empty `std::function` are [`PropertyError`] values.
//!
//! `TYPE_HASH( T )` is [`type_hash`]; `TYPE_NAME( T )` is the type-info name [`KicadType`]
//! records.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use core::any::Any;
use core::marker::PhantomData;

use kicad_math::eda_angle::EdaAngle;

use crate::pg_choices::PgChoices;
use crate::property_mgr::{InspectableId, InspectablePredicate, ObjectRef};
use crate::property_validators::{PropertyValidatorFn, ValidatorResult, WxAssert};
use crate::type_id::{type_hash, KicadType, TypeId};
use crate::variant_data::WxVariant;
use crate::wx_any::{AnyColor4D, EnumAny, EnumMaps, ErasedEnumMap, ValueClass, WxAny};
use crate::{literal, unported, EdaItemId, PropertiesError, PropertiesResult, WxString, P001_UNIT};

/// The pinned header's path, the `__FILE__` suffix of its assertions.
pub const PROPERTY_H: &str = "include/properties/property.h";

/// The pinned `property_validators.h`, whose validators a property may run.
pub const PROPERTY_VALIDATORS_H: &str = "include/properties/property_validators.h";

// ---------------------------------------------------------------------------------------------
// Errors and host effects.

/// Why a property body stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyError {
    /// A deferral, an undefined operation or a refused allocation.
    Properties(PropertiesError),
    /// `throw std::invalid_argument( what )`.
    InvalidArgument(&'static str),
    /// `std::bad_function_call`: an empty `std::function` was called.
    BadFunctionCall,
}

impl From<PropertiesError> for PropertyError {
    fn from(error: PropertiesError) -> Self {
        Self::Properties(error)
    }
}

/// The result of a property body.
pub type PropertyResult<T> = Result<T, PropertyError>;

/// One `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, cond, msg )` call. `condition` is the
/// text the macro passes: `#cond` for `wxASSERT_MSG`; for `wxCHECK` and `wxFAIL` the
/// condition is stringized twice (`wxCHECK2_MSG` passes `#cond` to `wxFAIL_COND_MSG`, which
/// stringizes it again), so the text keeps its quotes. A null message is empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assertion {
    /// The source file's path suffix.
    pub file: &'static str,
    /// `__LINE__`.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`, the unqualified function name).
    pub function: &'static str,
    /// The condition text.
    pub condition: &'static str,
    /// The message.
    pub message: &'static str,
}

/// The host's `wxOnAssert`: `Ok` when it returns, an error to stop the body there.
pub type OnAssertion<'a> = dyn FnMut(&Assertion) -> PropertiesResult<()> + 'a;

/// The production `wxOnAssert`: deferred (no unit ports the wx assertion handler; the call is
/// reached from this unit's bodies).
pub fn deferred_assertion(_assertion: &Assertion) -> PropertiesResult<()> {
    // UNPORTED(include.properties.application.ui.p001): wxOnAssert
    unported("wxOnAssert", P001_UNIT)
}

/// `wxGetTranslation( const wxString& )` with the default domain and context.
pub trait Translate {
    /// The translation of `text`, or `text` itself when no loaded catalogue has one.
    fn get_translation(&mut self, text: &WxString) -> PropertiesResult<WxString>;
}

/// No `wxTranslations` object is installed: `wxGetTranslation` returns its argument.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Untranslated;

impl Translate for Untranslated {
    fn get_translation(&mut self, text: &WxString) -> PropertiesResult<WxString> {
        text.try_clone().map_err(|_| PropertiesError::Alloc {
            upstream: "wxGetTranslation",
        })
    }
}

/// The host state a property body reaches: the `ENUM_MAP` statics, `wxOnAssert` and
/// `wxGetTranslation`.
pub struct PropertyContext<'a> {
    /// `ENUM_MAP<T>::Instance()` of every type.
    pub enums: &'a mut dyn EnumMaps,
    /// `wxOnAssert`.
    pub on_assert: &'a mut OnAssertion<'a>,
    /// `wxGetTranslation`.
    pub translate: &'a mut dyn Translate,
}

impl PropertyContext<'_> {
    /// Calls `wxOnAssert` with `assertion`.
    pub fn assert(&mut self, assertion: &Assertion) -> PropertiesResult<()> {
        (self.on_assert)(assertion)
    }

    /// `ENUM_MAP<T>::Instance()` of the type with type-info name `name`.
    fn enum_map(&mut self, name: &'static str) -> PropertiesResult<&dyn ErasedEnumMap> {
        self.enums.instance(name).ok_or(PropertiesError::Undefined {
            upstream: "ENUM_MAP<T>::Instance() of a type the host does not provide",
        })
    }
}

fn undefined(upstream: &'static str) -> PropertyError {
    PropertyError::Properties(PropertiesError::Undefined { upstream })
}

fn alloc(upstream: &'static str) -> PropertyError {
    PropertyError::Properties(PropertiesError::Alloc { upstream })
}

fn copy_string(text: &WxString, upstream: &'static str) -> PropertyResult<WxString> {
    text.try_clone().map_err(|_| alloc(upstream))
}

// ---------------------------------------------------------------------------------------------
// Enumerations.

/// `enum PROPERTY_DISPLAY`. It has no fixed underlying type; its values are those of its
/// enumerators' range, 0 to 15 ([dcl.enum]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PropertyDisplay(u8);

impl PropertyDisplay {
    pub const PT_DEFAULT: Self = Self(0);
    pub const PT_SIZE: Self = Self(1);
    pub const PT_AREA: Self = Self(2);
    pub const PT_COORD: Self = Self(3);
    pub const PT_DEGREE: Self = Self(4);
    pub const PT_DECIDEGREE: Self = Self(5);
    pub const PT_RATIO: Self = Self(6);
    pub const PT_TIME: Self = Self(7);
    pub const PT_NET: Self = Self(8);

    /// A value of the enumeration's range, `None` outside 0 to 15.
    pub const fn new(value: u8) -> Option<Self> {
        if value <= 15 {
            Some(Self(value))
        } else {
            None
        }
    }

    /// The value.
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// `ORIGIN_TRANSFORMS::COORD_TYPES_T` (no fixed underlying type; values 0 to 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CoordType(u8);

impl CoordType {
    pub const NOT_A_COORD: Self = Self(0);
    pub const ABS_X_COORD: Self = Self(1);
    pub const ABS_Y_COORD: Self = Self(2);
    pub const REL_X_COORD: Self = Self(3);
    pub const REL_Y_COORD: Self = Self(4);

    /// A value of the enumeration's range, `None` outside 0 to 7.
    pub const fn new(value: u8) -> Option<Self> {
        if value <= 7 {
            Some(Self(value))
        } else {
            None
        }
    }

    /// The value.
    pub const fn value(self) -> u8 {
        self.0
    }
}

// ---------------------------------------------------------------------------------------------
// Property value types.

/// A C++ type `T` a property holds: its `wxAny` value type, `TYPE_HASH( T )`, and the
/// conversions the bodies make.
pub trait PropertyValue: KicadType + Sized + 'static {
    /// Whether `std::is_enum<T>::value`.
    const IS_ENUM: bool = false;

    /// `T`'s `wxAny` value type.
    fn class() -> ValueClass;

    /// `wxAny a = value`.
    fn to_any(&self) -> PropertiesResult<WxAny>;

    /// `static_cast<T>( wxAnyValueTypeImpl<T>::GetValue( buffer ) )` of a value of `T`'s value
    /// type (`None` for a value of another value type).
    fn from_any(any: &WxAny) -> PropertiesResult<Option<Self>>;

    /// `static_cast<T>( int )`, as `PROPERTY_ENUM::setter` makes; `None` where that cast does
    /// not compile.
    fn from_int(_value: i32) -> Option<Self> {
        None
    }

    /// The copy constructor.
    fn try_copy(&self) -> PropertiesResult<Self>;
}

macro_rules! scalar_value {
    ($t:ty, $name:literal, $class:ident, $variant:ident, $to:expr, $from:expr, $from_int:expr) => {
        impl KicadType for $t {
            const TYPE_INFO_NAME: &'static str = $name;
        }
        impl PropertyValue for $t {
            fn class() -> ValueClass {
                ValueClass::$class
            }
            fn to_any(&self) -> PropertiesResult<WxAny> {
                #[allow(clippy::redundant_closure_call)]
                Ok(WxAny::$variant(($to)(*self)))
            }
            fn from_any(any: &WxAny) -> PropertiesResult<Option<Self>> {
                #[allow(clippy::redundant_closure_call)]
                Ok(match any {
                    WxAny::$variant(v) => Some(($from)(*v)),
                    _ => None,
                })
            }
            fn from_int(value: i32) -> Option<Self> {
                #[allow(clippy::redundant_closure_call)]
                ($from_int)(value)
            }
            fn try_copy(&self) -> PropertiesResult<Self> {
                Ok(*self)
            }
        }
    };
}

// static_cast between integer types is modulo 2^N ([conv.integral], C++20).
scalar_value!(i32, "i", Int, Int, i64::from, |v: i64| v as i32, Some);
scalar_value!(u32, "j", Uint, Uint, u64::from, |v: u64| v as u32, |v: i32| Some(
    v as u32
));
scalar_value!(i64, "x", Int, Int, |v: i64| v, |v: i64| v, |v: i32| Some(i64::from(
    v
)));
scalar_value!(f64, "d", Double, Double, |v: f64| v, |v: f64| v, |v: i32| Some(
    f64::from(v)
));
scalar_value!(bool, "b", Bool, Bool, |v: bool| v, |v: bool| v, |v: i32| Some(v != 0));
scalar_value!(
    EdaAngle,
    "9EDA_ANGLE",
    EdaAngle,
    EdaAngle,
    |v: EdaAngle| v,
    |v: EdaAngle| v,
    |_: i32| None
);
scalar_value!(
    Option<i32>,
    "St8optionalIiE",
    OptionalInt,
    OptionalInt,
    |v: Option<i32>| v,
    |v: Option<i32>| v,
    |v: i32| Some(Some(v))
);
scalar_value!(
    Option<f64>,
    "St8optionalIdE",
    OptionalDouble,
    OptionalDouble,
    |v: Option<f64>| v,
    |v: Option<f64>| v,
    |v: i32| Some(Some(f64::from(v)))
);

impl KicadType for WxString {
    const TYPE_INFO_NAME: &'static str = "8wxString";
}

impl PropertyValue for WxString {
    fn class() -> ValueClass {
        ValueClass::String
    }
    fn to_any(&self) -> PropertiesResult<WxAny> {
        Ok(WxAny::String(self.try_copy()?))
    }
    fn from_any(any: &WxAny) -> PropertiesResult<Option<Self>> {
        match any {
            WxAny::String(v) => v.try_copy().map(Some),
            _ => Ok(None),
        }
    }
    fn try_copy(&self) -> PropertiesResult<Self> {
        self.try_clone().map_err(|_| PropertiesError::Alloc {
            upstream: "wxString::wxString(const wxString&)",
        })
    }
}

impl KicadType for AnyColor4D {
    const TYPE_INFO_NAME: &'static str = "N5KIGFX7COLOR4DE";
}

impl PropertyValue for AnyColor4D {
    fn class() -> ValueClass {
        ValueClass::Color4D
    }
    fn to_any(&self) -> PropertiesResult<WxAny> {
        Ok(WxAny::Color4D(self.clone()))
    }
    fn from_any(any: &WxAny) -> PropertiesResult<Option<Self>> {
        Ok(match any {
            WxAny::Color4D(v) => Some(v.clone()),
            _ => None,
        })
    }
    fn try_copy(&self) -> PropertiesResult<Self> {
        Ok(self.clone())
    }
}

/// An enum type: `static_cast` to and from `int` and its underlying type.
pub trait EnumValue: KicadType + Copy + 'static {
    /// Whether `std::is_enum<T>::value` (false for `int`, whose `ENUM_MAP<int>` a non-enum
    /// `PROPERTY_ENUM` instantiates).
    const IS_ENUM: bool;
    /// `static_cast<int>( value )`.
    fn to_int(self) -> i32;
    /// `static_cast<T>( value )` of an `int` (defined for every `int`: the enum has a fixed
    /// underlying type, [expr.static.cast]).
    fn from_int(value: i32) -> Self;
    /// The value in the underlying type, widened.
    fn to_i64(self) -> i64;
    /// The value with this underlying value, `None` outside the underlying type.
    fn from_i64(value: i64) -> Option<Self>;
    /// The zero value (a zero-initialised static's).
    fn zero() -> Self;
}

impl EnumValue for i32 {
    const IS_ENUM: bool = false;
    fn to_int(self) -> i32 {
        self
    }
    fn from_int(value: i32) -> Self {
        value
    }
    fn to_i64(self) -> i64 {
        i64::from(self)
    }
    fn from_i64(value: i64) -> Option<Self> {
        i32::try_from(value).ok()
    }
    fn zero() -> Self {
        0
    }
}

/// Implements [`PropertyValue`] for an enum type implementing [`EnumValue`] whose `wxAny`
/// value type is its own (`ENUM_TO_WXANY`, or the generic `wxAnyValueTypeImplBase<T>`).
#[macro_export]
macro_rules! enum_property_value {
    ($t:ty) => {
        impl $crate::property::PropertyValue for $t {
            const IS_ENUM: bool = true;
            fn class() -> $crate::wx_any::ValueClass {
                $crate::wx_any::ValueClass::Enum(
                    <$t as $crate::type_id::KicadType>::TYPE_INFO_NAME,
                )
            }
            fn to_any(&self) -> $crate::PropertiesResult<$crate::wx_any::WxAny> {
                Ok($crate::wx_any::WxAny::Enum($crate::wx_any::EnumAny {
                    type_name: <$t as $crate::type_id::KicadType>::TYPE_INFO_NAME,
                    value: $crate::property::EnumValue::to_i64(*self),
                }))
            }
            fn from_any(
                any: &$crate::wx_any::WxAny,
            ) -> $crate::PropertiesResult<Option<Self>> {
                $crate::property::enum_from_any::<$t>(any)
            }
            fn from_int(value: i32) -> Option<Self> {
                Some(<$t as $crate::property::EnumValue>::from_int(value))
            }
            fn try_copy(&self) -> $crate::PropertiesResult<Self> {
                Ok(*self)
            }
        }
    };
}

/// [`PropertyValue::from_any`] of an enum type.
pub fn enum_from_any<T: EnumValue>(any: &WxAny) -> PropertiesResult<Option<T>> {
    match any {
        WxAny::Enum(EnumAny { type_name, value }) if *type_name == T::TYPE_INFO_NAME => {
            T::from_i64(*value)
                .map(Some)
                .ok_or(PropertiesError::Undefined {
                    upstream: "an enum value outside its underlying type",
                })
        }
        _ => Ok(None),
    }
}

/// `wxANY_AS( a, T )` (`a.As<T>()`) after `CheckType<T>()` succeeded, or for an enum `T` on an
/// `int` (`get<T>`'s second admitted case): `RawAs` reads the buffer as `T`'s value type, which
/// for another value type is undefined.
fn any_as<T: PropertyValue>(any: &WxAny) -> PropertyResult<T> {
    T::from_any(any)?.ok_or_else(|| undefined("wxAny::As<T> of a value of another value type"))
}

// ---------------------------------------------------------------------------------------------
// GETTER, SETTER and METHOD.

/// A `T (Base::*)() const`-style getter called on an `Owner`.
pub type GetterFn<O, T> = fn(&O) -> T;

/// A `void (Base::*)( T )`-style setter called on an `Owner`.
pub type SetterFn<O, T> = fn(&mut O, T);

/// The `wxCHECK( m_func, /*void*/ )` of `GETTER`'s constructor.
pub const ASSERT_GETTER: Assertion = Assertion {
    file: PROPERTY_H,
    line: 94,
    function: "GETTER",
    condition: "\"m_func\"",
    message: "",
};

/// The `wxCHECK( m_func, /*void*/ )` of `SETTER`'s constructor.
pub const ASSERT_SETTER: Assertion = Assertion {
    file: PROPERTY_H,
    line: 122,
    function: "SETTER",
    condition: "\"m_func\"",
    message: "",
};

/// `GETTER<Owner, T, FuncType>` (and `GETTER_BASE<Owner, T>`).
pub struct Getter<O, T> {
    /// `m_func` (null is `None`).
    func: Option<GetterFn<O, T>>,
}

impl<O, T> Getter<O, T> {
    /// `GETTER( FuncType aFunc )`: stores the pointer, then `wxCHECK( m_func, /*void*/ )`.
    pub fn new(func: Option<GetterFn<O, T>>, ctx: &mut PropertyContext<'_>) -> PropertyResult<Self> {
        if func.is_none() {
            ctx.assert(&ASSERT_GETTER)?;
        }
        Ok(Self { func })
    }

    /// `T operator()( const Owner* aOwner ) const`: `( aOwner->*m_func )()`.
    pub fn call(&self, owner: &O) -> PropertyResult<T> {
        match self.func {
            Some(func) => Ok(func(owner)),
            None => Err(undefined("a call through a null member function pointer")),
        }
    }
}

/// `SETTER<Owner, T, FuncType>` (and `SETTER_BASE<Owner, T>`).
pub struct Setter<O, T> {
    /// `m_func` (null is `None`).
    func: Option<SetterFn<O, T>>,
}

impl<O, T> Setter<O, T> {
    /// `SETTER( FuncType aFunc )`: stores the pointer, then `wxCHECK( m_func, /*void*/ )`.
    pub fn new(func: Option<SetterFn<O, T>>, ctx: &mut PropertyContext<'_>) -> PropertyResult<Self> {
        if func.is_none() {
            ctx.assert(&ASSERT_SETTER)?;
        }
        Ok(Self { func })
    }

    /// `void operator()( Owner* aOwner, T aValue )`: `( aOwner->*m_func )( aValue )`.
    pub fn call(&self, owner: &mut O, value: T) -> PropertyResult<()> {
        match self.func {
            Some(func) => {
                func(owner, value);
                Ok(())
            }
            None => Err(undefined("a call through a null member function pointer")),
        }
    }
}

/// `METHOD<Owner, T, Base>`: its static `Wrap` overloads.
pub struct Method;

impl Method {
    /// The getter overloads of `Wrap`: `new GETTER<...>( aFunc )` (a null pointer asserts in
    /// the `GETTER` constructor).
    pub fn wrap_getter<O, T>(
        func: Option<GetterFn<O, T>>,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<Getter<O, T>> {
        Getter::new(func, ctx)
    }

    /// The setter overloads of `Wrap`: `aFunc ? new SETTER<...>( aFunc ) : nullptr`.
    pub fn wrap_setter<O, T>(
        func: Option<SetterFn<O, T>>,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<Option<Setter<O, T>>> {
        match func {
            Some(_) => Setter::new(func, ctx).map(Some),
            None => Ok(None),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// PROPERTY_BASE.

/// `std::function<wxPGChoices( INSPECTABLE* )>`.
pub type ChoicesFn = Box<dyn Fn(Option<InspectableId>) -> PropertiesResult<PgChoices>>;

/// `PROPERTY_BASE::m_validator`, a `PROPERTY_VALIDATOR_FN`.
pub enum ValidatorSlot {
    /// `NullValidator`, the constructor's.
    Null,
    /// Another callable.
    Function(Box<PropertyValidatorFn>),
    /// An empty `std::function`.
    Empty,
}

/// The `wxFAIL` of `PROPERTY_BASE::SetChoices`.
pub const ASSERT_SET_CHOICES: Assertion = Assertion {
    file: PROPERTY_H,
    line: 252,
    function: "SetChoices",
    condition: "\"Assert failure\"",
    message: "",
};

/// `PROPERTY_BASE`'s data members and non-virtual members.
pub struct PropertyBase {
    /// `m_name`.
    name: WxString,
    /// `m_helpString`.
    help_string: WxString,
    /// `m_display`.
    display: PropertyDisplay,
    /// `m_coordType`.
    coord_type: CoordType,
    /// `m_hideFromPropertiesManager`.
    hide_from_properties_manager: bool,
    /// `m_hideFromLibraryEditors`.
    hide_from_library_editors: bool,
    /// `m_hideFromDesignEditors`.
    hide_from_design_editors: bool,
    /// `m_hideFromRulesEditor`.
    hide_from_rules_editor: bool,
    /// `m_copyable`.
    copyable: bool,
    /// `m_group`.
    group: WxString,
    /// `m_availFunc` (empty is `None`).
    avail_func: Option<InspectablePredicate>,
    /// `m_writeableFunc` (empty is `None`).
    writeable_func: Option<InspectablePredicate>,
    /// `m_choicesFunc` (empty is `None`).
    choices_func: Option<ChoicesFn>,
    /// `m_indeterminateFunc` (empty is `None`).
    indeterminate_func: Option<InspectablePredicate>,
    /// `m_validator`.
    validator: ValidatorSlot,
}

impl PropertyBase {
    /// `PROPERTY_BASE( aName, aDisplay = PT_DEFAULT, aCoordType = NOT_A_COORD )`: the hide and
    /// copy flags false, availability and writeability `[]( INSPECTABLE* ) { return true; }`,
    /// no choices or indeterminate function, the `NullValidator`.
    pub fn new(
        name: &WxString,
        display: PropertyDisplay,
        coord_type: CoordType,
    ) -> PropertyResult<Self> {
        Ok(Self {
            name: copy_string(name, "PROPERTY_BASE::PROPERTY_BASE")?,
            help_string: WxString::new(),
            display,
            coord_type,
            hide_from_properties_manager: false,
            hide_from_library_editors: false,
            hide_from_design_editors: false,
            hide_from_rules_editor: false,
            copyable: false,
            group: WxString::new(),
            avail_func: Some(Box::new(|_| true)),
            writeable_func: Some(Box::new(|_| true)),
            choices_func: None,
            indeterminate_func: None,
            validator: ValidatorSlot::Null,
        })
    }

    /// `const wxString& Name() const`.
    pub fn name(&self) -> &WxString {
        &self.name
    }

    /// `const wxString& HelpString() const`.
    pub fn help_string(&self) -> &WxString {
        &self.help_string
    }

    /// `SetHelpString( aHelpString )`.
    pub fn set_help_string(&mut self, help: &WxString) -> PropertyResult<&mut Self> {
        self.help_string = copy_string(help, "PROPERTY_BASE::SetHelpString")?;
        Ok(self)
    }

    /// `bool Available( INSPECTABLE* aObject ) const`: `m_availFunc( aObject )`.
    pub fn available(&self, object: Option<InspectableId>) -> PropertyResult<bool> {
        match &self.avail_func {
            Some(func) => Ok(func(object)),
            None => Err(PropertyError::BadFunctionCall),
        }
    }

    /// `SetAvailableFunc( aFunc )`.
    pub fn set_available_func(&mut self, func: Option<InspectablePredicate>) -> &mut Self {
        self.avail_func = func;
        self
    }

    /// `wxPGChoices GetChoices( INSPECTABLE* aObject ) const`: `m_choicesFunc( aObject )` when
    /// set, otherwise no choices.
    pub fn get_choices(&self, object: Option<InspectableId>) -> PropertyResult<PgChoices> {
        match &self.choices_func {
            Some(func) => Ok(func(object)?),
            None => Ok(PgChoices::new()),
        }
    }

    /// `SetChoicesFunc( aFunc )`.
    pub fn set_choices_func(&mut self, func: Option<ChoicesFn>) -> &mut Self {
        self.choices_func = func;
        self
    }

    /// Whether `m_choicesFunc` is set (`m_choicesFunc != nullptr`).
    pub fn has_choices_func(&self) -> bool {
        self.choices_func.is_some()
    }

    /// `PROPERTY_BASE::Writeable( aObject )`: `m_writeableFunc( aObject )`.
    pub fn writeable(&self, object: Option<InspectableId>) -> PropertyResult<bool> {
        match &self.writeable_func {
            Some(func) => Ok(func(object)),
            None => Err(PropertyError::BadFunctionCall),
        }
    }

    /// `SetWriteableFunc( aFunc )`.
    pub fn set_writeable_func(&mut self, func: Option<InspectablePredicate>) -> &mut Self {
        self.writeable_func = func;
        self
    }

    /// `bool IsIndeterminate( INSPECTABLE* aObject ) const`:
    /// `m_indeterminateFunc && m_indeterminateFunc( aObject )`.
    pub fn is_indeterminate(&self, object: Option<InspectableId>) -> bool {
        self.indeterminate_func.as_ref().is_some_and(|func| func(object))
    }

    /// `SetIndeterminateFunc( aFunc )`.
    pub fn set_indeterminate_func(&mut self, func: Option<InspectablePredicate>) -> &mut Self {
        self.indeterminate_func = func;
        self
    }

    /// `Display()`.
    pub fn display(&self) -> PropertyDisplay {
        self.display
    }

    /// `SetDisplay( aDisplay )`.
    pub fn set_display(&mut self, display: PropertyDisplay) -> &mut Self {
        self.display = display;
        self
    }

    /// `CoordType()`.
    pub fn coord_type(&self) -> CoordType {
        self.coord_type
    }

    /// `SetCoordType( aType )`.
    pub fn set_coord_type(&mut self, coord_type: CoordType) -> &mut Self {
        self.coord_type = coord_type;
        self
    }

    /// `IsHiddenFromPropertiesManager()`.
    pub fn is_hidden_from_properties_manager(&self) -> bool {
        self.hide_from_properties_manager
    }

    /// `SetIsHiddenFromPropertiesManager( aHide = true )`.
    pub fn set_is_hidden_from_properties_manager(&mut self, hide: bool) -> &mut Self {
        self.hide_from_properties_manager = hide;
        self
    }

    /// `IsHiddenFromRulesEditor()`.
    pub fn is_hidden_from_rules_editor(&self) -> bool {
        self.hide_from_rules_editor
    }

    /// `SetIsHiddenFromRulesEditor( aHide = true )`.
    pub fn set_is_hidden_from_rules_editor(&mut self, hide: bool) -> &mut Self {
        self.hide_from_rules_editor = hide;
        self
    }

    /// `IsHiddenFromLibraryEditors()`.
    pub fn is_hidden_from_library_editors(&self) -> bool {
        self.hide_from_library_editors
    }

    /// `SetIsHiddenFromLibraryEditors( aIsHidden = true )`.
    pub fn set_is_hidden_from_library_editors(&mut self, hidden: bool) -> &mut Self {
        self.hide_from_library_editors = hidden;
        self
    }

    /// `IsHiddenFromDesignEditors()`.
    pub fn is_hidden_from_design_editors(&self) -> bool {
        self.hide_from_design_editors
    }

    /// `SetIsHiddenFromDesignEditors( aIsHidden = true )`.
    pub fn set_is_hidden_from_design_editors(&mut self, hidden: bool) -> &mut Self {
        self.hide_from_design_editors = hidden;
        self
    }

    /// `IsCopyable()`.
    pub fn is_copyable(&self) -> bool {
        self.copyable
    }

    /// `SetIsCopyable( aIsCopyable = true )`.
    pub fn set_is_copyable(&mut self, copyable: bool) -> &mut Self {
        self.copyable = copyable;
        self
    }

    /// `wxString Group() const` (a copy).
    pub fn group(&self) -> PropertyResult<WxString> {
        copy_string(&self.group, "PROPERTY_BASE::Group")
    }

    /// `SetGroup( aGroup )`.
    pub fn set_group(&mut self, group: &WxString) -> PropertyResult<&mut Self> {
        self.group = copy_string(group, "PROPERTY_BASE::SetGroup")?;
        Ok(self)
    }

    /// `SetValidator( PROPERTY_VALIDATOR_FN&& aValidator )`: `m_validator = aValidator`.
    pub fn set_validator(&mut self, validator: ValidatorSlot) -> &mut Self {
        self.validator = validator;
        self
    }

    /// `VALIDATOR_RESULT Validate( const wxAny&& aValue, EDA_ITEM* aItem )`:
    /// `m_validator( std::move( aValue ), aItem )`. A validator's `wxASSERT_MSG` reaches the
    /// context's `wxOnAssert` with the validator header's location.
    pub fn validate(
        &self,
        value: &WxAny,
        item: Option<EdaItemId>,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<ValidatorResult> {
        match &self.validator {
            ValidatorSlot::Null => Ok(Self::null_validator(value, item)),
            ValidatorSlot::Empty => Err(PropertyError::BadFunctionCall),
            ValidatorSlot::Function(func) => {
                let mut forward = |wx: &WxAssert| {
                    ctx.assert(&Assertion {
                        file: PROPERTY_VALIDATORS_H,
                        line: wx.line,
                        function: wx.function,
                        condition: wx.condition,
                        message: wx.message,
                    })
                };
                Ok(func(value, item, &mut forward)?)
            }
        }
    }

    /// `static VALIDATOR_RESULT NullValidator( const wxAny&& aValue, EDA_ITEM* aItem )`:
    /// `std::nullopt`.
    pub fn null_validator(_value: &WxAny, _item: Option<EdaItemId>) -> ValidatorResult {
        None
    }
}

/// `PROPERTY_BASE`'s virtual interface (`OwnerHash`, `BaseHash`, `TypeHash`, `setter` and
/// `getter` are pure; the rest have the base class's bodies as defaults).
pub trait Property {
    /// The `PROPERTY_BASE` subobject.
    fn base(&self) -> &PropertyBase;

    /// The `PROPERTY_BASE` subobject.
    fn base_mut(&mut self) -> &mut PropertyBase;

    /// `virtual const wxPGChoices& Choices() const`: a static empty list (copied here).
    fn choices(&self, _ctx: &mut PropertyContext<'_>) -> PropertyResult<PgChoices> {
        Ok(PgChoices::new())
    }

    /// `virtual void TranslateChoices()`: nothing.
    fn translate_choices(&mut self, _ctx: &mut PropertyContext<'_>) -> PropertyResult<()> {
        Ok(())
    }

    /// `virtual void SetChoices( const wxPGChoices& aChoices )`: `wxFAIL` (only
    /// `PROPERTY_ENUM` has choices).
    fn set_choices(
        &mut self,
        _choices: &PgChoices,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<()> {
        ctx.assert(&ASSERT_SET_CHOICES)?;
        Ok(())
    }

    /// `virtual bool HasChoices() const`: `m_choicesFunc != nullptr`.
    fn has_choices(&self, _ctx: &mut PropertyContext<'_>) -> PropertyResult<bool> {
        Ok(self.base().has_choices_func())
    }

    /// `virtual bool IgnoreValue() const`: false.
    fn ignore_value(&self) -> bool {
        false
    }

    /// `virtual bool Writeable( INSPECTABLE* aObject ) const`.
    fn writeable(&self, object: Option<InspectableId>) -> PropertyResult<bool> {
        self.base().writeable(object)
    }

    /// `OwnerHash()`.
    fn owner_hash(&self) -> TypeId;

    /// `BaseHash()`.
    fn base_hash(&self) -> TypeId;

    /// `TypeHash()`.
    fn type_hash(&self) -> TypeId;

    /// The private `setter( void* aObject, wxAny& aValue )`.
    fn setter(
        &mut self,
        object: &mut dyn Any,
        value: &mut WxAny,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<()>;

    /// The private `getter( const void* aObject ) const`.
    fn getter(&self, object: &dyn Any, ctx: &mut PropertyContext<'_>) -> PropertyResult<WxAny>;
}

/// The argument of `PROPERTY_BASE::set<T>( void* aObject, T aValue )`, by `T`: `int`,
/// `double`, `bool`, `wxString` or `wxVariant` (each converts to `wxVariant`, as the body
/// requires to compile).
#[derive(Debug, PartialEq)]
pub enum SetValue {
    /// `T = int`.
    Int(i32),
    /// `T = double`.
    Double(f64),
    /// `T = bool`.
    Bool(bool),
    /// `T = wxString`.
    String(WxString),
    /// `T = wxVariant`.
    Variant(WxVariant),
}

/// `template<typename T> void PROPERTY_BASE::set( void* aObject, T aValue )`.
///
/// `wxAny a = aValue`; for a `wxVariant`, the value the getter returns decides how the variant
/// is read (an unsigned property takes `static_cast<unsigned>( var.GetLong() )`, an optional
/// property its variant data's `OptValue()` or nothing for a null variant, an `EDA_ANGLE` or
/// `COLOR4D` property its variant data's value). Then `setter( aObject, a )`.
pub fn set(
    property: &mut dyn Property,
    object: &mut dyn Any,
    value: &SetValue,
    ctx: &mut PropertyContext<'_>,
) -> PropertyResult<()> {
    let mut a = match value {
        SetValue::Int(v) => WxAny::Int(i64::from(*v)),
        SetValue::Double(v) => WxAny::Double(*v),
        SetValue::Bool(v) => WxAny::Bool(*v),
        SetValue::String(v) => WxAny::String(copy_string(v, "wxAny::wxAny(const wxString&)")?),
        SetValue::Variant(v) => v.to_any()?,
    };
    if let SetValue::Variant(var) = value {
        let pv = property.getter(&*object, ctx)?;
        match pv.class() {
            ValueClass::Uint => {
                // static_cast<unsigned>( long ): modulo 2^32.
                a = WxAny::Uint(u64::from(var.get_long(ctx)? as u32));
            }
            ValueClass::OptionalInt => {
                if var.is_null() {
                    return Ok(());
                }
                match var {
                    WxVariant::OptionalInt(data) => a = WxAny::OptionalInt(data.opt_value()),
                    _ => return Err(undefined("static_cast to a variant data of another class")),
                }
            }
            ValueClass::OptionalDouble => {
                if var.is_null() {
                    return Ok(());
                }
                match var {
                    WxVariant::OptionalDouble(data) => {
                        a = WxAny::OptionalDouble(data.opt_value())
                    }
                    _ => return Err(undefined("static_cast to a variant data of another class")),
                }
            }
            ValueClass::EdaAngle => match var {
                WxVariant::EdaAngle(data) => a = WxAny::EdaAngle(data.angle()),
                _ => return Err(undefined("static_cast to a variant data of another class")),
            },
            ValueClass::Color4D => match var {
                WxVariant::Color4D(data) => a = WxAny::Color4D(AnyColor4D(data.color().clone())),
                _ => return Err(undefined("static_cast to a variant data of another class")),
            },
            _ => {}
        }
    }
    property.setter(object, &mut a, ctx)
}

/// `template<typename T> T PROPERTY_BASE::get( const void* aObject ) const`.
///
/// A `bool` value is returned as is for `T = bool` and otherwise becomes the `int` 1 or 0.
/// Then the value must have `T`'s value type, or be an `int` for an enum `T`, else
/// `std::invalid_argument( "Invalid requested type" )`; the result is `wxANY_AS( a, T )`.
pub fn get<T: PropertyValue>(
    property: &dyn Property,
    object: &dyn Any,
    ctx: &mut PropertyContext<'_>,
) -> PropertyResult<T> {
    let mut a = property.getter(object, ctx)?;
    if let WxAny::Bool(value) = a {
        if T::class() == ValueClass::Bool {
            return any_as::<T>(&a);
        }
        a = WxAny::Int(if value { 1 } else { 0 });
    }
    if !(T::IS_ENUM && a.class() == ValueClass::Int) && a.class() != T::class() {
        return Err(PropertyError::InvalidArgument("Invalid requested type"));
    }
    any_as::<T>(&a)
}

// ---------------------------------------------------------------------------------------------
// PROPERTY.

/// The `wxCHECK( m_setter, /*void*/ )` of `PROPERTY::setter`.
pub const ASSERT_PROPERTY_SETTER: Assertion = Assertion {
    file: PROPERTY_H,
    line: 594,
    function: "setter",
    condition: "\"m_setter\"",
    message: "",
};

/// `PROPERTY<Owner, T, Base>`.
pub struct TypedProperty<O, T, B = O> {
    /// The `PROPERTY_BASE` subobject.
    base: PropertyBase,
    /// `m_setter` (null is `None`).
    setter: Option<Setter<O, T>>,
    /// `m_getter`.
    getter: Getter<O, T>,
    /// `m_ownerHash`.
    owner_hash: TypeId,
    /// `m_baseHash`.
    base_hash: TypeId,
    /// `m_typeHash`.
    type_hash: TypeId,
    _base: PhantomData<fn() -> B>,
}

impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static> TypedProperty<O, T, B> {
    /// The public constructors `PROPERTY( aName, aSetter, aGetter, aDisplay = PT_DEFAULT,
    /// aCoordType = NOT_A_COORD )` (const or non-const getter): `METHOD::Wrap` of both, then the
    /// protected constructor.
    pub fn new(
        name: &WxString,
        setter: Option<SetterFn<O, T>>,
        getter: Option<GetterFn<O, T>>,
        display: PropertyDisplay,
        coord_type: CoordType,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<Self> {
        let setter = Method::wrap_setter(setter, ctx)?;
        let getter = Method::wrap_getter(getter, ctx)?;
        Self::from_parts(name, setter, getter, display, coord_type)
    }

    /// The protected `PROPERTY( aName, s, g, aDisplay, aCoordType )`.
    pub fn from_parts(
        name: &WxString,
        setter: Option<Setter<O, T>>,
        getter: Getter<O, T>,
        display: PropertyDisplay,
        coord_type: CoordType,
    ) -> PropertyResult<Self> {
        Ok(Self {
            base: PropertyBase::new(name, display, coord_type)?,
            setter,
            getter,
            owner_hash: type_hash::<O>(),
            base_hash: type_hash::<B>(),
            type_hash: type_hash::<T>(),
            _base: PhantomData,
        })
    }

    /// Whether `m_setter` is set.
    pub fn has_setter(&self) -> bool {
        self.setter.is_some()
    }

    fn owner(object: &dyn Any) -> PropertyResult<&O> {
        object
            .downcast_ref::<O>()
            .ok_or_else(|| undefined("reinterpret_cast of an object of another class"))
    }

    fn owner_mut(object: &mut dyn Any) -> PropertyResult<&mut O> {
        object
            .downcast_mut::<O>()
            .ok_or_else(|| undefined("reinterpret_cast of an object of another class"))
    }
}

impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static> Property
    for TypedProperty<O, T, B>
{
    fn base(&self) -> &PropertyBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut PropertyBase {
        &mut self.base
    }

    /// `m_setter && PROPERTY_BASE::Writeable( aObject )`.
    fn writeable(&self, object: Option<InspectableId>) -> PropertyResult<bool> {
        Ok(self.setter.is_some() && self.base.writeable(object)?)
    }

    fn owner_hash(&self) -> TypeId {
        self.owner_hash
    }

    fn base_hash(&self) -> TypeId {
        self.base_hash
    }

    fn type_hash(&self) -> TypeId {
        self.type_hash
    }

    /// `wxCHECK( m_setter, /*void*/ )`; `BASE_TYPE value; if( !v.GetAs( &value ) ) throw
    /// std::invalid_argument( "Invalid type requested" );` then `(*m_setter)( o, value )`.
    fn setter(
        &mut self,
        object: &mut dyn Any,
        value: &mut WxAny,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<()> {
        let Some(setter) = &self.setter else {
            ctx.assert(&ASSERT_PROPERTY_SETTER)?;
            return Ok(());
        };
        let converted = value
            .get_as(T::class(), ctx.enums)?
            .ok_or(PropertyError::InvalidArgument("Invalid type requested"))?;
        let typed = any_as::<T>(&converted)?;
        let owner = Self::owner_mut(object)?;
        setter.call(owner, typed)
    }

    /// `wxAny res = (*m_getter)( o ); return res;`.
    fn getter(&self, object: &dyn Any, _ctx: &mut PropertyContext<'_>) -> PropertyResult<WxAny> {
        let owner = Self::owner(object)?;
        Ok(self.getter.call(owner)?.to_any()?)
    }
}

// ---------------------------------------------------------------------------------------------
// DUMMY_PROPERTY.

/// `DUMMY_PROPERTY<Owner, T, Base>`: a named property that holds no value.
pub struct DummyProperty<O, T, B = O> {
    base: PropertyBase,
    _types: PhantomData<TypeMarker<O, T, B>>,
}

/// The template arguments of a class that stores none of them.
type TypeMarker<O, T, B> = fn() -> (O, T, B);

impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static> DummyProperty<O, T, B> {
    /// `DUMMY_PROPERTY( const wxString& aName )`: `PROPERTY_BASE( aName )`.
    pub fn new(name: &WxString) -> PropertyResult<Self> {
        Ok(Self {
            base: PropertyBase::new(name, PropertyDisplay::PT_DEFAULT, CoordType::NOT_A_COORD)?,
            _types: PhantomData,
        })
    }
}

impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static> Property
    for DummyProperty<O, T, B>
{
    fn base(&self) -> &PropertyBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut PropertyBase {
        &mut self.base
    }

    fn owner_hash(&self) -> TypeId {
        type_hash::<O>()
    }

    fn base_hash(&self) -> TypeId {
        type_hash::<B>()
    }

    fn type_hash(&self) -> TypeId {
        type_hash::<T>()
    }

    /// `true`.
    fn ignore_value(&self) -> bool {
        true
    }

    /// Nothing.
    fn setter(
        &mut self,
        _object: &mut dyn Any,
        _value: &mut WxAny,
        _ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<()> {
        Ok(())
    }

    /// `wxAny()`.
    fn getter(&self, _object: &dyn Any, _ctx: &mut PropertyContext<'_>) -> PropertyResult<WxAny> {
        Ok(WxAny::Null)
    }
}

// ---------------------------------------------------------------------------------------------
// PROPERTY_ENUM.

/// The `wxASSERT_MSG` of the `PROPERTY_ENUM` constructor taking a non-const getter.
pub const ASSERT_ENUM_CHOICES: Assertion = Assertion {
    file: PROPERTY_H,
    line: 677,
    function: "PROPERTY_ENUM",
    condition: "m_choices.GetCount() > 0",
    message: "No enum choices defined",
};

/// The `wxASSERT_MSG` of the `PROPERTY_ENUM` constructor taking a const getter.
pub const ASSERT_ENUM_CHOICES_CONST: Assertion = Assertion {
    line: 697,
    ..ASSERT_ENUM_CHOICES
};

/// The `wxCHECK( ( PROPERTY<Owner, T, Base>::m_setter ), /*void*/ )` of
/// `PROPERTY_ENUM::setter`.
pub const ASSERT_ENUM_SETTER: Assertion = Assertion {
    file: PROPERTY_H,
    line: 703,
    function: "setter",
    condition: "\"( PROPERTY<Owner, T, Base>::m_setter )\"",
    message: "",
};

/// Which `PROPERTY_ENUM` constructor: the getter's constness, which also decides whether a
/// coordinate type is accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnumGetter {
    /// `GetType( Base::*aGetter )()`: no `aCoordType` parameter (`NOT_A_COORD`).
    NonConst,
    /// `GetType( Base::*aGetter )() const`, with `aCoordType`.
    Const(CoordType),
}

/// `PROPERTY_ENUM<Owner, T, Base>`.
pub struct EnumProperty<O, T, B = O> {
    /// The `PROPERTY<Owner, T, Base>` subobject.
    inner: TypedProperty<O, T, B>,
    /// `m_choicesFromENUM_MAP`.
    choices_from_enum_map: bool,
    /// `m_choices`.
    choices: PgChoices,
}

impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static> EnumProperty<O, T, B> {
    /// `PROPERTY_ENUM( aName, aSetter, aGetter, aDisplay = PT_DEFAULT[, aCoordType] )`: the
    /// `PROPERTY` subobject, then, for an enum `T`, `ENUM_MAP<T>::Instance().Choices()` with
    /// `wxASSERT_MSG( m_choices.GetCount() > 0, ... )`.
    pub fn new(
        name: &WxString,
        setter: Option<SetterFn<O, T>>,
        getter: Option<GetterFn<O, T>>,
        display: PropertyDisplay,
        which: EnumGetter,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<Self> {
        let coord_type = match which {
            EnumGetter::NonConst => CoordType::NOT_A_COORD,
            EnumGetter::Const(coord_type) => coord_type,
        };
        let inner = TypedProperty::new(name, setter, getter, display, coord_type, ctx)?;
        let mut property = Self {
            inner,
            choices_from_enum_map: false,
            choices: PgChoices::new(),
        };
        if T::IS_ENUM {
            property.choices = ctx.enum_map(T::TYPE_INFO_NAME)?.choices().try_clone()?;
            property.choices_from_enum_map = true;
            if property.choices.count() == 0 {
                ctx.assert(match which {
                    EnumGetter::NonConst => &ASSERT_ENUM_CHOICES,
                    EnumGetter::Const(_) => &ASSERT_ENUM_CHOICES_CONST,
                })?;
            }
        }
        Ok(property)
    }

    /// `m_choicesFromENUM_MAP`.
    pub fn choices_from_enum_map(&self) -> bool {
        self.choices_from_enum_map
    }

    /// `m_choices`.
    pub fn own_choices(&self) -> &PgChoices {
        &self.choices
    }
}

impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static> Property
    for EnumProperty<O, T, B>
{
    fn base(&self) -> &PropertyBase {
        &self.inner.base
    }

    fn base_mut(&mut self) -> &mut PropertyBase {
        &mut self.inner.base
    }

    /// `m_choices.GetCount() > 0 ? m_choices : ENUM_MAP<T>::Instance().Choices()`.
    fn choices(&self, ctx: &mut PropertyContext<'_>) -> PropertyResult<PgChoices> {
        if self.choices.count() > 0 {
            Ok(self.choices.try_clone()?)
        } else {
            Ok(ctx.enum_map(T::TYPE_INFO_NAME)?.choices().try_clone()?)
        }
    }

    /// For choices from the enum map of an enum `T`: `m_choices.Clear()`, then every entry of
    /// `ENUM_MAP<T>::Instance().Choices()` added with its label translated.
    fn translate_choices(&mut self, ctx: &mut PropertyContext<'_>) -> PropertyResult<()> {
        if self.choices_from_enum_map && T::IS_ENUM {
            self.choices.clear();
            let choices = ctx.enum_map(T::TYPE_INFO_NAME)?.choices().try_clone()?;
            for ii in 0..choices.count() {
                let (Some(label), Some(value)) = (choices.label(ii), choices.value(ii)) else {
                    return Err(undefined("wxPGChoices::GetLabel past the end"));
                };
                let translated = ctx.translate.get_translation(label)?;
                self.choices.add(&translated, value)?;
            }
        }
        Ok(())
    }

    /// `m_choices = aChoices; m_choicesFromENUM_MAP = false;`.
    fn set_choices(
        &mut self,
        choices: &PgChoices,
        _ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<()> {
        self.choices = choices.try_clone()?;
        self.choices_from_enum_map = false;
        Ok(())
    }

    /// `Choices().GetCount() > 0`.
    fn has_choices(&self, ctx: &mut PropertyContext<'_>) -> PropertyResult<bool> {
        Ok(self.choices(ctx)?.count() > 0)
    }

    fn writeable(&self, object: Option<InspectableId>) -> PropertyResult<bool> {
        self.inner.writeable(object)
    }

    fn owner_hash(&self) -> TypeId {
        self.inner.owner_hash
    }

    fn base_hash(&self) -> TypeId {
        self.inner.base_hash
    }

    fn type_hash(&self) -> TypeId {
        self.inner.type_hash
    }

    /// `wxCHECK( m_setter )`; a value of `T`'s value type is set as is, an `int` through
    /// `static_cast<T>`, anything else throws `std::invalid_argument( "Invalid type
    /// requested" )`.
    fn setter(
        &mut self,
        object: &mut dyn Any,
        value: &mut WxAny,
        ctx: &mut PropertyContext<'_>,
    ) -> PropertyResult<()> {
        let Some(setter) = &self.inner.setter else {
            ctx.assert(&ASSERT_ENUM_SETTER)?;
            return Ok(());
        };
        if value.class() == T::class() {
            let typed = any_as::<T>(value)?;
            setter.call(TypedProperty::<O, T, B>::owner_mut(object)?, typed)
        } else if let WxAny::Int(int) = value {
            // int value = wxANY_AS( v, int ): static_cast<int>( long long ).
            let int = *int as i32;
            let typed = T::from_int(int)
                .ok_or_else(|| undefined("static_cast<T>( int ) to a type it does not convert"))?;
            setter.call(TypedProperty::<O, T, B>::owner_mut(object)?, typed)
        } else {
            Err(PropertyError::InvalidArgument("Invalid type requested"))
        }
    }

    /// `wxAny res = static_cast<T>( (*m_getter)( o ) ); return res;`.
    fn getter(&self, object: &dyn Any, ctx: &mut PropertyContext<'_>) -> PropertyResult<WxAny> {
        self.inner.getter(object, ctx)
    }
}

// ---------------------------------------------------------------------------------------------
// TYPE_CAST.

/// A class `Self` with `B` as a base class subobject at byte offset `BASE_OFFSET` (the
/// reference's Itanium layout), so `static_cast<Self*>( B* )` subtracts it.
pub trait DerivedFrom<B> {
    /// The base subobject's offset.
    const BASE_OFFSET: u64;
}

/// `TYPE_CAST<Base, Derived>`: converts a pointer to `Base` into one to `Derived`. Pointers are
/// host addresses ([`ObjectRef`], null is `None`).
pub struct TypeCast<B, D> {
    _types: PhantomData<fn() -> (B, D)>,
}

impl<B: KicadType, D: KicadType + DerivedFrom<B>> Default for TypeCast<B, D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<B: KicadType, D: KicadType + DerivedFrom<B>> TypeCast<B, D> {
    /// `TYPE_CAST()`.
    pub const fn new() -> Self {
        Self {
            _types: PhantomData,
        }
    }

    /// `void* operator()( void* aPointer ) const`:
    /// `static_cast<Derived*>( reinterpret_cast<Base*>( aPointer ) )`. A null pointer stays
    /// null; another is moved back by the base's offset (an address below it cannot point
    /// into a `Derived`, so the cast is undefined).
    pub fn cast(&self, pointer: Option<ObjectRef>) -> PropertiesResult<Option<ObjectRef>> {
        match pointer {
            None => Ok(None),
            Some(ObjectRef(address)) => address
                .checked_sub(D::BASE_OFFSET)
                .map(|derived| Some(ObjectRef(derived)))
                .ok_or(PropertiesError::Undefined {
                    upstream: "static_cast to a derived class of a pointer not into one",
                }),
        }
    }

    /// `const void* operator()( const void* aPointer ) const`: as [`Self::cast`].
    pub fn cast_const(&self, pointer: Option<ObjectRef>) -> PropertiesResult<Option<ObjectRef>> {
        self.cast(pointer)
    }

    /// `BaseHash()`: `TYPE_HASH( Base )`.
    pub fn base_hash(&self) -> TypeId {
        type_hash::<B>()
    }

    /// `DerivedHash()`: `TYPE_HASH( Derived )`.
    pub fn derived_hash(&self) -> TypeId {
        type_hash::<D>()
    }
}

// The forward declarations of property_mgr.h are these classes.
impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static>
    crate::property_mgr::PropertyBase for TypedProperty<O, T, B>
{
}
impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static>
    crate::property_mgr::PropertyBase for DummyProperty<O, T, B>
{
}
impl<O: KicadType + 'static, T: PropertyValue, B: KicadType + 'static>
    crate::property_mgr::PropertyBase for EnumProperty<O, T, B>
{
}
impl<B: KicadType, D: KicadType + DerivedFrom<B>> crate::property_mgr::TypeCastBase
    for TypeCast<B, D>
{
}

// ---------------------------------------------------------------------------------------------
// ENUM_MAP.

/// `ENUM_MAP<T>`.
pub struct EnumMap<T> {
    /// `m_choices`.
    choices: PgChoices,
    /// `m_reverseMap` (an `std::unordered_map`; no body iterates it).
    reverse_map: BTreeMap<WxString, T>,
    /// `m_undefined`.
    undefined: T,
}

impl<T: EnumValue> EnumMap<T> {
    /// The private `ENUM_MAP()`. `Instance()` constructs it as a function-local static, which
    /// is zero-initialised first, so `m_undefined` (default-initialised) is zero.
    fn new() -> Self {
        Self {
            choices: PgChoices::new(),
            reverse_map: BTreeMap::new(),
            undefined: T::zero(),
        }
    }

    /// `ENUM_MAP& Map( T aValue, const wxString& aName )`:
    /// `m_choices.Add( aName, static_cast<int>( aValue ) ); m_reverseMap[ aName ] = aValue;`.
    pub fn map(&mut self, value: T, name: &WxString) -> PropertyResult<&mut Self> {
        self.choices.add(name, value.to_int())?;
        let key = copy_string(name, "ENUM_MAP::Map")?;
        self.reverse_map.insert(key, value);
        Ok(self)
    }

    /// `ENUM_MAP& Undefined( T aValue )`.
    pub fn set_undefined(&mut self, value: T) -> &mut Self {
        self.undefined = value;
        self
    }

    /// `T GetUndefined() const`.
    pub fn get_undefined(&self) -> T {
        self.undefined
    }

    /// `const wxString& ToString( T value ) const`: the label of the first choice with the
    /// value, otherwise `"UNDEFINED"` (copied here).
    pub fn to_string(&self, value: T) -> PropertiesResult<WxString> {
        let idx = self.choices.index(value.to_int());
        // idx >= 0 && idx < (int) m_choices.GetCount()
        if idx >= 0 && idx < self.choices.count() as i32 {
            match self.choices.label(idx as u32) {
                Some(label) => label.try_clone().map_err(|_| PropertiesError::Alloc {
                    upstream: "ENUM_MAP::ToString",
                }),
                None => Err(PropertiesError::Undefined {
                    upstream: "wxPGChoices::GetLabel past the end",
                }),
            }
        } else {
            literal("UNDEFINED", "ENUM_MAP::ToString")
        }
    }

    /// `bool IsValueDefined( T value ) const`.
    pub fn is_value_defined(&self, value: T) -> bool {
        let idx = self.choices.index(value.to_int());
        idx >= 0 && idx < self.choices.count() as i32
    }

    /// `T ToEnum( const wxString value )`: the mapped value, otherwise `m_undefined`.
    pub fn to_enum(&self, value: &WxString) -> T {
        self.reverse_map
            .get(value)
            .copied()
            .unwrap_or(self.undefined)
    }

    /// `wxPGChoices& Choices()`.
    pub fn choices(&self) -> &PgChoices {
        &self.choices
    }

    /// `wxPGChoices& Choices()`, for callers that modify the list.
    pub fn choices_mut(&mut self) -> &mut PgChoices {
        &mut self.choices
    }
}

impl<T: EnumValue> ErasedEnumMap for EnumMap<T> {
    fn is_value_defined(&self, value: i64) -> bool {
        T::from_i64(value).is_some_and(|v| EnumMap::is_value_defined(self, v))
    }

    fn get_undefined(&self) -> i64 {
        self.undefined.to_i64()
    }

    fn to_string(&self, value: i64) -> PropertiesResult<WxString> {
        match T::from_i64(value) {
            Some(v) => EnumMap::to_string(self, v),
            None => Err(PropertiesError::Undefined {
                upstream: "an enum value outside its underlying type",
            }),
        }
    }

    fn to_int(&self, value: i64) -> i32 {
        T::from_i64(value).map_or(0, EnumValue::to_int)
    }

    fn choices(&self) -> &PgChoices {
        &self.choices
    }
}

/// The storage of `ENUM_MAP<T>::Instance()`'s function-local static, owned by the host.
pub struct EnumMapSlot<T> {
    map: Option<EnumMap<T>>,
}

impl<T> Default for EnumMapSlot<T> {
    fn default() -> Self {
        Self { map: None }
    }
}

impl<T: EnumValue> EnumMapSlot<T> {
    /// Storage that has not constructed its map yet.
    pub const fn new() -> Self {
        Self { map: None }
    }

    /// `static ENUM_MAP<T>& Instance()`: the first call constructs the map.
    pub fn instance(&mut self) -> &mut EnumMap<T> {
        self.map.get_or_insert_with(EnumMap::new)
    }

    /// Whether `Instance()` has constructed the map.
    pub fn is_constructed(&self) -> bool {
        self.map.is_some()
    }
}

/// `NO_SETTER( owner, type )`: `( void ( owner::* )( type ) ) nullptr`.
pub const fn no_setter<O, T>() -> Option<SetterFn<O, T>> {
    None
}
