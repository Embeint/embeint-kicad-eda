// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/refdes_utils.h`: the `UTIL` reference designator functions.
//!
//! The header only declares them; every body is in `common/refdes_utils.cpp`, owned by
//! [`COMMON_UI_P032`].

use crate::{unported, Result, COMMON_UI_P032};
use kicad_map_helpers::WxString;

/// `wxString UTIL::GetRefDesPrefix( const wxString& aRefDes )`.
pub fn get_ref_des_prefix(_ref_des: &WxString) -> Result<WxString> {
    // UNPORTED(common.application.ui.p032): UTIL::GetRefDesPrefix(const wxString&)
    unported("UTIL::GetRefDesPrefix(const wxString&)", COMMON_UI_P032)
}

/// `wxString UTIL::GetRefDesUnannotated( const wxString& aRefDes )`.
pub fn get_ref_des_unannotated(_ref_des: &WxString) -> Result<WxString> {
    // UNPORTED(common.application.ui.p032): UTIL::GetRefDesUnannotated(const wxString&)
    unported(
        "UTIL::GetRefDesUnannotated(const wxString&)",
        COMMON_UI_P032,
    )
}

/// `int UTIL::GetRefDesNumber( const wxString& aRefDes )`.
pub fn get_ref_des_number(_ref_des: &WxString) -> Result<i32> {
    // UNPORTED(common.application.ui.p032): UTIL::GetRefDesNumber(const wxString&)
    unported("UTIL::GetRefDesNumber(const wxString&)", COMMON_UI_P032)
}

/// `wxString UTIL::FormatRefDesRanges( const std::vector<wxString>& aReferences,
/// const wxString& aRefDelimiter, const wxString& aRefRangeDelimiter )`.
pub fn format_ref_des_ranges(
    _references: &[WxString],
    _ref_delimiter: &WxString,
    _ref_range_delimiter: &WxString,
) -> Result<WxString> {
    // UNPORTED(common.application.ui.p032): UTIL::FormatRefDesRanges(const std::vector<wxString>&, const wxString&, const wxString&)
    unported(
        "UTIL::FormatRefDesRanges(const std::vector<wxString>&, const wxString&, const wxString&)",
        COMMON_UI_P032,
    )
}

/// `wxString UTIL::FormatRefDesRanges( const std::vector<std::pair<wxString, wxString>>&
/// aBasesAndSuffixes, const wxString& aRefDelimiter, const wxString& aRefRangeDelimiter )`.
pub fn format_ref_des_ranges_with_suffixes(
    _bases_and_suffixes: &[(WxString, WxString)],
    _ref_delimiter: &WxString,
    _ref_range_delimiter: &WxString,
) -> Result<WxString> {
    // UNPORTED(common.application.ui.p032): UTIL::FormatRefDesRanges(const std::vector<std::pair<wxString, wxString>>&, const wxString&, const wxString&)
    unported(
        "UTIL::FormatRefDesRanges(const std::vector<std::pair<wxString, wxString>>&, const wxString&, const wxString&)",
        COMMON_UI_P032,
    )
}
