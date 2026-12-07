// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned teardrop parameter source/header calls; no replacement constructors.
#include "registry.h"
#include <pcbnew/teardrop/teardrop_parameters.h>
#include <pcbnew/teardrop/teardrop_types.h>
#include <algorithm>
#include <bit>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <sstream>

namespace
{
using oracle::JSON;
constexpr const char* TD_UNIT = "pcbnew.teardrop.application.pure.p001";
void keys( const JSON& v, std::initializer_list<const char*> required,
           std::initializer_list<const char*> optional = {} )
{
    if( !v.is_object() ) throw std::invalid_argument( "expected object" );
    for( auto k : required )
        if( !v.contains( k ) ) throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [k, val] : v.items() )
        if( std::none_of( required.begin(), required.end(), [&]( auto s ) { return k == s; } )
            && std::none_of( optional.begin(), optional.end(), [&]( auto s ) { return k == s; } ) )
            throw std::invalid_argument( "unexpected or missing field" );
}
int integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT_MAX )
        || v.get<int64_t>() < INT_MIN || v.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer outside int32" );
    return v.get<int>();
}
bool boolean( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected bool" );
    return v.get<bool>();
}
std::string text( const JSON& v, const char* name )
{
    if( !v.contains( name ) || !v.at( name ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + name );
    return v.at( name ).get<std::string>();
}
TARGET_TD target( const JSON& v )
{
    const int value = integer( v );
    // Unfixed enum with enumerators -1..3: its signed three-bit domain is -4..3.
    if( value < -4 || value > 3 ) throw std::invalid_argument( "undefined TARGET_TD conversion" );
    return static_cast<TARGET_TD>( value );
}
double real( const JSON& v )
{
    if( !v.is_string() ) throw std::invalid_argument( "expected binary64 hex" );
    const auto s = v.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( "expected binary64 hex" );
    return std::bit_cast<double>( std::stoull( s, nullptr, 16 ) );
}
std::string bits( double v )
{
    std::ostringstream out;
    out.imbue( std::locale::classic() );
    out << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( v );
    return out.str();
}
void patch( const JSON& v, TEARDROP_PARAMETERS& p )
{
    keys( v, {}, { "max_len", "max_width", "best_length_ratio", "best_width_ratio",
                  "width_to_size_filter_ratio", "curved_edges", "enabled",
                  "allow_use_two_tracks", "on_pads_in_zones" } );
    if( v.contains( "max_len" ) ) p.m_TdMaxLen = integer( v.at( "max_len" ) );
    if( v.contains( "max_width" ) ) p.m_TdMaxWidth = integer( v.at( "max_width" ) );
    if( v.contains( "best_length_ratio" ) ) p.m_BestLengthRatio = real( v.at( "best_length_ratio" ) );
    if( v.contains( "best_width_ratio" ) ) p.m_BestWidthRatio = real( v.at( "best_width_ratio" ) );
    if( v.contains( "width_to_size_filter_ratio" ) ) p.m_WidthtoSizeFilterRatio = real( v.at( "width_to_size_filter_ratio" ) );
    if( v.contains( "curved_edges" ) ) p.m_CurvedEdges = boolean( v.at( "curved_edges" ) );
    if( v.contains( "enabled" ) ) p.m_Enabled = boolean( v.at( "enabled" ) );
    if( v.contains( "allow_use_two_tracks" ) ) p.m_AllowUseTwoTracks = boolean( v.at( "allow_use_two_tracks" ) );
    if( v.contains( "on_pads_in_zones" ) ) p.m_TdOnPadsInZones = boolean( v.at( "on_pads_in_zones" ) );
}
JSON state( const TEARDROP_PARAMETERS& p )
{
    return JSON{ { "max_len", p.m_TdMaxLen }, { "max_width", p.m_TdMaxWidth },
                 { "best_length_ratio", bits( p.m_BestLengthRatio ) },
                 { "best_width_ratio", bits( p.m_BestWidthRatio ) },
                 { "width_to_size_filter_ratio", bits( p.m_WidthtoSizeFilterRatio ) },
                 { "curved_edges", p.m_CurvedEdges }, { "enabled", p.m_Enabled },
                 { "allow_use_two_tracks", p.m_AllowUseTwoTracks },
                 { "on_pads_in_zones", p.m_TdOnPadsInZones } };
}
void action( const JSON& v, TEARDROP_PARAMETERS& p )
{
    const auto op = text( v, "op" );
    if( op == "get" ) keys( v, { "op" } );
    else if( op == "set_size" )
    {
        keys( v, { "op", "length", "height" } );
        const int length = integer( v.at( "length" ) ), height = integer( v.at( "height" ) );
        p.SetTeardropMaxSize( length, height );
    }
    else if( op == "set_ratio" )
    {
        keys( v, { "op", "args" } );
        const auto& args = v.at( "args" );
        if( !args.is_array() || args.size() > 2 ) throw std::invalid_argument( "expected at most two ratios" );
        // Exercise the real default-argument call sites, not a replacement constructor.
        if( args.empty() ) p.SetTeardropSizeRatio();
        else if( args.size() == 1 ) p.SetTeardropSizeRatio( real( args[0] ) );
        else
        {
            const double length = real( args[0] ), height = real( args[1] );
            p.SetTeardropSizeRatio( length, height );
        }
    }
    else if( op == "fields" ) { keys( v, { "op", "values" } ); patch( v.at( "values" ), p ); }
    else throw std::invalid_argument( "unknown parameter operation" );
}
JSON calls( const JSON& v )
{
    if( !v.contains( "calls" ) ) return JSON::array();
    const auto& c = v.at( "calls" );
    if( !c.is_array() || c.size() > 64 ) throw std::invalid_argument( "expected at most 64 calls" );
    return c;
}
JSON run( const JSON& v )
{
    const auto op = text( v, "op" );
    if( op == "target_name" )
    {
        keys( v, { "op", "target" } );
        return JSON{ { "name", GetTeardropTargetCanonicalName( target( v.at( "target" ) ) ) } };
    }
    if( op == "target_type" )
    {
        keys( v, { "op", "name_bytes" } );
        const auto& b = v.at( "name_bytes" );
        if( !b.is_array() || b.size() > 4096 ) throw std::invalid_argument( "expected at most 4096 name bytes" );
        std::string name;
        for( const auto& byte : b )
        {
            if( !byte.is_number_integer() || ( !byte.is_number_unsigned() && byte.get<int64_t>() < 0 )
                || byte.get<uint64_t>() > 255 ) throw std::invalid_argument( "name byte outside uint8" );
            name.push_back( char( byte.get<unsigned int>() ) );
        }
        return JSON{ { "target", int( GetTeardropTargetTypeFromCanonicalName( name ) ) } };
    }
    if( op == "type" )
    {
        keys( v, { "op", "value" } );
        // Fixed int underlying type: every int32 conversion is defined, including unknowns.
        const auto t = static_cast<TEARDROP_TYPE>( integer( v.at( "value" ) ) );
        return JSON{ { "value", int( t ) }, { "none", int( TEARDROP_TYPE::TD_NONE ) },
                     { "unspecified", int( TEARDROP_TYPE::TD_UNSPECIFIED ) },
                     { "viapad", int( TEARDROP_TYPE::TD_VIAPAD ) }, { "trackend", int( TEARDROP_TYPE::TD_TRACKEND ) } };
    }
    if( op == "parameters" )
    {
        keys( v, { "op" }, { "initial", "other", "calls" } );
        TEARDROP_PARAMETERS p, other;
        if( v.contains( "initial" ) ) patch( v.at( "initial" ), p );
        if( v.contains( "other" ) ) patch( v.at( "other" ), other );
        JSON trace = JSON::array();
        for( const auto& a : calls( v ) ) { action( a, p ); trace.push_back( state( p ) ); }
        return JSON{ { "state", state( p ) }, { "other", state( other ) }, { "equal", p == other },
                     { "not_equal", p != other }, { "self_equal", p == p }, { "self_not_equal", p != p }, { "trace", trace } };
    }
    if( op != "list" ) throw std::invalid_argument( "unknown operation" );
    keys( v, { "op" }, { "flags", "calls" } );
    TEARDROP_PARAMETERS_LIST list;
    if( v.contains( "flags" ) )
    {
        const auto& f = v.at( "flags" );
        keys( f, {}, { "target_vias", "target_pth_pads", "target_smd_pads", "target_track_to_track", "use_round_shapes_only" } );
        if( f.contains( "target_vias" ) ) list.m_TargetVias = boolean( f.at( "target_vias" ) );
        if( f.contains( "target_pth_pads" ) ) list.m_TargetPTHPads = boolean( f.at( "target_pth_pads" ) );
        if( f.contains( "target_smd_pads" ) ) list.m_TargetSMDPads = boolean( f.at( "target_smd_pads" ) );
        if( f.contains( "target_track_to_track" ) ) list.m_TargetTrack2Track = boolean( f.at( "target_track_to_track" ) );
        if( f.contains( "use_round_shapes_only" ) ) list.m_UseRoundShapesOnly = boolean( f.at( "use_round_shapes_only" ) );
    }
    JSON trace = JSON::array();
    for( const auto& c : calls( v ) )
    {
        keys( c, { "target", "action" } );
        const auto t = target( c.at( "target" ) );
        try
        {
            auto* p = list.GetParameters( t );
            action( c.at( "action" ), *p );
            trace.push_back( { { "target", int( t ) }, { "state", state( *p ) },
                              { "same_parameter", p == list.GetParameters( t ) } } );
        }
        catch( const std::out_of_range& e )
        {
            trace.push_back( { { "target", int( t ) },
                              { "exception", { { "kind", "out_of_range" }, { "message", e.what() } } } } );
        }
    }
    JSON params = JSON::array();
    for( auto t : { TARGET_ROUND, TARGET_RECT, TARGET_TRACK } ) params.push_back( state( *list.GetParameters( t ) ) );
    return JSON{ { "count", list.GetParametersCount() }, { "parameters", params }, { "trace", trace },
                 { "distinct_parameters", list.GetParameters( TARGET_ROUND ) != list.GetParameters( TARGET_RECT ) },
                 { "flags", { { "target_vias", list.m_TargetVias }, { "target_pth_pads", list.m_TargetPTHPads },
                              { "target_smd_pads", list.m_TargetSMDPads }, { "target_track_to_track", list.m_TargetTrack2Track },
                              { "use_round_shapes_only", list.m_UseRoundShapesOnly } } } };
}
}
namespace oracle
{
void RegisterTeardropParameters( REGISTRY& registry )
{
    registry.Add( TD_UNIT, "pcbnew/teardrop/teardrop_parameters.cpp", run );
}
}
