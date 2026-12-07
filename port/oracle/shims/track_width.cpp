// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include <track_width_calculations.h>
#include <ui_events.h>
#include <array>
#include <cstring>
#include <iomanip>
#include <sstream>
namespace oracle
{
static void Fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto name : names ) if( !v.contains( name ) ) throw std::invalid_argument( "unexpected fields" );
}
static double Double( const JSON& v )
{
    if( !v.is_string() ) throw std::invalid_argument( "expected 16 hex float bits" );
    const auto s = v.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdefABCDEF" ) != std::string::npos )
        throw std::invalid_argument( "expected 16 hex float bits" );
    const uint64_t raw = std::stoull( s, nullptr, 16 );
    double out; std::memcpy( &out, &raw, sizeof( out ) ); return out;
}
static JSON RunTrackWidth( const JSON& input )
{
    if( !input.contains( "op" ) || !input.at( "op" ).is_string() )
        throw std::invalid_argument( "expected operation" );
    const auto op = input.at( "op" ).get<std::string>();
    if( op == "events" )
    {
        Fields( input, { "op" } );
        const std::array<wxEventType, 4> types{ EDA_EVT_UNITS_CHANGED, EDA_LANG_CHANGED,
                                             EDA_EVT_SHOW_ERROR_INFOBAR, EDA_EVT_SHOW_WARNING_INFOBAR };
        JSON equality = JSON::array();
        for( auto a : types ) for( auto b : types ) equality.push_back( a == b );
        return JSON{ { "names", { "EDA_EVT_UNITS_CHANGED", "EDA_LANG_CHANGED",
                                  "EDA_EVT_SHOW_ERROR_INFOBAR", "EDA_EVT_SHOW_WARNING_INFOBAR" } },
                     { "equality", equality } };
    }
    if( op != "current" && op != "width" ) throw std::invalid_argument( "unknown operation" );
    Fields( input, { "op", "x", "thickness", "delta", "internal" } );
    const double x = Double( input.at( "x" ) );
    const double thickness = Double( input.at( "thickness" ) );
    const double delta = Double( input.at( "delta" ) );
    if( !input.at( "internal" ).is_boolean() ) throw std::invalid_argument( "expected boolean" );
    const bool internal = input.at( "internal" ).get<bool>();
    const double value = op == "current"
        ? TRACK_WIDTH_CALCULATIONS::CurrentFromWidth( x, thickness, delta, internal )
        : TRACK_WIDTH_CALCULATIONS::WidthFromCurrent( x, thickness, delta, internal );
    uint64_t raw; std::memcpy( &raw, &value, sizeof( raw ) );
    std::ostringstream stream; stream << std::hex << std::setfill( '0' ) << std::setw( 16 ) << raw;
    return JSON{ { "bits", stream.str() } };
}
void RegisterTrackWidth( REGISTRY& registry )
{
    registry.Add( "common.application.pure.p035", "common/track_width_calculations.cpp;common/ui_events.cpp", RunTrackWidth );
}
} // namespace oracle
