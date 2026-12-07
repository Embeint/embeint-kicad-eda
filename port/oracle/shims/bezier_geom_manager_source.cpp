// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine source-backed manager programs. Guards supply no native result.
#include "registry.h"
#include <preview_items/bezier_geom_manager.h>
#include <climits>

namespace
{
using oracle::JSON;
using namespace KIGFX::PREVIEW;
constexpr const char* BEZIER_UNIT = "common.preview_items.application.pure.p001";
template<typename TAG, typename TAG::TYPE MEMBER> struct ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};
#define FIELD( TAG, CLASS, TYPE_, MEMBER ) \
    struct TAG { using TYPE = TYPE_ CLASS::*; friend TYPE Get( TAG ); }; \
    template struct ACCESS<TAG, &CLASS::MEMBER>;
FIELD( STEP, MULTISTEP_GEOM_MANAGER, int, m_step )
FIELD( CHANGED, MULTISTEP_GEOM_MANAGER, bool, m_changed )
FIELD( LAST, MULTISTEP_GEOM_MANAGER, VECTOR2I, m_lastPoint )
FIELD( START, BEZIER_GEOM_MANAGER, VECTOR2I, m_start )
FIELD( C1, BEZIER_GEOM_MANAGER, VECTOR2I, m_controlC1 )
FIELD( END, BEZIER_GEOM_MANAGER, VECTOR2I, m_end )
FIELD( C2, BEZIER_GEOM_MANAGER, VECTOR2I, m_controlC2 )
#undef FIELD
[[noreturn]] void undefined() { throw std::invalid_argument( "undefined bezier manager operation" ); }
void checkInt( int64_t x ) { if( x < INT_MIN || x > INT_MAX ) undefined(); }
void keys( const JSON& v, std::initializer_list<const char*> required,
           std::initializer_list<const char*> optional = {} )
{
    if( !v.is_object() ) throw std::invalid_argument( "expected object" );
    for( auto k : required ) if( !v.contains( k ) ) throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [k,x] : v.items() )
        if( std::none_of( required.begin(), required.end(), [&]( auto r ){ return k == r; } )
            && std::none_of( optional.begin(), optional.end(), [&]( auto r ){ return k == r; } ) )
            throw std::invalid_argument( "unexpected or missing field" );
}
int integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT_MAX )
        || v.get<int64_t>() < INT_MIN || v.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return v.get<int>();
}
bool boolean( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected bool" );
    return v.get<bool>();
}
VECTOR2I point( const JSON& v )
{
    if( !v.is_array() || v.size() != 2 ) throw std::invalid_argument( "expected point" );
    return { integer( v[0] ), integer( v[1] ) };
}
JSON p( VECTOR2I v ) { return JSON::array( { v.x, v.y } ); }
JSON state( const BEZIER_GEOM_MANAGER& m )
{
    // Read raw members. GetControlC2 would introduce an unrequested overflow.
    return JSON{ { "step", m.*Get( STEP{} ) }, { "changed", m.HasGeometryChanged() },
        { "last", p( m.GetLastPoint() ) }, { "complete", m.IsComplete() }, { "reset", m.IsReset() },
        { "points", JSON::array( { p( m.*Get( START{} ) ), p( m.*Get( C1{} ) ),
                                  p( m.*Get( END{} ) ), p( m.*Get( C2{} ) ) } ) } };
}
void guardReflection( const BEZIER_GEOM_MANAGER& m )
{
    const auto end = m.*Get( END{} ), control = m.*Get( C2{} );
    const int64_t x = int64_t( control.x ) - end.x, y = int64_t( control.y ) - end.y;
    checkInt( x ); checkInt( y );
    checkInt( int64_t( end.x ) - x ); checkInt( int64_t( end.y ) - y );
}
JSON run( const JSON& v )
{
    keys( v, { "steps" }, { "initial" } );
    BEZIER_GEOM_MANAGER m;
    if( v.contains( "initial" ) )
    {
        const auto& f = v.at( "initial" ); keys( f, { "step", "changed", "last", "points" } );
        const int step = integer( f.at( "step" ) ); const bool changed = boolean( f.at( "changed" ) );
        const auto last = point( f.at( "last" ) ); const auto& a = f.at( "points" );
        if( !a.is_array() || a.size() != 4 ) throw std::invalid_argument( "expected four points" );
        m.*Get( STEP{} ) = step; m.*Get( CHANGED{} ) = changed; m.*Get( LAST{} ) = last;
        m.*Get( START{} ) = point( a[0] ); m.*Get( C1{} ) = point( a[1] );
        m.*Get( END{} ) = point( a[2] ); m.*Get( C2{} ) = point( a[3] );
    }
    const auto initial = state( m ); const auto& steps = v.at( "steps" );
    if( !steps.is_array() ) throw std::invalid_argument( "expected steps" );
    if( steps.size() > 256 ) throw std::invalid_argument( "too many steps" );
    JSON states = JSON::array();
    for( const auto& s : steps )
    {
        if( !s.contains( "op" ) || !s.at( "op" ).is_string() ) throw std::invalid_argument( "expected string: op" );
        const std::string op = s.at( "op" ); JSON returned = nullptr;
        if( op == "add" )
        {
            keys( s, { "op", "point", "lock" } ); const auto pt = point( s.at( "point" ) );
            const bool lock = boolean( s.at( "lock" ) );
            // At INT_MIN the switch's unmatched branch rejects, so a locked AddPoint
            // reaches performStep(false). No other raw step can overflow this source.
            if( lock && m.*Get( STEP{} ) == INT_MIN ) undefined();
            m.AddPoint( pt, lock );
        }
        else if( op == "accept" ) { keys( s, { "op", "point" } ); returned = m.acceptPoint( point( s.at( "point" ) ) ); }
        else if( op == "remove" )
        {
            keys( s, { "op" } ); if( m.*Get( STEP{} ) == INT_MIN ) undefined(); m.RemoveLastPoint();
        }
        else if( op == "reset" ) { keys( s, { "op" } ); m.Reset(); }
        else if( op == "clear_changed" ) { keys( s, { "op" } ); m.ClearGeometryChanged(); }
        else if( op == "state" ) { keys( s, { "op" } ); }
        else if( op == "step" )
        {
            keys( s, { "op" } ); const int step = m.*Get( STEP{} );
            if( step < 0 || step > 7 ) undefined(); returned = int( m.GetStep() );
        }
        else if( op == "start" || op == "control_c1" || op == "end" || op == "control_c2" )
        {
            keys( s, { "op" } );
            if( op == "control_c2" ) guardReflection( m );
            returned = p( op == "start" ? m.GetStart() : op == "control_c1" ? m.GetControlC1()
                           : op == "end" ? m.GetEnd() : m.GetControlC2() );
        }
        else throw std::invalid_argument( "unknown operation" );
        states.push_back( JSON{ { "returned", returned }, { "state", state( m ) } } );
    }
    return JSON{ { "initial", initial }, { "states", states } };
}
}
namespace oracle
{
void RegisterBezierGeomManagerSource( REGISTRY& registry )
{
    registry.Add( BEZIER_UNIT, "common/preview_items/bezier_geom_manager.cpp", run );
}
}
