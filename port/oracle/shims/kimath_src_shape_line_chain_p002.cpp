// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned SHAPE_LINE_CHAIN and SHAPE_LINE_CHAIN_BASE out-of-line members of
// libs/kimath/src/geometry/shape_line_chain.cpp lines 2028 to 3308 (unit
// libs.kimath.src.geometry.shape_line_chain.application.ui.p002), called in the kimath archive.
//
// The adapter decodes 32-bit points and 64-bit sizes, builds up to four line chains by setting
// their private members (points, shape indices, arcs built by the genuine three-point SHAPE_ARC
// constructor, the closed flag and the width; through explicit template instantiation of member
// pointers, never by changing the header), applies a list of calls and encodes every observable
// value exactly; it never computes a reply itself. A call is one p002 body on a chain, a
// POINT_INSIDE_TRACKER script, or a SHAPE_LINE_CHAIN_BASE body on a free-standing
// SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI. The SHAPE_LINE_CHAIN_BASE bodies are reached on a chain
// by a qualified call (SHAPE_LINE_CHAIN overrides PointInside in shape_line_chain.cpp p001).
//
// Before each call a guard walks the pinned evaluation and refuses the request as "undefined
// shape_line_chain operation" when it would reach undefined behaviour: signed int or int64_t
// overflow, std::abs of the minimum, an index outside a vector (m_points, m_shapes, m_arcs), and
// the reads of shape_arc_guard.h's SEG, CIRCLE and SHAPE_ARC callees. Where control flow depends
// on a computed value the guard takes it from the genuine function, called only after its own guard
// passed (on copies where the body mutates). The assert()s of RemoveDuplicatePoints and Simplify2
// are empty: the reference build defines NDEBUG.
//
// Calls into bodies the Rust port defers (shape_line_chain.cpp p001: Segment through CSegment and
// GetSegment, Remove, NextShape, Split, Find, Reverse, Slice, Intersect; shape_poly_set.cpp:
// OffsetLineChain, HasHoles) are accepted only inside a verified domain, checked when the evaluation
// reaches such a call and refused before it as "outside the verified domain" otherwise: an arc-free
// chain whose every shape index pair is SHAPES_ARE_PT, one pair per point, every point and query
// point within 2^20; PointAlong's length within 2^20; OffsetLine on at most 8 points within 2^16 with
// an amount and a maximum error in [1, 2^16] and a named CORNER_STRATEGY. AddOutline (from
// TransformToPolygon) is defined for every chain and needs no domain. These are harness limits, not
// claims about the reference.
//
// KiROUND overflow logs of util.cpp are recorded by kimath_log.h (Logged); guards that evaluate
// genuine bodies pause it, so a reply reports only the real evaluation's calls.
#include "registry.h"
#include "kimath_log.h"
#define SHAPE_ARC_GUARD_REFUSAL "undefined shape_line_chain operation"
#include "shape_arc_guard.h"
#include <geometry/seg.h>
#include <geometry/shape.h>
#include <geometry/shape_arc.h>
#include <geometry/shape_line_chain.h>
#include <geometry/shape_poly_set.h>
#include <math/box2.h>
#include <math/util.h>
#include <trigo.h>
#include <algorithm>
#include <bit>
#include <climits>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <memory>
#include <optional>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace
{
using oracle::JSON;
using namespace shape_arc_guard;
constexpr const char* P002_UNIT = "libs.kimath.src.geometry.shape_line_chain.application.ui.p002";
constexpr int64_t     DOMAIN = int64_t( 1 ) << 20;
constexpr int64_t     OFFSET_DOMAIN = int64_t( 1 ) << 16;
constexpr size_t      CHAINS = 4;
constexpr size_t      POINTS = 64;
constexpr size_t      ARCS = 4;
constexpr size_t      CALLS = 32;
constexpr size_t      OPS = 16;
using SHAPES = std::vector<std::pair<ssize_t, ssize_t>>;
using TPOLY = SHAPE_POLY_SET::TRIANGULATED_POLYGON;
using TRI = SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI;
using TRACKER = SHAPE_LINE_CHAIN::POINT_INSIDE_TRACKER;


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

#define P002_MEMBER( NAME, CLASS, TYPE_, MEMBER )                                                  \
    struct NAME                                                                                    \
    {                                                                                              \
        using TYPE = TYPE_ CLASS::*;                                                               \
        friend TYPE Get( NAME );                                                                   \
    };                                                                                             \
    template struct MEMBER_ACCESS<NAME, &CLASS::MEMBER>

P002_MEMBER( POINTS_TAG, SHAPE_LINE_CHAIN, std::vector<VECTOR2I>, m_points );
P002_MEMBER( SHAPES_TAG, SHAPE_LINE_CHAIN, SHAPES, m_shapes );
P002_MEMBER( ARCS_TAG, SHAPE_LINE_CHAIN, std::vector<SHAPE_ARC>, m_arcs );
P002_MEMBER( CLOSED_TAG, SHAPE_LINE_CHAIN, bool, m_closed );
P002_MEMBER( WIDTH_TAG, SHAPE_LINE_CHAIN, int, m_width );
P002_MEMBER( T_POINT_TAG, TRACKER, VECTOR2I, m_point );
P002_MEMBER( T_LAST_TAG, TRACKER, VECTOR2I, m_lastPoint );
P002_MEMBER( T_FIRST_TAG, TRACKER, VECTOR2I, m_firstPoint );
P002_MEMBER( T_FINISHED_TAG, TRACKER, bool, m_finished );
P002_MEMBER( T_STATE_TAG, TRACKER, int, m_state );
P002_MEMBER( T_COUNT_TAG, TRACKER, int, m_count );

// The private static SHAPE_IS_PT and SHAPES_ARE_PT (shape_line_chain.cpp:42-43).
struct IS_PT_TAG
{
    using TYPE = const ssize_t*;
    friend TYPE Get( IS_PT_TAG );
};
template struct MEMBER_ACCESS<IS_PT_TAG, &SHAPE_LINE_CHAIN::SHAPE_IS_PT>;

struct ARE_PT_TAG
{
    using TYPE = const std::pair<ssize_t, ssize_t>*;
    friend TYPE Get( ARE_PT_TAG );
};
template struct MEMBER_ACCESS<ARE_PT_TAG, &SHAPE_LINE_CHAIN::SHAPES_ARE_PT>;

const std::pair<ssize_t, ssize_t>& arePt()
{
    return *Get( ARE_PT_TAG() );
}


ssize_t isPt()
{
    return *Get( IS_PT_TAG() );
}

struct T_PROCESS_TAG
{
    using TYPE = bool ( TRACKER::* )( const VECTOR2I&, const VECTOR2I& );
    friend TYPE Get( T_PROCESS_TAG );
};
template struct MEMBER_ACCESS<T_PROCESS_TAG, &TRACKER::processVertex>;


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
    return static_cast<int>( v );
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


uint64_t readU64( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    const JSON& v = aInput.at( aName );
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        throw std::invalid_argument( "integer out of range" );
    return v.get<uint64_t>();
}


size_t readSlot( const JSON& aInput, const char* aName, size_t aCount )
{
    const int slot = readInt( aInput, aName );
    if( slot < 0 || size_t( slot ) >= aCount )
        throw std::invalid_argument( "invalid slot" );
    return size_t( slot );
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


const JSON& readArray( const JSON& aInput, const char* aName, size_t aLimit )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_array() || aInput.at( aName ).size() > aLimit )
        throw std::invalid_argument( std::string( "expected array: " ) + aName );
    return aInput.at( aName );
}


SEG readSeg( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_array() || aInput.at( aName ).size() != 2 )
        throw std::invalid_argument( "expected segment" );
    const VECTOR2I a = readPoint( aInput.at( aName )[0] );
    const VECTOR2I b = readPoint( aInput.at( aName )[1] );
    return SEG( a, b );
}


JSON point( const VECTOR2I& aValue )
{
    return JSON::array( { aValue.x, aValue.y } );
}


JSON bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


JSON boxJson( const BOX2I& aBox )
{
    return JSON{ { "pos", point( aBox.GetPosition() ) },
                 { "size", JSON::array( { aBox.GetSize().x, aBox.GetSize().y } ) } };
}


JSON chainState( const SHAPE_LINE_CHAIN& aChain )
{
    JSON points = JSON::array();
    for( const VECTOR2I& p : aChain.CPoints() )
        points.push_back( point( p ) );
    JSON shapes = JSON::array();
    for( const auto& [first, second] : aChain.CShapes() )
        shapes.push_back( JSON::array( { first, second } ) );
    JSON arcs = JSON::array();
    for( const SHAPE_ARC& arc : aChain.CArcs() )
    {
        arcs.push_back( JSON{ { "start", point( arc.GetP0() ) },
                              { "mid", point( arc.GetArcMid() ) },
                              { "end", point( arc.GetP1() ) },
                              { "width", arc.GetWidth() } } );
    }
    return JSON{ { "points", points },
                 { "shapes", shapes },
                 { "arcs", arcs },
                 { "closed", aChain.IsClosed() },
                 { "width", aChain.Width() },
                 { "cached_bbox", boxJson( *aChain.GetCachedBBox() ) } };
}


JSON intersectionJson( const std::optional<SHAPE_LINE_CHAIN::INTERSECTION>& aValue )
{
    if( !aValue )
        return nullptr;
    return JSON{ { "p", point( aValue->p ) },
                 { "index_our", aValue->index_our },
                 { "index_their", aValue->index_their },
                 { "is_corner_our", aValue->is_corner_our },
                 { "is_corner_their", aValue->is_corner_their },
                 { "valid", aValue->valid } };
}


// ---------------------------------------------------------------------------------------------
// Chains.

SHAPE_LINE_CHAIN buildChain( const JSON& aSpec )
{
    checkKeys( aSpec, { "points" }, { "shapes", "arcs", "closed", "width" } );
    std::vector<VECTOR2I> points;
    for( const JSON& p : readArray( aSpec, "points", POINTS ) )
        points.push_back( readPoint( p ) );

    SHAPES shapes;
    if( aSpec.contains( "shapes" ) )
    {
        for( const JSON& s : readArray( aSpec, "shapes", POINTS ) )
        {
            if( !s.is_array() || s.size() != 2 )
                throw std::invalid_argument( "expected shape pair" );
            shapes.emplace_back( readI64( s[0] ), readI64( s[1] ) );
        }
    }
    else
    {
        shapes.assign( points.size(), arePt() );
    }

    std::vector<SHAPE_ARC> arcs;
    if( aSpec.contains( "arcs" ) )
    {
        for( const JSON& a : readArray( aSpec, "arcs", ARCS ) )
        {
            checkKeys( a, { "start", "mid", "end", "width" } );
            const VECTOR2I start = readPoint( a, "start" );
            const VECTOR2I mid = readPoint( a, "mid" );
            const VECTOR2I end = readPoint( a, "end" );
            const int      width = readInt( a, "width" );
            guardUpdateValues( start, mid, end );
            arcs.emplace_back( start, mid, end, width );
        }
    }

    SHAPE_LINE_CHAIN chain;
    chain.*Get( POINTS_TAG() ) = std::move( points );
    chain.*Get( SHAPES_TAG() ) = std::move( shapes );
    chain.*Get( ARCS_TAG() ) = std::move( arcs );
    chain.*Get( CLOSED_TAG() ) = readBool( aSpec, "closed", false );
    chain.*Get( WIDTH_TAG() ) = readInt( aSpec, "width", 0 );
    return chain;
}


bool within( int64_t aValue, int64_t aLimit = DOMAIN )
{
    return aValue >= -aLimit && aValue <= aLimit;
}


bool within( const VECTOR2I& aPoint, int64_t aLimit = DOMAIN )
{
    return within( aPoint.x, aLimit ) && within( aPoint.y, aLimit );
}


// The verified domain of a call into a deferred body: an arc-free chain of plain points, one
// shape pair per point, every point within the limit.
void plainDomain( const SHAPE_LINE_CHAIN& aChain, int64_t aLimit = DOMAIN )
{
    if( aChain.ArcCount() != 0 || aChain.CShapes().size() != aChain.CPoints().size() )
        outside();
    for( const auto& shape : aChain.CShapes() )
        if( shape != arePt() )
            outside();
    for( const VECTOR2I& p : aChain.CPoints() )
        if( !within( p, aLimit ) )
            outside();
}


void pointDomain( const VECTOR2I& aPoint )
{
    if( !within( aPoint ) )
        outside();
}


// m_points[aIndex], m_shapes[aIndex] for size_t indices.
void pointIndex( const SHAPE_LINE_CHAIN& aChain, size_t aIndex )
{
    if( aIndex >= aChain.CPoints().size() )
        undefined();
}


void shapeIndex( const SHAPE_LINE_CHAIN& aChain, size_t aIndex )
{
    if( aIndex >= aChain.CShapes().size() )
        undefined();
}


// Arc( ArcIndex( aIndex ) ): ArcIndex reads m_shapes[aIndex] (IsSharedPt is false outside the
// shapes), and the ssize_t index converts to size_t.
void guardArcOf( const SHAPE_LINE_CHAIN& aChain, size_t aIndex )
{
    if( !aChain.IsSharedPt( aIndex ) )
        shapeIndex( aChain, aIndex );
    if( size_t( aChain.ArcIndex( aIndex ) ) >= aChain.CArcs().size() )
        undefined();
}


void guardArcStart( const SHAPE_LINE_CHAIN& aChain, size_t aIndex )
{
    if( !aChain.IsArcSegment( aIndex ) || aChain.IsSharedPt( aIndex ) )
        return;
    guardArcOf( aChain, aIndex );
    pointIndex( aChain, aIndex );
}


void guardArcEnd( const SHAPE_LINE_CHAIN& aChain, size_t aIndex )
{
    const size_t n = aChain.CPoints().size();
    size_t       prevIndex = aIndex - 1;

    if( aIndex == 0 )
        prevIndex = n - 1;
    else if( aIndex > n - 1 )
        return;

    if( !aChain.IsArcSegment( prevIndex ) || aChain.IsSharedPt( aIndex ) )
        return;
    guardArcOf( aChain, aIndex );
    pointIndex( aChain, aIndex );
}


// CPoint( int ): the index wraps once.
void guardCPoint( const SHAPE_LINE_CHAIN& aChain, int aIndex )
{
    const int n = aChain.PointCount();
    if( aIndex < 0 )
        aIndex += n;
    else if( aIndex >= n )
        aIndex -= n;
    if( aIndex < 0 || aIndex >= n )
        undefined();
}


// SEG::LineDistance's p, q, r and l (seg.cpp), as the accepted seg adapter guards them.
void guardCanonicalLine( const SEG& aSeg, int64_t& aP, int64_t& aQ, int64_t& aR, int64_t& aL )
{
    aP = int64_t( aSeg.A.y ) - aSeg.B.y;
    aQ = int64_t( aSeg.B.x ) - aSeg.A.x;
    const int64_t left = L( __int128( -aP ) * aSeg.A.x );
    const int64_t right = L( __int128( aQ ) * aSeg.A.y );
    aR = L( __int128( left ) - right );
    aL = L( __int128( L( __int128( aP ) * aP ) ) + L( __int128( aQ ) * aQ ) );
}


// LineDistance's det = p * aP.x + q * aP.y + r; rescale, isqrt and the int conversion of a
// distance below 2^32 are defined.
void guardLineDet( int64_t aP, int64_t aQ, int64_t aR, const VECTOR2I& aPoint )
{
    const int64_t x = L( __int128( aP ) * aPoint.x );
    const int64_t y = L( __int128( aQ ) * aPoint.y );
    L( __int128( L( __int128( x ) + y ) ) + aR );
}


void guardLineDistance( const SEG& aSeg, const VECTOR2I& aPoint )
{
    int64_t p, q, r, l;
    guardCanonicalLine( aSeg, p, q, r, l );
    guardLineDet( p, q, r, aPoint );
}


// SEG::Collinear (seg.h): CanonicalCoefs, then std::abs of each endpoint's int64_t value.
void guardSegCollinear( const SEG& aThis, const SEG& aSeg )
{
    const int64_t qa = int64_t( aThis.A.y ) - aThis.B.y;
    const int64_t qb = int64_t( aThis.B.x ) - aThis.A.x;
    const int64_t qc = L( __int128( L( __int128( -qa ) * aThis.A.x ) ) - L( __int128( qb ) * aThis.A.y ) );

    for( const VECTOR2I& p : { aSeg.A, aSeg.B } )
    {
        const int64_t x = L( __int128( p.x ) * qa );
        const int64_t y = L( __int128( p.y ) * qb );
        if( L( __int128( L( __int128( x ) + y ) ) + qc ) == INT64_MIN )
            undefined();
    }
}


// SEG::Contains( aP ) = SquaredDistance( aP ) <= 3.
bool guardedContains( const SEG& aSeg, const VECTOR2I& aP )
{
    guardSquaredDistance( aSeg, aP );
    oracle::kimath_log::PAUSE pause;
    return aSeg.Contains( aP );
}


void guardSelfIntersecting( const SHAPE_LINE_CHAIN& aChain )
{
    const int  segCount = aChain.SegmentCount();
    const int  ptCount = static_cast<int>( aChain.CPoints().size() );
    const bool closed = aChain.IsClosed();
    const auto& pts = aChain.CPoints();

    if( segCount < 2 )
        return;

    const auto endIdx = [ptCount]( int i ) { return i + 1 < ptCount ? i + 1 : 0; };

    for( int s1 = 0; s1 < segCount; s1++ )
    {
        const VECTOR2I& a1 = pts[s1];
        const VECTOR2I& b1 = pts[endIdx( s1 )];
        const int s1MinX = I( int64_t( std::min( a1.x, b1.x ) ) - 2 );
        const int s1MaxX = I( int64_t( std::max( a1.x, b1.x ) ) + 2 );
        const int s1MinY = I( int64_t( std::min( a1.y, b1.y ) ) - 2 );
        const int s1MaxY = I( int64_t( std::max( a1.y, b1.y ) ) + 2 );

        for( int s2 = s1 + 1; s2 < segCount; s2++ )
        {
            const VECTOR2I& a2 = pts[s2];
            const VECTOR2I& b2 = pts[endIdx( s2 )];

            if( s1MaxX < std::min( a2.x, b2.x ) || std::max( a2.x, b2.x ) < s1MinX )
                continue;
            if( s1MaxY < std::min( a2.y, b2.y ) || std::max( a2.y, b2.y ) < s1MinY )
                continue;

            const SEG seg1( a1, b1, s1 );

            if( s1 + 1 != s2 && guardedContains( seg1, a2 ) )
                return;
            if( guardedContains( seg1, b2 ) && !( closed && s1 == 0 && s2 == segCount - 1 ) )
                return;

            const SEG seg2( a2, b2, s2 );
            guardIntersects( seg1, seg2, true, false, true );
            if( seg1.Intersect( seg2, true ) )
                return;
        }
    }
}


// TestSegmentHit (trigo.cpp), in its evaluation order; returns the genuine result.
bool guardedTestSegmentHit( const VECTOR2I& aRef, const VECTOR2I& aStart, const VECTOR2I& aEnd,
                            int aDist )
{
    int            xmin = aStart.x, xmax = aEnd.x, ymin = aStart.y, ymax = aEnd.y;
    const VECTOR2I delta = subI( aStart, aRef );

    if( xmax < xmin )
        std::swap( xmax, xmin );
    if( ymax < ymin )
        std::swap( ymax, ymin );

    if( I( int64_t( ymin ) - aRef.y ) > aDist )
        return false;
    if( I( int64_t( aRef.y ) - ymax ) > aDist )
        return false;
    if( I( int64_t( xmin ) - aRef.x ) > aDist )
        return false;
    if( I( int64_t( aRef.x ) - xmax ) > aDist )
        return false;

    if( aStart.x == aEnd.x && aRef.y > ymin && aRef.y < ymax )
    {
        if( delta.x == INT_MIN )
            undefined();
        return std::abs( delta.x ) <= aDist;
    }

    if( aStart.y == aEnd.y && aRef.x > xmin && aRef.x < xmax )
    {
        if( delta.y == INT_MIN )
            undefined();
        return std::abs( delta.y ) <= aDist;
    }

    guardSquaredDistance( SEG( aStart, aEnd ), aRef );
    I( int64_t( aDist ) + 1 );
    oracle::kimath_log::PAUSE pause;
    return TestSegmentHit( aRef, aStart, aEnd, aDist );
}


// Simplify( aTolerance ): the guard replays the loop on the chain's own members (Simplify
// reads them only until it replaces them at the end).
void guardSimplify( const SHAPE_LINE_CHAIN& aChain, int aTolerance )
{
    if( aChain.PointCount() < 3 )
        return;

    const auto&  pts = aChain.CPoints();
    const size_t n = pts.size();
    const bool   closed = aChain.IsClosed();

    for( size_t start_idx = 0; start_idx < n; )
    {
        shapeIndex( aChain, start_idx );

        if( !closed && start_idx == n - 2 )
            break;

        size_t end_idx = ( start_idx + 2 ) % n;
        bool   can_simplify = true;

        while( can_simplify && end_idx != start_idx && ( end_idx > start_idx || closed ) )
        {
            for( size_t test_idx = ( start_idx + 1 ) % n; test_idx != end_idx; test_idx = ( test_idx + 1 ) % n )
            {
                shapeIndex( aChain, test_idx );

                if( aChain.CShapes()[test_idx].first != isPt() )
                {
                    can_simplify = false;
                    break;
                }

                if( !guardedTestSegmentHit( pts[test_idx], pts[start_idx], pts[end_idx], aTolerance ) )
                {
                    can_simplify = false;
                    break;
                }
            }

            if( can_simplify )
                end_idx = ( end_idx + 1 ) % n;
        }

        if( end_idx == ( start_idx + 2 ) % n )
        {
            ++start_idx;
        }
        else
        {
            const size_t new_start_idx = ( end_idx + n - 1 ) % n;
            if( new_start_idx <= start_idx )
                break;
            start_idx = new_start_idx;
        }
    }

    // m_shapes.back() is then read only after m_shapes[0] was: the shapes are not empty.
}


// The duplicate-vertex pass of RemoveDuplicatePoints and Simplify2's stage 1.
void guardUnique( const SHAPE_LINE_CHAIN& aChain, int aNp )
{
    const auto& pts = aChain.CPoints();
    const auto& shapes = aChain.CShapes();
    int         i = 0;

    while( i < aNp )
    {
        int j = i + 1;

        while( j < aNp && pts[i] == pts[j] )
        {
            shapeIndex( aChain, i );
            shapeIndex( aChain, j );
            if( !( shapes[i] == shapes[j] || shapes[i] == arePt()
                   || shapes[j] == arePt() ) )
                break;
            j++;
        }

        shapeIndex( aChain, i );
        if( shapes[i] == arePt() )
            shapeIndex( aChain, j - 1 );

        i = j;
    }
}


void guardSimplify2( const SHAPE_LINE_CHAIN& aChain, bool aRemoveColinear )
{
    const int np0 = aChain.PointCount();

    if( np0 < 4 )
        return;

    guardUnique( aChain, np0 );

    // The stage-1 result, from a genuine RemoveDuplicatePoints on a copy (the same pass).
    SHAPE_LINE_CHAIN copy( aChain );
    {
        oracle::kimath_log::PAUSE pause;
        copy.RemoveDuplicatePoints();
    }
    const auto& pts = copy.CPoints();
    const auto& shapes = copy.CShapes();
    const int   np = static_cast<int>( pts.size() );
    int         i = 0;

    while( i < np - 2 )
    {
        const VECTOR2I p0 = pts[i];
        int            n = i;

        if( aRemoveColinear && shapes[i] == arePt()
            && shapes[i + 1] == arePt() )
        {
            while( n < np - 2 )
            {
                const SEG line( p0, pts[n + 2] );
                guardLineDistance( line, pts[n + 1] );

                if( line.LineDistance( pts[n + 1] ) <= 1 )
                {
                    n++;
                    continue;
                }

                guardSegCollinear( line, SEG( p0, pts[n + 1] ) );
                if( !line.Collinear( SEG( p0, pts[n + 1] ) ) )
                    break;
                n++;
            }
        }

        if( n > i )
            i = n;
        if( n == np - 2 )
            return;
        i++;
    }
}


// Simplify on a copy, as CompareGeometry does, guarded; returns the simplified copy.
SHAPE_LINE_CHAIN guardedSimplified( const SHAPE_LINE_CHAIN& aChain )
{
    SHAPE_LINE_CHAIN copy( aChain );
    guardSimplify( copy, 0 );
    oracle::kimath_log::PAUSE pause;
    copy.Simplify();
    return copy;
}


void guardAbsDiff( int aA, int aB )
{
    if( I( int64_t( aA ) - aB ) == INT_MIN )
        undefined();
}


void guardCompareGeometry( const SHAPE_LINE_CHAIN& aThis, const SHAPE_LINE_CHAIN& aOther,
                           bool aCyclical, int aEpsilon )
{
    const SHAPE_LINE_CHAIN a = guardedSimplified( aThis );
    const SHAPE_LINE_CHAIN b = guardedSimplified( aOther );

    if( a.CPoints().size() != b.CPoints().size() )
        return;

    std::vector<VECTOR2I> av = a.CPoints(), bv = b.CPoints();

    if( aCyclical )
    {
        // The genuine body's sorts, reproduced with its comparator (the same libstdc++
        // std::sort, the same atan2), to find the compared pairs.
        const auto centroid = []( const std::vector<VECTOR2I>& pts )
        {
            double sx = 0.0, sy = 0.0;
            for( const auto& p : pts )
            {
                sx += p.x;
                sy += p.y;
            }
            return std::pair<double, double>( sx / pts.size(), sy / pts.size() );
        };
        const auto angleCmp = []( const std::pair<double, double>& c, const VECTOR2I& p1, const VECTOR2I& p2 )
        {
            double a1 = atan2( p1.y - c.second, p1.x - c.first );
            double a2 = atan2( p2.y - c.second, p2.x - c.first );
            return a1 < a2;
        };
        const auto ac = centroid( av ), bc = centroid( bv );
        std::sort( av.begin(), av.end(), [&]( const VECTOR2I& p1, const VECTOR2I& p2 ) { return angleCmp( ac, p1, p2 ); } );
        std::sort( bv.begin(), bv.end(), [&]( const VECTOR2I& p1, const VECTOR2I& p2 ) { return angleCmp( bc, p1, p2 ); } );
    }

    for( size_t i = 0; i < av.size(); i++ )
    {
        guardAbsDiff( av[i].x, bv[i].x );
        if( std::abs( av[i].x - bv[i].x ) > aEpsilon )
            return;
        guardAbsDiff( av[i].y, bv[i].y );
        if( std::abs( av[i].y - bv[i].y ) > aEpsilon )
            return;
    }
}


// SHAPE_LINE_CHAIN_BASE::EdgeContainingPoint before its segments: the threshold, then the
// single-point squared distance. Returns true when the body would reach GetSegment.
bool guardEdgeStart( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt, int aAccuracy )
{
    I( int64_t( aAccuracy ) + 1 );
    const size_t pointCount = aBase.GetPointCount();
    if( pointCount == 0 )
        return false;
    if( pointCount == 1 )
    {
        guardSquaredDistanceV( aBase.GetPoint( 0 ), aPt );
        return false;
    }
    return true;
}


// EdgeContainingPoint's segment loop over a base whose segments are not deferred (TRI).
void guardEdgeSegments( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt, int aAccuracy )
{
    const int64_t threshold = int64_t( aAccuracy ) + 1;
    for( size_t i = 0; i < aBase.GetSegmentCount(); i++ )
    {
        const SEG s = aBase.GetSegment( i );
        if( s.A == aPt || s.B == aPt )
            return;
        guardSquaredDistance( s, aPt );
        oracle::kimath_log::PAUSE pause;
        if( s.SquaredDistance( aPt ) <= threshold * threshold )
            return;
    }
}


// PointInside's ray loop; returns the genuine body's `inside` before the accuracy test.
bool guardRay( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt )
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


// The whole PointInside walk; `aSegmentsDeferred` names the chain whose GetSegment defers.
void guardPointInside( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt, int aAccuracy,
                       bool aUseBBoxCache, const SHAPE_LINE_CHAIN* aSegmentsDeferred )
{
    if( aUseBBoxCache && aBase.GetCachedBBox() && !aBase.GetCachedBBox()->Contains( aPt ) )
        return;
    if( !aBase.IsClosed() || aBase.GetPointCount() < 3 )
        return;
    if( guardRay( aBase, aPt ) || aAccuracy <= 1 )
        return;
    if( !guardEdgeStart( aBase, aPt, aAccuracy ) )
        return;
    if( aSegmentsDeferred )
    {
        plainDomain( *aSegmentsDeferred );
        pointDomain( aPt );
        return;
    }
    guardEdgeSegments( aBase, aPt, aAccuracy );
}


void guardEdgeContainingPoint( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt,
                               int aAccuracy, const SHAPE_LINE_CHAIN* aSegmentsDeferred )
{
    if( !guardEdgeStart( aBase, aPt, aAccuracy ) )
        return;
    if( aSegmentsDeferred )
    {
        plainDomain( *aSegmentsDeferred );
        pointDomain( aPt );
        return;
    }
    guardEdgeSegments( aBase, aPt, aAccuracy );
}


// ---------------------------------------------------------------------------------------------
// POINT_INSIDE_TRACKER.

// processVertex's int differences, in the order its branches evaluate them.
void guardProcessVertex( const TRACKER& aTracker, const VECTOR2I& ip, const VECTOR2I& ipNext )
{
    const VECTOR2I m = aTracker.*Get( T_POINT_TAG() );

    if( ipNext.y == m.y
        && ( ipNext.x == m.x || ( ip.y == m.y && ( ( ipNext.x > m.x ) == ( ip.x < m.x ) ) ) ) )
        return;

    if( ( ip.y < m.y ) == ( ipNext.y < m.y ) )
        return;

    if( ( ip.x >= m.x && ipNext.x <= m.x ) || ( ip.x < m.x && ipNext.x > m.x ) )
    {
        I( int64_t( ip.x ) - m.x );
        I( int64_t( ipNext.y ) - m.y );
        I( int64_t( ipNext.x ) - m.x );
        I( int64_t( ip.y ) - m.y );
    }
}


void guardAddPolyline( const TRACKER& aTracker, const SHAPE_LINE_CHAIN& aPolyline )
{
    TRACKER copy( aTracker );

    if( !( copy.*Get( T_COUNT_TAG() ) ) )
    {
        guardCPoint( aPolyline, 0 );
        copy.*Get( T_LAST_TAG() ) = aPolyline.CPoint( 0 );
        copy.*Get( T_FIRST_TAG() ) = aPolyline.CPoint( 0 );
    }

    copy.*Get( T_COUNT_TAG() ) = I( int64_t( copy.*Get( T_COUNT_TAG() ) ) + aPolyline.PointCount() );

    for( int i = 1; i < aPolyline.PointCount(); i++ )
    {
        const VECTOR2I& p = aPolyline.CPoint( i );
        guardProcessVertex( copy, copy.*Get( T_LAST_TAG() ), p );

        if( !( copy.*Get( T_PROCESS_TAG() ) )( copy.*Get( T_LAST_TAG() ), p ) )
            return;

        copy.*Get( T_LAST_TAG() ) = p;
    }
}


JSON trackerState( const TRACKER& aTracker )
{
    return JSON{ { "point", point( aTracker.*Get( T_POINT_TAG() ) ) },
                 { "last_point", point( aTracker.*Get( T_LAST_TAG() ) ) },
                 { "first_point", point( aTracker.*Get( T_FIRST_TAG() ) ) },
                 { "finished", aTracker.*Get( T_FINISHED_TAG() ) },
                 { "state", aTracker.*Get( T_STATE_TAG() ) },
                 { "count", aTracker.*Get( T_COUNT_TAG() ) } };
}


JSON runTracker( std::vector<SHAPE_LINE_CHAIN>& aChains, const JSON& aCall )
{
    checkKeys( aCall, { "call", "point", "ops" } );
    TRACKER tracker( readPoint( aCall, "point" ) );
    JSON    replies = JSON::array();

    for( const JSON& op : readArray( aCall, "ops", OPS ) )
    {
        const std::string name = readText( op, "op" );
        if( name == "add" )
        {
            checkKeys( op, { "op", "b" } );
            const SHAPE_LINE_CHAIN& polyline = aChains[readSlot( op, "b", aChains.size() )];
            guardAddPolyline( tracker, polyline );
            tracker.AddPolyline( polyline );
            replies.push_back( nullptr );
        }
        else if( name == "is_inside" )
        {
            checkKeys( op, { "op" } );
            guardProcessVertex( tracker, tracker.*Get( T_LAST_TAG() ), tracker.*Get( T_FIRST_TAG() ) );
            replies.push_back( tracker.IsInside() );
        }
        else
        {
            throw std::invalid_argument( "unknown op" );
        }
    }

    return JSON{ { "replies", replies }, { "state", trackerState( tracker ) } };
}


// ---------------------------------------------------------------------------------------------
// SHAPE_LINE_CHAIN_BASE on a TRI.

JSON runTri( const JSON& aCall, const std::string& aName )
{
    checkKeys( aCall, { "call", "vertices", "point" }, { "accuracy", "use_bbox_cache" } );
    const JSON& v = readArray( aCall, "vertices", 3 );
    if( v.size() != 3 )
        throw std::invalid_argument( "expected triangle" );

    TPOLY poly( 0 );
    for( const JSON& p : v )
        poly.AddVertex( readPoint( p ) );

    const TRI      tri( 0, 1, 2, &poly );
    const VECTOR2I pt = readPoint( aCall, "point" );
    const int      accuracy = readInt( aCall, "accuracy", 0 );
    const SHAPE_LINE_CHAIN_BASE& base = tri;

    if( aName == "tri_point_inside" )
    {
        const bool cache = readBool( aCall, "use_bbox_cache", false );
        guardPointInside( base, pt, accuracy, cache, nullptr );
        return base.SHAPE_LINE_CHAIN_BASE::PointInside( pt, accuracy, cache );
    }

    if( aCall.contains( "use_bbox_cache" ) )
        throw std::invalid_argument( "unexpected or missing field" );

    guardEdgeContainingPoint( base, pt, accuracy, nullptr );
    if( aName == "tri_point_on_edge" )
        return base.PointOnEdge( pt, accuracy );
    return base.EdgeContainingPoint( pt, accuracy );
}


// ---------------------------------------------------------------------------------------------
// Calls on a chain.

JSON chainCall( std::vector<SHAPE_LINE_CHAIN>& aChains, const JSON& aCall, const std::string& aName )
{
    const size_t      a = readSlot( aCall, "a", aChains.size() );
    SHAPE_LINE_CHAIN& c = aChains[a];
    const auto        plain = [&]() { checkKeys( aCall, { "call", "a" } ); };
    const auto        other = [&]( const char* aKey ) -> SHAPE_LINE_CHAIN&
    {
        return aChains[readSlot( aCall, aKey, aChains.size() )];
    };

    if( aName == "is_shared_pt" || aName == "is_pt_on_arc" || aName == "is_arc_segment"
        || aName == "is_arc_start" || aName == "is_arc_end" )
    {
        checkKeys( aCall, { "call", "a", "index" } );
        const uint64_t i = readU64( aCall, "index" );
        if( aName == "is_shared_pt" )
            return c.IsSharedPt( i );
        if( aName == "is_pt_on_arc" )
            return c.IsPtOnArc( i );
        if( aName == "is_arc_segment" )
            return c.IsArcSegment( i );
        if( aName == "is_arc_start" )
        {
            guardArcStart( c, i );
            return c.IsArcStart( i );
        }
        guardArcEnd( c, i );
        return c.IsArcEnd( i );
    }
    if( aName == "clone" )
    {
        plain();
        const std::unique_ptr<SHAPE> copy( c.Clone() );
        return chainState( static_cast<const SHAPE_LINE_CHAIN&>( *copy ) );
    }
    if( aName == "check_clearance" )
    {
        checkKeys( aCall, { "call", "a", "point", "dist" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      dist = readInt( aCall, "dist" );
        if( c.PointCount() >= 2 )
        {
            plainDomain( c );
            pointDomain( p );
        }
        return c.CheckClearance( p, dist );
    }
    if( aName == "self_intersecting" )
    {
        plain();
        guardSelfIntersecting( c );
        return intersectionJson( c.SelfIntersecting() );
    }
    if( aName == "self_intersecting_with_arcs" )
    {
        plain();
        // ArcIndex( 0 ), then Arc( arci ) before the first deferred call (NextShape, or CSegment
        // for a plain point).
        if( !c.IsSharedPt( 0 ) )
            shapeIndex( c, 0 );
        const ssize_t arci = c.ArcIndex( 0 );
        if( arci != -1 && size_t( arci ) >= c.CArcs().size() )
            undefined();
        if( arci != -1 )
            outside();
        plainDomain( c );
        return intersectionJson( c.SelfIntersectingWithArcs() );
    }
    if( aName == "nearest_point" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "allow_internal" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const bool     allow = readBool( aCall, "allow_internal", true );
        if( c.PointCount() != 0 )
        {
            plainDomain( c );
            pointDomain( p );
        }
        return point( c.NearestPoint( p, allow ) );
    }
    if( aName == "nearest_point_seg" )
    {
        checkKeys( aCall, { "call", "a", "seg", "dist" } );
        const SEG seg = readSeg( aCall, "seg" );
        int       dist = readInt( aCall, "dist" );
        for( int i = 0; i < c.PointCount(); i++ )
            guardLineDistance( seg, c.CPoint( i ) );
        const VECTOR2I nearest = c.NearestPoint( seg, dist );
        return JSON{ { "point", point( nearest ) }, { "dist", dist } };
    }
    if( aName == "nearest_segment" )
    {
        checkKeys( aCall, { "call", "a", "point" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        if( c.SegmentCount() != 0 )
        {
            plainDomain( c );
            pointDomain( p );
        }
        return c.NearestSegment( p );
    }
    if( aName == "format" )
    {
        checkKeys( aCall, { "call", "a" }, { "cplusplus" } );
        return c.Format( readBool( aCall, "cplusplus", true ) );
    }
    if( aName == "compare_geometry" )
    {
        checkKeys( aCall, { "call", "a", "b" }, { "cyclical", "epsilon" } );
        const SHAPE_LINE_CHAIN& b = other( "b" );
        const bool              cyclical = readBool( aCall, "cyclical", false );
        const int               epsilon = readInt( aCall, "epsilon", 0 );
        guardCompareGeometry( c, b, cyclical, epsilon );
        return c.CompareGeometry( b, cyclical, epsilon );
    }
    if( aName == "intersects" )
    {
        checkKeys( aCall, { "call", "a", "b" } );
        const SHAPE_LINE_CHAIN& b = other( "b" );
        plainDomain( c );
        plainDomain( b );
        return c.Intersects( b );
    }
    if( aName == "point_along" )
    {
        checkKeys( aCall, { "call", "a", "length" } );
        const int length = readInt( aCall, "length" );
        if( length == 0 )
            guardCPoint( c, 0 );
        else if( c.SegmentCount() == 0 )
            pointIndex( c, size_t( c.PointCount() ) - 1 );
        else
        {
            plainDomain( c );
            if( !within( length ) )
                outside();
        }
        return point( c.PointAlong( length ) );
    }
    if( aName == "area" )
    {
        checkKeys( aCall, { "call", "a" }, { "absolute" } );
        return bits( c.Area( readBool( aCall, "absolute", true ) ) );
    }
    if( aName == "remove_duplicate_points" || aName == "simplify2" )
    {
        if( aName == "simplify2" )
            checkKeys( aCall, { "call", "a" }, { "remove_colinear" } );
        else
            plain();
        const bool removeColinear = readBool( aCall, "remove_colinear", true );

        const auto& pts = c.CPoints();
        if( c.PointCount() == 3 && ( pts[0] == pts[1] || pts[1] == pts[2] ) )
            plainDomain( c ); // Remove( 1 )
        else if( c.PointCount() > 3 && aName == "remove_duplicate_points" )
            guardUnique( c, c.PointCount() );
        else if( c.PointCount() > 3 )
            guardSimplify2( c, removeColinear );

        if( aName == "simplify2" )
            return &c.Simplify2( removeColinear ) == &c;
        c.RemoveDuplicatePoints();
        return nullptr;
    }
    if( aName == "simplify" )
    {
        checkKeys( aCall, { "call", "a" }, { "tolerance" } );
        const int tolerance = readInt( aCall, "tolerance", 0 );
        guardSimplify( c, tolerance );
        c.Simplify( tolerance );
        return nullptr;
    }
    if( aName == "split" )
    {
        checkKeys( aCall, { "call", "a", "start", "end", "pre", "mid", "post" } );
        const VECTOR2I start = readPoint( aCall, "start" );
        const VECTOR2I end = readPoint( aCall, "end" );
        const size_t   pre = readSlot( aCall, "pre", aChains.size() );
        const size_t   mid = readSlot( aCall, "mid", aChains.size() );
        const size_t   post = readSlot( aCall, "post", aChains.size() );
        // A harness limit: the Rust borrows cannot alias the chain and its outputs.
        if( pre == a || mid == a || post == a || pre == mid || pre == post || mid == post )
            throw std::invalid_argument( "aliased chains" );
        plainDomain( c );
        pointDomain( start );
        pointDomain( end );
        c.Split( start, end, aChains[pre], aChains[mid], aChains[post] );
        return nullptr;
    }
    if( aName == "offset_line" )
    {
        checkKeys( aCall, { "call", "a", "amount", "corner", "max_error", "left", "right" }, { "simplify" } );
        const int    amount = readInt( aCall, "amount" );
        const int    corner = readInt( aCall, "corner" );
        const int    maxError = readInt( aCall, "max_error" );
        const size_t left = readSlot( aCall, "left", aChains.size() );
        const size_t right = readSlot( aCall, "right", aChains.size() );
        const bool   simplify = readBool( aCall, "simplify", false );
        if( left == a || right == a || left == right )
            throw std::invalid_argument( "aliased chains" );
        if( c.PointCount() >= 2 )
        {
            plainDomain( c, OFFSET_DOMAIN );
            if( c.PointCount() > 8 || amount < 1 || amount > OFFSET_DOMAIN || maxError < 1
                || maxError > OFFSET_DOMAIN || corner < 0 || corner > 4 )
                outside();
        }
        return c.OffsetLine( amount, static_cast<CORNER_STRATEGY>( corner ), maxError, aChains[left],
                             aChains[right], simplify );
    }
    if( aName == "transform_to_polygon" )
    {
        checkKeys( aCall, { "call", "a", "error", "error_loc" } );
        const int         error = readInt( aCall, "error" );
        const std::string loc = readText( aCall, "error_loc" );
        if( loc != "outside" && loc != "inside" )
            throw std::invalid_argument( "unknown error location" );
        SHAPE_POLY_SET buffer;
        c.TransformToPolygon( buffer, error, loc == "outside" ? ERROR_OUTSIDE : ERROR_INSIDE );
        return JSON{ { "outline_count", buffer.OutlineCount() } };
    }
    if( aName == "base_point_inside" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "accuracy", "use_bbox_cache" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      accuracy = readInt( aCall, "accuracy", 0 );
        const bool     cache = readBool( aCall, "use_bbox_cache", false );
        guardPointInside( c, p, accuracy, cache, &c );
        return c.SHAPE_LINE_CHAIN_BASE::PointInside( p, accuracy, cache );
    }
    if( aName == "base_point_on_edge" || aName == "base_edge_containing_point" )
    {
        checkKeys( aCall, { "call", "a", "point" }, { "accuracy" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const int      accuracy = readInt( aCall, "accuracy", 0 );
        guardEdgeContainingPoint( c, p, accuracy, &c );
        if( aName == "base_point_on_edge" )
            return c.PointOnEdge( p, accuracy );
        return c.EdgeContainingPoint( p, accuracy );
    }
    if( aName == "generate_bbox_cache" )
    {
        plain();
        if( !c.CPoints().empty() )
        {
            VECTOR2I lo = c.CPoints()[0], hi = lo;
            for( const VECTOR2I& p : c.CPoints() )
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

    std::vector<SHAPE_LINE_CHAIN> chains;
    for( const JSON& spec : specs )
        chains.push_back( buildChain( spec ) );

    JSON replies = JSON::array();

    for( const JSON& call : calls )
    {
        const std::string name = readText( call, "call" );
        if( name == "tracker" )
            replies.push_back( runTracker( chains, call ) );
        else if( name == "tri_point_inside" || name == "tri_point_on_edge"
                 || name == "tri_edge_containing_point" )
            replies.push_back( runTri( call, name ) );
        else
            replies.push_back( chainCall( chains, call, name ) );
    }

    JSON states = JSON::array();
    for( const SHAPE_LINE_CHAIN& chain : chains )
        states.push_back( chainState( chain ) );

    return JSON{ { "replies", replies }, { "chains", states } };
}
} // namespace


namespace oracle
{
void RegisterShapeLineChainSourceP002( REGISTRY& aRegistry )
{
    aRegistry.Add( P002_UNIT, "geometry/shape_line_chain.cpp", kimath_log::Logged<run> );
}
} // namespace oracle
