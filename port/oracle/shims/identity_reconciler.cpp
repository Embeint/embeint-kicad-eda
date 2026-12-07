// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include <diff_merge/identity_reconciler.h>
#include <array>
#include <cstring>
#include <cmath>
#include <iomanip>
#include <limits>
#include <optional>
#include <sstream>

namespace oracle
{
using DESC = KICAD_DIFF::ITEM_DESCRIPTOR;
using RECONCILER = KICAD_DIFF::IDENTITY_RECONCILER;
static void Fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto name : names ) if( !v.contains( name ) ) throw std::invalid_argument( "unexpected fields" );
}
static const JSON& Array( const JSON& v, size_t limit, const char* message )
{
    if( !v.is_array() || v.size() > limit ) throw std::invalid_argument( message );
    return v;
}
static int64_t I64( const JSON& v, const char* message = "integer outside int64" )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT64_MAX ) )
        throw std::invalid_argument( message );
    return v.get<int64_t>();
}
static int I32( const JSON& v )
{
    const auto n = I64( v, "integer outside int32" );
    if( n < INT32_MIN || n > INT32_MAX ) throw std::invalid_argument( "integer outside int32" );
    return static_cast<int>( n );
}
static uint8_t Byte( const JSON& v )
{
    const auto n = I64( v, "byte outside uint8" );
    if( n < 0 || n > 255 ) throw std::invalid_argument( "byte outside uint8" );
    return static_cast<uint8_t>( n );
}
static bool Boolean( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected boolean" );
    return v.get<bool>();
}
static double Double( const JSON& v )
{
    if( !v.is_string() ) throw std::invalid_argument( "expected 16 hex float bits" );
    const auto s = v.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdefABCDEF" ) != std::string::npos )
        throw std::invalid_argument( "expected 16 hex float bits" );
    const uint64_t bits = std::stoull( s, nullptr, 16 );
    double result; std::memcpy( &result, &bits, 8 ); return result;
}
static std::string Bits( double value )
{
    uint64_t bits; std::memcpy( &bits, &value, 8 );
    std::ostringstream out; out << std::hex << std::setw( 16 ) << std::setfill( '0' ) << bits; return out.str();
}
static RECONCILER::CONFIG Config( const JSON& v )
{
    Fields( v, { "threshold", "similarity", "duplicates", "tolerance" } );
    RECONCILER::CONFIG out;
    out.similarityThreshold = Double( v.at( "threshold" ) );
    out.enableSimilarity = Boolean( v.at( "similarity" ) );
    out.detectDuplicates = Boolean( v.at( "duplicates" ) );
    const auto tolerance = I64( v.at( "tolerance" ), "tolerance outside uint32" );
    if( tolerance < 0 || static_cast<uint64_t>( tolerance ) > UINT32_MAX )
        throw std::invalid_argument( "tolerance outside uint32" );
    out.positionTolerance = static_cast<unsigned>( tolerance ); return out;
}
static JSON ConfigJSON( const RECONCILER::CONFIG& c )
{
    return { { "threshold", Bits( c.similarityThreshold ) }, { "similarity", c.enableSimilarity },
             { "duplicates", c.detectDuplicates }, { "tolerance", c.positionTolerance } };
}
static KIID_PATH Path( const JSON& v )
{
    KIID_PATH result;
    for( const auto& id : Array( v, 64, "expected at most 64 path elements" ) )
    {
        const auto& a = Array( id, 16, "expected 16 UUID bytes" );
        if( a.size() != 16 ) throw std::invalid_argument( "expected 16 UUID bytes" );
        std::array<uint8_t, 16> bytes{};
        for( size_t i = 0; i < 16; ++i ) bytes[i] = Byte( a.at( i ) );
        result.push_back( KIID::FromBytes( bytes ) );
    }
    return result;
}
static JSON PathJSON( const KIID_PATH& p )
{
    JSON result = JSON::array();
    for( const auto& id : p ) result.push_back( id.AsBytes() );
    return result;
}
struct BUDGET { size_t units = 1 << 20; size_t bytes = 1 << 20; size_t props = 4096; };
static void Spend( size_t& remaining, size_t count )
{
    if( count > remaining ) throw std::invalid_argument( "descriptor budget exceeded" );
    remaining -= count;
}
static wxString Wide( const JSON& v, BUDGET& budget )
{
    const auto& a = Array( v, 1024, "expected at most 1024 wide units" ); Spend( budget.units, a.size() );
    std::wstring units;
    for( const auto& n : a ) units.push_back( static_cast<wchar_t>( I32( n ) ) );
    return wxString( units.data(), units.size() );
}
static VECTOR2I Point( const JSON& v )
{
    const auto& a = Array( v, 2, "expected two coordinates" );
    if( a.size() != 2 ) throw std::invalid_argument( "expected two coordinates" );
    return VECTOR2I( I32( a.at( 0 ) ), I32( a.at( 1 ) ) );
}
static BOX2I Box( const JSON& v )
{
    BOX2I out;
    if( v.is_null() ) return out;
    Fields( v, { "origin", "size" } ); const auto origin = Point( v.at( "origin" ) );
    const auto& a = Array( v.at( "size" ), 2, "expected two sizes" );
    if( a.size() != 2 ) throw std::invalid_argument( "expected two sizes" );
    const VECTOR2L size( I64( a.at( 0 ) ), I64( a.at( 1 ) ) );
    // Store raw legal fields; construction must not eagerly Normalize/GetEnd.
    out.SetOrigin( origin ); out.SetSize( size ); return out;
}
static std::vector<DESC> Items( const JSON& v, BUDGET& budget )
{
    std::vector<DESC> result;
    for( const auto& item : Array( v, 256, "expected at most 256 descriptors" ) )
    {
        Fields( item, { "id", "type", "position", "bbox", "props" } );
        DESC out; out.id = Path( item.at( "id" ) ); out.type = Wide( item.at( "type" ), budget );
        out.position = Point( item.at( "position" ) ); out.bbox = Box( item.at( "bbox" ) );
        const auto& props = Array( item.at( "props" ), 128, "expected at most 128 properties" );
        Spend( budget.props, props.size() );
        for( const auto& prop : props )
        {
            Fields( prop, { "name", "value" } ); auto name = Wide( prop.at( "name" ), budget );
            const auto& a = Array( prop.at( "value" ), 4096, "expected at most 4096 bytes" ); Spend( budget.bytes, a.size() );
            std::string value; for( const auto& n : a ) value.push_back( static_cast<char>( Byte( n ) ) );
            out.keyProps.emplace_back( std::move( name ), std::move( value ) );
        }
        result.push_back( std::move( out ) );
    }
    return result;
}
static void CheckAdd( int32_t origin, int64_t size )
{
    int64_t result;
    if( __builtin_add_overflow( static_cast<int64_t>( origin ), size, &result ) )
        throw std::invalid_argument( "undefined bbox arithmetic" );
}
static void CheckNormalize( const BOX2I& box )
{
    const auto size = box.GetSize(); const auto origin = box.GetOrigin();
    for( const auto [p, s] : { std::pair<int32_t, int64_t>{ origin.y, size.y }, { origin.x, size.x } } )
    {
        if( s < 0 )
        {
            if( s == INT64_MIN ) throw std::invalid_argument( "undefined bbox arithmetic" );
            CheckAdd( p, s );
        }
    }
}
static bool PositionsClose( const VECTOR2I& a, const VECTOR2I& b, unsigned tolerance )
{
    return std::abs( static_cast<int64_t>( a.x ) - b.x ) <= tolerance
        && std::abs( static_cast<int64_t>( a.y ) - b.y ) <= tolerance;
}
static void CheckScore( const DESC& a, const DESC& b, const RECONCILER::CONFIG& c )
{
    if( a.type != b.type ) return;
    if( c.positionTolerance == 0 ) { CheckNormalize( a.bbox ); CheckNormalize( b.bbox ); }
    else if( PositionsClose( a.bbox.GetOrigin(), b.bbox.GetOrigin(), c.positionTolerance ) )
    {
        for( const auto* box : { &a.bbox, &b.bbox } )
        {
            const auto p = box->GetOrigin(); const auto s = box->GetSize(); CheckAdd( p.x, s.x ); CheckAdd( p.y, s.y );
        }
    }
}
static void CheckReconcile( const std::vector<DESC>& a, const std::vector<DESC>& b, const RECONCILER::CONFIG& c )
{
    if( !c.enableSimilarity ) return;
    // Guard only pairs that the actual source scores, without constructing a
    // reference result. First-seen indexing, duplicate erasure, direct matches
    // and the type buckets determine reachability of potentially undefined box math.
    auto index = [&]( const std::vector<DESC>& items )
    {
        std::map<KIID_PATH, const DESC*> out; std::set<KIID_PATH> duplicates;
        for( const auto& item : items ) if( !out.emplace( item.id, &item ).second && c.detectDuplicates ) duplicates.insert( item.id );
        for( const auto& id : duplicates ) out.erase( id ); return out;
    };
    auto ai = index( a ); auto bi = index( b ); std::set<KIID_PATH> direct;
    for( const auto& [id, item] : ai ) if( bi.count( id ) ) direct.insert( id );
    std::map<wxString, std::vector<const DESC*>> byType;
    for( const auto& [id, item] : bi ) if( !direct.count( id ) ) byType[item->type].push_back( item );
    for( const auto& [id, item] : ai )
    {
        if( direct.count( id ) ) continue;
        const auto it = byType.find( item->type ); if( it == byType.end() ) continue;
        for( const auto* other : it->second ) CheckScore( *item, *other, c );
    }
}
static JSON RunIdentity( const JSON& input )
{
    Fields( input, { "op", "config", "updates", "a", "b" } );
    if( !input.at( "op" ).is_string() ) throw std::invalid_argument( "expected operation" );
    const auto op = input.at( "op" ).get<std::string>();
    std::optional<RECONCILER> object;
    if( input.at( "config" ).is_null() ) object.emplace(); else object.emplace( Config( input.at( "config" ) ) );
    auto& reconciler = *object; JSON configs = JSON::array( { ConfigJSON( reconciler.GetConfig() ) } );
    for( const auto& c : Array( input.at( "updates" ), 16, "expected at most 16 config updates" ) )
    { reconciler.SetConfig( Config( c ) ); configs.push_back( ConfigJSON( reconciler.GetConfig() ) ); }
    BUDGET budget; const auto a = Items( input.at( "a" ), budget ); const auto b = Items( input.at( "b" ), budget );
    if( op == "score" )
    {
        if( a.size() != 1 || b.size() != 1 ) throw std::invalid_argument( "score needs one descriptor on each side" );
        CheckScore( a.front(), b.front(), reconciler.GetConfig() );
        return { { "configs", configs }, { "score", Bits( reconciler.ScoreSimilarity( a.front(), b.front() ) ) } };
    }
    if( op != "reconcile" ) throw std::invalid_argument( "unknown operation" );
    CheckReconcile( a, b, reconciler.GetConfig() ); const auto r = reconciler.Reconcile( a, b );
    auto pairs = []( const auto& map ) { JSON out = JSON::array(); for( const auto& [a, b] : map ) out.push_back( JSON::array( { PathJSON( a ), PathJSON( b ) } ) ); return out; };
    auto paths = []( const auto& values ) { JSON out = JSON::array(); for( const auto& p : values ) out.push_back( PathJSON( p ) ); return out; };
    return { { "configs", configs }, { "a_to_b", pairs( r.aToB ) }, { "b_to_a", pairs( r.bToA ) },
             { "a_only", paths( r.aOnly ) }, { "b_only", paths( r.bOnly ) }, { "duplicates_a", paths( r.duplicatesA ) },
             { "duplicates_b", paths( r.duplicatesB ) }, { "similarity_matches", r.similarityMatches } };
}
void RegisterIdentity( REGISTRY& registry )
{
    registry.Add( "common.diff_merge.application.thin.replacement.p001", "common/diff_merge/identity_reconciler.cpp", RunIdentity );
}
} // namespace oracle
