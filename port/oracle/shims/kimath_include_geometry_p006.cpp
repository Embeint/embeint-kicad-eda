// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned SHAPE_RECT, SHAPE_SEGMENT and SHAPE_SIMPLE inline bodies. Every reply
// comes from the real objects. Guards only refuse the exact undefined arithmetic path.
#include "registry.h"
#include "kimath_log.h"
#include "shape_basic_guard.h"
#include <geometry/shape_rect.h>
#include <geometry/shape_compound.h>
#include <geometry/shape_segment.h>
#include <geometry/shape_simple.h>
#include <bit>
#include <iomanip>
#include <locale>
#include <memory>
#include <new>
#include <sstream>

namespace shape_basic_allocation
{
// Native harness only: arm for the next scalar allocation during the genuine Clone call.
// Every unarmed allocation forwards unchanged to the real C++ allocation runtime.
bool fail = false;
std::size_t refusedSize = 0;
class FAILURE_SCOPE
{
public:
    explicit FAILURE_SCOPE( bool aFail ) { refusedSize = 0; fail = aFail; }
    ~FAILURE_SCOPE() { fail = false; }
    FAILURE_SCOPE( const FAILURE_SCOPE& ) = delete;
    FAILURE_SCOPE& operator=( const FAILURE_SCOPE& ) = delete;
};
}
extern "C" void* __real__Znwm( std::size_t );
extern "C" void* __wrap__Znwm( std::size_t aSize )
{
    if( shape_basic_allocation::fail )
    {
        shape_basic_allocation::refusedSize = aSize;
        shape_basic_allocation::fail = false;
        throw std::bad_alloc();
    }
    return __real__Znwm( aSize );
}

namespace
{
using oracle::JSON;
using namespace shape_basic_guard;
constexpr const char* P006_UNIT = "libs.kimath.include.geometry.application.ui.p006";

void keys( const JSON& v, std::initializer_list<const char*> required,
           std::initializer_list<const char*> optional = {} )
{
    if( !v.is_object() )
        throw std::invalid_argument( "expected object" );
    for( auto key : required )
        if( !v.contains( key ) )
            throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [key, value] : v.items() )
        if( std::none_of( required.begin(), required.end(), [&]( auto k ) { return key == k; } )
            && std::none_of( optional.begin(), optional.end(), [&]( auto k ) { return key == k; } ) )
            throw std::invalid_argument( "unexpected or missing field" );
}

std::string text( const JSON& v, const char* name )
{
    if( !v.contains( name ) || !v.at( name ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + name );
    return v.at( name ).get<std::string>();
}
int integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT_MAX )
        || v.get<int64_t>() < INT_MIN || v.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return v.get<int>();
}
int integer( const JSON& v, const char* name )
{
    if( !v.contains( name ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return integer( v.at( name ) );
}
int optInt( const JSON& v, const char* name, int fallback = 0 )
{
    return v.contains( name ) ? integer( v, name ) : fallback;
}
bool boolean( const JSON& v, const char* name, bool fallback = false )
{
    if( !v.contains( name ) )
        return fallback;
    if( !v.at( name ).is_boolean() )
        throw std::invalid_argument( std::string( "expected bool: " ) + name );
    return v.at( name ).get<bool>();
}
VECTOR2I point( const JSON& v )
{
    if( !v.is_array() || v.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2I( integer( v[0] ), integer( v[1] ) );
}
VECTOR2I point( const JSON& v, const char* name )
{
    if( !v.contains( name ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return point( v.at( name ) );
}
SEG segment( const JSON& v )
{
    keys( v, { "a", "b" }, { "index" } );
    return SEG( point( v, "a" ), point( v, "b" ), optInt( v, "index", -1 ) );
}
EDA_ANGLE angle( const JSON& v )
{
    const auto s = text( v, "angle" );
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( "invalid hex: angle" );
    return EDA_ANGLE( std::bit_cast<double>( std::stoull( s, nullptr, 16 ) ), DEGREES_T );
}
JSON bits( double v )
{
    std::ostringstream out;
    out.imbue( std::locale::classic() );
    out << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( v );
    return out.str();
}
JSON pt( const VECTOR2I& p ) { return JSON{ p.x, p.y }; }
JSON sj( const SEG& s ) { return JSON{ { "a", pt( s.A ) }, { "b", pt( s.B ) }, { "index", s.Index() } }; }
JSON bj( const BOX2I& b )
{
    return JSON{ { "pos", pt( b.GetPosition() ) }, { "size", { b.GetSize().x, b.GetSize().y } } };
}
JSON state( const SHAPE& s )
{
    JSON common{ { "type", int( s.Type() ) }, { "name", s.TypeName().utf8_string() },
                 { "solid", s.IsSolid() }, { "width", s.GetWidth() },
                 { "start", pt( s.GetStart() ) }, { "end", pt( s.GetEnd() ) } };
    JSON data;
    if( auto r = dynamic_cast<const SHAPE_RECT*>( &s ) )
        data = JSON{ { "position", pt( r->GetPosition() ) }, { "size", pt( r->GetSize() ) },
                     { "height", r->GetHeight() }, { "radius", r->GetRadius() },
                     { "major", r->MajorDimension() }, { "minor", r->MinorDimension() } };
    else if( auto g = dynamic_cast<const SHAPE_SEGMENT*>( &s ) )
        data = sj( g->GetSeg() );
    else if( auto p = dynamic_cast<const SHAPE_SIMPLE*>( &s ) )
    {
        const auto& c = p->Vertices();
        JSON points = JSON::array();
        for( const auto& q : c.CPoints() )
            points.push_back( pt( q ) );
        JSON arcs = JSON::array();
        for( const auto& a : c.CArcs() )
            arcs.push_back( JSON{ { "start", pt( a.GetP0() ) }, { "mid", pt( a.GetArcMid() ) },
                                 { "end", pt( a.GetP1() ) }, { "width", a.GetWidth() } } );
        JSON shapes = JSON::array();
        for( const auto& pair : c.CShapes() )
            shapes.push_back( JSON{ pair.first, pair.second } );
        data = JSON{ { "arcs", arcs }, { "shapes", shapes }, { "points", points }, { "inner_closed", c.IsClosed() },
                     { "inner_width", c.Width() }, { "point_count", p->PointCount() },
                     { "get_point_count", p->GetPointCount() }, { "segment_count", p->GetSegmentCount() },
                     { "closed", p->IsClosed() }, { "cache", bj( *c.GetCachedBBox() ) } };
    }
    else
        throw std::invalid_argument( "unknown shape" );
    return JSON{ { "common", common }, { "data", data } };
}

// Explicit state fixture access, as in the accepted chain adapter. This is not evidence for
// the chain's arc constructor: GetArcToSegmentCount remains a genuine deferred dependency.
template <typename TAG, typename TAG::TYPE MEMBER> struct STATE_ACCESS
{
    friend typename TAG::TYPE Access( TAG ) { return MEMBER; }
};
struct ARCS_TAG { using TYPE = std::vector<SHAPE_ARC> SHAPE_LINE_CHAIN::*; friend TYPE Access( ARCS_TAG ); };
struct SHAPES_TAG { using TYPE = std::vector<std::pair<ssize_t,ssize_t>> SHAPE_LINE_CHAIN::*; friend TYPE Access( SHAPES_TAG ); };
template struct STATE_ACCESS<ARCS_TAG, &SHAPE_LINE_CHAIN::m_arcs>;
template struct STATE_ACCESS<SHAPES_TAG, &SHAPE_LINE_CHAIN::m_shapes>;

SHAPE_LINE_CHAIN chain( const JSON& v )
{
    keys( v, { "points" }, { "closed", "width", "arc_fixture", "arc_state_fixture" } );
    if( !v.at( "points" ).is_array() )
        throw std::invalid_argument( "expected points array" );
    if( v.at( "points" ).size() > 256 )
        throw std::invalid_argument( "harness allocation budget exceeded" );
    SHAPE_LINE_CHAIN c;
    if( boolean( v, "arc_fixture" ) )
    {
        if( !v.at( "points" ).empty() )
            throw std::invalid_argument( "arc fixture requires empty points" );
        SHAPE_ARC arc( VECTOR2I( 0, 0 ), VECTOR2I( 10, 10 ), VECTOR2I( 20, 0 ), 7 );
        c = SHAPE_LINE_CHAIN( arc, false, 10 );
    }
    for( const auto& q : v.at( "points" ) )
        c.Append( point( q ), true );
    if( boolean( v, "arc_state_fixture" ) )
    {
        if( !v.at( "points" ).empty() || boolean( v, "arc_fixture" ) )
            throw std::invalid_argument( "arc fixture requires empty points" );
        c.Append( VECTOR2I( 0, 0 ) );
        c.Append( VECTOR2I( 10, 10 ) );
        c.Append( VECTOR2I( 20, 0 ) );
        ( c.*Access( ARCS_TAG() ) ).emplace_back( VECTOR2I( 0, 0 ), VECTOR2I( 10, 10 ), VECTOR2I( 20, 0 ), 7 );
        c.*Access( SHAPES_TAG() ) = { { 0, -1 }, { 0, -1 }, { -1, -1 } };
    }
    c.SetWidth( optInt( v, "width" ) );
    c.SetClosed( boolean( v, "closed" ) );
    return c;
}

std::unique_ptr<SHAPE> build( const JSON& v, size_t depth = 0 )
{
    if( depth > 8 )
        throw std::invalid_argument( "harness constructor nesting budget exceeded" );
    const auto kind = text( v, "kind" );
    const auto ctor = text( v, "ctor" );
    boolean( v, "allocation_failure" );
    if( kind == "rect" )
    {
        if( ctor == "default" )
        {
            keys( v, { "kind", "ctor" }, { "allocation_failure" } );
            return std::make_unique<SHAPE_RECT>();
        }
        if( ctor == "coords" || ctor == "size" )
        {
            keys( v, { "kind", "ctor", "position", "size" }, { "allocation_failure" } );
            const auto p = point( v, "position" ), size = point( v, "size" );
            if( ctor == "coords" )
                return std::make_unique<SHAPE_RECT>( p.x, p.y, size.x, size.y );
            return std::make_unique<SHAPE_RECT>( p, size.x, size.y );
        }
        if( ctor == "corners" )
        {
            keys( v, { "kind", "ctor", "a", "b" }, { "allocation_failure" } );
            const auto a = point( v, "a" ), b = point( v, "b" );
            subI( b, a );
            return std::make_unique<SHAPE_RECT>( a, b );
        }
        if( ctor == "box" )
        {
            keys( v, { "kind", "ctor", "position", "size" }, { "allocation_failure" } );
            const auto p = point( v, "position" );
            const auto& a = v.at( "size" );
            if( !a.is_array() || a.size() != 2 )
                throw std::invalid_argument( "expected point" );
            int64_t sizes[2];
            for( int i = 0; i < 2; i++ )
            {
                if( !a[i].is_number_integer() || ( a[i].is_number_unsigned() && a[i].get<uint64_t>() > INT64_MAX ) )
                    throw std::invalid_argument( "integer out of range" );
                sizes[i] = a[i].get<int64_t>();
                L( __int128( i == 0 ? p.x : p.y ) + sizes[i] );
                if( sizes[i] == INT64_MIN )
                    undefined();
            }
            BOX2I b( p, VECTOR2L( sizes[0], sizes[1] ) );
            return std::make_unique<SHAPE_RECT>( b );
        }
    }
    else if( kind == "segment" )
    {
        if( ctor == "default" )
        {
            keys( v, { "kind", "ctor" }, { "allocation_failure" } );
            return std::make_unique<SHAPE_SEGMENT>();
        }
        if( ctor == "points" )
        {
            keys( v, { "kind", "ctor", "a", "b" }, { "width", "allocation_failure" } );
            return std::make_unique<SHAPE_SEGMENT>( point( v, "a" ), point( v, "b" ), optInt( v, "width" ) );
        }
        if( ctor == "seg" )
        {
            keys( v, { "kind", "ctor", "seg" }, { "width", "allocation_failure" } );
            return std::make_unique<SHAPE_SEGMENT>( segment( v.at( "seg" ) ), optInt( v, "width" ) );
        }
    }
    else if( kind == "simple" )
    {
        if( ctor == "default" )
        {
            keys( v, { "kind", "ctor" }, { "allocation_failure" } );
            return std::make_unique<SHAPE_SIMPLE>();
        }
        if( ctor == "chain" )
        {
            keys( v, { "kind", "ctor", "chain" }, { "allocation_failure" } );
            return std::make_unique<SHAPE_SIMPLE>( chain( v.at( "chain" ) ) );
        }
    }
    else
        throw std::invalid_argument( "unknown shape" );

    if( ctor == "copy" && ( kind == "rect" || kind == "simple" ) )
    {
        keys( v, { "kind", "ctor", "source" }, { "allocation_failure" } );
        auto source = build( v.at( "source" ), depth + 1 );
        if( kind == "rect" )
        {
            auto r = dynamic_cast<const SHAPE_RECT*>( source.get() );
            if( !r )
                throw std::invalid_argument( "wrong source type" );
            return std::make_unique<SHAPE_RECT>( *r );
        }
        auto s = dynamic_cast<const SHAPE_SIMPLE*>( source.get() );
        if( !s )
            throw std::invalid_argument( "wrong source type" );
        return std::make_unique<SHAPE_SIMPLE>( *s );
    }
    throw std::invalid_argument( "unknown constructor" );
}

void guardBBox( const SHAPE& s, int clearance )
{
    if( auto r = dynamic_cast<const SHAPE_RECT*>( &s ) )
    {
        subI( r->GetPosition(), { clearance, clearance } );
        const int twice = I( int64_t( clearance ) * 2 );
        I( int64_t( r->GetWidth() ) + twice );
        I( int64_t( r->GetHeight() ) + twice );
    }
    else if( auto g = dynamic_cast<const SHAPE_SEGMENT*>( &s ) )
    {
        subI( g->GetEnd(), g->GetStart() );
        I( int64_t( clearance ) + I( int64_t( g->GetWidth() ) + 1 ) / 2 );
    }
    else if( auto p = dynamic_cast<const SHAPE_SIMPLE*>( &s ) )
    {
        if( clearance != 0 || p->Vertices().Width() != 0 )
            I( int64_t( clearance ) + p->Vertices().Width() );
    }
}

void guardMove( const SHAPE& s, VECTOR2I vector )
{
    oracle::kimath_log::PAUSE pause;
    if( auto r = dynamic_cast<const SHAPE_RECT*>( &s ) )
        addI( r->GetPosition(), vector );
    else if( auto g = dynamic_cast<const SHAPE_SEGMENT*>( &s ) )
    {
        addI( g->GetStart(), vector );
        addI( g->GetEnd(), vector );
    }
    else if( auto p = dynamic_cast<const SHAPE_SIMPLE*>( &s ) )
    {
        for( auto q : p->Vertices().CPoints() )
            addI( q, vector );
        for( const auto& arc : p->Vertices().CArcs() )
            guardUpdateValues( addI( arc.GetP0(), vector ), addI( arc.GetArcMid(), vector ),
                               addI( arc.GetP1(), vector ) );
        addI( p->Vertices().GetCachedBBox()->GetPosition(), vector );
    }
}

JSON apply( std::unique_ptr<SHAPE>& s, const JSON& v, bool fail )
{
    const auto name = text( v, "call" );
    if( name == "arc_rect_fixture" )
    {
        keys( v, { "call" } );
        SHAPE_RECT rect( VECTOR2I( 10, 20 ), 30, 40 );
        rect.Move( VECTOR2I( 3, -7 ) );
        rect.Rotate( ANGLE_90, VECTOR2I( 5, 2 ) );
        SHAPE_ARC arc;
        VECTOR2I a( 11, 12 ), b( 13, 14 );
        int64_t distance = 99;
        const bool hit = arc.NearestPoints( rect, a, b, distance );
        rect.Move( VECTOR2I( 1, 2 ) );
        return JSON{ { "hit", hit }, { "a", pt( a ) }, { "b", pt( b ) },
                     { "distance", distance }, { "rect", state( rect ) } };
    }
    if( name == "state" )
    {
        keys( v, { "call" } );
        return state( *s );
    }
    if( name == "clone" || name == "clone_mutate" || name == "clone_failure" )
    {
        if( name == "clone_mutate" )
            keys( v, { "call", "vector" } );
        else
            keys( v, { "call" } );
        const auto before = state( *s );
        std::unique_ptr<SHAPE> copy;
        try
        {
            shape_basic_allocation::FAILURE_SCOPE scope( fail );
            copy.reset( s->Clone() );
        }
        catch( const std::bad_alloc& )
        {
            shape_basic_allocation::fail = false;
            if( name == "clone_failure" )
            {
                const size_t expected = dynamic_cast<const SHAPE_RECT*>( s.get() ) ? sizeof( SHAPE_RECT )
                        : dynamic_cast<const SHAPE_SEGMENT*>( s.get() ) ? sizeof( SHAPE_SEGMENT )
                        : sizeof( SHAPE_SIMPLE );
                if( shape_basic_allocation::refusedSize != expected )
                    throw std::logic_error( "Clone did not allocate object storage before constructing members" );
                return JSON{ { "allocation_failed", true }, { "source", state( *s ) } };
            }
            throw;
        }
        if( name == "clone_failure" )
            throw std::invalid_argument( "allocation unexpectedly succeeded" );
        if( name == "clone_mutate" )
        {
            const auto vector = point( v, "vector" );
            guardMove( *copy, vector );
            copy->Move( vector );
        }
        return JSON{ { "copy", state( *copy ) }, { "source", before }, { "distinct", copy.get() != s.get() } };
    }
    if( name == "bbox" )
    {
        keys( v, { "call" }, { "clearance" } );
        const int clearance = optInt( v, "clearance" );
        guardBBox( *s, clearance );
        return bj( s->BBox( clearance ) );
    }
    if( name == "move" )
    {
        keys( v, { "call", "vector" } );
        const auto vector = point( v, "vector" );
        guardMove( *s, vector );
        s->Move( vector );
        return nullptr;
    }
    if( name == "rotate" )
    {
        keys( v, { "call", "angle" }, { "center" } );
        const auto a = angle( v );
        const auto center = v.contains( "center" ) ? point( v, "center" ) : VECTOR2I();
        {
            oracle::kimath_log::PAUSE pause;
            if( auto r = dynamic_cast<const SHAPE_RECT*>( s.get() ) )
            {
                const auto c2 = addI( r->GetPosition(), r->GetSize() );
                const auto a1 = guardRotate( r->GetPosition(), center, a );
                const auto a2 = guardRotate( c2, center, a );
                const auto delta = subI( a2, a1 );
                if( delta.x == INT_MIN || delta.y == INT_MIN )
                    undefined();
            }
            else if( auto g = dynamic_cast<const SHAPE_SEGMENT*>( s.get() ) )
            {
                guardRotate( g->GetStart(), center, a );
                guardRotate( g->GetEnd(), center, a );
            }
            else if( auto p = dynamic_cast<const SHAPE_SIMPLE*>( s.get() ) )
            {
                for( auto q : p->Vertices().CPoints() )
                    guardRotate( q, center, a );
                for( const auto& arc : p->Vertices().CArcs() )
                    guardUpdateValues( guardRotate( arc.GetP0(), center, a ),
                                       guardRotate( arc.GetArcMid(), center, a ),
                                       guardRotate( arc.GetP1(), center, a ) );
            }
        }
        s->Rotate( a, center );
        return nullptr;
    }
    if( name == "set_width" )
    {
        keys( v, { "call", "width" } );
        s->SetWidth( integer( v, "width" ) );
        return nullptr;
    }
    if( auto r = dynamic_cast<SHAPE_RECT*>( s.get() ) )
    {
        if( name == "diagonal" )
        {
            keys( v, { "call" } );
            return r->Diagonal();
        }
        if( name == "set_radius" )
        {
            keys( v, { "call", "radius" } );
            r->SetRadius( integer( v, "radius" ) );
            return nullptr;
        }
        if( name == "inflate" )
        {
            keys( v, { "call", "offset" } );
            const int offset = integer( v, "offset" );
            guardBBox( *r, offset );
            I( int64_t( r->GetRadius() ) + offset );
            s = std::make_unique<SHAPE_RECT>( r->GetInflated( offset ) );
            return nullptr;
        }
    }
    if( auto g = dynamic_cast<SHAPE_SEGMENT*>( s.get() ) )
    {
        if( name == "length" )
        {
            keys( v, { "call" } );
            subI( g->GetStart(), g->GetEnd() );
            {
                oracle::kimath_log::PAUSE pause;
                I( int64_t( g->GetSeg().Length() ) + g->GetWidth() );
            }
            return g->GetTotalLength();
        }
        if( name == "center" )
        {
            keys( v, { "call" } );
            guardCenter( g->GetSeg() );
            return pt( g->GetCenter() );
        }
        if( name == "angle" )
        {
            keys( v, { "call" } );
            subI( g->GetEnd(), g->GetStart() );
            return bits( g->GetAngle().AsDegrees() );
        }
        if( name == "set_seg" )
        {
            keys( v, { "call", "seg" } );
            g->SetSeg( segment( v.at( "seg" ) ) );
            return nullptr;
        }
    }
    if( auto p = dynamic_cast<SHAPE_SIMPLE*>( s.get() ) )
    {
        if( name == "append" || name == "append_xy" )
        {
            keys( v, { "call", "point" } );
            const auto q = point( v, "point" );
            if( name == "append" )
                p->Append( q );
            else
                p->Append( q.x, q.y );
            return nullptr;
        }
        if( name == "clear" )
        {
            keys( v, { "call" } );
            p->Clear();
            return nullptr;
        }
        if( name == "point" || name == "dpoint" || name == "segment" )
        {
            keys( v, { "call", "index" } );
            const int index = integer( v, "index" );
            if( name == "segment" )
                return sj( p->GetSegment( index ) ); // Defined wxCHECK fallback, even empty.
            const int count = p->PointCount();
            const int adjusted = index < 0 ? index + count : index >= count ? index - count : index;
            if( adjusted < 0 || adjusted >= count )
                undefined();
            if( name == "dpoint" )
            {
                const auto q = p->CDPoint( index );
                return JSON{ bits( q.x ), bits( q.y ) };
            }
            const auto& q = p->CPoint( index );
            return JSON{ { "point", pt( q ) }, { "same_reference", &q == &p->Vertices().CPoint( index ) },
                         { "virtual", pt( static_cast<const SHAPE_LINE_CHAIN_BASE*>( p )->GetPoint( index ) ) } };
        }
    }
    if( name == "collide_empty" || name == "collide_empty_mtv" )
    {
        keys( v, { "call" }, { "clearance", "actual", "location" } );
        SHAPE_COMPOUND other;
        const int clearance = optInt( v, "clearance" );
        int actual = optInt( v, "actual" );
        VECTOR2I location = v.contains( "location" ) ? point( v, "location" ) : VECTOR2I();
        const bool hit = name == "collide_empty_mtv"
                ? s->Collide( &other, clearance, v.contains( "location" ) ? &location : nullptr )
                : s->Collide( &other, clearance, v.contains( "actual" ) ? &actual : nullptr,
                              v.contains( "location" ) ? &location : nullptr );
        return JSON{ { "hit", hit }, { "actual", v.contains( "actual" ) ? JSON( actual ) : JSON() },
                     { "location", v.contains( "location" ) ? pt( location ) : JSON() } };
    }
    if( name == "collide_point" || name == "collide_seg" )
    {
        if( dynamic_cast<const SHAPE_RECT*>( s.get() ) )
            throw std::invalid_argument( "unknown call" );
    }
    if( name == "collide_point" || name == "collide_seg" )
    {
        const bool isPoint = name == "collide_point";
        keys( v, { "call", isPoint ? "point" : "seg" }, { "clearance", "actual", "location" } );
        const VECTOR2I q = isPoint ? point( v, "point" ) : VECTOR2I();
        const SEG other = isPoint ? SEG( q, q ) : segment( v.at( "seg" ) );
        const int clearance = optInt( v, "clearance" );
        int actual = optInt( v, "actual" );
        VECTOR2I location = v.contains( "location" ) ? point( v, "location" ) : VECTOR2I();
        const bool hasActual = v.contains( "actual" ), hasLocation = v.contains( "location" );
        {
            oracle::kimath_log::PAUSE pause;
            if( auto g = dynamic_cast<const SHAPE_SEGMENT*>( s.get() ) )
            {
                const int half = I( int64_t( g->GetWidth() ) + 1 ) / 2;
                const int minimum = I( int64_t( half ) + clearance );
                int64_t distance;
                if( other.A == other.B )
                {
                    guardSquaredDistance( g->GetSeg(), other.A );
                    distance = g->GetSeg().SquaredDistance( other.A );
                }
                else
                {
                    gSegSquaredDistance( g->GetSeg(), other );
                    distance = g->GetSeg().SquaredDistance( other );
                }
                if( distance == 0 || distance < SEG::Square( minimum ) )
                {
                    if( hasLocation )
                    {
                        if( other.A == other.B )
                            guardNearestPoint( g->GetSeg(), other.A );
                        else
                            gSegNearestPoints( g->GetSeg(), other );
                    }
                    if( hasActual )
                        I( int64_t( toInt( sqrt( distance ) ) ) - half );
                }
            }
            else if( auto p = dynamic_cast<const SHAPE_SIMPLE*>( s.get() ) )
            {
                if( isPoint )
                    gCollidePoint( *p, nullptr, q, clearance, hasActual, hasLocation );
                else
                    gCollideSeg( p->Vertices(), &p->Vertices(), other, clearance, hasActual, hasLocation );
            }
            else
                throw std::logic_error( "unexpected collision type" );
        }
        const bool hit = isPoint ? s->Collide( q, clearance, hasActual ? &actual : nullptr, hasLocation ? &location : nullptr )
                                : s->Collide( other, clearance, hasActual ? &actual : nullptr, hasLocation ? &location : nullptr );
        return JSON{ { "hit", hit }, { "actual", hasActual ? JSON( actual ) : JSON() },
                     { "location", hasLocation ? pt( location ) : JSON() } };
    }
    throw std::invalid_argument( "unknown call" );
}

JSON run( const JSON& v )
{
    keys( v, { "shape", "calls" } );
    const auto& calls = v.at( "calls" );
    if( !calls.is_array() )
        throw std::invalid_argument( "expected calls array" );
    if( calls.size() > 256 )
        throw std::invalid_argument( "harness call budget exceeded" );
    auto s = build( v.at( "shape" ) );
    bool fail = boolean( v.at( "shape" ), "allocation_failure" );
    // Copy constructors propagate nonsemantic backend configuration from their source.
    const JSON* source = &v.at( "shape" );
    while( text( *source, "ctor" ) == "copy" )
        source = &source->at( "source" );
    fail = boolean( *source, "allocation_failure" );
    JSON replies = JSON::array();
    for( const auto& c : calls )
        replies.push_back( apply( s, c, fail ) );
    return JSON{ { "replies", replies }, { "state", state( *s ) } };
}
}
namespace oracle
{
void RegisterShapeBasicHeaders( REGISTRY& registry )
{
    registry.Add( P006_UNIT, "shape_rect.h, shape_segment.h, shape_simple.h", kimath_log::Logged<run> );
}
}
