// SPDX-License-Identifier: GPL-3.0-or-later
//! `KIPLATFORM::POLICY`: the header `libs/kiplatform/include/kiplatform/policy.h` (unit
//! [`crate::HEADER_UNIT`]) and its Unix source `libs/kiplatform/os/unix/policy.cpp` (unit
//! [`crate::UNIT`]).
//!
//! The header defines [`PBool`] and the inline template [`get_policy_enum`], and declares
//! `GetPolicyBool` and `GetPolicyEnumUInt`, whose bodies are per platform: the host boundary
//! [`PolicyPlatform`]. Unix KiCad has no administrative policy store: [`UnixPolicy`] (the
//! free functions [`get_policy_bool`] and [`get_policy_enum_uint`]) returns the "not
//! configured" answer for every key without reading it. The Windows (registry) and macOS
//! bodies are the blocked units `libs.kiplatform.os.windows.application.ui.p001` and
//! `libs.kiplatform.os.apple.application.ui.p001`.

use kicad_map_helpers::WxString;

/// `enum class KIPLATFORM::POLICY::PBOOL` from `libs/kiplatform/include/kiplatform/policy.h`.
///
/// Owned by [`crate::HEADER_UNIT`]; first co-ported with its three enumerators by
/// [`crate::UNIT`]. No header or Unix body takes a `PBOOL` as input, so only the named
/// values are represented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PBool {
    /// `PBOOL::ENABLED`, 0.
    Enabled = 0,
    /// `PBOOL::DISABLED`, 1.
    Disabled = 1,
    /// `PBOOL::NOT_CONFIGURED`, 2.
    NotConfigured = 2,
}

impl PBool {
    /// The enumerators in declaration order, with their names.
    pub const ENUMERATORS: [(&'static str, Self); 3] = [
        ("ENABLED", Self::Enabled),
        ("DISABLED", Self::Disabled),
        ("NOT_CONFIGURED", Self::NotConfigured),
    ];

    /// `static_cast<int>( aValue )`: the scoped enumeration's underlying type is `int`.
    pub const fn value(self) -> i32 {
        self as i32
    }
}

/// `PBOOL KIPLATFORM::POLICY::GetPolicyBool( const wxString& aKey )` (Unix).
///
/// The key is the accepted `wxString` replacement ([`WxString`], 32-bit signed
/// `wchar_t` units of the pinned wxGTK build). It is accepted and ignored, as in the
/// reference, so every key, including empty, NUL-bearing, surrogate and negative
/// units, gives the same answer.
pub fn get_policy_bool(_key: &WxString) -> PBool {
    PBool::NotConfigured
}

/// `std::optional<std::uint32_t> KIPLATFORM::POLICY::GetPolicyEnumUInt( const wxString& aKey )`
/// (Unix).
///
/// The key is accepted and ignored, as in the reference.
pub fn get_policy_enum_uint(_key: &WxString) -> Option<u32> {
    None
}

/// The policy functions `policy.h` declares, implemented per platform.
pub trait PolicyPlatform {
    /// `PBOOL GetPolicyBool( const wxString& aKey )`.
    fn get_policy_bool(&mut self, key: &WxString) -> PBool;

    /// `std::optional<std::uint32_t> GetPolicyEnumUInt( const wxString& aKey )`.
    fn get_policy_enum_uint(&mut self, key: &WxString) -> Option<u32>;
}

/// The Unix bodies, `libs/kiplatform/os/unix/policy.cpp`: [`get_policy_bool`] and
/// [`get_policy_enum_uint`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnixPolicy;

impl PolicyPlatform for UnixPolicy {
    fn get_policy_bool(&mut self, key: &WxString) -> PBool {
        get_policy_bool(key)
    }

    fn get_policy_enum_uint(&mut self, key: &WxString) -> Option<u32> {
        get_policy_enum_uint(key)
    }
}

/// `static_cast<T>( std::uint32_t )`, the conversion `GetPolicyEnum<T>` applies, for a `T` it
/// is defined for.
///
/// An integral `T` takes the value modulo 2^N (C++20 integral conversion), `bool` is
/// `value != 0`, and an enumeration with a fixed underlying type converts to that type first
/// ([expr.static.cast]). A `T` for which the cast is not defined for every `std::uint32_t`
/// (an enumeration without a fixed underlying type whose range excludes the value) has no
/// implementation.
pub trait FromPolicyUInt: Sized {
    /// `static_cast<Self>( value )`.
    fn from_policy_uint(value: u32) -> Self;
}

macro_rules! integral_from_policy_uint {
    ($($t:ty),*) => {
        $(impl FromPolicyUInt for $t {
            fn from_policy_uint(value: u32) -> Self {
                // Integral conversion: the value modulo 2^N, as `as` truncates or extends.
                value as $t
            }
        })*
    };
}

integral_from_policy_uint!(u8, i8, u16, i16, u32, i32, u64, i64);

impl FromPolicyUInt for bool {
    fn from_policy_uint(value: u32) -> Self {
        value != 0
    }
}

/// `enum class POLICY_CURL_SSL_REVOKE : std::uint32_t` from `include/policy_keys.h`, the one
/// type KiCad instantiates `GetPolicyEnum<T>` with (`common/kicad_curl/kicad_curl_easy.cpp`,
/// Windows only).
///
/// Minimum co-port: the type is owned by `include.application.pure.p005` (recorded in its
/// notes). Its underlying type is `std::uint32_t`, so every `std::uint32_t` is a value; the
/// value is kept as that integer with the three enumerators as constants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PolicyCurlSslRevoke(u32);

impl PolicyCurlSslRevoke {
    /// `POLICY_CURL_SSL_REVOKE::DEFAULT = 0`.
    pub const DEFAULT: Self = Self(0);
    /// `POLICY_CURL_SSL_REVOKE::BEST_EFFORT = 1`.
    pub const BEST_EFFORT: Self = Self(1);
    /// `POLICY_CURL_SSL_REVOKE::NONE = 2`.
    pub const NONE: Self = Self(2);

    /// `static_cast<std::uint32_t>( aValue )`.
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl FromPolicyUInt for PolicyCurlSslRevoke {
    fn from_policy_uint(value: u32) -> Self {
        Self(value)
    }
}

/// `template <typename T> std::optional<T> GetPolicyEnum( const wxString& aKey )`.
///
/// Calls `GetPolicyEnumUInt( aKey )` on `platform`; a value is cast to `T`, no value is
/// `std::nullopt`.
pub fn get_policy_enum<T: FromPolicyUInt, P: PolicyPlatform + ?Sized>(
    platform: &mut P,
    key: &WxString,
) -> Option<T> {
    let val = platform.get_policy_enum_uint(key);

    if let Some(val) = val {
        return Some(T::from_policy_uint(val));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use kicad_map_helpers::{WChar, WxError};

    #[test]
    fn unix_bodies_are_constant_for_any_key() -> Result<(), WxError> {
        let keys: [&[WChar]; 5] = [
            &[],
            &[0],
            &[0xD800, 0x11_0000],
            &[-1; 8],
            &[WChar::MIN, WChar::MAX],
        ];
        for units in keys {
            let key = WxString::from_units(units)?;
            assert_eq!(key.units(), units);
            assert_eq!(get_policy_bool(&key), PBool::NotConfigured);
            assert_eq!(get_policy_enum_uint(&key), None);
            assert_eq!(UnixPolicy.get_policy_bool(&key), PBool::NotConfigured);
            assert_eq!(get_policy_enum::<u32, _>(&mut UnixPolicy, &key), None);
            assert_eq!(
                get_policy_enum::<PolicyCurlSslRevoke, _>(&mut UnixPolicy, &key),
                None
            );
        }
        Ok(())
    }

    #[test]
    fn enumerators_count_from_zero_in_declaration_order() {
        for (index, (_, value)) in PBool::ENUMERATORS.iter().enumerate() {
            assert_eq!(usize::try_from(value.value()).ok(), Some(index));
        }
    }

    struct Stored(Option<u32>, usize);

    impl PolicyPlatform for Stored {
        fn get_policy_bool(&mut self, _key: &WxString) -> PBool {
            PBool::Enabled
        }

        fn get_policy_enum_uint(&mut self, _key: &WxString) -> Option<u32> {
            self.1 += 1;
            self.0
        }
    }

    #[test]
    fn a_stored_value_is_cast_to_the_type() {
        let key = WxString::new();
        let mut host = Stored(Some(0xFFFF_FF81), 0);
        assert_eq!(
            get_policy_enum::<u32, _>(&mut host, &key),
            Some(0xFFFF_FF81)
        );
        assert_eq!(get_policy_enum::<i32, _>(&mut host, &key), Some(-127));
        assert_eq!(get_policy_enum::<u8, _>(&mut host, &key), Some(0x81));
        assert_eq!(get_policy_enum::<i8, _>(&mut host, &key), Some(-127));
        assert_eq!(
            get_policy_enum::<i64, _>(&mut host, &key),
            Some(0xFFFF_FF81)
        );
        assert_eq!(get_policy_enum::<bool, _>(&mut host, &key), Some(true));
        assert_eq!(
            get_policy_enum::<PolicyCurlSslRevoke, _>(&mut host, &key)
                .map(PolicyCurlSslRevoke::value),
            Some(0xFFFF_FF81)
        );
        assert_eq!(host.1, 7);
        let mut host = Stored(None, 0);
        assert_eq!(get_policy_enum::<bool, _>(&mut host, &key), None);
        assert_eq!(host.1, 1);
    }
}
