// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned SHAPE_LINE_CHAIN and SHAPE_LINE_CHAIN_BASE out-of-line members of
// libs/kimath/src/geometry/shape_line_chain.cpp lines 1 to 2027 (unit
// libs.kimath.src.geometry.shape_line_chain.application.ui.p001), called in the kimath archive.
//
// The adapter decodes 32-bit points and 64-bit indices, builds up to four line chains by setting
// their private members (points, shape indices, arcs built by the genuine three-point SHAPE_ARC
// constructor, the closed flag and the width; through explicit template instantiation of member
// pointers, never by changing the header), applies a list of calls and encodes every observable
// value exactly; it never computes a reply itself. A call is one p001 body on a chain (the
// protected convertArc, splitArc, amendArc, fixIndicesRotation, mergeFirstLastPointIfNeeded and
// convertToClipper2 through member function pointers), one of its constructors into a chain slot,
// one of the static ClosestPoints / ClosestSegments on point lists, or a SHAPE_LINE_CHAIN_BASE
// body (Collide, SquaredDistance) on a free-standing SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI.
// The SHAPE_LINE_CHAIN_BASE bodies are reached on a chain by a qualified call.
//
// Before each call a guard walks the pinned evaluation on a copy and refuses the request as
// "undefined shape_line_chain operation" when it would reach undefined behaviour: signed int or
// int64_t overflow, an index outside m_points, m_shapes or m_arcs, an insertion or erasure
// position outside a vector, a floating-to-integer conversion out of range, the iteration past
// m_shapes.rend() of Insert( size_t, const SHAPE_ARC&, int ) for a vertex other than 0, an odd
// int vector in the int constructor, and the reads of shape_arc_guard.h's SEG, CIRCLE and
// SHAPE_ARC callees. Each step of the walk is checked against the state it reads and is then
// performed on the copy by the genuine member (or by the same vector operation), so later steps
// see exactly the state the real call sees. The real call runs only after its walk passed. The
// assert()s are empty: the reference build defines NDEBUG.
//
// A failed wxCHECK or wxASSERT of this file calls wxOnAssert when a handler is installed; the
// process's default handler prints and returns, and the body continues with the fallback. The
// replies do not record those calls: the Rust production host defers there, so such a case is a
// deferral of the canonical comparison.
//
// Harness limits, not claims about the reference: Append( const SHAPE_LINE_CHAIN& ) of a chain to
// itself (a vector's own range inserted into it, which the Rust borrows cannot express) is refused
// as "aliased chains"; an Intersect chain box whose right or bottom edge is not an int is refused
// as "outside the verified domain".
//
// KiROUND overflow logs of util.cpp are recorded by kimath_log.h (Logged); the guards' walks pause
// it, so a reply reports only the real evaluation's calls.
#include "registry.h"
#include "kimath_log.h"
#define SHAPE_ARC_GUARD_REFUSAL "undefined shape_line_chain operation"
#include "shape_arc_guard.h"
#include <clipper2/clipper.h>
#include <geometry/seg.h>
#include <geometry/shape.h>
#include <geometry/shape_arc.h>
#include <geometry/shape_line_chain.h>
#include <geometry/shape_poly_set.h>
#include <math/box2.h>
#include <math/box2_minmax.h>
#include <math/util.h>
#include <algorithm>
#include <bit>
#include <climits>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <memory>
#include <optional>
#include <set>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

int getArcPolygonizationMaxError();

namespace
{
using oracle::JSON;
using namespace shape_arc_guard;
using SLC = SHAPE_LINE_CHAIN;
constexpr const char* P001_UNIT = "libs.kimath.src.geometry.shape_line_chain.application.ui.p001";
constexpr size_t      CHAINS = 4;
constexpr size_t      POINTS = 64;
constexpr size_t      ARCS = 4;
constexpr size_t      CALLS = 32;
constexpr size_t      VALUES = 128;
constexpr size_t      INTERSECTIONS = 16;
using SHAPES = std::vector<std::pair<ssize_t, ssize_t>>;
using TPOLY = SHAPE_POLY_SET::TRIANGULATED_POLYGON;
using TRI = SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI;
using INTERSECTION = SHAPE_LINE_CHAIN::INTERSECTION;


[[noreturn]] void outside()
{
    throw std::invalid_argument( "outside the verified domain" );
}


// ---------------------------------------------------------------------------------------------
// Private members, through explicit template instantiation of member pointers.

template <typename TAG, typename TAG::TYPE MEMBER>
struct MEMBER_ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};

#define P001_MEMBER( NAME, CLASS, TYPE_, MEMBER )                                                  \
    struct NAME                                                                                    \
    {                                                                                              \
        using TYPE = TYPE_ CLASS::*;                                                               \
        friend TYPE Get( NAME );                                                                   \
    };                                                                                             \
    template struct MEMBER_ACCESS<NAME, &CLASS::MEMBER>

P001_MEMBER( POINTS_TAG, SLC, std::vector<VECTOR2I>, m_points );
P001_MEMBER( SHAPES_TAG, SLC, SHAPES, m_shapes );
P001_MEMBER( ARCS_TAG, SLC, std::vector<SHAPE_ARC>, m_arcs );
P001_MEMBER( CLOSED_TAG, SLC, bool, m_closed );
P001_MEMBER( WIDTH_TAG, SLC, int, m_width );
P001_MEMBER( BBOX_TAG, SLC, BOX2I, m_bbox );

#define P001_METHOD( NAME, SIGNATURE, MEMBER )                                                     \
    struct NAME                                                                                    \
    {                                                                                              \
        using TYPE = SIGNATURE;                                                                    \
        friend TYPE Get( NAME );                                                                   \
    };                                                                                             \
    template struct MEMBER_ACCESS<NAME, &SLC::MEMBER>

P001_METHOD( CONVERT_ARC_TAG, void ( SLC::* )( ssize_t ), convertArc );
P001_METHOD( SPLIT_ARC_TAG, void ( SLC::* )( ssize_t, bool ), splitArc );
P001_METHOD( AMEND_ARC_TAG, void ( SLC::* )( size_t, const VECTOR2I&, const VECTOR2I& ), amendArc );
P001_METHOD( FIX_TAG, void ( SLC::* )(), fixIndicesRotation );
P001_METHOD( MERGE_TAG, void ( SLC::* )(), mergeFirstLastPointIfNeeded );
P001_METHOD( TO_CLIPPER_TAG,
             Clipper2Lib::Path64 ( SLC::* )( bool, std::vector<CLIPPER_Z_VALUE>&,
                                             std::vector<SHAPE_ARC>& ) const,
             convertToClipper2 );

// The private static SHAPES_ARE_PT (shape_line_chain.cpp:43).
struct ARE_PT_TAG
{
    using TYPE = const std::pair<ssize_t, ssize_t>*;
    friend TYPE Get( ARE_PT_TAG );
};
template struct MEMBER_ACCESS<ARE_PT_TAG, &SLC::SHAPES_ARE_PT>;

const std::pair<ssize_t, ssize_t>& arePt()
{
    return *Get( ARE_PT_TAG() );
}


std::vector<VECTOR2I>& P( SLC& aChain )
{
    return aChain.*Get( POINTS_TAG() );
}


const std::vector<VECTOR2I>& P( const SLC& aChain )
{
    return aChain.*Get( POINTS_TAG() );
}


SHAPES& S( SLC& aChain )
{
    return aChain.*Get( SHAPES_TAG() );
}


const SHAPES& S( const SLC& aChain )
{
    return aChain.*Get( SHAPES_TAG() );
}


std::vector<SHAPE_ARC>& A( SLC& aChain )
{
    return aChain.*Get( ARCS_TAG() );
}


const std::vector<SHAPE_ARC>& A( const SLC& aChain )
{
    return aChain.*Get( ARCS_TAG() );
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


bool readBool( const JSON& aInput, const char* aName, bool aDefault )
{
    if( !aInput.contains( aName ) )
        return aDefault;
    if( !aInput.at( aName ).is_boolean() )
        throw std::invalid_argument( std::string( "expected bool: " ) + aName );
    return aInput.at( aName ).get<bool>();
}


int64_t readI64( const JSON& aValue )
{
    if( !aValue.is_number_integer()
        || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > uint64_t( INT64_MAX ) ) )
        throw std::invalid_argument( "integer out of range" );
    return aValue.get<int64_t>();
}


int readInt( const JSON& aValue )
{
    const int64_t v = readI64( aValue );
    if( v < INT_MIN || v > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return int( v );
}


const JSON& field( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return aInput.at( aName );
}


int readInt( const JSON& aInput, const char* aName, std::optional<int> aDefault = std::nullopt )
{
    if( !aInput.contains( aName ) )
    {
        if( aDefault )
            return *aDefault;
        throw std::invalid_argument( "unexpected or missing field" );
    }
    return readInt( aInput.at( aName ) );
}


int64_t readI64( const JSON& aInput, const char* aName )
{
    return readI64( field( aInput, aName ) );
}


uint64_t readU64( const JSON& aInput, const char* aName )
{
    const JSON& v = field( aInput, aName );
    if( !v.is_number_unsigned() )
        throw std::invalid_argument( "integer out of range" );
    return v.get<uint64_t>();
}


size_t readSlot( const JSON& aInput, const char* aName, size_t aCount )
{
    const int64_t s = readInt( aInput, aName );
    if( s < 0 || size_t( s ) >= aCount )
        throw std::invalid_argument( "invalid slot" );
    return size_t( s );
}


VECTOR2I readPoint( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2I( readInt( aValue[0] ), readInt( aValue[1] ) );
}


VECTOR2I readPoint( const JSON& aInput, const char* aName )
{
    return readPoint( field( aInput, aName ) );
}


const JSON& readArray( const JSON& aInput, const char* aName, size_t aLimit )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_array()
        || aInput.at( aName ).size() > aLimit )
        throw std::invalid_argument( std::string( "expected array: " ) + aName );
    return aInput.at( aName );
}


std::vector<VECTOR2I> readPoints( const JSON& aInput, const char* aName )
{
    std::vector<VECTOR2I> points;
    for( const JSON& p : readArray( aInput, aName, POINTS ) )
        points.push_back( readPoint( p ) );
    return points;
}


SEG readSeg( const JSON& aInput, const char* aName )
{
    const JSON& s = field( aInput, aName );
    if( !s.is_array() || s.size() != 2 )
        throw std::invalid_argument( "expected segment" );
    return SEG( readPoint( s[0] ), readPoint( s[1] ) );
}


double readBits( const JSON& aInput, const char* aName )
{
    const std::string text = readText( aInput, aName );
    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( std::string( "expected bits: " ) + aName );
    return std::bit_cast<double>( uint64_t( std::stoull( text, nullptr, 16 ) ) );
}


std::pair<ssize_t, ssize_t> readPair( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected shape pair" );
    return { readI64( aValue[0] ), readI64( aValue[1] ) };
}


SHAPE_ARC readArc( const JSON& aSpec )
{
    checkKeys( aSpec, { "start", "mid", "end", "width" } );
    const VECTOR2I start = readPoint( aSpec, "start" );
    const VECTOR2I mid = readPoint( aSpec, "mid" );
    const VECTOR2I end = readPoint( aSpec, "end" );
    const int      width = readInt( aSpec, "width" );
    guardUpdateValues( start, mid, end );
    return SHAPE_ARC( start, mid, end, width );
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


JSON arcJson( const SHAPE_ARC& aArc )
{
    return JSON{ { "start", point( aArc.GetP0() ) },
                 { "mid", point( aArc.GetArcMid() ) },
                 { "end", point( aArc.GetP1() ) },
                 { "width", aArc.GetWidth() } };
}


JSON chainState( const SLC& aChain )
{
    JSON shapes = JSON::array();
    for( const auto& [first, second] : aChain.CShapes() )
        shapes.push_back( JSON::array( { first, second } ) );
    JSON arcs = JSON::array();
    for( const SHAPE_ARC& arc : aChain.CArcs() )
        arcs.push_back( arcJson( arc ) );
    return JSON{ { "points", points( aChain.CPoints() ) },
                 { "shapes", shapes },
                 { "arcs", arcs },
                 { "closed", aChain.IsClosed() },
                 { "width", aChain.Width() },
                 { "cached_bbox", boxJson( *aChain.GetCachedBBox() ) } };
}


JSON segJson( const SEG& aSeg )
{
    return JSON{ { "a", point( aSeg.A ) }, { "b", point( aSeg.B ) }, { "index", aSeg.Index() } };
}


JSON intersectionJson( const INTERSECTION& aValue )
{
    return JSON{ { "p", point( aValue.p ) },
                 { "index_our", aValue.index_our },
                 { "index_their", aValue.index_their },
                 { "is_corner_our", aValue.is_corner_our },
                 { "is_corner_their", aValue.is_corner_their },
                 { "valid", aValue.valid } };
}


std::vector<INTERSECTION> readIntersections( const JSON& aCall )
{
    std::vector<INTERSECTION> ip;
    if( !aCall.contains( "ip" ) )
        return ip;
    for( const JSON& v : readArray( aCall, "ip", INTERSECTIONS ) )
    {
        checkKeys( v, { "p", "index_our", "index_their", "is_corner_our", "is_corner_their",
                        "valid" } );
        INTERSECTION is;
        is.p = readPoint( v, "p" );
        is.index_our = readInt( v, "index_our" );
        is.index_their = readInt( v, "index_their" );
        is.is_corner_our = readBool( v, "is_corner_our", false );
        is.is_corner_their = readBool( v, "is_corner_their", false );
        is.valid = readBool( v, "valid", false );
        ip.push_back( is );
    }
    return ip;
}


JSON intersectionsJson( const std::vector<INTERSECTION>& aIp )
{
    JSON out = JSON::array();
    for( const INTERSECTION& is : aIp )
        out.push_back( intersectionJson( is ) );
    return out;
}


// ---------------------------------------------------------------------------------------------
// Index guards. IsSharedPt, IsPtOnArc and IsArcSegment check their own bounds.

void shapeAt( const SLC& aChain, size_t aIndex )
{
    if( aIndex >= S( aChain ).size() )
        undefined();
}


void pointAt( const SLC& aChain, size_t aIndex )
{
    if( aIndex >= P( aChain ).size() )
        undefined();
}


void arcAt( const SLC& aChain, size_t aIndex )
{
    if( aIndex >= A( aChain ).size() )
        undefined();
}


// ArcIndex( aIndex ): m_shapes[aIndex] unless the point is shared (then it is inside).
ssize_t gArcIndex( const SLC& aChain, size_t aIndex )
{
    if( !aChain.IsSharedPt( aIndex ) )
        shapeAt( aChain, aIndex );
    return aChain.ArcIndex( aIndex );
}


// Arc( ArcIndex( aIndex ) ): the ssize_t index converts to size_t.
void guardArcOf( const SLC& aChain, size_t aIndex )
{
    arcAt( aChain, size_t( gArcIndex( aChain, aIndex ) ) );
}


bool gIsArcStart( const SLC& aChain, size_t aIndex )
{
    if( aChain.IsArcSegment( aIndex ) && !aChain.IsSharedPt( aIndex ) )
    {
        guardArcOf( aChain, aIndex );
        pointAt( aChain, aIndex );
    }
    return aChain.IsArcStart( aIndex );
}


bool gIsArcEnd( const SLC& aChain, size_t aIndex )
{
    const size_t n = P( aChain ).size();
    size_t       prevIndex = aIndex - 1;

    if( aIndex == 0 )
        prevIndex = n - 1;
    else if( aIndex > n - 1 )
        return aChain.IsArcEnd( aIndex );

    if( aChain.IsArcSegment( prevIndex ) && !aChain.IsSharedPt( aIndex ) )
    {
        guardArcOf( aChain, aIndex );
        pointAt( aChain, aIndex );
    }
    return aChain.IsArcEnd( aIndex );
}


// ---------------------------------------------------------------------------------------------
// SEG and SHAPE_ARC callee guards.

// SEG::NearestPoint( const SEG& ) and SEG::NearestPoints (seg.cpp).
void gSegNearestPoints( const SEG& aThis, const SEG& aSeg )
{
    guardIntersects( aThis, aSeg, false, false, true );
    if( aThis.Intersect( aSeg ) )
        return;
    guardNearestPoint( aSeg, aThis.A );
    guardNearestPoint( aSeg, aThis.B );
    guardNearestPoint( aThis, aSeg.A );
    guardNearestPoint( aThis, aSeg.B );
    subI( aSeg.NearestPoint( aThis.A ), aThis.A );
    subI( aSeg.NearestPoint( aThis.B ), aThis.B );
    subI( aThis.NearestPoint( aSeg.A ), aSeg.A );
    subI( aThis.NearestPoint( aSeg.B ), aSeg.B );
}


// SEG::SquaredDistance( const SEG& ) (seg.cpp).
void gSegSquaredDistance( const SEG& aThis, const SEG& aSeg )
{
    if( aThis.A == aThis.B )
    {
        guardSquaredDistance( aSeg, aThis.A );
        return;
    }

    if( aSeg.A == aSeg.B )
    {
        guardSquaredDistance( aThis, aSeg.A );
        return;
    }

    guardIntersects( aThis, aSeg, false, false, false );
    if( aThis.Intersects( aSeg ) )
        return;

    guardNearestPoint( aSeg, aThis.A );
    guardNearestPoint( aSeg, aThis.B );
    guardNearestPoint( aThis, aSeg.A );
    guardNearestPoint( aThis, aSeg.B );
    subI( aSeg.NearestPoint( aThis.A ), aThis.A );
    subI( aSeg.NearestPoint( aThis.B ), aThis.B );
    subI( aThis.NearestPoint( aSeg.A ), aSeg.A );
    subI( aThis.NearestPoint( aSeg.B ), aSeg.B );
}


// SEG::Collinear (seg.h): CanonicalCoefs, then std::abs of each endpoint's int64_t value.
void gSegCollinear( const SEG& aThis, const SEG& aSeg )
{
    const int64_t qa = int64_t( aThis.A.y ) - aThis.B.y;
    const int64_t qb = int64_t( aThis.B.x ) - aThis.A.x;
    const int64_t qc =
            L( __int128( L( __int128( -qa ) * aThis.A.x ) ) - L( __int128( qb ) * aThis.A.y ) );

    for( const VECTOR2I& p : { aSeg.A, aSeg.B } )
    {
        const int64_t x = L( __int128( p.x ) * qa );
        const int64_t y = L( __int128( p.y ) * qb );
        if( L( __int128( L( __int128( x ) + y ) ) + qc ) == INT64_MIN )
            undefined();
    }
}


// SEG::Contains( aP ) = SquaredDistance( aP ) <= 3.
bool gContains( const SEG& aSeg, const VECTOR2I& aP )
{
    guardSquaredDistance( aSeg, aP );
    return aSeg.Contains( aP );
}


// SHAPE_ARC::IsClockwise: !IsCCW(), the int64_t cross product of the chords.
void gIsClockwise( const SHAPE_ARC& aArc )
{
    guardCCW( aArc.GetP0(), aArc.GetArcMid(), aArc.GetP1() );
}


// SHAPE_ARC::ConstructFromStartEndCenter( aStart, aEnd, aCenter, aClockwise ).
void gConstructSEC( const VECTOR2I& aStart, const VECTOR2I& aEnd, const VECTOR2I& aCenter,
                    bool aClockwise )
{
    EDA_ANGLE startAngle( subI( aStart, aCenter ) );
    EDA_ANGLE endAngle( subI( aEnd, aCenter ) );
    startAngle.Normalize();
    endAngle.Normalize();
    EDA_ANGLE angle = endAngle - startAngle;
    angle = aClockwise ? angle.Normalize() - ANGLE_360 : angle.Normalize();

    const VECTOR2I mid = guardRotate( aStart, aCenter, -angle / 2.0 );
    guardUpdateValues( aStart, mid, aEnd );
}


// SHAPE_ARC::GetLength.
void gArcLength( const SHAPE_ARC& aArc )
{
    guardCentral( aArc );
    if( aArc.GetCentralAngle() == ANGLE_0 )
        subI( aArc.GetP0(), aArc.GetP1() );
}


// The guard of a SHAPE_ARC whose three points become the given ones (update_values).
void gArcPoints( const VECTOR2I& aStart, const VECTOR2I& aMid, const VECTOR2I& aEnd )
{
    guardUpdateValues( aStart, aMid, aEnd );
}


// ---------------------------------------------------------------------------------------------
// PointInside walks (the SHAPE_LINE_CHAIN override and the base body take the same steps).

bool gRay( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt )
{
    const int pointCount = static_cast<int>( aBase.GetPointCount() );
    bool      inside = false;

    for( int i = 0; i < pointCount; )
    {
        const VECTOR2I p1 = aBase.GetPoint( i++ );
        const VECTOR2I p2 = aBase.GetPoint( i == pointCount ? 0 : i );
        const VECTOR2I diff = subI( p2, p1 );

        if( diff.y == 0 )
            continue;

        const int d = rescale( diff.x, I( int64_t( aPt.y ) - p1.y ), diff.y );

        if( ( p1.y >= aPt.y ) != ( p2.y >= aPt.y ) && I( int64_t( aPt.x ) - p1.x ) < d )
            inside = !inside;
    }

    return inside;
}


// EdgeContainingPoint: aAccuracy + 1, the one-point distance, then the segment loop.
void gEdgeContainingPoint( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt, int aAccuracy )
{
    const int64_t threshold = I( int64_t( aAccuracy ) + 1 );
    const size_t  pointCount = aBase.GetPointCount();

    if( pointCount == 0 )
        return;

    if( pointCount == 1 )
    {
        guardSquaredDistanceV( aBase.GetPoint( 0 ), aPt );
        return;
    }

    for( size_t i = 0; i < aBase.GetSegmentCount(); i++ )
    {
        const SEG s = aBase.GetSegment( i );
        if( s.A == aPt || s.B == aPt )
            return;
        guardSquaredDistance( s, aPt );
        if( s.SquaredDistance( aPt ) <= threshold * threshold )
            return;
    }
}


void gPointInside( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt, int aAccuracy,
                   bool aUseBBoxCache )
{
    if( aUseBBoxCache && aBase.GetCachedBBox() && !aBase.GetCachedBBox()->Contains( aPt ) )
        return;
    if( !aBase.IsClosed() || aBase.GetPointCount() < 3 )
        return;
    if( gRay( aBase, aPt ) || aAccuracy <= 1 )
        return;
    gEdgeContainingPoint( aBase, aPt, aAccuracy );
}


// ---------------------------------------------------------------------------------------------
// Walks of the p001 bodies. Each leaves the chain exactly as the genuine body would.

void gFixIndicesRotation( SLC& c )
{
    if( S( c ).size() != P( c ).size() )
        return; // wxCHECK

    if( S( c ).size() <= 1 )
        return;

    size_t rotations = 0;

    while( gArcIndex( c, 0 ) != -1 && !gIsArcStart( c, 0 ) )
    {
        std::rotate( P( c ).rbegin(), P( c ).rbegin() + 1, P( c ).rend() );
        std::rotate( S( c ).rbegin(), S( c ).rbegin() + 1, S( c ).rend() );

        if( rotations++ > S( c ).size() )
            return;
    }
}


void gMerge( SLC& c )
{
    if( c.IsClosed() )
    {
        if( P( c ).size() > 1 && P( c ).front() == P( c ).back() )
        {
            const size_t last = S( c ).size() - 1;

            if( gArcIndex( c, last ) != -1 )
            {
                S( c ).front().second = S( c ).front().first;
                S( c ).front().first = gArcIndex( c, last );
            }

            P( c ).pop_back();
            S( c ).pop_back();

            gFixIndicesRotation( c );
        }
    }
    else if( P( c ).size() > 1 && c.IsSharedPt( 0 ) )
    {
        P( c ).push_back( P( c ).front() );
        S( c ).push_back( { S( c ).front().first, -1 } );
        S( c ).front().first = S( c ).front().second;
        S( c ).front().second = -1;
    }
}


void gSetClosed( SLC& c, bool aClosed )
{
    c.*Get( CLOSED_TAG() ) = aClosed;
    gMerge( c );
}


void gConvertArc( SLC& c, ssize_t aIndex )
{
    ssize_t index = aIndex;
    if( index < 0 )
        index = ssize_t( size_t( index ) + A( c ).size() );

    if( index < ssize_t( A( c ).size() ) && index < 0 )
        undefined(); // erase( begin() + index )

    ( c.*Get( CONVERT_ARC_TAG() ) )( aIndex );
}


void gAmendArc( SLC& c, size_t aIndex, const VECTOR2I& aStart, const VECTOR2I& aEnd )
{
    if( aIndex < A( c ).size() )
    {
        const SHAPE_ARC& arc = A( c )[aIndex];
        gIsClockwise( arc );
        gConstructSEC( aStart, aEnd, arc.GetCenter(), arc.IsClockwise() );
    }

    ( c.*Get( AMEND_ARC_TAG() ) )( aIndex, aStart, aEnd );
}


void checkSplitArc( const SLC& c, ssize_t aIndex, bool aCoincident )
{
    ssize_t idx = aIndex;
    if( idx < 0 )
        idx = ssize_t( size_t( idx ) + S( c ).size() );

    const size_t u = size_t( idx );

    if( !c.IsSharedPt( u ) && gIsArcStart( c, u ) )
        return;

    if( !c.IsPtOnArc( u ) )
        return;

    if( idx >= ssize_t( S( c ).size() ) )
        return; // wxCHECK

    if( c.IsSharedPt( u ) || gIsArcEnd( c, u ) )
    {
        if( aCoincident || idx == 0 )
            return;

        const ssize_t first = S( c )[idx].first;
        arcAt( c, size_t( first ) );
        pointAt( c, size_t( idx - 1 ) );

        const SHAPE_ARC& arc = A( c )[first];
        gIsClockwise( arc );
        gConstructSEC( arc.GetP0(), P( c )[idx - 1], arc.GetCenter(), arc.IsClockwise() );
        return;
    }

    const ssize_t cur = gArcIndex( c, u );
    arcAt( c, size_t( cur ) );
    const SHAPE_ARC& arc = A( c )[cur];

    pointAt( c, size_t( aCoincident ? idx : idx - 1 ) );
    const VECTOR2I arc1End = aCoincident ? P( c )[idx] : P( c )[idx - 1];
    pointAt( c, size_t( idx ) );
    const VECTOR2I arc2Start = P( c )[idx];

    gIsClockwise( arc );
    gConstructSEC( arc.GetP0(), arc1End, arc.GetCenter(), arc.IsClockwise() );
    gConstructSEC( arc2Start, arc.GetP1(), arc.GetCenter(), arc.IsClockwise() );

    if( !aCoincident && gArcIndex( c, size_t( idx - 1 ) ) != cur )
        return;

    const ssize_t from = aCoincident ? idx + 1 : idx;

    for( int i = int( from ); i < c.PointCount(); i++ )
    {
        shapeAt( c, size_t( i ) );
        for( ssize_t v : { S( c )[i].first, S( c )[i].second } )
            if( v != -1 && v == INT64_MAX )
                undefined();
    }
}


void gSplitArc( SLC& c, ssize_t aIndex, bool aCoincident )
{
    checkSplitArc( c, aIndex, aCoincident );
    ( c.*Get( SPLIT_ARC_TAG() ) )( aIndex, aCoincident );
}


void gRemove( SLC& c, int aStart, int aEnd )
{
    if( S( c ).size() != P( c ).size() )
        return; // wxCHECK

    const bool closedState = c.IsClosed();
    gSetClosed( c, false );

    int start = aStart;
    int end = aEnd;

    if( end < 0 )
        end += c.PointCount();

    if( start < 0 )
        start += c.PointCount();

    if( start >= c.PointCount() || end >= c.PointCount() || start > end )
    {
        gSetClosed( c, closedState );
        return;
    }

    if( !gIsArcStart( c, size_t( start ) ) && c.IsPtOnArc( size_t( start ) ) )
        gSplitArc( c, start, false );

    if( c.IsSharedPt( size_t( start ) ) )
        start += 1;

    if( !gIsArcEnd( c, size_t( end ) ) && c.IsPtOnArc( size_t( end ) ) && end < c.PointCount() - 1 )
        gSplitArc( c, end + 1, true );

    if( c.IsSharedPt( size_t( end ) ) )
        end -= 1;

    if( start > end )
    {
        gSetClosed( c, closedState );
        return;
    }

    std::set<size_t> extra;

    for( int i = start; i <= end; i++ )
    {
        if( c.IsSharedPt( size_t( i ) ) )
        {
            if( i == start )
            {
                if( S( c )[i].second != -1 )
                    extra.insert( S( c )[i].second );
            }
            else if( i == end )
            {
                if( S( c )[i].first != -1 )
                    extra.insert( S( c )[i].first );
            }
        }
        else
        {
            shapeAt( c, size_t( i ) );
            for( ssize_t v : { S( c )[i].first, S( c )[i].second } )
                if( v != -1 )
                    extra.insert( v );
        }
    }

    for( size_t arc : extra )
        gConvertArc( c, ssize_t( arc ) );

    for( size_t size : { S( c ).size(), P( c ).size() } )
        if( start < 0 || int64_t( end ) + 1 > int64_t( size ) )
            undefined();

    S( c ).erase( S( c ).begin() + start, S( c ).begin() + end + 1 );
    P( c ).erase( P( c ).begin() + start, P( c ).begin() + end + 1 );

    gSetClosed( c, closedState );
}


void gInsertPoint( SLC& c, size_t aVertex, const VECTOR2I& aP )
{
    if( aVertex == P( c ).size() )
    {
        c.Append( aP );
        return;
    }

    if( aVertex >= P( c ).size() )
        return; // wxCHECK

    if( aVertex > 0 && c.IsPtOnArc( aVertex ) )
        gSplitArc( c, ssize_t( aVertex ), false );

    if( aVertex > S( c ).size() )
        undefined();

    P( c ).insert( P( c ).begin() + aVertex, aP );
    S( c ).insert( S( c ).begin() + aVertex, arePt() );
}


void gAppendChain( SLC& c, const SLC& aOther )
{
    if( aOther.PointCount() == 0 )
        return;

    const size_t numArcs = A( c ).size();
    A( c ).insert( A( c ).end(), A( aOther ).begin(), A( aOther ).end() );

    const auto fix = [&]( std::pair<ssize_t, ssize_t> aPair )
    {
        for( ssize_t* v : { &aPair.first, &aPair.second } )
            if( *v != -1 )
                *v = ssize_t( size_t( *v ) + numArcs );
        return aPair;
    };

    if( c.PointCount() == 0 || aOther.CPoint( 0 ) != c.CLastPoint() )
    {
        if( S( aOther ).empty() )
            undefined();
        const VECTOR2I p = aOther.CPoint( 0 );
        P( c ).push_back( p );
        S( c ).push_back( fix( S( aOther )[0] ) );
        ( c.*Get( BBOX_TAG() ) ).Merge( p );
    }
    else if( aOther.IsArcSegment( 0 ) )
    {
        if( S( c ).empty() )
            undefined();
        const ssize_t first = ssize_t( size_t( S( aOther )[0].first ) + numArcs );
        if( S( c ).back() == arePt() )
            S( c ).back().first = first;
        else
            S( c ).back().second = first;
    }

    for( int i = 1; i < aOther.PointCount(); i++ )
    {
        const VECTOR2I p = aOther.CPoint( i );
        P( c ).push_back( p );

        if( gArcIndex( aOther, size_t( i ) ) != -1 )
            S( c ).push_back( fix( S( aOther )[i] ) );
        else
            S( c ).push_back( arePt() );

        ( c.*Get( BBOX_TAG() ) ).Merge( p );
    }

    gMerge( c );
}


void gAppendArc( SLC& c, const SHAPE_ARC& aArc, int aMaxError )
{
    guardConvertToPolyline( aArc, aMaxError );
    SLC chain = aArc.ConvertToPolyline( aMaxError );

    if( chain.PointCount() > 2 )
    {
        A( chain ).push_back( aArc );
        A( chain ).back().SetWidth( 0 );

        for( auto& sh : S( chain ) )
            sh.first = 0;
    }

    gAppendChain( c, chain );
}


void gInsertArc( SLC& c, size_t aVertex, const SHAPE_ARC& aArc, int aMaxError )
{
    if( aVertex >= P( c ).size() )
        return; // wxCHECK

    if( aVertex > 0 && c.IsPtOnArc( aVertex ) )
        gSplitArc( c, ssize_t( aVertex ), false );

    // The loop runs from m_shapes.rbegin() to m_shapes.rend() + aVertex.
    if( aVertex != 0 )
        undefined();

    ssize_t arcPos = A( c ).size();

    for( auto it = S( c ).rbegin(); it != S( c ).rend(); ++it )
    {
        if( *it != arePt() )
        {
            arcPos = std::max( it->first, it->second );
            if( arcPos == INT64_MAX )
                undefined();
            arcPos++;
        }
    }

    for( auto& sh : S( c ) )
    {
        for( ssize_t* v : { &sh.first, &sh.second } )
        {
            if( *v >= arcPos )
            {
                if( *v == INT64_MAX )
                    undefined();
                ( *v )++;
            }
        }
    }

    SHAPE_ARC arcCopy( aArc );
    arcCopy.SetWidth( 0 );

    if( arcPos < 0 || size_t( arcPos ) > A( c ).size() )
        undefined();

    A( c ).insert( A( c ).begin() + arcPos, arcCopy );

    guardConvertToPolyline( aArc, aMaxError );
    const SLC chain = aArc.ConvertToPolyline( aMaxError );
    P( c ).insert( P( c ).begin(), chain.CPoints().begin(), chain.CPoints().end() );
    S( c ).insert( S( c ).begin(), size_t( chain.PointCount() ), { arcPos, -1 } );
}


int gNextShape( const SLC& c, int aPointIndex )
{
    int idx = aPointIndex;
    if( idx < 0 )
        idx += c.PointCount();

    if( idx < 0 )
        return c.NextShape( aPointIndex );

    const int last = c.PointCount() - 1;

    if( idx >= last )
        return c.NextShape( aPointIndex );

    shapeAt( c, size_t( idx ) );

    if( S( c )[idx] == arePt() || S( c )[idx].first == -1 )
        return c.NextShape( aPointIndex );

    const ssize_t cur = c.ArcIndex( idx );

    while( idx < last && gArcIndex( c, size_t( idx ) ) == cur )
        idx += 1;

    shapeAt( c, size_t( idx ) );
    return c.NextShape( aPointIndex );
}


void gReplacePoint( SLC& c, int aStart, int aEnd, const VECTOR2I& aP )
{
    gRemove( c, aStart, aEnd );
    gInsertPoint( c, size_t( aStart ), aP );
}


void gReplaceChain( SLC& c, int aStart, int aEnd, const SLC& aLine )
{
    int start = aStart;
    int end = aEnd;

    if( end < 0 )
        end += c.PointCount();

    if( start < 0 )
        start += c.PointCount();

    SLC newLine = aLine;

    if( newLine.PointCount() == 0 )
    {
        gRemove( c, start, end );
        return;
    }

    pointAt( c, size_t( start ) );

    if( P( newLine ).front() == P( c )[start] )
    {
        start++;
        gRemove( newLine, 0, 0 );

        if( newLine.PointCount() == 0 )
        {
            gRemove( c, start, end );
            return;
        }
    }

    pointAt( c, size_t( end ) );

    if( P( newLine ).back() == P( c )[end] && end > 0 )
    {
        end--;
        gRemove( newLine, -1, -1 );
    }

    gRemove( c, start, end );

    if( newLine.PointCount() == 0 )
        return;

    const size_t prevArcCount = A( c ).size();
    SHAPES       newShapes = S( newLine );

    for( auto& sh : newShapes )
        for( ssize_t* v : { &sh.first, &sh.second } )
            if( *v != -1 )
                *v = ssize_t( size_t( *v ) + prevArcCount );

    if( start < 0 || size_t( start ) > S( c ).size() )
        undefined();
    S( c ).insert( S( c ).begin() + start, newShapes.begin(), newShapes.end() );

    if( size_t( start ) > P( c ).size() )
        undefined();
    P( c ).insert( P( c ).begin() + start, P( newLine ).begin(), P( newLine ).end() );
    A( c ).insert( A( c ).end(), A( newLine ).begin(), A( newLine ).end() );
}


int gFind( const SLC& c, const VECTOR2I& aP, int aThreshold )
{
    for( int s = 0; s < c.PointCount(); s++ )
    {
        if( aThreshold == 0 )
        {
            if( c.CPoint( s ) == aP )
                return s;
        }
        else if( subI( c.CPoint( s ), aP ).EuclideanNorm() <= aThreshold )
        {
            return s;
        }
    }

    return -1;
}


void gSplit( SLC& c, const VECTOR2I& aP, bool aExact )
{
    int ii = -1;
    int minDist = 2;
    const int foundIndex = gFind( c, aP, 0 );

    if( foundIndex >= 0 && aExact )
        return;

    for( int s = 0; s < c.SegmentCount(); s++ )
    {
        const SEG seg = c.CSegment( s );
        guardSquaredDistance( seg, aP );
        const int dist = seg.Distance( aP );

        if( dist < minDist && seg.A != aP && seg.B != aP )
        {
            minDist = dist;
            if( foundIndex < 0 || s < foundIndex )
                ii = s;
        }
    }

    if( ii < 0 )
        ii = foundIndex;

    if( ii < 0 || c.GetPoint( ii ) == aP )
        return;

    const size_t newIndex = size_t( ii ) + 1;

    if( c.IsArcSegment( ii ) )
    {
        P( c ).insert( P( c ).begin() + newIndex, aP );
        const ssize_t arc = gArcIndex( c, size_t( ii ) );
        if( newIndex > S( c ).size() )
            undefined();
        S( c ).insert( S( c ).begin() + newIndex, { arc, -1 } );
        gSplitArc( c, ssize_t( newIndex ), true );
    }
    else
    {
        gInsertPoint( c, newIndex, aP );
    }
}


void gSetPoint( SLC& c, int aIndex, const VECTOR2I& aPos )
{
    int index = aIndex;
    if( index < 0 )
        index += c.PointCount();
    else if( index >= c.PointCount() )
        index -= c.PointCount();

    pointAt( c, size_t( index ) );
    P( c )[index] = aPos;
    shapeAt( c, size_t( index ) );

    if( S( c )[index].first != -1 )
        gConvertArc( c, S( c )[index].first );

    if( S( c )[index].second != -1 )
        gConvertArc( c, S( c )[index].second );
}


void gRemoveShape( SLC& c, int aPointIndex )
{
    int idx = aPointIndex;
    if( idx < 0 )
        idx += c.PointCount();

    if( idx >= c.PointCount() || idx < 0 )
        return;

    shapeAt( c, size_t( idx ) );

    if( S( c )[idx] == arePt() )
    {
        gRemove( c, idx, idx );
        return;
    }

    int       start = idx;
    int       end = idx;
    const int arcIdx = int( c.ArcIndex( idx ) );

    if( !gIsArcStart( c, size_t( start ) ) )
    {
        while( start > 0 && gArcIndex( c, size_t( start - 1 ) ) == arcIdx )
            start--;
    }

    if( !gIsArcEnd( c, size_t( end ) ) || start == end )
        end = gNextShape( c, end );

    gRemove( c, start, end );
}


// Slice walks the result chain it builds (rv) as the genuine body does.
void gSliceArcPoints( SLC& rv, const SLC& c, int aIndex )
{
    pointAt( c, size_t( aIndex ) );
    P( rv ).push_back( P( c )[aIndex] );
    S( rv ).push_back( { ssize_t( A( rv ).size() ), -1 } );
    ( rv.*Get( BBOX_TAG() ) ).Merge( P( c )[aIndex] );
}


void gSlice( const SLC& c, int aStart, int aEnd, int aMaxError )
{
    SLC rv;
    int start = aStart;
    int end = aEnd;

    if( end < 0 )
        end += c.PointCount();

    if( start < 0 )
        start += c.PointCount();

    if( start < 0 || end < 0 || start >= c.PointCount() || end >= c.PointCount() || end < start )
        return; // wxCHECK

    const int numPoints = c.PointCount();

    if( c.IsArcSegment( start ) && !gIsArcStart( c, size_t( start ) ) )
    {
        if( start == end )
            return;

        const ssize_t splitIndex = gArcIndex( c, size_t( start ) );
        arcAt( c, size_t( splitIndex ) );
        const SHAPE_ARC& arc = A( c )[splitIndex];

        for( int i = start; i <= end && splitIndex == gArcIndex( c, size_t( i ) ); i++ )
            gSliceArcPoints( rv, c, i );

        gIsClockwise( arc );
        gConstructSEC( P( c )[start], P( rv ).back(), arc.GetCenter(), arc.IsClockwise() );
        SHAPE_ARC newArc;
        newArc.ConstructFromStartEndCenter( P( c )[start], P( rv ).back(), arc.GetCenter(),
                                            arc.IsClockwise() );
        A( rv ).push_back( newArc );
        start = I( int64_t( start ) + rv.PointCount() );
    }

    for( int i = start; i <= end && i < numPoints; i = gNextShape( c, i ) )
    {
        if( i == -1 )
            return;

        const int  nextShape = gNextShape( c, i );
        const bool isLastShape = nextShape < 0;

        if( gIsArcStart( c, size_t( i ) ) )
        {
            if( ( isLastShape && end != numPoints - 1 ) || nextShape > end )
            {
                if( i == end )
                    return;

                const ssize_t arcIndex = gArcIndex( c, size_t( i ) );
                arcAt( c, size_t( arcIndex ) );
                const SHAPE_ARC& arc = A( c )[arcIndex];

                for( ; i <= end && i < numPoints; i++ )
                {
                    if( arcIndex != gArcIndex( c, size_t( i ) ) )
                        break;
                    gSliceArcPoints( rv, c, i );
                }

                gIsClockwise( arc );
                gConstructSEC( arc.GetP0(), P( c )[end], arc.GetCenter(), arc.IsClockwise() );
                return;
            }

            const ssize_t arcIndex = gArcIndex( c, size_t( i ) );
            arcAt( c, size_t( arcIndex ) );
            gAppendArc( rv, A( c )[arcIndex], aMaxError );

            if( isLastShape )
                return;
        }
        else
        {
            if( i == start )
                rv.Append( P( c )[i] );

            const bool nextPointIsArc = isLastShape ? false : c.IsArcSegment( nextShape );

            if( !nextPointIsArc && i < c.SegmentCount() && i < end )
                rv.Append( c.GetSegment( i ).B );
        }
    }
}


void gShapeCount( const SLC& c )
{
    if( P( c ).size() != S( c ).size() || P( c ).size() < 2 )
        return;

    for( int i = gNextShape( c, 0 ); i != -1; i = gNextShape( c, i ) )
    {
    }
}


// Collide( const VECTOR2I& ) of the base (aSkipArcs false) or of SHAPE_LINE_CHAIN (true).
void gCollidePoint( const SHAPE_LINE_CHAIN_BASE& aBase, const SLC* aChain, const VECTOR2I& aP,
                    int aClearance, bool aActual, bool aLocation )
{
    if( aBase.IsClosed() )
    {
        gPointInside( aBase, aP, aClearance, false );
        if( aBase.PointInside( aP, aClearance ) )
            return;
    }

    int64_t       closest = VECTOR2I::ECOORD_MAX;
    const int64_t clearanceSq = SEG::Square( aClearance );

    for( size_t i = 0; i < aBase.GetSegmentCount(); i++ )
    {
        if( aChain && aChain->IsArcSegment( i ) )
            continue;

        const SEG s = aBase.GetSegment( i );
        guardNearestPoint( s, aP );
        const int64_t distSq = subI( s.NearestPoint( aP ), aP ).SquaredEuclideanNorm();

        if( distSq < closest )
        {
            closest = distSq;
            if( closest == 0 )
                break;
            if( closest < clearanceSq && !aActual )
                break;
        }
    }

    if( closest == 0 || closest < clearanceSq )
    {
        if( aActual )
            toInt( sqrt( closest ) );
        return;
    }

    if( !aChain )
        return;

    for( const SHAPE_ARC& arc : A( *aChain ) )
    {
        guardCollidePoint( arc, aP, aClearance, aActual, aLocation );
        int      actual = 0;
        VECTOR2I location;
        if( arc.Collide( aP, aClearance, aActual ? &actual : nullptr,
                         aLocation ? &location : nullptr ) )
            return;
    }
}


void gCollideSeg( const SHAPE_LINE_CHAIN_BASE& aBase, const SLC* aChain, const SEG& aSeg,
                  int aClearance, bool aActual, bool aLocation )
{
    if( aBase.IsClosed() )
    {
        gPointInside( aBase, aSeg.A, 0, false );
        if( aBase.PointInside( aSeg.A ) )
            return;
    }

    int64_t       closest = VECTOR2I::ECOORD_MAX;
    const int64_t clearanceSq = SEG::Square( aClearance );

    for( size_t i = 0; i < aBase.GetSegmentCount(); i++ )
    {
        if( aChain && aChain->IsArcSegment( i ) )
            continue;

        const SEG s = aBase.GetSegment( i );
        gSegSquaredDistance( s, aSeg );
        const int64_t distSq = s.SquaredDistance( aSeg );

        if( distSq < closest )
        {
            if( aLocation )
                gSegNearestPoints( s, aSeg );

            closest = distSq;
            if( closest == 0 )
                break;
            if( closest < clearanceSq && !aActual )
                break;
        }
    }

    if( closest == 0 || closest < clearanceSq )
    {
        if( aActual )
            toInt( sqrt( closest ) );
        return;
    }

    if( !aChain )
        return;

    for( const SHAPE_ARC& arc : A( *aChain ) )
    {
        guardCollideSeg( arc, aSeg, aClearance, aActual || aLocation, aLocation );
        int      dist = 0;
        VECTOR2I pos;
        if( arc.Collide( aSeg, aClearance, aActual || aLocation ? &dist : nullptr,
                         aLocation ? &pos : nullptr )
            && !aActual )
            return;
    }
}


void gSquaredDistance( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aP, bool aOutlineOnly )
{
    if( aBase.IsClosed() )
    {
        gPointInside( aBase, aP, 0, false );
        if( aBase.PointInside( aP ) && !aOutlineOnly )
            return;
    }

    for( size_t s = 0; s < aBase.GetSegmentCount(); s++ )
        guardSquaredDistance( aBase.GetSegment( s ), aP );
}


void gClosestSegments( const VECTOR2I& aMyPrev, const std::vector<VECTOR2I>& aMy, size_t aMyStart,
                       size_t aMyEnd, const VECTOR2I& aOtherPrev,
                       const std::vector<VECTOR2I>& aOther, size_t aOtherStart, size_t aOtherEnd )
{
    VECTOR2I lastA = aMyPrev;

    for( size_t a = aMyStart; a < aMyEnd; a++ )
    {
        VECTOR2I lastB = aOtherPrev;

        for( size_t b = aOtherStart; b < aOtherEnd; b++ )
        {
            gSegNearestPoints( SEG( lastA, aMy[a] ), SEG( lastB, aOther[b] ) );
            lastB = aOther[b];
        }

        lastA = aMy[a];
    }
}


void gClosestPoints( const std::vector<VECTOR2I>& aMy, const std::vector<VECTOR2I>& aOther )
{
    for( const VECTOR2I& a : aMy )
    {
        for( const VECTOR2I& b : aOther )
        {
            const int64_t dx = int64_t( b.x ) - a.x;
            const int64_t dy = int64_t( b.y ) - a.y;
            L( __int128( L( __int128( dx ) * dx ) ) + L( __int128( dy ) * dy ) );
        }
    }
}


// ClosestSegmentsFast: the boxes, their sorted pairs and the first five pairs' segments.
void gClosestSegmentsFast( const SLC& c, const SLC& aOther )
{
    const std::vector<VECTOR2I>& my = P( c );
    const std::vector<VECTOR2I>& other = P( aOther );

    const int myPer = std::max( 20, int( my.size() / 100 ) + 1 );
    const int otherPer = std::max( 20, int( other.size() / 100 ) + 1 );
    const int myNum = ( my.size() + myPer - 1 ) / myPer;
    const int otherNum = ( other.size() + otherPer - 1 ) / otherPer;

    struct BOX
    {
        BOX2I_MINMAX bbox;
        VECTOR2I     center;
        int          radius = 0;
        bool         valid = false;
    };

    std::vector<BOX> myBoxes( myNum );
    std::vector<BOX> otherBoxes( otherNum );

    const auto fill = []( const std::vector<VECTOR2I>& aPts, int aPer, std::vector<BOX>& aBoxes )
    {
        for( size_t i = 0; i < aPts.size(); i++ )
        {
            BOX& box = aBoxes[i / aPer];
            if( box.valid )
                box.bbox.Merge( aPts[i] );
            else
            {
                box.bbox = BOX2I_MINMAX( aPts[i] );
                box.valid = true;
            }
        }

        for( BOX& box : aBoxes )
        {
            box.center = box.bbox.GetCenter();
            box.radius = toInt( box.bbox.GetDiameter() / 2 );
        }
    };

    fill( my, myPer, myBoxes );
    fill( other, otherPer, otherBoxes );

    struct PAIR
    {
        int64_t dist;
        size_t  a;
        size_t  b;
    };

    std::vector<PAIR> pairs;

    for( size_t ia = 0; ia < myBoxes.size(); ia++ )
    {
        for( size_t ib = 0; ib < otherBoxes.size(); ib++ )
        {
            const BOX& ca = myBoxes[ia];
            const BOX& cb = otherBoxes[ib];
            if( !ca.valid || !cb.valid )
                continue;
            int64_t dist = ( VECTOR2L( cb.center ) - VECTOR2L( ca.center ) ).EuclideanNorm();
            dist -= ca.radius;
            dist -= cb.radius;
            pairs.push_back( { dist, ia, ib } );
        }
    }

    std::sort( pairs.begin(), pairs.end(),
               []( const PAIR& a, const PAIR& b )
               {
                   return a.dist < b.dist;
               } );

    for( size_t k = 0; k < pairs.size() && k < 5; k++ )
    {
        const size_t myStart = pairs[k].a * myPer;
        const size_t myEnd = std::min( myStart + myPer, my.size() );
        const size_t otherStart = pairs[k].b * otherPer;
        const size_t otherEnd = std::min( otherStart + otherPer, other.size() );
        gClosestSegments( my[myStart == 0 ? my.size() - 1 : myStart - 1], my, myStart, myEnd,
                          other[otherStart == 0 ? other.size() - 1 : otherStart - 1], other,
                          otherStart, otherEnd );
    }
}


void gLength( const SLC& c )
{
    int64_t l = 0;

    for( int i = 0; i < c.SegmentCount(); i++ )
    {
        if( !c.IsArcSegment( i ) )
        {
            const SEG seg = c.CSegment( i );
            subI( seg.A, seg.B );
            l = L( __int128( l ) + seg.Length() );
        }
    }

    for( const SHAPE_ARC& arc : A( c ) )
    {
        gArcLength( arc );
        const double sum = double( l ) + arc.GetLength();
        if( !( sum > -9223372036854775808.0 - 1.0 && sum < 9223372036854775808.0 ) )
            undefined();
        l = (long long) sum;
    }
}


int gReflect( int aC, int aV )
{
    if( aC == INT_MIN )
        undefined();
    return I( int64_t( -aC ) + I( int64_t( 2 ) * aV ) );
}


void gMirror( const SLC& c, const VECTOR2I& aRef, bool aLeftRight )
{
    for( const VECTOR2I& pt : P( c ) )
        gReflect( aLeftRight ? pt.x : pt.y, aLeftRight ? aRef.x : aRef.y );

    for( const SHAPE_ARC& arc : A( c ) )
    {
        VECTOR2I start = arc.GetP0(), mid = arc.GetArcMid(), end = arc.GetP1();

        if( aLeftRight )
        {
            start.x = gReflect( start.x, aRef.x );
            end.x = gReflect( end.x, aRef.x );
            mid.x = gReflect( mid.x, aRef.x );
        }
        else
        {
            start.y = gReflect( start.y, aRef.y );
            end.y = gReflect( end.y, aRef.y );
            mid.y = gReflect( mid.y, aRef.y );
        }

        gArcPoints( start, mid, end );
    }
}


void gMirrorSeg( const SLC& c, const SEG& aAxis )
{
    for( const VECTOR2I& pt : P( c ) )
        guardReflectOrProject( aAxis, pt, true );

    for( const SHAPE_ARC& arc : A( c ) )
    {
        guardReflectOrProject( aAxis, arc.GetP0(), true );
        guardReflectOrProject( aAxis, arc.GetP1(), true );
        guardReflectOrProject( aAxis, arc.GetArcMid(), true );
        gArcPoints( aAxis.ReflectPoint( arc.GetP0() ), aAxis.ReflectPoint( arc.GetArcMid() ),
                    aAxis.ReflectPoint( arc.GetP1() ) );
    }
}


void gRotate( const SLC& c, const EDA_ANGLE& aAngle, const VECTOR2I& aCenter )
{
    for( const VECTOR2I& pt : P( c ) )
        guardRotate( pt, aCenter, aAngle );

    for( const SHAPE_ARC& arc : A( c ) )
    {
        const VECTOR2I start = guardRotate( arc.GetP0(), aCenter, aAngle );
        const VECTOR2I end = guardRotate( arc.GetP1(), aCenter, aAngle );
        const VECTOR2I mid = guardRotate( arc.GetArcMid(), aCenter, aAngle );
        gArcPoints( start, mid, end );
    }
}


void gIntersectSeg( const SLC& c, const SEG& aSeg, bool aWantPoint,
                    std::vector<INTERSECTION>* aIp = nullptr )
{
    const int segCount = c.SegmentCount();
    const int ptCount = int( P( c ).size() );
    const int minX = std::min( aSeg.A.x, aSeg.B.x );
    const int maxX = std::max( aSeg.A.x, aSeg.B.x );
    const int minY = std::min( aSeg.A.y, aSeg.B.y );
    const int maxY = std::max( aSeg.A.y, aSeg.B.y );

    for( int s = 0; s < segCount; s++ )
    {
        pointAt( c, size_t( s ) );
        pointAt( c, size_t( s + 1 < ptCount ? s + 1 : 0 ) );
        const VECTOR2I& a = P( c )[s];
        const VECTOR2I& b = P( c )[s + 1 < ptCount ? s + 1 : 0];

        if( std::max( a.x, b.x ) < minX || std::min( a.x, b.x ) > maxX
            || std::max( a.y, b.y ) < minY || std::min( a.y, b.y ) > maxY )
            continue;

        guardIntersects( SEG( a, b ), aSeg, false, false, aWantPoint );

        if( aWantPoint && aIp )
        {
            if( const auto p = SEG( a, b ).Intersect( aSeg, false, false ) )
            {
                INTERSECTION is;
                is.p = *p;
                is.index_our = s;
                is.index_their = -1;
                is.valid = true;
                aIp->push_back( is );
            }
        }

        // Intersects returns at the first hit and performs no final sort.
        if( !aWantPoint && SEG( a, b ).Intersects( aSeg ) )
            return;
    }

    if( aIp )
    {
        // Member name lookup selects the nested header comparator, including its int
        // subtractions and rounded/capped norms. Walk the actual std::sort invocations:
        // preexisting entries participate, whereas a singleton makes no comparison.
        const SLC::compareOriginDistance comp( aSeg.A );
        std::sort( aIp->begin(), aIp->end(), [&]( const INTERSECTION& a, const INTERSECTION& b )
        {
            subI( aSeg.A, a.p );
            subI( aSeg.A, b.p );
            return comp( a, b );
        } );
    }
}


// SHAPE_LINE_CHAIN::BBox( 0 ): BOX2I::Compute's int difference vmax - vmin (Inflate by the
// width is defined).
void gChainBBox( const SLC& c )
{
    if( P( c ).empty() )
        return;

    VECTOR2I lo = P( c )[0], hi = lo;

    for( const VECTOR2I& p : P( c ) )
    {
        lo = VECTOR2I( std::min( lo.x, p.x ), std::min( lo.y, p.y ) );
        hi = VECTOR2I( std::max( hi.x, p.x ), std::max( hi.y, p.y ) );
    }

    subI( hi, lo );
}


void gIntersectChain( const SLC& c, const SLC& aChain, bool aExclude, const BOX2I* aBox )
{
    const int ourSegCount = c.SegmentCount();
    const int theirSegCount = aChain.SegmentCount();

    if( ourSegCount == 0 || theirSegCount == 0 )
        return;

    if( !aBox )
        gChainBBox( aChain );

    const BOX2I_MINMAX bbOther( aBox ? *aBox : aChain.BBox() );
    const int          ourPtCount = int( P( c ).size() );
    const int          theirPtCount = int( P( aChain ).size() );

    for( int s1 = 0; s1 < ourSegCount; s1++ )
    {
        pointAt( c, size_t( s1 ) );
        pointAt( c, size_t( s1 + 1 < ourPtCount ? s1 + 1 : 0 ) );
        const VECTOR2I& a1 = P( c )[s1];
        const VECTOR2I& b1 = P( c )[s1 + 1 < ourPtCount ? s1 + 1 : 0];

        if( std::max( a1.x, b1.x ) < bbOther.m_Left || std::min( a1.x, b1.x ) > bbOther.m_Right
            || std::max( a1.y, b1.y ) < bbOther.m_Top || std::min( a1.y, b1.y ) > bbOther.m_Bottom )
            continue;

        const SEG a( a1, b1, s1 );

        for( int i = 0; i < theirSegCount; i++ )
        {
            pointAt( aChain, size_t( i ) );
            pointAt( aChain, size_t( i + 1 < theirPtCount ? i + 1 : 0 ) );
            const SEG b( P( aChain )[i], P( aChain )[i + 1 < theirPtCount ? i + 1 : 0], i );

            if( std::min( b.A.x, b.B.x ) > std::max( a1.x, b1.x )
                || std::max( b.A.x, b.B.x ) < std::min( a1.x, b1.x )
                || std::max( b.A.y, b.B.y ) < std::min( a1.y, b1.y )
                || std::min( b.A.y, b.B.y ) > std::max( a1.y, b1.y ) )
                continue;

            guardIntersects( a, b, false, false, true );

            if( !aExclude )
            {
                gSegCollinear( a, b );
                if( a.Collinear( b ) )
                {
                    gContains( a, b.A );
                    gContains( a, b.B );
                    gContains( b, a.A );
                    gContains( b, a.B );
                }
            }
        }
    }
}


void gPathLength( const SLC& c, const VECTOR2I& aP, int aIndex )
{
    int sum = 0;

    for( int i = 0; i < c.SegmentCount(); i++ )
    {
        const SEG seg = c.CSegment( i );
        bool      match = false;

        if( aIndex >= 0 )
            match = aIndex == c.SegmentCount() ? i == c.SegmentCount() - 1 : i == aIndex;
        else
            match = gContains( seg, aP );

        if( match )
        {
            I( int64_t( sum ) + subI( aP, seg.A ).EuclideanNorm() );
            return;
        }

        subI( seg.A, seg.B );
        sum = I( int64_t( sum ) + seg.Length() );
    }
}


// The Clipper2 path constructor: returns true when aArcBuffer.at() would throw.
bool gFromClipper( const Clipper2Lib::Path64& aPath, const std::vector<CLIPPER_Z_VALUE>& aZ,
                   const std::vector<SHAPE_ARC>& aArcs )
{
    SLC                        c;
    std::map<ssize_t, ssize_t> loaded;
    c.*Get( CLOSED_TAG() ) = true;

    const auto load = [&]( ssize_t aIndex, ssize_t& aOut ) -> bool
    {
        if( aIndex == -1 )
        {
            aOut = -1;
            return false;
        }

        if( loaded.count( aIndex ) == 0 )
        {
            loaded.insert( { aIndex, A( c ).size() } );
            if( size_t( aIndex ) >= aArcs.size() )
                return true;
            A( c ).push_back( aArcs[aIndex] );
        }

        aOut = loaded.at( aIndex );
        return false;
    };

    for( size_t ii = 0; ii < aPath.size(); ++ii )
    {
        c.Append( int( aPath[ii].x ), int( aPath[ii].y ) );
        const int idxZ = int( aPath[ii].z );

        if( idxZ < 0 || idxZ >= int( aZ.size() ) )
            continue;

        ssize_t v = 0;
        if( load( aZ[idxZ].m_FirstArcIdx, v ) )
            return true;
        shapeAt( c, ii );
        S( c )[ii].first = v;
        if( load( aZ[idxZ].m_SecondArcIdx, v ) )
            return true;
        shapeAt( c, ii );
        S( c )[ii].second = v;
    }

    gFixIndicesRotation( c );
    return false;
}


// convertToClipper2: the CLIPPER_Z_VALUE offsets.
void gToClipper( const SLC& c, bool aOrientation, size_t aOffset )
{
    const bool orientation = c.Area( false ) >= 0;
    const SLC  input = orientation != aOrientation ? c.Reverse() : c;

    for( int i = 0; i < input.PointCount(); i++ )
    {
        shapeAt( input, size_t( i ) );
        for( ssize_t v : { S( input )[i].first, S( input )[i].second } )
            if( v >= 0 )
                L( __int128( v ) + ssize_t( aOffset ) );
    }
}


// ---------------------------------------------------------------------------------------------
// Chains.

SLC buildChain( const JSON& aSpec )
{
    checkKeys( aSpec, { "points" }, { "shapes", "arcs", "closed", "width" } );
    std::vector<VECTOR2I> pts = readPoints( aSpec, "points" );

    SHAPES shapes;
    if( aSpec.contains( "shapes" ) )
    {
        for( const JSON& s : readArray( aSpec, "shapes", POINTS ) )
            shapes.push_back( readPair( s ) );
    }
    else
    {
        shapes.assign( pts.size(), arePt() );
    }

    std::vector<SHAPE_ARC> arcs;
    if( aSpec.contains( "arcs" ) )
    {
        for( const JSON& a : readArray( aSpec, "arcs", ARCS ) )
            arcs.push_back( readArc( a ) );
    }

    SLC chain;
    P( chain ) = std::move( pts );
    S( chain ) = std::move( shapes );
    A( chain ) = std::move( arcs );
    chain.*Get( CLOSED_TAG() ) = readBool( aSpec, "closed", false );
    chain.*Get( WIDTH_TAG() ) = readInt( aSpec, "width", 0 );
    return chain;
}


std::vector<SHAPE_ARC> readArcs( const JSON& aCall, const char* aName )
{
    std::vector<SHAPE_ARC> arcs;
    if( aCall.contains( aName ) )
        for( const JSON& a : readArray( aCall, aName, ARCS ) )
            arcs.push_back( readArc( a ) );
    return arcs;
}


std::vector<CLIPPER_Z_VALUE> readZValues( const JSON& aCall, const char* aName )
{
    std::vector<CLIPPER_Z_VALUE> z;
    if( aCall.contains( aName ) )
    {
        for( const JSON& v : readArray( aCall, aName, POINTS ) )
        {
            const auto [first, second] = readPair( v );
            CLIPPER_Z_VALUE value;
            value.m_FirstArcIdx = first;
            value.m_SecondArcIdx = second;
            z.push_back( value );
        }
    }
    return z;
}


JSON zValuesJson( const std::vector<CLIPPER_Z_VALUE>& aZ )
{
    JSON out = JSON::array();
    for( const CLIPPER_Z_VALUE& v : aZ )
        out.push_back( JSON::array( { v.m_FirstArcIdx, v.m_SecondArcIdx } ) );
    return out;
}


JSON arcsJson( const std::vector<SHAPE_ARC>& aArcs )
{
    JSON out = JSON::array();
    for( const SHAPE_ARC& arc : aArcs )
        out.push_back( arcJson( arc ) );
    return out;
}


int readMaxError( const JSON& aCall )
{
    return readInt( aCall, "max_error", getArcPolygonizationMaxError() );
}


// The optional out-parameters of Collide: an int / point to start from, or absent (nullptr).
struct OUTS
{
    bool     hasActual;
    int      actual;
    bool     hasLocation;
    VECTOR2I location;
};


OUTS readOuts( const JSON& aCall )
{
    OUTS outs{ aCall.contains( "actual" ), 0, aCall.contains( "location" ), VECTOR2I() };
    if( outs.hasActual )
        outs.actual = readInt( aCall, "actual" );
    if( outs.hasLocation )
        outs.location = readPoint( aCall, "location" );
    return outs;
}


JSON outsJson( bool aHit, const OUTS& aOuts )
{
    return JSON{ { "hit", aHit },
                 { "actual", aOuts.hasActual ? JSON( aOuts.actual ) : JSON( nullptr ) },
                 { "location", aOuts.hasLocation ? point( aOuts.location ) : JSON( nullptr ) } };
}


// ---------------------------------------------------------------------------------------------
// Calls on a TRI.

JSON runTri( const JSON& aCall, const std::string& aName )
{
    const JSON& v = readArray( aCall, "vertices", 3 );
    if( v.size() != 3 )
        throw std::invalid_argument( "expected triangle" );

    TPOLY poly( 0 );
    for( const JSON& p : v )
        poly.AddVertex( readPoint( p ) );

    const TRI                    tri( 0, 1, 2, &poly );
    const SHAPE_LINE_CHAIN_BASE& base = tri;

    if( aName == "tri_squared_distance" )
    {
        checkKeys( aCall, { "call", "vertices", "point" }, { "outline_only" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const bool     outline = readBool( aCall, "outline_only", false );
        {
            oracle::kimath_log::PAUSE pause;
            gSquaredDistance( base, p, outline );
        }
        return base.SHAPE_LINE_CHAIN_BASE::SquaredDistance( p, outline );
    }

    if( aName == "tri_collide_point" )
    {
        checkKeys( aCall, { "call", "vertices", "point", "clearance" }, { "actual", "location" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      clearance = readInt( aCall, "clearance" );
        OUTS           outs = readOuts( aCall );
        {
            oracle::kimath_log::PAUSE pause;
            gCollidePoint( base, nullptr, p, clearance, outs.hasActual, outs.hasLocation );
        }
        const bool hit = base.SHAPE_LINE_CHAIN_BASE::Collide(
                p, clearance, outs.hasActual ? &outs.actual : nullptr,
                outs.hasLocation ? &outs.location : nullptr );
        return outsJson( hit, outs );
    }

    checkKeys( aCall, { "call", "vertices", "seg", "clearance" }, { "actual", "location" } );
    const SEG seg = readSeg( aCall, "seg" );
    const int clearance = readInt( aCall, "clearance" );
    OUTS      outs = readOuts( aCall );
    {
        oracle::kimath_log::PAUSE pause;
        gCollideSeg( base, nullptr, seg, clearance, outs.hasActual, outs.hasLocation );
    }
    const bool hit = base.SHAPE_LINE_CHAIN_BASE::Collide(
            seg, clearance, outs.hasActual ? &outs.actual : nullptr,
            outs.hasLocation ? &outs.location : nullptr );
    return outsJson( hit, outs );
}


// ---------------------------------------------------------------------------------------------
// Static calls on point lists.

JSON runStatic( const JSON& aCall, const std::string& aName )
{
    VECTOR2I pt0, pt1;
    int64_t  dist = 0;

    if( aName == "closest_segments_static" )
    {
        checkKeys( aCall, { "call", "my_prev", "my", "other_prev", "other", "pt0", "pt1", "dist" } );
        const VECTOR2I              myPrev = readPoint( aCall, "my_prev" );
        const std::vector<VECTOR2I> my = readPoints( aCall, "my" );
        const VECTOR2I              otherPrev = readPoint( aCall, "other_prev" );
        const std::vector<VECTOR2I> other = readPoints( aCall, "other" );
        pt0 = readPoint( aCall, "pt0" );
        pt1 = readPoint( aCall, "pt1" );
        dist = readI64( aCall, "dist" );
        {
            oracle::kimath_log::PAUSE pause;
            gClosestSegments( myPrev, my, 0, my.size(), otherPrev, other, 0, other.size() );
        }
        const bool found = SLC::ClosestSegments( myPrev, my.cbegin(), my.cend(), otherPrev,
                                                 other.cbegin(), other.cend(), pt0, pt1, dist );
        return JSON{ { "found", found }, { "pt0", point( pt0 ) }, { "pt1", point( pt1 ) },
                     { "dist", dist } };
    }

    checkKeys( aCall, { "call", "my", "other", "pt0", "pt1", "dist" } );
    const std::vector<VECTOR2I> my = readPoints( aCall, "my" );
    const std::vector<VECTOR2I> other = readPoints( aCall, "other" );
    pt0 = readPoint( aCall, "pt0" );
    pt1 = readPoint( aCall, "pt1" );
    dist = readI64( aCall, "dist" );
    gClosestPoints( my, other );
    const bool found =
            SLC::ClosestPoints( my.cbegin(), my.cend(), other.cbegin(), other.cend(), pt0, pt1, dist );
    return JSON{ { "found", found }, { "pt0", point( pt0 ) }, { "pt1", point( pt1 ) },
                 { "dist", dist } };
}


// ---------------------------------------------------------------------------------------------
// Constructors into a slot.

JSON construct( std::vector<SLC>& aChains, const JSON& aCall, const std::string& aName )
{
    const size_t a = readSlot( aCall, "a", aChains.size() );

    if( aName == "from_ints" )
    {
        checkKeys( aCall, { "call", "a", "values" } );
        std::vector<int> values;
        for( const JSON& v : readArray( aCall, "values", VALUES ) )
            values.push_back( readInt( v ) );
        if( values.size() % 2 != 0 )
            undefined(); // aV[i+1] past the end
        aChains[a] = SLC( values );
        return nullptr;
    }

    if( aName == "from_points" )
    {
        checkKeys( aCall, { "call", "a", "points" }, { "closed" } );
        const std::vector<VECTOR2I> pts = readPoints( aCall, "points" );
        const bool                  closed = readBool( aCall, "closed", false );
        aChains[a] = SLC( pts, closed );
        return nullptr;
    }

    if( aName == "from_arc" )
    {
        checkKeys( aCall, { "call", "a", "arc" }, { "closed", "max_error" } );
        const SHAPE_ARC arc = readArc( field( aCall, "arc" ) );
        const bool      closed = readBool( aCall, "closed", false );
        const bool      hasMax = aCall.contains( "max_error" );
        const int       maxError = readMaxError( aCall );
        {
            oracle::kimath_log::PAUSE pause;
            SLC                       copy;
            copy.*Get( WIDTH_TAG() ) = arc.GetWidth();
            gAppendArc( copy, arc, maxError );
            gSetClosed( copy, closed );
        }
        aChains[a] = hasMax ? SLC( arc, closed, maxError ) : SLC( arc, closed );
        return nullptr;
    }

    checkKeys( aCall, { "call", "a", "path" }, { "z_values", "arcs" } );
    Clipper2Lib::Path64 path;
    for( const JSON& p : readArray( aCall, "path", POINTS ) )
    {
        if( !p.is_array() || p.size() != 3 )
            throw std::invalid_argument( "expected path point" );
        path.emplace_back( readI64( p[0] ), readI64( p[1] ), readI64( p[2] ) );
    }
    const std::vector<CLIPPER_Z_VALUE> z = readZValues( aCall, "z_values" );
    const std::vector<SHAPE_ARC>       arcs = readArcs( aCall, "arcs" );

    bool throws = false;
    {
        oracle::kimath_log::PAUSE pause;
        throws = gFromClipper( path, z, arcs );
    }

    try
    {
        aChains[a] = SLC( path, z, arcs );
    }
    catch( const std::out_of_range& )
    {
        if( !throws )
            throw std::logic_error( "unpredicted std::out_of_range" );
        return JSON{ { "threw", "out_of_range" } };
    }

    if( throws )
        throw std::logic_error( "predicted std::out_of_range did not occur" );
    return nullptr;
}


// ---------------------------------------------------------------------------------------------
// Calls on a chain.

JSON chainCall( std::vector<SLC>& aChains, const JSON& aCall, const std::string& aName )
{
    const size_t a = readSlot( aCall, "a", aChains.size() );
    SLC&         c = aChains[a];
    const auto   plain = [&]() { checkKeys( aCall, { "call", "a" } ); };
    const auto   other = [&]( const char* aKey ) -> SLC&
    {
        return aChains[readSlot( aCall, aKey, aChains.size() )];
    };

    // The walk of a mutating body on a copy, with the log paused.
    const auto walk = [&]( auto aGuard )
    {
        oracle::kimath_log::PAUSE pause;
        SLC                       copy( c );
        aGuard( copy );
    };

    // The walk of a const body, with the log paused.
    const auto check = [&]( auto aGuard )
    {
        oracle::kimath_log::PAUSE pause;
        aGuard();
    };

    if( aName == "convert_to_clipper2" )
    {
        checkKeys( aCall, { "call", "a", "orientation" }, { "z_values", "arcs" } );
        const bool                   orientation = readBool( aCall, "orientation", false );
        std::vector<CLIPPER_Z_VALUE> z = readZValues( aCall, "z_values" );
        std::vector<SHAPE_ARC>       arcs = readArcs( aCall, "arcs" );
        check( [&]() { gToClipper( c, orientation, arcs.size() ); } );
        const Clipper2Lib::Path64 path = ( c.*Get( TO_CLIPPER_TAG() ) )( orientation, z, arcs );
        JSON pts = JSON::array();
        for( const auto& p : path )
            pts.push_back( JSON::array( { p.x, p.y, p.z } ) );
        return JSON{ { "path", pts }, { "z_values", zValuesJson( z ) }, { "arcs", arcsJson( arcs ) } };
    }
    if( aName == "fix_indices_rotation" )
    {
        plain();
        walk( [&]( SLC& copy ) { gFixIndicesRotation( copy ); } );
        ( c.*Get( FIX_TAG() ) )();
        return nullptr;
    }
    if( aName == "merge_first_last_point" )
    {
        plain();
        walk( [&]( SLC& copy ) { gMerge( copy ); } );
        ( c.*Get( MERGE_TAG() ) )();
        return nullptr;
    }
    if( aName == "set_closed" )
    {
        checkKeys( aCall, { "call", "a", "closed" } );
        const bool closed = readBool( aCall, "closed", false );
        walk( [&]( SLC& copy ) { gSetClosed( copy, closed ); } );
        c.SetClosed( closed );
        return nullptr;
    }
    if( aName == "convert_arc" )
    {
        checkKeys( aCall, { "call", "a", "index" } );
        const ssize_t index = readI64( aCall, "index" );
        walk( [&]( SLC& copy ) { gConvertArc( copy, index ); } );
        ( c.*Get( CONVERT_ARC_TAG() ) )( index );
        return nullptr;
    }
    if( aName == "amend_arc" )
    {
        checkKeys( aCall, { "call", "a", "index", "start", "end" } );
        const uint64_t index = readU64( aCall, "index" );
        const VECTOR2I start = readPoint( aCall, "start" );
        const VECTOR2I end = readPoint( aCall, "end" );
        walk( [&]( SLC& copy ) { gAmendArc( copy, index, start, end ); } );
        ( c.*Get( AMEND_ARC_TAG() ) )( index, start, end );
        return nullptr;
    }
    if( aName == "split_arc" )
    {
        checkKeys( aCall, { "call", "a", "index" }, { "coincident" } );
        const ssize_t index = readI64( aCall, "index" );
        const bool    coincident = readBool( aCall, "coincident", false );
        walk( [&]( SLC& copy ) { gSplitArc( copy, index, coincident ); } );
        ( c.*Get( SPLIT_ARC_TAG() ) )( index, coincident );
        return nullptr;
    }
    if( aName == "collide_point" || aName == "base_collide_point" )
    {
        checkKeys( aCall, { "call", "a", "point", "clearance" }, { "actual", "location" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      clearance = readInt( aCall, "clearance" );
        OUTS           outs = readOuts( aCall );
        const bool     base = aName == "base_collide_point";
        check( [&]()
               { gCollidePoint( c, base ? nullptr : &c, p, clearance, outs.hasActual, outs.hasLocation ); } );
        int* actual = outs.hasActual ? &outs.actual : nullptr;
        VECTOR2I* location = outs.hasLocation ? &outs.location : nullptr;
        const bool hit = base ? c.SHAPE_LINE_CHAIN_BASE::Collide( p, clearance, actual, location )
                              : c.Collide( p, clearance, actual, location );
        return outsJson( hit, outs );
    }
    if( aName == "collide_seg" || aName == "base_collide_seg" )
    {
        checkKeys( aCall, { "call", "a", "seg", "clearance" }, { "actual", "location" } );
        const SEG  seg = readSeg( aCall, "seg" );
        const int  clearance = readInt( aCall, "clearance" );
        OUTS       outs = readOuts( aCall );
        const bool base = aName == "base_collide_seg";
        check( [&]()
               { gCollideSeg( c, base ? nullptr : &c, seg, clearance, outs.hasActual, outs.hasLocation ); } );
        int* actual = outs.hasActual ? &outs.actual : nullptr;
        VECTOR2I* location = outs.hasLocation ? &outs.location : nullptr;
        const bool hit = base ? c.SHAPE_LINE_CHAIN_BASE::Collide( seg, clearance, actual, location )
                              : c.Collide( seg, clearance, actual, location );
        return outsJson( hit, outs );
    }
    if( aName == "rotate" )
    {
        checkKeys( aCall, { "call", "a", "angle" }, { "center" } );
        const EDA_ANGLE angle( readBits( aCall, "angle" ), DEGREES_T );
        const VECTOR2I  center = aCall.contains( "center" ) ? readPoint( aCall, "center" ) : VECTOR2I( 0, 0 );
        check( [&]() { gRotate( c, angle, center ); } );
        c.Rotate( angle, center );
        return nullptr;
    }
    if( aName == "closest_segments_fast" || aName == "closest_points" )
    {
        checkKeys( aCall, { "call", "a", "b", "pt0", "pt1" } );
        const SLC& b = other( "b" );
        VECTOR2I   pt0 = readPoint( aCall, "pt0" );
        VECTOR2I   pt1 = readPoint( aCall, "pt1" );
        bool       found = false;
        if( aName == "closest_segments_fast" )
        {
            check( [&]() { gClosestSegmentsFast( c, b ); } );
            found = c.ClosestSegmentsFast( b, pt0, pt1 );
        }
        else
        {
            gClosestPoints( P( c ), P( b ) );
            found = c.ClosestPoints( b, pt0, pt1 );
        }
        return JSON{ { "found", found }, { "pt0", point( pt0 ) }, { "pt1", point( pt1 ) } };
    }
    if( aName == "reverse" )
    {
        plain();
        return chainState( c.Reverse() );
    }
    if( aName == "clear_arcs" )
    {
        plain();
        c.ClearArcs();
        return nullptr;
    }
    if( aName == "length" )
    {
        plain();
        check( [&]() { gLength( c ); } );
        return c.Length();
    }
    if( aName == "mirror" )
    {
        checkKeys( aCall, { "call", "a", "ref", "direction" } );
        const VECTOR2I    ref = readPoint( aCall, "ref" );
        const std::string direction = readText( aCall, "direction" );
        if( direction != "left_right" && direction != "top_bottom" )
            throw std::invalid_argument( "unknown direction" );
        const bool leftRight = direction == "left_right";
        check( [&]() { gMirror( c, ref, leftRight ); } );
        c.Mirror( ref, leftRight ? FLIP_DIRECTION::LEFT_RIGHT : FLIP_DIRECTION::TOP_BOTTOM );
        return nullptr;
    }
    if( aName == "mirror_seg" )
    {
        checkKeys( aCall, { "call", "a", "seg" } );
        const SEG axis = readSeg( aCall, "seg" );
        check( [&]() { gMirrorSeg( c, axis ); } );
        c.Mirror( axis );
        return nullptr;
    }
    if( aName == "replace_point" )
    {
        checkKeys( aCall, { "call", "a", "start", "end", "point" } );
        const int      start = readInt( aCall, "start" );
        const int      end = readInt( aCall, "end" );
        const VECTOR2I p = readPoint( aCall, "point" );
        walk( [&]( SLC& copy ) { gReplacePoint( copy, start, end, p ); } );
        c.Replace( start, end, p );
        return nullptr;
    }
    if( aName == "replace_chain" )
    {
        checkKeys( aCall, { "call", "a", "start", "end", "b" } );
        const int start = readInt( aCall, "start" );
        const int end = readInt( aCall, "end" );
        const SLC line = other( "b" ); // Replace copies the line before reading it.
        walk( [&]( SLC& copy ) { gReplaceChain( copy, start, end, line ); } );
        c.Replace( start, end, line );
        return nullptr;
    }
    if( aName == "remove" )
    {
        checkKeys( aCall, { "call", "a", "start", "end" } );
        const int start = readInt( aCall, "start" );
        const int end = readInt( aCall, "end" );
        walk( [&]( SLC& copy ) { gRemove( copy, start, end ); } );
        c.Remove( start, end );
        return nullptr;
    }
    if( aName == "squared_distance" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "outline_only" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const bool     outline = readBool( aCall, "outline_only", false );
        check( [&]() { gSquaredDistance( c, p, outline ); } );
        return c.SquaredDistance( p, outline );
    }
    if( aName == "split" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "exact" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const bool     exact = readBool( aCall, "exact", false );
        walk( [&]( SLC& copy ) { gSplit( copy, p, exact ); } );
        return c.Split( p, exact );
    }
    if( aName == "find" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "threshold" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      threshold = readInt( aCall, "threshold", 0 );
        check( [&]() { gFind( c, p, threshold ); } );
        return c.Find( p, threshold );
    }
    if( aName == "find_segment" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "threshold" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      threshold = readInt( aCall, "threshold", 1 );
        check(
                [&]()
                {
                    for( int s = 0; s < c.SegmentCount(); s++ )
                    {
                        guardSquaredDistance( c.CSegment( s ), p );
                        if( c.CSegment( s ).Distance( p ) <= threshold )
                            return;
                    }
                } );
        return c.FindSegment( p, threshold );
    }
    if( aName == "shape_count" )
    {
        plain();
        check( [&]() { gShapeCount( c ); } );
        return c.ShapeCount();
    }
    if( aName == "segment" )
    {
        checkKeys( aCall, { "call", "a", "index" } );
        return segJson( c.Segment( readInt( aCall, "index" ) ) );
    }
    if( aName == "next_shape" )
    {
        checkKeys( aCall, { "call", "a", "index" } );
        const int index = readInt( aCall, "index" );
        check( [&]() { gNextShape( c, index ); } );
        return c.NextShape( index );
    }
    if( aName == "set_point" )
    {
        checkKeys( aCall, { "call", "a", "index", "point" } );
        const int      index = readInt( aCall, "index" );
        const VECTOR2I p = readPoint( aCall, "point" );
        walk( [&]( SLC& copy ) { gSetPoint( copy, index, p ); } );
        c.SetPoint( index, p );
        return nullptr;
    }
    if( aName == "remove_shape" )
    {
        checkKeys( aCall, { "call", "a", "index" } );
        const int index = readInt( aCall, "index" );
        walk( [&]( SLC& copy ) { gRemoveShape( copy, index ); } );
        c.RemoveShape( index );
        return nullptr;
    }
    if( aName == "slice" )
    {
        checkKeys( aCall, { "call", "a", "start", "end" }, { "max_error" } );
        const int  start = readInt( aCall, "start" );
        const int  end = readInt( aCall, "end" );
        const bool hasMax = aCall.contains( "max_error" );
        const int  maxError = readMaxError( aCall );
        check( [&]() { gSlice( c, start, end, maxError ); } );
        return chainState( hasMax ? c.Slice( start, end, maxError ) : c.Slice( start, end ) );
    }
    if( aName == "append_chain" )
    {
        checkKeys( aCall, { "call", "a", "b" } );
        const size_t b = readSlot( aCall, "b", aChains.size() );
        // A harness limit: the Rust borrows cannot alias the chain with itself.
        if( b == a )
            throw std::invalid_argument( "aliased chains" );
        walk( [&]( SLC& copy ) { gAppendChain( copy, aChains[b] ); } );
        c.Append( aChains[b] );
        return nullptr;
    }
    if( aName == "append_arc" )
    {
        checkKeys( aCall, { "call", "a", "arc" }, { "max_error" } );
        const SHAPE_ARC arc = readArc( field( aCall, "arc" ) );
        const bool      hasMax = aCall.contains( "max_error" );
        const int       maxError = readMaxError( aCall );
        walk( [&]( SLC& copy ) { gAppendArc( copy, arc, maxError ); } );
        if( hasMax )
            c.Append( arc, maxError );
        else
            c.Append( arc );
        return nullptr;
    }
    if( aName == "insert_point" )
    {
        checkKeys( aCall, { "call", "a", "vertex", "point" } );
        const uint64_t vertex = readU64( aCall, "vertex" );
        const VECTOR2I p = readPoint( aCall, "point" );
        walk( [&]( SLC& copy ) { gInsertPoint( copy, vertex, p ); } );
        c.Insert( vertex, p );
        return nullptr;
    }
    if( aName == "insert_arc" )
    {
        checkKeys( aCall, { "call", "a", "vertex", "arc" }, { "max_error" } );
        const uint64_t  vertex = readU64( aCall, "vertex" );
        const SHAPE_ARC arc = readArc( field( aCall, "arc" ) );
        const bool      hasMax = aCall.contains( "max_error" );
        const int       maxError = readMaxError( aCall );
        walk( [&]( SLC& copy ) { gInsertArc( copy, vertex, arc, maxError ); } );
        if( hasMax )
            c.Insert( vertex, arc, maxError );
        else
            c.Insert( vertex, arc );
        return nullptr;
    }
    if( aName == "intersect_seg" )
    {
        checkKeys( aCall, { "call", "a", "seg" }, { "ip" } );
        const SEG                 seg = readSeg( aCall, "seg" );
        std::vector<INTERSECTION> ip = readIntersections( aCall );
        check( [&]() { auto guardIp = ip; gIntersectSeg( c, seg, true, &guardIp ); } );
        const int count = c.Intersect( seg, ip );
        return JSON{ { "count", count }, { "ip", intersectionsJson( ip ) } };
    }
    if( aName == "intersects_seg" )
    {
        checkKeys( aCall, { "call", "a", "seg" } );
        const SEG seg = readSeg( aCall, "seg" );
        check( [&]() { gIntersectSeg( c, seg, false ); } );
        return c.Intersects( seg );
    }
    if( aName == "intersect_chain" )
    {
        checkKeys( aCall, { "call", "a", "b" }, { "exclude", "bbox", "ip" } );
        const SLC&                b = other( "b" );
        const bool                exclude = readBool( aCall, "exclude", false );
        std::vector<INTERSECTION> ip = readIntersections( aCall );
        std::optional<BOX2I>      box;
        if( aCall.contains( "bbox" ) )
        {
            const JSON& spec = aCall.at( "bbox" );
            checkKeys( spec, { "pos", "size" } );
            const VECTOR2I pos = readPoint( spec, "pos" );
            const VECTOR2I size = readPoint( spec, "size" );
            if( !( int64_t( pos.x ) + size.x >= INT_MIN && int64_t( pos.x ) + size.x <= INT_MAX
                   && int64_t( pos.y ) + size.y >= INT_MIN && int64_t( pos.y ) + size.y <= INT_MAX ) )
                outside();
            box = BOX2I( pos, VECTOR2L( size.x, size.y ) );
        }
        check( [&]() { gIntersectChain( c, b, exclude, box ? &*box : nullptr ); } );
        const int count = c.Intersect( b, ip, exclude, box ? &*box : nullptr );
        return JSON{ { "count", count }, { "ip", intersectionsJson( ip ) } };
    }
    if( aName == "path_length" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "index" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      index = readInt( aCall, "index", -1 );
        check( [&]() { gPathLength( c, p, index ); } );
        return c.PathLength( p, index );
    }
    if( aName == "point_inside" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "accuracy", "use_bbox_cache" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      accuracy = readInt( aCall, "accuracy", 0 );
        const bool     cache = readBool( aCall, "use_bbox_cache", false );
        check( [&]() { gPointInside( c, p, accuracy, cache ); } );
        return c.PointInside( p, accuracy, cache );
    }
    if( aName == "generate_bbox_cache" )
    {
        plain();
        if( !P( c ).empty() )
        {
            VECTOR2I lo = P( c )[0], hi = lo;
            for( const VECTOR2I& p : P( c ) )
            {
                lo = VECTOR2I( std::min( lo.x, p.x ), std::min( lo.y, p.y ) );
                hi = VECTOR2I( std::max( hi.x, p.x ), std::max( hi.y, p.y ) );
            }
            subI( hi, lo );
        }
        c.GenerateBBoxCache();
        return nullptr;
    }
    throw std::invalid_argument( "unknown call" );
}


JSON run( const JSON& aInput )
{
    checkKeys( aInput, { "chains", "calls" } );
    const JSON& specs = readArray( aInput, "chains", CHAINS );
    const JSON& calls = readArray( aInput, "calls", CALLS );

    if( specs.empty() )
        throw std::invalid_argument( "expected array: chains" );

    std::vector<SLC> chains;
    for( const JSON& spec : specs )
        chains.push_back( buildChain( spec ) );

    JSON replies = JSON::array();

    for( const JSON& call : calls )
    {
        const std::string name = readText( call, "call" );
        if( name == "from_ints" || name == "from_points" || name == "from_arc" || name == "from_clipper" )
            replies.push_back( construct( chains, call, name ) );
        else if( name == "tri_collide_point" || name == "tri_collide_seg"
                 || name == "tri_squared_distance" )
            replies.push_back( runTri( call, name ) );
        else if( name == "closest_segments_static" || name == "closest_points_static" )
            replies.push_back( runStatic( call, name ) );
        else if( name == "arc_polygonization_max_error" )
        {
            checkKeys( call, { "call" } );
            replies.push_back( getArcPolygonizationMaxError() );
        }
        else
            replies.push_back( chainCall( chains, call, name ) );
    }

    JSON states = JSON::array();
    for( const SLC& chain : chains )
        states.push_back( chainState( chain ) );

    return JSON{ { "replies", replies }, { "chains", states } };
}
} // namespace


namespace oracle
{
void RegisterShapeLineChainSourceP001( REGISTRY& aRegistry )
{
    aRegistry.Add( P001_UNIT, "geometry/shape_line_chain.cpp", kimath_log::Logged<run> );
}
} // namespace oracle
