// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include <io/pads/pads_attribute_mapper.h>
#include <io/pads/pads_unit_converter.h>
#include <cmath>
#include <cstring>
#include <iomanip>
#include <sstream>

namespace oracle
{
static void Fields( const JSON& value, std::initializer_list<const char*> names )
{
    if( !value.is_object() || value.size() != names.size() )
        throw std::invalid_argument( "unexpected fields" );
    for( const auto* name : names )
        if( !value.contains( name ) ) throw std::invalid_argument( "unexpected fields" );
}
static std::string Bytes( const JSON& value )
{
    if( !value.is_array() || value.size() > 16384 )
        throw std::invalid_argument( "expected byte array of at most 16384" );
    std::string bytes;
    for( const auto& n : value )
    {
        if( !n.is_number_integer() || ( n.is_number_unsigned() ? n.get<uint64_t>() > 255
                                         : n.get<int64_t>() < 0 || n.get<int64_t>() > 255 ) )
            throw std::invalid_argument( "byte outside uint8" );
        bytes.push_back( static_cast<char>( n.get<unsigned>() ) );
    }
    return bytes;
}
static JSON ByteArray( const std::string& bytes )
{
    JSON out = JSON::array();
    for( unsigned char c : bytes ) out.push_back( c );
    return out;
}
static double Double( const JSON& value )
{
    if( !value.is_string() ) throw std::invalid_argument( "expected 16 hex float bits" );
    std::string s = value.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdefABCDEF" ) != std::string::npos )
        throw std::invalid_argument( "expected 16 hex float bits" );
    uint64_t bits = std::stoull( s, nullptr, 16 );
    double n; std::memcpy( &n, &bits, 8 ); return n;
}
static std::string Bits( double value )
{
    uint64_t bits; std::memcpy( &bits, &value, 8 );
    std::ostringstream out; out << std::hex << std::setw( 16 ) << std::setfill( '0' ) << bits;
    return out.str();
}
static JSON RunPads( const JSON& input )
{
    Fields( input, { "ops" } );
    const auto& ops = input.at( "ops" );
    if( !ops.is_array() || ops.size() > 1024 )
        throw std::invalid_argument( "expected at most 1024 operations" );
    PADS_ATTRIBUTE_MAPPER mapper;
    PADS_UNIT_CONVERTER converter;
    std::vector<PADS_UNIT_TYPE> overrides;
    // Guard-only mirror of the private effective scale. Every reported value and
    // conversion below comes from the genuine object. Unknown fixed-int enum stores
    // leave the previous effective scale intact, exactly as the source switch does.
    double scale = PADS_UNIT_CONVERTER::MILS_TO_NM;
    auto updateScale = [&]()
    {
        if( converter.IsBasicUnitsMode() ) { scale = converter.GetBasicUnitsScale(); return; }
        switch( overrides.empty() ? converter.GetUnitType() : overrides.back() )
        {
        case PADS_UNIT_TYPE::MILS: scale = PADS_UNIT_CONVERTER::MILS_TO_NM; break;
        case PADS_UNIT_TYPE::METRIC: scale = PADS_UNIT_CONVERTER::MM_TO_NM; break;
        case PADS_UNIT_TYPE::INCHES: scale = PADS_UNIT_CONVERTER::INCHES_TO_NM; break;
        }
    };
    JSON steps = JSON::array();
    for( const auto& op : ops )
    {
        if( !op.is_object() || !op.contains( "op" ) || !op.at( "op" ).is_string() )
            throw std::invalid_argument( "expected operation" );
        const auto tag = op.at( "op" ).get<std::string>();
        JSON out = JSON::object();
        if( tag == "add" )
        {
            Fields( op, { "op", "name", "field" } );
            auto name = Bytes( op.at( "name" ) );
            auto field = Bytes( op.at( "field" ) );
            mapper.AddMapping( name, field );
        }
        else if( tag == "map" )
        {
            Fields( op, { "op", "name" } ); auto name = Bytes( op.at( "name" ) );
            out = { { "field", ByteArray( mapper.GetKiCadFieldName( name ) ) },
                    { "reference", mapper.IsReferenceField( name ) }, { "value", mapper.IsValueField( name ) },
                    { "footprint", mapper.IsFootprintField( name ) }, { "standard", mapper.IsStandardField( name ) } };
        }
        else if( tag == "mappings" )
        {
            Fields( op, { "op" } ); out["mappings"] = JSON::array();
            for( const auto& [key, value] : mapper.GetMappings() )
                out["mappings"].push_back( JSON::array( { ByteArray( key ), ByteArray( value ) } ) );
        }
        else if( tag == "base" )
        {
            Fields( op, { "op", "unit" } );
            const auto& v = op.at( "unit" );
            if( !v.is_number_integer() || ( v.is_number_unsigned() ? v.get<uint64_t>() > INT32_MAX
                         : v.get<int64_t>() < INT32_MIN || v.get<int64_t>() > INT32_MAX ) )
                throw std::invalid_argument( "unit outside int32" );
            converter.SetBaseUnits( static_cast<PADS_UNIT_TYPE>( v.get<int32_t>() ) ); updateScale();
        }
        else if( tag == "basic" )
        {
            Fields( op, { "op", "enabled" } );
            if( !op.at( "enabled" ).is_boolean() ) throw std::invalid_argument( "expected boolean" );
            converter.SetBasicUnitsMode( op.at( "enabled" ).get<bool>() ); updateScale();
        }
        else if( tag == "scale" )
        {
            Fields( op, { "op", "bits" } ); converter.SetBasicUnitsScale( Double( op.at( "bits" ) ) );
            if( converter.IsBasicUnitsMode() ) updateScale();
        }
        else if( tag == "header" )
        {
            Fields( op, { "op", "text" } ); out["recognized"] = converter.ParseFileHeader( Bytes( op.at( "text" ) ) );
            if( out["recognized"].get<bool>() ) updateScale();
        }
        else if( tag == "code" || tag == "push" )
        {
            Fields( op, { "op", "text" } ); auto text = Bytes( op.at( "text" ) );
            auto parsed = PADS_UNIT_CONVERTER::ParseUnitCode( text );
            if( tag == "code" ) out["parsed"] = parsed ? JSON( static_cast<int>( *parsed ) ) : JSON( nullptr );
            else
            {
                bool pushed = converter.PushUnitOverride( text ); out["pushed"] = pushed;
                if( pushed ) { overrides.push_back( *parsed ); updateScale(); }
            }
        }
        else if( tag == "pop" )
        {
            Fields( op, { "op" } ); converter.PopUnitOverride();
            if( !overrides.empty() ) { overrides.pop_back(); updateScale(); }
        }
        else if( tag == "convert" )
        {
            Fields( op, { "op", "bits" } ); double value = Double( op.at( "bits" ) );
            double rounded = std::round( value * scale );
            if( !std::isfinite( rounded ) || rounded < -9223372036854775808.0 || rounded >= 9223372036854775808.0 )
                throw std::invalid_argument( "rounded conversion outside int64" );
            out["coordinate"] = converter.ToNanometers( value );
            out["size"] = converter.ToNanometersSize( value );
        }
        else if( tag == "state" ) Fields( op, { "op" } );
        else throw std::invalid_argument( "unknown operation" );
        out["state"] = { { "unit", static_cast<int>( converter.GetUnitType() ) },
                         { "basic", converter.IsBasicUnitsMode() }, { "basic_scale", Bits( converter.GetBasicUnitsScale() ) },
                         { "depth", converter.GetOverrideDepth() }, { "override", converter.HasUnitOverride() } };
        steps.push_back( std::move( out ) );
    }
    return { { "steps", steps } };
}
void RegisterPads( REGISTRY& registry )
{
    registry.Add( "common.io.pads.application.pure.p001", "common/io/pads/pads_unit_converter.cpp", RunPads );
}
} // namespace oracle
