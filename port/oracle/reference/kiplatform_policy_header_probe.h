// SPDX-License-Identifier: GPL-3.0-or-later
// Shared by shims/kiplatform_policy_header_p001.cpp and
// reference/kiplatform_policy_header_probe.cpp, the adapter and probe of
// libs.kiplatform.include.kiplatform.application.thin.replacement.p001
// (libs/kiplatform/include/kiplatform/policy.h).
//
// The template GetPolicyEnum<T> is instantiated with each T named by the request: the integral
// types, bool, the pinned POLICY_CURL_SSL_REVOKE (include/policy_keys.h, the one type KiCad
// instantiates it with) and an adapter-local scoped enumeration with a signed 8-bit underlying
// type. Every one of them is defined for every std::uint32_t by static_cast; an enumeration
// without a fixed underlying type is not, and is not offered.
#pragma once

#include "registry.h"

#include <policy_keys.h>

#include <cstdint>
#include <optional>
#include <string>
#include <type_traits>

namespace kiplatform_policy_header
{
// A scoped enumeration with a fixed signed 8-bit underlying type: static_cast from
// std::uint32_t converts to std::int8_t first (modulo 2^8).
enum class INT8_ENUM : std::int8_t
{
};


// The reply value of a std::optional<T>: null, a JSON boolean, or the integer (an
// enumeration as its underlying integer).
template <typename T>
oracle::JSON Encode( const std::optional<T>& aValue )
{
    if( !aValue )
        return nullptr;

    if constexpr( std::is_same_v<T, bool> )
    {
        return *aValue;
    }
    else if constexpr( std::is_enum_v<T> )
    {
        using U = std::underlying_type_t<T>;

        if constexpr( std::is_signed_v<U> )
            return static_cast<int64_t>( static_cast<U>( *aValue ) );
        else
            return static_cast<uint64_t>( static_cast<U>( *aValue ) );
    }
    else if constexpr( std::is_signed_v<T> )
    {
        return static_cast<int64_t>( *aValue );
    }
    else
    {
        return static_cast<uint64_t>( *aValue );
    }
}


// Call aVisit with a value-initialized T for the type named aType; false for an unknown name.
template <typename VISIT>
bool VisitType( const std::string& aType, VISIT&& aVisit )
{
    if( aType == "uint32_t" )
        aVisit( std::uint32_t() );
    else if( aType == "int32_t" )
        aVisit( std::int32_t() );
    else if( aType == "uint16_t" )
        aVisit( std::uint16_t() );
    else if( aType == "int16_t" )
        aVisit( std::int16_t() );
    else if( aType == "uint8_t" )
        aVisit( std::uint8_t() );
    else if( aType == "int8_t" )
        aVisit( std::int8_t() );
    else if( aType == "uint64_t" )
        aVisit( std::uint64_t() );
    else if( aType == "int64_t" )
        aVisit( std::int64_t() );
    else if( aType == "bool" )
        aVisit( bool() );
    else if( aType == "POLICY_CURL_SSL_REVOKE" )
        aVisit( POLICY_CURL_SSL_REVOKE() );
    else if( aType == "INT8_ENUM" )
        aVisit( INT8_ENUM() );
    else
        return false;

    return true;
}


// What the probe's GetPolicyEnumUInt received and what GetPolicyEnum<T> returned.
struct PROBE_CALL
{
    int          calls = 0;
    std::wstring key;
    oracle::JSON value;
};

// GetPolicyEnum<T>( aKey ) through the renamed-namespace header, whose GetPolicyEnumUInt body
// returns aStored. aType is a name VisitType accepts.
PROBE_CALL CallGetPolicyEnum( const std::string& aType, const std::wstring& aKey,
                              const std::optional<std::uint32_t>& aStored );
} // namespace kiplatform_policy_header
