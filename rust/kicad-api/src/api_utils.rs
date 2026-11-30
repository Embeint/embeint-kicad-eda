// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/api/api_utils.h`: declarations only.
//!
//! The header declares the `kiapi::common` conversion helpers between KiCad types and the
//! generated protobuf messages, the trace mask `traceApi` and two client names. Every
//! definition is in `common/api/api_utils.cpp` (unit [`API_COMMON_CPP_UNIT`]). Their parameter
//! types (`LIB_ID`, `SHAPE_POLY_SET`, `STROKE_PARAMS`, `EDA_ITEM`, the generated messages...)
//! belong to other units, so each declaration is an [`ApiUtilsDeclaration`] that records its
//! C++ name and the default arguments the header gives it, and defers to the owner, which
//! writes the typed function with those defaults.

use crate::{ApiError, API_COMMON_CPP_UNIT};

/// A declaration of `api_utils.h`, in header order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ApiUtilsDeclaration {
    /// `extern const wxChar* const traceApi` (the `KICAD_API` trace mask).
    TraceApi,
    /// `ApiResponseStatus MakeResponseStatus( ApiStatusCode aCode, const std::string& aMessage = "" )`.
    MakeResponseStatus,
    /// `std::optional<KICAD_T> TypeNameFromAny( const google::protobuf::Any& aMessage )`.
    TypeNameFromAny,
    /// `std::optional<wxString> GeneratorTypeFromAny( const google::protobuf::Any& aMessage )`.
    GeneratorTypeFromAny,
    /// `LIB_ID UnpackLibId( const types::LibraryIdentifier& aId )`.
    UnpackLibId,
    /// `void PackLibId( types::LibraryIdentifier* aOutput, const LIB_ID& aId )`.
    PackLibId,
    /// `void PackVector2( types::Vector2&, const VECTOR2I&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    PackVector2,
    /// `VECTOR2I UnpackVector2( const types::Vector2&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    UnpackVector2,
    /// `void PackVector3D( types::Vector3D&, const VECTOR3D& )`.
    PackVector3D,
    /// `VECTOR3D UnpackVector3D( const types::Vector3D& )`.
    UnpackVector3D,
    /// `void PackBox2( types::Box2&, const BOX2I&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    PackBox2,
    /// `BOX2I UnpackBox2( const types::Box2&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    UnpackBox2,
    /// `void PackPolyLine( types::PolyLine&, const SHAPE_LINE_CHAIN&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    PackPolyLine,
    /// `SHAPE_LINE_CHAIN UnpackPolyLine( const types::PolyLine&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    UnpackPolyLine,
    /// `void PackPolySet( types::PolySet&, const SHAPE_POLY_SET&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    PackPolySet,
    /// `SHAPE_POLY_SET UnpackPolySet( const types::PolySet&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    UnpackPolySet,
    /// `void PackColor( types::Color&, const KIGFX::COLOR4D& )`.
    PackColor,
    /// `KIGFX::COLOR4D UnpackColor( const types::Color& )`.
    UnpackColor,
    /// `void PackDistance( types::Distance&, int, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    PackDistance,
    /// `int UnpackDistance( const types::Distance&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    UnpackDistance,
    /// `void PackSheetPath( types::SheetPath&, const KIID_PATH& )`.
    PackSheetPath,
    /// `KIID_PATH UnpackSheetPath( const types::SheetPath& )`.
    UnpackSheetPath,
    /// `void PackStroke( StrokeAttributes&, const STROKE_PARAMS&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    PackStroke,
    /// `void UnpackStroke( STROKE_PARAMS&, const StrokeAttributes&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    UnpackStroke,
    /// `void PackLineEnding( LineEnding&, const LINE_ENDING&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    PackLineEnding,
    /// `LINE_ENDING UnpackLineEnding( const LineEnding&, const EDA_IU_SCALE& aScale = pcbIUScale )`.
    UnpackLineEnding,
    /// `void PackCustomProperties( RepeatedPtrField<types::CustomProperty>*, const EDA_ITEM& )`.
    PackCustomProperties,
    /// `void UnpackCustomProperties( const RepeatedPtrField<types::CustomProperty>&, EDA_ITEM& )`.
    UnpackCustomProperties,
    /// `void PackProject( types::ProjectSpecifier&, const PROJECT& )`.
    PackProject,
    /// `extern const std::string KiwayClientName`.
    KiwayClientName,
    /// `extern const std::string StandaloneCrossProbeClientName`.
    StandaloneCrossProbeClientName,
    /// `bool PackKiwayApiMessage( const google::protobuf::Message&, std::string& aBytes )`.
    PackKiwayApiMessage,
    /// `void PackTextAttributes( TextAttributes&, const TEXT_ATTRIBUTES&, const EDA_IU_SCALE& aScale = pcbIUScale )`
    /// (not `KICOMMON_API`).
    PackTextAttributes,
    /// `void UnpackTextAttributes( TEXT_ATTRIBUTES&, const TextAttributes&, const EDA_IU_SCALE& aScale = pcbIUScale )`
    /// (not `KICOMMON_API`).
    UnpackTextAttributes,
}

/// The scale default `aScale = pcbIUScale`.
const PCB_SCALE: &[(&str, &str)] = &[("aScale", "pcbIUScale")];

impl ApiUtilsDeclaration {
    /// Every declaration, in header order.
    pub const ALL: [Self; 34] = [
        Self::TraceApi,
        Self::MakeResponseStatus,
        Self::TypeNameFromAny,
        Self::GeneratorTypeFromAny,
        Self::UnpackLibId,
        Self::PackLibId,
        Self::PackVector2,
        Self::UnpackVector2,
        Self::PackVector3D,
        Self::UnpackVector3D,
        Self::PackBox2,
        Self::UnpackBox2,
        Self::PackPolyLine,
        Self::UnpackPolyLine,
        Self::PackPolySet,
        Self::UnpackPolySet,
        Self::PackColor,
        Self::UnpackColor,
        Self::PackDistance,
        Self::UnpackDistance,
        Self::PackSheetPath,
        Self::UnpackSheetPath,
        Self::PackStroke,
        Self::UnpackStroke,
        Self::PackLineEnding,
        Self::UnpackLineEnding,
        Self::PackCustomProperties,
        Self::UnpackCustomProperties,
        Self::PackProject,
        Self::KiwayClientName,
        Self::StandaloneCrossProbeClientName,
        Self::PackKiwayApiMessage,
        Self::PackTextAttributes,
        Self::UnpackTextAttributes,
    ];

    /// The qualified C++ name.
    pub const fn upstream(self) -> &'static str {
        match self {
            Self::TraceApi => "traceApi",
            Self::MakeResponseStatus => "kiapi::common::MakeResponseStatus",
            Self::TypeNameFromAny => "kiapi::common::TypeNameFromAny",
            Self::GeneratorTypeFromAny => "kiapi::common::GeneratorTypeFromAny",
            Self::UnpackLibId => "kiapi::common::UnpackLibId",
            Self::PackLibId => "kiapi::common::PackLibId",
            Self::PackVector2 => "kiapi::common::PackVector2",
            Self::UnpackVector2 => "kiapi::common::UnpackVector2",
            Self::PackVector3D => "kiapi::common::PackVector3D",
            Self::UnpackVector3D => "kiapi::common::UnpackVector3D",
            Self::PackBox2 => "kiapi::common::PackBox2",
            Self::UnpackBox2 => "kiapi::common::UnpackBox2",
            Self::PackPolyLine => "kiapi::common::PackPolyLine",
            Self::UnpackPolyLine => "kiapi::common::UnpackPolyLine",
            Self::PackPolySet => "kiapi::common::PackPolySet",
            Self::UnpackPolySet => "kiapi::common::UnpackPolySet",
            Self::PackColor => "kiapi::common::PackColor",
            Self::UnpackColor => "kiapi::common::UnpackColor",
            Self::PackDistance => "kiapi::common::PackDistance",
            Self::UnpackDistance => "kiapi::common::UnpackDistance",
            Self::PackSheetPath => "kiapi::common::PackSheetPath",
            Self::UnpackSheetPath => "kiapi::common::UnpackSheetPath",
            Self::PackStroke => "kiapi::common::PackStroke",
            Self::UnpackStroke => "kiapi::common::UnpackStroke",
            Self::PackLineEnding => "kiapi::common::PackLineEnding",
            Self::UnpackLineEnding => "kiapi::common::UnpackLineEnding",
            Self::PackCustomProperties => "kiapi::common::PackCustomProperties",
            Self::UnpackCustomProperties => "kiapi::common::UnpackCustomProperties",
            Self::PackProject => "kiapi::common::PackProject",
            Self::KiwayClientName => "kiapi::common::KiwayClientName",
            Self::StandaloneCrossProbeClientName => "kiapi::common::StandaloneCrossProbeClientName",
            Self::PackKiwayApiMessage => "kiapi::common::PackKiwayApiMessage",
            Self::PackTextAttributes => "kiapi::common::PackTextAttributes",
            Self::UnpackTextAttributes => "kiapi::common::UnpackTextAttributes",
        }
    }

    /// The default arguments the header declares, as (parameter, default expression).
    pub const fn default_arguments(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::MakeResponseStatus => &[("aMessage", "\"\"")],
            Self::PackVector2
            | Self::UnpackVector2
            | Self::PackBox2
            | Self::UnpackBox2
            | Self::PackPolyLine
            | Self::UnpackPolyLine
            | Self::PackPolySet
            | Self::UnpackPolySet
            | Self::PackDistance
            | Self::UnpackDistance
            | Self::PackStroke
            | Self::UnpackStroke
            | Self::PackLineEnding
            | Self::UnpackLineEnding
            | Self::PackTextAttributes
            | Self::UnpackTextAttributes => PCB_SCALE,
            _ => &[],
        }
    }

    /// Whether the declaration is a variable rather than a function.
    pub const fn is_variable(self) -> bool {
        matches!(
            self,
            Self::TraceApi | Self::KiwayClientName | Self::StandaloneCrossProbeClientName
        )
    }

    /// The deferral for the definition, in `common/api/api_utils.cpp`.
    pub const fn unported(self) -> ApiError {
        // UNPORTED(common.api.application.ui.p005): every api_utils.h declaration.
        ApiError::Unported {
            upstream: self.upstream(),
            unit: API_COMMON_CPP_UNIT,
        }
    }
}
