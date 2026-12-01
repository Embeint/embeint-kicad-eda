// SPDX-License-Identifier: GPL-3.0-or-later
// Request decoding shared by the adapter and probes of unit include.application.pure.p001.
// rust/kicad-include-base-shim mirrors every check and message.
#pragma once

#include <nlohmann/json.hpp>
#include <bit>
#include <climits>
#include <cstdint>
#include <initializer_list>
#include <iomanip>
#include <locale>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

namespace include_pure_p001_input
{
using JSON = nlohmann::json;

/// Most steps (and list elements) in one request.
constexpr size_t      LIMIT = 4096;
/// Largest BASE_SET size or position a request may name (SIZE_MAX is also a position).
constexpr uint64_t    MAX_BITS = uint64_t( 1 ) << 16;
constexpr const char* UNDEFINED = "undefined include operation";

[[noreturn]] inline void refuse( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


inline const JSON& object( const JSON& aValue )
{
    if( !aValue.is_object() )
        refuse( "expected object" );

    return aValue;
}


inline void checkKeys( const JSON& aValue, std::initializer_list<const char*> aKeys )
{
    if( aValue.size() != aKeys.size() )
        refuse( "unexpected or missing field" );

    for( const char* key : aKeys )
        if( !aValue.contains( key ) )
            refuse( "unexpected or missing field" );
}


inline const JSON& field( const JSON& aValue, const char* aKey )
{
    if( !aValue.contains( aKey ) )
        refuse( "unexpected or missing field" );

    return aValue.at( aKey );
}


inline std::string readString( const JSON& aValue )
{
    if( !aValue.is_string() )
        refuse( "expected string" );

    return aValue.get<std::string>();
}


inline std::string readOp( const JSON& aValue )
{
    if( !aValue.contains( "op" ) || !aValue.at( "op" ).is_string() )
        refuse( "expected op string" );

    return aValue.at( "op" ).get<std::string>();
}


inline bool isInt64( const JSON& aValue )
{
    if( !aValue.is_number_integer() )
        return false;

    return !aValue.is_number_unsigned() || aValue.get<uint64_t>() <= uint64_t( INT64_MAX );
}


inline int64_t readInt64( const JSON& aValue )
{
    if( !isInt64( aValue ) )
        refuse( "integer out of range" );

    return aValue.get<int64_t>();
}


inline int readInt( const JSON& aValue )
{
    const int64_t n = readInt64( aValue );

    if( n < INT_MIN || n > INT_MAX )
        refuse( "integer out of range" );

    return int( n );
}


/// Any uint64_t.
inline uint64_t readUint64( const JSON& aValue )
{
    if( aValue.is_number_unsigned() )
        return aValue.get<uint64_t>();

    if( !aValue.is_number_integer() || aValue.get<int64_t>() < 0 )
        refuse( "integer out of range" );

    return uint64_t( aValue.get<int64_t>() );
}


inline bool readBool( const JSON& aValue )
{
    if( !aValue.is_boolean() )
        refuse( "expected bool" );

    return aValue.get<bool>();
}


inline const JSON& array( const JSON& aValue )
{
    if( !aValue.is_array() )
        refuse( "expected array" );

    return aValue;
}


inline const JSON& readList( const JSON& aValue )
{
    const JSON& list = array( aValue );

    if( list.size() > LIMIT )
        refuse( "too many steps" );

    return list;
}


/// 16 lower-case hex digits as a 64-bit unsigned value.
inline uint64_t readHex64( const JSON& aValue )
{
    if( !aValue.is_string() )
        refuse( "expected hex" );

    const std::string text = aValue.get<std::string>();

    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        refuse( "invalid hex" );

    return std::stoull( text, nullptr, 16 );
}


inline double decodeBits( const JSON& aValue )
{
    return std::bit_cast<double>( readHex64( aValue ) );
}


inline JSON hex64( uint64_t aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << aValue;
    return s.str();
}


inline JSON bits( double aValue )
{
    return hex64( std::bit_cast<uint64_t>( aValue ) );
}


/// Bytes as an even number of lower-case hex digits (at most LIMIT bytes).
inline std::string readBytes( const JSON& aValue )
{
    if( !aValue.is_string() )
        refuse( "expected hex" );

    const std::string text = aValue.get<std::string>();

    if( text.size() % 2 != 0 || text.size() > 2 * LIMIT
        || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
    {
        refuse( "invalid hex" );
    }

    std::string bytes;

    for( size_t i = 0; i < text.size(); i += 2 )
        bytes.push_back( static_cast<char>( std::stoi( text.substr( i, 2 ), nullptr, 16 ) ) );

    return bytes;
}
} // namespace include_pure_p001_input


namespace oracle
{
/// reference/include_pure_p001_defaults.cpp: the "defaults" request.
nlohmann::json IncludePureP001Defaults( const nlohmann::json& aInput );

/// reference/include_pure_p001_formatter.cpp: the "column_formatter" request.
nlohmann::json IncludePureP001ColumnFormatter( const nlohmann::json& aInput );
} // namespace oracle
