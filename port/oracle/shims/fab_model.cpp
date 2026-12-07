// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include <fab_model/fab_drill.h>
#include <fab_model/fab_sections.h>
#include <lseq.h>
#include <optional>
#include <utility>

namespace oracle
{
static void Fields( const JSON& value, std::initializer_list<const char*> names )
{
    if( !value.is_object() || value.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( const auto* name : names ) if( !value.contains( name ) ) throw std::invalid_argument( "unexpected fields" );
}
static int Int( const JSON& value )
{
    if( !value.is_number_integer() || ( value.is_number_unsigned() ? value.get<uint64_t>() > INT32_MAX
                           : value.get<int64_t>() < INT32_MIN || value.get<int64_t>() > INT32_MAX ) )
        throw std::invalid_argument( "integer outside int32" );
    return value.get<int>();
}
template<size_t... I>
static FAB::SECTION_SET List( const std::vector<FAB::SECTION>& values, std::index_sequence<I...> )
{
    // Instantiate the actual initializer_list constructor, including an empty list;
    // never replace its body with a harness loop calling Set.
    return FAB::SECTION_SET( std::initializer_list<FAB::SECTION>{ values[I]... } );
}
template<size_t N = 0>
static FAB::SECTION_SET FromList( const std::vector<FAB::SECTION>& values )
{
    if( values.size() == N ) return List( values, std::make_index_sequence<N>{} );
    if constexpr( N < 64 ) return FromList<N + 1>( values );
    throw std::invalid_argument( "expected at most 64 sections" );
}
static FAB::SECTION_SET Construct( const JSON& c )
{
    if( !c.is_object() || !c.contains( "kind" ) || !c.at( "kind" ).is_string() )
        throw std::invalid_argument( "expected constructor" );
    const auto kind = c.at( "kind" ).get<std::string>();
    if( kind == "default" ) { Fields( c, { "kind" } ); return FAB::SECTION_SET(); }
    if( kind == "bits" )
    {
        Fields( c, { "kind", "value" } ); const auto& v = c.at( "value" );
        if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
            throw std::invalid_argument( "bits outside uint64" );
        const FAB::SECTION_SET::BASE base( v.get<uint64_t>() );
        return FAB::SECTION_SET( base );
    }
    if( kind == "list" )
    {
        Fields( c, { "kind", "sections" } ); const auto& a = c.at( "sections" );
        if( !a.is_array() || a.size() > 64 ) throw std::invalid_argument( "expected at most 64 sections" );
        std::vector<FAB::SECTION> values;
        for( const auto& s : a ) values.push_back( static_cast<FAB::SECTION>( Int( s ) ) );
        return FromList( values );
    }
    throw std::invalid_argument( "unknown constructor" );
}
static JSON RunFabModel( const JSON& input )
{
    Fields( input, { "constructor", "ops" } );
    std::optional<FAB::SECTION_SET> object;
    try { object.emplace( Construct( input.at( "constructor" ) ) ); }
    catch( const std::out_of_range& e ) { return { { "constructor_exception", e.what() } }; }
    auto& set = *object;
    const auto& ops = input.at( "ops" );
    if( !ops.is_array() || ops.size() > 2048 ) throw std::invalid_argument( "expected at most 2048 operations" );
    const auto initial = set.to_ullong();
    std::optional<FAB::SECTION_SET> saved;
    JSON steps = JSON::array();
    for( const auto& op : ops )
    {
        if( !op.is_object() || !op.contains( "op" ) || !op.at( "op" ).is_string() )
            throw std::invalid_argument( "expected operation" );
        const auto tag = op.at( "op" ).get<std::string>();
        JSON out = JSON::object();
        try
        {
            if( tag == "bits" ) Fields( op, { "op" } );
            else if( tag == "save" ) { Fields( op, { "op" } ); saved.emplace( static_cast<const FAB::SECTION_SET::BASE&>( set ) ); }
            else if( tag == "saved" ) { Fields( op, { "op" } ); out["saved"] = saved ? JSON( saved->to_ullong() ) : JSON( nullptr ); }
            else if( tag == "contains" )
            {
                Fields( op, { "op", "section" } ); out["value"] = set.Contains( static_cast<FAB::SECTION>( Int( op.at( "section" ) ) ) );
            }
            else if( tag == "set" )
            {
                const bool hasOn = op.contains( "on" );
                Fields( op, hasOn ? std::initializer_list<const char*>{ "op", "section", "on" } : std::initializer_list<const char*>{ "op", "section" } );
                const auto section = static_cast<FAB::SECTION>( Int( op.at( "section" ) ) );
                if( hasOn && !op.at( "on" ).is_boolean() ) throw std::invalid_argument( "expected boolean" );
                FAB::SECTION_SET& result = hasOn ? set.Set( section, op.at( "on" ).get<bool>() ) : set.Set( section );
                out["same"] = &result == &set;
            }
            else if( tag == "drill" )
            {
                Fields( op, { "op", "layers", "start", "must_cut" } ); const auto& a = op.at( "layers" );
                if( !a.is_array() || a.size() > 4096 ) throw std::invalid_argument( "expected at most 4096 layers" );
                std::vector<PCB_LAYER_ID> layers;
                for( const auto& layer : a ) layers.push_back( static_cast<PCB_LAYER_ID>( Int( layer ) ) );
                const auto start = static_cast<PCB_LAYER_ID>( Int( op.at( "start" ) ) );
                const auto mustCut = static_cast<PCB_LAYER_ID>( Int( op.at( "must_cut" ) ) );
                LSEQ stack( layers.begin(), layers.end() );
                out["layer"] = static_cast<int>( FabBackdrillMustNotCut( stack, start, mustCut ) );
            }
            else throw std::invalid_argument( "unknown operation" );
        }
        catch( const std::out_of_range& e ) { out["exception"] = e.what(); }
        out["bits"] = set.to_ullong(); steps.push_back( std::move( out ) );
    }
    return { { "initial", initial }, { "steps", steps } };
}
void RegisterFabModel( REGISTRY& registry )
{
    registry.Add( "pcbnew.exporters.fab_model.application.pure.p001", "pcbnew/exporters/fab_model/fab_drill.cpp", RunFabModel );
}
} // namespace oracle
