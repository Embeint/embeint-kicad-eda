// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad std_optional_variants.cpp. Copyright The KiCad Developers, see AUTHORS.txt.
//! `include/properties/std_optional_variants.h`: the `wxVariantData` wrappers that let a
//! `wxVariant` hold a `std::optional<int>` or `std::optional<double>`.
//!
//! Constructors, equality, header getters and factories use the same optional values.
//! The factory returns an owned data object; its host supplies reference-counted storage.

use crate::type_id::KicadType;
use crate::wx_any::WxAny;
use crate::{literal, PropertiesResult, WxString, PROPERTIES_CPP_UNIT};

/// `STD_OPTIONAL_INT_VARIANT_DATA`.
#[derive(Debug, PartialEq)]
pub struct StdOptionalIntVariantData {
    /// `m_value`.
    value: Option<i32>,
}

impl StdOptionalIntVariantData {
    /// `STD_OPTIONAL_INT_VARIANT_DATA()`.
    pub fn new() -> PropertiesResult<Self> {
        Ok(Self { value: None })
    }

    /// `STD_OPTIONAL_INT_VARIANT_DATA( std::optional<int> aValue )`.
    pub fn with_value(value: Option<i32>) -> PropertiesResult<Self> {
        Ok(Self { value })
    }

    /// `bool Eq( wxVariantData& aOther ) const`, here against another value of this class.
    /// Compares optional values without converting another data class.
    pub fn eq(&self, other: &Self) -> PropertiesResult<bool> {
        Ok(self.value == other.value)
    }

    /// Reference dynamic_cast: a different data class is false, never a conversion.
    pub fn eq_variant(&self, other: &crate::variant_data::WxVariant) -> PropertiesResult<bool> {
        match other {
            crate::variant_data::WxVariant::OptionalInt(data) => self.eq(data),
            _ => Ok(false),
        }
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
    pub fn variant_data_factory(any: &WxAny) -> PropertiesResult<Self> {
        let value = any.as_::<Option<i32>>()?;
        Self::with_value(value)
    }
}

/// `STD_OPTIONAL_DOUBLE_VARIANT_DATA`.
#[derive(Debug, PartialEq)]
pub struct StdOptionalDoubleVariantData {
    /// `m_value`.
    value: Option<f64>,
}

impl StdOptionalDoubleVariantData {
    /// `STD_OPTIONAL_DOUBLE_VARIANT_DATA()`.
    pub fn new() -> PropertiesResult<Self> {
        Ok(Self { value: None })
    }

    /// `STD_OPTIONAL_DOUBLE_VARIANT_DATA( std::optional<double> aValue )`.
    pub fn with_value(value: Option<f64>) -> PropertiesResult<Self> {
        Ok(Self { value })
    }

    /// `bool Eq( wxVariantData& aOther ) const`, here against another value of this class.
    /// Compares optional values without converting another data class.
    pub fn eq(&self, other: &Self) -> PropertiesResult<bool> {
        Ok(self.value == other.value)
    }

    /// Reference dynamic_cast: a different data class is false, never a conversion.
    pub fn eq_variant(&self, other: &crate::variant_data::WxVariant) -> PropertiesResult<bool> {
        match other {
            crate::variant_data::WxVariant::OptionalDouble(data) => self.eq(data),
            _ => Ok(false),
        }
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
    pub fn variant_data_factory(any: &WxAny) -> PropertiesResult<Self> {
        let value = any.as_::<Option<f64>>()?;
        Self::with_value(value)
    }
}

impl KicadType for StdOptionalIntVariantData {
    const TYPE_INFO_NAME: &'static str = "29STD_OPTIONAL_INT_VARIANT_DATA";
}

impl KicadType for StdOptionalDoubleVariantData {
    const TYPE_INFO_NAME: &'static str = "32STD_OPTIONAL_DOUBLE_VARIANT_DATA";
}

/// The source unit owning these constructors and equality bodies.
pub const DEFERRAL_UNIT: &str = PROPERTIES_CPP_UNIT;
