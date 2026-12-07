// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include <board_edges_bounding_item.h>
#include <bit>
#include <cstdint>
#include <iomanip>
#include <limits>
#include <sstream>

namespace
{
using oracle::JSON;
[[noreturn]] void invalid() { throw std::invalid_argument( "invalid board edge input" ); }
void fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) invalid();
    for( const char* name : names ) if( !v.contains( name ) ) invalid();
}
int64_t integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT64_MAX ) ) invalid();
    return v.get<int64_t>();
}
int coord( const JSON& v )
{
    const int64_t n = integer( v );
    if( n < INT32_MIN || n > INT32_MAX ) invalid();
    return static_cast<int>( n );
}
std::string bits( double x )
{
    std::ostringstream out;
    out << std::hex << std::setfill( '0' ) << std::setw( 16 ) << std::bit_cast<uint64_t>( x );
    return out.str();
}
JSON dump( const BOX2I& b )
{
    return { { "position", { b.GetPosition().x, b.GetPosition().y } },
             { "size", { b.GetSize().x, b.GetSize().y } }, { "valid", b.IsValid() } };
}
JSON run( const JSON& v )
{
    fields( v, { "box", "layer", "dispose" } );
    const int layer = coord( v.at( "layer" ) );
    if( !v.at( "dispose" ).is_boolean() ) invalid();
    BOX2I box;
    const JSON& bv = v.at( "box" );
    if( !bv.is_null() )
    {
        fields( bv, { "position", "size" } );
        const JSON& p = bv.at( "position" ); const JSON& s = bv.at( "size" );
        if( !p.is_array() || p.size() != 2 || !s.is_array() || s.size() != 2 ) invalid();
        // Setters construct every defined raw box state, including negative and extreme sizes,
        // without evaluating constructor normalization or endpoint arithmetic.
        box.SetOrigin( coord( p.at( 0 ) ), coord( p.at( 1 ) ) );
        box.SetSize( integer( s.at( 0 ) ), integer( s.at( 1 ) ) );
    }
    BOARD_EDGES_BOUNDING_ITEM item( box );
    box.SetOrigin( 7, 9 ); box.SetSize( 11, 13 );
    const JSON direct = dump( item.ViewBBox() );
    BOX2I returned = item.ViewBBox(); returned.SetOrigin( 17, 19 ); returned.SetSize( 23, 29 );
    const KIGFX::VIEW_ITEM& base = item;
    base.ViewDraw( layer, nullptr );
    JSON name = JSON::array();
    for( wxUniChar ch : base.GetClass() ) name.push_back( static_cast<uint32_t>( ch.GetValue() ) );
    // The genuine base destructor runs for both dispose modes. The explicit Rust dispose
    // request exposes its still-unavailable dependency rather than fabricating its cleanup.
    return { { "direct", direct }, { "base", dump( base.ViewBBox() ) }, { "class", name },
             { "layers", base.ViewGetLayers() }, { "lod_bits", bits( base.ViewGetLOD( layer, nullptr ) ) },
             { "sch", base.IsSCH_ITEM() }, { "board", base.IsBOARD_ITEM() },
             { "private_null", base.viewPrivData() == nullptr },
             { "transparency_bits", bits( base.GetForcedTransparency() ) } };
}
}
namespace oracle
{
void RegisterBoardEdges( REGISTRY& registry )
{
    registry.Add( "pcbnew.zone_manager.application.thin.replacement.p001",
                  "pcbnew/zone_manager/board_edges_bounding_item.cpp", run );
}
}
