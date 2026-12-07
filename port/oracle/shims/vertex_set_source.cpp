// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad geometry/vertex_set.h; copyright The KiCad Developers.
// Based on Uniform Plane Subdivision by Lamot and Žalik; derived from K-3D
// (C) 2005-2006 Romain Behar, GPL-2-or-later, and earcut (C) 2016 Mapbox, ISC:
// Permission to use, copy, modify, and/or distribute this software for any purpose
// with or without fee is hereby granted, provided that the above copyright notice
// and this permission notice appear in all copies.
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
// REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
// AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
// INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
// LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
// OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
// PERFORMANCE OF THIS SOFTWARE.
// Native replies call unchanged vertex_set.cpp. The preflight below checks only
// reached undefined casts/dereferences and nonterminating walks on a separate
// genuine request graph; its results never supply protocol values.
// Guard control flow derived from KiCad, Copyright The KiCad Developers.
#include "registry.h"
#include "kimath_log.h"
#include <geometry/vertex_set.h>
#include <algorithm>
#include <bit>
#include <cmath>
#include <climits>
#include <iomanip>
#include <locale>
#include <map>
#include <memory>
#include <sstream>
namespace
{
using oracle::JSON;
constexpr const char* VERTEX_SOURCE_UNIT = "libs.kimath.src.geometry.vertex_set.application.pure.p001";
constexpr const char* DOMAIN = "undefined vertex source operation";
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

uint64_t token( const JSON& v, const char* message )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        throw std::invalid_argument( message );
    return v.get<uint64_t>();
}
uint32_t zvalue( const JSON& v )
{
    auto n = token( v, "invalid z" );
    if( n > UINT32_MAX )
        throw std::invalid_argument( "invalid z" );
    return uint32_t( n );
}
BOX2I bbox( const JSON& v )
{
    if( v.is_null() )
        return BOX2I();
    array( v, 4 );
    if( v.size() != 4 )
        throw std::invalid_argument( "expected box" );
    BOX2I b;
    b.SetOrigin( { integer( v[0] ), integer( v[1] ) } );
    const auto size = []( const JSON& value ) -> int64_t
    {
        if( !value.is_number_integer() || ( value.is_number_unsigned() && value.get<uint64_t>() > INT64_MAX ) )
            throw std::invalid_argument( "box size out of range" );
        return value.get<int64_t>();
    };
    b.SetSize( VECTOR2L( size( v[2] ), size( v[3] ) ) );
    return b;
}
JSON boxState( const BOX2I& b )
{
    return JSON{ { "origin", { b.GetX(), b.GetY() } },
                 { "size", { b.GetWidth(), b.GetHeight() } },
                 { "valid", b.IsValid() } };
}
VERTEX* required( VERTEX* p )
{
    if( !p )
        undefined();
    return p;
}
class SourceSet : public VERTEX_SET
{
public:
    using VERTEX_SET::area;
    using VERTEX_SET::buildReflexIndex;
    using VERTEX_SET::getNextOutlineVertex;
    using VERTEX_SET::getPrevOutlineVertex;
    using VERTEX_SET::locallyInside;
    using VERTEX_SET::middleInside;
    using VERTEX_SET::REFLEX_ENTRY;
    using VERTEX_SET::same_point;
    using VERTEX_SET::VERTEX_SET;
    using VERTEX_SET::zOrder;
    auto&        storage() { return m_vertices; }
    auto&        index() { return m_reflexIndex; }
    bool&        valid() { return m_reflexIndexValid; }
    const BOX2I& box() const { return m_bbox; }
    int64_t      level() const { return m_simplificationLevel; }
};
struct Scene
{
    std::vector<std::unique_ptr<SourceSet>> parents;
    std::vector<std::unique_ptr<VERTEX>>    fixture;
    std::vector<VERTEX*>                    nodes;
    std::map<VERTEX*, size_t>               ids;
    std::map<void*, uint64_t>*              userTokens = nullptr;
    SourceSet*                              parent( const JSON& j )
    {
        auto n = integer( j );
        if( n < 0 )
            throw std::invalid_argument( "invalid parent" );
        auto i = size_t( n );
        if( i >= parents.size() )
            throw std::invalid_argument( "invalid parent" );
        return parents[i].get();
    }
    VERTEX* ptr( const JSON& j )
    {
        if( j.is_null() )
            return nullptr;
        auto i = integer( j );
        if( i < 0 || size_t( i ) >= nodes.size() )
            undefined();
        return nodes[i];
    }
    JSON id( VERTEX* p ) const
    {
        if( !p )
            return nullptr;
        auto it = ids.find( p );
        if( it == ids.end() )
            throw std::runtime_error( "unbound native vertex" );
        return it->second;
    }
    void discover()
    {
        for( auto& p : parents )
            for( auto& v : p->storage() )
                if( !ids.contains( &v ) )
                {
                    ids[&v] = nodes.size();
                    nodes.push_back( &v );
                }
    }
    JSON snapshot()
    {
        JSON ps = JSON::array(), vs = JSON::array();
        for( auto& p : parents )
        {
            JSON owned = JSON::array(), idx = JSON::array();
            for( auto& v : p->storage() )
                owned.push_back( id( &v ) );
            for( auto& e : p->index() )
                idx.push_back( JSON{ { "z", e.z }, { "x", bits( e.x ) }, { "y", bits( e.y ) }, { "v", id( e.v ) } } );
            ps.push_back( JSON{ { "bbox", boxState( p->box() ) },
                                { "simplification", p->level() },
                                { "owned", owned },
                                { "valid", p->valid() },
                                { "index", idx } } );
        }
        for( auto v : nodes )
        {
            JSON par = nullptr;
            for( size_t i = 0; i < parents.size(); ++i )
                if( v->parent == parents[i].get() )
                    par = i;
            vs.push_back( JSON{ { "i", v->i },
                                { "x", bits( v->x ) },
                                { "y", bits( v->y ) },
                                { "parent", par },
                                { "user", v->m_userData ? JSON( userTokens->at( v->m_userData ) ) : JSON( nullptr ) },
                                { "prev", id( v->prev ) },
                                { "next", id( v->next ) },
                                { "z", v->z },
                                { "prev_z", id( v->prevZ ) },
                                { "next_z", id( v->nextZ ) },
                                { "blocker", id( v->m_earBlocker ) },
                                { "reflex", v->m_inReflexIndex } } );
        }
        return JSON{ { "vertices", vs }, { "parents", ps } };
    }
};
// User data is never dereferenced. A request-owned address table supports the
// entire uint64 token range, including UINT64_MAX, without pointer arithmetic.
struct Users
{
    std::map<uint64_t, std::unique_ptr<int>> values;
    std::map<void*, uint64_t>                reverse;
    void*                                    get( const JSON& j )
    {
        if( j.is_null() )
            return nullptr;
        auto  n = token( j, "invalid user token" );
        auto& p = values[n];
        if( !p )
            p = std::make_unique<int>( 0 );
        reverse[p.get()] = n;
        return p.get();
    }
};
void guardZ( SourceSet* p, double x, double y )
{
    if( !p )
        undefined();
    double a = std::clamp( ( x - p->box().GetX() ) / p->box().GetWidth(), 0.0, 1.0 );
    double b = std::clamp( ( y - p->box().GetY() ) / p->box().GetHeight(), 0.0, 1.0 );
    if( std::isnan( a ) || std::isnan( b ) )
        undefined();
}
SourceSet* source( VERTEX* v )
{
    return static_cast<SourceSet*>( required( v )->parent );
}
void guardOrder( VERTEX* v )
{
    if( !required( v )->z )
        guardZ( source( v ), v->x, v->y );
}
void guardRemove( VERTEX* v )
{
    required( required( v )->next );
    required( v->prev );
}
double area( SourceSet* p, VERTEX* a, VERTEX* b, VERTEX* c )
{
    if( !p )
        undefined();
    return p->area( required( a ), required( b ), required( c ) );
}
void guardSplit( VERTEX* a, VERTEX* b )
{
    required( a );
    if( !a->parent )
        undefined();
    for( double x : { a->x, a->y } )
    {
        double t = std::trunc( x );
        if( !std::isfinite( t ) || t < INT_MIN || t > INT_MAX )
            undefined();
    }
    required( b );
    required( a->next );
    required( b->prev );
}
void loop( size_t& n, size_t max )
{
    if( n++ >= max )
        throw std::invalid_argument( "nonterminating vertex traversal" );
}
void guardBuild( SourceSet* p, VERTEX* start, size_t max )
{
    auto   v = required( start );
    size_t n = 0;
    do
    {
        loop( n, max );
        if( area( p, v->prev, v, v->next ) >= 0 )
            guardOrder( v );
        v = required( v->next );
    } while( v != start );
}
VERTEX* outline( SourceSet* p, VERTEX* v, bool forward )
{
    required( v );
    for( auto z : { v->nextZ, v->prevZ } )
    {
        if( p->same_point( v, z ) )
        {
            if( forward )
            {
                if( p->same_point( v->next, z->prev ) && v->y == required( v->next )->y )
                    return z->next;
            }
            else if( v->y == required( v->prev )->y )
                return z->prev;
        }
    }
    return forward ? v->next : v->prev;
}
void guardLocal( SourceSet* p, VERTEX* a, VERTEX* b )
{
    auto an = outline( p, a, true ), ap = outline( p, a, false );
    if( area( p, ap, a, an ) < 0 )
    {
        if( area( p, a, b, an ) >= 0 )
            area( p, a, ap, b );
    }
    else if( !( area( p, a, b, ap ) < 0 ) )
        area( p, a, an, b );
}
void guardMiddle( VERTEX* a, VERTEX* b, size_t max )
{
    required( b );
    auto   v = required( a );
    size_t n = 0;
    do
    {
        loop( n, max );
        v = required( v->next );
    } while( v != a );
}
void guardEar( VERTEX* b, bool matching, size_t max )
{
    required( b );
    auto  a = b->prev, c = b->next;
    auto  p = source( b );
    void* user = b->m_userData;
    if( matching )
    {
        size_t n = 0;
        while( required( a )->GetUserData() != user )
        {
            loop( n, max );
            a = a->prev;
        }
        n = 0;
        while( required( c )->GetUserData() != user )
        {
            loop( n, max );
            c = c->next;
        }
    }
    if( area( p, a, b, c ) >= 0 )
        return;
    auto blocks = [&]( VERTEX* v )
    {
        required( v );
        return ( !matching || v->GetUserData() == user ) && v != a && v != c && v->inTriangle( *a, *b, *c )
               && area( p, v->prev, v, v->next ) >= 0;
    };
    if( b->m_earBlocker && b->m_earBlocker->next && blocks( b->m_earBlocker ) )
        return;
    double minX = std::min( a->x, std::min( b->x, c->x ) ), minY = std::min( a->y, std::min( b->y, c->y ) );
    double maxX = std::max( a->x, std::max( b->x, c->x ) ), maxY = std::max( a->y, std::max( b->y, c->y ) );
    guardZ( p, minX, minY );
    guardZ( p, maxX, maxY );
    auto minZ = p->zOrder( minX, minY ), maxZ = p->zOrder( maxX, maxY );
    if( !matching && p->valid() )
    {
        bool seen = false;
        for( auto& e : p->index() )
        {
            if( e.z < minZ )
            {
                if( seen )
                    undefined();
            }
            else
                seen = true;
        }
        auto it = std::lower_bound( p->index().begin(), p->index().end(), minZ,
                                    []( auto& e, uint32_t z )
                                    {
                                        return e.z < z;
                                    } );
        for( ; it != p->index().end() && it->z <= maxZ; ++it )
        {
            if( ( c->x - it->x ) * ( a->y - it->y ) - ( a->x - it->x ) * ( c->y - it->y ) < 0
                || ( a->x - it->x ) * ( b->y - it->y ) - ( b->x - it->x ) * ( a->y - it->y ) < 0
                || ( b->x - it->x ) * ( c->y - it->y ) - ( c->x - it->x ) * ( b->y - it->y ) < 0 )
                continue;
            if( required( it->v )->next && blocks( it->v ) )
                return;
        }
    }
    else
    {
        size_t n = 0;
        for( auto v = b->nextZ; v && v->z <= maxZ; v = v->nextZ )
        {
            loop( n, max );
            if( blocks( v ) )
                return;
        }
        n = 0;
        for( auto v = b->prevZ; v && v->z >= minZ; v = v->prevZ )
        {
            loop( n, max );
            if( blocks( v ) )
                return;
        }
    }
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
    // z partitions the comparator before any coordinate is read. Within one z
    // group, a NaN x compares equivalent to every member, so all finite-x
    // members must be one equivalence class. The same rule applies to NaN y
    // within an equal finite-x group. Finite (y, i) keys are totally ordered;
    // comparing them to one finite representative detects every distinct key.
    // NaNs never enter std::map's own ordered keys. This takes O(n log n), even
    // when source insertions grow the list far beyond the initial fixture cap.
    struct Y_GROUP
    {
        bool          nan = false;
        bool          distinct = false;
        const VERTEX* finite = nullptr;
    };
    struct Z_GROUP
    {
        bool                      nan = false;
        std::map<double, Y_GROUP> finite;
    };
    std::map<uint32_t, Z_GROUP> groups;
    for( const VERTEX* v : rows )
    {
        auto& z = groups[v->z];
        if( std::isnan( v->x ) )
        {
            z.nan = true;
            continue;
        }
        auto& y = z.finite[v->x];
        if( std::isnan( v->y ) )
            y.nan = true;
        else if( !y.finite )
            y.finite = v;
        else if( vertexLess( y.finite, v ) || vertexLess( v, y.finite ) )
            y.distinct = true;
    }
    for( const auto& [zKey, z] : groups )
    {
        if( z.nan && z.finite.size() > 1 )
            undefined();
        for( const auto& [xKey, y] : z.finite )
            if( y.distinct && ( z.nan || y.nan ) )
                undefined();
    }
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

VERTEX* guardCreate( SourceSet* p, const SHAPE_LINE_CHAIN& points, VERTEX* tail, void* user )
{
    double sum = 0;
    for( int i = 0; i < points.PointCount(); ++i )
    {
        VECTOR2D a = points.CPoint( i ), b = points.CPoint( i + 1 );
        sum += ( b.x - a.x ) * ( b.y + a.y );
    }
    VECTOR2I last;
    bool     first = true;
    for( int j = 0; j < points.PointCount(); ++j )
    {
        int      i = sum > 0 ? points.PointCount() - 1 - j : j;
        auto     pt = points.CPoint( i );
        __int128 dx = int64_t( pt.x ) - int64_t( last.x ), dy = int64_t( pt.y ) - int64_t( last.y );
        if( !first && ( dx * dx + dy * dy ) > INT64_MAX )
            undefined();
        if( first || dx * dx + dy * dy > p->level() )
        {
            if( tail )
                required( tail->next );
            tail = p->insertVertex( i, pt, tail, user );
            last = pt;
            first = false;
        }
    }
    if( tail && *tail == *required( tail->next ) )
    {
        guardRemove( tail->next );
        tail->next->remove();
    }
    return tail;
}
JSON run( const JSON& v, bool checking )
{
    keys( v, { "parents", "vertices", "steps" } );
    Scene s;
    Users users;
    s.userTokens = &users.reverse;
    const auto& ps = array( v.at( "parents" ), 4 );
    for( auto& p : ps )
    {
        keys( p, { "level", "bbox" }, { "valid", "index" } );
        auto set = std::make_unique<SourceSet>( integer( p.at( "level" ) ) );
        set->SetBoundingBox( bbox( p.at( "bbox" ) ) );
        s.parents.push_back( std::move( set ) );
    }
    const auto& rows = array( v.at( "vertices" ), 128 );
    for( auto& row : rows )
    {
        keys( row, { "i", "x", "y" },
              { "parent", "user", "prev", "next", "z", "prev_z", "next_z", "blocker", "reflex" } );
        auto par = row.contains( "parent" ) && !row.at( "parent" ).is_null() ? s.parent( row.at( "parent" ) ) : nullptr;
        auto vert =
                std::make_unique<VERTEX>( integer( row.at( "i" ) ), number( row.at( "x" ) ), number( row.at( "y" ) ),
                                          par, users.get( row.value( "user", JSON( nullptr ) ) ) );
        s.ids[vert.get()] = s.nodes.size();
        s.nodes.push_back( vert.get() );
        s.fixture.push_back( std::move( vert ) );
    }
    for( size_t i = 0; i < rows.size(); ++i )
    {
        auto& r = rows[i];
        auto  v = s.nodes[i];
        for( auto [k, d] : { std::pair{ "prev", &v->prev },
                             { "next", &v->next },
                             { "prev_z", &v->prevZ },
                             { "next_z", &v->nextZ },
                             { "blocker", &v->m_earBlocker } } )
            if( r.contains( k ) )
                *d = s.ptr( r.at( k ) );
        if( r.contains( "z" ) )
            v->z = zvalue( r.at( "z" ) );
        if( r.contains( "reflex" ) )
            v->m_inReflexIndex = boolean( r.at( "reflex" ) );
    }
    for( size_t i = 0; i < ps.size(); ++i )
    {
        auto& p = ps[i];
        auto  set = s.parents[i].get();
        if( p.contains( "index" ) )
            for( auto& e : array( p.at( "index" ), 128 ) )
            {
                keys( e, { "z", "x", "y", "v" } );
                set->index().push_back( { zvalue( e.at( "z" ) ), number( e.at( "x" ) ), number( e.at( "y" ) ),
                                          required( s.ptr( e.at( "v" ) ) ) } );
            }
        if( p.contains( "valid" ) )
            set->valid() = boolean( p.at( "valid" ) );
    }
    JSON results = JSON::array();
    for( auto& op : array( v.at( "steps" ), 64 ) )
    {
        if( !op.is_object() || !op.contains( "op" ) )
            throw std::invalid_argument( "unexpected or missing field" );
        auto name = string( op.at( "op" ) );
        auto par = [&]()
        {
            return s.parent( op.value( "parent", JSON( 0 ) ) );
        };
        auto ptr = [&]( const char* key )
        {
            return required( s.ptr( op.at( key ) ) );
        };
        JSON answer = nullptr;
        if( name == "bbox" )
        {
            keys( op, { "op", "box" }, { "parent" } );
            par()->SetBoundingBox( bbox( op.at( "box" ) ) );
        }
        else if( name == "z_order" )
        {
            keys( op, { "op", "x", "y" }, { "parent" } );
            auto   p = par();
            double x = number( op.at( "x" ) ), y = number( op.at( "y" ) );
            if( checking )
                guardZ( p, x, y );
            answer = p->zOrder( x, y );
        }
        else if( name == "insert" )
        {
            keys( op, { "op", "i", "point", "last" }, { "parent", "user" } );
            auto p = par();
            int  i = integer( op.at( "i" ) );
            auto pointValue = point( op.at( "point" ) );
            auto last = s.ptr( op.at( "last" ) );
            auto user = users.get( op.value( "user", JSON( nullptr ) ) );
            if( checking && last )
                required( last->next );
            auto result = p->insertVertex( i, pointValue, last, user );
            s.discover();
            answer = s.id( result );
        }
        else if( name == "create" )
        {
            keys( op, { "op", "points", "tail" }, { "parent", "user" } );
            auto             p = par();
            SHAPE_LINE_CHAIN points;
            for( auto& q : array( op.at( "points" ), 64 ) )
                points.Append( point( q ), true );
            auto tail = s.ptr( op.at( "tail" ) );
            auto user = users.get( op.value( "user", JSON( nullptr ) ) );
            auto result = checking ? guardCreate( p, points, tail, user ) : p->createList( points, tail, user );
            s.discover();
            answer = s.id( result );
        }
        else if( name == "split" )
        {
            keys( op, { "op", "a", "b" } );
            auto a = ptr( "a" ), b = s.ptr( op.at( "b" ) );
            if( checking )
                guardSplit( a, b );
            auto result = a->split( b );
            s.discover();
            answer = s.id( result );
        }
        else if( name == "update_order" )
        {
            keys( op, { "op", "v" } );
            auto v = ptr( "v" );
            if( checking )
                guardOrder( v );
            v->updateOrder();
        }
        else if( name == "area" )
        {
            keys( op, { "op", "a", "b", "c" }, { "parent" } );
            auto p = par();
            auto a = ptr( "a" ), b = ptr( "b" ), c = ptr( "c" );
            answer = bits( p->area( a, b, c ) );
        }
        else if( name == "build_reflex" )
        {
            keys( op, { "op", "v" }, { "parent" } );
            auto p = par();
            auto start = ptr( "v" );
            if( checking )
                guardBuild( p, start, s.nodes.size() );
            p->buildReflexIndex( start );
        }
        else if( name == "same" )
        {
            keys( op, { "op", "a", "b" }, { "parent" } );
            auto p = par();
            answer = p->same_point( s.ptr( op.at( "a" ) ), s.ptr( op.at( "b" ) ) );
        }
        else if( name == "next" || name == "prev" )
        {
            keys( op, { "op", "v" }, { "parent" } );
            auto p = par();
            auto v = ptr( "v" );
            if( checking )
                outline( p, v, name == "next" );
            answer = s.id( name == "next" ? p->getNextOutlineVertex( v ) : p->getPrevOutlineVertex( v ) );
        }
        else if( name == "locally_inside" || name == "middle_inside" )
        {
            keys( op, { "op", "a", "b" }, { "parent" } );
            auto p = par();
            auto a = ptr( "a" ), b = ptr( "b" );
            if( checking )
            {
                if( name == "locally_inside" )
                    guardLocal( p, a, b );
                else
                    guardMiddle( a, b, s.nodes.size() );
            }
            answer = name == "locally_inside" ? p->locallyInside( a, b ) : p->middleInside( a, b );
        }
        else if( name == "is_ear" )
        {
            keys( op, { "op", "v" }, { "matching" } );
            auto v = ptr( "v" );
            bool matching = op.contains( "matching" ) ? boolean( op.at( "matching" ) ) : false;
            if( checking )
                guardEar( v, matching, s.nodes.size() );
            answer = v->isEar( matching );
        }
        else if( name == "remove" || name == "update_list" || name == "z_sort" )
        {
            keys( op, { "op", "v" } );
            auto v = ptr( "v" );
            if( checking )
            {
                if( name == "remove" )
                    guardRemove( v );
                else if( name == "update_list" )
                    guardUpdate( v, s.nodes.size() );
                else
                    guardSort( v, s.nodes.size() );
            }
            if( name == "remove" )
                v->remove();
            else if( name == "update_list" )
            {
                if( checking )
                    v->zSort();
                else
                    v->updateList();
            }
            else
                v->zSort();
        }
        else
            throw std::invalid_argument( "unknown vertex action" );
        if( !checking )
            results.push_back( JSON{ { "answer", answer }, { "state", s.snapshot() } } );
    }
    return checking ? JSON( nullptr ) : JSON{ { "steps", results }, { "state", s.snapshot() } };
}
JSON Run( const JSON& v )
{
    {
        oracle::kimath_log::PAUSE pause;
        run( v, true );
    }
    return run( v, false );
}
} // namespace
namespace oracle
{
void RegisterVertexSetSource( REGISTRY& r )
{
    r.Add( VERTEX_SOURCE_UNIT, "libs/kimath/src/geometry/vertex_set.cpp", kimath_log::Logged<Run> );
}
} // namespace oracle
