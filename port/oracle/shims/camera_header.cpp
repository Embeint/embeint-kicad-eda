// SPDX-License-Identifier: GPL-3.0-or-later
// Real inline methods use the canonical separately compiled CAMERA implementation.
#include "camera_header.h"
#include "isolation.h"
#include <gal/3d/camera.h>
#include <array>
#include <bit>
#include <climits>
#include <iomanip>
#include <memory>
#include <sstream>
static_assert( GLM_VERSION == 998, "camera header profile requires GLM 0.9.9.8" );
namespace
{
using oracle::JSON;
[[noreturn]] void     Bad()
{
    throw std::invalid_argument( "invalid camera input" );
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
int Int( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT_MAX ) )
        Bad();
    auto n = v.get<int64_t>();
    if( n < INT_MIN || n > INT_MAX )
        Bad();
    return int( n );
}
void Array( const JSON& v, size_t n )
{
    if( !v.is_array() || v.size() != n )
        Bad();
}
float Scalar( const JSON& v )
{
    auto s = Text( v );
    if( s.size() != 8 )
        Bad();
    uint32_t u = 0;
    for( auto c : s )
    {
        unsigned d;
        if( c >= '0' && c <= '9' )
            d = c - '0';
        else if( c >= 'a' && c <= 'f' )
            d = c - 'a' + 10;
        else
            Bad();
        u = u * 16 + d;
    }
    return std::bit_cast<float>( u );
}
std::string Bits( float x )
{
    std::ostringstream s;
    s << std::hex << std::setfill( '0' ) << std::setw( 8 ) << std::bit_cast<uint32_t>( x );
    return s.str();
}
SFVEC3F Vec( const JSON& v )
{
    Array( v, 3 );
    return { Scalar( v[0] ), Scalar( v[1] ), Scalar( v[2] ) };
}
SFVEC2I Pair( const JSON& v )
{
    Array( v, 2 );
    return { Int( v[0] ), Int( v[1] ) };
}
SFVEC2F FPair( const JSON& v )
{
    Array( v, 2 );
    return { Scalar( v[0] ), Scalar( v[1] ) };
}
glm::mat4 Mat( const JSON& v )
{
    Array( v, 4 );
    glm::mat4 m;
    for( int c = 0; c < 4; c++ )
    {
        Array( v[c], 4 );
        for( int r = 0; r < 4; r++ )
            m[c][r] = Scalar( v[c][r] );
    }
    return m;
}
JSON Encode( SFVEC3F v )
{
    return { Bits( v.x ), Bits( v.y ), Bits( v.z ) };
}
JSON Encode( glm::mat4 m )
{
    JSON v = JSON::array();
    for( int c = 0; c < 4; c++ )
    {
        JSON col = JSON::array();
        for( int r = 0; r < 4; r++ )
            col.push_back( Bits( m[c][r] ) );
        v.push_back( col );
    }
    return v;
}

constexpr const char* UNIT_ID = "include.gal.3d.application.thin.replacement.p001";
JSON EncodeFrustum( const CAMERA_FRUSTUM& f )
{
    JSON vectors = JSON::array(), scalars = JSON::array();
    for( auto v : { f.nc, f.fc, f.ntl, f.ntr, f.nbl, f.nbr, f.ftl, f.ftr, f.fbl, f.fbr } )
        vectors.push_back( Encode( v ) );
    for( float x : { f.nearD, f.farD, f.ratio, f.angle, f.tang, f.nw, f.nh, f.fw, f.fh } )
        scalars.push_back( Bits( x ) );
    return { { "vectors", vectors }, { "scalars", scalars } };
}
class HeaderCamera final : public CAMERA
{
public:
    explicit HeaderCamera( float d ) : CAMERA( d ) {}
    HeaderCamera( SFVEC3F p, SFVEC3F l, PROJECTION_TYPE t ) : CAMERA( p, l, t ) {}
    bool focal = false;
    void Drag( const wxPoint& ) override { throw std::runtime_error( "unexpected Drag host call" ); }
    void Pan( const wxPoint& ) override { throw std::runtime_error( "unexpected Pan host call" ); }
    void Pan( const SFVEC3F& ) override { throw std::runtime_error( "unexpected Pan host call" ); }
    void Pan_T1( const SFVEC3F& ) override { throw std::runtime_error( "unexpected Pan_T1 host call" ); }
    void MarkProjection()
    {
        if( m_windowSize.x != 0 && m_windowSize.y != 0 && GetProjection() != PROJECTION_TYPE::ORTHO )
            focal = true;
    }
    void Seed( const std::string& name, SFVEC3F value )
    {
        if( name == "right" ) m_right = value;
        else if( name == "up" ) m_up = value;
        else if( name == "dir" ) m_dir = value;
        else if( name == "pos" ) m_pos = value;
        else if( name == "camera_init" ) m_camera_pos_init = value;
        else if( name == "camera_pos" ) m_camera_pos = value;
        else if( name == "lookat" ) m_lookat_pos = value;
        else if( name == "lookat_t1" ) m_lookat_pos_t1 = value;
        else Bad();
    }
    int Mode() const { return int( m_interpolation_mode ); }
    JSON Snapshot()
    {
        const CAMERA& c = *this;
        bool members = &c.GetRight() == &m_right && &c.GetUp() == &m_up && &c.GetDir() == &m_dir
                       && &c.GetPos() == &m_pos && &c.GetCameraInitPos() == &m_camera_pos_init
                       && &c.GetCameraPos() == &m_camera_pos && &c.GetLookAtPos() == &m_lookat_pos
                       && &c.GetLookAtPos_T1() == &m_lookat_pos_t1 && &c.GetFrustum() == &m_frustum
                       && &GetCurMousePosition() == &m_lastPosition;
        if( focal ) members = members && &c.GetFocalLen() == &m_focalLen;
        const auto& mouse = GetCurMousePosition();
        return { { "vectors", { Encode( c.GetRight() ), Encode( c.GetUp() ), Encode( c.GetDir() ),
                                Encode( c.GetPos() ), Encode( c.GetCameraInitPos() ), Encode( c.GetCameraPos() ),
                                Encode( c.GetLookAtPos() ), Encode( c.GetLookAtPos_T1() ) } },
                 { "frustum", EncodeFrustum( c.GetFrustum() ) },
                 { "near_far", { Bits( c.GetNear() ), Bits( c.GetFar() ) } },
                 { "zoom", { Bits( c.GetZoom() ), Bits( GetMinZoom() ), Bits( GetMaxZoom() ) } },
                 { "projection", int( GetProjection() ) }, { "mode", Mode() },
                 { "changed", c.ParametersChangedQuery() }, { "query_again", c.ParametersChangedQuery() },
                 { "mouse", { mouse.x, mouse.y } }, { "members", members },
                 { "focal", focal ? JSON{ Bits( c.GetFocalLen().x ), Bits( c.GetFocalLen().y ) } : JSON( nullptr ) },
                 { "view", Encode( c.GetViewMatrix() ) }, { "inverse", Encode( c.GetViewMatrix_Inv() ) },
                 { "projection_matrix", Encode( c.GetProjectionMatrix() ) } };
    }
};
std::unique_ptr<HeaderCamera> Construct( const JSON& init )
{
    if( init.contains( "distance" ) )
    {
        Fields( init, { "distance" } );
        return std::make_unique<HeaderCamera>( Scalar( init.at( "distance" ) ) );
    }
    Fields( init, { "position", "lookat", "projection" } );
    return std::make_unique<HeaderCamera>( Vec( init.at( "position" ) ), Vec( init.at( "lookat" ) ),
                                          PROJECTION_TYPE( Int( init.at( "projection" ) ) ) );
}
struct Member
{
    JSON& events;
    int id;
    ~Member() { events.push_back( JSON{ "member", id } ); }
};
// The public base destructor is genuinely invoked by deleting CAMERA*. The
// arbitrary caller-owned member proves concrete destruction, not a substituted
// base destructor. Real camera vectors are populated before each deletion.
class LifetimeCamera final : public CAMERA
{
public:
    LifetimeCamera( JSON& events, int id ) : CAMERA( 10.0f ), m_member{ events, id } {}
    ~LifetimeCamera() override { m_member.events.push_back( JSON{ "derived", m_member.id } ); }
    void Drag( const wxPoint& ) override { throw std::runtime_error( "unexpected Drag host call" ); }
    void Pan( const wxPoint& ) override { throw std::runtime_error( "unexpected Pan host call" ); }
    void Pan( const SFVEC3F& ) override { throw std::runtime_error( "unexpected Pan host call" ); }
    void Pan_T1( const SFVEC3F& ) override { throw std::runtime_error( "unexpected Pan_T1 host call" ); }
private:
    Member m_member;
};
JSON Program( const JSON& input )
{
    auto action = Text( input.at( "action" ) );
    if( action == "frustum" )
    {
        Fields( input, { "action" } );
        return EncodeFrustum( CAMERA_FRUSTUM() );
    }
    if( action == "lifetime" )
    {
        Fields( input, { "action", "count", "order" } );
        int count = Int( input.at( "count" ) );
        if( count < 0 || count > 32 || !input.at( "order" ).is_array() || input.at( "order" ).size() > 64 ) Bad();
        JSON events = JSON::array();
        std::vector<std::unique_ptr<CAMERA>> objects;
        for( int i = 0; i < count; ++i )
        {
            objects.push_back( std::make_unique<LifetimeCamera>( events, i ) );
            objects.back()->SetCurWindowSize( wxSize( 3, 4 ) );
        }
        for( const auto& x : input.at( "order" ) )
        {
            int i = Int( x );
            if( i < 0 || i >= count ) Bad();
            objects[i].reset();
        }
        // Explicit remainder order avoids platform-specific vector teardown order.
        for( auto& p : objects ) p.reset();
        return events;
    }
    if( action != "camera" ) Bad();
    Fields( input, { "action", "init", "ops" } );
    auto c = Construct( input.at( "init" ) );
    const auto& ops = input.at( "ops" );
    if( !ops.is_array() || ops.size() > 64 ) Bad();
    // Retain references obtained before mutations. Every API mutates the live
    // members in place; getters must not return snapshots or temporary objects.
    const auto& target = c->GetLookAtPos_T1();
    const auto& frustum = c->GetFrustum();
    const auto& mouse = c->GetCurMousePosition();
    JSON steps = JSON::array();
    auto snapshot = [&]( const JSON& value ) {
        auto state = c->Snapshot();
        state["value"] = value;
        state["retained"] = { Encode( target ), EncodeFrustum( frustum ), JSON{ mouse.x, mouse.y } };
        steps.push_back( state );
    };
    snapshot( nullptr );
    for( const auto& op : ops )
    {
        auto n = Text( op.at( "op" ) );
        JSON value = nullptr;
        if( n == "update" || n == "clear_changed" || n == "query" || n == "focal" )
        {
            Fields( op, { "op" } );
            if( n == "update" ) c->Update();
            else if( n == "clear_changed" ) value = c->ParametersChanged();
            else if( n == "query" ) value = c->ParametersChangedQuery();
            else
            {
                if( !c->focal ) Bad();
                value = JSON{ Bits( c->GetFocalLen().x ), Bits( c->GetFocalLen().y ) };
            }
        }
        else if( n == "projection" || n == "mode" )
        {
            Fields( op, { "op", "value" } );
            int x = Int( op.at( "value" ) );
            if( n == "projection" ) c->SetProjection( PROJECTION_TYPE( x ) );
            else c->SetInterpolateMode( CAMERA_INTERPOLATION( x ) );
        }
        else if( n == "min_zoom" || n == "max_zoom" )
        {
            Fields( op, { "op", "x" } );
            float x = Scalar( op.at( "x" ) );
            if( n == "min_zoom" ) c->SetMinZoom( x );
            else c->SetMaxZoom( x );
            c->MarkProjection();
        }
        else if( n == "window" || n == "mouse" )
        {
            Fields( op, { "op", "xy" } );
            auto p = Pair( op.at( "xy" ) );
            if( n == "mouse" ) c->SetCurMousePosition( wxPoint( p.x, p.y ) );
            else
            {
                if( p.x > 512 || p.y > 512 ) Bad();
                bool changed = c->SetCurWindowSize( wxSize( p.x, p.y ) );
                value = changed;
                if( changed ) c->MarkProjection();
            }
        }
        else if( n == "lookat_t1" || n == "seed" )
        {
            if( n == "seed" ) Fields( op, { "op", "field", "xyz" } );
            else Fields( op, { "op", "xyz" } );
            auto v = Vec( op.at( "xyz" ) );
            if( n == "seed" ) c->Seed( Text( op.at( "field" ) ), v );
            else c->SetLookAtPos_T1( v );
        }
        else if( n == "view" )
        {
            Fields( op, { "op", "matrix" } );
            c->SetViewMatrix( Mat( op.at( "matrix" ) ) );
        }
        else Bad();
        snapshot( value );
    }
    return { { "steps", steps } };
}
JSON Run( const JSON& input )
{
    return oracle::RunIsolated( [&] {
        try { return Program( input ); }
        catch( const nlohmann::json::exception& ) { Bad(); }
    } );
}
} // namespace
namespace oracle
{
void RegisterCameraHeader( REGISTRY& r )
{
    r.Add( UNIT_ID, "include/gal/3d/camera.h", Run );
}
} // namespace oracle
