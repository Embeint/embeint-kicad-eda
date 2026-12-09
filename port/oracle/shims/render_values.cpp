// SPDX-License-Identifier: GPL-3.0-or-later
// The actual trackball TU is included once so its two local helpers remain
// callable. The production adapter and diagnostic driver compile separately.
#include "render_values.h"
#include "isolation.h"
#include "color_rgba.h"
#include "image.h"
#include "orphaned_gl_objects.h"
#include <array>
#include <bit>
#include <climits>
#include <cfloat>
#include <iomanip>
#include <memory>
#include <sstream>
#ifndef KICAD_TRACKBALL_SOURCE
#error "the complete pinned trackball source is required"
#endif
#include KICAD_TRACKBALL_SOURCE
namespace
{
using oracle::JSON;
constexpr const char* UNIT_ID = "3d.viewer.3d_rendering.application.pure.p001";
[[noreturn]] void     Bad()
{
    throw std::invalid_argument( "invalid render values input" );
}
void Fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() )
        Bad();
    for( auto n : names )
        if( !v.contains( n ) )
            Bad();
}
std::string Text( const JSON& v )
{
    if( !v.is_string() )
        Bad();
    return v.get<std::string>();
}
void Array( const JSON& v, size_t n )
{
    if( !v.is_array() || v.size() != n )
        Bad();
}
uint32_t Uint( const JSON& v )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 )
        || v.get<uint64_t>() > UINT32_MAX )
        Bad();
    return v.get<uint32_t>();
}
unsigned char Byte( const JSON& v )
{
    auto n = Uint( v );
    if( n > 255 )
        Bad();
    return n;
}
uint64_t Word( const JSON& v, size_t digits )
{
    auto s = Text( v );
    if( s.size() != digits )
        Bad();
    uint64_t out = 0;
    for( char c : s )
    {
        unsigned n;
        if( c >= '0' && c <= '9' )
            n = c - '0';
        else if( c >= 'a' && c <= 'f' )
            n = c - 'a' + 10;
        else
            Bad();
        out = out * 16 + n;
    }
    return out;
}
double Scalar( const JSON& v )
{
    return std::bit_cast<double>( Word( v, 16 ) );
}
float Scalar32( const JSON& v )
{
    return std::bit_cast<float>( uint32_t( Word( v, 8 ) ) );
}
template <class T>
std::string Bits( T v )
{
    using U = std::conditional_t<sizeof( T ) == 4, uint32_t, uint64_t>;
    std::ostringstream s;
    s << std::hex << std::setfill( '0' ) << std::setw( sizeof( T ) * 2 ) << std::bit_cast<U>( v );
    return s.str();
}
COLOR_RGBA Color( const JSON& v )
{
    Array( v, 4 );
    return COLOR_RGBA( Byte( v[0] ), Byte( v[1] ), Byte( v[2] ), Byte( v[3] ) );
}
void GuardColor( float x )
{
    float v = x * 255.0f;
    if( !std::isfinite( v ) || v < -2147483648.0f || v >= 2147483648.0f )
        Bad();
}
JSON Program( const JSON& v )
{
    auto action = Text( v.at( "action" ) );
    if( action == "math" )
    {
        Fields( v, { "action", "memory", "ops" } );
        const auto& values = v.at( "memory" );
        const auto& ops = v.at( "ops" );
        if( !values.is_array() || values.size() > 1024 || !ops.is_array() || ops.size() > 4096 )
            Bad();
        std::vector<double> m;
        for( const auto& x : values )
            m.push_back( Scalar( x ) );
        auto ptr = [&]( const JSON& v, size_t n ) -> double*
        {
            size_t i = Uint( v );
            if( i > m.size() || n > m.size() - i )
                Bad();
            return m.data() + i;
        };
        auto snapshot = [&]( JSON value )
        {
            JSON a = JSON::array();
            for( double x : m )
                a.push_back( Bits( x ) );
            return JSON{ { "memory", a }, { "value", value } };
        };
        JSON steps = JSON::array( { snapshot( nullptr ) } );
        for( const auto& o : ops )
        {
            auto n = Text( o.at( "op" ) );
            JSON value = nullptr;
            if( n == "zero" || n == "normal" || n == "normalize_quat" || n == "length" || n == "matrix" )
            {
                Fields( o, { "op", "a" } );
                auto p = ptr( o.at( "a" ), ( n == "matrix" || n == "normalize_quat" ) ? 4 : 3 );
                if( n == "zero" )
                    vzero( p );
                else if( n == "normal" )
                    vnormal( p );
                else if( n == "normalize_quat" )
                    normalize_quat( p );
                else if( n == "length" )
                    value = Bits( vlength( p ) );
                else
                {
                    const double x = p[0], y = p[1], z = p[2], w = p[3];
                    const double values[] = { 1.0 - 2.0 * ( y * y + z * z ), 2.0 * ( x * y - z * w ),
                                              2.0 * ( z * x + y * w ),       2.0 * ( x * y + z * w ),
                                              1.0 - 2.0 * ( z * z + x * x ), 2.0 * ( y * z - x * w ),
                                              2.0 * ( z * x - y * w ),       2.0 * ( y * z + x * w ),
                                              1.0 - 2.0 * ( y * y + x * x ) };
                    for( double x : values )
                        if( std::isfinite( x ) && std::abs( x ) > double( FLT_MAX ) )
                            Bad();
                    float matrix[4][4];
                    build_rotmatrix( matrix, p );
                    value = JSON::array();
                    for( auto& row : matrix )
                    {
                        JSON r = JSON::array();
                        for( float x : row )
                            r.push_back( Bits( x ) );
                        value.push_back( r );
                    }
                }
            }
            else if( n == "set" )
            {
                Fields( o, { "op", "a", "xyz" } );
                Array( o.at( "xyz" ), 3 );
                vset( ptr( o.at( "a" ), 3 ), Scalar( o.at( "xyz" )[0] ), Scalar( o.at( "xyz" )[1] ),
                      Scalar( o.at( "xyz" )[2] ) );
            }
            else if( n == "copy" )
            {
                Fields( o, { "op", "a", "d" } );
                vcopy( ptr( o.at( "a" ), 3 ), ptr( o.at( "d" ), 3 ) );
            }
            else if( n == "add" || n == "sub" || n == "cross" || n == "add_quats" )
            {
                Fields( o, { "op", "a", "b", "d" } );
                size_t count = n == "add_quats" ? 4 : 3;
                auto   a = ptr( o.at( "a" ), count );
                auto   b = ptr( o.at( "b" ), count );
                auto   d = ptr( o.at( "d" ), count );
                if( n == "add" )
                    vadd( a, b, d );
                else if( n == "sub" )
                    vsub( a, b, d );
                else if( n == "cross" )
                    vcross( a, b, d );
                else
                    add_quats( a, b, d );
            }
            else if( n == "dot" )
            {
                Fields( o, { "op", "a", "b" } );
                value = Bits( vdot( ptr( o.at( "a" ), 3 ), ptr( o.at( "b" ), 3 ) ) );
            }
            else if( n == "scale" )
            {
                Fields( o, { "op", "a", "x" } );
                vscale( ptr( o.at( "a" ), 3 ), Scalar( o.at( "x" ) ) );
            }
            else if( n == "axis" )
            {
                Fields( o, { "op", "a", "x", "d" } );
                axis_to_quat( ptr( o.at( "a" ), 3 ), Scalar( o.at( "x" ) ), ptr( o.at( "d" ), 4 ) );
            }
            else if( n == "trackball" )
            {
                Fields( o, { "op", "d", "xy" } );
                Array( o.at( "xy" ), 4 );
                trackball( ptr( o.at( "d" ), 4 ), Scalar( o.at( "xy" )[0] ), Scalar( o.at( "xy" )[1] ),
                           Scalar( o.at( "xy" )[2] ), Scalar( o.at( "xy" )[3] ) );
            }
            else if( n == "project" )
            {
                Fields( o, { "op", "r", "x", "y" } );
                value = Bits(
                        tb_project_to_sphere( Scalar( o.at( "r" ) ), Scalar( o.at( "x" ) ), Scalar( o.at( "y" ) ) ) );
            }
            else
                Bad();
            steps.push_back( snapshot( value ) );
        }
        return { { "steps", steps } };
    }
    if( action == "color" )
    {
        Fields( v, { "action", "kind", "value", "alpha" } );
        auto                        kind = Text( v.at( "kind" ) );
        const auto&                 a = v.at( "value" );
        std::unique_ptr<COLOR_RGBA> c;
        bool                        alpha = true;
        if( kind == "zero" )
        {
            if( !a.is_null() )
                Bad();
            c = std::make_unique<COLOR_RGBA>();
        }
        else if( kind == "bytes3" )
        {
            Array( a, 3 );
            c = std::make_unique<COLOR_RGBA>( Byte( a[0] ), Byte( a[1] ), Byte( a[2] ) );
            alpha = false;
        }
        else if( kind == "bytes4" )
        {
            c = std::make_unique<COLOR_RGBA>( Color( a ) );
        }
        else if( kind == "float3" || kind == "float4" )
        {
            Array( a, kind == "float3" ? 3 : 4 );
            std::array<float, 4> f{};
            for( size_t i = 0; i < a.size(); ++i )
            {
                f[i] = Scalar32( a[i] );
                GuardColor( f[i] );
            }
            if( kind == "float3" )
                c = std::make_unique<COLOR_RGBA>( SFVEC3F( f[0], f[1], f[2] ) );
            else
                c = std::make_unique<COLOR_RGBA>( SFVEC4F( f[0], f[1], f[2], f[3] ) );
        }
        else if( kind == "blend" )
        {
            if( !a.is_array() || a.size() < 2 || a.size() > 4 )
                Bad();
            std::array<COLOR_RGBA, 4> colors;
            for( size_t i = 0; i < a.size(); ++i )
                colors[i] = Color( a[i] );
            if( a.size() == 2 )
                c = std::make_unique<COLOR_RGBA>( BlendColor( colors[0], colors[1] ) );
            else if( a.size() == 3 )
                c = std::make_unique<COLOR_RGBA>( BlendColor( colors[0], colors[1], colors[2] ) );
            else
                c = std::make_unique<COLOR_RGBA>( BlendColor( colors[0], colors[1], colors[2], colors[3] ) );
        }
        else
            Bad();
        if( !v.at( "alpha" ).is_null() )
        {
            c->a = Byte( v.at( "alpha" ) );
            alpha = true;
        }
        JSON channels = { c->r, c->g, c->b, nullptr };
        JSON floats = nullptr;
        if( alpha )
        {
            channels[3] = c->a;
            SFVEC4F f = *c;
            floats = { Bits( f.x ), Bits( f.y ), Bits( f.z ), Bits( f.w ) };
        }
        return { { "channels", channels }, { "float", floats } };
    }
    if( action == "image" )
    {
        Fields( v, { "action", "size" } );
        Array( v.at( "size" ), 2 );
        auto     x = Uint( v.at( "size" )[0] );
        auto     y = Uint( v.at( "size" )[1] );
        uint32_t count = x * y;
        if( count > 4096 )
            Bad();
        IMAGE image( x, y );
        JSON  pixels = JSON::array();
        for( uint32_t i = 0; i < count; ++i )
            pixels.push_back( image.GetBuffer()[i] );
        return { { "size", { image.GetWidth(), image.GetHeight() } }, { "pixels", pixels } };
    }
    if( action == "orphan" )
    {
        Fields( v, { "action", "ops" } );
        const auto& ops = v.at( "ops" );
        if( !ops.is_array() || ops.size() > 4096 )
            Bad();
        std::array<std::unique_ptr<ORPHANED_GL_OBJECTS>, 32> slots;
        JSON                                                 states = JSON::array( { ORPHANED_GL_OBJECTS::Active() } );
        for( const auto& o : ops )
        {
            Fields( o, { "op", "slot" } );
            auto n = Text( o.at( "op" ) );
            if( n == "active" )
            {
                if( !o.at( "slot" ).is_null() )
                    Bad();
            }
            else
            {
                size_t i = Uint( o.at( "slot" ) );
                if( i >= slots.size() )
                    Bad();
                if( n == "open" )
                {
                    if( slots[i] )
                        Bad();
                    slots[i] = std::make_unique<ORPHANED_GL_OBJECTS>();
                }
                else if( n == "close" )
                {
                    if( !slots[i] )
                        Bad();
                    slots[i].reset();
                }
                else
                    Bad();
            }
            states.push_back( ORPHANED_GL_OBJECTS::Active() );
        }
        return { { "active", states } };
    }
    Bad();
}
JSON Run( const JSON& input )
{
    return oracle::RunIsolated(
            [&]
            {
                try
                {
                    return Program( input );
                }
                catch( const nlohmann::json::exception& )
                {
                    Bad();
                }
            } );
}
} // namespace
namespace oracle
{
void RegisterRenderValues( REGISTRY& r )
{
    r.Add( UNIT_ID, "3d-viewer/3d_rendering/trackball.cpp", Run );
}
} // namespace oracle
