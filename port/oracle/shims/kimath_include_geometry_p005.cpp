// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned shape_poly_set.h and shape_poly_tri_index.h inline bodies (unit
// libs.kimath.include.geometry.application.ui.p005), compiled unchanged into this adapter and
// calling, through them, the genuine kimath library (shape_poly_set.cpp, shape_line_chain.cpp,
// shape_collisions.cpp) and the pinned packed R-tree header.
//
// A request is a program of steps over three polygon sets, three free-standing
// TRIANGULATED_POLYGONs, four vertex iterators and four segment iterators. The adapter decodes
// 32-bit points, applies the genuine bodies and encodes every observable value exactly; it never
// computes a reply itself. Before each step a guard walks the pinned evaluation and refuses the
// request when it would reach undefined behaviour (signed overflow, an index outside a vector or
// deque, a null TRI parent, an iterator whose set was destroyed, a null TRIANGULATION_INDEX).
//
// The protected m_polys, m_triangulatedPolys and m_triIndex are reached through a derived
// class, as SHAPE_POLY_SET's own out-of-line members fill them: a polygon is appended, a
// triangulation installed (each TRIANGULATED_POLYGON built by its constructor, SetVertices and
// SetTriangles) and the index built with the inline TRIANGULATION_INDEX constructor.
//
// Calls into out-of-line bodies the Rust port defers are accepted only inside a verified domain,
// and anything else is refused as "outside the verified domain" before the call: every
// coordinate, amount, clearance and radius within 2^20 (SquaredDistance: every point and the
// query within 2^30 - 1), a max error in [1, 2^20], every chain arc-free (all chains here are),
// SetClosed only on chains whose first and last points differ (mergeFirstLastPointIfNeeded then
// leaves them unchanged), the segment iterator's Get with an index Segment's wxCHECK accepts,
// Refine on at most one triangle (which returns at once), the triangulation's indices valid
// wherever a callee dereferences them, and CacheTriangulation only where no outline is left to
// triangulate (an empty set, or a simplified set whose contours have at most two points): an
// outline it triangulates constructs a POLYGON_TRIANGULATION, which reads ADVANCED_CFG, and the
// shared oracle does not provide it. Subset's own undefined domain (an index outside the set),
// SquaredDistance's and the simplifying CacheTriangulation's (a polygon without contours) are
// replayed exactly.
//
// A failed wxCHECK in TRI::GetPoint or TRI::GetSegment, the wxASSERT_MSG of SquaredDistance with
// aOutlineOnly and the wxCHECK of SHAPE_LINE_CHAIN::Segment that SquaredDistance reaches on a
// contour without segments (deferred callees) call wxOnAssert; the calls are recorded around the
// process's assertion handler and returned with the reply.
#include "registry.h"
#include <geometry/corner_strategy.h>
#include <geometry/seg.h>
#include <geometry/shape.h>
#include <geometry/shape_circle.h>
#include <geometry/shape_line_chain.h>
#include <geometry/shape_poly_set.h>
#include <geometry/shape_poly_tri_index.h>
#include <math/box2.h>
#include <wx/debug.h>
#include <wx/string.h>
#include <algorithm>
#include <array>
#include <bit>
#include <climits>
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <deque>
#include <iomanip>
#include <limits>
#include <locale>
#include <memory>
#include <optional>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <variant>
#include <vector>

namespace
{
using oracle::JSON;
using TPOLY = SHAPE_POLY_SET::TRIANGULATED_POLYGON;
using TRI = SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI;
using TPOLYS = std::vector<std::unique_ptr<TPOLY>>;

constexpr const char* P005_UNIT = "libs.kimath.include.geometry.application.ui.p005";
constexpr int64_t     DOMAIN = int64_t( 1 ) << 20;
constexpr int64_t     DIST_BOUND = ( int64_t( 1 ) << 30 ) - 1;
constexpr int         SETS = 3;
constexpr int         TPS = 3;
constexpr int         ITERS = 4;
constexpr size_t      STEPS = 128;
constexpr size_t      ITEMS = 64;

[[noreturn]] void undefined()
{
    throw std::invalid_argument( "undefined p005 operation" );
}


[[noreturn]] void outside()
{
    throw std::invalid_argument( "outside the verified domain" );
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
    if( !aValue.is_number_integer()
        || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > uint64_t( INT_MAX ) ) )
        throw std::invalid_argument( "integer out of range" );
    const int64_t v = aValue.get<int64_t>();
    if( v < INT_MIN || v > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return static_cast<int>( v );
}


int readInt( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return readInt( aInput.at( aName ) );
}


int readSlot( const JSON& aInput, const char* aName, int aCount )
{
    const int slot = readInt( aInput, aName );
    if( slot < 0 || slot >= aCount )
        throw std::invalid_argument( "invalid slot" );
    return slot;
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
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_array()
        || aInput.at( aName ).size() > aLimit )
        throw std::invalid_argument( std::string( "expected array: " ) + aName );
    return aInput.at( aName );
}


std::vector<VECTOR2I> readPoints( const JSON& aInput, const char* aName )
{
    std::vector<VECTOR2I> points;
    for( const JSON& p : readArray( aInput, aName, ITEMS ) )
        points.push_back( readPoint( p ) );
    return points;
}


std::vector<TRI> readTris( const JSON& aInput, const char* aName )
{
    std::vector<TRI> tris;
    for( const JSON& t : readArray( aInput, aName, ITEMS ) )
    {
        if( !t.is_array() || t.size() != 3 )
            throw std::invalid_argument( "expected triangle" );
        tris.emplace_back( readInt( t[0] ), readInt( t[1] ), readInt( t[2] ) );
    }
    return tris;
}


BOX2I readBox( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    const JSON& v = aInput.at( aName );
    checkKeys( v, { "pos", "size" } );
    const VECTOR2I pos = readPoint( v, "pos" );
    const VECTOR2I size = readPoint( v, "size" );
    // BOX2's constructor, Normalize, GetRight and GetBottom work in int64_t and narrow modulo
    // 2^32 (KiCheckedCast on Linux): defined for every int position and size.
    return BOX2I( pos, VECTOR2L( size.x, size.y ) );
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


JSON segJson( const SEG& aSeg )
{
    return JSON{ { "a", point( aSeg.A ) }, { "b", point( aSeg.B ) }, { "index", aSeg.Index() } };
}


JSON chainJson( const SHAPE_LINE_CHAIN& aChain )
{
    JSON points = JSON::array();
    for( const VECTOR2I& p : aChain.CPoints() )
        points.push_back( point( p ) );
    return JSON{ { "points", points }, { "closed", aChain.IsClosed() } };
}


JSON polygonJson( const SHAPE_POLY_SET::POLYGON& aPolygon )
{
    JSON out = JSON::array();
    for( const SHAPE_LINE_CHAIN& chain : aPolygon )
        out.push_back( chainJson( chain ) );
    return out;
}


JSON tpolyJson( const TPOLY& aPoly )
{
    JSON vertices = JSON::array();
    for( const VECTOR2I& v : aPoly.Vertices() )
        vertices.push_back( point( v ) );
    JSON tris = JSON::array();
    for( const TRI& t : aPoly.Triangles() )
    {
        // Every stored triangle's parent is its container; anything else is a harness fault.
        if( t.parent != &aPoly )
            throw std::logic_error( "triangle parent is not its container" );
        tris.push_back( JSON::array( { t.a, t.b, t.c } ) );
    }
    return JSON{ { "source", aPoly.GetSourceOutlineIndex() },
                 { "vertices", vertices },
                 { "triangles", tris } };
}


// ---------------------------------------------------------------------------------------------
// Guards.

int I( int64_t aValue )
{
    if( aValue < INT_MIN || aValue > INT_MAX )
        undefined();
    return static_cast<int>( aValue );
}


bool within( int64_t aValue )
{
    return aValue >= -DOMAIN && aValue <= DOMAIN;
}


bool within( const VECTOR2I& aPoint )
{
    return within( aPoint.x ) && within( aPoint.y );
}


// container[aIndex] with an int converted to size_type.
template <typename C>
void index( const C& aContainer, int64_t aIndex )
{
    if( aIndex < 0 || static_cast<uint64_t>( aIndex ) >= aContainer.size() )
        undefined();
}


// m_points[i] for a CPoint index (p004's guard).
void guardCPoint( const SHAPE_LINE_CHAIN& aChain, int aIndex )
{
    const int count = aChain.PointCount();
    int       idx = aIndex;
    if( idx < 0 )
        idx += count;
    else if( idx >= count )
        idx -= count;
    if( idx < 0 || idx >= count )
        undefined();
}


// Segment( aIndex ): the wxCHECK accepts an adjusted index in [0, SegmentCount()).
void segmentDomain( const SHAPE_LINE_CHAIN& aChain, int aIndex )
{
    const int segCount = aChain.SegmentCount();
    const int idx = aIndex < 0 ? aIndex + segCount : aIndex;
    if( idx < 0 || idx >= segCount )
        outside();
}


void polysDomain( const std::vector<SHAPE_POLY_SET::POLYGON>& aPolys )
{
    for( const SHAPE_POLY_SET::POLYGON& poly : aPolys )
        for( const SHAPE_LINE_CHAIN& chain : poly )
            for( const VECTOR2I& p : chain.CPoints() )
                if( !within( p ) )
                    outside();
}


// SquaredDistance( aPoint ) visits every polygon in order; without polygons it reads nothing.
// Each reads its outline (m_polys[i][0], undefined on a polygon without contours), tests the
// point against the outline and holes (SHAPE_LINE_CHAIN::PointInside with accuracy 1: no
// configuration, no bounding-box cache) and otherwise measures SEG::SquaredDistance to the
// segments, with holes, from SHAPE_LINE_CHAIN::Segment until one is at distance 0. A contour
// without segments reaches Segment's defined wxCHECK fallback (the last point as a degenerate
// segment, or the origin), which the recorder reports. Every coordinate of the set and the query
// within 2^30 - 1 is sufficient for that arithmetic: every int difference fits, PointInside's int
// rescale numerator and rounding term fit int64 (its quotient narrows to int, defined in C++20),
// and SEG's dot products and squared norms stay below 8 * B^2 < 2^63.
void distanceDomain( const std::vector<SHAPE_POLY_SET::POLYGON>& aPolys, const VECTOR2I& aPoint )
{
    if( aPolys.empty() )
        return;

    for( const SHAPE_POLY_SET::POLYGON& poly : aPolys )
        if( poly.empty() )
            undefined();

    auto bounded = []( const VECTOR2I& aP )
    {
        return std::abs( int64_t( aP.x ) ) <= DIST_BOUND && std::abs( int64_t( aP.y ) ) <= DIST_BOUND;
    };

    if( !bounded( aPoint ) )
        outside();

    for( const SHAPE_POLY_SET::POLYGON& poly : aPolys )
        for( const SHAPE_LINE_CHAIN& chain : poly )
            for( const VECTOR2I& p : chain.CPoints() )
                if( !bounded( p ) )
                    outside();
}


// CacheTriangulation( aSimplify ) on a nonempty set. Without simplification its loop triangulates
// every outline through a POLYGON_TRIANGULATION, whose constructor reads ADVANCED_CFG. With it,
// the method copies the set and simplifies the copy: splitCollinearOutlines reads each polygon's
// outline (m_polys[i][0], undefined on a polygon without contours) and has nothing to split in an
// outline of at most two points, and the Clipper2 union of contours of at most two points (within
// the domain) encloses no area, so no outline is left, the loop never runs and no configuration
// is read. Polygons are checked in that order; anything else is outside the verified domain.
void cacheDomain( const std::vector<SHAPE_POLY_SET::POLYGON>& aPolys, bool aSimplify )
{
    if( aPolys.empty() )
        return;

    if( !aSimplify )
        outside();

    for( const SHAPE_POLY_SET::POLYGON& poly : aPolys )
    {
        if( poly.empty() )
            undefined();

        for( const SHAPE_LINE_CHAIN& chain : poly )
        {
            if( chain.PointCount() > 2 )
                outside();

            for( const VECTOR2I& p : chain.CPoints() )
                if( !within( p ) )
                    outside();
        }
    }
}


// The triangulation a callee dereferences: every index valid, every vertex within the domain.
void triangulationDomain( const TPOLYS& aPolys )
{
    for( const std::unique_ptr<TPOLY>& poly : aPolys )
    {
        for( const VECTOR2I& v : poly->Vertices() )
            if( !within( v ) )
                outside();
        for( const TRI& t : poly->Triangles() )
            for( int i : { t.a, t.b, t.c } )
                if( i < 0 || static_cast<size_t>( i ) >= poly->GetVertexCount() )
                    outside();
    }
}


// ---------------------------------------------------------------------------------------------
// Protected members, reached through a derived class's member pointers.

struct SET_ACCESS : SHAPE_POLY_SET
{
    static std::vector<POLYGON>& Polys( SHAPE_POLY_SET& aSet ) { return aSet.*&SET_ACCESS::m_polys; }

    static TPOLYS& Tris( SHAPE_POLY_SET& aSet ) { return aSet.*&SET_ACCESS::m_triangulatedPolys; }

    static std::unique_ptr<TRIANGULATION_INDEX>& Index( SHAPE_POLY_SET& aSet )
    {
        return aSet.*&SET_ACCESS::m_triIndex;
    }
};


JSON setJson( SHAPE_POLY_SET& aSet )
{
    JSON polys = JSON::array();
    for( const SHAPE_POLY_SET::POLYGON& poly : aSet.CPolygons() )
        polys.push_back( polygonJson( poly ) );
    JSON tris = JSON::array();
    for( const std::unique_ptr<TPOLY>& poly : SET_ACCESS::Tris( aSet ) )
        tris.push_back( tpolyJson( *poly ) );
    return JSON{ { "polys", polys },
                 { "triangulation", tris },
                 { "index", aSet.TriangulationIndex() != nullptr } };
}


// ---------------------------------------------------------------------------------------------
// The assertion recorder.

/// The wxOnAssert calls of the current request, and the handler the recorder wraps.
JSON*             g_assertions = nullptr;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc, const wxString& aCond,
                      const wxString& aMsg )
{
    if( g_assertions )
    {
        // TRI's wxCHECKs, the wxASSERT_MSG of a shape_poly_set.cpp callee (SquaredDistance with
        // aOutlineOnly) and the wxCHECK of SHAPE_LINE_CHAIN::Segment, which SquaredDistance
        // reaches on a contour without segments: only cases the Rust port defers reach the
        // latter two.
        if( !aFile.EndsWith( wxS( "geometry/shape_poly_set.h" ) )
            && !aFile.EndsWith( wxS( "geometry/shape_poly_set.cpp" ) )
            && !aFile.EndsWith( wxS( "geometry/shape_line_chain.cpp" ) ) )
            throw std::logic_error( "unexpected wx assertion site" );

        g_assertions->push_back( JSON{ { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one request, and only if a handler
/// is installed (wxCHECK calls wxOnAssert only then).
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


// ---------------------------------------------------------------------------------------------
// Program state.

struct SET_SLOT
{
    std::unique_ptr<SHAPE_POLY_SET> set;
    int                             generation = 0;
};


/// A vertex iterator, the set it was made from (and that set's generation), and its fixed
/// m_lastPolygon and m_iterateHoles (known from the factory; GetIndex() reads the rest).
struct ITER_SLOT
{
    std::optional<std::variant<SHAPE_POLY_SET::ITERATOR, SHAPE_POLY_SET::CONST_ITERATOR>> it;
    int  set = 0;
    int  generation = 0;
    int  last = 0;
    bool holes = false;
};


struct SEG_SLOT
{
    std::optional<std::variant<SHAPE_POLY_SET::SEGMENT_ITERATOR, SHAPE_POLY_SET::CONST_SEGMENT_ITERATOR>> it;
    int  set = 0;
    int  generation = 0;
    int  last = 0;
    bool holes = false;
};


struct STATE
{
    std::array<SET_SLOT, SETS>                  sets;
    std::array<std::unique_ptr<TPOLY>, TPS>     tps;
    std::array<ITER_SLOT, ITERS>                its;
    std::array<SEG_SLOT, ITERS>                 sis;
};


SHAPE_POLY_SET& setOf( STATE& aState, const JSON& aStep )
{
    return *aState.sets[readSlot( aStep, "set", SETS )].set;
}


TPOLY& tpOf( STATE& aState, const JSON& aStep, const char* aName = "tp" )
{
    std::unique_ptr<TPOLY>& tp = aState.tps[readSlot( aStep, aName, TPS )];
    if( !tp )
        throw std::invalid_argument( "empty slot" );
    return *tp;
}


SHAPE_LINE_CHAIN makeChain( const std::vector<VECTOR2I>& aPoints, bool aClosed )
{
    SHAPE_LINE_CHAIN chain;
    for( const VECTOR2I& p : aPoints )
        chain.Append( p );
    if( aClosed )
    {
        if( chain.PointCount() > 1 && chain.CPoint( 0 ) == chain.CLastPoint() )
            outside();
        chain.SetClosed( true );
    }
    return chain;
}


SHAPE_POLY_SET::POLYGON readPolygon( const JSON& aStep )
{
    SHAPE_POLY_SET::POLYGON polygon;
    const JSON& contours = readArray( aStep, "contours", 8 );
    for( const JSON& c : contours )
    {
        checkKeys( c, { "points" }, { "closed" } );
        const bool closed = c.contains( "closed" ) ? readBool( c, "closed" ) : false;
        polygon.push_back( makeChain( readPoints( c, "points" ), closed ) );
    }
    return polygon;
}


// ---------------------------------------------------------------------------------------------
// TRI.

// parent->m_vertices[i]: a null parent or an index outside the deque is undefined.
const VECTOR2I& vertexGuard( const TRI& aTri, int aIndex )
{
    if( !aTri.parent )
        undefined();
    index( aTri.parent->Vertices(), aIndex );
    return aTri.parent->Vertices()[aIndex];
}


JSON triCall( const TRI& aConstTri, const JSON& aStep, std::initializer_list<const char*> aBase )
{
    TRI&              tri = const_cast<TRI&>( aConstTri );
    const std::string call = readText( aStep, "call" );
    std::vector<const char*> required( aBase );
    required.push_back( "call" );

    const auto keys = [&]( std::initializer_list<const char*> aExtra )
    {
        std::vector<const char*> all = required;
        all.insert( all.end(), aExtra.begin(), aExtra.end() );
        if( !aStep.is_object() || aStep.size() != all.size() )
            throw std::invalid_argument( "unexpected or missing field" );
        for( const char* f : all )
            if( !aStep.contains( f ) )
                throw std::invalid_argument( "unexpected or missing field" );
    };

    if( call == "get_point" )
    {
        keys( { "i" } );
        const int i = readInt( aStep, "i" );
        if( i == 0 )
            vertexGuard( tri, tri.a );
        else if( i == 1 )
            vertexGuard( tri, tri.b );
        else if( i == 2 )
            vertexGuard( tri, tri.c );
        return point( tri.GetPoint( i ) );
    }
    if( call == "get_segment" )
    {
        keys( { "i" } );
        const int i = readInt( aStep, "i" );
        if( i == 0 )
            vertexGuard( tri, tri.a ), vertexGuard( tri, tri.b );
        else if( i == 1 )
            vertexGuard( tri, tri.b ), vertexGuard( tri, tri.c );
        else if( i == 2 )
            vertexGuard( tri, tri.c ), vertexGuard( tri, tri.a );
        return segJson( tri.GetSegment( i ) );
    }
    if( call == "area" )
    {
        keys( {} );
        const VECTOR2I& aa = vertexGuard( tri, tri.a );
        const VECTOR2I& bb = vertexGuard( tri, tri.b );
        const VECTOR2I& cc = vertexGuard( tri, tri.c );
        I( int64_t( bb.x ) - aa.x );
        I( int64_t( bb.y ) - aa.y );
        I( int64_t( cc.x ) - bb.x );
        I( int64_t( cc.y ) - bb.y );
        return bits( tri.Area() );
    }
    if( call == "counts" )
    {
        keys( {} );
        return JSON{ { "points", tri.GetPointCount() },
                     { "segments", tri.GetSegmentCount() },
                     { "solid", tri.IsSolid() },
                     { "closed", tri.IsClosed() },
                     { "type", static_cast<int>( tri.Type() ) } };
    }
    if( call == "rotate" )
    {
        keys( { "center" } );
        tri.Rotate( ANGLE_90, readPoint( aStep, "center" ) );
        return JSON::array( { tri.a, tri.b, tri.c } );
    }
    if( call == "move" )
    {
        keys( { "vector" } );
        tri.Move( readPoint( aStep, "vector" ) );
        return JSON::array( { tri.a, tri.b, tri.c } );
    }
    if( call == "bbox" )
    {
        keys( {} );
        // TRI::BBox (shape_poly_set.cpp): BOX2I( vertex ) merged with the others.
        for( int i : { tri.a, tri.b, tri.c } )
            if( !within( vertexGuard( tri, i ) ) )
                outside();
        const BOX2I box = tri.BBox();
        return JSON{ { "pos", point( box.GetPosition() ) },
                     { "size", JSON::array( { box.GetSize().x, box.GetSize().y } ) } };
    }
    throw std::invalid_argument( "unknown call" );
}


// ---------------------------------------------------------------------------------------------
// Iterators.

template <typename IT>
void guardIterContour( SHAPE_POLY_SET& aSet, const IT& aIt, int aContour )
{
    const SHAPE_POLY_SET::VERTEX_INDEX i = const_cast<IT&>( aIt ).GetIndex();
    index( aSet.CPolygons(), i.m_polygon );
    index( aSet.CPolygon( i.m_polygon ), aContour );
}


SHAPE_POLY_SET& iterSet( STATE& aState, int aSet, int aGeneration )
{
    // The iterator's m_poly is dangling once its set was destroyed.
    if( aState.sets[aSet].generation != aGeneration )
        undefined();
    return *aState.sets[aSet].set;
}


JSON indexJson( const SHAPE_POLY_SET::VERTEX_INDEX& aIndex )
{
    return JSON::array( { aIndex.m_polygon, aIndex.m_contour, aIndex.m_vertex } );
}


template <typename IT>
JSON vertexIterCall( SHAPE_POLY_SET& aSet, IT& aIt, const ITER_SLOT& aSlot, const std::string& aCall )
{
    const SHAPE_POLY_SET::VERTEX_INDEX i = aIt.GetIndex();

    if( aCall == "is_end_contour" )
    {
        I( int64_t( i.m_vertex ) + 1 );
        guardIterContour( aSet, aIt, i.m_contour );
        return aIt.IsEndContour();
    }
    if( aCall == "is_last_polygon" )
        return aIt.IsLastPolygon();
    if( aCall == "bool" )
    {
        if( !( i.m_polygon < aSlot.last ) )
        {
            const int last = I( int64_t( aSet.OutlineCount() ) - 1 );
            if( i.m_polygon == last )
            {
                index( aSet.CPolygons(), i.m_polygon );
                const SHAPE_POLY_SET::POLYGON& poly = aSet.CPolygon( i.m_polygon );
                const int lastContour = I( int64_t( static_cast<int>( poly.size() ) ) - 1 );
                if( !( i.m_contour < lastContour ) )
                    index( poly, i.m_contour );
            }
        }
        return static_cast<bool>( aIt );
    }
    if( aCall == "advance" || aCall == "post" || aCall == "pre" )
    {
        const int vertex = I( int64_t( i.m_vertex ) + 1 );
        if( aSlot.holes )
        {
            guardIterContour( aSet, aIt, i.m_contour );
            if( vertex >= aSet.CPolygon( i.m_polygon )[i.m_contour].PointCount() )
            {
                const int contour = I( int64_t( i.m_contour ) + 1 );
                if( contour >= static_cast<int>( aSet.CPolygon( i.m_polygon ).size() ) )
                    I( int64_t( i.m_polygon ) + 1 );
            }
        }
        else
        {
            guardIterContour( aSet, aIt, 0 );
            if( vertex >= aSet.CPolygon( i.m_polygon )[0].PointCount() )
                I( int64_t( i.m_polygon ) + 1 );
        }
        if( aCall == "advance" )
            aIt.Advance();
        else if( aCall == "post" )
            aIt++;
        else
            ++aIt;
        return nullptr;
    }
    if( aCall == "get" || aCall == "deref" || aCall == "arrow" )
    {
        guardIterContour( aSet, aIt, i.m_contour );
        guardCPoint( aSet.CPolygon( i.m_polygon )[i.m_contour], i.m_vertex );
        if( aCall == "get" )
            return point( aIt.Get() );
        if( aCall == "deref" )
            return point( *aIt );
        return point( *aIt.operator->() );
    }
    if( aCall == "index" )
        return indexJson( aIt.GetIndex() );
    throw std::invalid_argument( "unknown call" );
}


template <typename IT>
JSON segmentIterCall( SHAPE_POLY_SET& aSet, IT& aIt, const SEG_SLOT& aSlot, const std::string& aCall )
{
    const SHAPE_POLY_SET::VERTEX_INDEX i = aIt.GetIndex();

    if( aCall == "is_last_polygon" )
        return aIt.IsLastPolygon();
    if( aCall == "bool" )
        return static_cast<bool>( aIt );
    if( aCall == "advance" || aCall == "post" || aCall == "pre" )
    {
        const int segment = I( int64_t( i.m_vertex ) + 1 );
        if( aSlot.holes )
        {
            guardIterContour( aSet, aIt, i.m_contour );
            if( segment >= aSet.CPolygon( i.m_polygon )[i.m_contour].SegmentCount() )
            {
                const int contour = I( int64_t( i.m_contour ) + 1 );
                if( contour >= static_cast<int>( aSet.CPolygon( i.m_polygon ).size() ) )
                    I( int64_t( i.m_polygon ) + 1 );
            }
        }
        else
        {
            guardIterContour( aSet, aIt, 0 );
            if( segment >= aSet.CPolygon( i.m_polygon )[0].SegmentCount() )
                I( int64_t( i.m_polygon ) + 1 );
        }
        if( aCall == "advance" )
            aIt.Advance();
        else if( aCall == "post" )
            aIt++;
        else
            ++aIt;
        return nullptr;
    }
    if( aCall == "get" || aCall == "deref" )
    {
        guardIterContour( aSet, aIt, i.m_contour );
        segmentDomain( aSet.CPolygon( i.m_polygon )[i.m_contour], i.m_vertex );
        return segJson( aCall == "get" ? aIt.Get() : *aIt );
    }
    if( aCall == "index" )
        return indexJson( aIt.GetIndex() );
    throw std::invalid_argument( "unknown call" );
}


/// The common factory arguments: {"factory": "range", "first", "last", "holes"} and the
/// one-polygon and whole-set overloads.
struct FACTORY
{
    std::string name;
    int         first = 0;
    int         last = 0;
    bool        holes = false;
};


FACTORY readFactory( const JSON& aStep, bool aSegments, bool aConst )
{
    FACTORY f;
    f.name = readText( aStep, "factory" );
    const auto keys = [&]( std::initializer_list<const char*> aExtra )
    {
        std::vector<const char*> all = { "op", "it", "set", "const", "factory" };
        all.insert( all.end(), aExtra.begin(), aExtra.end() );
        if( aStep.size() != all.size() )
            throw std::invalid_argument( "unexpected or missing field" );
        for( const char* k : all )
            if( !aStep.contains( k ) )
                throw std::invalid_argument( "unexpected or missing field" );
    };
    if( f.name == "range" )
    {
        if( aStep.contains( "holes" ) )
        {
            keys( { "first", "last", "holes" } );
            f.holes = readBool( aStep, "holes" );
        }
        else
            keys( { "first", "last" } );
        f.first = readInt( aStep, "first" );
        f.last = readInt( aStep, "last" );
    }
    else if( f.name == "one" || f.name == "one_holes"
             || ( !aSegments && !aConst && f.name == "from_vertex" ) )
    {
        keys( { "index" } );
        f.first = readInt( aStep, "index" );
    }
    else if( f.name == "all" || f.name == "all_holes" )
        keys( {} );
    else
        throw std::invalid_argument( "unknown factory" );
    return f;
}


JSON makeIterator( STATE& aState, const JSON& aStep )
{
    const int      it = readSlot( aStep, "it", ITERS );
    const int      s = readSlot( aStep, "set", SETS );
    const bool     isConst = readBool( aStep, "const" );
    const FACTORY  f = readFactory( aStep, false, isConst );
    SHAPE_POLY_SET& set = *aState.sets[s].set;
    ITER_SLOT&     slot = aState.its[it];

    // OutlineCount() - 1 where the factory evaluates it.
    const auto lastOutline = [&]() { return I( int64_t( set.OutlineCount() ) - 1 ); };

    if( f.name == "range" )
    {
        slot.last = f.last < 0 ? lastOutline() : f.last;
        slot.holes = f.holes;
    }
    else if( f.name == "one" || f.name == "one_holes" )
    {
        slot.last = f.first < 0 ? lastOutline() : f.first;
        slot.holes = f.name == "one_holes";
    }
    else
    {
        slot.last = lastOutline();
        // all_holes and from_vertex (IterateWithHoles, then the indices of the vertex).
        slot.holes = f.name != "all";
    }
    slot.set = s;
    slot.generation = aState.sets[s].generation;

    if( isConst )
    {
        const SHAPE_POLY_SET& cset = set;
        if( f.name == "range" )
            slot.it = aStep.contains( "holes" ) ? cset.CIterate( f.first, f.last, f.holes )
                                                : cset.CIterate( f.first, f.last );
        else if( f.name == "one" )
            slot.it = cset.CIterate( f.first );
        else if( f.name == "one_holes" )
            slot.it = cset.CIterateWithHoles( f.first );
        else if( f.name == "all" )
            slot.it = cset.CIterate();
        else
            slot.it = cset.CIterateWithHoles();
        return nullptr;
    }

    if( f.name == "range" )
        slot.it = aStep.contains( "holes" ) ? set.Iterate( f.first, f.last, f.holes )
                                            : set.Iterate( f.first, f.last );
    else if( f.name == "one" )
        slot.it = set.Iterate( f.first );
    else if( f.name == "one_holes" )
        slot.it = set.IterateWithHoles( f.first );
    else if( f.name == "all" )
        slot.it = set.Iterate();
    else if( f.name == "all_holes" )
        slot.it = set.IterateWithHoles();
    else
    {
        try
        {
            slot.it = set.IterateFromVertexWithHoles( f.first );
        }
        catch( const std::out_of_range& e )
        {
            slot.it.reset();
            return JSON{ { "exception", "std::out_of_range" }, { "what", e.what() } };
        }
    }
    return nullptr;
}


JSON makeSegmentIterator( STATE& aState, const JSON& aStep )
{
    const int       it = readSlot( aStep, "it", ITERS );
    const int       s = readSlot( aStep, "set", SETS );
    const bool      isConst = readBool( aStep, "const" );
    const FACTORY   f = readFactory( aStep, true, isConst );
    SHAPE_POLY_SET& set = *aState.sets[s].set;
    SEG_SLOT&       slot = aState.sis[it];

    const auto lastOutline = [&]() { return I( int64_t( set.OutlineCount() ) - 1 ); };

    if( f.name == "range" )
    {
        slot.last = f.last < 0 ? lastOutline() : f.last;
        slot.holes = f.holes;
    }
    else if( f.name == "one" || f.name == "one_holes" )
    {
        slot.last = f.first < 0 ? lastOutline() : f.first;
        slot.holes = f.name == "one_holes";
    }
    else
    {
        slot.last = lastOutline();
        slot.holes = f.name == "all_holes";
    }
    slot.set = s;
    slot.generation = aState.sets[s].generation;

    if( isConst )
    {
        const SHAPE_POLY_SET& cset = set;
        if( f.name == "range" )
            slot.it = aStep.contains( "holes" ) ? cset.CIterateSegments( f.first, f.last, f.holes )
                                                : cset.CIterateSegments( f.first, f.last );
        else if( f.name == "one" )
            slot.it = cset.CIterateSegments( f.first );
        else if( f.name == "one_holes" )
            slot.it = cset.CIterateSegmentsWithHoles( f.first );
        else if( f.name == "all" )
            slot.it = cset.CIterateSegments();
        else
            slot.it = cset.CIterateSegmentsWithHoles();
        return nullptr;
    }

    if( f.name == "range" )
        slot.it = aStep.contains( "holes" ) ? set.IterateSegments( f.first, f.last, f.holes )
                                            : set.IterateSegments( f.first, f.last );
    else if( f.name == "one" )
        slot.it = set.IterateSegments( f.first );
    else if( f.name == "one_holes" )
        slot.it = set.IterateSegmentsWithHoles( f.first );
    else if( f.name == "all" )
        slot.it = set.IterateSegments();
    else
        slot.it = set.IterateSegmentsWithHoles();
    return nullptr;
}


template <typename IT>
JSON adjacent( STATE& aState, const SEG_SLOT& aSlot, const IT& aA, const IT& aB, bool aSamePoly )
{
    const SHAPE_POLY_SET::VERTEX_INDEX a = const_cast<IT&>( aA ).GetIndex();
    const SHAPE_POLY_SET::VERTEX_INDEX b = const_cast<IT&>( aB ).GetIndex();
    if( aSamePoly && a.m_polygon == b.m_polygon && a.m_contour == b.m_contour )
    {
        // Only here is m_poly dereferenced.
        SHAPE_POLY_SET& set = iterSet( aState, aSlot.set, aSlot.generation );
        guardIterContour( set, aA, a.m_contour );
        const int64_t diff = int64_t( a.m_vertex ) - b.m_vertex;
        I( diff );
        if( diff == INT_MIN )
            undefined();
    }
    return aA.IsAdjacent( aB );
}


// ---------------------------------------------------------------------------------------------
// The triangle-candidate visitors.

/// Where a TRI pointer lives in a triangulation: its polygon and position.
JSON triId( const TPOLYS& aPolys, const TRI* aTri )
{
    for( size_t p = 0; p < aPolys.size(); p++ )
    {
        const std::deque<TRI>& tris = aPolys[p]->Triangles();
        for( size_t t = 0; t < tris.size(); t++ )
            if( &tris[t] == aTri )
                return JSON::array( { p, t } );
    }
    throw std::logic_error( "triangle not in the triangulation" );
}


/// A visitor that records each triangle and continues while fewer than m_stop were visited
/// (a negative stop never stops).
struct RECORDER
{
    const TPOLYS* polys;
    JSON*         visited;
    int           stop;

    bool operator()( const TRI* aTri ) const
    {
        visited->push_back( triId( *polys, aTri ) );
        return stop < 0 || static_cast<int>( visited->size() ) < stop;
    }
};


size_t triangleCount( const TPOLYS& aPolys )
{
    size_t count = 0;
    for( const std::unique_ptr<TPOLY>& poly : aPolys )
        count += poly->GetTriangleCount();
    return count;
}


// SHAPE_CIRCLE::BBox( 0 ): rc = ( R, R ), BOX2I( Center - rc, rc * 2 ), int arithmetic.
// SHAPE_LINE_CHAIN::BBox( 0 ): BOX2::Compute's vmax - vmin in int (no width here).
void guardShapeBBox( const SHAPE& aShape )
{
    if( aShape.Type() == SH_CIRCLE )
    {
        const auto&   c = static_cast<const SHAPE_CIRCLE&>( aShape );
        const int64_t r = c.GetRadius();
        I( int64_t( c.GetCenter().x ) - r );
        I( int64_t( c.GetCenter().y ) - r );
        I( r * 2 );
        return;
    }
    const auto& chain = static_cast<const SHAPE_LINE_CHAIN&>( aShape );
    if( chain.PointCount() == 0 )
        return;
    VECTOR2I lo = chain.CPoint( 0 ), hi = lo;
    for( const VECTOR2I& p : chain.CPoints() )
    {
        lo.x = std::min( lo.x, p.x );
        lo.y = std::min( lo.y, p.y );
        hi.x = std::max( hi.x, p.x );
        hi.y = std::max( hi.y, p.y );
    }
    I( int64_t( hi.x ) - lo.x );
    I( int64_t( hi.y ) - lo.y );
}


// The domain of SHAPE::Collide( const SHAPE* ) on this shape: a circle or a nonempty chain
// within 2^20.
void shapeDomain( const SHAPE& aShape )
{
    if( aShape.Type() == SH_CIRCLE )
    {
        const auto& c = static_cast<const SHAPE_CIRCLE&>( aShape );
        if( !within( c.GetCenter() ) || c.GetRadius() < 0 || c.GetRadius() > DOMAIN )
            outside();
        return;
    }
    const auto& chain = static_cast<const SHAPE_LINE_CHAIN&>( aShape );
    if( chain.PointCount() == 0 )
        outside();
    for( const VECTOR2I& p : chain.CPoints() )
        if( !within( p ) )
            outside();
}


std::unique_ptr<SHAPE> readShape( const JSON& aStep )
{
    if( !aStep.contains( "shape" ) )
        throw std::invalid_argument( "unexpected or missing field" );
    const JSON& v = aStep.at( "shape" );
    const std::string kind = readText( v, "kind" );
    if( kind == "circle" )
    {
        checkKeys( v, { "kind", "center", "radius" } );
        const VECTOR2I center = readPoint( v, "center" );
        const int      radius = readInt( v, "radius" );
        return std::make_unique<SHAPE_CIRCLE>( center, radius );
    }
    if( kind == "chain" )
    {
        checkKeys( v, { "kind", "points" } );
        return std::make_unique<SHAPE_LINE_CHAIN>( makeChain( readPoints( v, "points" ), false ) );
    }
    throw std::invalid_argument( "unknown shape" );
}


const TRIANGULATION_INDEX* chooseIndex( SHAPE_POLY_SET& aSet, const JSON& aStep )
{
    return readBool( aStep, "use_index" ) ? aSet.TriangulationIndex() : nullptr;
}


// ---------------------------------------------------------------------------------------------
// Steps.

JSON setStep( STATE& aState, const std::string& aOp, const JSON& aStep )
{
    const int       s = readSlot( aStep, "set", SETS );
    SHAPE_POLY_SET& set = *aState.sets[s].set;
    const auto      plain = [&]() { checkKeys( aStep, { "op", "set" } ); };

    if( aOp == "set_new" )
    {
        plain();
        aState.sets[s].set = std::make_unique<SHAPE_POLY_SET>();
        aState.sets[s].generation++;
        return nullptr;
    }
    if( aOp == "add_polygon" )
    {
        checkKeys( aStep, { "op", "set", "contours" } );
        SET_ACCESS::Polys( set ).push_back( readPolygon( aStep ) );
        return nullptr;
    }
    if( aOp == "outline_count" )
        return plain(), set.OutlineCount();
    if( aOp == "is_empty" )
        return plain(), set.IsEmpty();
    if( aOp == "is_solid" )
        return plain(), set.IsSolid();
    if( aOp == "triangulated_poly_count" )
        return plain(), set.TriangulatedPolyCount();
    if( aOp == "has_index" )
        return plain(), set.TriangulationIndex() != nullptr;
    if( aOp == "type" )
        return plain(), static_cast<int>( set.Type() );
    if( aOp == "cpolygons" )
    {
        plain();
        JSON out = JSON::array();
        for( const SHAPE_POLY_SET::POLYGON& poly : std::as_const( set ).CPolygons() )
            out.push_back( polygonJson( poly ) );
        return out;
    }
    if( aOp == "hole_count" )
    {
        checkKeys( aStep, { "op", "set", "outline" } );
        return set.HoleCount( readInt( aStep, "outline" ) );
    }
    if( aOp == "outline" || aOp == "outline_const" || aOp == "coutline" )
    {
        checkKeys( aStep, { "op", "set", "index" } );
        const int i = readInt( aStep, "index" );
        index( set.CPolygons(), i );
        index( set.CPolygons()[i], 0 );
        if( aOp == "outline" )
            return chainJson( set.Outline( i ) );
        if( aOp == "outline_const" )
            return chainJson( std::as_const( set ).Outline( i ) );
        return chainJson( set.COutline( i ) );
    }
    if( aOp == "hole" || aOp == "chole" )
    {
        checkKeys( aStep, { "op", "set", "outline", "hole" } );
        const int o = readInt( aStep, "outline" );
        const int h = readInt( aStep, "hole" );
        const int c = I( int64_t( h ) + 1 );
        index( set.CPolygons(), o );
        index( set.CPolygons()[o], c );
        return chainJson( aOp == "hole" ? set.Hole( o, h ) : set.CHole( o, h ) );
    }
    if( aOp == "polygon" || aOp == "polygon_const" || aOp == "cpolygon" )
    {
        checkKeys( aStep, { "op", "set", "index" } );
        const int i = readInt( aStep, "index" );
        index( set.CPolygons(), i );
        if( aOp == "polygon" )
            return polygonJson( set.Polygon( i ) );
        if( aOp == "polygon_const" )
            return polygonJson( std::as_const( set ).Polygon( i ) );
        return polygonJson( set.CPolygon( i ) );
    }
    if( aOp == "outline_append" || aOp == "hole_append" )
    {
        const bool hole = aOp == "hole_append";
        if( hole )
            checkKeys( aStep, { "op", "set", "outline", "hole", "point" } );
        else
            checkKeys( aStep, { "op", "set", "index", "point" } );
        const int o = readInt( aStep, hole ? "outline" : "index" );
        const int c = hole ? I( int64_t( readInt( aStep, "hole" ) ) + 1 ) : 0;
        const VECTOR2I p = readPoint( aStep, "point" );
        index( set.CPolygons(), o );
        index( set.CPolygons()[o], c );
        SHAPE_LINE_CHAIN& chain = hole ? set.Hole( o, c - 1 ) : set.Outline( o );
        chain.Append( p );
        return chain.PointCount();
    }
    if( aOp == "polygon_push" )
    {
        checkKeys( aStep, { "op", "set", "index", "points" }, { "closed" } );
        const int i = readInt( aStep, "index" );
        const bool closed = aStep.contains( "closed" ) ? readBool( aStep, "closed" ) : false;
        const std::vector<VECTOR2I> points = readPoints( aStep, "points" );
        index( set.CPolygons(), i );
        SHAPE_POLY_SET::POLYGON& poly = set.Polygon( i );
        poly.push_back( makeChain( points, closed ) );
        return static_cast<int>( poly.size() );
    }
    if( aOp == "polygon_pop" )
    {
        checkKeys( aStep, { "op", "set", "index" } );
        const int i = readInt( aStep, "index" );
        index( set.CPolygons(), i );
        SHAPE_POLY_SET::POLYGON& poly = set.Polygon( i );
        if( poly.empty() )
            undefined();
        poly.pop_back();
        return static_cast<int>( poly.size() );
    }
    if( aOp == "unit_set" )
    {
        checkKeys( aStep, { "op", "set", "index" } );
        const int i = readInt( aStep, "index" );
        // Subset( i, i + 1 ): the int sum, then Polygon( i ) for the one index of the loop.
        I( int64_t( i ) + 1 );
        index( set.CPolygons(), i );
        SHAPE_POLY_SET unit = set.UnitSet( i );
        return setJson( unit );
    }
    if( aOp == "deflate" )
    {
        checkKeys( aStep, { "op", "set", "amount", "strategy", "max_error" } );
        const int amount = readInt( aStep, "amount" );
        const int strategy = readInt( aStep, "strategy" );
        const int maxError = readInt( aStep, "max_error" );
        if( strategy < 0 || strategy > 4 )
            throw std::invalid_argument( "unknown strategy" );
        if( amount == INT_MIN )
            undefined();
        if( !within( amount ) || maxError < 1 || maxError > DOMAIN )
            outside();
        polysDomain( set.CPolygons() );
        set.Deflate( amount, static_cast<CORNER_STRATEGY>( strategy ), maxError );
        return nullptr;
    }
    if( aOp == "squared_distance" )
    {
        checkKeys( aStep, { "op", "set", "point" }, { "outline_only" } );
        const VECTOR2I p = readPoint( aStep, "point" );
        const bool     only = aStep.contains( "outline_only" ) ? readBool( aStep, "outline_only" ) : false;
        distanceDomain( set.CPolygons(), p );
        return aStep.contains( "outline_only" ) ? set.SquaredDistance( p, only ) : set.SquaredDistance( p );
    }
    if( aOp == "transform_to_polygon" )
    {
        checkKeys( aStep, { "op", "set", "buffer", "error", "error_loc" } );
        const int b = readSlot( aStep, "buffer", SETS );
        const int error = readInt( aStep, "error" );
        const int loc = readInt( aStep, "error_loc" );
        if( b == s )
            throw std::invalid_argument( "aliased buffer" );
        if( loc < 0 || loc > 1 )
            throw std::invalid_argument( "unknown error location" );
        set.TransformToPolygon( *aState.sets[b].set, error, static_cast<ERROR_LOC>( loc ) );
        return nullptr;
    }
    if( aOp == "cache_triangulation" )
    {
        checkKeys( aStep, { "op", "set" }, { "simplify", "build_indexes" } );
        const bool simplify = aStep.contains( "simplify" ) ? readBool( aStep, "simplify" ) : false;
        const bool build = aStep.contains( "build_indexes" ) ? readBool( aStep, "build_indexes" ) : false;
        // Only where no outline reaches a POLYGON_TRIANGULATION, whose constructor reads
        // ADVANCED_CFG, which the oracle does not provide (it fails closed).
        cacheDomain( set.CPolygons(), simplify );
        if( aStep.contains( "build_indexes" ) )
            set.CacheTriangulation( simplify, {}, build );
        else if( aStep.contains( "simplify" ) )
            set.CacheTriangulation( simplify );
        else
            set.CacheTriangulation();
        return nullptr;
    }
    if( aOp == "set_triangulation" )
    {
        checkKeys( aStep, { "op", "set", "polys" } );
        TPOLYS polys;
        for( const JSON& p : readArray( aStep, "polys", 8 ) )
        {
            checkKeys( p, { "source", "vertices", "triangles" } );
            auto poly = std::make_unique<TPOLY>( readInt( p, "source" ) );
            const std::vector<VECTOR2I> vertices = readPoints( p, "vertices" );
            const std::vector<TRI>      tris = readTris( p, "triangles" );
            poly->SetVertices( std::deque<VECTOR2I>( vertices.begin(), vertices.end() ) );
            poly->SetTriangles( std::deque<TRI>( tris.begin(), tris.end() ) );
            polys.push_back( std::move( poly ) );
        }
        SET_ACCESS::Index( set ).reset();
        SET_ACCESS::Tris( set ) = std::move( polys );
        return nullptr;
    }
    if( aOp == "build_index" )
    {
        plain();
        triangulationDomain( SET_ACCESS::Tris( set ) );
        SET_ACCESS::Index( set ).reset();
        SET_ACCESS::Index( set ) = std::make_unique<TRIANGULATION_INDEX>( SET_ACCESS::Tris( set ) );
        return nullptr;
    }
    if( aOp == "drop_index" )
    {
        plain();
        SET_ACCESS::Index( set ).reset();
        return nullptr;
    }
    if( aOp == "triangulated_polygon" )
    {
        checkKeys( aStep, { "op", "set", "index" } );
        const int i = readInt( aStep, "index" );
        index( SET_ACCESS::Tris( set ), i );
        return tpolyJson( *set.TriangulatedPolygon( i ) );
    }
    if( aOp == "set_tri" )
    {
        // A triangle of the set's triangulation, through TriangulatedPolygon( i )->Triangles().
        const int p = readInt( aStep, "poly" );
        const int t = readInt( aStep, "tri" );
        index( SET_ACCESS::Tris( set ), p );
        const TPOLY* poly = set.TriangulatedPolygon( p );
        index( poly->Triangles(), t );
        return triCall( poly->Triangles()[t], aStep, { "op", "set", "poly", "tri" } );
    }
    if( aOp == "index_query" )
    {
        checkKeys( aStep, { "op", "set", "box" }, { "stop" } );
        const BOX2I box = readBox( aStep, "box" );
        const int   stop = aStep.contains( "stop" ) ? readInt( aStep, "stop" ) : -1;
        const TRIANGULATION_INDEX* idx = set.TriangulationIndex();
        if( !idx )
            undefined();
        JSON visited = JSON::array();
        idx->Query( box, RECORDER{ &SET_ACCESS::Tris( set ), &visited, stop } );
        return visited;
    }
    if( aOp == "visit" )
    {
        checkKeys( aStep, { "op", "set", "use_index", "box" }, { "stop" } );
        const TRIANGULATION_INDEX* idx = chooseIndex( set, aStep );
        const BOX2I box = readBox( aStep, "box" );
        const int   stop = aStep.contains( "stop" ) ? readInt( aStep, "stop" ) : -1;
        JSON visited = JSON::array();
        const bool returned = VisitTriangleCandidates( idx, SET_ACCESS::Tris( set ), box,
                                                       RECORDER{ &SET_ACCESS::Tris( set ), &visited, stop } );
        return JSON{ { "returned", returned }, { "visited", visited } };
    }
    if( aOp == "hit_point" )
    {
        checkKeys( aStep, { "op", "set", "use_index", "point" } );
        const TRIANGULATION_INDEX* idx = chooseIndex( set, aStep );
        const VECTOR2I p = readPoint( aStep, "point" );
        // With any triangle, a candidate reaches TRI's Collide (shape_line_chain.cpp).
        if( triangleCount( SET_ACCESS::Tris( set ) ) > 0 )
        {
            if( !within( p ) )
                outside();
            triangulationDomain( SET_ACCESS::Tris( set ) );
        }
        return AnyTriangleHit( idx, SET_ACCESS::Tris( set ), p );
    }
    if( aOp == "hit_shape" )
    {
        checkKeys( aStep, { "op", "set", "use_index", "shape" }, { "clearance", "actual", "location" } );
        const TRIANGULATION_INDEX* idx = chooseIndex( set, aStep );
        std::unique_ptr<SHAPE> shape = readShape( aStep );
        const bool hasClearance = aStep.contains( "clearance" );
        const int  clearance = hasClearance ? readInt( aStep, "clearance" ) : 0;
        const bool hasActual = aStep.contains( "actual" );
        const bool hasLocation = aStep.contains( "location" );
        int        actual = hasActual ? readInt( aStep, "actual" ) : 0;
        VECTOR2I   location = hasLocation ? readPoint( aStep, "location" ) : VECTOR2I();
        // With any triangle, a candidate reaches SHAPE::Collide( const SHAPE* )
        // (shape_collisions.cpp). A shape inside the domain cannot overflow its BBox.
        if( triangleCount( SET_ACCESS::Tris( set ) ) > 0 )
        {
            shapeDomain( *shape );
            if( clearance < 0 || clearance > DOMAIN )
                outside();
            triangulationDomain( SET_ACCESS::Tris( set ) );
        }
        guardShapeBBox( *shape );
        bool returned;
        if( hasActual || hasLocation )
            returned = AnyTriangleHit( idx, SET_ACCESS::Tris( set ), shape.get(), clearance,
                                       hasActual ? &actual : nullptr, hasLocation ? &location : nullptr );
        else if( hasClearance )
            returned = AnyTriangleHit( idx, SET_ACCESS::Tris( set ), shape.get(), clearance );
        else
            returned = AnyTriangleHit( idx, SET_ACCESS::Tris( set ), shape.get() );
        return JSON{ { "returned", returned },
                     { "actual", hasActual ? JSON( actual ) : JSON( nullptr ) },
                     { "location", hasLocation ? point( location ) : JSON( nullptr ) } };
    }
    throw std::invalid_argument( "unknown step" );
}


JSON tpStep( STATE& aState, const std::string& aOp, const JSON& aStep )
{
    const int  t = readSlot( aStep, "tp", TPS );
    const auto plain = [&]() { checkKeys( aStep, { "op", "tp" } ); };

    if( aOp == "tp_new" )
    {
        checkKeys( aStep, { "op", "tp", "source" } );
        aState.tps[t] = std::make_unique<TPOLY>( readInt( aStep, "source" ) );
        return nullptr;
    }
    if( aOp == "tp_copy" )
    {
        checkKeys( aStep, { "op", "tp", "src" } );
        const TPOLY& src = tpOf( aState, aStep, "src" );
        aState.tps[t] = std::make_unique<TPOLY>( src );
        return nullptr;
    }

    TPOLY& tp = tpOf( aState, aStep );

    if( aOp == "tp_clear" )
        return plain(), tp.Clear(), nullptr;
    if( aOp == "tp_get_triangle" )
    {
        checkKeys( aStep, { "op", "tp", "index" } );
        const int i = readInt( aStep, "index" );
        index( tp.Triangles(), i );
        const TRI& tri = tp.Triangles()[i];
        for( int v : { tri.a, tri.b, tri.c } )
            index( tp.Vertices(), v );
        VECTOR2I a( 1, 2 ), b( 3, 4 ), c( 5, 6 );
        tp.GetTriangle( i, a, b, c );
        return JSON::array( { point( a ), point( b ), point( c ) } );
    }
    if( aOp == "tp_move_assign" || aOp == "tp_assign" )
    {
        checkKeys( aStep, { "op", "tp", "src" } );
        TPOLY& src = tpOf( aState, aStep, "src" );
        if( aOp == "tp_move_assign" )
            tp = std::move( src );
        else
            tp = src;
        return nullptr;
    }
    if( aOp == "tp_add_vertex" )
    {
        checkKeys( aStep, { "op", "tp", "point" } );
        tp.AddVertex( readPoint( aStep, "point" ) );
        return nullptr;
    }
    if( aOp == "tp_add_triangle" )
    {
        checkKeys( aStep, { "op", "tp", "tri" } );
        const JSON& v = aStep.at( "tri" );
        if( !v.is_array() || v.size() != 3 )
            throw std::invalid_argument( "expected triangle" );
        tp.AddTriangle( readInt( v[0] ), readInt( v[1] ), readInt( v[2] ) );
        return nullptr;
    }
    if( aOp == "tp_triangle_count" )
        return plain(), tp.GetTriangleCount();
    if( aOp == "tp_vertex_count" )
        return plain(), tp.GetVertexCount();
    if( aOp == "tp_source" )
        return plain(), tp.GetSourceOutlineIndex();
    if( aOp == "tp_set_source" )
    {
        checkKeys( aStep, { "op", "tp", "index" } );
        tp.SetSourceOutlineIndex( readInt( aStep, "index" ) );
        return nullptr;
    }
    if( aOp == "tp_triangles" || aOp == "tp_vertices" )
    {
        plain();
        return tpolyJson( tp )[aOp == "tp_triangles" ? "triangles" : "vertices"];
    }
    if( aOp == "tp_set_triangles" )
    {
        if( aStep.contains( "from" ) )
        {
            checkKeys( aStep, { "op", "tp", "from" } );
            const TPOLY& from = tpOf( aState, aStep, "from" );
            tp.SetTriangles( from.Triangles() );
        }
        else
        {
            checkKeys( aStep, { "op", "tp", "triangles" } );
            const std::vector<TRI> tris = readTris( aStep, "triangles" );
            tp.SetTriangles( std::deque<TRI>( tris.begin(), tris.end() ) );
        }
        return nullptr;
    }
    if( aOp == "tp_set_vertices" )
    {
        if( aStep.contains( "from" ) )
        {
            checkKeys( aStep, { "op", "tp", "from" } );
            const TPOLY& from = tpOf( aState, aStep, "from" );
            tp.SetVertices( from.Vertices() );
        }
        else
        {
            checkKeys( aStep, { "op", "tp", "vertices" } );
            const std::vector<VECTOR2I> vertices = readPoints( aStep, "vertices" );
            tp.SetVertices( std::deque<VECTOR2I>( vertices.begin(), vertices.end() ) );
        }
        return nullptr;
    }
    if( aOp == "tp_move" )
    {
        checkKeys( aStep, { "op", "tp", "vector" } );
        const VECTOR2I v = readPoint( aStep, "vector" );
        for( const VECTOR2I& p : tp.Vertices() )
            I( int64_t( p.x ) + v.x ), I( int64_t( p.y ) + v.y );
        tp.Move( v );
        return nullptr;
    }
    if( aOp == "tp_refine" )
    {
        plain();
        if( tp.GetTriangleCount() > 1 )
            outside();
        tp.Refine();
        return nullptr;
    }
    if( aOp == "tp_tri" )
    {
        const int i = readInt( aStep, "index" );
        index( tp.Triangles(), i );
        return triCall( tp.Triangles()[i], aStep, { "op", "tp", "index" } );
    }
    throw std::invalid_argument( "unknown step" );
}


JSON iterStep( STATE& aState, const std::string& aOp, const JSON& aStep )
{
    if( aOp == "iter_make" )
        return makeIterator( aState, aStep );
    if( aOp == "seg_make" )
        return makeSegmentIterator( aState, aStep );
    if( aOp == "iter_copy" || aOp == "seg_copy" )
    {
        checkKeys( aStep, { "op", "it", "src" } );
        const int it = readSlot( aStep, "it", ITERS );
        const int src = readSlot( aStep, "src", ITERS );
        if( aOp == "iter_copy" )
        {
            if( !aState.its[src].it )
                throw std::invalid_argument( "empty slot" );
            aState.its[it] = aState.its[src];
        }
        else
        {
            if( !aState.sis[src].it )
                throw std::invalid_argument( "empty slot" );
            aState.sis[it] = aState.sis[src];
        }
        return nullptr;
    }
    if( aOp == "iter" )
    {
        checkKeys( aStep, { "op", "it", "call" } );
        ITER_SLOT& slot = aState.its[readSlot( aStep, "it", ITERS )];
        const std::string call = readText( aStep, "call" );
        if( !slot.it )
            throw std::invalid_argument( "empty slot" );
        if( call == "is_last_polygon" || call == "index" )
            return std::visit( [&]( auto& aIt ) -> JSON
                               { return call == "index" ? indexJson( aIt.GetIndex() ) : JSON( aIt.IsLastPolygon() ); },
                               *slot.it );
        // operator bool first tests m_currentPolygon < m_lastPolygon and returns true without
        // reading m_poly: that branch is defined even once the set was destroyed.
        if( call == "bool"
            && std::visit( [&]( auto& aIt ) { return aIt.GetIndex().m_polygon < slot.last; }, *slot.it ) )
            return std::visit( [&]( auto& aIt ) -> JSON { return static_cast<bool>( aIt ); }, *slot.it );
        SHAPE_POLY_SET& set = iterSet( aState, slot.set, slot.generation );
        return std::visit( [&]( auto& aIt ) { return vertexIterCall( set, aIt, slot, call ); }, *slot.it );
    }
    if( aOp == "seg" )
    {
        checkKeys( aStep, { "op", "it", "call" } );
        SEG_SLOT& slot = aState.sis[readSlot( aStep, "it", ITERS )];
        const std::string call = readText( aStep, "call" );
        if( !slot.it )
            throw std::invalid_argument( "empty slot" );
        if( call == "is_last_polygon" || call == "index" || call == "bool" )
            return std::visit( [&]( auto& aIt ) -> JSON
                               {
                                   if( call == "index" )
                                       return indexJson( aIt.GetIndex() );
                                   if( call == "bool" )
                                       return static_cast<bool>( aIt );
                                   return aIt.IsLastPolygon();
                               },
                               *slot.it );
        SHAPE_POLY_SET& set = iterSet( aState, slot.set, slot.generation );
        return std::visit( [&]( auto& aIt ) { return segmentIterCall( set, aIt, slot, call ); }, *slot.it );
    }
    if( aOp == "seg_adjacent" )
    {
        checkKeys( aStep, { "op", "it", "other" } );
        SEG_SLOT& a = aState.sis[readSlot( aStep, "it", ITERS )];
        SEG_SLOT& b = aState.sis[readSlot( aStep, "other", ITERS )];
        if( !a.it || !b.it )
            throw std::invalid_argument( "empty slot" );
        if( a.it->index() != b.it->index() )
            throw std::invalid_argument( "iterator kinds differ" );
        // Both m_poly pointers are compared; only this one is dereferenced, and only when they
        // are equal. A destroyed set's pointer is still compared by value, which is defined.
        const bool samePoly = a.set == b.set && a.generation == b.generation;
        if( !samePoly
            && ( aState.sets[a.set].generation != a.generation
                 || aState.sets[b.set].generation != b.generation ) )
            // A destroyed set's storage may be reused by a later one: whether the two pointers
            // compare equal is not fixed by the program, so it is not replayed.
            outside();
        if( a.it->index() == 0 )
            return adjacent( aState, a, std::get<0>( *a.it ), std::get<0>( *b.it ), samePoly );
        return adjacent( aState, a, std::get<1>( *a.it ), std::get<1>( *b.it ), samePoly );
    }
    if( aOp == "vertex_index" )
    {
        checkKeys( aStep, { "op" } );
        return indexJson( SHAPE_POLY_SET::VERTEX_INDEX() );
    }
    throw std::invalid_argument( "unknown step" );
}


JSON free_tri( STATE& aState, const JSON& aStep )
{
    // TRI( a, b, c, aParent ): a free-standing triangle whose parent is a free TRIANGULATED_POLYGON
    // or nullptr.
    const JSON& v = aStep.at( "tri" );
    if( !v.is_array() || v.size() != 3 )
        throw std::invalid_argument( "expected triangle" );
    TPOLY* parent = nullptr;
    if( !aStep.at( "parent" ).is_null() )
        parent = &tpOf( aState, aStep, "parent" );
    const TRI tri( readInt( v[0] ), readInt( v[1] ), readInt( v[2] ), parent );
    return triCall( tri, aStep, { "op", "tri", "parent" } );
}


JSON run( const JSON& aInput )
{
    checkKeys( aInput, { "steps" } );
    const JSON& steps = readArray( aInput, "steps", STEPS );
    STATE       state;
    for( SET_SLOT& s : state.sets )
        s.set = std::make_unique<SHAPE_POLY_SET>();

    JSON assertions = JSON::array();
    JSON replies = JSON::array();
    {
        ASSERTION_SCOPE scope( assertions );
        for( const JSON& step : steps )
        {
            const std::string op = readText( step, "op" );
            if( op == "tri" )
            {
                if( !step.contains( "tri" ) || !step.contains( "parent" ) )
                    throw std::invalid_argument( "unexpected or missing field" );
                replies.push_back( free_tri( state, step ) );
            }
            else if( op.rfind( "tp_", 0 ) == 0 )
                replies.push_back( tpStep( state, op, step ) );
            else if( op.rfind( "iter", 0 ) == 0 || op.rfind( "seg", 0 ) == 0 || op == "vertex_index" )
                replies.push_back( iterStep( state, op, step ) );
            else
                replies.push_back( setStep( state, op, step ) );
        }
    }

    JSON sets = JSON::array();
    for( SET_SLOT& s : state.sets )
        sets.push_back( setJson( *s.set ) );
    JSON tps = JSON::array();
    for( const std::unique_ptr<TPOLY>& tp : state.tps )
        tps.push_back( tp ? tpolyJson( *tp ) : JSON( nullptr ) );
    return JSON{ { "replies", replies }, { "sets", sets }, { "tps", tps }, { "assertions", assertions } };
}
} // namespace

namespace oracle
{
void RegisterShapePolySetHeaders( REGISTRY& aRegistry )
{
    aRegistry.Add( P005_UNIT, "shape_poly_set.h, shape_poly_tri_index.h", run );
}
} // namespace oracle
