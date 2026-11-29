// SPDX-License-Identifier: GPL-3.0-or-later
//! The recording host and test type, the Rust counterparts of
//! `port/oracle/reference/kiplatform_policy_header_probe.cpp` and
//! `kiplatform_policy_header_probe.h`.

use kicad_kiplatform::policy::{FromPolicyUInt, PBool, PolicyPlatform};
use kicad_map_helpers::{WChar, WxString};

/// A `GetPolicyEnumUInt` body that records the key it receives and returns a fixed value.
pub struct RecordingPolicy {
    /// `GetPolicyEnumUInt` calls received.
    pub calls: u32,
    /// The last key received, as its units.
    pub key: Vec<WChar>,
    stored: Option<u32>,
}

impl RecordingPolicy {
    /// A body returning `stored`.
    pub fn new(stored: Option<u32>) -> Self {
        Self {
            calls: 0,
            key: Vec::new(),
            stored,
        }
    }
}

impl PolicyPlatform for RecordingPolicy {
    /// Not reached: `GetPolicyEnum<T>` calls only `GetPolicyEnumUInt`, and the probe defines
    /// no `GetPolicyBool` body.
    fn get_policy_bool(&mut self, _key: &WxString) -> PBool {
        PBool::NotConfigured
    }

    fn get_policy_enum_uint(&mut self, key: &WxString) -> Option<u32> {
        self.calls += 1;
        self.key = key.units().to_vec();
        self.stored
    }
}

/// The probe header's `enum class INT8_ENUM : std::int8_t {}`: `static_cast` from
/// `std::uint32_t` converts to the underlying `std::int8_t` first (modulo 2^8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Int8Enum(pub i8);

impl FromPolicyUInt for Int8Enum {
    fn from_policy_uint(value: u32) -> Self {
        Self(i8::from_policy_uint(value))
    }
}
