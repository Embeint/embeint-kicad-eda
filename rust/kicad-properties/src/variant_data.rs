// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/properties/color4d_variant.h` and `eda_angle_variant.h`: the `wxVariantData`
//! wrappers of `KIGFX::COLOR4D` and `EDA_ANGLE`, and the minimum `wxVariant` model the
//! `PROPERTY_BASE::set<wxVariant>` body reads.
//!
//! The headers define `GetType`, `Color` / `Angle` and `SetColor` / `SetAngle`, ported here. The
//! constructors, `Eq`, `Read`, `Write`, `GetAsAny` and `VariantDataFactory` are defined in
//! `common/properties/color4d_variant.cpp` and `eda_angle_variant.cpp` (unit
//! [`COMMON_PROPERTIES_P001_UNIT`]) and defer. `from_fixture` builds the state a constructor
//! leaves for observation; it is not a port of a constructor (the reference's constructors
//! copy their argument, or default-construct the member).

use kicad_gal::color4d::Color4D;
use kicad_math::eda_angle::EdaAngle;

use crate::property::{Assertion, PropertyContext, PropertyError, PropertyResult};
use crate::std_optional_variants::{StdOptionalDoubleVariantData, StdOptionalIntVariantData};
use crate::type_id::KicadType;
use crate::wx_any::{AnyColor4D, WxAny};
use crate::{
    literal, unported, PropertiesError, PropertiesResult, WxString, COMMON_PROPERTIES_P001_UNIT,
};

/// `COLOR4D_VARIANT_DATA`.
#[derive(Debug, PartialEq)]
pub struct Color4dVariantData {
    /// `m_color`.
    color: AnyColor4D,
}

impl Color4dVariantData {
    /// `COLOR4D_VARIANT_DATA()`. Deferred.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::COLOR4D_VARIANT_DATA
        unported(
            "COLOR4D_VARIANT_DATA::COLOR4D_VARIANT_DATA()",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `COLOR4D_VARIANT_DATA( const wxString& aColorStr )`. Deferred.
    pub fn from_string(_color: &WxString) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::COLOR4D_VARIANT_DATA
        unported(
            "COLOR4D_VARIANT_DATA::COLOR4D_VARIANT_DATA(const wxString&)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `COLOR4D_VARIANT_DATA( const KIGFX::COLOR4D& aColor )`. Deferred.
    pub fn from_color(_color: &Color4D) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::COLOR4D_VARIANT_DATA
        unported(
            "COLOR4D_VARIANT_DATA::COLOR4D_VARIANT_DATA(const KIGFX::COLOR4D&)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// A value whose `m_color` is `color`: the state the default constructor (`COLOR4D()`) or
    /// the `const KIGFX::COLOR4D&` constructor leaves. A test fixture, not a constructor.
    pub fn from_fixture(color: Color4D) -> Self {
        Self {
            color: AnyColor4D(color),
        }
    }

    /// `bool Eq( wxVariantData& aOther ) const`. Deferred.
    pub fn eq(&self, _other: &WxVariant) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::Eq
        unported(
            "COLOR4D_VARIANT_DATA::Eq(wxVariantData&) const",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `wxString GetType() const`: `wxT( "COLOR4D" )`.
    pub fn get_type(&self) -> PropertiesResult<WxString> {
        literal("COLOR4D", "COLOR4D_VARIANT_DATA::GetType")
    }

    /// `bool Read( wxString& aString )`. Deferred.
    pub fn read(&mut self, _string: &mut WxString) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::Read
        unported(
            "COLOR4D_VARIANT_DATA::Read(wxString&)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `bool Write( wxString& aString ) const`. Deferred.
    pub fn write(&self, _string: &mut WxString) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::Write
        unported(
            "COLOR4D_VARIANT_DATA::Write(wxString&) const",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `bool GetAsAny( wxAny* aAny ) const`. Deferred.
    pub fn get_as_any(&self, _any: &mut WxAny) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::GetAsAny
        unported(
            "COLOR4D_VARIANT_DATA::GetAsAny(wxAny*) const",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `static wxVariantData* VariantDataFactory( const wxAny& aAny )`. Deferred.
    pub fn variant_data_factory(_any: &WxAny) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): COLOR4D_VARIANT_DATA::VariantDataFactory
        unported(
            "COLOR4D_VARIANT_DATA::VariantDataFactory(const wxAny&)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `const KIGFX::COLOR4D& Color()`.
    pub fn color(&self) -> &Color4D {
        &self.color.0
    }

    /// `void SetColor( const KIGFX::COLOR4D& aColor )`: `m_color = aColor` (the copy shares
    /// `m_text`).
    pub fn set_color(&mut self, color: &Color4D) {
        self.color = AnyColor4D(color.clone());
    }
}

/// `EDA_ANGLE_VARIANT_DATA`.
#[derive(Debug, PartialEq)]
pub struct EdaAngleVariantData {
    /// `m_angle`.
    angle: EdaAngle,
}

impl EdaAngleVariantData {
    /// `EDA_ANGLE_VARIANT_DATA()`. Deferred.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::EDA_ANGLE_VARIANT_DATA
        unported(
            "EDA_ANGLE_VARIANT_DATA::EDA_ANGLE_VARIANT_DATA()",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `EDA_ANGLE_VARIANT_DATA( double aAngleDegrees )`. Deferred.
    pub fn from_degrees(_degrees: f64) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::EDA_ANGLE_VARIANT_DATA
        unported(
            "EDA_ANGLE_VARIANT_DATA::EDA_ANGLE_VARIANT_DATA(double)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `EDA_ANGLE_VARIANT_DATA( const EDA_ANGLE& aAngle )`. Deferred.
    pub fn from_angle(_angle: EdaAngle) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::EDA_ANGLE_VARIANT_DATA
        unported(
            "EDA_ANGLE_VARIANT_DATA::EDA_ANGLE_VARIANT_DATA(const EDA_ANGLE&)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// A value whose `m_angle` is `angle`: the state the default constructor (`EDA_ANGLE()`,
    /// zero) or the `const EDA_ANGLE&` constructor leaves. A test fixture, not a constructor.
    pub fn from_fixture(angle: EdaAngle) -> Self {
        Self { angle }
    }

    /// `bool Eq( wxVariantData& aOther ) const`. Deferred.
    pub fn eq(&self, _other: &WxVariant) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::Eq
        unported(
            "EDA_ANGLE_VARIANT_DATA::Eq(wxVariantData&) const",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `wxString GetType() const`: `wxT( "EDA_ANGLE" )`.
    pub fn get_type(&self) -> PropertiesResult<WxString> {
        literal("EDA_ANGLE", "EDA_ANGLE_VARIANT_DATA::GetType")
    }

    /// `bool Read( wxString& aString )`. Deferred.
    pub fn read(&mut self, _string: &mut WxString) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::Read
        unported(
            "EDA_ANGLE_VARIANT_DATA::Read(wxString&)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `bool Write( wxString& aString ) const`. Deferred.
    pub fn write(&self, _string: &mut WxString) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::Write
        unported(
            "EDA_ANGLE_VARIANT_DATA::Write(wxString&) const",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `bool GetAsAny( wxAny* aAny ) const`. Deferred.
    pub fn get_as_any(&self, _any: &mut WxAny) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::GetAsAny
        unported(
            "EDA_ANGLE_VARIANT_DATA::GetAsAny(wxAny*) const",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `static wxVariantData* VariantDataFactory( const wxAny& aAny )`. Deferred.
    pub fn variant_data_factory(_any: &WxAny) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): EDA_ANGLE_VARIANT_DATA::VariantDataFactory
        unported(
            "EDA_ANGLE_VARIANT_DATA::VariantDataFactory(const wxAny&)",
            COMMON_PROPERTIES_P001_UNIT,
        )
    }

    /// `const EDA_ANGLE& Angle()`.
    pub fn angle(&self) -> EdaAngle {
        self.angle
    }

    /// `void SetAngle( const EDA_ANGLE& aAngle )`: `m_angle = aAngle`.
    pub fn set_angle(&mut self, angle: EdaAngle) {
        self.angle = angle;
    }
}

impl KicadType for Color4dVariantData {
    const TYPE_INFO_NAME: &'static str = "20COLOR4D_VARIANT_DATA";
}

impl KicadType for EdaAngleVariantData {
    const TYPE_INFO_NAME: &'static str = "22EDA_ANGLE_VARIANT_DATA";
}

// ---------------------------------------------------------------------------------------------
// wxVariant.

/// A `wxVariant` (wx 3.2.4) holding nothing, one of the built-in data classes the property grid
/// produces (`wxVariantDataLong`, `wxVariantDoubleData`, `wxVariantDataBool`,
/// `wxVariantDataString`) or one of KiCad's variant data classes.
#[derive(Debug, PartialEq)]
pub enum WxVariant {
    /// `wxVariant()`: no data (`IsNull()`).
    Null,
    /// `wxVariant( long )`.
    Long(i64),
    /// `wxVariant( double )`.
    Double(f64),
    /// `wxVariant( bool )`.
    Bool(bool),
    /// `wxVariant( const wxString& )`.
    String(WxString),
    /// A `STD_OPTIONAL_INT_VARIANT_DATA`.
    OptionalInt(StdOptionalIntVariantData),
    /// A `STD_OPTIONAL_DOUBLE_VARIANT_DATA`.
    OptionalDouble(StdOptionalDoubleVariantData),
    /// An `EDA_ANGLE_VARIANT_DATA`.
    EdaAngle(EdaAngleVariantData),
    /// A `COLOR4D_VARIANT_DATA`.
    Color4D(Color4dVariantData),
}

/// The `wxFAIL_MSG` of `wxVariant::GetLong` when `Convert( long* )` fails (wx 3.2.4
/// `src/common/variant.cpp`).
pub const ASSERT_GET_LONG: Assertion = Assertion {
    file: "src/common/variant.cpp",
    line: 390,
    function: "GetLong",
    condition: "\"Assert failure\"",
    message: "Could not convert to a long",
};

impl WxVariant {
    /// `IsNull()`.
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// `wxAny( const wxVariant& )`, i.e. `AssignVariant`: the data's `GetAsAny`, or the null
    /// value for no data. Every modelled data class's `GetAsAny` succeeds, so the fallback that
    /// wraps the `wxVariantData*` itself is never taken.
    pub fn to_any(&self) -> PropertiesResult<WxAny> {
        Ok(match self {
            Self::Null => WxAny::Null,
            // wxVariantDataLong::GetAsAny: *any = m_value (a long).
            Self::Long(value) => WxAny::Int(*value),
            Self::Double(value) => WxAny::Double(*value),
            Self::Bool(value) => WxAny::Bool(*value),
            Self::String(value) => WxAny::String(value.try_clone().map_err(|_| {
                PropertiesError::Alloc {
                    upstream: "wxVariantDataString::GetAsAny",
                }
            })?),
            Self::OptionalInt(data) => {
                let mut any = WxAny::Null;
                data.get_as_any(&mut any);
                any
            }
            Self::OptionalDouble(data) => {
                let mut any = WxAny::Null;
                data.get_as_any(&mut any);
                any
            }
            Self::EdaAngle(data) => {
                let mut any = WxAny::Null;
                data.get_as_any(&mut any)?;
                any
            }
            Self::Color4D(data) => {
                let mut any = WxAny::Null;
                data.get_as_any(&mut any)?;
                any
            }
        })
    }

    /// `GetLong()`: `Convert( &value )` by `GetType()` (`"double"`: `(long)` of the value,
    /// undefined outside `long`; `"long"`; `"bool"`; `"string"`: `wxAtol`, deferred), otherwise
    /// `wxFAIL_MSG` and 0. The null variant's type is `"null"`; KiCad's data classes have their
    /// own type names, so neither converts.
    pub fn get_long(&self, ctx: &mut PropertyContext<'_>) -> PropertyResult<i64> {
        match self {
            Self::Double(value) => {
                // (long) double: defined only when the truncated value fits in long.
                // Every double in [-2^63, 2^63) truncates into long; NaN fails both tests.
                if *value >= -9_223_372_036_854_775_808.0 && *value < 9_223_372_036_854_775_808.0
                {
                    Ok(*value as i64)
                } else {
                    Err(PropertyError::Properties(PropertiesError::Undefined {
                        upstream: "wxVariant::Convert(long*) of a double out of range",
                    }))
                }
            }
            Self::Long(value) => Ok(*value),
            Self::Bool(value) => Ok(i64::from(*value)),
            Self::String(_) => {
                // UNPORTED(include.properties.application.ui.p001): wxAtol
                Err(PropertyError::Properties(PropertiesError::Unported {
                    upstream: "wxAtol(const wxString&)",
                    unit: crate::wx_any::WX_INTERNALS_UNIT,
                }))
            }
            Self::Null
            | Self::OptionalInt(_)
            | Self::OptionalDouble(_)
            | Self::EdaAngle(_)
            | Self::Color4D(_) => {
                ctx.assert(&ASSERT_GET_LONG)?;
                Ok(0)
            }
        }
    }
}
