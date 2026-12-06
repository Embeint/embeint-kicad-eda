// SPDX-License-Identifier: GPL-3.0-or-later
// Replies call unchanged convex_hull.cpp from the genuine kimath archive.
// Guard algorithm derived from KiCad convex_hull.cpp; copyright (C) 2016 Jean-Pierre Charras
// and The KiCad Developers, see AUTHORS.txt for contributors.
// The checked guard walks only the reached arithmetic before the genuine call; it never
// supplies a reply. Polygon members are fixtures, not constructor/Append qualification.
#include "registry.h"
#include "kimath_log.h"
#include <geometry/convex_hull.h>
#include <geometry/shape_line_chain.h>
#include <geometry/shape_poly_set.h>
#include <trigo.h>
#include <algorithm>
#include <bit>
#include <climits>
#include <cmath>

namespace
{
using oracle::JSON;
constexpr const char* HULL_UNIT = "libs.kimath.src.geometry.convex_hull.application.ui.p001";

[[noreturn]] void undefined() { throw std::invalid_argument( "undefined convex hull operation" ); }
int checked( int64_t v ) { if( v < INT_MIN || v > INT_MAX ) undefined(); return int( v ); }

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
std::vector<VECTOR2I> points( const JSON& v, size_t& budget )
{
    if( !v.is_array() ) throw std::invalid_argument( "expected points" );
    budget += v.size();
    if( budget > 4096 ) throw std::invalid_argument( "too many points" );
    std::vector<VECTOR2I> result;
    for( const auto& p : v ) result.push_back( point( p ) );
    return result;
}
EDA_ANGLE angle( const JSON& v )
{
    if( !v.is_string() ) throw std::invalid_argument( "invalid hex: angle" );
    const auto s = v.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( "invalid hex: angle" );
    return EDA_ANGLE( std::bit_cast<double>( std::stoull( s, nullptr, 16 ) ), DEGREES_T );
}

int64_t cross( const VECTOR2I& o, const VECTOR2I& a, const VECTOR2I& b )
{
    const int64_t ax = checked( int64_t( a.x ) - o.x );
    const int64_t by = checked( int64_t( b.y ) - o.y );
    const int64_t ay = checked( int64_t( a.y ) - o.y );
    const int64_t bx = checked( int64_t( b.x ) - o.x );
    const __int128 result = __int128( ax ) * by - __int128( ay ) * bx;
    if( result < INT64_MIN || result > INT64_MAX ) undefined();
    return int64_t( result );
}

std::vector<VECTOR2I> guardHull( std::vector<VECTOR2I> p, std::vector<VECTOR2I> result )
{
    if( p.size() < 2 ) return result;
    std::sort( p.begin(), p.end(), []( const auto& a, const auto& b )
               { return a.x < b.x || ( a.x == b.x && a.y < b.y ); } );
    result.resize( 2 * p.size() );
    size_t k = 0;
    for( const auto& q : p )
    {
        while( k >= 2 && cross( result[k-2], result[k-1], q ) <= 0 ) --k;
        result[k++] = q;
    }
    const size_t t = k + 1;
    for( int i = int( p.size() ) - 2; i >= 0; --i )
    {
        while( k >= t && cross( result[k-2], result[k-1], p[i] ) <= 0 ) --k;
        result[k++] = p[i];
    }
    if( k > 1 && result.front() == result[k-1] ) --k;
    result.resize( k );
    return result;
}

// Genuine source callee determines rounded/clamped values. Pause prevents guard assertions
// from being reported as events of BuildConvexHull; the wrapped handler still runs normally.
void guardTransform( std::vector<VECTOR2I> hull, const VECTOR2I& position, EDA_ANGLE rotation )
{
    oracle::kimath_log::PAUSE pause;
    for( auto p : hull )
    {
        EDA_ANGLE normal = rotation;
        normal.Normalize();
        // Normalize folds every nonfinite input angle to zero before RotatePoint's branches.
        if( ( normal == ANGLE_90 || normal == ANGLE_180 ) && p.x == INT_MIN ) undefined();
        if( ( normal == ANGLE_180 || normal == ANGLE_270 ) && p.y == INT_MIN ) undefined();
        RotatePoint( p, rotation );
        checked( int64_t( p.x ) + position.x );
        checked( int64_t( p.y ) + position.y );
    }
}

struct SET_ACCESS : SHAPE_POLY_SET
{
    static std::vector<POLYGON>& Polys( SHAPE_POLY_SET& set ) { return set.*&SET_ACCESS::m_polys; }
};

JSON run( const JSON& v )
{
    if( !v.contains( "op" ) || !v.at( "op" ).is_string() )
        throw std::invalid_argument( "expected string: op" );
    const std::string op = v.at( "op" );
    if( op == "points" ) keys( v, { "op", "points" }, { "initial" } );
    else if( op == "in_place" ) keys( v, { "op", "initial" } );
    else if( op == "polygons" ) keys( v, { "op", "polygons" }, { "initial" } );
    else if( op == "transformed" ) keys( v, { "op", "polygons", "position", "angle" }, { "initial", "diagnostic_host" } );
    else throw std::invalid_argument( "unknown operation" );
    size_t budget = 0;
    std::vector<VECTOR2I> output = v.contains( "initial" ) ? points( v.at( "initial" ), budget ) : std::vector<VECTOR2I>();
    if( op == "in_place" )
    {
        guardHull( output, output );
        BuildConvexHull( output, output );
    }
    else if( op == "points" )
    {
        const auto input = points( v.at( "points" ), budget );
        guardHull( input, output );
        BuildConvexHull( output, input );
    }
    else
    {
        const auto& polygons = v.at( "polygons" );
        if( !polygons.is_array() || polygons.size() > 64 ) throw std::invalid_argument( "expected polygons (at most 64)" );
        SHAPE_POLY_SET set;
        std::vector<VECTOR2I> outlines;
        for( const auto& poly : polygons )
        {
            if( !poly.is_array() || poly.size() > 64 ) throw std::invalid_argument( "expected contours (at most 64)" );
            SHAPE_POLY_SET::POLYGON polygon;
            for( const auto& contour : poly )
            {
                const auto pts = points( contour, budget );
                SHAPE_LINE_CHAIN chain;
                const_cast<std::vector<VECTOR2I>&>( chain.CPoints() ) = pts;
                polygon.push_back( std::move( chain ) );
            }
            SET_ACCESS::Polys( set ).push_back( std::move( polygon ) );
        }
        // Complete decoding precedes the evaluated function's domain guard, as in Rust.
        VECTOR2I position;
        EDA_ANGLE rotation = ANGLE_0;
        if( op == "transformed" )
        {
            position = point( v.at( "position" ) );
            rotation = angle( v.at( "angle" ) );
            if( v.contains( "diagnostic_host" ) && !v.at( "diagnostic_host" ).is_boolean() )
                throw std::invalid_argument( "expected bool: diagnostic_host" );
        }
        for( const auto& p : SET_ACCESS::Polys( set ) )
        {
            if( p.empty() ) undefined();
            for( const auto& q : p.front().CPoints() ) outlines.push_back( q );
        }
        guardTransform( guardHull( outlines, output ), position, rotation );
        if( op == "polygons" ) BuildConvexHull( output, set );
        else BuildConvexHull( output, set, position, rotation );
    }
    JSON result = JSON::array();
    for( const auto& p : output ) result.push_back( { p.x, p.y } );
    return JSON{ { "points", result } };
}
}

namespace oracle
{
void RegisterConvexHullSource( REGISTRY& registry )
{
    registry.Add( HULL_UNIT, "libs/kimath/src/geometry/convex_hull.cpp", kimath_log::Logged<run> );
}
}
