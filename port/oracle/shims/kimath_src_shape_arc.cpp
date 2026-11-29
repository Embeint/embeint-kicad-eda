// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned SHAPE_ARC out-of-line members (libs/kimath/src/geometry/shape_arc.cpp, unit
// libs.kimath.src.geometry.shape_arc.application.ui.p001).
//
// The adapter decodes 32-bit integer points, 64-bit integers and IEEE bit strings, calls the
// genuine shape_arc.cpp bodies in the kimath archive and encodes every observable value exactly;
// it never computes a reply itself. An arc is built from a specification, a list of calls is
// applied to it in order, and every call's reply, the final state (the private calculated
// members included, read through explicit template instantiation of member pointers) and every
// wxOnAssert call of shape_arc.cpp are returned.
//
// Before each constructor or call a guard walks the pinned evaluation and refuses the request as
// "undefined shape_arc operation" when it would reach undefined behaviour: signed int or int64_t
// overflow, std::abs of the minimum, the negation of INT_MIN and floating-to-integer conversions
// of a NaN or of a value outside int (the implicit double -> int radius of CIRCLE and
// SHAPE_CIRCLE, SEG::Square of a double, m_width = aWidth, the seg360 count, the VECTOR2D ->
// VECTOR2I conversion of a NaN). The guards mirror the integer arithmetic of every body and of
// its seg.cpp, circle.cpp, trigo.cpp, shape_circle.h and BOX2 callees in evaluation order, as the
// accepted seg, circle, trigo and geometry header adapters do; where control flow or a later
// operand depends on a computed value, the guard takes it from the genuine function, called only
// after its own guard passed. Floating-point arithmetic, KiROUND (which saturates and logs),
// EuclideanNorm (rounded and capped), SquaredEuclideanNorm (saturating), BOX2::Inflate and
// BOX2::Contains (int64_t with clamps) are defined for every input reaching them. The
// geometry_utils.cpp callees of ConvertToPolyline are defined once their int arguments are.
// There is no verified-domain limit.
#include "registry.h"
#include <geometry/circle.h>
#include <geometry/eda_angle.h>
#include <geometry/geometry_utils.h>
#include <geometry/seg.h>
#include <geometry/shape.h>
#include <geometry/shape_arc.h>
#include <geometry/shape_circle.h>
#include <geometry/shape_line_chain.h>
#include <math/box2.h>
#include <math/util.h>
#include <math/vector2d.h>
#include <trigo.h>
#include <wx/debug.h>
#include <algorithm>
#include <bit>
#include <climits>
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <iomanip>
#include <locale>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* SHAPE_ARC_UNIT = "libs.kimath.src.geometry.shape_arc.application.ui.p001";
constexpr double      HALF_INT_MAX = (double) std::numeric_limits<int>::max() / 2.0;

[[noreturn]] void undefined()
{
    throw std::invalid_argument( "undefined shape_arc operation" );
}


// ---------------------------------------------------------------------------------------------
// SHAPE_ARC's private members and its private sliceContainsPoint.

template <typename TAG, typename TAG::TYPE MEMBER>
struct ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};

struct BBOX_TAG
{
    using TYPE = BOX2I SHAPE_ARC::*;
    friend TYPE Get( BBOX_TAG );
};

struct SLICE_TAG
{
    using TYPE = bool ( SHAPE_ARC::* )( const VECTOR2I& ) const;
    friend TYPE Get( SLICE_TAG );
};

template struct ACCESS<BBOX_TAG, &SHAPE_ARC::m_bbox>;
template struct ACCESS<SLICE_TAG, &SHAPE_ARC::sliceContainsPoint>;


bool slice( const SHAPE_ARC& aArc, const VECTOR2I& aP )
{
    return ( aArc.*Get( SLICE_TAG() ) )( aP );
}


// ---------------------------------------------------------------------------------------------
// Decoding and encoding.

void checkKeys( const JSON& aInput, std::initializer_list<const char*> aRequired,
                std::initializer_list<const char*> aOptional = {} )
{
    if( !aInput.is_object() )
        throw std::invalid_argument( "expected object" );
    for( const char* field : aRequired )
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [key, value] : aInput.items() )
    {
        bool known = false;
        for( const char* field : aRequired )
            known = known || key == field;
        for( const char* field : aOptional )
            known = known || key == field;
        if( !known )
            throw std::invalid_argument( "unexpected or missing field" );
    }
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


bool readBool( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_boolean() )
        throw std::invalid_argument( std::string( "expected bool: " ) + aName );
    return aInput.at( aName ).get<bool>();
}


int readInt( const JSON& aValue )
{
    if( !aValue.is_number_integer() || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > INT_MAX )
        || aValue.get<int64_t>() < INT_MIN || aValue.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return aValue.get<int>();
}


int readInt( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return readInt( aInput.at( aName ) );
}


int64_t readI64( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    const JSON& v = aInput.at( aName );
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > uint64_t( INT64_MAX ) ) )
        throw std::invalid_argument( "integer out of range" );
    return v.get<int64_t>();
}


double readBits( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    const std::string text = aInput.at( aName ).get<std::string>();
    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( std::string( "invalid hex: " ) + aName );
    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


JSON bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


VECTOR2I readPoint( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2I( readInt( aValue[0] ), readInt( aValue[1] ) );
}


VECTOR2I readPoint( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return readPoint( aInput.at( aName ) );
}


SEG readSeg( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_array() || aInput.at( aName ).size() != 2 )
        throw std::invalid_argument( "expected segment" );
    const VECTOR2I a = readPoint( aInput.at( aName )[0] );
    const VECTOR2I b = readPoint( aInput.at( aName )[1] );
    return SEG( a, b );
}


std::vector<VECTOR2I> readPrefill( const JSON& aInput )
{
    if( !aInput.contains( "prefill" ) || !aInput.at( "prefill" ).is_array() || aInput.at( "prefill" ).size() > 4 )
        throw std::invalid_argument( "expected prefill" );
    std::vector<VECTOR2I> out;
    for( const JSON& p : aInput.at( "prefill" ) )
        out.push_back( readPoint( p ) );
    return out;
}


JSON point( const VECTOR2I& aValue )
{
    return JSON::array( { aValue.x, aValue.y } );
}


JSON points( const std::vector<VECTOR2I>& aValues )
{
    JSON out = JSON::array();
    for( const VECTOR2I& p : aValues )
        out.push_back( point( p ) );
    return out;
}


JSON boxJson( const BOX2I& aBox )
{
    return JSON{ { "pos", point( aBox.GetPosition() ) },
                 { "size", JSON::array( { aBox.GetSize().x, aBox.GetSize().y } ) } };
}


JSON state( const SHAPE_ARC& aArc )
{
    return JSON{ { "start", point( aArc.GetP0() ) },
                 { "mid", point( aArc.GetArcMid() ) },
                 { "end", point( aArc.GetP1() ) },
                 { "width", aArc.GetWidth() },
                 { "center", point( aArc.GetCenter() ) },
                 { "radius", bits( aArc.GetRadius() ) },
                 { "bbox", boxJson( aArc.*Get( BBOX_TAG() ) ) } };
}


// ---------------------------------------------------------------------------------------------
// Integer guards, as in the accepted seg, circle and geometry header adapters.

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


// The implicit double -> int conversion: truncation, undefined for a NaN or outside int.
int toInt( double aValue )
{
    if( std::isnan( aValue ) )
        undefined();
    const double t = std::trunc( aValue );
    if( !( t >= -2147483648.0 && t < 2147483648.0 ) )
        undefined();
    return static_cast<int>( t );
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


// VECTOR2I::Dot: the int64 products always fit; only their sum can overflow.
int64_t dotI( const VECTOR2I& aA, const VECTOR2I& aB )
{
    return L( __int128( int64_t( aA.x ) * aB.x ) + int64_t( aA.y ) * aB.y );
}


VECTOR2L wideSub( const VECTOR2I& aA, const VECTOR2I& aB )
{
    return VECTOR2L( int64_t( aA.x ) - aB.x, int64_t( aA.y ) - aB.y );
}


// VECTOR2I::SquaredDistance: int64_t differences (exact), then dx * dx + dy * dy.
int64_t guardSquaredDistanceV( const VECTOR2I& aA, const VECTOR2I& aB )
{
    const int64_t dx = int64_t( aA.x ) - aB.x;
    const int64_t dy = int64_t( aA.y ) - aB.y;
    return L( __int128( L( __int128( dx ) * dx ) ) + L( __int128( dy ) * dy ) );
}


// SEG::SquaredDistance( const VECTOR2I& ), and SEG::Distance through it.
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
    // The remaining path is wide or floating arithmetic and a nonquiet KiROUND.
}


// SEG::NearestPoint( const VECTOR2I& ).
void guardNearestPoint( const SEG& aSeg, const VECTOR2I& aP )
{
    const VECTOR2L d = wideSub( aSeg.B, aSeg.A );
    const int64_t  lSquared = L( __int128( L( __int128( d.x ) * d.x ) ) + L( __int128( d.y ) * d.y ) );

    if( lSquared == 0 )
        return;

    const int64_t t = dotL( d, wideSub( aP, aSeg.A ) );

    if( t < 0 || t > lSquared )
        return;

    const int64_t xp = rescale( t, d.x, lSquared );
    const int64_t yp = rescale( t, d.y, lSquared );
    L( __int128( aSeg.A.x ) + xp );
    L( __int128( aSeg.A.y ) + yp );
}


// SEG::LineProject and SEG::ReflectPoint.
void guardReflectOrProject( const SEG& aSeg, const VECTOR2I& aP, bool aReflect )
{
    const VECTOR2I d = subI( aSeg.B, aSeg.A );
    const int64_t  lSquared = dotI( d, d );

    if( !aReflect && lSquared == 0 )
        return;

    const int64_t t = dotI( d, subI( aP, aSeg.A ) );

    if( lSquared == 0 )
        return; // ReflectPoint: c = aP, and 2 * c - aP fits.

    const int64_t cx = L( __int128( aSeg.A.x ) + rescale( t, int64_t( d.x ), lSquared ) );
    const int64_t cy = L( __int128( aSeg.A.y ) + rescale( t, int64_t( d.y ), lSquared ) );

    if( aReflect )
    {
        L( __int128( L( __int128( 2 ) * cx ) ) - aP.x );
        L( __int128( L( __int128( 2 ) * cy ) ) - aP.y );
    }
}


void guardCollinearOverlap( const SEG& aThis, const SEG& aSeg, bool aUseX, bool aIgnoreEndpoints,
                            bool aWantPoint )
{
    const int s1s = aUseX ? aThis.A.x : aThis.A.y;
    const int s1e = aUseX ? aThis.B.x : aThis.B.y;
    const int s2s = aUseX ? aSeg.A.x : aSeg.A.y;
    const int s2e = aUseX ? aSeg.B.x : aSeg.B.y;
    const int c1s = aUseX ? aThis.A.y : aThis.A.x;
    const int c1e = aUseX ? aThis.B.y : aThis.B.x;
    const int s1min = std::min( s1s, s1e );
    const int s1max = std::max( s1s, s1e );
    const int s2min = std::min( s2s, s2e );
    const int s2max = std::max( s2s, s2e );

    if( !( s1max >= s2min && s2max >= s1min ) )
        return;

    const int start = std::max( s1min, s2min );
    const int end = std::min( s1max, s2max );

    if( aIgnoreEndpoints && start == end && ( start == s1min || start == s1max )
        && ( start == s2min || start == s2max ) )
    {
        return;
    }

    if( !aWantPoint )
        return;

    const int proj = I( int64_t( start ) + end ) / 2;

    if( s1e != s1s )
    {
        const int n = I( int64_t( proj ) - s1s );
        const int v = I( int64_t( c1e ) - c1s );
        const int d = I( int64_t( s1e ) - s1s );
        I( int64_t( c1s ) + rescale( n, v, d ) );
    }
}


// SEG::Intersect( aSeg, aIgnoreEndpoints, aLines ) (seg.cpp intersects with a point).
void guardIntersects( const SEG& aThis, const SEG& aSeg, bool aIgnoreEndpoints, bool aLines,
                      bool aWantPoint )
{
    if( !aLines )
    {
        if( std::max( aThis.A.x, aThis.B.x ) < std::min( aSeg.A.x, aSeg.B.x )
            || std::max( aSeg.A.x, aSeg.B.x ) < std::min( aThis.A.x, aThis.B.x )
            || std::max( aThis.A.y, aThis.B.y ) < std::min( aSeg.A.y, aSeg.B.y )
            || std::max( aSeg.A.y, aSeg.B.y ) < std::min( aThis.A.y, aThis.B.y ) )
        {
            return;
        }
    }

    const VECTOR2L dir1 = wideSub( aThis.B, aThis.A );
    const VECTOR2L dir2 = wideSub( aSeg.B, aSeg.A );
    const VECTOR2L offset = wideSub( aSeg.A, aThis.A );
    const int64_t  determinant = crossL( dir2, dir1 );

    if( determinant == 0 )
    {
        if( crossL( dir1, offset ) != 0 )
            return;

        if( aLines )
        {
            if( aWantPoint && aSeg.A != aSeg.B && aThis.A != aThis.B )
                addI( aThis.A, aSeg.A );
            return;
        }

        guardCollinearOverlap( aThis, aSeg, std::abs( dir1.x ) >= std::abs( dir1.y ), aIgnoreEndpoints,
                               aWantPoint );
        return;
    }

    const int64_t param2 = crossL( dir2, offset );
    const int64_t param1 = crossL( dir1, offset );

    if( !aLines )
    {
        if( determinant > 0 )
        {
            if( param1 < 0 || param1 > determinant || param2 < 0 || param2 > determinant )
                return;
        }
        else if( param1 > 0 || param1 < determinant || param2 > 0 || param2 < determinant )
        {
            return;
        }

        if( aIgnoreEndpoints && ( param1 == 0 || param1 == determinant )
            && ( param2 == 0 || param2 == determinant ) )
        {
            return;
        }
    }

    if( aWantPoint )
    {
        const int64_t sx = rescale( param1, dir2.x, determinant );
        const int64_t sy = rescale( param1, dir2.y, determinant );
        L( __int128( aSeg.A.x ) + sx );
        L( __int128( aSeg.A.y ) + sy );
    }
}


// SEG::Center (seg.h): A + ( B - A ) / 2; the division rounds through a defined KiROUND.
void guardCenter( const SEG& aSeg )
{
    addI( aSeg.A, subI( aSeg.B, aSeg.A ) / 2 );
}


// VECTOR2<int>::Resize: std::abs( x ) and std::abs( y ) first (undefined for INT_MIN), and
// std::abs( aNewLength ) on the diagonal branch; the rest is defined.
void guardResize( const VECTOR2I& aVec, int aLength )
{
    if( aVec.x == 0 && aVec.y == 0 )
        return;
    if( aVec.x == INT_MIN || aVec.y == INT_MIN )
        undefined();
    if( std::abs( aVec.x ) == std::abs( aVec.y ) && aLength == INT_MIN )
        undefined();
}


// CIRCLE::NearestPoint / FurthestPoint( const VECTOR2I& ): the subtraction, Resize and the sum.
VECTOR2I guardNearOrFar( const CIRCLE& aCircle, const VECTOR2I& aP, bool aFurthest )
{
    VECTOR2I vec = aFurthest ? subI( aCircle.Center, aP ) : subI( aP, aCircle.Center );

    if( vec.x == 0 && vec.y == 0 )
        vec.x = 1;

    guardResize( vec, aCircle.Radius );
    addI( vec.Resize( aCircle.Radius ), aCircle.Center );
    return aFurthest ? aCircle.FurthestPoint( aP ) : aCircle.NearestPoint( aP );
}


// CIRCLE::Intersect( const CIRCLE& ).
void guardIntersectCircle( const CIRCLE& aThis, const CIRCLE& aOther )
{
    const VECTOR2L vecCtoC = VECTOR2L( aOther.Center ) - aThis.Center;
    const int64_t  d = vecCtoC.EuclideanNorm();
    const int64_t  r1 = aThis.Radius;
    const int64_t  r2 = aOther.Radius;

    if( d > ( r1 + r2 ) || ( d < ( std::abs( r1 - r2 ) ) ) )
        return;

    if( d == 0 )
        return;

    const int64_t numerator = L( __int128( L( __int128( L( __int128( d ) * d ) ) + L( __int128( r1 ) * r1 ) ) )
                                 - L( __int128( r2 ) * r2 ) );
    const int64_t x = numerator / ( int64_t( 2 ) * d );
    const int64_t r1sqMinusXsq = L( __int128( L( __int128( r1 ) * r1 ) ) - L( __int128( x ) * x ) );

    if( r1sqMinusXsq < 0 )
        return;

    const int64_t   y = KiROUND( sqrt( r1sqMinusXsq ) );
    const EDA_ANGLE rotAngle( vecCtoC );

    VECTOR2I solution1( x, y );
    RotatePoint( solution1, -rotAngle );
    addI( solution1, aThis.Center );

    if( y != 0 )
    {
        VECTOR2I solution2( x, -y );
        RotatePoint( solution2, -rotAngle );
        addI( solution2, aThis.Center );
    }
}


// CIRCLE::IntersectLine( const SEG& ).
void guardIntersectLine( const CIRCLE& aCircle, const SEG& aLine )
{
    guardReflectOrProject( aLine, aCircle.Center, false );
    const VECTOR2I m = aLine.LineProject( aCircle.Center );
    const int64_t  omDist = ( VECTOR2L( m ) - aCircle.Center ).EuclideanNorm();

    if( omDist > ( (int64_t) aCircle.Radius + SHAPE::MIN_PRECISION_IU ) )
        return;
    if( omDist >= ( (int64_t) aCircle.Radius - SHAPE::MIN_PRECISION_IU ) )
        return;

    const int64_t radiusSquared = (int64_t) aCircle.Radius * (int64_t) aCircle.Radius;
    const int     mTo1dist = sqrt( radiusSquared - omDist * omDist );

    const VECTOR2I dir = subI( aLine.B, aLine.A );
    guardResize( dir, mTo1dist );
    const VECTOR2I mTo1vec = dir.Resize( mTo1dist );
    addI( mTo1vec, m );
    addI( -mTo1vec, m );
}


// CIRCLE::Intersect( const SEG& ): IntersectLine, then SEG::Contains of each point.
void guardIntersectSeg( const CIRCLE& aCircle, const SEG& aSeg )
{
    guardIntersectLine( aCircle, aSeg );
    for( const VECTOR2I& p : aCircle.IntersectLine( aSeg ) )
        guardSquaredDistance( aSeg, p );
}


// RotatePoint( VECTOR2I&, const VECTOR2I& aCentre, const EDA_ANGLE& ) (trigo.h, trigo.cpp): ox,
// oy, the negations of the 90/180/270 degree branches (otherwise KiROUND, which saturates), and
// both int sums with the centre. Returns the genuine result.
VECTOR2I guardRotate( const VECTOR2I& aPoint, const VECTOR2I& aCentre, const EDA_ANGLE& aAngle )
{
    int ox = I( int64_t( aPoint.x ) - aCentre.x );
    int oy = I( int64_t( aPoint.y ) - aCentre.y );

    EDA_ANGLE angle = aAngle;
    angle.Normalize();

    if( ( angle == ANGLE_90 || angle == ANGLE_180 ) && ox == INT_MIN )
        undefined();
    if( ( angle == ANGLE_180 || angle == ANGLE_270 ) && oy == INT_MIN )
        undefined();

    RotatePoint( &ox, &oy, aAngle );
    I( int64_t( ox ) + aCentre.x );
    I( int64_t( oy ) + aCentre.y );
    return GetRotated( aPoint, aCentre, aAngle );
}


// SHAPE_CIRCLE::Collide( const SEG& ... ) (shape_circle.h).
void guardCircleCollide( const SHAPE_CIRCLE& aShape, const SEG& aSeg, int aClearance, bool aActual,
                         bool aLocation )
{
    const CIRCLE circle = aShape.GetCircle();
    const int    minDist = I( int64_t( aClearance ) + circle.Radius );
    guardNearestPoint( aSeg, circle.Center );
    const VECTOR2I pn = aSeg.NearestPoint( circle.Center );
    const int64_t  distSq = subI( pn, circle.Center ).SquaredEuclideanNorm();

    if( !( distSq == 0 || distSq < SEG::Square( minDist ) ) )
        return;

    if( aLocation )
        guardIntersectSeg( circle, aSeg );

    if( aActual )
    {
        const double root = std::trunc( sqrt( distSq ) );
        if( !( root < 2147483648.0 ) )
            undefined();
        I( int64_t( root ) - circle.Radius );
    }
}


// ---------------------------------------------------------------------------------------------
// SHAPE_ARC guards.

int signOf( int64_t aValue )
{
    return ( 0 < aValue ) - ( aValue < 0 );
}


// IsEffectiveLine for the given points: SEG( start, mid ).ApproxCollinear( SEG( mid, end ) ) with
// its default threshold 1 (SEG::mutualDistanceSquared), then the Dot of mid - start and
// end - mid. Refuses the undefined operations on the way and returns the value.
bool guardedEffectiveLine( const VECTOR2I& aStart, const VECTOR2I& aMid, const VECTOR2I& aEnd )
{
    SEG a( aStart, aMid );
    SEG b( aMid, aEnd );

    // SquaredLength is ( A - B ).SquaredEuclideanNorm(), an int difference.
    const int64_t lengthA = subI( a.A, a.B ).SquaredEuclideanNorm();
    const int64_t lengthB = subI( b.A, b.B ).SquaredEuclideanNorm();

    if( lengthA < lengthB )
        std::swap( a, b );

    const int64_t p = int64_t( a.A.y ) - a.B.y;
    const int64_t q = int64_t( a.B.x ) - a.A.x;
    const int64_t r = L( __int128( L( __int128( -p ) * a.A.x ) ) - L( __int128( q ) * a.A.y ) );
    const int64_t l = L( __int128( L( __int128( p ) * p ) ) + L( __int128( q ) * q ) );

    // A point line: ApproxCollinear is false and the Dot is not evaluated.
    if( l == 0 )
        return false;

    auto det = [&]( const VECTOR2I& aPoint )
               {
                   return L( __int128( L( __int128( L( __int128( p ) * aPoint.x ) )
                                          + L( __int128( q ) * aPoint.y ) ) )
                             + r );
               };

    const int64_t det1 = det( b.A );
    const int64_t det2 = det( b.B );

    // The genuine util.cpp rescale: its __int128 quotient converts to int64_t modulo 2^64.
    const int64_t d1 = L( __int128( signOf( det1 ) ) * rescale( det1, det1, l ) );
    const int64_t d2 = L( __int128( signOf( det2 ) ) * rescale( det2, det2, l ) );

    // std::abs( INT64_MIN ) is undefined; the second abs runs only after the first passes.
    if( d1 == INT64_MIN )
        undefined();
    if( std::abs( d1 ) > 1 )
        return false;
    if( d2 == INT64_MIN )
        undefined();
    if( std::abs( d2 ) > 1 )
        return false;

    return dotI( subI( aMid, aStart ), subI( aEnd, aMid ) ) > 0;
}


// IsCCW: the int64_t cross product of end - mid and start - mid.
void guardCCW( const VECTOR2I& aStart, const VECTOR2I& aMid, const VECTOR2I& aEnd )
{
    crossL( wideSub( aEnd, aMid ), wideSub( aStart, aMid ) );
}


// GetCentralAngle: IsEffectiveLine for distinct end points, then (when it is false) IsCCW.
void guardCentral( const VECTOR2I& aStart, const VECTOR2I& aMid, const VECTOR2I& aEnd )
{
    if( aStart == aEnd )
        return;
    if( guardedEffectiveLine( aStart, aMid, aEnd ) )
        return;
    guardCCW( aStart, aMid, aEnd );
}


void guardCentral( const SHAPE_ARC& aArc )
{
    guardCentral( aArc.GetP0(), aArc.GetArcMid(), aArc.GetP1() );
}


// update_values for the given points (the members the constructors and transforms set). The
// replay uses the genuine CalcArcCenter, EDA_ANGLE and rescale, with the same expressions and
// types as shape_arc.cpp; the floating values that select the quadrant points are therefore the
// body's own:
// - CalcArcCenter (trigo.cpp) is defined for every int point;
// - the radius, GetStartAngle and the central angle's arithmetic use doubles of int values,
//   int64_t differences and EDA_ANGLE of finite vectors;
// - GetCentralAngle evaluates IsEffectiveLine and IsCCW (guarded above);
// - each quadrant point adds the rounded radius to an int centre coordinate;
// - BOX2I::Compute subtracts the int minimum of the points from their int maximum.
void guardUpdateValues( const VECTOR2I& aStart, const VECTOR2I& aMid, const VECTOR2I& aEnd )
{
    const VECTOR2I center = CalcArcCenter( aStart, aMid, aEnd );
    const double   radius = std::sqrt( ( VECTOR2D( aStart ) - center ).SquaredEuclideanNorm() );
    const VECTOR2L wideCenter = center;

    EDA_ANGLE startAngle( aStart - wideCenter );
    startAngle = startAngle.Normalize();

    EDA_ANGLE centralAngle = ANGLE_360;

    if( aStart != aEnd )
    {
        if( guardedEffectiveLine( aStart, aMid, aEnd ) )
        {
            centralAngle = ANGLE_0;
        }
        else
        {
            EDA_ANGLE angle = EDA_ANGLE( aEnd - wideCenter ) - EDA_ANGLE( aStart - wideCenter );
            guardCCW( aStart, aMid, aEnd );
            const VECTOR2L mid = aMid;

            if( ( aEnd - mid ).Cross( aStart - mid ) > 0 )
            {
                if( angle < ANGLE_0 )
                    angle += ANGLE_360;
            }
            else
            {
                if( angle > ANGLE_0 )
                    angle -= ANGLE_360;
            }

            centralAngle = angle;
        }
    }

    EDA_ANGLE endAngle = startAngle + centralAngle;

    if( startAngle > endAngle )
        std::swap( startAngle, endAngle );

    const int quadStart = std::ceil( startAngle.AsDegrees() / 90.0 );
    const int quadEnd = std::floor( endAngle.AsDegrees() / 90.0 );

    std::vector<VECTOR2I> pts = { aStart, aMid, aEnd };

    if( radius < (double) INT_MAX / 2.0 )
    {
        const int rounded = KiROUND( radius );

        for( int quad = quadStart; quad <= quadEnd; ++quad )
        {
            VECTOR2I offset;

            switch( quad % 4 )
            {
            case 0:          offset = { rounded, 0 };  break;
            case 1: case -3: offset = { 0, rounded };  break;
            case 2: case -2: offset = { -rounded, 0 }; break;
            default:         offset = { 0, -rounded }; break;
            }

            pts.push_back( addI( center, offset ) );
        }
    }

    VECTOR2I low = pts[0];
    VECTOR2I high = pts[0];

    for( const VECTOR2I& p : pts )
    {
        low = VECTOR2I( std::min( low.x, p.x ), std::min( low.y, p.y ) );
        high = VECTOR2I( std::max( high.x, p.x ), std::max( high.y, p.y ) );
    }

    subI( high, low );
}


// sliceContainsPoint: p - GetCenter() in int and GetCentralAngle.
void guardSlice( const SHAPE_ARC& aArc, const VECTOR2I& aP )
{
    guardCentral( aArc );
    subI( aP, aArc.GetCenter() );
}


bool guardedSlice( const SHAPE_ARC& aArc, const VECTOR2I& aP )
{
    guardSlice( aArc, aP );
    return slice( aArc, aP );
}


// CIRCLE( GetCenter(), GetRadius() ): the implicit double -> int radius.
CIRCLE arcCircle( const VECTOR2I& aCenter, double aRadius )
{
    return CIRCLE( aCenter, toInt( aRadius ) );
}


// Collide( const VECTOR2I& aP, ... ).
void guardCollidePoint( const SHAPE_ARC& aArc, const VECTOR2I& aP, int aClearance, bool aActual,
                        bool aLocation )
{
    const int minDist = I( int64_t( aClearance ) + aArc.GetWidth() / 2 );

    // BBox: KiROUND( m_width / 2.0 ) + 1 fits; BOX2::Inflate and BOX2::Contains are defined.
    if( !aArc.BBox( minDist ).Contains( aP ) )
        return;

    const VECTOR2L center = aArc.GetCenter();
    const double   radius = VECTOR2D( center - aArc.GetP0() ).EuclideanNorm();

    if( radius >= HALF_INT_MAX )
    {
        const SEG seg1( aArc.GetP0(), aArc.GetArcMid() );
        const SEG seg2( aArc.GetArcMid(), aArc.GetP1() );
        guardSquaredDistance( seg1, aP );
        guardSquaredDistance( seg2, aP );
        const int dist1 = seg1.Distance( aP );
        const int dist2 = seg2.Distance( aP );
        const int dist = std::min( dist1, dist2 );

        if( dist <= minDist )
        {
            if( aActual )
                I( int64_t( dist ) - aArc.GetWidth() / 2 );

            if( aLocation )
                guardNearestPoint( dist1 <= dist2 ? seg1 : seg2, aP );
        }

        return;
    }

    // The VECTOR2L -> VECTOR2I conversion of the (int) centre is exact; the radius is below
    // INT_MAX / 2.
    const CIRCLE fullCircle( center, radius );
    VECTOR2D     nearestPt = fullCircle.NearestPoint( VECTOR2D( aP ) );
    int          dist = KiROUND( nearestPt.Distance( aP ) );
    EDA_ANGLE    angleToPt( subI( aP, fullCircle.Center ) );

    if( !dist )
    {
        dist = KiROUND( radius - sqrt( ( aP - center ).SquaredEuclideanNorm() ) );
        nearestPt = center + VECTOR2I( radius, 0 );
        RotatePoint( nearestPt, center, -angleToPt );
    }

    if( aArc.GetP0() != aArc.GetP1() )
    {
        guardCentral( aArc );
        const bool ccw = aArc.GetCentralAngle() > ANGLE_0;
        EDA_ANGLE  rotatedPtAngle = ( angleToPt.Normalize() - aArc.GetStartAngle() ).Normalize();
        EDA_ANGLE  rotatedEndAngle = ( aArc.GetEndAngle() - aArc.GetStartAngle() ).Normalize();

        if( ( ccw && rotatedPtAngle > rotatedEndAngle ) || ( !ccw && rotatedPtAngle < rotatedEndAngle ) )
        {
            const int distStartpt = subI( aP, aArc.GetP0() ).EuclideanNorm();
            const int distEndpt = subI( aP, aArc.GetP1() ).EuclideanNorm();
            dist = distStartpt < distEndpt ? distStartpt : distEndpt;
        }
    }

    // The location conversion of a finite VECTOR2D clamps and truncates.
    if( dist <= minDist && aActual )
        I( int64_t( dist ) - aArc.GetWidth() / 2 );
}


// Collide( const SEG& aSeg, ... ): the candidate loop calls Collide( const VECTOR2I& ) with the
// caller's out-parameters; whether it stops after a candidate depends on the genuine call, made
// on scratch out-parameters after that candidate's guard.
void guardCollideSeg( const SHAPE_ARC& aArc, const SEG& aSeg, int aClearance, bool aActual,
                      bool aLocation )
{
    const VECTOR2I center = aArc.GetCenter();
    const double   radius = VECTOR2D( subI( center, aArc.GetP0() ) ).EuclideanNorm();
    std::vector<VECTOR2I> candidates;

    if( radius >= HALF_INT_MAX )
    {
        const SEG arcSeg1( aArc.GetP0(), aArc.GetArcMid() );
        const SEG arcSeg2( aArc.GetArcMid(), aArc.GetP1() );
        const std::pair<const SEG*, VECTOR2I> queries[7] = {
            { &aSeg, aArc.GetP0() }, { &aSeg, aArc.GetArcMid() }, { &aSeg, aArc.GetP1() },
            { &arcSeg1, aSeg.A },    { &arcSeg1, aSeg.B },        { &arcSeg2, aSeg.A },
            { &arcSeg2, aSeg.B }
        };

        for( const auto& [seg, p] : queries )
        {
            guardNearestPoint( *seg, p );
            candidates.push_back( seg->NearestPoint( p ) );
        }

        candidates.push_back( aSeg.A );
        candidates.push_back( aSeg.B );
    }
    else
    {
        const SHAPE_CIRCLE circle( center, radius );
        const int64_t      clearanceSq = SEG::Square( aClearance );

        guardCentral( aArc );

        if( aArc.GetCentralAngle().AsDegrees() > 180.0
            && subI( aArc.GetP0(), aArc.GetP1() ).SquaredEuclideanNorm() < clearanceSq )
        {
            const int64_t aDistSq = subI( aSeg.A, center ).SquaredEuclideanNorm();
            const int64_t bDistSq = subI( aSeg.B, center ).SquaredEuclideanNorm();
            const int64_t radiusSq = SEG::Square( toInt( radius - aClearance ) );

            if( aDistSq < radiusSq && bDistSq < radiusSq )
                return;

            guardCircleCollide( circle, aSeg, aClearance, aActual, aLocation );
            return;
        }

        guardIntersectSeg( circle.GetCircle(), aSeg );
        candidates = circle.GetCircle().Intersect( aSeg );

        for( const VECTOR2I& p : { center, aArc.GetP0(), aArc.GetP1() } )
        {
            guardNearestPoint( aSeg, p );
            candidates.push_back( aSeg.NearestPoint( p ) );
        }

        candidates.push_back( aSeg.A );
        candidates.push_back( aSeg.B );
    }

    for( const VECTOR2I& candidate : candidates )
    {
        guardCollidePoint( aArc, candidate, aClearance, aActual, aLocation );
        int      actual = 0;
        VECTOR2I location;
        const bool collides = aArc.Collide( candidate, aClearance, aActual ? &actual : nullptr,
                                            aLocation ? &location : nullptr );

        if( collides && ( !aActual || actual == 0 ) )
            return;
    }
}


// The "( aPtB - aPtA ).Resize( aLength ); aPtA += dir" adjustment: returns the new aPtA.
VECTOR2I guardAdjust( const VECTOR2I& aPtA, const VECTOR2I& aPtB, int aLength )
{
    const VECTOR2I d = subI( aPtB, aPtA );
    guardResize( d, aLength );
    return addI( aPtA, d.Resize( aLength ) );
}


void guardNearestPointsCircle( const SHAPE_ARC& aArc, const SHAPE_CIRCLE& aCircle, VECTOR2I aPtA,
                               VECTOR2I aPtB )
{
    if( aArc.GetCenter() == aCircle.GetCenter() && aArc.GetRadius() == aCircle.GetRadius() )
        return;

    int64_t      distSq = std::numeric_limits<int64_t>::max();
    const CIRCLE circle1 = arcCircle( aArc.GetCenter(), aArc.GetRadius() );
    const CIRCLE circle2( aCircle.GetCircle() );

    guardIntersectCircle( circle1, circle2 );

    for( const VECTOR2I& pt : circle1.Intersect( circle2 ) )
        if( guardedSlice( aArc, pt ) )
            return;

    const VECTOR2I near1 = guardNearOrFar( circle1, aCircle.GetCenter(), false );

    for( const VECTOR2I& pt : { aArc.GetP0(), aArc.GetP1(), near1 } )
    {
        if( guardedSlice( aArc, pt ) )
        {
            const VECTOR2I nearestPt2 = guardNearOrFar( circle2, pt, false );
            const int64_t  d = guardSquaredDistanceV( pt, nearestPt2 );

            if( d < distSq )
            {
                distSq = d;
                aPtA = pt;
                aPtB = nearestPt2;
            }
        }
    }

    aPtA = guardAdjust( aPtA, aPtB, aArc.GetWidth() / 2 );

    if( !( distSq < SEG::Square( aArc.GetWidth() / 2 ) ) )
        guardSquaredDistanceV( aPtA, aPtB );
}


void guardNearestPointsSeg( const SHAPE_ARC& aArc, const SEG& aSeg, VECTOR2I aPtA, VECTOR2I aPtB )
{
    int64_t      distSq = std::numeric_limits<int64_t>::max();
    const CIRCLE circle = arcCircle( aArc.GetCenter(), aArc.GetRadius() );

    guardIntersectSeg( circle, aSeg );

    for( const VECTOR2I& pt : circle.Intersect( aSeg ) )
        if( guardedSlice( aArc, pt ) )
            return;

    for( const VECTOR2I& pt : { aSeg.A, aSeg.B } )
    {
        if( guardedSlice( aArc, pt ) )
        {
            const VECTOR2I nearestPt = guardNearOrFar( circle, pt, false );
            const int64_t  d = guardSquaredDistanceV( pt, nearestPt );

            if( d < distSq )
            {
                distSq = d;
                aPtA = nearestPt;
                aPtB = pt;
            }
        }
    }

    for( const VECTOR2I& pt : { aArc.GetP0(), aArc.GetP1() } )
    {
        guardNearestPoint( aSeg, pt );
        const VECTOR2I nearestPt = aSeg.NearestPoint( pt );
        const int64_t  d = guardSquaredDistanceV( pt, nearestPt );

        if( d < distSq )
        {
            distSq = d;
            aPtA = pt;
            aPtB = nearestPt;
        }
    }

    guardNearestPoint( aSeg, aArc.GetCenter() );
    const VECTOR2I segNearestPt = aSeg.NearestPoint( aArc.GetCenter() );

    if( guardedSlice( aArc, segNearestPt ) )
    {
        const VECTOR2I circleNearestPt = guardNearOrFar( circle, segNearestPt, false );
        const int64_t  d = guardSquaredDistanceV( segNearestPt, circleNearestPt );

        if( d < distSq )
        {
            distSq = d;
            aPtA = segNearestPt;
            aPtB = circleNearestPt;
        }
    }

    aPtA = guardAdjust( aPtA, aPtB, aArc.GetWidth() / 2 );

    if( !( distSq < SEG::Square( aArc.GetWidth() / 2 ) ) )
        guardSquaredDistanceV( aPtA, aPtB );
}


void guardNearestPointsArc( const SHAPE_ARC& aThis, const SHAPE_ARC& aArc, VECTOR2I aPtA,
                            VECTOR2I aPtB )
{
    int64_t distSq = std::numeric_limits<int64_t>::max();

    const auto adjust = [&]()
    {
        aPtA = guardAdjust( aPtA, aPtB, aThis.GetWidth() / 2 );
        aPtB = guardAdjust( aPtB, aPtA, aArc.GetWidth() / 2 );

        if( !( distSq < SEG::Square( aThis.GetWidth() / 2 + aArc.GetWidth() / 2 ) ) )
            guardSquaredDistanceV( aPtA, aPtB );
    };

    const VECTOR2I center1 = aThis.GetCenter();
    const VECTOR2I center2 = aArc.GetCenter();
    const int64_t  centerDistSq = guardSquaredDistanceV( center1, center2 );
    const int64_t  centerEpsilon = KiROUND( std::min( aThis.GetRadius(), aArc.GetRadius() ) / 1000 );
    const bool     colocated = centerDistSq < L( __int128( centerEpsilon ) * centerEpsilon );

    const VECTOR2I pts1[2] = { aThis.GetP0(), aThis.GetP1() };
    const VECTOR2I pts2[2] = { aArc.GetP0(), aArc.GetP1() };

    for( const VECTOR2I& pt1 : pts1 )
    {
        for( const VECTOR2I& pt2 : pts2 )
        {
            const int64_t d = guardSquaredDistanceV( pt1, pt2 );

            if( d < distSq )
            {
                distSq = d;
                aPtA = pt1;
                aPtB = pt2;

                if( distSq == 0 )
                    return;
            }
        }
    }

    for( const VECTOR2I& pt : pts1 )
    {
        if( guardedSlice( aArc, pt ) )
        {
            const CIRCLE circle = arcCircle( center2, aArc.GetRadius() );
            aPtA = pt;
            aPtB = guardNearOrFar( circle, pt, false );
            distSq = guardSquaredDistanceV( aPtA, aPtB );

            if( colocated || distSq == 0 )
            {
                if( distSq != 0 )
                    adjust();

                return;
            }
        }
    }

    for( const VECTOR2I& pt : pts2 )
    {
        if( guardedSlice( aThis, pt ) )
        {
            const CIRCLE circle = arcCircle( center1, aThis.GetRadius() );
            aPtA = guardNearOrFar( circle, pt, false );
            aPtB = pt;
            distSq = guardSquaredDistanceV( aPtA, aPtB );

            if( colocated || distSq == 0 )
            {
                if( distSq != 0 )
                    adjust();

                return;
            }
        }
    }

    if( colocated )
        return;

    const CIRCLE circle1 = arcCircle( center1, aThis.GetRadius() );
    const CIRCLE circle2 = arcCircle( center2, aArc.GetRadius() );

    guardIntersectCircle( circle1, circle2 );

    for( const VECTOR2I& pt : circle1.Intersect( circle2 ) )
    {
        if( guardedSlice( aThis, pt ) && guardedSlice( aArc, pt ) )
            return;
    }

    const double r1 = aThis.GetRadius();
    const double r2 = aArc.GetRadius();
    const bool   contained = double( centerDistSq ) < ( r1 - r2 ) * ( r1 - r2 );

    VECTOR2I pt1;
    VECTOR2I pt2;

    if( contained && r1 > r2 )
    {
        pt1 = guardNearOrFar( circle1, center2, false );
        pt2 = guardNearOrFar( circle2, center1, true );
    }
    else if( contained )
    {
        pt1 = guardNearOrFar( circle1, center2, true );
        pt2 = guardNearOrFar( circle2, center1, false );
    }
    else
    {
        pt1 = guardNearOrFar( circle1, center2, false );
        pt2 = guardNearOrFar( circle2, center1, false );
    }

    const bool pt1InSlice = guardedSlice( aThis, pt1 );
    const bool pt2InSlice = guardedSlice( aArc, pt2 );

    if( pt1InSlice && pt2InSlice )
    {
        const int64_t d = guardSquaredDistanceV( pt1, pt2 );

        if( d < distSq )
        {
            distSq = d;
            aPtA = pt1;
            aPtB = pt2;
        }

        adjust();
        return;
    }

    if( pt2InSlice )
    {
        for( const VECTOR2I& pt : pts1 )
        {
            const int64_t d = guardSquaredDistanceV( pt, pt2 );

            if( d < distSq )
            {
                distSq = d;
                aPtA = pt;
                aPtB = pt2;
            }
        }
    }

    if( pt1InSlice )
    {
        for( const VECTOR2I& pt : pts2 )
        {
            const int64_t d = guardSquaredDistanceV( pt, pt1 );

            if( d < distSq )
            {
                distSq = d;
                aPtA = pt1;
                aPtB = pt;
            }
        }
    }

    adjust();
}


// ConvertToPolyline: GetCentralAngle, then (unless the arc is one segment) the double -> int
// arguments of GetArcToSegmentCount and CircleToEndSegmentDeltaRadius and the seg360 count;
// n * 2 and the loop index stay far inside int (GetArcToSegmentCount's count is at most about
// 10^5), and KiROUND saturates.
void guardConvertToPolyline( const SHAPE_ARC& aArc, int aMaxError )
{
    guardCentral( aArc );
    const EDA_ANGLE ca = aArc.GetCentralAngle();
    const SEG       startToEnd( aArc.GetP0(), aArc.GetP1() );
    const double    halfMaxError = std::max( 1.0, aMaxError / 2.0 );
    const double    externalRadius = aArc.GetRadius() + ( aArc.GetWidth() / 2.0 );

    if( externalRadius < halfMaxError || ca == ANGLE_0 )
        return;

    guardSquaredDistance( startToEnd, aArc.GetArcMid() );

    if( startToEnd.Distance( aArc.GetArcMid() ) < halfMaxError )
        return;

    const int n = GetArcToSegmentCount( toInt( externalRadius ), aMaxError, ca );
    const int seg360 = toInt( n * 360.0 / fabs( ca.AsDegrees() ) );
    CircleToEndSegmentDeltaRadius( toInt( externalRadius ), seg360 );
    I( int64_t( n ) * 2 );
}


// ---------------------------------------------------------------------------------------------
// Construction and calls.

/// The wxOnAssert calls of shape_arc.cpp during one request, and the handler the recorder wraps.
JSON*             g_assertions = nullptr;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc, const wxString& aCond,
                      const wxString& aMsg )
{
    // kimathLogOverflow's wxFAIL_MSG (util.cpp) is the math util unit's; only shape_arc.cpp's
    // own assertion is recorded.
    if( g_assertions && aFile.EndsWith( wxS( "geometry/shape_arc.cpp" ) ) )
    {
        g_assertions->push_back( JSON{ { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one request, and only if a handler
/// is installed (wxASSERT_MSG calls wxOnAssert only then).
class ASSERTION_SCOPE
{
public:
    explicit ASSERTION_SCOPE( JSON& aCalls )
    {
        g_assertions = &aCalls;
        g_wrappedHandler = wxTheAssertHandler;

        if( g_wrappedHandler )
            wxSetAssertHandler( RecordAssertion );
    }

    ~ASSERTION_SCOPE()
    {
        if( g_wrappedHandler )
            wxSetAssertHandler( g_wrappedHandler );

        g_assertions = nullptr;
        g_wrappedHandler = nullptr;
    }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};


// The guard of SHAPE_ARC( const SEG& aSegmentA, const SEG& aSegmentB, int aRadius, int ).
void guardSegments( const SEG& aSegmentA, const SEG& aSegmentB, int aRadius )
{
    guardIntersects( aSegmentA, aSegmentB, true, true, true );
    const OPT_VECTOR2I p = aSegmentA.Intersect( aSegmentB, true, true );

    VECTOR2I start, mid, end;
    bool     degenerate = !p;

    if( !degenerate )
    {
        subI( aSegmentA.A, aSegmentA.B );
        degenerate = aSegmentA.Length() == 0;

        if( !degenerate )
        {
            subI( aSegmentB.A, aSegmentB.B );
            degenerate = aSegmentB.Length() == 0;
        }
    }

    if( degenerate )
    {
        start = aSegmentA.A;
        end = aSegmentA.B;
        guardCenter( aSegmentA );
        mid = guardRotate( start, aSegmentA.Center(), ANGLE_90 );
    }
    else
    {
        VECTOR2I pToA = subI( aSegmentA.B, *p );
        VECTOR2I pToB = subI( aSegmentB.B, *p );

        if( pToA.EuclideanNorm() == 0 )
            pToA = subI( aSegmentA.A, *p );

        if( pToB.EuclideanNorm() == 0 )
            pToB = subI( aSegmentB.A, *p );

        EDA_ANGLE pToAangle( pToA );
        EDA_ANGLE pToBangle( pToB );
        EDA_ANGLE alpha = ( pToAangle - pToBangle ).Normalize180();

        // abs( sin( ... ) ) compiles to sin and andpd (fabs) in shape_arc.cpp.o.
        double    distPC = (double) aRadius / std::fabs( sin( alpha.AsRadians() / 2 ) );
        EDA_ANGLE angPC = pToAangle - alpha / 2;
        VECTOR2I  arcCenter;

        arcCenter.x = I( int64_t( p->x ) + KiROUND( distPC * angPC.Cos() ) );
        arcCenter.y = I( int64_t( p->y ) + KiROUND( distPC * angPC.Sin() ) );

        guardReflectOrProject( aSegmentA, arcCenter, false );
        start = aSegmentA.LineProject( arcCenter );
        guardReflectOrProject( aSegmentB, arcCenter, false );
        end = aSegmentB.LineProject( arcCenter );

        EDA_ANGLE startAngle( subI( start, arcCenter ) );
        EDA_ANGLE endAngle( subI( end, arcCenter ) );
        EDA_ANGLE midPointRotAngle = ( startAngle - endAngle ).Normalize180() / 2;

        mid = guardRotate( start, arcCenter, midPointRotAngle );
    }

    guardUpdateValues( start, mid, end );
}


std::unique_ptr<SHAPE_ARC> buildArc( const JSON& aSpec )
{
    const std::string ctor = readText( aSpec, "ctor" );

    if( ctor == "default" )
    {
        checkKeys( aSpec, { "ctor" } );
        return std::make_unique<SHAPE_ARC>();
    }
    if( ctor == "three_point" )
    {
        checkKeys( aSpec, { "ctor", "start", "mid", "end", "width" } );
        const VECTOR2I start = readPoint( aSpec, "start" );
        const VECTOR2I mid = readPoint( aSpec, "mid" );
        const VECTOR2I end = readPoint( aSpec, "end" );
        const int      width = readInt( aSpec, "width" );
        guardUpdateValues( start, mid, end );
        return std::make_unique<SHAPE_ARC>( start, mid, end, width );
    }
    if( ctor == "center_angle" )
    {
        checkKeys( aSpec, { "ctor", "center", "start", "angle", "width" } );
        const VECTOR2I  center = readPoint( aSpec, "center" );
        const VECTOR2I  start = readPoint( aSpec, "start" );
        const EDA_ANGLE angle( readBits( aSpec, "angle" ), DEGREES_T );
        const int       width = readInt( aSpec, "width" );

        // RotatePoint( VECTOR2D&, ... ) and KiROUND are defined for every double.
        VECTOR2D mid = start;
        VECTOR2D end = start;
        RotatePoint( mid, VECTOR2D( center ), -angle / 2.0 );
        RotatePoint( end, VECTOR2D( center ), -angle );
        guardUpdateValues( start, KiROUND( mid ), KiROUND( end ) );
        return std::make_unique<SHAPE_ARC>( center, start, angle, width );
    }
    if( ctor == "segments" )
    {
        checkKeys( aSpec, { "ctor", "seg_a", "seg_b", "radius", "width" } );
        const SEG segA = readSeg( aSpec, "seg_a" );
        const SEG segB = readSeg( aSpec, "seg_b" );
        const int radius = readInt( aSpec, "radius" );
        const int width = readInt( aSpec, "width" );
        guardSegments( segA, segB, radius );
        return std::make_unique<SHAPE_ARC>( segA, segB, radius, width );
    }
    if( ctor == "copy" || ctor == "copy_width" )
    {
        if( ctor == "copy" )
            checkKeys( aSpec, { "ctor", "source" } );
        else
            checkKeys( aSpec, { "ctor", "source", "width" } );
        if( !aSpec.contains( "source" ) || !aSpec.at( "source" ).is_object() )
            throw std::invalid_argument( "expected object" );
        const std::unique_ptr<SHAPE_ARC> source = buildArc( aSpec.at( "source" ) );
        if( ctor == "copy" )
            return std::make_unique<SHAPE_ARC>( *source );
        return std::make_unique<SHAPE_ARC>( *source, readInt( aSpec, "width" ) );
    }
    throw std::invalid_argument( "unknown constructor" );
}


std::unique_ptr<SHAPE_ARC> buildArcField( const JSON& aCall, const char* aName )
{
    if( !aCall.contains( aName ) || !aCall.at( aName ).is_object() )
        throw std::invalid_argument( "expected object" );
    return buildArc( aCall.at( aName ) );
}


JSON collide( const SHAPE_ARC& aArc, const JSON& aCall, bool aPoint )
{
    if( aPoint )
        checkKeys( aCall, { "call", "point" }, { "clearance", "actual", "location" } );
    else
        checkKeys( aCall, { "call", "seg" }, { "clearance", "actual", "location" } );

    const VECTOR2I p = aPoint ? readPoint( aCall, "point" ) : VECTOR2I();
    const SEG      seg = aPoint ? SEG() : readSeg( aCall, "seg" );
    const bool     hasActual = aCall.contains( "actual" );
    const bool     hasLocation = aCall.contains( "location" );
    const int      clearance = aCall.contains( "clearance" ) ? readInt( aCall, "clearance" ) : 0;
    int            actual = hasActual ? readInt( aCall, "actual" ) : 0;
    VECTOR2I       location = hasLocation ? readPoint( aCall, "location" ) : VECTOR2I();

    if( aPoint )
        guardCollidePoint( aArc, p, clearance, hasActual, hasLocation );
    else
        guardCollideSeg( aArc, seg, clearance, hasActual, hasLocation );

    const bool returned = aPoint ? aArc.Collide( p, clearance, hasActual ? &actual : nullptr,
                                                 hasLocation ? &location : nullptr )
                                 : aArc.Collide( seg, clearance, hasActual ? &actual : nullptr,
                                                 hasLocation ? &location : nullptr );

    return JSON{ { "returned", returned },
                 { "actual", hasActual ? JSON( actual ) : JSON( nullptr ) },
                 { "location", hasLocation ? point( location ) : JSON( nullptr ) } };
}


JSON nearestPoints( const SHAPE_ARC& aArc, const JSON& aCall, const std::string& aKind )
{
    VECTOR2I a, b;
    int64_t  dist;
    bool     returned;

    if( aKind == "circle" )
    {
        checkKeys( aCall, { "call", "center", "radius", "a", "b", "dist" } );
        const SHAPE_CIRCLE circle( readPoint( aCall, "center" ), readInt( aCall, "radius" ) );
        a = readPoint( aCall, "a" );
        b = readPoint( aCall, "b" );
        dist = readI64( aCall, "dist" );
        guardNearestPointsCircle( aArc, circle, a, b );
        returned = aArc.NearestPoints( circle, a, b, dist );
    }
    else if( aKind == "seg" )
    {
        checkKeys( aCall, { "call", "seg", "a", "b", "dist" } );
        const SEG seg = readSeg( aCall, "seg" );
        a = readPoint( aCall, "a" );
        b = readPoint( aCall, "b" );
        dist = readI64( aCall, "dist" );
        guardNearestPointsSeg( aArc, seg, a, b );
        returned = aArc.NearestPoints( seg, a, b, dist );
    }
    else
    {
        checkKeys( aCall, { "call", "arc", "a", "b", "dist" } );
        const std::unique_ptr<SHAPE_ARC> other = buildArcField( aCall, "arc" );
        a = readPoint( aCall, "a" );
        b = readPoint( aCall, "b" );
        dist = readI64( aCall, "dist" );
        guardNearestPointsArc( aArc, *other, a, b );
        returned = aArc.NearestPoints( *other, a, b, dist );
    }

    return JSON{ { "returned", returned }, { "a", point( a ) }, { "b", point( b ) }, { "dist", dist } };
}


JSON intersect( const SHAPE_ARC& aArc, const JSON& aCall, const std::string& aKind )
{
    std::vector<VECTOR2I> buffer;
    int                   count;

    if( aKind == "line" )
    {
        checkKeys( aCall, { "call", "seg", "prefill" } );
        const SEG seg = readSeg( aCall, "seg" );
        buffer = readPrefill( aCall );

        if( seg.A != seg.B && aArc.GetRadius() < HALF_INT_MAX )
        {
            const CIRCLE circ = arcCircle( aArc.GetCenter(), aArc.GetRadius() );
            guardIntersectLine( circ, seg );
            for( const VECTOR2I& pt : circ.IntersectLine( seg ) )
                guardSlice( aArc, pt );
        }

        count = aArc.IntersectLine( seg, &buffer );
    }
    else if( aKind == "circle" )
    {
        checkKeys( aCall, { "call", "center", "radius", "prefill" } );
        const CIRCLE circle( readPoint( aCall, "center" ), readInt( aCall, "radius" ) );
        buffer = readPrefill( aCall );

        if( aArc.GetRadius() < HALF_INT_MAX )
        {
            const CIRCLE thiscirc = arcCircle( aArc.GetCenter(), aArc.GetRadius() );
            guardIntersectCircle( thiscirc, circle );
            for( const VECTOR2I& pt : thiscirc.Intersect( circle ) )
                guardSlice( aArc, pt );
        }

        count = aArc.Intersect( circle, &buffer );
    }
    else
    {
        checkKeys( aCall, { "call", "arc", "prefill" } );
        const std::unique_ptr<SHAPE_ARC> other = buildArcField( aCall, "arc" );
        buffer = readPrefill( aCall );

        if( aArc.GetRadius() < HALF_INT_MAX && other->GetRadius() < HALF_INT_MAX )
        {
            const CIRCLE thiscirc = arcCircle( aArc.GetCenter(), aArc.GetRadius() );
            const CIRCLE othercirc = arcCircle( other->GetCenter(), other->GetRadius() );
            guardIntersectCircle( thiscirc, othercirc );
            for( const VECTOR2I& pt : thiscirc.Intersect( othercirc ) )
                if( guardedSlice( aArc, pt ) )
                    guardSlice( *other, pt );
        }

        count = aArc.Intersect( *other, &buffer );
    }

    return JSON{ { "count", count }, { "buffer", points( buffer ) } };
}


JSON applyCall( std::unique_ptr<SHAPE_ARC>& aArc, const JSON& aCall )
{
    SHAPE_ARC&        arc = *aArc;
    const std::string name = readText( aCall, "call" );
    const auto        plain = [&]() { checkKeys( aCall, { "call" } ); };

    if( name == "construct_start_end_angle" )
    {
        checkKeys( aCall, { "call", "start", "end", "angle", "width" } );
        const VECTOR2I  start = readPoint( aCall, "start" );
        const VECTOR2I  end = readPoint( aCall, "end" );
        const EDA_ANGLE angle( readBits( aCall, "angle" ), DEGREES_T );
        const double    width = readBits( aCall, "width" );

        toInt( width );
        const VECTOR2D center = CalcArcCenter( start, end, angle );

        // std::clamp of a NaN between two distinct bounds breaks its ordering requirement
        // ([alg.clamp]/2), and converting it is undefined.
        if( std::isnan( center.x ) || std::isnan( center.y ) )
            undefined();

        const VECTOR2I mid = guardRotate( start, VECTOR2I( center ), -angle / 2.0 );
        guardUpdateValues( start, mid, end );
        SHAPE_ARC& result = arc.ConstructFromStartEndAngle( start, end, angle, width );
        return JSON( &result == &arc );
    }
    if( name == "construct_start_end_center" )
    {
        checkKeys( aCall, { "call", "start", "end", "center", "clockwise", "width" } );
        const VECTOR2I start = readPoint( aCall, "start" );
        const VECTOR2I end = readPoint( aCall, "end" );
        const VECTOR2I center = readPoint( aCall, "center" );
        const bool     clockwise = readBool( aCall, "clockwise" );
        const double   width = readBits( aCall, "width" );

        EDA_ANGLE startAngle( subI( start, center ) );
        EDA_ANGLE endAngle( subI( end, center ) );
        startAngle.Normalize();
        endAngle.Normalize();
        EDA_ANGLE angle = endAngle - startAngle;
        angle = clockwise ? angle.Normalize() - ANGLE_360 : angle.Normalize();

        const VECTOR2I mid = guardRotate( start, center, -angle / 2.0 );
        guardUpdateValues( start, mid, end );
        SHAPE_ARC& result = arc.ConstructFromStartEndCenter( start, end, center, clockwise, width );
        return JSON( &result == &arc );
    }
    if( name == "is_effective_line" )
    {
        plain();
        guardedEffectiveLine( arc.GetP0(), arc.GetArcMid(), arc.GetP1() );
        return JSON( arc.IsEffectiveLine() );
    }
    if( name == "collide_seg" || name == "collide_point" )
        return collide( arc, aCall, name == "collide_point" );
    if( name == "intersect_line" )
        return intersect( arc, aCall, "line" );
    if( name == "intersect_circle" )
        return intersect( arc, aCall, "circle" );
    if( name == "intersect_arc" )
        return intersect( arc, aCall, "arc" );
    if( name == "bbox" )
    {
        // A missing clearance is the default 0.
        checkKeys( aCall, { "call" }, { "clearance" } );
        return boxJson( arc.BBox( aCall.contains( "clearance" ) ? readInt( aCall, "clearance" ) : 0 ) );
    }
    if( name == "nearest_point" )
    {
        checkKeys( aCall, { "call", "point" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const CIRCLE   fullCircle = arcCircle( arc.GetCenter(), arc.GetRadius() );
        const VECTOR2I nearestPt = guardNearOrFar( fullCircle, p, false );

        if( subI( nearestPt, arc.GetP0() ).SquaredEuclideanNorm() > 8
            && subI( nearestPt, arc.GetP1() ).SquaredEuclideanNorm() > 8 && !guardedSlice( arc, nearestPt ) )
        {
            subI( p, arc.GetP0() );
            subI( p, arc.GetP1() );
        }

        return point( arc.NearestPoint( p ) );
    }
    if( name == "nearest_points_circle" )
        return nearestPoints( arc, aCall, "circle" );
    if( name == "nearest_points_seg" )
        return nearestPoints( arc, aCall, "seg" );
    if( name == "nearest_points_arc" )
        return nearestPoints( arc, aCall, "arc" );
    if( name == "start_angle" )
        return plain(), bits( arc.GetStartAngle().AsDegrees() );
    if( name == "end_angle" )
        return plain(), bits( arc.GetEndAngle().AsDegrees() );
    if( name == "center" )
        return plain(), point( arc.GetCenter() );
    if( name == "radius" )
        return plain(), bits( arc.GetRadius() );
    if( name == "central_angle" )
    {
        plain();
        guardCentral( arc );
        return bits( arc.GetCentralAngle().AsDegrees() );
    }
    if( name == "length" )
    {
        plain();
        guardCentral( arc );
        if( arc.GetCentralAngle() == ANGLE_0 )
            subI( arc.GetP0(), arc.GetP1() );
        return bits( arc.GetLength() );
    }
    if( name == "convert_to_polyline" )
    {
        checkKeys( aCall, { "call" }, { "max_error", "actual" } );
        const int  maxError = aCall.contains( "max_error" ) ? readInt( aCall, "max_error" )
                                                            : SHAPE_ARC::DefaultAccuracyForPCB();
        const bool hasActual = aCall.contains( "actual" );
        int        actual = hasActual ? readInt( aCall, "actual" ) : 0;

        guardConvertToPolyline( arc, maxError );

        // Missing arguments are the defaults DefaultAccuracyForPCB() and nullptr.
        const SHAPE_LINE_CHAIN chain = arc.ConvertToPolyline( maxError, hasActual ? &actual : nullptr );
        std::vector<VECTOR2I> pts;
        for( int i = 0; i < chain.PointCount(); ++i )
            pts.push_back( chain.CPoint( i ) );
        return JSON{ { "points", points( pts ) },
                     { "closed", chain.IsClosed() },
                     { "width", chain.Width() },
                     { "actual", hasActual ? JSON( actual ) : JSON( nullptr ) } };
    }
    if( name == "move" )
    {
        checkKeys( aCall, { "call", "vector" } );
        const VECTOR2I v = readPoint( aCall, "vector" );
        guardUpdateValues( addI( arc.GetP0(), v ), addI( arc.GetArcMid(), v ), addI( arc.GetP1(), v ) );
        arc.Move( v );
        return nullptr;
    }
    if( name == "rotate" )
    {
        checkKeys( aCall, { "call", "angle" }, { "center" } );
        const EDA_ANGLE angle( readBits( aCall, "angle" ), DEGREES_T );
        const VECTOR2I  center = aCall.contains( "center" ) ? readPoint( aCall, "center" ) : VECTOR2I( 0, 0 );
        const VECTOR2I  start = guardRotate( arc.GetP0(), center, angle );
        const VECTOR2I  end = guardRotate( arc.GetP1(), center, angle );
        const VECTOR2I  mid = guardRotate( arc.GetArcMid(), center, angle );
        guardUpdateValues( start, mid, end );
        // A missing centre is SHAPE::Rotate's default { 0, 0 }.
        arc.Rotate( angle, center );
        return nullptr;
    }
    if( name == "mirror" )
    {
        checkKeys( aCall, { "call", "vector", "direction" } );
        const VECTOR2I    v = readPoint( aCall, "vector" );
        const std::string direction = readText( aCall, "direction" );

        if( direction != "left_right" && direction != "top_bottom" )
            throw std::invalid_argument( "unknown direction" );

        const bool leftRight = direction == "left_right";
        const auto reflect = [&]( int aC, int aV )
        {
            if( aC == INT_MIN )
                undefined();
            return I( int64_t( -aC ) + I( int64_t( 2 ) * aV ) );
        };

        VECTOR2I start = arc.GetP0(), mid = arc.GetArcMid(), end = arc.GetP1();

        if( leftRight )
        {
            start.x = reflect( start.x, v.x );
            end.x = reflect( end.x, v.x );
            mid.x = reflect( mid.x, v.x );
        }
        else
        {
            start.y = reflect( start.y, v.y );
            end.y = reflect( end.y, v.y );
            mid.y = reflect( mid.y, v.y );
        }

        guardUpdateValues( start, mid, end );
        arc.Mirror( v, leftRight ? FLIP_DIRECTION::LEFT_RIGHT : FLIP_DIRECTION::TOP_BOTTOM );
        return nullptr;
    }
    if( name == "mirror_seg" )
    {
        checkKeys( aCall, { "call", "seg" } );
        const SEG axis = readSeg( aCall, "seg" );
        guardReflectOrProject( axis, arc.GetP0(), true );
        guardReflectOrProject( axis, arc.GetP1(), true );
        guardReflectOrProject( axis, arc.GetArcMid(), true );
        guardUpdateValues( axis.ReflectPoint( arc.GetP0() ), axis.ReflectPoint( arc.GetArcMid() ),
                           axis.ReflectPoint( arc.GetP1() ) );
        arc.Mirror( axis );
        return nullptr;
    }
    if( name == "reverse" )
    {
        plain();
        arc.Reverse();
        return nullptr;
    }
    if( name == "reversed" )
    {
        plain();
        guardUpdateValues( arc.GetP1(), arc.GetArcMid(), arc.GetP0() );
        return state( arc.Reversed() );
    }
    if( name == "slice_contains_point" )
    {
        checkKeys( aCall, { "call", "point" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        guardSlice( arc, p );
        return JSON( slice( arc, p ) );
    }
    if( name == "stream" )
    {
        plain();
        std::ostringstream s;
        s << arc;
        return s.str();
    }
    if( name == "clone" )
    {
        plain();
        // SHAPE_ARC::Clone (shape_arc.h) is new SHAPE_ARC( *this ), the out-of-line copy.
        const std::unique_ptr<SHAPE> copy( arc.Clone() );
        return state( static_cast<const SHAPE_ARC&>( *copy ) );
    }
    throw std::invalid_argument( "unknown call" );
}


JSON run( const JSON& aInput )
{
    checkKeys( aInput, { "arc", "calls" } );

    if( !aInput.at( "arc" ).is_object() || !aInput.at( "calls" ).is_array() || aInput.at( "calls" ).size() > 64 )
        throw std::invalid_argument( "expected arc object and calls array" );

    JSON                       assertions = JSON::array();
    ASSERTION_SCOPE            scope( assertions );
    std::unique_ptr<SHAPE_ARC> arc = buildArc( aInput.at( "arc" ) );
    JSON                       replies = JSON::array();

    for( const JSON& call : aInput.at( "calls" ) )
    {
        if( !call.is_object() )
            throw std::invalid_argument( "expected object" );
        replies.push_back( applyCall( arc, call ) );
    }

    return JSON{ { "replies", replies }, { "state", state( *arc ) }, { "assertions", assertions } };
}
} // namespace


namespace oracle
{
void RegisterShapeArcSource( REGISTRY& aRegistry )
{
    aRegistry.Add( SHAPE_ARC_UNIT, "geometry/shape_arc.cpp", run );
}
} // namespace oracle
