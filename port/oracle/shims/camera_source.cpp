// SPDX-License-Identifier: GPL-3.0-or-later
// Include the complete unchanged TU once. This is its only native owner, and
// permits the adapter to call its real inline normalise2PI helper as well.
#include "camera_source.h"
#include "isolation.h"
#include <array>
#include <bit>
#include <climits>
#include <iomanip>
#include <sstream>
#ifndef KICAD_CAMERA_SOURCE
#error "the unchanged pinned camera.cpp is required"
#endif
#include KICAD_CAMERA_SOURCE
static_assert( GLM_VERSION == 998, "camera value profile requires GLM 0.9.9.8" );

namespace
{
using oracle::JSON;
constexpr const char* UNIT_ID = "common.gal.3d.application.ui.p001";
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
void GuardAngle( float x )
{
    constexpr float turn = float( M_PI * 2.0f );
    unsigned        n = 0;
    while( x > 0.0f )
    {
        float next = x - turn;
        if( next == x || ++n > 1000000 )
            Bad();
        x = next;
    }
    while( x < 0.0f )
    {
        float next = x + turn;
        if( next == x || ++n > 1000000 )
            Bad();
        x = next;
    }
}

// A concrete caller-supplied derived camera. The unrelated pure Drag/Pan bodies
// are unavailable and cannot be invoked by this adapter. Real camera.cpp virtual
// calls dispatch here; construction still dispatches directly to the base Reset.
class Camera final : public CAMERA
{
public:
    explicit Camera( float d ) :
            CAMERA( d )
    {
    }
    Camera( SFVEC3F p, SFVEC3F l, PROJECTION_TYPE type ) :
            CAMERA( p, l, type )
    {
    }
    bool custom = false;
    bool focal = false;
    JSON events = JSON::array();
    void Drag( const wxPoint& ) override { throw std::runtime_error( "unexpected Drag host call" ); }
    void Pan( const wxPoint& ) override { throw std::runtime_error( "unexpected Pan host call" ); }
    void Pan( const SFVEC3F& ) override { throw std::runtime_error( "unexpected Pan host call" ); }
    void Pan_T1( const SFVEC3F& ) override { throw std::runtime_error( "unexpected Pan_T1 host call" ); }
    void Reset() override
    {
        if( custom )
            events.push_back( "reset" );
        CAMERA::Reset();
        MarkProjection();
    }
    void Reset_T1() override
    {
        if( custom )
            events.push_back( "reset_t1" );
        CAMERA::Reset_T1();
        if( custom )
            m_lookat_pos_t1.x += 1.0f;
    }
    void SetT0_and_T1_current_T() override
    {
        if( custom )
            events.push_back( "set_t0_t1" );
        CAMERA::SetT0_and_T1_current_T();
        if( custom )
            m_rotate_aux_t0.z += 0.125f;
    }
    void Interpolate( float t ) override
    {
        if( !( t >= 0.0f ) )
            Bad();
        auto rot = m_rotate_aux_t0 * ( 1.0f - t ) + m_rotate_aux_t1 * t;
        GuardAngle( rot.x );
        GuardAngle( rot.y );
        GuardAngle( rot.z );
        if( custom )
            events.push_back( "interpolate" );
        CAMERA::Interpolate( t );
        MarkProjection();
    }
    void MarkProjection()
    {
        if( m_windowSize.x != 0 && m_windowSize.y != 0 && m_projectionType != PROJECTION_TYPE::ORTHO )
            focal = true;
    }
    void GuardRotation()
    {
        GuardAngle( m_rotate_aux.x );
        GuardAngle( m_rotate_aux.y );
        GuardAngle( m_rotate_aux.z );
    }
    using CAMERA::rebuildProjection;
    using CAMERA::updateFrustum;
    using CAMERA::updateRotationMatrix;
    using CAMERA::updateViewMatrix;
    using CAMERA::zoomChanged;
    SFVEC3F& Slot( const JSON& v, std::array<SFVEC3F, 3>& ext )
    {
        if( v.is_number_integer() )
        {
            int i = Int( v );
            if( i < 0 || i >= 3 )
                Bad();
            return ext[i];
        }
        if( v.is_array() )
        {
            Array( v, 2 );
            int i = Int( v[1] );
            if( i < 0 )
                Bad();
            auto k = Text( v[0] );
            if( k == "right" )
            {
                if( size_t( i ) >= m_right_nX.size() )
                    Bad();
                return m_right_nX[i];
            }
            if( k == "up" )
            {
                if( size_t( i ) >= m_up_nY.size() )
                    Bad();
                return m_up_nY[i];
            }
            Bad();
        }
        auto n = Text( v );
        if( n == "right" )
            return m_right;
        if( n == "up" )
            return m_up;
        if( n == "dir" )
            return m_dir;
        if( n == "pos" )
            return m_pos;
        if( n == "camera_init" )
            return m_camera_pos_init;
        if( n == "camera_pos" )
            return m_camera_pos;
        if( n == "camera_t0" )
            return m_camera_pos_t0;
        if( n == "camera_t1" )
            return m_camera_pos_t1;
        if( n == "lookat" )
            return m_lookat_pos;
        if( n == "lookat_t0" )
            return m_lookat_pos_t0;
        if( n == "lookat_t1" )
            return m_lookat_pos_t1;
        if( n == "board_lookat_init" )
            return m_board_lookat_pos_init;
        if( n == "rotate_aux" )
            return m_rotate_aux;
        if( n == "rotate_t0" )
            return m_rotate_aux_t0;
        if( n == "rotate_t1" )
            return m_rotate_aux_t1;
        if( n == "nc" )
            return m_frustum.nc;
        if( n == "fc" )
            return m_frustum.fc;
        if( n == "ntl" )
            return m_frustum.ntl;
        if( n == "ntr" )
            return m_frustum.ntr;
        if( n == "nbl" )
            return m_frustum.nbl;
        if( n == "nbr" )
            return m_frustum.nbr;
        if( n == "ftl" )
            return m_frustum.ftl;
        if( n == "ftr" )
            return m_frustum.ftr;
        if( n == "fbl" )
            return m_frustum.fbl;
        if( n == "fbr" )
            return m_frustum.fbr;
        Bad();
    }
    void Ray( SFVEC2I p, SFVEC3F& a, SFVEC3F& b )
    {
        if( p.x < 0 || p.y < 0 || p.x >= m_windowSize.x || p.y >= m_windowSize.y || size_t( p.x ) >= m_right_nX.size()
            || size_t( p.y ) >= m_up_nY.size() )
            Bad();
        MakeRay( p, a, b );
    }
    void Ray( SFVEC2F p, SFVEC3F& a, SFVEC3F& b )
    {
        if( !std::isfinite( p.x ) || !std::isfinite( p.y ) || p.x < 0.0f || p.y < 0.0f || p.x >= float( m_windowSize.x )
            || p.y >= float( m_windowSize.y ) )
            Bad();
        auto x = uint64_t( std::floor( p.x ) ), y = uint64_t( std::floor( p.y ) );
        if( x + 1 >= m_right_nX.size() || y + 1 >= m_up_nY.size() )
            Bad();
        MakeRay( p, a, b );
    }
    void MouseRay( SFVEC3F& a, SFVEC3F& b )
    {
        int64_t y = int64_t( m_windowSize.y ) - m_lastPosition.y;
        if( y < INT_MIN || y > INT_MAX )
            Bad();
        if( m_lastPosition.x > 0 && m_lastPosition.x < m_windowSize.x && y > 0 && y < m_windowSize.y )
        {
            if( size_t( m_lastPosition.x ) >= m_right_nX.size() || size_t( y ) >= m_up_nY.size() )
                Bad();
        }
        MakeRayAtCurrentMousePosition( a, b );
    }
    JSON Snapshot( const std::array<SFVEC3F, 3>& ext, const JSON& value )
    {
        const auto& f = m_frustum;
        JSON        vectors = JSON::array();
        for( auto v : { m_right,
                        m_up,
                        m_dir,
                        m_pos,
                        m_camera_pos_init,
                        m_camera_pos,
                        m_camera_pos_t0,
                        m_camera_pos_t1,
                        m_lookat_pos,
                        m_lookat_pos_t0,
                        m_lookat_pos_t1,
                        m_board_lookat_pos_init,
                        m_rotate_aux,
                        m_rotate_aux_t0,
                        m_rotate_aux_t1,
                        f.nc,
                        f.fc,
                        f.ntl,
                        f.ntr,
                        f.nbl,
                        f.nbr,
                        f.ftl,
                        f.ftr,
                        f.fbl,
                        f.fbr } )
            vectors.push_back( Encode( v ) );
        JSON frustum = JSON::array();
        for( float x : { f.nearD, f.farD, f.ratio, f.angle, f.tang, f.nw, f.nh, f.fw, f.fh } )
            frustum.push_back( Bits( x ) );
        JSON sx = JSON::array(), sy = JSON::array(), rx = JSON::array(), uy = JSON::array();
        for( float x : m_scr_nX )
            sx.push_back( Bits( x ) );
        for( float y : m_scr_nY )
            sy.push_back( Bits( y ) );
        for( auto v : m_right_nX )
            rx.push_back( Encode( v ) );
        for( auto v : m_up_nY )
            uy.push_back( Encode( v ) );
        return { { "value", value },
                 { "events", events },
                 { "external", { Encode( ext[0] ), Encode( ext[1] ), Encode( ext[2] ) } },
                 { "zoom",
                   { Bits( m_zoom ), Bits( m_zoom_t0 ), Bits( m_zoom_t1 ), Bits( m_minZoom ), Bits( m_maxZoom ) } },
                 { "window", { m_windowSize.x, m_windowSize.y } },
                 { "mouse", { m_lastPosition.x, m_lastPosition.y } },
                 { "projection_type", int( m_projectionType ) },
                 { "mode", int( m_interpolation_mode ) },
                 { "changed", ParametersChangedQuery() },
                 { "matrices",
                   { Encode( m_rotationMatrix ), Encode( m_rotationMatrixAux ), Encode( GetViewMatrix() ),
                     Encode( GetViewMatrix_Inv() ), Encode( GetProjectionMatrix() ), Encode( GetProjectionMatrixInv() ),
                     Encode( GetRotationMatrix() ) } },
                 { "vectors", vectors },
                 { "frustum", frustum },
                 { "focal", focal ? JSON{ Bits( m_focalLen.x ), Bits( m_focalLen.y ) } : JSON( nullptr ) },
                 { "min_dimension", Bits( GetCameraMinDimension() ) },
                 { "screen_x", sx },
                 { "screen_y", sy },
                 { "right_x", rx },
                 { "up_y", uy } };
    }
};

JSON Program( const JSON& input )
{
    auto action = Text( input.at( "action" ) );
    if( action == "math" )
    {
        Fields( input, { "action", "x" } );
        float x = Scalar( input.at( "x" ) ), s, c;
        ::sincosf( x, &s, &c );
        return { Bits( std::sin( x ) ), Bits( std::cos( x ) ), Bits( std::tan( x ) ), Bits( s ), Bits( c ),
                 Bits( std::sqrt( x ) ) };
    }
    if( action == "normalize" )
    {
        Fields( input, { "action", "x" } );
        float x = Scalar( input.at( "x" ) );
        GuardAngle( x );
        normalise2PI( x );
        return Bits( x );
    }
    if( action != "camera" )
        Bad();
    Fields( input, { "action", "init", "custom", "external", "ops" } );
    const auto&             init = input.at( "init" );
    std::unique_ptr<Camera> c;
    if( init.contains( "distance" ) )
    {
        Fields( init, { "distance" } );
        c = std::make_unique<Camera>( Scalar( init.at( "distance" ) ) );
    }
    else
    {
        Fields( init, { "position", "lookat", "projection" } );
        c = std::make_unique<Camera>( Vec( init.at( "position" ) ), Vec( init.at( "lookat" ) ),
                                      PROJECTION_TYPE( Int( init.at( "projection" ) ) ) );
    }
    if( !input.at( "custom" ).is_boolean() )
        Bad();
    c->custom = input.at( "custom" ).get<bool>();
    auto e = input.at( "external" );
    Array( e, 3 );
    std::array<SFVEC3F, 3> ext{ Vec( e[0] ), Vec( e[1] ), Vec( e[2] ) };
    const auto&            ops = input.at( "ops" );
    if( !ops.is_array() || ops.size() > 64 )
        Bad();
    JSON steps = JSON::array();
    steps.push_back( c->Snapshot( ext, nullptr ) );
    for( const auto& op : ops )
    {
        auto n = Text( op.at( "op" ) );
        JSON value = nullptr;
        if( n == "seed" )
        {
            Fields( op, { "op", "slot", "xyz" } );
            c->Slot( op.at( "slot" ), ext ) = Vec( op.at( "xyz" ) );
        }
        else if( n == "reset" || n == "reset_t1" || n == "reset_xy" || n == "reset_xy_t1" || n == "update_view"
                 || n == "update_rotation" || n == "update_frustum" || n == "rebuild_projection" || n == "zoom_changed"
                 || n == "toggle_projection" || n == "zoom_reset" || n == "set_t0_t1" || n == "changed" )
        {
            Fields( op, { "op" } );
            if( n == "reset" )
                c->Reset();
            else if( n == "reset_t1" )
                c->Reset_T1();
            else if( n == "reset_xy" )
                c->ResetXYpos();
            else if( n == "reset_xy_t1" )
                c->ResetXYpos_T1();
            else if( n == "update_view" )
                c->updateViewMatrix();
            else if( n == "update_rotation" )
            {
                c->GuardRotation();
                c->updateRotationMatrix();
            }
            else if( n == "update_frustum" )
                c->updateFrustum();
            else if( n == "rebuild_projection" )
            {
                c->rebuildProjection();
                c->MarkProjection();
            }
            else if( n == "zoom_changed" )
            {
                c->zoomChanged();
                c->MarkProjection();
            }
            else if( n == "toggle_projection" )
            {
                c->ToggleProjection();
                c->MarkProjection();
            }
            else if( n == "zoom_reset" )
            {
                c->ZoomReset();
                c->MarkProjection();
            }
            else if( n == "set_t0_t1" )
                c->SetT0_and_T1_current_T();
            else
                value = c->ParametersChanged();
        }
        else if( n == "window" || n == "mouse" )
        {
            Fields( op, { "op", "xy" } );
            auto p = Pair( op.at( "xy" ) );
            if( n == "window" )
            {
                if( p.x > 512 || p.y > 512 )
                    Bad();
                bool changed = c->SetCurWindowSize( wxSize( p.x, p.y ) );
                value = changed;
                if( changed )
                    c->MarkProjection();
            }
            else
                c->SetCurMousePosition( wxPoint( p.x, p.y ) );
        }
        else if( n == "projection" || n == "mode" || n == "view_command" )
        {
            Fields( op, { "op", "value" } );
            int i = Int( op.at( "value" ) );
            if( n == "projection" )
                c->SetProjection( PROJECTION_TYPE( i ) );
            else if( n == "mode" )
                c->SetInterpolateMode( CAMERA_INTERPOLATION( i ) );
            else
                value = c->ViewCommand_T1( VIEW3D_TYPE( i ) );
        }
        else if( n == "board_lookat" || n == "lookat_t1" )
        {
            Fields( op, { "op", "xyz" } );
            auto v = Vec( op.at( "xyz" ) );
            if( n == "board_lookat" )
                c->SetBoardLookAtPos( v );
            else
                c->SetLookAtPos_T1( v );
        }
        else if( n == "rotation_matrix" || n == "view_matrix" )
        {
            Fields( op, { "op", "matrix" } );
            auto m = Mat( op.at( "matrix" ) );
            if( n == "rotation_matrix" )
                c->SetRotationMatrix( m );
            else
                c->SetViewMatrix( m );
        }
        else if( n == "ray" || n == "ray_float" || n == "mouse_ray" )
        {
            if( n == "mouse_ray" )
                Fields( op, { "op", "origin", "direction" } );
            else
                Fields( op, { "op", "xy", "origin", "direction" } );
            auto& a = c->Slot( op.at( "origin" ), ext );
            auto& b = c->Slot( op.at( "direction" ), ext );
            if( n == "ray" )
                c->Ray( Pair( op.at( "xy" ) ), a, b );
            else if( n == "ray_float" )
                c->Ray( FPair( op.at( "xy" ) ), a, b );
            else
                c->MouseRay( a, b );
        }
        else if( n == "zoom" || n == "zoom_t1" || n == "min_zoom" || n == "max_zoom" || n == "rotate_screen"
                 || n == "rotate_x" || n == "rotate_y" || n == "rotate_z" || n == "rotate_x_t1" || n == "rotate_y_t1"
                 || n == "rotate_z_t1" || n == "interpolate" )
        {
            Fields( op, { "op", "x" } );
            float x = Scalar( op.at( "x" ) );
            if( n == "zoom" )
            {
                bool changed = c->Zoom( x );
                value = changed;
                if( changed )
                    c->MarkProjection();
            }
            else if( n == "zoom_t1" )
                value = c->Zoom_T1( x );
            else if( n == "min_zoom" )
            {
                c->SetMinZoom( x );
                c->MarkProjection();
            }
            else if( n == "max_zoom" )
            {
                c->SetMaxZoom( x );
                c->MarkProjection();
            }
            else if( n == "rotate_screen" )
            {
                c->GuardRotation();
                c->RotateScreen( x );
            }
            else if( n == "rotate_x" )
            {
                c->GuardRotation();
                c->RotateX( x );
            }
            else if( n == "rotate_y" )
            {
                c->GuardRotation();
                c->RotateY( x );
            }
            else if( n == "rotate_z" )
            {
                c->GuardRotation();
                c->RotateZ( x );
            }
            else if( n == "rotate_x_t1" )
                c->RotateX_T1( x );
            else if( n == "rotate_y_t1" )
                c->RotateY_T1( x );
            else if( n == "rotate_z_t1" )
                c->RotateZ_T1( x );
            else
                c->Interpolate( x );
        }
        else
            Bad();
        steps.push_back( c->Snapshot( ext, value ) );
    }
    return { { "steps", steps } };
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
void RegisterCameraSource( REGISTRY& r )
{
    r.Add( UNIT_ID, "common/gal/3d/camera.cpp", Run );
}
} // namespace oracle
