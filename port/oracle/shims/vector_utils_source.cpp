// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine vector_utils.cpp replies. Checked preflight never supplies a reply.
#include "registry.h"
#include <geometry/vector_utils.h>
#include <geometry/seg.h>
#include <math/util.h>
#include <bit>
#include <climits>
#include <iomanip>
#include <sstream>

namespace
{
using oracle::JSON;
constexpr const char* VECTOR_UTILS_UNIT = "libs.kimath.src.geometry.vector_utils.application.pure.p001";
[[noreturn]] void undefined() { throw std::invalid_argument( "undefined vector utils operation" ); }
int i32( int64_t x ) { if( x < INT_MIN || x > INT_MAX ) undefined(); return int( x ); }
int64_t i64( __int128 x ) { if( x < INT64_MIN || x > INT64_MAX ) undefined(); return int64_t( x ); }
void keys( const JSON& v, std::initializer_list<const char*> fields )
{
    if( !v.is_object() ) throw std::invalid_argument( "expected object" );
    if( v.size() != fields.size() ) throw std::invalid_argument( "unexpected or missing field" );
    for( auto k : fields ) if( !v.contains( k ) ) throw std::invalid_argument( "unexpected or missing field" );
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
    return { integer( v[0] ), integer( v[1] ) };
}
JSON bits( double x )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( x );
    return JSON{ { "bits", s.str() } };
}
void difference( VECTOR2I a, VECTOR2I b )
{
    i32( int64_t( a.x ) - b.x ); i32( int64_t( a.y ) - b.y );
}
// The accepted SEG::NearestPoint guard: only the actually reached signed products,
// sums and rescaled additions. A wide input difference itself is defined.
void guardProjection( const SEG& seg, VECTOR2I p )
{
    const int64_t dx = int64_t( seg.B.x ) - seg.A.x;
    const int64_t dy = int64_t( seg.B.y ) - seg.A.y;
    const int64_t length = i64( __int128( i64( __int128( dx ) * dx ) ) + i64( __int128( dy ) * dy ) );
    if( !length ) return;
    const int64_t px = int64_t( p.x ) - seg.A.x;
    const int64_t py = int64_t( p.y ) - seg.A.y;
    const int64_t t = i64( __int128( i64( __int128( dx ) * px ) ) + i64( __int128( dy ) * py ) );
    if( t < 0 || t > length ) return;
    i64( __int128( seg.A.x ) + rescale( t, dx, length ) );
    i64( __int128( seg.A.y ) + rescale( t, dy, length ) );
}
void guardRound( int x, int g, const std::string& op )
{
    int v;
    if( op == "round_grid" )
        v = i32( int64_t( x ) + ( x < 0 ? i32( -int64_t( g ) ) / 2 : g / 2 ) );
    else if( op == "round_nw" )
        v = x < 0 ? i32( int64_t( i32( int64_t( x ) - g ) ) + 1 ) : x;
    else
        v = x < 0 ? x : i32( int64_t( i32( int64_t( x ) + g ) ) - 1 );
    if( !g || ( v == INT_MIN && g == -1 ) ) undefined();
    i32( int64_t( v / g ) * g );
}
JSON run( const JSON& v )
{
    if( !v.contains( "op" ) || !v.at( "op" ).is_string() ) throw std::invalid_argument( "expected string: op" );
    const std::string op = v.at( "op" );
    if( op == "round_grid" || op == "round_nw" || op == "round_se" )
    {
        keys( v, { "op", "point", "grid" } );
        const auto p = point( v.at( "point" ) ); const int g = integer( v.at( "grid" ) );
        guardRound( p.x, g, op ); guardRound( p.y, g, op );
        const auto r = op == "round_grid" ? KIGEOM::RoundGrid( p, g )
                     : op == "round_nw" ? KIGEOM::RoundNW( p, g ) : KIGEOM::RoundSE( p, g );
        return JSON{ { "point", { r.x, r.y } } };
    }
    if( op != "direction" && op != "projects" && op != "length_ratio"
        && op != "projected_ratio" && op != "nearest_endpoint" ) throw std::invalid_argument( "unknown operation" );
    keys( v, { "op", "segment", "point" } );
    const auto& s = v.at( "segment" );
    if( !s.is_array() || s.size() != 2 ) throw std::invalid_argument( "expected segment" );
    const SEG seg( point( s[0] ), point( s[1] ) ); const auto p = point( v.at( "point" ) );
    if( op == "direction" )
    {
        difference( seg.B, seg.A );
        i64( __int128( int64_t( seg.B.x ) - seg.A.x ) * p.x + __int128( int64_t( seg.B.y ) - seg.A.y ) * p.y );
        return JSON{ { "value", KIGEOM::SegIsInDirection( seg, p ) } };
    }
    if( op == "nearest_endpoint" )
    {
        const auto& r = KIGEOM::GetNearestEndpoint( seg, p );
        return JSON{ { "point", { r.x, r.y } }, { "endpoint", &r == &seg.A ? "a" : "b" } };
    }
    if( op == "length_ratio" )
    {
        difference( seg.A, seg.B ); difference( p, seg.A );
        return bits( KIGEOM::GetLengthRatioFromStart( p, seg ) );
    }
    guardProjection( seg, p );
    if( op == "projects" ) return JSON{ { "value", KIGEOM::PointProjectsOntoSegment( p, seg ) } };
    const auto projected = seg.NearestPoint( p );
    if( projected != seg.A && projected != seg.B )
    {
        difference( seg.A, seg.B ); difference( projected, seg.A );
    }
    return bits( KIGEOM::GetProjectedPointLengthRatio( p, seg ) );
}
}
namespace oracle
{
void RegisterVectorUtilsSource( REGISTRY& registry )
{
    registry.Add( VECTOR_UTILS_UNIT, "libs/kimath/src/geometry/vector_utils.cpp", run );
}
}
