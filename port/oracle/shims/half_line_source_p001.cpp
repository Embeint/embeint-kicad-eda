// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned HALF_LINE out-of-line members and VectorsInSameQuadrant
// (libs/kimath/src/geometry/half_line.cpp), called on HALF_LINE objects built with the pinned
// inline half_line.h constructor from the decoded segment.
//
// The adapter decodes 32-bit integer points and encodes every observable value exactly; it never
// computes a reply itself. Before each call a guard walks the pinned integer evaluation (the
// half_line.cpp body and the seg.cpp callees it reaches) and refuses the request when it would
// reach undefined behaviour: signed int or int64_t overflow. The SEG guards are those of the
// line.cpp adapter (shims/line_source_p001.cpp), which restricts the seg.cpp adapter's guards to
// the same paths half_line.cpp takes: Intersect with aIgnoreEndpoints false and aLines true,
// Contains with its default threshold, LineDistance without aDetermineSide. Where the pinned
// control flow depends on a value, the guard takes it from the genuine function, called only
// after its own guard has passed.
#include "registry.h"
#include <geometry/half_line.h>
#include <geometry/seg.h>
#include <math/util.h>
#include <climits>
#include <cstdint>
#include <stdexcept>
#include <string>

// Defined with external linkage in half_line.cpp and declared in no pinned header.
bool VectorsInSameQuadrant( const VECTOR2I& aA, const VECTOR2I& aB );

namespace
{
using oracle::JSON;
constexpr const char* HALF_LINE_SOURCE_UNIT =
        "libs.kimath.src.geometry.half_line.application.ui.p001";


[[noreturn]] void undefined()
{
    throw std::invalid_argument( "undefined half_line operation" );
}


void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() )
        throw std::invalid_argument( "expected object" );
    if( aInput.size() != aFields.size() )
        throw std::invalid_argument( "unexpected or missing field" );
    for( const char* field : aFields )
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


int readInt( const JSON& aValue )
{
    if( !aValue.is_number_integer() || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > INT_MAX )
        || aValue.get<int64_t>() < INT_MIN || aValue.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return aValue.get<int>();
}


VECTOR2I readPoint( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2I( readInt( aValue[0] ), readInt( aValue[1] ) );
}


SEG readSeg( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected segment" );
    return SEG( readPoint( aValue[0] ), readPoint( aValue[1] ) );
}


JSON point( const VECTOR2I& aValue )
{
    return JSON::array( { aValue.x, aValue.y } );
}


JSON optPoint( const OPT_VECTOR2I& aValue )
{
    return aValue ? point( *aValue ) : JSON();
}

// ---------------------------------------------------------------------------------------------
// Guards. Each mirrors the integer arithmetic of one pinned body in evaluation order.

int64_t L( __int128 aValue )
{
    if( aValue < INT64_MIN || aValue > INT64_MAX )
        undefined();
    return static_cast<int64_t>( aValue );
}


int I( int64_t aValue )
{
    if( aValue < INT_MIN || aValue > INT_MAX )
        undefined();
    return static_cast<int>( aValue );
}


VECTOR2I subI( const VECTOR2I& aA, const VECTOR2I& aB )
{
    return VECTOR2I( I( int64_t( aA.x ) - aB.x ), I( int64_t( aA.y ) - aB.y ) );
}


VECTOR2I addI( const VECTOR2I& aA, const VECTOR2I& aB )
{
    return VECTOR2I( I( int64_t( aA.x ) + aB.x ), I( int64_t( aA.y ) + aB.y ) );
}


int64_t dotL( const VECTOR2L& aA, const VECTOR2L& aB )
{
    const int64_t x = L( __int128( aA.x ) * aB.x );
    const int64_t y = L( __int128( aA.y ) * aB.y );
    return L( __int128( x ) + y );
}


int64_t crossL( const VECTOR2L& aA, const VECTOR2L& aB )
{
    const int64_t x = L( __int128( aA.x ) * aB.y );
    const int64_t y = L( __int128( aA.y ) * aB.x );
    return L( __int128( x ) - y );
}


VECTOR2L wideSub( const VECTOR2I& aA, const VECTOR2I& aB )
{
    return VECTOR2L( int64_t( aA.x ) - aB.x, int64_t( aA.y ) - aB.y );
}


// SEG::SquaredDistance( const VECTOR2I& ), reached through SEG::Contains.
void guardSquaredDistance( const SEG& aSeg, const VECTOR2I& aP )
{
    const VECTOR2L ab = wideSub( aSeg.B, aSeg.A );
    const VECTOR2L ap = wideSub( aP, aSeg.A );
    const int64_t  e = dotL( ap, ab );

    if( e <= 0 )
        return;

    const int64_t f = ab.SquaredEuclideanNorm();

    if( e >= f )
    {
        const VECTOR2L bp = wideSub( aP, aSeg.B );
        dotL( bp, bp );
    }
    // The remaining path is wide or floating arithmetic and a nonquiet KiROUND of a value the
    // body has already bounded by INT64_MAX.
}


// SEG::intersects( aSeg, aIgnoreEndpoints = false, aLines = true, aPt ) of SEG::Intersect.
void guardIntersectLines( const SEG& aThis, const SEG& aSeg )
{
    const VECTOR2L dir1 = wideSub( aThis.B, aThis.A );
    const VECTOR2L dir2 = wideSub( aSeg.B, aSeg.A );
    const VECTOR2L offset = wideSub( aSeg.A, aThis.A );
    const int64_t  determinant = crossL( dir2, dir1 );

    if( determinant == 0 )
    {
        if( crossL( dir1, offset ) != 0 )
            return;

        // Collinear lines: the midpoint ( A + aSeg.A ) / 2 unless either is a point.
        if( aSeg.A != aSeg.B && aThis.A != aThis.B )
            addI( aThis.A, aSeg.A );
        return;
    }

    // seg.cpp evaluates param2_num = dir2.Cross( offset ) before param1_num = dir1.Cross( offset ),
    // so an overflow in the second product must be found first.
    crossL( dir2, offset );
    const int64_t param1 = crossL( dir1, offset );
    const int64_t sx = rescale( param1, dir2.x, determinant );
    const int64_t sy = rescale( param1, dir2.y, determinant );
    L( __int128( aSeg.A.x ) + sx );
    L( __int128( aSeg.A.y ) + sy );
}


// SEG::LineDistance( aP, false ).
void guardLineDistance( const SEG& aSeg, const VECTOR2I& aP )
{
    const int64_t p = int64_t( aSeg.A.y ) - aSeg.B.y;
    const int64_t q = int64_t( aSeg.B.x ) - aSeg.A.x;
    const int64_t left = L( __int128( -p ) * aSeg.A.x );
    const int64_t right = L( __int128( q ) * aSeg.A.y );
    const int64_t r = L( __int128( left ) - right );
    L( __int128( L( __int128( p ) * p ) ) + L( __int128( q ) * q ) );
    const int64_t x = L( __int128( p ) * aP.x );
    const int64_t y = L( __int128( q ) * aP.y );
    L( __int128( L( __int128( x ) + y ) ) + r );
    // rescale, isqrt and std::abs( dist ) (dist <= 3037000499) are defined.
}


// The arguments of VectorsInSameQuadrant( aSeg.B - aSeg.A, aP - aSeg.A ): two int differences,
// both evaluated before the call. Returns the genuine function's answer once both are defined.
bool guardedSameQuadrant( const SEG& aSeg, const VECTOR2I& aP )
{
    const VECTOR2I direction = subI( aSeg.B, aSeg.A );
    const VECTOR2I offset = subI( aP, aSeg.A );
    return VectorsInSameQuadrant( direction, offset );
}


// HALF_LINE::NearestPoint: the int differences, the int64_t norm and dot product, the early
// return behind the start, then the sums.
void guardNearestPoint( const SEG& aSeg, const VECTOR2I& aP )
{
    const VECTOR2L d( I( int64_t( aSeg.B.x ) - aSeg.A.x ), I( int64_t( aSeg.B.y ) - aSeg.A.y ) );
    const int64_t  lSquared = L( __int128( d.x * d.x ) + d.y * d.y );

    if( lSquared == 0 )
        return;

    const VECTOR2I pa = subI( aP, aSeg.A );
    const int64_t  t = dotL( d, VECTOR2L( pa.x, pa.y ) );

    if( t < 0 )
        return;

    const int64_t xp = rescale( t, d.x, lSquared );
    const int64_t yp = rescale( t, d.y, lSquared );
    L( __int128( aSeg.A.x ) + xp );
    L( __int128( aSeg.A.y ) + yp );
}


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );

    if( op == "same_quadrant" )
    {
        checkKeys( aInput, { "op", "a", "b" } );
        const VECTOR2I a = readPoint( aInput.at( "a" ) );
        const VECTOR2I b = readPoint( aInput.at( "b" ) );
        return JSON{ { "same", VectorsInSameQuadrant( a, b ) } };
    }

    if( op == "intersect_seg" )
    {
        checkKeys( aInput, { "op", "ray", "seg" } );
        const SEG       raySeg = readSeg( aInput.at( "ray" ) );
        const SEG       seg = readSeg( aInput.at( "seg" ) );
        const HALF_LINE ray( raySeg );
        guardIntersectLines( seg, raySeg );

        if( OPT_VECTOR2I ip = seg.Intersect( raySeg, false, true ) )
        {
            if( guardedSameQuadrant( raySeg, *ip ) )
                guardSquaredDistance( seg, *ip );
        }

        return JSON{ { "point", optPoint( ray.Intersect( seg ) ) } };
    }

    if( op == "intersect_half_line" )
    {
        checkKeys( aInput, { "op", "ray", "other" } );
        const SEG       raySeg = readSeg( aInput.at( "ray" ) );
        const SEG       otherSeg = readSeg( aInput.at( "other" ) );
        const HALF_LINE ray( raySeg );
        const HALF_LINE other( otherSeg );
        guardIntersectLines( raySeg, otherSeg );

        // The || of the body evaluates the other ray's differences only after this ray's test.
        if( OPT_VECTOR2I ip = raySeg.Intersect( otherSeg, false, true ) )
        {
            if( guardedSameQuadrant( raySeg, *ip ) )
                guardedSameQuadrant( otherSeg, *ip );
        }

        return JSON{ { "point", optPoint( ray.Intersect( other ) ) } };
    }

    if( op == "contains" || op == "nearest_point" )
    {
        checkKeys( aInput, { "op", "ray", "point" } );
        const SEG       raySeg = readSeg( aInput.at( "ray" ) );
        const VECTOR2I  p = readPoint( aInput.at( "point" ) );
        const HALF_LINE ray( raySeg );

        if( op == "contains" )
        {
            if( guardedSameQuadrant( raySeg, p ) )
                guardLineDistance( raySeg, p );

            return JSON{ { "contains", ray.Contains( p ) } };
        }

        guardNearestPoint( raySeg, p );
        return JSON{ { "point", point( ray.NearestPoint( p ) ) } };
    }

    throw std::invalid_argument( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterHalfLineSource( REGISTRY& aRegistry )
{
    aRegistry.Add( HALF_LINE_SOURCE_UNIT, "geometry/half_line.cpp", run );
}
} // namespace oracle
