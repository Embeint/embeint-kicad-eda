// SPDX-License-Identifier: GPL-3.0-or-later
// Only genuine pinned classes supply results. Clock scripting belongs to this
// native host; unarmed calls keep the real wx clock.
#include "registry.h"
#include <algorithm>
#include <router/pns_layerset.h>
#include <router/range.h>
#include <router/ranged_num.h>
#include <router/time_limit.h>
#include <router/pns_mouse_trail_tracer.h>
#include <wx/timer.h>
#include <cstring>
#include <limits>
#include <memory>
#include <optional>
#include <type_traits>

namespace
{
struct CLOCK_SCRIPT { std::vector<int64_t> times; size_t used = 0; };
CLOCK_SCRIPT* clockScript = nullptr;
struct CLOCK_SCOPE
{
    explicit CLOCK_SCOPE( CLOCK_SCRIPT& s ) { clockScript = &s; }
    ~CLOCK_SCOPE() { clockScript = nullptr; }
};
}
extern "C" wxLongLong __real__Z20wxGetLocalTimeMillisv();
extern "C" wxLongLong __wrap__Z20wxGetLocalTimeMillisv()
{
    if( !clockScript ) return __real__Z20wxGetLocalTimeMillisv();
    if( clockScript->used == clockScript->times.size() ) throw std::invalid_argument( "clock exhausted" );
    return wxLongLong( static_cast<long long>( clockScript->times[clockScript->used++] ) );
}

namespace oracle
{
namespace
{
void fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto name : names ) if( !v.contains( name ) ) throw std::invalid_argument( "unexpected fields" );
}
const JSON& at( const JSON& v, const char* name )
{
    static const JSON null;
    return v.is_object() && v.contains( name ) ? v.at( name ) : null;
}
void array( const JSON& v, size_t max )
{
    if( !v.is_array() || v.size() > max ) throw std::invalid_argument( "expected bounded array" );
}
int64_t integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT64_MAX ) )
        throw std::invalid_argument( "expected int64" );
    return v.get<int64_t>();
}
uint64_t uint( const JSON& v )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        throw std::invalid_argument( "expected uint64" );
    return v.get<uint64_t>();
}
int32_t i32( const JSON& v )
{
    auto n = integer( v );
    if( n < INT32_MIN || n > INT32_MAX ) throw std::invalid_argument( "expected int32" );
    return n;
}
std::string operation( const JSON& v )
{
    if( !at( v, "op" ).is_string() ) throw std::invalid_argument( "missing operation" );
    return v.at( "op" ).get<std::string>();
}
template<class T> T scalar( const JSON& v )
{
    if constexpr( std::is_floating_point_v<T> )
    {
        uint64_t bits = uint( v );
        if constexpr( sizeof( T ) == 4 )
        {
            if( bits > UINT32_MAX ) throw std::invalid_argument( "scalar out of range" );
            uint32_t b = bits; T value; std::memcpy( &value, &b, 4 ); return value;
        }
        else { T value; std::memcpy( &value, &bits, 8 ); return value; }
    }
    else if constexpr( std::is_signed_v<T> )
    {
        auto n = integer( v );
        if( n < std::numeric_limits<T>::min() || n > std::numeric_limits<T>::max() ) throw std::invalid_argument( "scalar out of range" );
        return static_cast<T>( n );
    }
    else
    {
        auto n = uint( v ); if( n > std::numeric_limits<T>::max() ) throw std::invalid_argument( "scalar out of range" );
        return static_cast<T>( n );
    }
}
template<class T> JSON encode( T value )
{
    if constexpr( std::is_floating_point_v<T> )
    {
        if constexpr( sizeof( T ) == 4 ) { uint32_t bits; std::memcpy( &bits, &value, 4 ); return bits; }
        else { uint64_t bits; std::memcpy( &bits, &value, 8 ); return bits; }
    }
    else return value;
}
template<class T> RANGE<T> range( const JSON& v )
{
    if( v.is_null() ) return RANGE<T>();
    array( v, 2 ); if( v.size() != 2 ) throw std::invalid_argument( "expected two range bounds" );
    // Validation order is a harness contract, not C++ argument evaluation order.
    T min = scalar<T>( v[0] );
    T max = scalar<T>( v[1] );
    return RANGE<T>( min, max );
}
template<class T> JSON numeric( const JSON& input )
{
    fields( input, { "kind", "type", "init", "steps" } );
    const auto& steps = input.at( "steps" ); array( steps, 4096 ); JSON trace = JSON::array();
    if( input.at( "kind" ) == "range" )
    {
        auto current = range<T>( input.at( "init" ) );
        for( const auto& step : steps )
        {
            auto op = operation( step ); JSON value;
            if( op == "grow" || op == "inside" )
            {
                fields( step, { "op", "value" } ); auto n = scalar<T>( step.at( "value" ) );
                if( op == "grow" ) current.Grow( n ); else value = current.Inside( n );
            }
            else if( op == "overlaps" ) { fields( step, { "op", "range" } ); value = current.Overlaps( range<T>( step.at( "range" ) ) ); }
            else if( op == "min" || op == "max" || op == "defined" )
            {
                fields( step, { "op" } );
                if( op == "defined" ) value = current.Defined();
                else
                {
                    if( !current.Defined() ) throw std::invalid_argument( "indeterminate range bound" );
                    value = encode( op == "min" ? current.MinV() : current.MaxV() );
                }
            }
            else throw std::invalid_argument( "unknown range operation" );
            JSON bounds;
            if( current.Defined() ) bounds = JSON::array( { encode( current.MinV() ), encode( current.MaxV() ) } );
            trace.push_back( JSON{ { "defined", current.Defined() }, { "bounds", bounds }, { "value", value } } );
        }
    }
    else
    {
        const auto& init = input.at( "init" );
        std::unique_ptr<RANGED_NUM<T>> number;
        T plus = 0, minus = 0;
        if( init.is_null() ) number = std::make_unique<RANGED_NUM<T>>();
        else
        {
            array( init, 3 ); if( init.empty() ) throw std::invalid_argument( "expected one to three number arguments" );
            T value = scalar<T>( init[0] );
            if( init.size() >= 2 ) plus = scalar<T>( init[1] );
            if( init.size() == 3 ) minus = scalar<T>( init[2] );
            if( init.size() == 1 ) number = std::make_unique<RANGED_NUM<T>>( value );
            else if( init.size() == 2 ) number = std::make_unique<RANGED_NUM<T>>( value, plus );
            else number = std::make_unique<RANGED_NUM<T>>( value, plus, minus );
        }
        for( const auto& step : steps )
        {
            auto op = operation( step ); JSON answer, same;
            if( op == "assign" || op == "matches" )
            {
                fields( step, { "op", "value" } ); T n = scalar<T>( step.at( "value" ) );
                if( op == "assign" ) same = &( *number = n ) == number.get();
                else
                {
                    if constexpr( std::is_integral_v<T> && std::is_signed_v<T> )
                    {
                        __int128 lower = static_cast<__int128>( number->Value() ) - minus;
                        if( lower < std::numeric_limits<T>::min() || lower > std::numeric_limits<T>::max() ) throw std::invalid_argument( "signed tolerance overflow" );
                        if( n >= lower )
                        {
                            __int128 upper = static_cast<__int128>( number->Value() ) + plus;
                            if( upper < std::numeric_limits<T>::min() || upper > std::numeric_limits<T>::max() ) throw std::invalid_argument( "signed tolerance overflow" );
                        }
                    }
                    answer = number->Matches( n );
                }
            }
            else if( op == "value" || op == "convert" ) { fields( step, { "op" } ); answer = encode( op == "value" ? number->Value() : static_cast<T>( *number ) ); }
            else throw std::invalid_argument( "unknown number operation" );
            trace.push_back( JSON{ { "value", encode( number->Value() ) }, { "answer", answer }, { "same", same } } );
        }
    }
    return JSON{ { "steps", trace } };
}
PNS_LAYER_RANGE layer( const JSON& v )
{
    if( v.is_null() ) return PNS_LAYER_RANGE();
    if( v.is_array() )
    {
        array( v, 2 ); if( v.size() != 2 ) throw std::invalid_argument( "expected two layer bounds" );
        int start = i32( v[0] );
        int end = i32( v[1] );
        return PNS_LAYER_RANGE( start, end );
    }
    return PNS_LAYER_RANGE( i32( v ) );
}
JSON run( const JSON& input )
{
    const auto& kind = at( input, "kind" );
    if( kind == "range" || kind == "number" )
    {
        const auto& type = at( input, "type" );
        if( type == "i32" ) return numeric<int32_t>( input );
        if( type == "i64" ) return numeric<int64_t>( input );
        if( type == "u32" ) return numeric<uint32_t>( input );
        if( type == "u64" ) return numeric<uint64_t>( input );
        if( type == "f32" ) return numeric<float>( input );
        if( type == "f64" ) return numeric<double>( input );
        throw std::invalid_argument( "unknown scalar type" );
    }
    if( kind == "layer" )
    {
        fields( input, { "kind", "init", "steps" } ); auto current = layer( input.at( "init" ) );
        const auto& steps = input.at( "steps" ); array( steps, 4096 ); JSON trace = JSON::array();
        for( const auto& step : steps )
        {
            auto op = operation( step ); JSON value;
            if( op == "all" ) { fields( step, { "op" } ); current = PNS_LAYER_RANGE::All(); }
            else if( op == "contains" ) { fields( step, { "op", "value" } ); value = current.Overlaps( i32( step.at( "value" ) ) ); }
            else if( op == "copy" || op == "assign" || op == "merge" || op == "intersection" || op == "overlaps" || op == "equal" || op == "not_equal" )
            {
                fields( step, { "op", "range" } ); auto other = layer( step.at( "range" ) );
                if( op == "copy" ) current = PNS_LAYER_RANGE( other );
                else if( op == "assign" ) value = &( current = other ) == &current;
                else if( op == "merge" ) current.Merge( other );
                else if( op == "intersection" ) current = current.Intersection( other );
                else if( op == "overlaps" ) value = current.Overlaps( other );
                else if( op == "equal" ) value = current == other;
                else value = current != other;
            }
            else throw std::invalid_argument( "unknown layer operation" );
            trace.push_back( JSON{ { "start", current.Start() }, { "end", current.End() }, { "multi", current.IsMultilayer() }, { "value", value } } );
        }
        return JSON{ { "steps", trace } };
    }
    if( kind == "timer" )
    {
        fields( input, { "kind", "limit", "clock", "steps" } ); const auto& times = input.at( "clock" ); array( times, 4097 );
        CLOCK_SCRIPT script; for( const auto& t : times ) script.times.push_back( integer( t ) ); CLOCK_SCOPE scope( script );
        std::unique_ptr<PNS::TIME_LIMIT> timer;
        if( input.at( "limit" ).is_null() ) timer = std::make_unique<PNS::TIME_LIMIT>();
        else timer = std::make_unique<PNS::TIME_LIMIT>( i32( input.at( "limit" ) ) );
        int64_t start = script.times[script.used - 1]; JSON trace = JSON::array();
        const auto& steps = input.at( "steps" ); array( steps, 4096 );
        for( const auto& step : steps )
        {
            auto op = operation( step ); JSON value;
            if( op == "set" ) { fields( step, { "op", "value" } ); timer->Set( i32( step.at( "value" ) ) ); }
            else if( op == "get" || op == "restart" || op == "expired" )
            {
                fields( step, { "op" } );
                if( op == "get" ) value = timer->Get();
                else if( op == "restart" ) { timer->Restart(); start = script.times[script.used - 1]; }
                else
                {
                    if( script.used == script.times.size() ) throw std::invalid_argument( "clock exhausted" );
                    __int128 diff = static_cast<__int128>( script.times[script.used] ) - start;
                    if( diff < INT64_MIN || diff > INT64_MAX ) throw std::invalid_argument( "signed clock difference overflow" );
                    value = timer->Expired();
                }
            }
            else throw std::invalid_argument( "unknown timer operation" );
            trace.push_back( JSON{ { "limit", timer->Get() }, { "clock_used", script.used }, { "value", value } } );
        }
        return JSON{ { "limit", timer->Get() }, { "clock_used", script.used }, { "steps", trace } };
    }
    if( kind == "mouse" )
    {
        fields( input, { "kind", "steps" } ); const auto& steps = input.at( "steps" ); array( steps, 4096 );
        for( const auto& step : steps )
        {
            auto op = operation( step );
            if( op == "tolerance" ) { fields( step, { "op", "value" } ); i32( step.at( "value" ) ); }
            else if( op == "directions" ) { fields( step, { "op", "initial", "last" } ); i32( step.at( "initial" ) ); i32( step.at( "last" ) ); }
            else if( op == "disable" ) { fields( step, { "op", "value" } ); if( !step.at( "value" ).is_boolean() ) throw std::invalid_argument( "expected boolean" ); }
            else if( op == "disable_default" || op == "manual" ) fields( step, { "op" } );
            else throw std::invalid_argument( "unknown mouse operation" );
        }
        PNS::MOUSE_TRAIL_TRACER mouse; JSON trace = JSON::array();
        for( const auto& step : steps )
        {
            auto op = operation( step );
            if( op == "tolerance" ) mouse.SetTolerance( i32( step.at( "value" ) ) );
            else if( op == "directions" ) mouse.SetDefaultDirections( DIRECTION_45( static_cast<DIRECTION_45::Directions>( i32( step.at( "initial" ) ) ) ), DIRECTION_45( static_cast<DIRECTION_45::Directions>( i32( step.at( "last" ) ) ) ) );
            else if( op == "disable" ) mouse.SetMouseDisabled( step.at( "value" ).get<bool>() );
            else if( op == "disable_default" ) mouse.SetMouseDisabled();
            trace.push_back( mouse.IsManuallyForced() );
        }
        return JSON{ { "steps", trace } };
    }
    throw std::invalid_argument( "unknown program kind" );
}
}
void RegisterRouterPrimitives( REGISTRY& registry )
{
    registry.Add( "pcbnew.router.application.pure.p001", "pcbnew/router/pns_layerset.h", run );
    registry.Add( "pcbnew.router.application.ui.p030", "pcbnew/router/time_limit.cpp", run );
}
}
