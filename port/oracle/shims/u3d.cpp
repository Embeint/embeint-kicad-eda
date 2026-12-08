// SPDX-License-Identifier: GPL-3.0-or-later
// Values come only from the unchanged pinned U3D implementation.
#include "registry.h"
#include <map>
#include <exporters/u3d/writer.h>
#include <exporters/u3d/constants.h>
#include <cmath>
#include <cstring>
#include <limits>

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
uint64_t uint( const JSON& v )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        throw std::invalid_argument( "expected unsigned integer" );
    return v.get<uint64_t>();
}
uint32_t u32( const JSON& v )
{
    auto n = uint( v );
    if( n > UINT32_MAX ) throw std::invalid_argument( "uint32 out of range" );
    return static_cast<uint32_t>( n );
}
void array( const JSON& v, size_t limit )
{
    if( !v.is_array() || v.size() > limit ) throw std::invalid_argument( "expected bounded array" );
}
std::string op( const JSON& v )
{
    if( !at( v, "op" ).is_string() ) throw std::invalid_argument( "missing operation" );
    return v.at( "op" ).get<std::string>();
}
std::vector<uint32_t> words( const JSON& v )
{
    array( v, 262144 ); std::vector<uint32_t> out;
    for( const auto& n : v ) out.push_back( u32( n ) );
    return out;
}
JSON outputBlock( const U3D::DATA_BLOCK& b )
{
    return JSON{ { "type", b.GetBlockType() }, { "priority", b.GetPriority() },
        { "data_size", b.GetDataSize() }, { "data", b.GetData() },
        { "metadata_size", b.GetMetaDataSize() }, { "metadata", b.GetMetaData() } };
}
void blockOp( U3D::DATA_BLOCK& b, const JSON& v )
{
    fields( v, { "op", "value" } ); const auto operation = op( v ); const auto& value = v.at( "value" );
    if( operation == "data_size" || operation == "metadata_size" )
    {
        auto n = u32( value );
        if( ( uint64_t( n ) + 3 ) / 4 > 1048576 ) throw std::invalid_argument( "word limit exceeded" );
        if( operation == "data_size" ) b.SetDataSize( n ); else b.SetMetaDataSize( n );
    }
    else if( operation == "type" ) b.SetBlockType( u32( value ) );
    else if( operation == "priority" ) b.SetPriority( u32( value ) );
    else if( operation == "data" ) b.SetData( words( value ) );
    else if( operation == "metadata" ) b.SetMetaData( words( value ) );
    else throw std::invalid_argument( "unknown block operation" );
}
std::shared_ptr<U3D::DATA_BLOCK> readBlock( const JSON& v )
{
    array( v, 64 ); auto b = std::make_shared<U3D::DATA_BLOCK>();
    for( const auto& step : v ) blockOp( *b, step );
    return b;
}
NCollection_Vec4<float> color( const JSON& v )
{
    array( v, 4 );
    if( v.size() != 4 ) throw std::invalid_argument( "expected four color bit patterns" );
    float f[4];
    for( size_t i = 0; i < 4; ++i ) { auto bits = u32( v[i] ); std::memcpy( &f[i], &bits, 4 ); }
    return NCollection_Vec4<float>( f[0], f[1], f[2], f[3] );
}
JSON colorBits( const std::vector<NCollection_Vec4<float>>& colors )
{
    JSON out = JSON::array();
    for( const auto& c : colors )
    {
        JSON row = JSON::array();
        for( size_t i = 0; i < 4; ++i ) { uint32_t bits; auto value = c[i]; std::memcpy( &bits, &value, 4 ); row.push_back( bits ); }
        out.push_back( row );
    }
    return out;
}
JSON run( const JSON& input )
{
    fields( input, { "kind", "steps" } ); const auto& steps = input.at( "steps" ); array( steps, 20000 );
    const auto& kind = input.at( "kind" ); JSON trace = JSON::array();
    size_t outputWords = 0, writerBytes = 0;
    if( kind == "block" )
    {
        U3D::DATA_BLOCK block;
        for( const auto& step : steps )
        {
            blockOp( block, step ); outputWords += block.GetData().size() + block.GetMetaData().size();
            if( outputWords > 8388608 ) throw std::invalid_argument( "output word limit exceeded" );
            trace.push_back( outputBlock( block ) );
        }
    }
    else if( kind == "context" )
    {
        U3D::CONTEXT_MANAGER c;
        std::map<uint32_t, size_t> lengths; size_t allocated = 0;
        for( const auto& step : steps )
        {
            fields( step, { "op", "context", "symbol" } );
            auto context = u32( step.at( "context" ) ), symbol = u32( step.at( "symbol" ) );
            const auto operation = op( step ); JSON out;
            if( operation == "add" )
            {
                if( context != 0 && context < 1024 && symbol < 65535 && lengths[context] <= symbol )
                {
                    size_t length = symbol + 32, extra = ( length - lengths[context] ) * 2;
                    if( allocated + extra > 2097152 ) throw std::invalid_argument( "histogram limit exceeded" );
                    allocated += extra; lengths[context] = length;
                }
                c.AddSymbol( context, symbol );
            }
            else if( operation == "frequency" ) out = c.GetSymbolFrequency( context, symbol );
            else if( operation == "cumulative" ) out = c.GetCumulativeSymbolFrequency( context, symbol );
            else if( operation == "total" ) out = c.GetTotalSymbolFrequency( context );
            else if( operation == "from_frequency" ) out = c.GetSymbolFromFrequency( context, symbol );
            else throw std::invalid_argument( "unknown context operation" );
            trace.push_back( out );
        }
    }
    else if( kind == "writer" )
    {
        U3D::BIT_STREAM_WRITER w;
        std::map<uint32_t, size_t> lengths; size_t allocated = 0;
        for( const auto& step : steps )
        {
            writerBytes += 16;
            if( writerBytes > 524288 ) throw std::invalid_argument( "writer byte limit exceeded" );
            auto operation = op( step ); JSON block;
            if( operation == "u8" || operation == "u16" || operation == "u32" || operation == "u64"
                || operation == "i32" || operation == "f32" || operation == "f64"
                || operation == "string" || operation == "data_block" )
            {
                fields( step, { "op", "value" } ); const auto& v = step.at( "value" );
                if( operation == "string" )
                {
                    array( v, 131072 ); std::string s;
                    for( const auto& byte : v ) { auto n = uint( byte ); if( n > 255 ) throw std::invalid_argument( "uint8 out of range" ); s.push_back( static_cast<char>( n ) ); }
                    writerBytes += s.size();
                    if( writerBytes > 524288 ) throw std::invalid_argument( "writer byte limit exceeded" );
                    w.WriteString( s );
                }
                else if( operation == "data_block" )
                {
                    auto b = readBlock( v );
                    writerBytes += uint64_t( b->GetDataSize() ) + b->GetMetaDataSize();
                    if( writerBytes > 524288 ) throw std::invalid_argument( "writer byte limit exceeded" );
                    if( ( uint64_t( b->GetDataSize() ) + 3 ) / 4 > b->GetData().size()
                        || ( uint64_t( b->GetMetaDataSize() ) + 3 ) / 4 > b->GetMetaData().size() )
                        throw std::invalid_argument( "block storage shorter than declared size" );
                    w.WriteDataBlock( b );
                }
                else if( operation == "i32" )
                {
                    if( !v.is_number_integer() || ( v.is_number_unsigned() ? v.get<uint64_t>() > INT32_MAX
                        : v.get<int64_t>() < INT32_MIN || v.get<int64_t>() > INT32_MAX ) ) throw std::invalid_argument( "int32 out of range" );
                    w.WriteI32( v.get<int32_t>() );
                }
                else
                {
                    auto n = uint( v );
                    if( operation == "u8" ) { if( n > 255 ) throw std::invalid_argument( "uint8 out of range" ); w.WriteU8( n ); }
                    else if( operation == "u16" ) { if( n > 65535 ) throw std::invalid_argument( "uint16 out of range" ); w.WriteU16( n ); }
                    else if( operation == "u32" ) w.WriteU32( u32( v ) );
                    else if( operation == "u64" ) w.WriteU64( n );
                    else if( operation == "f32" ) { auto bits = u32( v ); float f; std::memcpy( &f, &bits, 4 ); w.WriteF32( f ); }
                    else { double f; std::memcpy( &f, &n, 8 ); w.WriteF64( f ); }
                }
            }
            else if( operation == "compressed_u8" || operation == "compressed_u16" || operation == "compressed_u32" )
            {
                fields( step, { "op", "context", "value" } );
                auto context = u32( step.at( "context" ) ); auto n = uint( step.at( "value" ) );
                if( operation == "compressed_u8" && n > 255 ) throw std::invalid_argument( "uint8 out of range" );
                if( operation == "compressed_u16" && n > 65535 ) throw std::invalid_argument( "uint16 out of range" );
                if( operation == "compressed_u32" && n > UINT32_MAX ) throw std::invalid_argument( "uint32 out of range" );
                if( context == U3D::CONSTANTS::StaticFull ) throw std::invalid_argument( "zero-frequency static context" );
                if( context != 0 && context < 1024 )
                {
                    // A first encounter writes escape zero, then adds value+1.
                    uint32_t symbol = static_cast<uint32_t>( n ) + 1;
                    size_t wanted = lengths[context];
                    if( wanted == 0 ) wanted = 32;
                    if( symbol < 65535 && wanted <= symbol ) wanted = symbol + 32;
                    if( wanted > lengths[context] )
                    {
                        size_t extra = ( wanted - lengths[context] ) * 2;
                        if( allocated + extra > 2097152 ) throw std::invalid_argument( "histogram limit exceeded" );
                        allocated += extra; lengths[context] = wanted;
                    }
                }
                if( operation == "compressed_u8" ) w.WriteCompressedU8( context, n );
                else if( operation == "compressed_u16" ) w.WriteCompressedU16( context, n );
                else w.WriteCompressedU32( context, n );
            }
            else if( operation == "align_byte" || operation == "align_4byte" || operation == "count" || operation == "block" )
            {
                fields( step, { "op" } );
                if( operation == "align_byte" ) w.AlignToByte();
                else if( operation == "align_4byte" ) w.AlignTo4Byte();
                else if( operation == "block" )
                {
                    auto b = w.GetDataBlock(); outputWords += b->GetData().size();
                    if( outputWords > 8388608 ) throw std::invalid_argument( "output word limit exceeded" );
                    block = outputBlock( *b );
                }
            }
            else throw std::invalid_argument( "unknown writer operation" );
            int32_t bits = 0; w.GetBitCount( bits );
            trace.push_back( JSON{ { "bits", bits }, { "block", block } } );
        }
    }
    else if( kind == "mesh" )
    {
        U3D::MESH mesh;
        for( const auto& step : steps )
        {
            auto operation = op( step ); JSON value;
            if( operation == "diffuse" || operation == "specular" || operation == "hash" )
            {
                fields( step, { "op", "color" } ); auto c = color( step.at( "color" ) );
                if( operation != "hash" && ( std::isnan( c.x() ) || std::isnan( c.y() ) || std::isnan( c.z() ) || std::isnan( c.w() ) ) )
                    throw std::invalid_argument( "NaN color key" );
                if( operation == "diffuse" ) value = mesh.GetOrAddUniqueDiffuseColor( c );
                else if( operation == "specular" ) value = mesh.GetOrAddUniqueSpecularColor( c );
                else value = std::hash<NCollection_Vec4<float>>{}( c );
            }
            else if( operation == "coords" || operation == "indices" )
            {
                fields( step, { "op", "count" } ); auto n = uint( step.at( "count" ) );
                if( n > 65536 ) throw std::invalid_argument( "mesh count limit" );
                if( operation == "coords" ) mesh.coords.resize( n, VECTOR3D( 0, 0, 0 ) );
                else mesh.coordIndices.resize( n );
                value = mesh.IsEmpty();
            }
            else throw std::invalid_argument( "unknown mesh operation" );
            outputWords += ( mesh.diffuse_colors.size() + mesh.specular_colors.size() ) * 4;
            if( outputWords > 8388608 ) throw std::invalid_argument( "output word limit exceeded" );
            trace.push_back( JSON{ { "value", value }, { "empty", mesh.IsEmpty() },
                { "diffuse", colorBits( mesh.diffuse_colors ) }, { "specular", colorBits( mesh.specular_colors ) } } );
        }
    }
    else if( kind == "writer_init" )
    {
        if( !steps.empty() ) throw std::invalid_argument( "writer_init has no steps" );
        U3D::WRITER writer( "" ); const auto& center = writer.GetCenter();
        return JSON{ { "center", { center.x, center.y, center.z } }, { "void", writer.GetMeshBoundingBox().IsVoid() } };
    }
    else throw std::invalid_argument( "unknown program kind" );
    return JSON{ { "steps", trace } };
}
}
void RegisterU3d( REGISTRY& registry )
{
    registry.Add( "pcbnew.exporters.u3d.application.pure.p001", "pcbnew/exporters/u3d/bit_stream_writer.cpp", run );
}
}
