// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2017  Cirilo Bernardo
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.

//! `idf_helpers.h`: its constants and the `IDF3` parsing and formatting functions, all of
//! which are in `idf_helpers.cpp` ([`IDF_COMMON_UNIT`]).
//!
//! The header's `ERROR_IDF` macro writes `"* " __FILE__ ":" __LINE__ ":" __FUNCTION__ "(): "`
//! to `std::cerr`; it is a host diagnostic used only by out-of-line bodies, whose owners port
//! it with them.

use crate::idf3::{IdfLayer, IdfPlacement, KeyOwner};
use crate::{unported, IdfError, IDF_COMMON_UNIT};

/// `IDF_MIN_DIA_MM`: the minimum drill diameter / slot width represented in IDF output (mm).
pub const IDF_MIN_DIA_MM: f64 = 0.001;

/// `IDF_MIN_DIA_THOU`: the minimum drill diameter / slot width in thou.
pub const IDF_MIN_DIA_THOU: f64 = 0.00039;

/// `IDF_MIN_DIA_TNM`: the minimum drill diameter / slot width in ten-nanometre units (an
/// `int` literal).
pub const IDF_MIN_DIA_TNM: i32 = 100;

/// `IDF_THOU_TO_MM`: conversion from thou to mm.
pub const IDF_THOU_TO_MM: f64 = 0.0254;

/// `IDF_TNM_TO_MM`: conversion from TNM to mm.
pub const IDF_TNM_TO_MM: f64 = 0.00001;

/// `bool FetchIDFLine( std::istream& aModel, std::string& aLine, bool& isComment,
/// std::streampos& aFilePos )`.
pub fn fetch_idf_line<S: ?Sized, P: ?Sized>(
    _model: &mut S,
    _line: &mut Vec<u8>,
    _is_comment: &mut bool,
    _file_pos: &mut P,
) -> Result<bool, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::FetchIDFLine
    unported("IDF3::FetchIDFLine", IDF_COMMON_UNIT)
}

/// `bool GetIDFString( const std::string& aLine, std::string& aIDFString, bool& hasQuotes,
/// int& aIndex )`.
pub fn get_idf_string(
    _line: &[u8],
    _idf_string: &mut Vec<u8>,
    _has_quotes: &mut bool,
    _index: &mut i32,
) -> Result<bool, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::GetIDFString
    unported("IDF3::GetIDFString", IDF_COMMON_UNIT)
}

/// `bool CompareToken( const char* aTokenString, const std::string& aInputString )`.
pub fn compare_token(_token_string: &[u8], _input_string: &[u8]) -> Result<bool, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::CompareToken
    unported("IDF3::CompareToken", IDF_COMMON_UNIT)
}

/// `bool ParseOwner( const std::string& aToken, IDF3::KEY_OWNER& aOwner )`.
pub fn parse_owner(_token: &[u8], _owner: &mut KeyOwner) -> Result<bool, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::ParseOwner
    unported("IDF3::ParseOwner", IDF_COMMON_UNIT)
}

/// `bool ParseIDFLayer( const std::string& aToken, IDF3::IDF_LAYER& aLayer )`.
pub fn parse_idf_layer(_token: &[u8], _layer: &mut IdfLayer) -> Result<bool, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::ParseIDFLayer
    unported("IDF3::ParseIDFLayer", IDF_COMMON_UNIT)
}

/// `bool WriteLayersText( std::ostream& aBoardFile, IDF3::IDF_LAYER aLayer )`.
pub fn write_layers_text<S: ?Sized>(
    _board_file: &mut S,
    _layer: IdfLayer,
) -> Result<bool, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::WriteLayersText
    unported("IDF3::WriteLayersText", IDF_COMMON_UNIT)
}

/// `std::string GetPlacementString( IDF3::IDF_PLACEMENT aPlacement )`.
pub fn get_placement_string(_placement: IdfPlacement) -> Result<Vec<u8>, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::GetPlacementString
    unported("IDF3::GetPlacementString", IDF_COMMON_UNIT)
}

/// `std::string GetLayerString( IDF3::IDF_LAYER aLayer )`.
pub fn get_layer_string(_layer: IdfLayer) -> Result<Vec<u8>, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::GetLayerString
    unported("IDF3::GetLayerString", IDF_COMMON_UNIT)
}

/// `std::string GetOwnerString( IDF3::KEY_OWNER aOwner )`.
pub fn get_owner_string(_owner: KeyOwner) -> Result<Vec<u8>, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::GetOwnerString
    unported("IDF3::GetOwnerString", IDF_COMMON_UNIT)
}
