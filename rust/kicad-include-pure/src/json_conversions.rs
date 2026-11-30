// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/json_conversions.h`: the free `to_json`/`from_json` overloads for `wxString`,
//! defined in `common/json_conversions.cpp` ([`REALIGNMENT_JSON_UNIT`]). `J` is the host's
//! `nlohmann::json` value.

use kicad_map_helpers::wx_string::WxString;

use crate::{unported, Result, REALIGNMENT_JSON_UNIT};

/// `void to_json( nlohmann::json& aJson, const wxString& aString )`.
pub fn to_json<J>(_json: &mut J, _string: &WxString) -> Result<()> {
    // UNPORTED(common.application.ui.p024): to_json(nlohmann::json&, const wxString&)
    unported(
        "to_json(nlohmann::json&, const wxString&)",
        REALIGNMENT_JSON_UNIT,
    )
}

/// `void from_json( const nlohmann::json& aJson, wxString& aString )`.
pub fn from_json<J>(_json: &J, _string: &mut WxString) -> Result<()> {
    // UNPORTED(common.application.ui.p024): from_json(const nlohmann::json&, wxString&)
    unported(
        "from_json(const nlohmann::json&, wxString&)",
        REALIGNMENT_JSON_UNIT,
    )
}
