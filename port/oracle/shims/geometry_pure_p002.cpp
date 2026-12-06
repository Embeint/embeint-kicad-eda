// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine owned definitions from the ten pinned pure geometry headers (p002).
// All numerical/mutation replies come from real objects and actual member calls.
#include "registry.h"
#include "kimath_log.h"
#include <geometry/point_types.h>
#include <geometry/roundrect.h>
#include <geometry/segment_index.h>
#include <geometry/shape_null.h>
#include <geometry/shape_poly_set.h>
#include <geometry/shape_line_chain.h>
#include <geometry/shape_file_io.h>
#include <geometry/transform_trs.h>
#include <geometry/vector_utils.h>
#include <geometry/vertex_set.h>
#include <algorithm>
#include <array>
#include <bit>
#include <cctype>
#include <cstdint>
#include <climits>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <iterator>
#include <locale>
#include <map>
#include <memory>
#include <optional>
#include <sstream>
#include <stdexcept>
#include <unistd.h>

namespace
{
using oracle::JSON;
constexpr const char* PURE_GEOMETRY_UNIT = "libs.kimath.include.geometry.application.pure.p002";
constexpr const char* DOMAIN = "undefined geometry header operation";
[[noreturn]] void     undefined()
{
    throw std::invalid_argument( DOMAIN );
}
void keys( const JSON& v, std::initializer_list<const char*> required,
           std::initializer_list<const char*> optional = {} )
{
    if( !v.is_object() )
        throw std::invalid_argument( "expected object" );
    for( auto k : required )
        if( !v.contains( k ) )
            throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [k, x] : v.items() )
        if( std::none_of( required.begin(), required.end(),
                          [&]( auto s )
                          {
                              return k == s;
                          } )
            && std::none_of( optional.begin(), optional.end(),
                             [&]( auto s )
                             {
                                 return k == s;
                             } ) )
            throw std::invalid_argument( "unexpected or missing field" );
}
int integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT_MAX )
        || v.get<int64_t>() < INT_MIN || v.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return v.get<int>();
}
const JSON& array( const JSON& v, size_t max )
{
    if( !v.is_array() )
        throw std::invalid_argument( "expected array" );
    if( v.size() > max )
        throw std::invalid_argument( "input budget exceeded" );
    return v;
}
bool boolean( const JSON& v )
{
    if( !v.is_boolean() )
        throw std::invalid_argument( "expected bool" );
    return v.get<bool>();
}
std::string string( const JSON& v )
{
    if( !v.is_string() )
        throw std::invalid_argument( "expected string" );
    return v.get<std::string>();
}
double number( const JSON& v )
{
    if( !v.is_string() )
        throw std::invalid_argument( "expected binary64 hex" );
    const auto s = v.get<std::string>();
    if( s.size() != 16
        || !std::all_of( s.begin(), s.end(),
                         []( unsigned char c )
                         {
                             return std::isxdigit( c );
                         } ) )
        throw std::invalid_argument( "expected binary64 hex" );
    return std::bit_cast<double>( std::stoull( s, nullptr, 16 ) );
}
std::string bits( double x )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( x );
    return s.str();
}
VECTOR2I point( const JSON& v )
{
    array( v, 2 );
    if( v.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return { integer( v[0] ), integer( v[1] ) };
}
VECTOR2D pointD( const JSON& v )
{
    array( v, 2 );
    if( v.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return { number( v[0] ), number( v[1] ) };
}
JSON pt( const VECTOR2I& p )
{
    return JSON{ p.x, p.y };
}
JSON box( const BOX2I& b )
{
    return JSON{ { "pos", pt( b.GetPosition() ) },
                 { "size", JSON{ b.GetSize().x, b.GetSize().y } },
                 { "initialized", b.IsValid() } };
}
SEG segment( const JSON& v )
{
    array( v, 2 );
    if( v.size() != 2 )
        throw std::invalid_argument( "expected segment" );
    return SEG( point( v[0] ), point( v[1] ) );
}
SHAPE_LINE_CHAIN chain( const JSON& v )
{
    array( v, 64 );
    SHAPE_LINE_CHAIN c;
    for( const auto& p : v )
        c.Append( point( p ), true );
    return c;
}
int sub( int a, int b )
{
    const int64_t x = int64_t( a ) - b;
    if( x < INT_MIN || x > INT_MAX )
        undefined();
    return static_cast<int>( x );
}
class PolygonFixture : public SHAPE_POLY_SET
{
public:
    void Seed( const SHAPE_LINE_CHAIN& c ) { m_polys.push_back( { c } ); }
};
template <typename Tag, typename Tag::Type Member>
struct Access
{
    friend typename Tag::Type get( Tag ) { return Member; }
};
struct GroupTag
{
    using Type = bool SHAPE_FILE_IO::*;
    friend Type       get( GroupTag );
};
struct ModeTag
{
    using Type = SHAPE_FILE_IO::IO_MODE SHAPE_FILE_IO::*;
    friend Type                         get( ModeTag );
};
template struct Access<GroupTag, &SHAPE_FILE_IO::m_groupActive>;
template struct Access<ModeTag, &SHAPE_FILE_IO::m_mode>;
struct Sandbox
{
    std::filesystem::path path;
    Sandbox()
    {
        char        p[] = "/tmp/kicad-geometry-p002-XXXXXX";
        const char* q = mkdtemp( p );
        if( !q )
            throw std::runtime_error( "temporary directory failed" );
        path = q;
    }
    ~Sandbox()
    {
        std::error_code e;
        std::filesystem::remove_all( path, e );
    }
};
class HeaderSet : public VERTEX_SET
{
public:
    explicit HeaderSet( int level ) :
            VERTEX_SET( level )
    {
    }
    JSON Snapshot() const
    {
        return JSON{ { "bbox", box( m_bbox ) },
                     { "simplification", m_simplificationLevel },
                     { "vertices", m_vertices.size() },
                     { "reflex_entries", m_reflexIndex.size() },
                     { "reflex_valid", m_reflexIndexValid } };
    }
};
using VertexStore = std::vector<std::unique_ptr<VERTEX>>;
VERTEX* required( VERTEX* p )
{
    if( !p )
        undefined();
    return p;
}
std::vector<VERTEX*> walk( VERTEX* start, size_t n )
{
    std::vector<VERTEX*> rows{ required( start ) };
    for( VERTEX* p = start->next; p && p != start; p = p->next )
    {
        if( rows.size() >= n )
            throw std::invalid_argument( "nonterminating vertex traversal" );
        rows.push_back( p );
    }
    return rows;
}
bool vertexLess( const VERTEX* a, const VERTEX* b )
{
    if( a->z != b->z )
        return a->z < b->z;
    if( a->x != b->x )
        return a->x < b->x;
    if( a->y != b->y )
        return a->y < b->y;
    return a->i < b->i;
}
void guardSort( VERTEX* start, size_t n )
{
    const auto rows = walk( start, n );
    if( std::none_of( rows.begin(), rows.end(),
                      []( const VERTEX* p )
                      {
                          return std::isnan( p->x ) || std::isnan( p->y );
                      } ) )
        return;
    // Check strict-weak ordering on the actual bounded fixture domain, rather than
    // treating all NaNs as undefined. Pure equivalence classes of NaNs are defined.
    for( auto a : rows )
        for( auto b : rows )
            for( auto c : rows )
            {
                if( vertexLess( a, b ) && vertexLess( b, c ) && !vertexLess( a, c ) )
                    undefined();
                const auto eq = []( auto x, auto y )
                {
                    return !vertexLess( x, y ) && !vertexLess( y, x );
                };
                if( eq( a, b ) && eq( b, c ) && !eq( a, c ) )
                    undefined();
            }
}
void guardRemove( VERTEX* v )
{
    required( v );
    required( v->next );
    required( v->prev );
}
void guardOrder( VERTEX* v )
{
    // Real parents below have positive nonzero extents. zOrder clamps infinities;
    // a NaN breaks std::clamp's ordering and its subsequent uint32 conversion.
    if( !v->z && ( !v->parent || std::isnan( v->x ) || std::isnan( v->y ) ) )
        undefined();
}
void guardArea( VERTEX* start, VERTEX* end, size_t n )
{
    VERTEX* p = start;
    size_t  visited = 0;
    do
    {
        if( visited++ >= n )
            throw std::invalid_argument( "nonterminating vertex traversal" );
        p = required( required( p )->next );
    } while( p != start && p != end );
}
void guardUpdate( VERTEX* start, size_t n )
{
    VERTEX* p = required( start->next );
    size_t  budget = ( n + 1 ) * ( n + 1 );
    while( p != start )
    {
        if( !budget-- )
            throw std::invalid_argument( "nonterminating vertex traversal" );
        if( *p == *required( p->next ) )
        {
            p = required( p->prev );
            guardRemove( required( p->next ) );
            p->next->remove();
            if( p == p->next )
                break;
        }
        guardOrder( p );
        p->updateOrder();
        p = required( p->next );
    }
    guardOrder( start );
    start->updateOrder();
    guardSort( start, n );
}
JSON vertices( const JSON& v )
{
    keys( v, { "op", "vertices", "action", "start" }, { "end", "other", "triangle", "level" } );
    const auto& input = array( v.at( "vertices" ), 128 );
    const int   level = v.contains( "level" ) ? integer( v.at( "level" ) ) : 0;
    HeaderSet   set( level );
    HeaderSet   parent0( 0 ), parent1( 1 );
    parent0.SetBoundingBox( BOX2I( VECTOR2I( -100, -100 ), VECTOR2I( 200, 200 ) ) );
    parent1.SetBoundingBox( BOX2I( VECTOR2I( -10, -20 ), VECTOR2I( 20, 40 ) ) );
    std::array<VERTEX_SET*, 2>                    parents{ &parent0, &parent1 };
    VertexStore                                   nodes;
    std::map<uint64_t, std::unique_ptr<uint64_t>> users;
    auto                                          unsignedValue = []( const JSON& x, const char* message ) -> uint64_t
    {
        if( !x.is_number_integer() || ( !x.is_number_unsigned() && x.get<int64_t>() < 0 ) )
            throw std::invalid_argument( message );
        return x.get<uint64_t>();
    };
    for( const auto& row : input )
    {
        keys( row, { "i", "x", "y" },
              { "parent", "user", "prev", "next", "z", "prev_z", "next_z", "blocker", "reflex" } );
        VERTEX_SET* parent = nullptr;
        void*       user = nullptr;
        if( row.contains( "parent" ) && !row.at( "parent" ).is_null() )
        {
            int p = integer( row.at( "parent" ) );
            if( p < 0 || p >= 2 )
                throw std::invalid_argument( "invalid parent" );
            parent = parents[p];
        }
        if( row.contains( "user" ) && !row.at( "user" ).is_null() )
        {
            const uint64_t u = unsignedValue( row.at( "user" ), "invalid user token" );
            auto&          stored = users[u];
            if( !stored )
                stored = std::make_unique<uint64_t>( u );
            user = stored.get();
        }
        nodes.push_back( std::make_unique<VERTEX>( integer( row.at( "i" ) ), number( row.at( "x" ) ),
                                                   number( row.at( "y" ) ), parent, user ) );
    }
    auto pointer = [&]( const JSON& j ) -> VERTEX*
    {
        if( j.is_null() )
            return nullptr;
        const int i = integer( j );
        if( i < 0 || size_t( i ) >= nodes.size() )
            undefined();
        return nodes[i].get();
    };
    for( size_t i = 0; i < nodes.size(); ++i )
    {
        const auto& row = input[i];
        auto&       x = *nodes[i];
        for( auto [name, dst] : { std::pair{ "prev", &x.prev },
                                  { "next", &x.next },
                                  { "prev_z", &x.prevZ },
                                  { "next_z", &x.nextZ },
                                  { "blocker", &x.m_earBlocker } } )
            if( row.contains( name ) )
                *dst = pointer( row.at( name ) );
        if( row.contains( "z" ) )
        {
            const uint64_t z = unsignedValue( row.at( "z" ), "invalid z" );
            if( z > UINT32_MAX )
                throw std::invalid_argument( "invalid z" );
            x.z = uint32_t( z );
        }
        if( row.contains( "reflex" ) )
            x.m_inReflexIndex = boolean( row.at( "reflex" ) );
    }
    auto index = [&]( const VERTEX* p ) -> JSON
    {
        if( !p )
            return nullptr;
        for( size_t i = 0; i < nodes.size(); ++i )
            if( nodes[i].get() == p )
                return i;
        throw std::runtime_error( "unknown vertex identity" );
    };
    VERTEX*    start = required( pointer( v.at( "start" ) ) );
    const auto action = string( v.at( "action" ) );
    JSON       value = nullptr;
    if( action == "construct" )
    {
    }
    else if( action == "equal" )
    {
        if( !v.contains( "other" ) )
            throw std::invalid_argument( "unexpected or missing field" );
        value = *start == *required( pointer( v.at( "other" ) ) );
    }
    else if( action == "triangle" )
    {
        if( !v.contains( "triangle" ) )
            throw std::invalid_argument( "unexpected or missing field" );
        const auto& t = array( v.at( "triangle" ), 3 );
        if( t.size() != 3 )
            throw std::invalid_argument( "expected triangle" );
        value = start->inTriangle( *required( pointer( t[0] ) ), *required( pointer( t[1] ) ),
                                   *required( pointer( t[2] ) ) );
    }
    else if( action == "remove" )
    {
        guardRemove( start );
        start->remove();
    }
    else if( action == "z_sort" )
    {
        guardSort( start, nodes.size() );
        start->zSort();
    }
    else if( action == "area" )
    {
        VERTEX* end = v.contains( "end" ) ? pointer( v.at( "end" ) ) : nullptr;
        guardArea( start, end, nodes.size() );
        value = bits( start->area( end ) );
    }
    else if( action == "update_list" )
    {
        // Check the exact reached mutation/ordering domain on real copied objects.
        // This preflight never supplies a reply: the owned body is then called
        // again on the original genuine objects, with no dependency substitutions.
        VertexStore shadow;
        for( const auto& p : nodes )
        {
            auto copy = std::make_unique<VERTEX>( p->i, p->x, p->y, p->parent, p->m_userData );
            copy->prev = p->prev;
            copy->next = p->next;
            copy->z = p->z;
            copy->prevZ = p->prevZ;
            copy->nextZ = p->nextZ;
            copy->m_earBlocker = p->m_earBlocker;
            copy->m_inReflexIndex = p->m_inReflexIndex;
            shadow.push_back( std::move( copy ) );
        }
        auto remap = [&]( VERTEX* p ) -> VERTEX*
        {
            if( !p )
                return nullptr;
            return shadow[index( p ).get<size_t>()].get();
        };
        for( auto& p : shadow )
        {
            p->next = remap( p->next );
            p->prev = remap( p->prev );
            p->nextZ = remap( p->nextZ );
            p->prevZ = remap( p->prevZ );
            p->m_earBlocker = remap( p->m_earBlocker );
        }
        {
            oracle::kimath_log::PAUSE pause;
            guardUpdate( shadow[index( start ).get<size_t>()].get(), shadow.size() );
        }
        start->updateList();
    }
    else
        throw std::invalid_argument( "unknown vertex action" );
    JSON states = JSON::array();
    for( const auto& node : nodes )
    {
        const auto& x = *node;
        JSON        parent = nullptr, user = nullptr;
        if( x.parent == parents[0] )
            parent = 0;
        else if( x.parent == parents[1] )
            parent = 1;
        if( x.GetUserData() )
            for( const auto& [token, p] : users )
                if( p.get() == x.GetUserData() )
                    user = token;
        states.push_back( JSON{ { "i", x.i },
                                { "x", bits( x.x ) },
                                { "y", bits( x.y ) },
                                { "parent", parent },
                                { "user", user },
                                { "prev", index( x.prev ) },
                                { "next", index( x.next ) },
                                { "z", x.z },
                                { "prev_z", index( x.prevZ ) },
                                { "next_z", index( x.nextZ ) },
                                { "blocker", index( x.m_earBlocker ) },
                                { "reflex", x.m_inReflexIndex } } );
    }
    return JSON{ { "vertices", states }, { "value", value }, { "set", set.Snapshot() } };
}
JSON run( const JSON& v )
{
    if( !v.is_object() || !v.contains( "op" ) )
        throw std::invalid_argument( "unexpected or missing field" );
    const auto op = string( v.at( "op" ) );
    if( op == "typed" )
    {
        keys( v, { "op", "point", "types", "other_point", "other_types" }, { "point_type" } );
        const TYPED_POINT2I a( point( v.at( "point" ) ), integer( v.at( "types" ) ) ),
                b( point( v.at( "other_point" ) ), integer( v.at( "other_types" ) ) );
        JSON result{ { "point", pt( a.m_point ) },
                     { "types", a.m_types },
                     { "equal", a == b },
                     { "constants", JSON{ PT_NONE, PT_CENTER, PT_END, PT_MID, PT_QUADRANT, PT_CORNER, PT_INTERSECTION,
                                          PT_ON_ELEMENT } } };
        if( v.contains( "point_type" ) )
        {
            const int value = integer( v.at( "point_type" ) );
            if( value < 0 || value > 127 )
                undefined();
            const POINT_TYPE type = static_cast<POINT_TYPE>( value );
            result["enum"] = int( type );
        }
        return result;
    }
    if( op == "direction" )
    {
        keys( v, { "op", "scalar", "a", "b", "from", "same" } );
        const bool same = boolean( v.at( "same" ) );
        const auto scalar = string( v.at( "scalar" ) );
        bool       result;
        if( scalar == "i32" )
        {
            const auto a = point( v.at( "a" ) ), b = point( v.at( "b" ) ), f = point( v.at( "from" ) );
            // Guard both component differences in source evaluation order and the wide sum.
            const VECTOR2I direction = same ? VECTOR2I( sub( a.x, f.x ), sub( a.y, f.y ) ) : b;
            const VECTOR2I diff =
                    same ? VECTOR2I( sub( b.x, f.x ), sub( b.y, f.y ) ) : VECTOR2I( sub( a.x, f.x ), sub( a.y, f.y ) );
            const __int128 dot = __int128( diff.x ) * direction.x + __int128( diff.y ) * direction.y;
            if( dot < INT64_MIN || dot > INT64_MAX )
                undefined();
            result = same ? KIGEOM::PointsAreInSameDirection( a, b, f ) : KIGEOM::PointIsInDirection( a, b, f );
        }
        else if( scalar == "f64" )
        {
            const auto a = pointD( v.at( "a" ) ), b = pointD( v.at( "b" ) ), f = pointD( v.at( "from" ) );
            result = same ? KIGEOM::PointsAreInSameDirection( a, b, f ) : KIGEOM::PointIsInDirection( a, b, f );
        }
        else
            throw std::invalid_argument( "unknown scalar" );
        return JSON{ { "value", result } };
    }
    if( op == "roundrect" )
    {
        keys( v, { "op" }, { "rect", "radius", "normalize" } );
        ROUNDRECT r;
        if( v.contains( "rect" ) )
        {
            const auto& a = array( v.at( "rect" ), 4 );
            if( a.size() != 4 )
                throw std::invalid_argument( "expected rectangle" );
            if( !v.contains( "radius" ) )
                throw std::invalid_argument( "unexpected or missing field" );
            const int x = integer( a[0] ), y = integer( a[1] ), w = integer( a[2] ), h = integer( a[3] ),
                      radius = integer( v.at( "radius" ) );
            const bool normalize = v.contains( "normalize" ) ? boolean( v.at( "normalize" ) ) : false;
            // Normalization adds negative extents and negates them in int.
            if( w == INT_MIN || h == INT_MIN )
                undefined();
            if( normalize )
            {
                if( w < 0 )
                    sub( x, -w );
                if( h < 0 )
                    sub( y, -h );
            }
            r = ROUNDRECT( SHAPE_RECT( x, y, w, h ), radius, normalize );
        }
        const auto& rect = r.GetRect();
        return JSON{ { "position", pt( r.GetPosition() ) },
                     { "width", r.GetWidth() },
                     { "height", r.GetHeight() },
                     { "radius", r.GetRoundRadius() },
                     { "rect_type", int( rect.Type() ) },
                     { "rect_radius", rect.GetRadius() },
                     { "bbox", box( r.BBox() ) } };
    }
    if( op == "null" )
    {
        keys( v, { "op", "move", "angle", "center", "clearance", "segment", "actual", "location", "polygon",
                   "error_loc" } );
        SHAPE_NULL s;
        s.Move( point( v.at( "move" ) ) );
        s.Rotate( EDA_ANGLE( number( v.at( "angle" ) ), DEGREES_T ), point( v.at( "center" ) ) );
        const int      clearance = integer( v.at( "clearance" ) );
        int            actual = integer( v.at( "actual" ) );
        VECTOR2I       location = point( v.at( "location" ) );
        const bool     collide = s.Collide( segment( v.at( "segment" ) ), clearance, &actual, &location );
        PolygonFixture buffer;
        buffer.Seed( chain( v.at( "polygon" ) ) );
        const int loc = integer( v.at( "error_loc" ) );
        if( loc < 0 || loc > 1 )
            undefined();
        SHAPE* base = &s;
        base->TransformToPolygon( buffer, clearance, static_cast<ERROR_LOC>( loc ) );
        std::unique_ptr<SHAPE> clone( s.Clone() );
        if( !clone )
            throw std::runtime_error( "null clone allocation" );
        JSON polygon = JSON::array();
        for( const auto& p : buffer.Outline( 0 ).CPoints() )
            polygon.push_back( pt( p ) );
        return JSON{ { "type", int( s.Type() ) },
                     { "solid", s.IsSolid() },
                     { "null", s.IsNull() },
                     { "bbox", box( s.BBox( clearance ) ) },
                     { "collide", collide },
                     { "actual", actual },
                     { "location", pt( location ) },
                     { "clone_type", int( clone->Type() ) },
                     { "clone_distinct", clone.get() != &s },
                     { "polygon", polygon } };
    }
    if( op == "transform" )
    {
        keys( v, { "op", "translate", "rotate", "scales", "set_translate", "set_rotate", "set_scales", "point" } );
        const auto& scales = array( v.at( "scales" ), 2 );
        const auto& next = array( v.at( "set_scales" ), 2 );
        if( scales.size() != 2 || next.size() != 2 )
            throw std::invalid_argument( "expected scales" );
        TRANSFORM_TRS       t( point( v.at( "translate" ) ), EDA_ANGLE( number( v.at( "rotate" ) ), DEGREES_T ),
                               number( scales[0] ), number( scales[1] ) );
        const TRANSFORM_TRS old = t;
        t.SetTranslate( point( v.at( "set_translate" ) ) );
        t.SetRotate( EDA_ANGLE( number( v.at( "set_rotate" ) ), DEGREES_T ) );
        t.SetScale( number( next[0] ), number( next[1] ) );
        const auto p = t.Apply( VECTOR2D( point( v.at( "point" ) ) ) );
        return JSON{ { "translate", pt( t.GetTranslate() ) },
                     { "rotate", bits( t.GetRotate().AsDegrees() ) },
                     { "scales", JSON{ bits( t.GetScaleX() ), bits( t.GetScaleY() ) } },
                     { "unequal", t != old },
                     { "applied", JSON{ bits( p.x ), bits( p.y ) } } };
    }
    if( op == "segments" )
    {
        keys( v, { "op", "segments", "queries", "lookup" } );
        std::vector<SEG> segs;
        for( const auto& row : array( v.at( "segments" ), 256 ) )
            segs.push_back( segment( row ) );
        const SEGMENT_INDEX index( segs );
        JSON                lookup = nullptr;
        if( !v.at( "lookup" ).is_null() )
        {
            const int i = integer( v.at( "lookup" ) );
            if( i < 0 || size_t( i ) >= index.size() )
                undefined();
            const auto& s = index.Segment( i );
            lookup = JSON{ pt( s.A ), pt( s.B ) };
        }
        JSON queries = JSON::array();
        for( const auto& q : array( v.at( "queries" ), 64 ) )
        {
            keys( q, { "segment", "padding", "stop" } );
            const auto s = segment( q.at( "segment" ) );
            const int  padding = integer( q.at( "padding" ) );
            if( !q.at( "stop" ).is_number_unsigned()
                && ( !q.at( "stop" ).is_number_integer() || q.at( "stop" ).get<int64_t>() < 0 ) )
                throw std::invalid_argument( "invalid stop" );
            const uint64_t stop = q.at( "stop" ).get<uint64_t>();
            JSON           ids = JSON::array();
            index.VisitCandidates( s, padding,
                                   [&]( int i )
                                   {
                                       ids.push_back( i );
                                       return stop == 0 || ids.size() < stop;
                                   } );
            queries.push_back( ids );
        }
        return JSON{ { "size", index.size() }, { "lookup", lookup }, { "queries", queries } };
    }
    if( op == "write" )
    {
        keys( v, { "op", "points", "closed" }, { "name", "group" } );
        auto c = chain( v.at( "points" ) );
        c.SetClosed( boolean( v.at( "closed" ) ) );
        const std::string name = v.contains( "name" ) ? string( v.at( "name" ) ) : "<noname>";
        if( name.size() > 64 )
            throw std::invalid_argument( "input budget exceeded" );
        const std::optional<std::string> group =
                v.contains( "group" ) ? std::optional<std::string>( string( v.at( "group" ) ) ) : std::nullopt;
        if( group && group->size() > 64 )
            throw std::invalid_argument( "input budget exceeded" );
        Sandbox    sandbox;
        const auto file = sandbox.path / "trace";
        JSON       state;
        {
            SHAPE_FILE_IO io( file.string(), SHAPE_FILE_IO::IOM_WRITE );
            if( group )
                io.BeginGroup( *group );
            if( v.contains( "name" ) )
                io.Write( c, name );
            else
                io.Write( c );
            state = JSON{ { "group_active", io.*get( GroupTag{} ) }, { "mode", int( io.*get( ModeTag{} ) ) } };
        }
        std::ifstream f( file, std::ios::binary );
        if( !f )
            throw std::runtime_error( "temporary output missing" );
        std::vector<uint8_t> bytes( ( std::istreambuf_iterator<char>( f ) ), {} );
        return JSON{ { "bytes", bytes }, { "state", state } };
    }
    if( op == "vertices" )
        return vertices( v );
    throw std::invalid_argument( "unknown operation" );
}
} // namespace

namespace oracle
{
void RegisterGeometryPureP002( REGISTRY& r )
{
    r.Add( PURE_GEOMETRY_UNIT, "libs/kimath/include/geometry/vertex_set.h", kimath_log::Logged<run> );
}
} // namespace oracle
