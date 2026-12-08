// SPDX-License-Identifier: GPL-3.0-or-later
// Only genuine pinned table reads and FindResistorDividers supply results.
#include "registry.h"
#include <newstroke_font.h>
#include <r_divider_solver.h>
#include <algorithm>
#include <bit>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <sstream>

namespace oracle
{
static void Keys( const JSON& v, std::initializer_list<const char*> keys )
{
    if( !v.is_object() || v.size() != keys.size() )
        throw std::invalid_argument( "unexpected or missing field" );
    for( auto key : keys )
        if( !v.contains( key ) ) throw std::invalid_argument( "unexpected or missing field" );
}
static double Double( const JSON& v )
{
    if( !v.is_string() ) throw std::invalid_argument( "expected 16 lowercase hex digits" );
    const std::string s = v.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( "expected 16 lowercase hex digits" );
    return std::bit_cast<double>( uint64_t( std::stoull( s, nullptr, 16 ) ) );
}
static std::string Bits( double v )
{
    std::ostringstream out;
    out << std::hex << std::setfill( '0' ) << std::setw( 16 ) << std::bit_cast<uint64_t>( v );
    return out.str();
}
static JSON Leg( const R_DIVIDER_LEG& leg )
{
    return JSON::array( { Bits( leg.Value ), Bits( leg.A ), Bits( leg.B ), leg.Parallel } );
}
static JSON RunFontDividers( const JSON& input )
{
    if( !input.is_object() || !input.contains( "op" ) || !input.at( "op" ).is_string() )
        throw std::invalid_argument( "expected op string" );
    if( input.at( "op" ) == "font" )
    {
        Keys( input, { "op", "start", "count" } );
        const int start = Integer( input, "start", 0, newstroke_font_bufsize );
        const int count = Integer( input, "count", 0, 512 );
        if( count > newstroke_font_bufsize - start ) throw std::invalid_argument( "font range outside table" );
        JSON glyphs = JSON::array();
        for( int i = start; i < start + count; ++i ) glyphs.push_back( newstroke_font[i] );
        return JSON{ { "size", newstroke_font_bufsize }, { "start", start }, { "glyphs", glyphs } };
    }
    if( input.at( "op" ) != "solve" ) throw std::invalid_argument( "unknown op" );
    Keys( input, { "op", "ratio", "impedance", "mode", "target", "resistors" } );
    const double ratio = Double( input.at( "ratio" ) );
    const double impedance = Double( input.at( "impedance" ) );
    const int mode = Integer( input, "mode", INT32_MIN, INT32_MAX );
    const int target = Integer( input, "target", INT32_MIN, INT32_MAX );
    const JSON& values = input.at( "resistors" );
    if( !values.is_array() || values.size() > 128 ) throw std::invalid_argument( "expected at most 128 resistors" );
    std::vector<double> resistors;
    for( const auto& v : values ) resistors.push_back( Double( v ) );
    // Preserve all native early returns before checking the actual lower_bound
    // partitions. NaNs and nonascending ranges can have defined results too.
    if( ratio >= 1.0 / 1e6 && ratio <= 1e6 && impedance > 0 && std::isfinite( impedance ) && !resistors.empty() )
    {
        const double bottom = mode == 1 ? impedance * ( 1 + ratio ) / ratio : impedance / ( 1 + ratio );
        const double top = bottom * ratio;
        if( !( top < resistors.front() || top > resistors.back() || bottom < resistors.front() || bottom > resistors.back() ) )
        {
            for( auto a = resistors.begin(); a != resistors.end(); ++a )
            {
                const double key = *a / 19.0;
                if( !std::is_partitioned( resistors.begin(), a, [key]( double b ) { return b < key; } ) )
                    throw std::invalid_argument( "resistor lower_bound range is not partitioned" );
            }
        }
    }
    const auto results = FindResistorDividers( ratio, impedance, static_cast<R_DIVIDER_IMPEDANCE>( mode ), resistors,
                                             static_cast<R_DIVIDER_TARGET>( target ) );
    JSON dividers = JSON::array();
    for( const auto& d : results )
        dividers.push_back( { { "top", Leg( d.Top ) }, { "bottom", Leg( d.Bottom ) },
                             { "impedance", Bits( d.Impedance ) }, { "target_error", Bits( d.TargetError ) },
                             { "impedance_error", Bits( d.ImpedanceError ) } } );
    return JSON{ { "dividers", dividers } };
}
void RegisterFontDividers( REGISTRY& registry )
{
    for( int n = 2; n <= 34; ++n )
    {
        std::ostringstream unit;
        unit << "common.application.pure.p" << std::setfill( '0' ) << std::setw( 3 ) << n;
        registry.Add( unit.str(), n == 34 ? "common/r_divider_solver.cpp" : "common/newstroke_font.cpp", RunFontDividers );
    }
}
} // namespace oracle
