// SPDX-License-Identifier: GPL-3.0-or-later
// Adapter for libs.kiplatform.include.kiplatform.application.thin.replacement.p001: the header
// libs/kiplatform/include/kiplatform/policy.h at the pin, included unchanged.
//
// It observes what the header defines: the PBOOL enumerator values and the inline template
// GetPolicyEnum<T>, instantiated with each requested T over the genuine Unix GetPolicyEnumUInt
// (os/unix/policy.cpp, compiled unchanged into the oracle for
// libs.kiplatform.os.unix.application.thin.replacement.p001), which always has no value. Through
// reference/kiplatform_policy_header_probe.cpp, which compiles the same header text in a renamed
// namespace with a GetPolicyEnumUInt body returning a chosen value, it also observes the cast of
// a stored value to T.
#include "registry.h"
#include "reference/kiplatform_policy_header_probe.h"

#include <kiplatform/policy.h>

#include <wx/string.h>

#include <cstdint>
#include <cwchar>
#include <initializer_list>
#include <limits>
#include <optional>
#include <stdexcept>
#include <string>
#include <type_traits>

namespace
{
using oracle::JSON;
namespace POLICY = KIPLATFORM::POLICY;

constexpr const char* POLICY_HEADER_UNIT =
        "libs.kiplatform.include.kiplatform.application.thin.replacement.p001";
// Request bound, identical in the Rust adapter.
constexpr size_t MAX_UNITS = 4096;

static_assert( wxUSE_UNICODE_WCHAR && !wxUSE_UNICODE_UTF8 && sizeof( wchar_t ) == 4
                       && WCHAR_MIN < 0,
               "keys are encoded as signed 32-bit wchar_t units" );
static_assert( std::is_same_v<std::underlying_type_t<POLICY::PBOOL>, int>,
               "PBOOL values travel as int" );


void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() || aInput.size() != aFields.size() )
        throw std::invalid_argument( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
    }
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );

    return aInput.at( aName ).get<std::string>();
}


// An integer in [aMin, aMax]. nlohmann stores "-0" as a signed zero, accepted here.
int64_t readInteger( const JSON& aValue, const std::string& aName, int64_t aMin, int64_t aMax )
{
    if( !aValue.is_number_integer() )
        throw std::invalid_argument( "integer out of range: " + aName );

    if( aValue.is_number_unsigned() )
    {
        if( aValue.get<uint64_t>() > static_cast<uint64_t>( aMax ) )
            throw std::invalid_argument( "integer out of range: " + aName );

        return static_cast<int64_t>( aValue.get<uint64_t>() );
    }

    const int64_t number = aValue.get<int64_t>();

    if( number < aMin || number > aMax )
        throw std::invalid_argument( "integer out of range: " + aName );

    return number;
}


// A wxString as its signed 32-bit wchar_t units.
std::wstring readUnits( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_array() )
        throw std::invalid_argument( "expected array: " + aName );

    if( aValue.size() > MAX_UNITS )
        throw std::invalid_argument( "too many entries: " + aName );

    std::wstring units;

    for( const JSON& unit : aValue )
    {
        units.push_back( static_cast<wchar_t>( readInteger( unit, aName,
                                                            std::numeric_limits<int32_t>::min(),
                                                            std::numeric_limits<int32_t>::max() ) ) );
    }

    return units;
}


JSON units( const std::wstring& aUnits )
{
    JSON array = JSON::array();

    for( const wchar_t unit : aUnits )
        array.push_back( static_cast<int32_t>( unit ) );

    return array;
}


std::string readType( const JSON& aInput )
{
    const std::string type = readText( aInput, "type" );

    if( !kiplatform_policy_header::VisitType( type, []( auto ) {} ) )
        throw std::invalid_argument( "unknown type" );

    return type;
}


JSON constants()
{
    JSON values = JSON::array();

    for( const auto& [name, value] : { std::pair{ "ENABLED", POLICY::PBOOL::ENABLED },
                                       std::pair{ "DISABLED", POLICY::PBOOL::DISABLED },
                                       std::pair{ "NOT_CONFIGURED", POLICY::PBOOL::NOT_CONFIGURED } } )
    {
        values.push_back( JSON::array( { name, static_cast<int>( value ) } ) );
    }

    return { { "pbool", values } };
}


// The genuine template over the genuine Unix GetPolicyEnumUInt.
JSON getPolicyEnum( const JSON& aInput )
{
    checkKeys( aInput, { "op", "type", "key" } );
    const std::string  type = readType( aInput );
    const std::wstring units = readUnits( aInput.at( "key" ), "key" );

    // The genuine key: every unit, including NULs, by explicit length.
    const wxString key( units.data(), units.size() );

    if( std::wstring( key.wc_str(), key.length() ) != units )
        throw std::logic_error( "wxString did not retain every key unit" );

    JSON value;
    kiplatform_policy_header::VisitType( type,
            [&]( auto aTag )
            {
                using T = decltype( aTag );
                value = kiplatform_policy_header::Encode( POLICY::GetPolicyEnum<T>( key ) );
            } );

    return { { "key_length", key.length() }, { "value", value } };
}


JSON getPolicyEnumProbe( const JSON& aInput )
{
    checkKeys( aInput, { "op", "type", "key", "stored" } );
    const std::string  type = readType( aInput );
    const std::wstring key = readUnits( aInput.at( "key" ), "key" );
    const JSON&        storedValue = aInput.at( "stored" );
    std::optional<std::uint32_t> stored;

    if( !storedValue.is_null() )
    {
        stored = static_cast<std::uint32_t>(
                readInteger( storedValue, "stored", 0, std::numeric_limits<std::uint32_t>::max() ) );
    }

    const kiplatform_policy_header::PROBE_CALL call =
            kiplatform_policy_header::CallGetPolicyEnum( type, key, stored );

    return { { "calls", call.calls }, { "key", units( call.key ) }, { "value", call.value } };
}


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );

    if( op == "constants" )
    {
        checkKeys( aInput, { "op" } );
        return constants();
    }

    if( op == "get_policy_enum" )
        return getPolicyEnum( aInput );

    if( op == "get_policy_enum_probe" )
        return getPolicyEnumProbe( aInput );

    throw std::invalid_argument( "unknown operation" );
}
} // namespace

namespace oracle
{
void RegisterKiplatformPolicyHeaderP001( REGISTRY& aRegistry )
{
    aRegistry.Add( POLICY_HEADER_UNIT, "libs/kiplatform/include/kiplatform/policy.h", run );
}
} // namespace oracle
