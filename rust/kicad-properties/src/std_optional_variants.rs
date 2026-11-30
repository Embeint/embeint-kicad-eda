// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/properties/std_optional_variants.h`: the `wxVariantData` wrappers that let a
//! `wxVariant` hold a `std::optional<int>` or `std::optional<double>`.
//!
//! The header defines `GetType`, `GetAsAny`, `OptValue` and the static `VariantDataFactory` of
//! both classes, ported here. Both constructors and `Eq` are defined in
//! `common/properties/std_optional_variants.cpp` (unit [`PROPERTIES_CPP_UNIT`]) and are
//! deferred, so no value of these types can be made until that unit is ported:
//! `VariantDataFactory` reads its argument (`aAny.As<std::optional<int>>()`, undefined for a
//! value of another type) and then defers at the constructor.
//!
//! `wxVariantData` is reference counted and the factory returns a new one with a count of
//! one; Rust returns the owned value.

use alloc::boxed::Box;

use crate::type_id::KicadType;
use crate::wx_any::WxAny;
use crate::{literal, unported_cpp, PropertiesResult, WxString, PROPERTIES_CPP_UNIT};

/// `STD_OPTIONAL_INT_VARIANT_DATA`.
#[derive(Debug, PartialEq)]
pub struct StdOptionalIntVariantData {
    /// `m_value`.
    value: Option<i32>,
}

impl StdOptionalIntVariantData {
    /// `STD_OPTIONAL_INT_VARIANT_DATA()`. Deferred.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p002): STD_OPTIONAL_INT_VARIANT_DATA::STD_OPTIONAL_INT_VARIANT_DATA
        unported_cpp("STD_OPTIONAL_INT_VARIANT_DATA::STD_OPTIONAL_INT_VARIANT_DATA()")
    }

    /// `STD_OPTIONAL_INT_VARIANT_DATA( std::optional<int> aValue )`. Deferred.
    pub fn with_value(_value: Option<i32>) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p002): STD_OPTIONAL_INT_VARIANT_DATA::STD_OPTIONAL_INT_VARIANT_DATA
        unported_cpp(
            "STD_OPTIONAL_INT_VARIANT_DATA::STD_OPTIONAL_INT_VARIANT_DATA(std::optional<int>)",
        )
    }

    /// `bool Eq( wxVariantData& aOther ) const`, here against another value of this class.
    /// Deferred.
    pub fn eq(&self, _other: &Self) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p002): STD_OPTIONAL_INT_VARIANT_DATA::Eq
        unported_cpp("STD_OPTIONAL_INT_VARIANT_DATA::Eq(wxVariantData&) const")
    }

    /// `wxString GetType() const`: `wxT( "std::optional<int>" )`.
    pub fn get_type(&self) -> PropertiesResult<WxString> {
        literal(
            "std::optional<int>",
            "STD_OPTIONAL_INT_VARIANT_DATA::GetType",
        )
    }

    /// `bool GetAsAny( wxAny* aAny ) const`: `*aAny = m_value; return true;`.
    pub fn get_as_any(&self, any: &mut WxAny) -> bool {
        *any = WxAny::OptionalInt(self.value);
        true
    }

    /// `std::optional<int> OptValue() const`.
    pub fn opt_value(&self) -> Option<i32> {
        self.value
    }

    /// `static wxVariantData* VariantDataFactory( const wxAny& aAny )`:
    /// `return new STD_OPTIONAL_INT_VARIANT_DATA( aAny.As<std::optional<int>>() );`.
    pub fn variant_data_factory(any: &WxAny) -> PropertiesResult<Box<Self>> {
        let value = any.as_::<Option<i32>>()?;
        Self::with_value(value).map(Box::new)
    }
}

/// `STD_OPTIONAL_DOUBLE_VARIANT_DATA`.
#[derive(Debug, PartialEq)]
pub struct StdOptionalDoubleVariantData {
    /// `m_value`.
    value: Option<f64>,
}

impl StdOptionalDoubleVariantData {
    /// `STD_OPTIONAL_DOUBLE_VARIANT_DATA()`. Deferred.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p002): STD_OPTIONAL_DOUBLE_VARIANT_DATA::STD_OPTIONAL_DOUBLE_VARIANT_DATA
        unported_cpp("STD_OPTIONAL_DOUBLE_VARIANT_DATA::STD_OPTIONAL_DOUBLE_VARIANT_DATA()")
    }

    /// `STD_OPTIONAL_DOUBLE_VARIANT_DATA( std::optional<double> aValue )`. Deferred.
    pub fn with_value(_value: Option<f64>) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p002): STD_OPTIONAL_DOUBLE_VARIANT_DATA::STD_OPTIONAL_DOUBLE_VARIANT_DATA
        unported_cpp(
            "STD_OPTIONAL_DOUBLE_VARIANT_DATA::STD_OPTIONAL_DOUBLE_VARIANT_DATA(std::optional<double>)",
        )
    }

    /// `bool Eq( wxVariantData& aOther ) const`, here against another value of this class.
    /// Deferred.
    pub fn eq(&self, _other: &Self) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p002): STD_OPTIONAL_DOUBLE_VARIANT_DATA::Eq
        unported_cpp("STD_OPTIONAL_DOUBLE_VARIANT_DATA::Eq(wxVariantData&) const")
    }

    /// `wxString GetType() const`: `wxT( "std::optional<double>" )`.
    pub fn get_type(&self) -> PropertiesResult<WxString> {
        literal(
            "std::optional<double>",
            "STD_OPTIONAL_DOUBLE_VARIANT_DATA::GetType",
        )
    }

    /// `bool GetAsAny( wxAny* aAny ) const`: `*aAny = m_value; return true;`.
    pub fn get_as_any(&self, any: &mut WxAny) -> bool {
        *any = WxAny::OptionalDouble(self.value);
        true
    }

    /// `std::optional<double> OptValue() const`.
    pub fn opt_value(&self) -> Option<f64> {
        self.value
    }

    /// `static wxVariantData* VariantDataFactory( const wxAny& aAny )`:
    /// `return new STD_OPTIONAL_DOUBLE_VARIANT_DATA( aAny.As<std::optional<double>>() );`.
    pub fn variant_data_factory(any: &WxAny) -> PropertiesResult<Box<Self>> {
        let value = any.as_::<Option<f64>>()?;
        Self::with_value(value).map(Box::new)
    }
}

impl KicadType for StdOptionalIntVariantData {
    const TYPE_INFO_NAME: &'static str = "29STD_OPTIONAL_INT_VARIANT_DATA";
}

impl KicadType for StdOptionalDoubleVariantData {
    const TYPE_INFO_NAME: &'static str = "32STD_OPTIONAL_DOUBLE_VARIANT_DATA";
}

/// The owner of every deferral in this module.
pub const DEFERRAL_UNIT: &str = PROPERTIES_CPP_UNIT;
