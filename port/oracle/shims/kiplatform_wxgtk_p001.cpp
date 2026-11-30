// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned wayland-scanner output of libs/kiplatform/port/wxgtk: the interface tables of
// wayland-pointer-constraints-unstable-v1.c (compiled unchanged into this executable and linked
// against the system libwayland-client for wl_pointer_interface, wl_region_interface and
// wl_surface_interface) and the enums, macros and static inline wrappers of
// wayland-pointer-constraints-unstable-v1.h, compiled here unchanged against the system
// libwayland-client headers, as KiCad's ui.cpp compiles them (C++).
//
// The wrappers call five libwayland-client functions. No compositor is available and their
// behaviour belongs to that library, so this translation unit renames those five declarations
// (and so the wrappers' calls) to recording functions defined below; libwayland-client itself
// is never called. A recording function reports its arguments and answers from the request's
// `host` script. wl_proxy_marshal_flags reads its variadic arguments by the signature of the
// request's message in the wrapper's own interface table, as libwayland-client does from the
// proxy, so the reply shows the opcode, interface, version, flags and every argument exactly as
// the wrapper passed them. Objects are the addresses of eight adapter-owned objects (handles
// 0..7) or null; listener slots are two distinct never-called handlers per listener type or null.
// The listener pointer itself may be null: the wrappers forward it without reading it, and the
// recorder then reports a null implementation without reading any slot.
#define wl_proxy_set_user_data kiplatform_wxgtk_p001_wl_proxy_set_user_data
#define wl_proxy_get_user_data kiplatform_wxgtk_p001_wl_proxy_get_user_data
#define wl_proxy_get_version kiplatform_wxgtk_p001_wl_proxy_get_version
#define wl_proxy_marshal_flags kiplatform_wxgtk_p001_wl_proxy_marshal_flags
#define wl_proxy_add_listener kiplatform_wxgtk_p001_wl_proxy_add_listener
#include "wayland-pointer-constraints-unstable-v1.h"
#undef wl_proxy_set_user_data
#undef wl_proxy_get_user_data
#undef wl_proxy_get_version
#undef wl_proxy_marshal_flags
#undef wl_proxy_add_listener

#include "registry.h"
#include <cstdarg>
#include <cstdint>
#include <functional>
#include <initializer_list>
#include <limits>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* WXGTK_P001_UNIT = "libs.kiplatform.port.wxgtk.application.pure.p001";
constexpr int         OBJECT_COUNT = 8;

/// The objects a handle names; only their addresses are used.
struct OBJECT
{
    int id;
};

OBJECT g_objects[OBJECT_COUNT] = { { 0 }, { 1 }, { 2 }, { 3 }, { 4 }, { 5 }, { 6 }, { 7 } };

/// The scripted host of the current request.
struct HOST
{
    uint32_t                   version = 0;
    void*                      userData = nullptr;
    void*                      returns = nullptr;
    int                        listenerResult = 0;
    const struct wl_interface* request = nullptr; ///< the interface of the wrapper's proxy
    JSON*                      calls = nullptr;
};

HOST g_host;


void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields, const char* aPlace )
{
    bool ok = aInput.is_object() && aInput.size() == aFields.size();

    for( const char* field : aFields )
        ok = ok && aInput.contains( field );

    if( !ok )
    {
        if( *aPlace == '\0' )
            throw std::invalid_argument( "unexpected or missing field" );

        throw std::invalid_argument( std::string( "unexpected or missing field: " ) + aPlace );
    }
}


/// A JSON integer within [aMin, aMax]; -0 is an integer zero.
int64_t readInteger( const JSON& aValue, int64_t aMin, int64_t aMax, const std::string& aMessage )
{
    if( !aValue.is_number_integer() )
        throw std::invalid_argument( aMessage );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();

        if( aMax < 0 || number > static_cast<uint64_t>( aMax ) )
            throw std::invalid_argument( aMessage );

        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();

    if( number < aMin || number > aMax )
        throw std::invalid_argument( aMessage );

    return number;
}


uint32_t readU32( const JSON& aValue, const std::string& aName )
{
    return static_cast<uint32_t>( readInteger( aValue, 0, std::numeric_limits<uint32_t>::max(),
                                               "integer out of range: " + aName ) );
}


int32_t readI32( const JSON& aValue, const std::string& aName )
{
    return static_cast<int32_t>( readInteger( aValue, std::numeric_limits<int32_t>::min(),
                                              std::numeric_limits<int32_t>::max(),
                                              "integer out of range: " + aName ) );
}


void* readHandle( const JSON& aValue, const std::string& aName )
{
    if( aValue.is_null() )
        return nullptr;

    return &g_objects[readInteger( aValue, 0, OBJECT_COUNT - 1, "expected handle: " + aName )];
}


JSON handle( const void* aPointer )
{
    if( !aPointer )
        return nullptr;

    for( int i = 0; i < OBJECT_COUNT; ++i )
    {
        if( aPointer == &g_objects[i] )
            return i;
    }

    throw std::runtime_error( "pointer outside the adapter's objects" );
}


// Listener handlers. They are never called; distinct bodies keep their addresses distinct.
volatile int g_handlerSink = 0;

void LockedA( void*, struct zwp_locked_pointer_v1* ) { g_handlerSink = 1; }
void LockedB( void*, struct zwp_locked_pointer_v1* ) { g_handlerSink = 2; }
void ConfinedA( void*, struct zwp_confined_pointer_v1* ) { g_handlerSink = 3; }
void ConfinedB( void*, struct zwp_confined_pointer_v1* ) { g_handlerSink = 4; }

using SLOT = void ( * )( void );


template <typename HANDLER>
HANDLER readCallback( const JSON& aValue, const std::string& aName, HANDLER aA, HANDLER aB )
{
    if( aValue.is_null() )
        return nullptr;

    if( aValue.is_string() && aValue.get<std::string>() == "a" )
        return aA;

    if( aValue.is_string() && aValue.get<std::string>() == "b" )
        return aB;

    throw std::invalid_argument( "expected callback: " + aName );
}


JSON slot( SLOT aSlot )
{
    if( !aSlot )
        return nullptr;

    if( aSlot == reinterpret_cast<SLOT>( &LockedA ) || aSlot == reinterpret_cast<SLOT>( &ConfinedA ) )
        return "a";

    if( aSlot == reinterpret_cast<SLOT>( &LockedB ) || aSlot == reinterpret_cast<SLOT>( &ConfinedB ) )
        return "b";

    throw std::runtime_error( "listener slot outside the adapter's handlers" );
}


JSON interfaceSymbol( const struct wl_interface* aInterface )
{
    if( !aInterface )
        return nullptr;

    if( aInterface == &wl_pointer_interface )
        return "wl_pointer_interface";

    if( aInterface == &wl_region_interface )
        return "wl_region_interface";

    if( aInterface == &wl_surface_interface )
        return "wl_surface_interface";

    if( aInterface == &zwp_confined_pointer_v1_interface )
        return "zwp_confined_pointer_v1_interface";

    if( aInterface == &zwp_locked_pointer_v1_interface )
        return "zwp_locked_pointer_v1_interface";

    if( aInterface == &zwp_pointer_constraints_v1_interface )
        return "zwp_pointer_constraints_v1_interface";

    throw std::runtime_error( "unknown interface" );
}


void record( JSON aCall )
{
    if( !g_host.calls )
        throw std::runtime_error( "libwayland-client call outside a request" );

    g_host.calls->push_back( std::move( aCall ) );
}
} // namespace


// The renamed libwayland-client functions (declared extern "C" by wayland-client-core.h).

void kiplatform_wxgtk_p001_wl_proxy_set_user_data( struct wl_proxy* proxy, void* user_data )
{
    record( JSON{ { "function", "wl_proxy_set_user_data" },
                  { "proxy", handle( proxy ) },
                  { "user_data", handle( user_data ) } } );
}


void* kiplatform_wxgtk_p001_wl_proxy_get_user_data( struct wl_proxy* proxy )
{
    record( JSON{ { "function", "wl_proxy_get_user_data" }, { "proxy", handle( proxy ) } } );
    return g_host.userData;
}


uint32_t kiplatform_wxgtk_p001_wl_proxy_get_version( struct wl_proxy* proxy )
{
    record( JSON{ { "function", "wl_proxy_get_version" }, { "proxy", handle( proxy ) } } );
    return g_host.version;
}


struct wl_proxy* kiplatform_wxgtk_p001_wl_proxy_marshal_flags( struct wl_proxy* proxy, uint32_t opcode,
                                                               const struct wl_interface* interface,
                                                               uint32_t version, uint32_t flags, ... )
{
    const struct wl_interface* request = g_host.request;

    if( !request || opcode >= static_cast<uint32_t>( request->method_count ) )
        throw std::runtime_error( "opcode outside the proxy's interface" );

    // Read every variadic argument first, with the kinds libwayland-client's
    // wl_argument_from_va_list reads for these signatures; encode them after va_end.
    struct ARGUMENT
    {
        char        kind;
        const void* pointer;
        int64_t     number;
    };

    std::vector<ARGUMENT> raw;
    bool                  foreign = false;
    va_list               ap;
    va_start( ap, flags );

    for( const char* c = request->methods[opcode].signature; *c && !foreign; ++c )
    {
        switch( *c )
        {
        case 'n':
        case 'o': raw.push_back( { *c, va_arg( ap, void* ), 0 } ); break;
        case 'u': raw.push_back( { *c, nullptr, va_arg( ap, uint32_t ) } ); break;
        case 'f': raw.push_back( { *c, nullptr, va_arg( ap, wl_fixed_t ) } ); break;
        case '?': break;
        default: foreign = !( *c >= '0' && *c <= '9' ); break;
        }
    }

    va_end( ap );

    if( foreign )
        throw std::runtime_error( "argument kind outside this protocol" );

    JSON args = JSON::array();

    for( const ARGUMENT& argument : raw )
    {
        switch( argument.kind )
        {
        case 'n': args.push_back( JSON::array( { "new_id", handle( argument.pointer ) } ) ); break;
        case 'o': args.push_back( JSON::array( { "object", handle( argument.pointer ) } ) ); break;
        case 'u': args.push_back( JSON::array( { "uint", argument.number } ) ); break;
        default: args.push_back( JSON::array( { "fixed", argument.number } ) ); break;
        }
    }

    record( JSON{ { "function", "wl_proxy_marshal_flags" },
                  { "proxy", handle( proxy ) },
                  { "opcode", opcode },
                  { "interface", interfaceSymbol( interface ) },
                  { "version", version },
                  { "flags", flags },
                  { "args", std::move( args ) } } );
    return static_cast<struct wl_proxy*>( g_host.returns );
}


int kiplatform_wxgtk_p001_wl_proxy_add_listener( struct wl_proxy* proxy, void ( **implementation )( void ),
                                                 void* data )
{
    const struct wl_interface* request = g_host.request;

    if( !request )
        throw std::runtime_error( "listener without an interface" );

    // libwayland-client dispatches event i through implementation[i]. A null implementation
    // (a null listener pointer) is recorded as null; no slot is read through it.
    JSON slots = nullptr;

    if( implementation )
    {
        slots = JSON::array();

        for( int i = 0; i < request->event_count; ++i )
            slots.push_back( slot( implementation[i] ) );
    }

    record( JSON{ { "function", "wl_proxy_add_listener" },
                  { "proxy", handle( proxy ) },
                  { "implementation", std::move( slots ) },
                  { "data", handle( data ) } } );
    return g_host.listenerResult;
}


namespace
{
size_t argumentCount( const char* aSignature )
{
    size_t count = 0;

    for( const char* c = aSignature; *c; ++c )
    {
        if( *c != '?' && !( *c >= '0' && *c <= '9' ) )
            ++count;
    }

    return count;
}


const struct wl_interface* const* g_typesBase = nullptr;


JSON messages( const struct wl_message* aMessages, int aCount )
{
    if( !aMessages )
        return nullptr;

    JSON list = JSON::array();

    for( int i = 0; i < aCount; ++i )
    {
        const struct wl_message& message = aMessages[i];
        JSON                     types = JSON::array();

        for( size_t j = 0; j < argumentCount( message.signature ); ++j )
            types.push_back( interfaceSymbol( message.types[j] ) );

        list.push_back( JSON{ { "name", message.name },
                              { "signature", message.signature },
                              { "types_offset", message.types - g_typesBase },
                              { "types", std::move( types ) } } );
    }

    return list;
}


JSON tables()
{
    const struct wl_interface* interfaces[] = { &zwp_pointer_constraints_v1_interface,
                                                &zwp_locked_pointer_v1_interface,
                                                &zwp_confined_pointer_v1_interface };

    // Every types pointer points into the file's static pointer_constraints_unstable_v1_types;
    // its first element is the lowest one any message uses.
    g_typesBase = nullptr;
    std::less<const struct wl_interface* const*> before;
    auto lowest = [&]( const struct wl_message* aList, int aCount )
    {
        for( int i = 0; aList && i < aCount; ++i )
        {
            if( !g_typesBase || before( aList[i].types, g_typesBase ) )
                g_typesBase = aList[i].types;
        }
    };

    for( const struct wl_interface* interface : interfaces )
    {
        lowest( interface->methods, interface->method_count );
        lowest( interface->events, interface->event_count );
    }

    JSON result = JSON::array();

    for( const struct wl_interface* interface : interfaces )
    {
        result.push_back( JSON{ { "symbol", interfaceSymbol( interface ) },
                                { "name", interface->name },
                                { "version", interface->version },
                                { "method_count", interface->method_count },
                                { "methods", messages( interface->methods, interface->method_count ) },
                                { "event_count", interface->event_count },
                                { "events", messages( interface->events, interface->event_count ) } } );
    }

    return JSON{ { "interfaces", std::move( result ) } };
}


JSON constants()
{
    return JSON{
        { "enums",
          { { "ZWP_POINTER_CONSTRAINTS_V1_ERROR_ALREADY_CONSTRAINED",
              ZWP_POINTER_CONSTRAINTS_V1_ERROR_ALREADY_CONSTRAINED },
            { "ZWP_POINTER_CONSTRAINTS_V1_LIFETIME_ONESHOT", ZWP_POINTER_CONSTRAINTS_V1_LIFETIME_ONESHOT },
            { "ZWP_POINTER_CONSTRAINTS_V1_LIFETIME_PERSISTENT",
              ZWP_POINTER_CONSTRAINTS_V1_LIFETIME_PERSISTENT } } },
        { "macros",
          { { "ZWP_POINTER_CONSTRAINTS_V1_DESTROY", ZWP_POINTER_CONSTRAINTS_V1_DESTROY },
            { "ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER", ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER },
            { "ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER", ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER },
            { "ZWP_POINTER_CONSTRAINTS_V1_DESTROY_SINCE_VERSION",
              ZWP_POINTER_CONSTRAINTS_V1_DESTROY_SINCE_VERSION },
            { "ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER_SINCE_VERSION",
              ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER_SINCE_VERSION },
            { "ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER_SINCE_VERSION",
              ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER_SINCE_VERSION },
            { "ZWP_LOCKED_POINTER_V1_DESTROY", ZWP_LOCKED_POINTER_V1_DESTROY },
            { "ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT", ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT },
            { "ZWP_LOCKED_POINTER_V1_SET_REGION", ZWP_LOCKED_POINTER_V1_SET_REGION },
            { "ZWP_LOCKED_POINTER_V1_LOCKED_SINCE_VERSION", ZWP_LOCKED_POINTER_V1_LOCKED_SINCE_VERSION },
            { "ZWP_LOCKED_POINTER_V1_UNLOCKED_SINCE_VERSION", ZWP_LOCKED_POINTER_V1_UNLOCKED_SINCE_VERSION },
            { "ZWP_LOCKED_POINTER_V1_DESTROY_SINCE_VERSION", ZWP_LOCKED_POINTER_V1_DESTROY_SINCE_VERSION },
            { "ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT_SINCE_VERSION",
              ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT_SINCE_VERSION },
            { "ZWP_LOCKED_POINTER_V1_SET_REGION_SINCE_VERSION", ZWP_LOCKED_POINTER_V1_SET_REGION_SINCE_VERSION },
            { "ZWP_CONFINED_POINTER_V1_DESTROY", ZWP_CONFINED_POINTER_V1_DESTROY },
            { "ZWP_CONFINED_POINTER_V1_SET_REGION", ZWP_CONFINED_POINTER_V1_SET_REGION },
            { "ZWP_CONFINED_POINTER_V1_CONFINED_SINCE_VERSION", ZWP_CONFINED_POINTER_V1_CONFINED_SINCE_VERSION },
            { "ZWP_CONFINED_POINTER_V1_UNCONFINED_SINCE_VERSION",
              ZWP_CONFINED_POINTER_V1_UNCONFINED_SINCE_VERSION },
            { "ZWP_CONFINED_POINTER_V1_DESTROY_SINCE_VERSION", ZWP_CONFINED_POINTER_V1_DESTROY_SINCE_VERSION },
            { "ZWP_CONFINED_POINTER_V1_SET_REGION_SINCE_VERSION",
              ZWP_CONFINED_POINTER_V1_SET_REGION_SINCE_VERSION } } }
    };
}


/// Clears the scripted host when a request ends, however it ends.
struct HOST_SCOPE
{
    HOST_SCOPE( const HOST& aHost ) { g_host = aHost; }
    ~HOST_SCOPE() { g_host = HOST(); }
    HOST_SCOPE( const HOST_SCOPE& ) = delete;
    HOST_SCOPE& operator=( const HOST_SCOPE& ) = delete;
};


HOST readHost( const JSON& aValue, const struct wl_interface* aRequest, JSON& aCalls )
{
    checkKeys( aValue, { "version", "user_data", "returns", "listener_result" }, "host" );
    HOST host;
    host.version = readU32( aValue.at( "version" ), "host.version" );
    host.userData = readHandle( aValue.at( "user_data" ), "host.user_data" );
    host.returns = readHandle( aValue.at( "returns" ), "host.returns" );
    host.listenerResult = readI32( aValue.at( "listener_result" ), "host.listener_result" );
    host.request = aRequest;
    host.calls = &aCalls;
    return host;
}


template <typename OBJECT_T>
OBJECT_T* object( const JSON& aInput, const char* aName )
{
    return static_cast<OBJECT_T*>( readHandle( aInput.at( aName ), aName ) );
}


/// A wrapper operation: the C function's name, its own proxy's interface and the request
/// fields after op (host follows).
JSON wrapper( const std::string& aOp, const JSON& aInput )
{
    JSON calls = JSON::array();
    JSON result;

#define WXGTK_P001_KEYS( ... ) checkKeys( aInput, { "op", __VA_ARGS__, "host" }, "" )
#define WXGTK_P001_HOST( iface ) HOST_SCOPE scope( readHost( aInput.at( "host" ), &iface, calls ) )

    // zwp_pointer_constraints_v1
    if( aOp == "zwp_pointer_constraints_v1_set_user_data" )
    {
        WXGTK_P001_KEYS( "proxy", "user_data" );
        auto* p = object<struct zwp_pointer_constraints_v1>( aInput, "proxy" );
        void* u = readHandle( aInput.at( "user_data" ), "user_data" );
        WXGTK_P001_HOST( zwp_pointer_constraints_v1_interface );
        zwp_pointer_constraints_v1_set_user_data( p, u );
    }
    else if( aOp == "zwp_pointer_constraints_v1_get_user_data" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_pointer_constraints_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_pointer_constraints_v1_interface );
        result["returned"] = handle( zwp_pointer_constraints_v1_get_user_data( p ) );
    }
    else if( aOp == "zwp_pointer_constraints_v1_get_version" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_pointer_constraints_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_pointer_constraints_v1_interface );
        result["returned"] = zwp_pointer_constraints_v1_get_version( p );
    }
    else if( aOp == "zwp_pointer_constraints_v1_destroy" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_pointer_constraints_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_pointer_constraints_v1_interface );
        zwp_pointer_constraints_v1_destroy( p );
    }
    else if( aOp == "zwp_pointer_constraints_v1_lock_pointer"
             || aOp == "zwp_pointer_constraints_v1_confine_pointer" )
    {
        WXGTK_P001_KEYS( "proxy", "surface", "pointer", "region", "lifetime" );
        auto*          p = object<struct zwp_pointer_constraints_v1>( aInput, "proxy" );
        auto*          surface = object<struct wl_surface>( aInput, "surface" );
        auto*          pointer = object<struct wl_pointer>( aInput, "pointer" );
        auto*          region = object<struct wl_region>( aInput, "region" );
        const uint32_t lifetime = readU32( aInput.at( "lifetime" ), "lifetime" );
        WXGTK_P001_HOST( zwp_pointer_constraints_v1_interface );

        if( aOp == "zwp_pointer_constraints_v1_lock_pointer" )
            result["returned"] = handle( zwp_pointer_constraints_v1_lock_pointer( p, surface, pointer, region, lifetime ) );
        else
            result["returned"] = handle( zwp_pointer_constraints_v1_confine_pointer( p, surface, pointer, region, lifetime ) );
    }
    // zwp_locked_pointer_v1
    else if( aOp == "zwp_locked_pointer_v1_add_listener" )
    {
        WXGTK_P001_KEYS( "proxy", "listener", "data" );
        auto*       p = object<struct zwp_locked_pointer_v1>( aInput, "proxy" );
        const JSON& value = aInput.at( "listener" );
        // `listener: null` is the null listener pointer, passed to the wrapper unchanged.
        struct zwp_locked_pointer_v1_listener        listener = {};
        const struct zwp_locked_pointer_v1_listener* listenerPtr = nullptr;

        if( !value.is_null() )
        {
            checkKeys( value, { "locked", "unlocked" }, "listener" );
            listener.locked = readCallback( value.at( "locked" ), "listener.locked", &LockedA, &LockedB );
            listener.unlocked = readCallback( value.at( "unlocked" ), "listener.unlocked", &LockedA, &LockedB );
            listenerPtr = &listener;
        }

        void* data = readHandle( aInput.at( "data" ), "data" );
        WXGTK_P001_HOST( zwp_locked_pointer_v1_interface );
        result["returned"] = zwp_locked_pointer_v1_add_listener( p, listenerPtr, data );
    }
    else if( aOp == "zwp_locked_pointer_v1_set_user_data" )
    {
        WXGTK_P001_KEYS( "proxy", "user_data" );
        auto* p = object<struct zwp_locked_pointer_v1>( aInput, "proxy" );
        void* u = readHandle( aInput.at( "user_data" ), "user_data" );
        WXGTK_P001_HOST( zwp_locked_pointer_v1_interface );
        zwp_locked_pointer_v1_set_user_data( p, u );
    }
    else if( aOp == "zwp_locked_pointer_v1_get_user_data" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_locked_pointer_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_locked_pointer_v1_interface );
        result["returned"] = handle( zwp_locked_pointer_v1_get_user_data( p ) );
    }
    else if( aOp == "zwp_locked_pointer_v1_get_version" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_locked_pointer_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_locked_pointer_v1_interface );
        result["returned"] = zwp_locked_pointer_v1_get_version( p );
    }
    else if( aOp == "zwp_locked_pointer_v1_destroy" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_locked_pointer_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_locked_pointer_v1_interface );
        zwp_locked_pointer_v1_destroy( p );
    }
    else if( aOp == "zwp_locked_pointer_v1_set_cursor_position_hint" )
    {
        WXGTK_P001_KEYS( "proxy", "surface_x", "surface_y" );
        auto*            p = object<struct zwp_locked_pointer_v1>( aInput, "proxy" );
        const wl_fixed_t x = readI32( aInput.at( "surface_x" ), "surface_x" );
        const wl_fixed_t y = readI32( aInput.at( "surface_y" ), "surface_y" );
        WXGTK_P001_HOST( zwp_locked_pointer_v1_interface );
        zwp_locked_pointer_v1_set_cursor_position_hint( p, x, y );
    }
    else if( aOp == "zwp_locked_pointer_v1_set_region" )
    {
        WXGTK_P001_KEYS( "proxy", "region" );
        auto* p = object<struct zwp_locked_pointer_v1>( aInput, "proxy" );
        auto* region = object<struct wl_region>( aInput, "region" );
        WXGTK_P001_HOST( zwp_locked_pointer_v1_interface );
        zwp_locked_pointer_v1_set_region( p, region );
    }
    // zwp_confined_pointer_v1
    else if( aOp == "zwp_confined_pointer_v1_add_listener" )
    {
        WXGTK_P001_KEYS( "proxy", "listener", "data" );
        auto*       p = object<struct zwp_confined_pointer_v1>( aInput, "proxy" );
        const JSON& value = aInput.at( "listener" );
        // `listener: null` is the null listener pointer, passed to the wrapper unchanged.
        struct zwp_confined_pointer_v1_listener        listener = {};
        const struct zwp_confined_pointer_v1_listener* listenerPtr = nullptr;

        if( !value.is_null() )
        {
            checkKeys( value, { "confined", "unconfined" }, "listener" );
            listener.confined = readCallback( value.at( "confined" ), "listener.confined", &ConfinedA, &ConfinedB );
            listener.unconfined =
                    readCallback( value.at( "unconfined" ), "listener.unconfined", &ConfinedA, &ConfinedB );
            listenerPtr = &listener;
        }

        void* data = readHandle( aInput.at( "data" ), "data" );
        WXGTK_P001_HOST( zwp_confined_pointer_v1_interface );
        result["returned"] = zwp_confined_pointer_v1_add_listener( p, listenerPtr, data );
    }
    else if( aOp == "zwp_confined_pointer_v1_set_user_data" )
    {
        WXGTK_P001_KEYS( "proxy", "user_data" );
        auto* p = object<struct zwp_confined_pointer_v1>( aInput, "proxy" );
        void* u = readHandle( aInput.at( "user_data" ), "user_data" );
        WXGTK_P001_HOST( zwp_confined_pointer_v1_interface );
        zwp_confined_pointer_v1_set_user_data( p, u );
    }
    else if( aOp == "zwp_confined_pointer_v1_get_user_data" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_confined_pointer_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_confined_pointer_v1_interface );
        result["returned"] = handle( zwp_confined_pointer_v1_get_user_data( p ) );
    }
    else if( aOp == "zwp_confined_pointer_v1_get_version" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_confined_pointer_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_confined_pointer_v1_interface );
        result["returned"] = zwp_confined_pointer_v1_get_version( p );
    }
    else if( aOp == "zwp_confined_pointer_v1_destroy" )
    {
        WXGTK_P001_KEYS( "proxy" );
        auto* p = object<struct zwp_confined_pointer_v1>( aInput, "proxy" );
        WXGTK_P001_HOST( zwp_confined_pointer_v1_interface );
        zwp_confined_pointer_v1_destroy( p );
    }
    else if( aOp == "zwp_confined_pointer_v1_set_region" )
    {
        WXGTK_P001_KEYS( "proxy", "region" );
        auto* p = object<struct zwp_confined_pointer_v1>( aInput, "proxy" );
        auto* region = object<struct wl_region>( aInput, "region" );
        WXGTK_P001_HOST( zwp_confined_pointer_v1_interface );
        zwp_confined_pointer_v1_set_region( p, region );
    }
    else
    {
        throw std::invalid_argument( "unknown operation" );
    }

#undef WXGTK_P001_KEYS
#undef WXGTK_P001_HOST

    result["calls"] = std::move( calls );
    return result;
}


JSON run( const JSON& aInput )
{
    if( !aInput.contains( "op" ) || !aInput.at( "op" ).is_string() )
        throw std::invalid_argument( "expected string: op" );

    const std::string op = aInput.at( "op" ).get<std::string>();

    if( op == "tables" )
    {
        checkKeys( aInput, { "op" }, "" );
        return tables();
    }

    if( op == "constants" )
    {
        checkKeys( aInput, { "op" }, "" );
        return constants();
    }

    return wrapper( op, aInput );
}
} // namespace


namespace oracle
{
void RegisterKiplatformWxgtkP001( REGISTRY& aRegistry )
{
    aRegistry.Add( WXGTK_P001_UNIT, "libs/kiplatform/port/wxgtk/wayland-pointer-constraints-unstable-v1.h",
                   run );
}
} // namespace oracle
