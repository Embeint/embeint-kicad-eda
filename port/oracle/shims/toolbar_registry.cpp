// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include "isolation.h"
#include <tool/ui/toolbar_context_menu_registry.h>
#include <tool/action_menu.h>
#include <array>
#include <limits>
namespace oracle
{
using R = TOOLBAR_CONTEXT_MENU_REGISTRY;
using F = R::MENU_FACTORY;
static void Fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto n : names ) if( !v.contains( n ) ) throw std::invalid_argument( "unexpected fields" );
}
static uint32_t Number( const JSON& v, uint32_t max, const char* message )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned()
        ? v.get<uint64_t>() > max : v.get<int64_t>() < 0 || uint64_t( v.get<int64_t>() ) > max ) )
        throw std::invalid_argument( message );
    return v.get<uint32_t>();
}
static bool Bool( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected boolean" );
    return v.get<bool>();
}
static size_t Slot( const JSON& v ) { return Number( v, 31, "slot outside 0..31" ); }
static std::string Key( const JSON& v )
{
    if( !v.is_array() || v.size() > 128 ) throw std::invalid_argument( "expected at most 128 key bytes" );
    std::string out;
    for( const auto& b : v ) out.push_back( static_cast<char>( Number( b, 255, "key byte outside uint8" ) ) );
    return out;
}
struct FACTORY
{
    uint32_t tag = 0, counter = 0;
    bool copyThrows = false, callThrows = false;
    JSON* trace = nullptr;
    FACTORY() = default;
    FACTORY( FACTORY&& ) = default;
    FACTORY( const FACTORY& rhs ) : tag( rhs.tag ), counter( rhs.counter ),
        copyThrows( rhs.copyThrows ), callThrows( rhs.callThrows ), trace( rhs.trace )
    {
        if( copyThrows ) throw std::runtime_error( "copy" );
    }
    std::unique_ptr<ACTION_MENU> operator()( TOOL_MANAGER* )
    {
        ++counter;
        trace->push_back( JSON::array( { tag, counter } ) );
        if( callThrows ) throw std::runtime_error( "call" );
        return nullptr;
    }
};
static F Factory( const JSON& v, JSON* trace )
{
    if( v.is_null() ) return nullptr;
    Fields( v, { "tag", "counter", "copy_throws", "call_throws" } );
    FACTORY f;
    f.tag = Number( v.at( "tag" ), UINT32_MAX, "integer outside uint32" );
    f.counter = Number( v.at( "counter" ), UINT32_MAX, "integer outside uint32" );
    f.copyThrows = Bool( v.at( "copy_throws" ) );
    f.callThrows = Bool( v.at( "call_throws" ) );
    f.trace = trace;
    return F( std::move( f ) );
}
static JSON Snapshot( const F& f )
{
    const auto* value = f.target<FACTORY>();
    if( !value ) return nullptr;
    return JSON{ { "tag", value->tag }, { "counter", value->counter },
                 { "copy_throws", value->copyThrows }, { "call_throws", value->callThrows } };
}
static JSON Run( const JSON& input )
{
    Fields( input, { "ops" } );
    const auto& ops = input.at( "ops" );
    if( !ops.is_array() || ops.size() > 256 ) throw std::invalid_argument( "expected at most 256 operations" );
    for( const auto& op : ops )
    {
        if( !op.is_object() || !op.contains( "op" ) || !op.at( "op" ).is_string() )
            throw std::invalid_argument( "expected operation" );
        const auto name = op.at( "op" ).get<std::string>();
        if( name == "register" )
        { Fields( op, { "op", "group", "key", "factory" } ); Bool( op.at( "group" ) ); Key( op.at( "key" ) ); Factory( op.at( "factory" ), nullptr ); }
        else if( name == "get" )
        { Fields( op, { "op", "group", "key", "slot" } ); Bool( op.at( "group" ) ); Key( op.at( "key" ) ); Slot( op.at( "slot" ) ); }
        else if( name == "clone" )
        { Fields( op, { "op", "from", "to" } ); Slot( op.at( "from" ) ); Slot( op.at( "to" ) ); }
        else if( name == "call" || name == "clear" )
        { Fields( op, { "op", "slot" } ); Slot( op.at( "slot" ) ); }
        else throw std::invalid_argument( "unknown operation" );
    }
    std::array<F, 32> slots;
    JSON results = JSON::array(), trace = JSON::array();
    for( const auto& op : ops )
    {
        try
        {
            const auto name = op.at( "op" ).get<std::string>();
            if( name == "register" )
            {
                const auto key = Key( op.at( "key" ) );
                F f = Factory( op.at( "factory" ), &trace );
                if( Bool( op.at( "group" ) ) ) R::RegisterGroupMenuFactory( key, std::move( f ) );
                else R::RegisterMenuFactory( key, std::move( f ) );
                results.push_back( JSON{ { "kind", "registered" } } );
            }
            else if( name == "get" )
            {
                const auto key = Key( op.at( "key" ) );
                F f = Bool( op.at( "group" ) ) ? R::GetGroupMenuFactory( key ) : R::GetMenuFactory( key );
                const bool present = bool( f );
                slots.at( Slot( op.at( "slot" ) ) ) = std::move( f );
                results.push_back( JSON{ { "kind", "lookup" }, { "present", present } } );
            }
            else if( name == "clone" )
            {
                F copy = slots.at( Slot( op.at( "from" ) ) );
                slots.at( Slot( op.at( "to" ) ) ) = std::move( copy );
                results.push_back( JSON{ { "kind", "copied" } } );
            }
            else if( name == "call" )
            {
                auto& f = slots.at( Slot( op.at( "slot" ) ) );
                const auto menu = f( nullptr );
                const auto* value = f.target<FACTORY>();
                results.push_back( JSON{ { "kind", "call" }, { "tag", value->tag },
                    { "counter", value->counter }, { "null_menu", menu == nullptr } } );
            }
            else
            { slots.at( Slot( op.at( "slot" ) ) ) = nullptr; results.push_back( JSON{ { "kind", "cleared" } } ); }
        }
        catch( const std::bad_function_call& ) { results.push_back( JSON{ { "kind", "exception" }, { "what", "bad_function_call" } } ); }
        catch( const std::runtime_error& e ) { results.push_back( JSON{ { "kind", "exception" }, { "what", e.what() } } ); }
    }
    JSON snapshots = JSON::array();
    for( const auto& f : slots ) snapshots.push_back( Snapshot( f ) );
    return JSON{ { "results", results }, { "trace", trace }, { "slots", snapshots } };
}
void RegisterToolbarRegistry( REGISTRY& registry )
{
    registry.Add( "common.tool.ui.application.pure.p001", "common/tool/ui/toolbar_context_menu_registry.cpp",
        []( const JSON& input ) { return RunIsolated( [&]() { return Run( input ); } ); } );
}
} // namespace oracle
