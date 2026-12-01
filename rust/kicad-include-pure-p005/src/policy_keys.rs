// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/policy_keys.h`: the policy registry keys and `POLICY_CURL_SSL_REVOKE`.
//!
//! The three `POLICY_KEY_*` macros expand to `wxT( "..." )` wide literals, kept as their
//! `wchar_t` units. [`PolicyCurlSslRevoke`] is owned here; it was first a minimum co-port in
//! `kicad_kiplatform::policy` (unit `libs.kiplatform.include.kiplatform.application.thin.replacement.p001`,
//! whose `GetPolicyEnum<T>` KiCad instantiates with it), which now re-exports this type.

use crate::scoped_enum;
use kicad_map_helpers::WChar;

/// `POLICY_KEY_DATACOLLECTION`: `wxT( "DataCollection" )`.
pub const POLICY_KEY_DATACOLLECTION: &[WChar] = &[
    0x44, 0x61, 0x74, 0x61, 0x43, 0x6F, 0x6C, 0x6C, 0x65, 0x63, 0x74, 0x69, 0x6F, 0x6E,
];

/// `POLICY_KEY_PCM`: `wxT( "PluginAndContentManager" )`.
pub const POLICY_KEY_PCM: &[WChar] = &[
    0x50, 0x6C, 0x75, 0x67, 0x69, 0x6E, 0x41, 0x6E, 0x64, 0x43, 0x6F, 0x6E, 0x74, 0x65, 0x6E, 0x74,
    0x4D, 0x61, 0x6E, 0x61, 0x67, 0x65, 0x72,
];

/// `POLICY_KEY_REQUESTS_CURL_REVOKE`: `wxT( "curl\\SslRevoke" )`, one backslash.
pub const POLICY_KEY_REQUESTS_CURL_REVOKE: &[WChar] = &[
    0x63, 0x75, 0x72, 0x6C, 0x5C, 0x53, 0x73, 0x6C, 0x52, 0x65, 0x76, 0x6F, 0x6B, 0x65,
];

scoped_enum! {
    /// `enum class POLICY_CURL_SSL_REVOKE : std::uint32_t`. Its underlying type is
    /// `std::uint32_t`, so every `std::uint32_t` is a value; the value is kept as that integer
    /// with the three enumerators as constants.
    PolicyCurlSslRevoke: u32 {
        /// `DEFAULT = 0`.
        DEFAULT = 0,
        /// `BEST_EFFORT = 1`.
        BEST_EFFORT = 1,
        /// `NONE = 2`.
        NONE = 2,
    }
}
