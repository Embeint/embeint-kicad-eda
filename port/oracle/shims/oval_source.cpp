// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned oval.cpp calls. Checked walks only refuse reached undefined arithmetic;
// guard values never supply replies. Derived from oval.cpp, copyright CERN/KiCad Developers.
#include "registry.h"
#include "kimath_log.h"
#define SHAPE_ARC_GUARD_REFUSAL "undefined oval operation"
#include "shape_arc_guard.h"
#include <geometry/oval.h>
#include <geometry/shape_line_chain.h>
#include <geometry/shape_segment.h>

int getArcPolygonizationMaxError();
namespace
{
using oracle::JSON;
using namespace shape_arc_guard;
constexpr const char* OVAL_UNIT = "libs.kimath.src.geometry.oval.application.ui.p001";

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
        throw std::invalid_argument( "integer out of range" );
    return v.get<int>();
}
VECTOR2I point( const JSON& v )
{
    if( !v.is_array() || v.size() != 2 ) throw std::invalid_argument( "expected point" );
    return VECTOR2I( integer( v[0] ), integer( v[1] ) );
}
JSON pt( const VECTOR2I& p ) { return JSON{ p.x, p.y }; }

void rotate( VECTOR2I& p, EDA_ANGLE angle )
{
    EDA_ANGLE normal = angle;
    normal.Normalize();
    if( ( normal == ANGLE_90 || normal == ANGLE_180 ) && p.x == INT_MIN ) undefined();
    if( ( normal == ANGLE_180 || normal == ANGLE_270 ) && p.y == INT_MIN ) undefined();
    RotatePoint( p, angle );
}

void guardPoints( const SHAPE_SEGMENT& oval, unsigned int flags )
{
    oracle::kimath_log::PAUSE pause;
    const SEG& seg = oval.GetSeg();
    const int halfWidth = oval.GetWidth() / 2;
    // SEG::Length evaluates A-B, while GetAngle below evaluates B-A. One direction
    // can be INT_MIN even when its reverse is outside int; guard each actual callee.
    subI( seg.A, seg.B );
    const int halfLen = I( int64_t( seg.Length() ) + oval.GetWidth() ) / 2;
    subI( seg.B, seg.A );
    const EDA_ANGLE rotation = oval.GetAngle() - ANGLE_90;
    std::vector<VECTOR2I> pts;
    using namespace KIGEOM;
    if( flags & OVAL_CENTER ) pts.emplace_back( 0, 0 );
    if( flags & OVAL_SIDE_MIDPOINTS )
    {
        pts.emplace_back( halfWidth, 0 ); pts.emplace_back( -halfWidth, 0 );
    }
    if( flags & OVAL_CAP_TIPS )
    {
        pts.emplace_back( 0, halfLen ); pts.emplace_back( 0, -halfLen );
    }
    const int distance = I( int64_t( halfLen ) - halfWidth );
    if( flags & OVAL_CAP_CENTERS )
    {
        pts.emplace_back( 0, distance ); pts.emplace_back( 0, I( -int64_t( distance ) ) );
    }
    if( flags & OVAL_SIDE_ENDS )
    {
        pts.emplace_back( halfWidth, distance );
        pts.emplace_back( halfWidth, I( -int64_t( distance ) ) );
        pts.emplace_back( -halfWidth, distance );
        pts.emplace_back( -halfWidth, I( -int64_t( distance ) ) );
    }
    if( ( flags & OVAL_CARDINAL_EXTREMES ) && !rotation.IsCardinal() )
    {
        EDA_ANGLE radial = rotation;
        radial.Normalize90();
        VECTOR2I toX( 0, halfWidth ); rotate( toX, radial );
        radial -= ANGLE_90; radial.Normalize90();
        VECTOR2I toY( 0, halfWidth ); rotate( toY, radial );
        const VECTOR2I top( 0, distance ), bottom( 0, I( -int64_t( distance ) ) );
        pts.push_back( addI( top, toY ) ); pts.push_back( addI( top, toX ) );
        pts.push_back( subI( bottom, toY ) ); pts.push_back( subI( bottom, toX ) );
    }
    for( auto p : pts )
    {
        rotate( p, -rotation );
        guardCenter( seg );
        addI( p, oval.GetCenter() );
    }
}

void guardChain( const SHAPE_SEGMENT& oval )
{
    oracle::kimath_log::PAUSE pause;
    const SEG& seg = oval.GetSeg();
    VECTOR2I perp = subI( seg.B, seg.A );
    rotate( perp, ANGLE_90 );
    guardResize( perp, oval.GetWidth() / 2 );
    perp = perp.Resize( oval.GetWidth() / 2 );
    const auto cap = [&]( const VECTOR2I& center, const VECTOR2I& start )
    {
        VECTOR2D mid = start, end = start;
        RotatePoint( mid, VECTOR2D( center ), -ANGLE_180 / 2.0 );
        RotatePoint( end, VECTOR2D( center ), -ANGLE_180 );
        guardUpdateValues( start, KiROUND( mid ), KiROUND( end ) );
        SHAPE_ARC arc( center, start, ANGLE_180 );
        guardConvertToPolyline( arc, getArcPolygonizationMaxError() );
    };
    // Append and SetClosed see only genuine generated chain structures. Their vector sizes
    // and arc indices are bounded by these two cap polygonizations; BOX2 merging clamps.
    cap( seg.A, subI( seg.A, perp ) );
    cap( seg.B, addI( seg.B, perp ) );
}

JSON run( const JSON& v )
{
    if( !v.contains( "op" ) || !v.at( "op" ).is_string() )
        throw std::invalid_argument( "expected string: op" );
    const std::string op = v.at( "op" );
    if( op == "key_points" ) keys( v, { "op", "a", "b", "width", "flags" }, { "diagnostic_host" } );
    else if( op == "chain" ) keys( v, { "op", "a", "b", "width" } );
    else throw std::invalid_argument( "unknown operation" );
    const VECTOR2I a = point( v.at( "a" ) ), b = point( v.at( "b" ) );
    const SHAPE_SEGMENT oval( a, b, integer( v.at( "width" ) ) );
    if( op == "key_points" )
    {
        const JSON& f = v.at( "flags" );
        if( !f.is_number_integer() || ( !f.is_number_unsigned() && f.get<int64_t>() < 0 )
            || f.get<uint64_t>() > UINT32_MAX ) throw std::invalid_argument( "flags outside uint32" );
        const unsigned int flags = f.get<unsigned int>();
        if( v.contains( "diagnostic_host" ) && !v.at( "diagnostic_host" ).is_boolean() )
            throw std::invalid_argument( "expected bool: diagnostic_host" );
        guardPoints( oval, flags );
        JSON pts = JSON::array();
        for( const auto& p : KIGEOM::GetOvalKeyPoints( oval, flags ) )
            pts.push_back( { { "point", pt( p.m_point ) }, { "types", p.m_types } } );
        return JSON{ { "points", pts } };
    }
    guardChain( oval );
    const SHAPE_LINE_CHAIN chain = KIGEOM::ConvertToChain( oval );
    JSON pts = JSON::array(), shapes = JSON::array(), arcs = JSON::array();
    for( const auto& p : chain.CPoints() ) pts.push_back( pt( p ) );
    for( const auto& s : chain.CShapes() ) shapes.push_back( { s.first, s.second } );
    for( const auto& arc : chain.CArcs() )
        arcs.push_back( { { "start", pt( arc.GetP0() ) }, { "mid", pt( arc.GetArcMid() ) },
                         { "end", pt( arc.GetP1() ) }, { "width", arc.GetWidth() } } );
    const auto box = chain.GetCachedBBox();
    return JSON{ { "points", pts }, { "shapes", shapes }, { "arcs", arcs },
                 { "closed", chain.IsClosed() }, { "width", chain.Width() },
                 { "cached_bbox", box ? JSON{ { "pos", pt( box->GetPosition() ) },
                                               { "size", pt( box->GetSize() ) } } : JSON( nullptr ) } };
}
}
namespace oracle
{
void RegisterOvalSource( REGISTRY& registry )
{
    registry.Add( OVAL_UNIT, "libs/kimath/src/geometry/oval.cpp", kimath_log::Logged<run> );
}
}
