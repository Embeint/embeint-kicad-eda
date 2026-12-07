// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned preview headers, unchanged. The reference archive supplies native vtables,
// constructors and source-owned transitions. Member-pointer fixtures are explicit and distinct
// from constructor cases; no reference constructor/function is fabricated or replaced.
#include "registry.h"
#include "isolation.h"
#include <gal/graphics_abstraction_layer.h>
#include <view/view.h>
#include <preview_items/arc_geom_manager.h>
#include <preview_items/bezier_geom_manager.h>
#include <preview_items/centreline_rect_item.h>
#include <preview_items/draw_context.h>
#include <preview_items/ellipse_geom_manager.h>
#include <preview_items/item_drawing_utils.h>
#include <preview_items/mirror_axis_item.h>
#include <preview_items/polygon_geom_manager.h>
#include <preview_items/polygon_item.h>
#include <preview_items/preview_utils.h>
#include <preview_items/two_point_geom_manager.h>
#include <bit>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <sstream>

namespace
{
using oracle::JSON;
using namespace KIGFX::PREVIEW;
constexpr const char* PREVIEW_PURE_UNIT = "include.preview_items.application.pure.p001";
constexpr const char* INVALID = "invalid preview input";
constexpr const char* UNDEFINED = "undefined preview header operation";

template <typename TAG, typename TAG::TYPE MEMBER>
struct ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};
#define MEMBER_ACCESS( TAG, CLASS, TYPE_, MEMBER )                                                                     \
    struct TAG                                                                                                         \
    {                                                                                                                  \
        using TYPE = TYPE_ CLASS::*;                                                                                   \
        friend TYPE        Get( TAG );                                                                                 \
    };                                                                                                                 \
    template struct ACCESS<TAG, &CLASS::MEMBER>;
MEMBER_ACCESS( BASE_STEP, MULTISTEP_GEOM_MANAGER, int, m_step )
MEMBER_ACCESS( ARC_MODE, ARC_GEOM_MANAGER, ARC_DRAW_MODE, m_mode )
MEMBER_ACCESS( ARC_SEED, ARC_GEOM_MANAGER, bool, m_hasSeed )
using POINTS = std::array<VECTOR2I, 3>;
MEMBER_ACCESS( ARC_POINTS, ARC_GEOM_MANAGER, POINTS, m_pts )
MEMBER_ACCESS( ARC_DIR, ARC_GEOM_MANAGER, VECTOR2D, m_dir )
MEMBER_ACCESS( ARC_SOLUTION, ARC_GEOM_MANAGER, KIGEOM::ARC_SOLUTION, m_solution )
MEMBER_ACCESS( ARC_SNAP, ARC_GEOM_MANAGER, bool, m_angleSnap )
MEMBER_ACCESS( ARC_CLOCKWISE, ARC_GEOM_MANAGER, bool, m_clockwise )
struct ARC_REGRESS
{
    using TYPE = bool ( ARC_GEOM_MANAGER::* )() const;
    friend TYPE Get( ARC_REGRESS );
};
template struct ACCESS<ARC_REGRESS, &ARC_GEOM_MANAGER::rejectRegresses>;
struct BASE_MAX
{
    using TYPE = int ( MULTISTEP_GEOM_MANAGER::* )() const;
    friend TYPE Get( BASE_MAX );
};
template struct ACCESS<BASE_MAX, &MULTISTEP_GEOM_MANAGER::getMaxStep>;
MEMBER_ACCESS( ELLIPSE_C1, ELLIPSE_GEOM_MANAGER, VECTOR2I, m_bboxC1 )
MEMBER_ACCESS( ELLIPSE_C2, ELLIPSE_GEOM_MANAGER, VECTOR2I, m_bboxC2 )
MEMBER_ACCESS( ELLIPSE_START, ELLIPSE_GEOM_MANAGER, EDA_ANGLE, m_startAngle )
MEMBER_ACCESS( ELLIPSE_END, ELLIPSE_GEOM_MANAGER, EDA_ANGLE, m_endAngle )
MEMBER_ACCESS( ELLIPSE_MAJOR, ELLIPSE_GEOM_MANAGER, double, m_majorRadius )
MEMBER_ACCESS( ELLIPSE_MINOR, ELLIPSE_GEOM_MANAGER, double, m_minorRadius )
MEMBER_ACCESS( BEZIER_START, BEZIER_GEOM_MANAGER, VECTOR2I, m_start )
MEMBER_ACCESS( BEZIER_C1, BEZIER_GEOM_MANAGER, VECTOR2I, m_controlC1 )
MEMBER_ACCESS( BEZIER_END, BEZIER_GEOM_MANAGER, VECTOR2I, m_end )
MEMBER_ACCESS( BEZIER_C2, BEZIER_GEOM_MANAGER, VECTOR2I, m_controlC2 )
MEMBER_ACCESS( POLY_MODE, POLYGON_GEOM_MANAGER, LEADER_MODE, m_leaderMode )
MEMBER_ACCESS( POLY_ALLOWED, POLYGON_GEOM_MANAGER, bool, m_intersectionsAllowed )
MEMBER_ACCESS( POLY_LOCKED, POLYGON_GEOM_MANAGER, SHAPE_LINE_CHAIN, m_lockedPoints )
MEMBER_ACCESS( POLY_LEADER, POLYGON_GEOM_MANAGER, SHAPE_LINE_CHAIN, m_leaderPts )
MEMBER_ACCESS( POLY_LOOP, POLYGON_GEOM_MANAGER, SHAPE_LINE_CHAIN, m_loopPts )
#undef MEMBER_ACCESS

[[noreturn]] void invalid()
{
    throw std::invalid_argument( INVALID );
}
[[noreturn]] void undefined()
{
    throw std::invalid_argument( UNDEFINED );
}
void keys( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() )
        invalid();
    for( const char* n : names )
        if( !v.contains( n ) )
            invalid();
}
const JSON& array( const JSON& v )
{
    if( !v.is_array() || v.size() > 4096 )
        invalid();
    return v;
}
int integer( const JSON& v )
{
    if( !v.is_number_integer() )
        invalid();
    if( v.is_number_unsigned() && v.get<uint64_t>() > uint64_t( INT_MAX ) )
        invalid();
    const int64_t n = v.get<int64_t>();
    if( n < INT_MIN || n > INT_MAX )
        invalid();
    return static_cast<int>( n );
}
bool boolean( const JSON& v )
{
    if( !v.is_boolean() )
        invalid();
    return v.get<bool>();
}
VECTOR2I point( const JSON& v )
{
    if( array( v ).size() != 2 )
        invalid();
    return VECTOR2I( integer( v[0] ), integer( v[1] ) );
}
JSON p( const VECTOR2I& v )
{
    return JSON::array( { v.x, v.y } );
}
double bits( const JSON& v )
{
    if( !v.is_string() )
        invalid();
    const std::string s = v.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdefABCDEF" ) != std::string::npos )
        invalid();
    return std::bit_cast<double>( static_cast<uint64_t>( std::stoull( s, nullptr, 16 ) ) );
}
std::string encode( double v )
{
    std::ostringstream out;
    out << std::hex << std::setfill( '0' ) << std::setw( 16 ) << std::bit_cast<uint64_t>( v );
    return out.str();
}
JSON observe( const MULTISTEP_GEOM_MANAGER& m )
{
    return JSON{ { "step", m.*Get( BASE_STEP{} ) }, { "complete", m.IsComplete() },
                 { "reset", m.IsReset() },          { "changed", m.HasGeometryChanged() },
                 { "last", p( m.GetLastPoint() ) }, { "max", ( m.*Get( BASE_MAX{} ) )() } };
}

// Refuse exactly the signed operations in the snapping expression before the genuine SetEnd.
void guardEnd( const TWO_POINT_GEOMETRY_MANAGER& m, const VECTOR2I& end )
{
    if( m.GetAngleSnap() != LEADER_MODE::DEG45 && m.GetAngleSnap() != LEADER_MODE::DEG90 )
        return;
    int delta[2];
    for( int axis = 0; axis < 2; ++axis )
    {
        const int64_t d = int64_t( axis == 0 ? end.x : end.y ) - ( axis == 0 ? m.GetOrigin().x : m.GetOrigin().y );
        if( d < INT_MIN || d > INT_MAX || d == INT_MIN )
            undefined();
        delta[axis] = int( d );
    }
    VECTOR2I snapped = m.GetAngleSnap() == LEADER_MODE::DEG45 ? GetVectorSnapped45( VECTOR2I( delta[0], delta[1] ) )
                                                              : GetVectorSnapped90( VECTOR2I( delta[0], delta[1] ) );
    for( int axis = 0; axis < 2; ++axis )
    {
        const int64_t sum =
                int64_t( axis == 0 ? snapped.x : snapped.y ) + ( axis == 0 ? m.GetOrigin().x : m.GetOrigin().y );
        if( sum < INT_MIN || sum > INT_MAX )
            undefined();
    }
}
JSON twoState( const TWO_POINT_GEOMETRY_MANAGER& m, bool mirror )
{
    JSON bbox = nullptr;
    if( mirror )
    {
        for( int axis = 0; axis < 2; ++axis )
        {
            const int64_t d = int64_t( axis == 0 ? m.GetEnd().x : m.GetEnd().y )
                              - ( axis == 0 ? m.GetOrigin().x : m.GetOrigin().y );
            if( d < INT_MIN || d > INT_MAX )
                undefined();
        }
        // Real caller and real native constructors. Only the ViewBBox continuation is
        // compared; Rust uses the already documented explicit overlay member fixture.
        MIRROR_AXIS_ITEM item( m );
        const BOX2I      b = item.ViewBBox();
        bbox = JSON{ { "origin", p( b.GetOrigin() ) }, { "size", JSON::array( { b.GetSize().x, b.GetSize().y } ) } };
    }
    return JSON{ { "origin", p( m.GetOrigin() ) }, { "end", p( m.GetEnd() ) }, { "snap", int( m.GetAngleSnap() ) },
                 { "reset", m.IsReset() },         { "empty", m.IsEmpty() },   { "mirror_bbox", bbox } };
}
JSON twoPoint( const JSON& v )
{
    keys( v, { "op", "steps", "mirror" } );
    const bool                 mirror = boolean( v.at( "mirror" ) );
    TWO_POINT_GEOMETRY_MANAGER m;
    JSON                       states = JSON::array( { twoState( m, mirror ) } );
    for( const JSON& step : array( v.at( "steps" ) ) )
    {
        if( !step.is_object() || !step.contains( "op" ) || !step.at( "op" ).is_string() )
            invalid();
        const std::string op = step.at( "op" ).get<std::string>();
        if( op == "origin" )
        {
            keys( step, { "op", "value" } );
            m.SetOrigin( point( step.at( "value" ) ) );
        }
        else if( op == "end" )
        {
            keys( step, { "op", "value" } );
            const auto end = point( step.at( "value" ) );
            guardEnd( m, end );
            m.SetEnd( end );
        }
        else if( op == "snap" )
        {
            keys( step, { "op", "value" } );
            m.SetAngleSnap( static_cast<LEADER_MODE>( integer( step.at( "value" ) ) ) );
        }
        else if( op == "reset" )
        {
            keys( step, { "op" } );
            m.Reset();
        }
        else
            invalid();
        states.push_back( twoState( m, mirror ) );
    }
    return JSON{ { "states", states } };
}
void action( MULTISTEP_GEOM_MANAGER& m, const JSON& v )
{
    if( !v.is_string() )
        invalid();
    const auto action = v.get<std::string>();
    if( action == "none" )
        return;
    if( action == "accept" )
        m.AddPoint( VECTOR2I( 11, 17 ), true );
    else if( action == "reset" )
        m.Reset();
    else if( action == "remove" )
        m.RemoveLastPoint();
    else
        invalid();
}
JSON arc( const JSON& v )
{
    keys( v, { "op", "fixture", "snap", "index", "action" } );
    ARC_GEOM_MANAGER m;
    if( !v.at( "fixture" ).is_null() )
    {
        const JSON& f = v.at( "fixture" );
        keys( f, { "step", "mode", "seed", "points", "direction", "solution" } );
        m.*Get( BASE_STEP{} ) = integer( f.at( "step" ) );
        m.*Get( ARC_MODE{} ) = static_cast<ARC_DRAW_MODE>( integer( f.at( "mode" ) ) );
        m.*Get( ARC_SEED{} ) = boolean( f.at( "seed" ) );
        const JSON& pts = array( f.at( "points" ) );
        const JSON& dir = array( f.at( "direction" ) );
        if( pts.size() != 3 || dir.size() != 2 )
            invalid();
        m.*Get( ARC_POINTS{} ) = { point( pts[0] ), point( pts[1] ), point( pts[2] ) };
        m.*Get( ARC_DIR{} ) = VECTOR2D( bits( dir[0] ), bits( dir[1] ) );
        const JSON& s = f.at( "solution" );
        keys( s, { "valid", "start", "mid", "end", "center", "radius" } );
        const auto& c = array( s.at( "center" ) );
        if( c.size() != 2 )
            invalid();
        m.*Get( ARC_SOLUTION{} ) = { boolean( s.at( "valid" ) ),
                                     point( s.at( "start" ) ),
                                     point( s.at( "mid" ) ),
                                     point( s.at( "end" ) ),
                                     VECTOR2D( bits( c[0] ), bits( c[1] ) ),
                                     bits( s.at( "radius" ) ) };
    }
    m.SetAngleSnap( boolean( v.at( "snap" ) ) );
    // Source transitions on arbitrary fixture state would need their own UB guard; the
    // harness permits source transitions only on genuine constructor state.
    if( !v.at( "fixture" ).is_null() && v.at( "action" ) != "none" )
        invalid();
    action( m, v.at( "action" ) );
    const int index = integer( v.at( "index" ) );
    if( index < 0 || index > 2 )
        undefined();
    const int step = m.*Get( BASE_STEP{} );
    if( !m.IsComplete() && ( step < 0 || step > 3 ) )
        undefined();
    if( m.HasTangentSeed() && step == INT_MAX )
        undefined();
    const auto& s = m.GetSolution();
    const auto& dir = m.GetTangentDirection();
    return JSON{ { "base", observe( m ) },
                 { "mode", int( m.GetMode() ) },
                 { "seed", m.HasTangentSeed() },
                 { "preview", m.HasPreview() },
                 { "exact", m.UsesExactEndpoints() },
                 { "point_index", m.GetPointIndex() },
                 { "point", p( m.GetPoint( index ) ) },
                 { "direction", JSON::array( { encode( dir.x ), encode( dir.y ) } ) },
                 { "direction_click", m.UsesDirectionClick() },
                 { "regresses", ( m.*Get( ARC_REGRESS{} ) )() },
                 { "step", int( m.GetStep() ) },
                 { "snap", m.*Get( ARC_SNAP{} ) },
                 { "clockwise", m.*Get( ARC_CLOCKWISE{} ) },
                 { "solution", JSON{ { "valid", s.valid },
                                     { "start", p( s.start ) },
                                     { "mid", p( s.mid ) },
                                     { "end", p( s.end ) },
                                     { "center", JSON::array( { encode( s.center.x ), encode( s.center.y ) } ) },
                                     { "radius", encode( s.radius ) } } } };
}
JSON bezier( const JSON& v )
{
    keys( v, { "op", "fixture", "action" } );
    BEZIER_GEOM_MANAGER m;
    if( !v.at( "fixture" ).is_null() )
    {
        keys( v.at( "fixture" ), { "step" } );
        m.*Get( BASE_STEP{} ) = integer( v.at( "fixture" ).at( "step" ) );
        if( v.at( "action" ) != "none" )
            invalid();
    }
    const auto a = v.at( "action" );
    if( a == "source_full" || a == "source_reject" || a == "source_remove" )
    {
        m.AddPoint( { 1, 2 }, true ); m.AddPoint( { 3, 4 }, true );
        if( a == "source_reject" ) m.AddPoint( { 1, 2 }, true );
        else
        {
            m.AddPoint( { 5, 6 }, true ); m.AddPoint( { 7, 8 }, true );
            if( a == "source_remove" ) m.RemoveLastPoint();
        }
    }
    else action( m, a );
    const int step = m.*Get( BASE_STEP{} );
    if( step < 0 || step > 7 )
        undefined();
    return JSON{ { "base", observe( m ) },
                 { "step", int( m.GetStep() ) },
                 { "points", JSON::array( { p( m.*Get( BEZIER_START{} ) ), p( m.*Get( BEZIER_C1{} ) ),
                                            p( m.*Get( BEZIER_END{} ) ), p( m.*Get( BEZIER_C2{} ) ) } ) } };
}
JSON ellipse( const JSON& v )
{
    keys( v, { "op", "fixture", "action" } );
    ELLIPSE_GEOM_MANAGER m;
    if( !v.at( "fixture" ).is_null() )
    {
        const auto& f = v.at( "fixture" );
        keys( f, { "step", "c1", "c2", "start", "end" } );
        m.*Get( BASE_STEP{} ) = integer( f.at( "step" ) );
        m.*Get( ELLIPSE_C1{} ) = point( f.at( "c1" ) );
        m.*Get( ELLIPSE_C2{} ) = point( f.at( "c2" ) );
        m.*Get( ELLIPSE_START{} ) = EDA_ANGLE( bits( f.at( "start" ) ), DEGREES_T );
        m.*Get( ELLIPSE_END{} ) = EDA_ANGLE( bits( f.at( "end" ) ), DEGREES_T );
        if( v.at( "action" ) != "none" )
            invalid();
    }
    action( m, v.at( "action" ) );
    const int step = m.*Get( BASE_STEP{} );
    if( step < 0 || step > 7 )
        undefined();
    return JSON{ { "base", observe( m ) },
                 { "step", int( m.GetStep() ) },
                 { "c1", p( m.GetBboxCorner1() ) },
                 { "c2", p( m.GetBboxCorner2() ) },
                 { "start", encode( m.GetStartAngle().AsDegrees() ) },
                 { "end", encode( m.GetEndAngle().AsDegrees() ) },
                 { "radii",
                   JSON::array( { encode( m.*Get( ELLIPSE_MAJOR{} ) ), encode( m.*Get( ELLIPSE_MINOR{} ) ) } ) } };
}
class CLIENT : public POLYGON_GEOM_MANAGER::CLIENT
{
public:
    explicit CLIENT( int& count ) :
            m_count( count )
    {
    }
    ~CLIENT() override { ++m_count; }

private:
    int& m_count;
    bool OnFirstPoint( POLYGON_GEOM_MANAGER& ) override { return true; }
    void OnGeometryChange( const POLYGON_GEOM_MANAGER& ) override {}
    void OnComplete( const POLYGON_GEOM_MANAGER& ) override {}
};
void chain( SHAPE_LINE_CHAIN& c, const JSON& v )
{
    for( const auto& pt : array( v ) )
        c.Append( point( pt ), true );
}
JSON points( const SHAPE_LINE_CHAIN& c )
{
    JSON out = JSON::array();
    for( const auto& pt : c.CPoints() )
        out.push_back( p( pt ) );
    return out;
}
JSON polygon( const JSON& v )
{
    keys( v, { "op", "mode", "allowed", "locked", "leader", "loop", "enable" } );
    int  destroyed = 0;
    JSON result;
    {
        CLIENT               client( destroyed );
        POLYGON_GEOM_MANAGER m( client );
        m.*Get( POLY_MODE{} ) = static_cast<LEADER_MODE>( integer( v.at( "mode" ) ) );
        m.*Get( POLY_ALLOWED{} ) = boolean( v.at( "allowed" ) );
        chain( m.*Get( POLY_LOCKED{} ), v.at( "locked" ) );
        chain( m.*Get( POLY_LEADER{} ), v.at( "leader" ) );
        chain( m.*Get( POLY_LOOP{} ), v.at( "loop" ) );
        const bool before = m.IntersectionsAllowed();
        m.AllowIntersections( boolean( v.at( "enable" ) ) );
        result = JSON{ { "before", before },
                       { "allowed", m.IntersectionsAllowed() },
                       { "mode", int( m.GetLeaderMode() ) },
                       { "locked", points( m.GetLockedInPoints() ) },
                       { "leader", points( m.GetLeaderLinePoints() ) },
                       { "loop", points( m.GetLoopLinePoints() ) } };
    }
    result["client_destroy"] = destroyed;
    return result;
}
JSON run( const JSON& v )
{
    if( !v.is_object() || !v.contains( "op" ) || !v.at( "op" ).is_string() )
        invalid();
    const auto op = v.at( "op" ).get<std::string>();
    if( op == "two_point" )
        return twoPoint( v );
    if( op == "arc" )
        return arc( v );
    if( op == "bezier" )
        return bezier( v );
    if( op == "ellipse" )
        return ellipse( v );
    if( op == "polygon" )
        return polygon( v );
    invalid();
}
JSON isolated( const JSON& v )
{
    return oracle::RunIsolated(
            [&]()
            {
                return run( v );
            } );
}
} // namespace
namespace oracle
{
void RegisterPreviewItemsPureP001( REGISTRY& r )
{
    r.Add( PREVIEW_PURE_UNIT, "include/preview_items/*.h", isolated );
}
} // namespace oracle
