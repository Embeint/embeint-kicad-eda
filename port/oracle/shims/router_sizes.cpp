// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine PNS::SIZES_SETTINGS source/header calls and exact observable state.
#include "registry.h"
#include <router/pns_sizes_settings.h>
#include <layer_ids.h>
#include <climits>
#include <cstdint>
#include <set>
#include <vector>

static_assert( sizeof( wchar_t ) == 4 && wxUSE_UNICODE_WCHAR,
               "router string comparison requires the reference wchar32 wx build" );
namespace
{
using oracle::JSON;
using PNS::SIZES_SETTINGS;
constexpr const char* SIZES_UNIT = "pcbnew.router.application.thin.replacement.p001";
void keys( const JSON& v, std::initializer_list<const char*> required,
           std::initializer_list<const char*> optional = {} )
{
    if( !v.is_object() ) throw std::invalid_argument( "expected object" );
    for( auto k : required )
        if( !v.contains( k ) ) throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [k, value] : v.items() )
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
std::string text( const JSON& v, const char* field )
{
    if( !v.contains( field ) || !v.at( field ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + field );
    return v.at( field ).get<std::string>();
}
wxString wide( const JSON& v )
{
    if( !v.is_array() || v.size() > 4096 )
        throw std::invalid_argument( "expected at most 4096 wide units" );
    std::vector<wchar_t> units;
    for( const auto& u : v ) units.push_back( static_cast<wchar_t>( integer( u ) ) );
    return units.empty() ? wxString() : wxString( units.data(), units.size() );
}
JSON raw( const wxString& s )
{
    JSON result = JSON::array();
    const auto chars = s.wc_str();
    for( size_t i = 0; i < s.length(); ++i ) result.push_back( int32_t( chars[i] ) );
    return result;
}
JSON state( SIZES_SETTINGS& s, const std::set<int>& seen )
{
    JSON pairs = JSON::array();
    // Query every input-named key through the real public lookup. The fixture never
    // computes a partner, inserts a key, or substitutes a private map implementation.
    for( int layer : seen )
    {
        auto p = s.PairedLayer( layer );
        pairs.push_back( { { "layer", layer }, { "paired", p ? JSON( *p ) : JSON( nullptr ) } } );
    }
    return JSON{ { "clearance", s.Clearance() }, { "min_clearance", s.MinClearance() },
                 { "track_width", s.TrackWidth() }, { "track_width_is_explicit", s.TrackWidthIsExplicit() },
                 { "board_min_track_width", s.BoardMinTrackWidth() }, { "via_type", int( s.ViaType() ) },
                 { "via_diameter", s.ViaDiameter() }, { "via_drill", s.ViaDrill() },
                 { "diff_pair_width", s.DiffPairWidth() }, { "diff_pair_gap", s.DiffPairGap() },
                 { "diff_pair_via_gap", s.DiffPairViaGap() },
                 { "diff_pair_via_gap_same_as_trace_gap", s.DiffPairViaGapSameAsTraceGap() },
                 { "hole_to_hole", s.GetHoleToHole() }, { "diff_pair_hole_to_hole", s.GetDiffPairHoleToHole() },
                 { "diff_pair_copper_to_hole", s.GetDiffPairCopperToHole() },
                 { "clearance_source", raw( s.GetClearanceSource() ) }, { "width_source", raw( s.GetWidthSource() ) },
                 { "diff_pair_width_source", raw( s.GetDiffPairWidthSource() ) },
                 { "diff_pair_gap_source", raw( s.GetDiffPairGapSource() ) },
                 { "layer_top", s.GetLayerTop() }, { "layer_bottom", s.GetLayerBottom() }, { "pairs", pairs } };
}
int checked( int64_t value )
{
    if( value < INT_MIN || value > INT_MAX ) throw std::invalid_argument( "undefined effective via gap" );
    return int( value );
}
void guardEffective( const SIZES_SETTINGS& s )
{
    const int ring = checked( int64_t( s.ViaDiameter() ) - s.ViaDrill() ) / 2;
    checked( int64_t( s.GetDiffPairHoleToHole() ) - checked( 2 * int64_t( ring ) ) );
    checked( int64_t( s.GetDiffPairCopperToHole() ) - ring );
}
JSON action( const JSON& v, SIZES_SETTINGS& s, std::set<int>& seen )
{
    const auto name = text( v, "call" );
#define NUM( GET, CGET, SET, CSET ) \
    if( name == #GET ) { keys( v, { "call" } ); return JSON( s.CGET() ); } \
    if( name == #SET ) { keys( v, { "call", "value" } ); s.CSET( integer( v.at( "value" ) ) ); return JSON( nullptr ); }
#define FLAG( GET, CGET, SET, CSET ) \
    if( name == #GET ) { keys( v, { "call" } ); return JSON( s.CGET() ); } \
    if( name == #SET ) { keys( v, { "call", "value" } ); s.CSET( boolean( v.at( "value" ) ) ); return JSON( nullptr ); }
#define WIDE( GET, CGET, SET, CSET ) \
    if( name == #GET ) { keys( v, { "call" } ); return raw( s.CGET() ); } \
    if( name == #SET ) { keys( v, { "call", "value" } ); s.CSET( wide( v.at( "value" ) ) ); return JSON( nullptr ); }
    NUM( clearance, Clearance, set_clearance, SetClearance )
    NUM( min_clearance, MinClearance, set_min_clearance, SetMinClearance )
    NUM( track_width, TrackWidth, set_track_width, SetTrackWidth )
    NUM( board_min_track_width, BoardMinTrackWidth, set_board_min_track_width, SetBoardMinTrackWidth )
    NUM( via_diameter, ViaDiameter, set_via_diameter, SetViaDiameter )
    NUM( via_drill, ViaDrill, set_via_drill, SetViaDrill )
    NUM( diff_pair_width, DiffPairWidth, set_diff_pair_width, SetDiffPairWidth )
    NUM( diff_pair_gap, DiffPairGap, set_diff_pair_gap, SetDiffPairGap )
    NUM( diff_pair_via_gap, DiffPairViaGap, set_diff_pair_via_gap, SetDiffPairViaGap )
    NUM( hole_to_hole, GetHoleToHole, set_hole_to_hole, SetHoleToHole )
    NUM( diff_pair_hole_to_hole, GetDiffPairHoleToHole, set_diff_pair_hole_to_hole, SetDiffPairHoleToHole )
    NUM( diff_pair_copper_to_hole, GetDiffPairCopperToHole, set_diff_pair_copper_to_hole, SetDiffPairCopperToHole )
    FLAG( track_width_is_explicit, TrackWidthIsExplicit, set_track_width_is_explicit, SetTrackWidthIsExplicit )
    FLAG( diff_pair_via_gap_same_as_trace_gap, DiffPairViaGapSameAsTraceGap, set_diff_pair_via_gap_same_as_trace_gap, SetDiffPairViaGapSameAsTraceGap )
    WIDE( clearance_source, GetClearanceSource, set_clearance_source, SetClearanceSource )
    WIDE( width_source, GetWidthSource, set_width_source, SetWidthSource )
    WIDE( diff_pair_width_source, GetDiffPairWidthSource, set_diff_pair_width_source, SetDiffPairWidthSource )
    WIDE( diff_pair_gap_source, GetDiffPairGapSource, set_diff_pair_gap_source, SetDiffPairGapSource )
#undef NUM
#undef FLAG
#undef WIDE
    if( name == "via_type" ) { keys( v, { "call" } ); return JSON( int( s.ViaType() ) ); }
    if( name == "set_via_type" )
    {
        keys( v, { "call", "value" } );
        s.SetViaType( static_cast<VIATYPE>( integer( v.at( "value" ) ) ) );
        return JSON( nullptr );
    }
    if( name == "layer_top" ) { keys( v, { "call" } ); return JSON( s.GetLayerTop() ); }
    if( name == "layer_bottom" ) { keys( v, { "call" } ); return JSON( s.GetLayerBottom() ); }
    if( name == "effective_gap" )
    {
        keys( v, { "call" } ); guardEffective( s );
        return JSON( s.EffectiveDiffPairViaGap() );
    }
    if( name == "clear_layer_pairs" ) { keys( v, { "call" } ); s.ClearLayerPairs(); return JSON( nullptr ); }
    if( name == "paired_layer" )
    {
        keys( v, { "call", "value" } );
        const int layer = integer( v.at( "value" ) ); seen.insert( layer );
        const auto pair = s.PairedLayer( layer );
        return pair ? JSON( *pair ) : JSON( nullptr );
    }
    if( name == "add_layer_pair" )
    {
        keys( v, { "call", "a", "b" } );
        const int a = integer( v.at( "a" ) ), b = integer( v.at( "b" ) );
        seen.insert( a ); seen.insert( b ); s.AddLayerPair( a, b );
        return JSON( nullptr );
    }
    throw std::invalid_argument( "unknown call" );
}
JSON run( const JSON& v )
{
    const auto op = text( v, "op" );
    if( op == "default_width" )
    {
        keys( v, { "op" } );
        return JSON{ { "track_width", SIZES_SETTINGS().TrackWidth() } };
    }
    if( op == "constants" )
    {
        keys( v, { "op" } );
        return JSON{ { "through", int( VIATYPE::THROUGH ) }, { "buried", int( VIATYPE::BURIED ) },
                     { "blind", int( VIATYPE::BLIND ) }, { "microvia", int( VIATYPE::MICROVIA ) },
                     { "not_defined", int( VIATYPE::NOT_DEFINED ) }, { "F_Cu", int( F_Cu ) }, { "B_Cu", int( B_Cu ) } };
    }
    if( op != "run" ) throw std::invalid_argument( "unknown operation" );
    keys( v, { "op", "calls" }, { "queries" } );
    const auto& calls = v.at( "calls" );
    if( !calls.is_array() || calls.size() > 128 ) throw std::invalid_argument( "expected at most 128 calls" );
    std::set<int> seen{ 0, 2 };
    if( v.contains( "queries" ) )
    {
        const auto& queries = v.at( "queries" );
        if( !queries.is_array() || queries.size() > 256 ) throw std::invalid_argument( "expected at most 256 queries" );
        for( const auto& q : queries ) seen.insert( integer( q ) );
    }
    SIZES_SETTINGS s;
    JSON trace = JSON::array();
    for( const auto& call : calls )
    {
        const JSON value = action( call, s, seen );
        trace.push_back( { { "value", value }, { "state", state( s, seen ) } } );
    }
    return JSON{ { "state", state( s, seen ) }, { "trace", trace } };
}
}
namespace oracle
{
void RegisterRouterSizes( REGISTRY& registry )
{
    registry.Add( SIZES_UNIT, "pcbnew/router/pns_sizes_settings.cpp", run );
}
}
