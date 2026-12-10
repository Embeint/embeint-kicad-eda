// SPDX-License-Identifier: GPL-3.0-or-later
#include "gerber_values.h"
#include <am_param.h>
#include <am_primitive.h>
#include <excellon_defaults.h>
#include <gerber_diff.h>
#include <bit>
#include <climits>
#include <iomanip>
#include <sstream>
namespace
{
using oracle::JSON;
constexpr const char* UNIT_ID = "gerbview.application.pure.p001";
[[noreturn]] void Bad() { throw std::invalid_argument( "invalid gerber value input" ); }
void Fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) Bad();
    for( auto name : names ) if( !v.contains( name ) ) Bad();
}
std::string Text( const JSON& v )
{
    if( !v.is_string() ) Bad();
    return v.get<std::string>();
}
int Int( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT_MAX ) ) Bad();
    auto n = v.get<int64_t>();
    if( n < INT_MIN || n > INT_MAX ) Bad();
    return int( n );
}
double Scalar( const JSON& v )
{
    auto s = Text( v );
    if( s.size() != 16 ) Bad();
    uint64_t value = 0;
    for( char c : s )
    {
        unsigned d;
        if( c >= '0' && c <= '9' ) d = c - '0';
        else if( c >= 'a' && c <= 'f' ) d = c - 'a' + 10;
        else Bad();
        value = value * 16 + d;
    }
    return std::bit_cast<double>( value );
}
std::string Bits( double value )
{
    std::ostringstream s;
    s << std::hex << std::setfill( '0' ) << std::setw( 16 ) << std::bit_cast<uint64_t>( value );
    return s.str();
}
const JSON& List( const JSON& v )
{
    if( !v.is_array() || v.size() > 128 ) Bad();
    return v;
}
parm_item_type Kind( const JSON& v )
{
    int value = Int( v );
    // Unfixed enum range: do not cast an out-of-domain integer in the oracle.
    if( value < 0 || value > 15 ) Bad();
    return parm_item_type( value );
}
JSON Eval( const AM_PARAM_EVAL& v )
{
    return { { "type", int( v.GetType() ) }, { "value", Bits( v.GetValue() ) },
             { "operator", int( v.GetOperator() ) }, { "is_operator", v.IsOperator() },
             { "priority", v.GetPriority() } };
}
JSON Item( const AM_PARAM_ITEM& v )
{
    return { { "type", int( v.GetType() ) }, { "value", Bits( v.GetValue() ) },
             { "index", v.GetIndex() }, { "operator", v.IsOperator() },
             { "operand", v.IsOperand() }, { "deferred", v.IsDefered() } };
}
JSON Defaults( const EXCELLON_DEFAULTS& v )
{
    return JSON{ v.m_UnitsMM, v.m_LeadingZero, v.m_MmIntegerLen, v.m_MmMantissaLen,
                 v.m_InchIntegerLen, v.m_InchMantissaLen };
}
JSON Program( const JSON& input )
{
    auto action = Text( input.at( "action" ) );
    if( action == "eval_type" )
    {
        Fields( input, { "action", "type" } );
        auto k = Kind( input.at( "type" ) );
        return { { "entry", Eval( AM_PARAM_EVAL( k ) ) }, { "static_priority", AM_PARAM_EVAL::GetPriority( k ) } };
    }
    if( action == "eval_value" )
    {
        Fields( input, { "action", "value" } );
        return Eval( AM_PARAM_EVAL( Scalar( input.at( "value" ) ) ) );
    }
    if( action == "item" )
    {
        Fields( input, { "action", "constructor", "type", "value", "set" } );
        auto k = Kind( input.at( "type" ) );
        auto ctor = Text( input.at( "constructor" ) );
        if( ctor != "double" && ctor != "int" ) Bad();
        auto v = ctor == "double" ? AM_PARAM_ITEM( k, Scalar( input.at( "value" ) ) )
                                  : AM_PARAM_ITEM( k, Int( input.at( "value" ) ) );
        JSON steps = JSON::array();
        steps.push_back( Item( v ) );
        for( const auto& x : List( input.at( "set" ) ) )
        {
            v.SetValue( Scalar( x ) );
            steps.push_back( Item( v ) );
        }
        return steps;
    }
    if( action == "param" )
    {
        Fields( input, { "action", "indices" } );
        AM_PARAM v;
        JSON steps = JSON::array();
        steps.push_back( v.GetIndex() );
        for( const auto& x : List( input.at( "indices" ) ) )
        {
            v.SetIndex( Int( x ) );
            steps.push_back( v.GetIndex() );
        }
        return steps;
    }
    if( action == "primitive" )
    {
        Fields( input, { "action", "metric", "id", "indices", "level" } );
        if( !input.at( "metric" ).is_boolean() ) Bad();
        bool metric = input.at( "metric" ).get<bool>();
        std::unique_ptr<AM_PRIMITIVE> v;
        if( input.at( "id" ).is_null() ) v = std::make_unique<AM_PRIMITIVE>( metric );
        else
        {
            int id = Int( input.at( "id" ) );
            if( id < -32 || id > 31 ) Bad();
            v = std::make_unique<AM_PRIMITIVE>( metric, AM_PRIMITIVE_ID( id ) );
        }
        JSON initial{ int( v->m_Primitive_id ), v->m_GerbMetric, v->m_LocalParamLevel, v->m_Params.size() };
        for( const auto& x : List( input.at( "indices" ) ) )
        {
            AM_PARAM param;
            param.SetIndex( Int( x ) );
            v->m_Params.push_back( param );
        }
        v->m_LocalParamLevel = Int( input.at( "level" ) );
        JSON params = JSON::array();
        for( const auto& param : v->m_Params ) params.push_back( param.GetIndex() );
        JSON populated{ { "id", int( v->m_Primitive_id ) }, { "metric", v->m_GerbMetric },
                        { "level", v->m_LocalParamLevel }, { "params", params } };
        v.reset();
        return { { "initial", initial }, { "populated", populated } };
    }
    if( action == "defaults" )
    {
        Fields( input, { "action", "dirty" } );
        EXCELLON_DEFAULTS v;
        JSON initial = Defaults( v );
        const auto& a = input.at( "dirty" );
        if( !a.is_array() || a.size() != 6 || !a[0].is_boolean() || !a[1].is_boolean() ) Bad();
        v.m_UnitsMM = a[0].get<bool>();
        v.m_LeadingZero = a[1].get<bool>();
        v.m_MmIntegerLen = Int( a[2] ); v.m_MmMantissaLen = Int( a[3] );
        v.m_InchIntegerLen = Int( a[4] ); v.m_InchMantissaLen = Int( a[5] );
        JSON dirty = Defaults( v );
        v.ResetToDefaults();
        JSON reset = Defaults( v );
        v.ResetToDefaults();
        return { { "initial", initial }, { "dirty", dirty }, { "reset", reset }, { "again", Defaults( v ) } };
    }
    if( action == "diff" )
    {
        Fields( input, { "action" } );
        GERBER_DIFF_RESULT v;
        JSON areas = JSON::array();
        for( double x : { v.referenceArea, v.comparisonArea, v.overlapArea, v.additionsArea,
                          v.removalsArea, v.additionsPercent, v.removalsPercent, v.netChangePercent } )
            areas.push_back( Bits( x ) );
        return { { "areas", areas }, { "outlines", { v.overlap.OutlineCount(), v.additions.OutlineCount(), v.removals.OutlineCount() } } };
    }
    Bad();
}
JSON Run( const JSON& input )
{
    try { return Program( input ); }
    catch( const nlohmann::json::exception& ) { Bad(); }
}
} // namespace
namespace oracle
{
void RegisterGerberValues( REGISTRY& r ) { r.Add( UNIT_ID, "gerbview/am_param.h", Run ); }
}
