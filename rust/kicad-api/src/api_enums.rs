// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/api/api_enums.h`: the primary templates
//!
//! ```cpp
//! template<typename KiCadEnum, typename ProtoEnum> KiCadEnum FromProtoEnum( ProtoEnum aEnumValue );
//! template<typename KiCadEnum, typename ProtoEnum> ProtoEnum ToProtoEnum( KiCadEnum aEnumValue );
//! ```
//!
//! The header declares them without a definition, so only the explicit specialisations exist
//! (in `common/api/api_enums.cpp`, `eeschema/api/api_sch_enums.cpp` and the pcbnew API
//! units); a call naming any other pair does not link. Here each specialisation is an
//! implementation of [`FromProtoEnum`] or [`ToProtoEnum`] for its pair, written by the unit
//! that owns it, and a pair without one does not compile.

/// `FromProtoEnum<KiCadEnum, ProtoEnum>`: implemented for `KiCadEnum` once per specialised
/// `ProtoEnum`.
pub trait FromProtoEnum<ProtoEnum>: Sized {
    /// The specialisation's body.
    fn from_proto_enum(value: ProtoEnum) -> Self;
}

/// `ToProtoEnum<KiCadEnum, ProtoEnum>`: implemented for `KiCadEnum` once per specialised
/// `ProtoEnum`.
pub trait ToProtoEnum<ProtoEnum> {
    /// The specialisation's body.
    fn to_proto_enum(self) -> ProtoEnum;
}

/// `FromProtoEnum<KiCadEnum>( aEnumValue )`, with both template arguments explicit at the call.
pub fn from_proto_enum<KiCadEnum: FromProtoEnum<ProtoEnum>, ProtoEnum>(
    value: ProtoEnum,
) -> KiCadEnum {
    KiCadEnum::from_proto_enum(value)
}

/// `ToProtoEnum<KiCadEnum, ProtoEnum>( aEnumValue )`.
pub fn to_proto_enum<KiCadEnum: ToProtoEnum<ProtoEnum>, ProtoEnum>(value: KiCadEnum) -> ProtoEnum {
    value.to_proto_enum()
}
