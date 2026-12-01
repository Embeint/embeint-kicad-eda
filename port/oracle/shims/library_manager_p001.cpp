// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.libraries.application.ui.p001: the inline bodies, implicitly
// defined special members and class layouts of the pinned include/libraries/library_manager.h.
//
// LOAD_STATUS values, LIB_STATUS, LIB_SOURCE (with its defaulted operator==) and LIB_DATA are the
// header's own types, default-constructed and scripted through their public members, copies and
// moves. A LIB_DATA plugin is ORACLE_PLUGIN, an IO_BASE subclass defined here that records its
// name when destroyed; IO_BASE's vtable is the genuine pinned common/io/io_base.cpp of the
// io-base-reference archive. A LIB_DATA row points at one of four genuine default
// LIBRARY_TABLE_ROW objects, and an owner at one of two genuine adapters; a reply names a stored
// pointer by its index.
//
// LIBRARY_MANAGER and LIBRARY_MANAGER_ADAPTER have no inline constructor: they are built with the
// genuine constructors of the unchanged pinned common/libraries/library_manager.cpp
// (library-manager-reference archive), and LIBRARY_MANAGER_ADAPTER's vtable is emitted there with
// its destructor. The adapter is ORACLE_ADAPTER, a subclass whose LoadOne records the LIB_DATA
// it receives and returns the scripted status; it overrides neither CheckLibrary,
// SupportsConfigurationDialog nor ShowConfigurationDialog, so every call through a
// LIBRARY_MANAGER_ADAPTER& runs the header's inline body. Its other pure virtual members are never
// called and fail closed. The "manager"/"manager_fixture" and "adapter"/"adapter_fixture"
// operations are the same here; the Rust port defers the constructors in the first and uses a
// constructor stand-in in the second.
//
// No request reaches undefined behaviour. Requests outside the language (a slot that does not
// exist, too many slots, a self move assignment, releasing a lock none holds) are refused as
// invalid input before anything runs or at the call that names them. rust/kicad-library-manager-shim
// mirrors this file's validation order and messages.
#include "registry.h"
#include <libraries/library_manager.h>
#include <project.h>
#include <wx/string.h>
#include <array>
#include <climits>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <memory>
#include <mutex>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#if !wxUSE_UNICODE_WCHAR
#error "texts are modelled on the wchar_t wxString build"
#endif

static_assert( sizeof( wchar_t ) == 4 && WCHAR_MIN < 0, "texts are signed 32-bit wchar_t units" );
static_assert( sizeof( LOAD_STATUS ) == sizeof( int ), "LOAD_STATUS has the underlying type int" );
static_assert( sizeof( size_t ) == sizeof( uint64_t ), "LIB_DATA::file_stamp is 64-bit" );

namespace
{
using oracle::JSON;
constexpr const char* LIBRARY_MANAGER_UNIT = "include.libraries.application.ui.p001";
constexpr size_t      MAX_UNITS = 4096;
constexpr size_t      MAX_CALLS = 64;
constexpr size_t      MAX_SLOTS = 8;
constexpr int64_t     ROW_COUNT = 4;
constexpr int64_t     OWNER_COUNT = 2;

[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


/// An object with exactly the given fields.
void Keys( const JSON& aValue, std::initializer_list<const char*> aFields )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    if( aValue.size() != aFields.size() )
        Fail( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aValue.contains( field ) )
            Fail( "unexpected or missing field" );
    }
}


std::string Text( const JSON& aValue, const char* aField )
{
    if( !aValue.contains( aField ) || !aValue.at( aField ).is_string() )
        Fail( std::string( "expected string: " ) + aField );

    return aValue.at( aField ).get<std::string>();
}


bool Bool( const JSON& aValue, const char* aField )
{
    if( !aValue.is_boolean() )
        Fail( std::string( "expected bool: " ) + aField );

    return aValue.get<bool>();
}


int64_t Integer( const JSON& aValue, int64_t aMin, int64_t aMax, const std::string& aMessage )
{
    if( !aValue.is_number_integer() )
        Fail( aMessage );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();

        if( aMax < 0 || number > static_cast<uint64_t>( aMax ) )
            Fail( aMessage );

        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();

    if( number < aMin || number > aMax )
        Fail( aMessage );

    return number;
}


int Int( const JSON& aValue, const char* aField )
{
    return static_cast<int>(
            Integer( aValue, INT_MIN, INT_MAX, std::string( "expected int: " ) + aField ) );
}


uint64_t Uint64( const JSON& aValue, const char* aField )
{
    if( !aValue.is_number_unsigned() )
        Fail( std::string( "expected uint64: " ) + aField );

    return aValue.get<uint64_t>();
}


/// An index in [0, aCount), or null when aNullable.
std::optional<int64_t> Index( const JSON& aValue, int64_t aCount, bool aNullable,
                              const char* aField )
{
    if( aNullable && aValue.is_null() )
        return std::nullopt;

    return Integer( aValue, 0, aCount - 1, std::string( "expected " ) + aField );
}


std::vector<wchar_t> Units( const JSON& aValue, const char* aField )
{
    if( !aValue.is_array() || aValue.size() > MAX_UNITS )
        Fail( std::string( "expected units: " ) + aField );

    std::vector<wchar_t> units;

    for( const JSON& unit : aValue )
    {
        units.push_back( static_cast<wchar_t>(
                Integer( unit, INT_MIN, INT_MAX, std::string( "integer out of range: " ) + aField ) ) );
    }

    return units;
}


/// wxString( const wchar_t*, size_t ): every unit, embedded NULs included.
wxString WxText( const std::vector<wchar_t>& aUnits )
{
    return wxString( aUnits.data(), aUnits.size() );
}


JSON UnitsJSON( const wxString& aText )
{
    JSON           units = JSON::array();
    const wchar_t* data = aText.wx_str();

    for( size_t i = 0; i < aText.length(); ++i )
        units.push_back( static_cast<int32_t>( data[i] ) );

    return units;
}


/// A decoded LIBRARY_ERROR: [message] or [message, details].
struct ERROR_ARGS
{
    std::vector<wchar_t>                message;
    std::optional<std::vector<wchar_t>> details;
};


ERROR_ARGS ErrorArgs( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() < 1 || aValue.size() > 2 )
        Fail( "expected 1 or 2 error arguments" );

    ERROR_ARGS args;
    args.message = Units( aValue[0], "message" );

    if( aValue.size() == 2 )
        args.details = Units( aValue[1], "details" );

    return args;
}


LIBRARY_ERROR MakeError( const ERROR_ARGS& aArgs )
{
    if( aArgs.details )
        return LIBRARY_ERROR( WxText( aArgs.message ), WxText( *aArgs.details ) );

    return LIBRARY_ERROR( WxText( aArgs.message ) );
}


/// A decoded scripted status: a load status and an optional error.
struct STATUS_ARGS
{
    int                       loadStatus = 0;
    std::optional<ERROR_ARGS> error;
};


STATUS_ARGS StatusArgs( const JSON& aValue )
{
    Keys( aValue, { "load_status", "error" } );
    STATUS_ARGS args;
    args.loadStatus = Int( aValue.at( "load_status" ), "load_status" );

    if( !aValue.at( "error" ).is_null() )
        args.error = ErrorArgs( aValue.at( "error" ) );

    return args;
}


void ApplyStatus( LIB_STATUS& aStatus, const STATUS_ARGS& aArgs )
{
    aStatus.load_status = static_cast<LOAD_STATUS>( aArgs.loadStatus );

    if( aArgs.error )
        aStatus.error = MakeError( *aArgs.error );
    else
        aStatus.error.reset();
}


JSON StatusJSON( const LIB_STATUS& aStatus )
{
    JSON error = nullptr;

    if( aStatus.error )
    {
        error = JSON{ { "message", UnitsJSON( aStatus.error->message ) },
                      { "details", UnitsJSON( aStatus.error->details ) } };
    }

    return JSON{ { "load_status", static_cast<int>( aStatus.load_status ) }, { "error", error } };
}


/// A decoded LIB_SOURCE aggregate.
struct SOURCE_ARGS
{
    std::vector<wchar_t> uri;
    std::vector<wchar_t> type;
    std::vector<wchar_t> options;
    bool                 disabled = false;
};


SOURCE_ARGS SourceArgs( const JSON& aValue )
{
    Keys( aValue, { "uri", "type", "options", "disabled" } );
    SOURCE_ARGS args;
    args.uri = Units( aValue.at( "uri" ), "uri" );
    args.type = Units( aValue.at( "type" ), "type" );
    args.options = Units( aValue.at( "options" ), "options" );
    args.disabled = Bool( aValue.at( "disabled" ), "disabled" );
    return args;
}


LIB_SOURCE MakeSource( const SOURCE_ARGS& aArgs )
{
    return LIB_SOURCE{ WxText( aArgs.uri ), WxText( aArgs.type ), WxText( aArgs.options ),
                       aArgs.disabled };
}


JSON SourceJSON( const LIB_SOURCE& aSource )
{
    return JSON{ { "uri", UnitsJSON( aSource.uri ) },
                 { "type", UnitsJSON( aSource.type ) },
                 { "options", UnitsJSON( aSource.options ) },
                 { "disabled", aSource.disabled } };
}


/// A decoded LIBRARY_TABLE_ROW argument, built with the inline setters of library_table.h.
struct ROW_ARGS
{
    std::vector<wchar_t> nickname;
    std::vector<wchar_t> uri;
    std::vector<wchar_t> type;
    std::vector<wchar_t> options;
    int                  scope = 0;
};


ROW_ARGS RowArgs( const JSON& aValue )
{
    Keys( aValue, { "nickname", "uri", "type", "options", "scope" } );
    ROW_ARGS args;
    args.nickname = Units( aValue.at( "nickname" ), "nickname" );
    args.uri = Units( aValue.at( "uri" ), "uri" );
    args.type = Units( aValue.at( "type" ), "type" );
    args.options = Units( aValue.at( "options" ), "options" );
    args.scope = Int( aValue.at( "scope" ), "scope" );
    return args;
}


LIBRARY_TABLE_ROW MakeRow( const ROW_ARGS& aArgs )
{
    LIBRARY_TABLE_ROW row;
    row.SetNickname( WxText( aArgs.nickname ) );
    row.SetURI( WxText( aArgs.uri ) );
    row.SetType( WxText( aArgs.type ) );
    row.SetOptions( WxText( aArgs.options ) );
    row.SetScope( static_cast<LIBRARY_TABLE_SCOPE>( aArgs.scope ) );
    return row;
}


std::vector<JSON> Calls( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_CALLS )
        Fail( "expected calls" );

    std::vector<JSON> calls;

    for( const JSON& item : aValue )
    {
        if( !item.is_object() )
            Fail( "expected object" );

        calls.push_back( item );
    }

    return calls;
}


// LIB_STATUS ----------------------------------------------------------------------------------

/// One decoded LIB_STATUS call.
struct STATUS_CALL
{
    std::string               name;
    int                       value = 0;
    std::optional<ERROR_ARGS> error;
};


STATUS_CALL StatusCall( const JSON& aValue )
{
    STATUS_CALL call;
    call.name = Text( aValue, "call" );
    const std::string& n = call.name;

    if( n == "reset_error" || n == "copy" || n == "move" )
    {
        Keys( aValue, { "call" } );
    }
    else if( n == "set_load_status" )
    {
        Keys( aValue, { "call", "value" } );
        call.value = Int( aValue.at( "value" ), "value" );
    }
    else if( n == "set_error" )
    {
        Keys( aValue, { "call", "args" } );
        call.error = ErrorArgs( aValue.at( "args" ) );
    }
    else
    {
        Fail( "unknown call" );
    }

    return call;
}


JSON RunLibStatus( const JSON& aInput )
{
    Keys( aInput, { "op", "calls" } );
    std::vector<STATUS_CALL> calls;

    for( const JSON& item : Calls( aInput.at( "calls" ) ) )
        calls.push_back( StatusCall( item ) );

    LIB_STATUS status;
    const JSON initial = StatusJSON( status );
    JSON       replies = JSON::array();

    for( const STATUS_CALL& call : calls )
    {
        JSON value = nullptr;

        if( call.name == "set_load_status" )
        {
            status.load_status = static_cast<LOAD_STATUS>( call.value );
        }
        else if( call.name == "set_error" )
        {
            status.error = MakeError( *call.error );
        }
        else if( call.name == "reset_error" )
        {
            status.error.reset();
        }
        else if( call.name == "copy" )
        {
            const LIB_STATUS copy = status;
            value = StatusJSON( copy );
        }
        else if( call.name == "move" )
        {
            const LIB_STATUS moved = std::move( status );
            value = StatusJSON( moved );
        }
        else
        {
            throw std::logic_error( "decoded status call has no invocation" );
        }

        replies.push_back( JSON{ { "call", call.name },
                                 { "value", std::move( value ) },
                                 { "state", StatusJSON( status ) } } );
    }

    return JSON{ { "initial", initial }, { "calls", replies } };
}


// LIB_SOURCE ----------------------------------------------------------------------------------

JSON RunLibSource( const JSON& aInput )
{
    Keys( aInput, { "op", "a", "b" } );
    const SOURCE_ARGS aArgs = SourceArgs( aInput.at( "a" ) );
    const SOURCE_ARGS bArgs = SourceArgs( aInput.at( "b" ) );
    LIB_SOURCE        a = MakeSource( aArgs );
    const LIB_SOURCE  b = MakeSource( bArgs );
    const LIB_SOURCE  empty{};
    JSON              result = JSON::object();

    result["default"] = SourceJSON( empty );
    result["eq"] = a == b;
    result["ne"] = a != b;
    result["eq_reversed"] = b == a;
    result["eq_default"] = a == empty;

    const LIB_SOURCE copy = a;
    result["copy"] = SourceJSON( copy );
    result["copy_eq"] = copy == a;

    const LIB_SOURCE moved = std::move( a );
    result["moved"] = SourceJSON( moved );
    result["moved_from"] = SourceJSON( a );
    result["moved_eq"] = moved == b;
    return result;
}


// LIB_DATA ------------------------------------------------------------------------------------

/// A plugin that records its name when destroyed.
class ORACLE_PLUGIN : public IO_BASE
{
public:
    ORACLE_PLUGIN( const wxString& aName, std::vector<wxString>& aLog ) :
            IO_BASE( aName ),
            m_log( aLog )
    {
    }

    ~ORACLE_PLUGIN() override { m_log.push_back( GetName() ); }

    const IO_FILE_DESC GetLibraryDesc() const override { return IO_FILE_DESC( wxEmptyString, {} ); }

private:
    std::vector<wxString>& m_log;
};


/// An adapter whose LoadOne records the library it receives and returns a scripted status.
class ORACLE_ADAPTER : public LIBRARY_MANAGER_ADAPTER
{
public:
    explicit ORACLE_ADAPTER( LIBRARY_MANAGER& aManager ) : LIBRARY_MANAGER_ADAPTER( aManager ) {}

    std::optional<STATUS_ARGS>        m_reply;
    std::vector<std::optional<int>> m_seen;

    std::optional<LIB_STATUS> LoadOne( LIB_DATA* aLib ) override
    {
        m_seen.push_back( aLib ? std::optional<int>( aLib->modify_hash ) : std::nullopt );

        if( !m_reply )
            return std::nullopt;

        LIB_STATUS status;
        ApplyStatus( status, *m_reply );
        return status;
    }

    LIBRARY_TABLE_TYPE Type() const override { unreached( "Type" ); }

protected:
    std::map<wxString, LIB_DATA>& globalLibs() override { unreached( "globalLibs" ); }
    std::map<wxString, LIB_DATA>& globalLibs() const override { unreached( "globalLibs" ); }
    std::shared_mutex&            globalLibsMutex() override { unreached( "globalLibsMutex" ); }
    std::shared_mutex& globalLibsMutex() const override { unreached( "globalLibsMutex" ); }
    void enumerateLibrary( LIB_DATA*, const wxString& ) override { unreached( "enumerateLibrary" ); }

    LIBRARY_RESULT<IO_BASE*> createPlugin( const LIBRARY_TABLE_ROW* ) override
    {
        unreached( "createPlugin" );
    }

    IO_BASE* plugin( const LIB_DATA* ) override { unreached( "plugin" ); }

private:
    [[noreturn]] static void unreached( const char* aMember )
    {
        std::fprintf( stderr, "ORACLE_ADAPTER::%s is not reached by any request\n", aMember );
        std::abort();
    }
};


/// One decoded LIB_DATA call.
struct DATA_CALL
{
    std::string                         name;
    int64_t                             slot = 0;
    int64_t                             source = 0;
    std::optional<int64_t>              index;
    std::optional<std::vector<wchar_t>> text;
    STATUS_ARGS                         status;
    SOURCE_ARGS                         from;
    uint64_t                            stamp = 0;
    int                                 number = 0;
};


DATA_CALL DataCall( const JSON& aValue )
{
    DATA_CALL call;
    call.name = Text( aValue, "call" );
    const std::string& n = call.name;
    auto               slot = [&]( const char* aField )
    {
        return *Index( aValue.at( aField ), static_cast<int64_t>( MAX_SLOTS ), false, "slot" );
    };

    if( n == "new" )
    {
        Keys( aValue, { "call" } );
    }
    else if( n == "move_construct" || n == "reset" || n == "clear_fields" )
    {
        Keys( aValue, { "call", "slot" } );
        call.slot = slot( "slot" );
    }
    else if( n == "move_assign" )
    {
        Keys( aValue, { "call", "target", "source" } );
        call.slot = slot( "target" );
        call.source = slot( "source" );
    }
    else if( n == "set_plugin" )
    {
        Keys( aValue, { "call", "slot", "name" } );
        call.slot = slot( "slot" );

        if( !aValue.at( "name" ).is_null() )
            call.text = Units( aValue.at( "name" ), "name" );
    }
    else if( n == "set_row" )
    {
        Keys( aValue, { "call", "slot", "row" } );
        call.slot = slot( "slot" );
        call.index = Index( aValue.at( "row" ), ROW_COUNT, true, "row" );
    }
    else if( n == "set_owner" )
    {
        Keys( aValue, { "call", "slot", "owner" } );
        call.slot = slot( "slot" );
        call.index = Index( aValue.at( "owner" ), OWNER_COUNT, true, "owner" );
    }
    else if( n == "set_status" )
    {
        Keys( aValue, { "call", "slot", "status" } );
        call.slot = slot( "slot" );
        call.status = StatusArgs( aValue.at( "status" ) );
    }
    else if( n == "set_uri" || n == "push_field" )
    {
        Keys( aValue, { "call", "slot", "text" } );
        call.slot = slot( "slot" );
        call.text = Units( aValue.at( "text" ), "text" );
    }
    else if( n == "set_loaded_from" )
    {
        Keys( aValue, { "call", "slot", "source" } );
        call.slot = slot( "slot" );
        call.from = SourceArgs( aValue.at( "source" ) );
    }
    else if( n == "set_file_stamp" )
    {
        Keys( aValue, { "call", "slot", "value" } );
        call.slot = slot( "slot" );
        call.stamp = Uint64( aValue.at( "value" ), "value" );
    }
    else if( n == "set_modify_hash" )
    {
        Keys( aValue, { "call", "slot", "value" } );
        call.slot = slot( "slot" );
        call.number = Int( aValue.at( "value" ), "value" );
    }
    else
    {
        Fail( "unknown call" );
    }

    return call;
}


/// The objects a LIB_DATA script points at, and its slots.
struct DATA_WORLD
{
    std::array<LIBRARY_TABLE_ROW, ROW_COUNT> rows;
    std::unique_ptr<LIBRARY_MANAGER>         manager;
    std::vector<std::unique_ptr<ORACLE_ADAPTER>> owners;
    std::vector<wxString>                    destroyed;
    std::vector<LIB_DATA>                    slots;
};


JSON IndexJSON( const void* aPointer, const void* aFirst, size_t aSize, size_t aCount )
{
    if( !aPointer )
        return nullptr;

    for( size_t i = 0; i < aCount; ++i )
    {
        if( aPointer == static_cast<const char*>( aFirst ) + i * aSize )
            return static_cast<int64_t>( i );
    }

    throw std::logic_error( "pointer outside the request's objects" );
}


JSON DataJSON( const DATA_WORLD& aWorld, const LIB_DATA& aLib )
{
    JSON owner = nullptr;

    for( size_t i = 0; aLib.global_owner && i < aWorld.owners.size(); ++i )
    {
        if( aLib.global_owner == aWorld.owners[i].get() )
            owner = static_cast<int64_t>( i );
    }

    if( aLib.global_owner && owner.is_null() )
        throw std::logic_error( "owner outside the request's adapters" );

    JSON fields = JSON::array();

    for( const wxString& field : aLib.available_fields_cache )
        fields.push_back( UnitsJSON( field ) );

    return JSON{ { "plugin", aLib.plugin ? UnitsJSON( aLib.plugin->GetName() ) : JSON( nullptr ) },
                 { "row", IndexJSON( aLib.row, aWorld.rows.data(), sizeof( LIBRARY_TABLE_ROW ),
                                     aWorld.rows.size() ) },
                 { "status", StatusJSON( aLib.status ) },
                 { "global_owner", owner },
                 { "uri", UnitsJSON( aLib.uri ) },
                 { "loaded_from", SourceJSON( aLib.loaded_from ) },
                 { "file_stamp", static_cast<uint64_t>( aLib.file_stamp ) },
                 { "modify_hash", aLib.modify_hash },
                 { "available_fields_cache", fields } };
}


JSON SlotsJSON( const DATA_WORLD& aWorld )
{
    JSON states = JSON::array();

    for( const LIB_DATA& lib : aWorld.slots )
        states.push_back( DataJSON( aWorld, lib ) );

    return states;
}


JSON DestroyedJSON( std::vector<wxString>& aDestroyed )
{
    JSON names = JSON::array();

    for( const wxString& name : aDestroyed )
        names.push_back( UnitsJSON( name ) );

    aDestroyed.clear();
    return names;
}


LIB_DATA& Slot( DATA_WORLD& aWorld, int64_t aSlot )
{
    if( static_cast<uint64_t>( aSlot ) >= aWorld.slots.size() )
        Fail( "invalid slot" );

    return aWorld.slots[static_cast<size_t>( aSlot )];
}


void InvokeData( DATA_WORLD& aWorld, const DATA_CALL& aCall )
{
    const std::string& n = aCall.name;

    if( n == "new" )
    {
        if( aWorld.slots.size() >= MAX_SLOTS )
            Fail( "too many slots" );

        aWorld.slots.emplace_back();
    }
    else if( n == "move_construct" )
    {
        LIB_DATA& source = Slot( aWorld, aCall.slot );

        if( aWorld.slots.size() >= MAX_SLOTS )
            Fail( "too many slots" );

        // Capacity is reserved, so the source reference stays valid.
        aWorld.slots.emplace_back( std::move( source ) );
    }
    else if( n == "move_assign" )
    {
        LIB_DATA& target = Slot( aWorld, aCall.slot );
        LIB_DATA& source = Slot( aWorld, aCall.source );

        if( &target == &source )
            Fail( "self move assignment is outside the request language" );

        target = std::move( source );
    }
    else if( n == "reset" )
    {
        Slot( aWorld, aCall.slot ) = LIB_DATA{};
    }
    else if( n == "set_plugin" )
    {
        LIB_DATA& lib = Slot( aWorld, aCall.slot );
        lib.plugin.reset( aCall.text ? new ORACLE_PLUGIN( WxText( *aCall.text ), aWorld.destroyed )
                                     : nullptr );
    }
    else if( n == "set_row" )
    {
        Slot( aWorld, aCall.slot ).row =
                aCall.index ? &aWorld.rows[static_cast<size_t>( *aCall.index )] : nullptr;
    }
    else if( n == "set_owner" )
    {
        LIB_DATA& lib = Slot( aWorld, aCall.slot );
        lib.global_owner =
                aCall.index ? aWorld.owners[static_cast<size_t>( *aCall.index )].get() : nullptr;
    }
    else if( n == "set_status" )
    {
        ApplyStatus( Slot( aWorld, aCall.slot ).status, aCall.status );
    }
    else if( n == "set_uri" )
    {
        Slot( aWorld, aCall.slot ).uri = WxText( *aCall.text );
    }
    else if( n == "set_loaded_from" )
    {
        Slot( aWorld, aCall.slot ).loaded_from = MakeSource( aCall.from );
    }
    else if( n == "set_file_stamp" )
    {
        Slot( aWorld, aCall.slot ).file_stamp = static_cast<size_t>( aCall.stamp );
    }
    else if( n == "set_modify_hash" )
    {
        Slot( aWorld, aCall.slot ).modify_hash = aCall.number;
    }
    else if( n == "push_field" )
    {
        Slot( aWorld, aCall.slot ).available_fields_cache.push_back( WxText( *aCall.text ) );
    }
    else if( n == "clear_fields" )
    {
        Slot( aWorld, aCall.slot ).available_fields_cache.clear();
    }
    else
    {
        throw std::logic_error( "decoded data call has no invocation" );
    }
}


JSON RunLibData( const JSON& aInput )
{
    Keys( aInput, { "op", "calls" } );
    std::vector<DATA_CALL> calls;
    bool                   owners = false;

    for( const JSON& item : Calls( aInput.at( "calls" ) ) )
    {
        calls.push_back( DataCall( item ) );
        owners = owners || ( calls.back().name == "set_owner" && calls.back().index );
    }

    DATA_WORLD world;

    if( owners )
    {
        // Genuine adapters, built by library_manager.cpp, for the owner pointers to name.
        world.manager = std::make_unique<LIBRARY_MANAGER>();

        for( int64_t i = 0; i < OWNER_COUNT; ++i )
            world.owners.push_back( std::make_unique<ORACLE_ADAPTER>( *world.manager ) );
    }

    world.slots.reserve( MAX_SLOTS );
    world.slots.emplace_back();
    const JSON initial = SlotsJSON( world );
    JSON       replies = JSON::array();

    for( const DATA_CALL& call : calls )
    {
        InvokeData( world, call );
        replies.push_back( JSON{ { "call", call.name },
                                 { "state", SlotsJSON( world ) },
                                 { "destroyed", DestroyedJSON( world.destroyed ) } } );
    }

    world.slots.clear();
    JSON atEnd = DestroyedJSON( world.destroyed );
    return JSON{ { "initial", initial }, { "calls", replies }, { "destroyed_at_end", atEnd } };
}


// LIBRARY_MANAGER -----------------------------------------------------------------------------

/// Storage a non-null const PROJECT* points at: LIBRARY_MANAGER only stores and compares the
/// pointer, so no PROJECT is constructed.
alignas( PROJECT ) unsigned char g_projectStorage[sizeof( PROJECT )];


JSON ManagerJSON( const LIBRARY_MANAGER& aManager )
{
    return JSON{ { "project_scoped", aManager.IsProjectScoped() },
                 { "generation", aManager.GlobalTablesGeneration() } };
}


JSON RunManager( const JSON& aInput )
{
    Keys( aInput, { "op", "project", "calls" } );
    const bool               project = Bool( aInput.at( "project" ), "project" );
    std::vector<std::string> calls;

    for( const JSON& item : Calls( aInput.at( "calls" ) ) )
    {
        calls.push_back( Text( item, "call" ) );
        const std::string& n = calls.back();

        if( n != "is_project_scoped" && n != "global_tables_generation" && n != "lock"
            && n != "unlock" )
        {
            Fail( "unknown call" );
        }

        Keys( item, { "call" } );
    }

    const PROJECT* projectPointer =
            project ? reinterpret_cast<const PROJECT*>( g_projectStorage ) : nullptr;
    const LIBRARY_MANAGER                               manager( projectPointer );
    std::vector<std::unique_lock<std::recursive_mutex>> locks;
    const JSON                                          initial = ManagerJSON( manager );
    JSON                                                replies = JSON::array();

    for( const std::string& call : calls )
    {
        JSON value = nullptr;

        if( call == "is_project_scoped" )
        {
            value = manager.IsProjectScoped();
        }
        else if( call == "global_tables_generation" )
        {
            value = manager.GlobalTablesGeneration();
        }
        else if( call == "lock" )
        {
            locks.push_back( manager.LockGlobalTables() );
            value = locks.back().owns_lock();
        }
        else if( call == "unlock" )
        {
            if( locks.empty() )
                Fail( "no lock is held" );

            locks.pop_back();
        }
        else
        {
            throw std::logic_error( "decoded manager call has no invocation" );
        }

        replies.push_back( JSON{ { "call", call },
                                 { "value", std::move( value ) },
                                 { "state", ManagerJSON( manager ) } } );
    }

    // The locks are released before the manager (and its mutex) is destroyed.
    locks.clear();
    return JSON{ { "initial", initial }, { "calls", replies } };
}


// LIBRARY_MANAGER_ADAPTER ---------------------------------------------------------------------

/// One decoded adapter call.
struct ADAPTER_CALL
{
    std::string                name;
    ROW_ARGS                   row;
    int                        scope = 0;
    std::optional<int>         lib;
    std::optional<STATUS_ARGS> reply;
};


ADAPTER_CALL AdapterCall( const JSON& aValue )
{
    ADAPTER_CALL call;
    call.name = Text( aValue, "call" );
    const std::string& n = call.name;

    if( n == "supports_configuration_dialog" )
    {
        Keys( aValue, { "call", "row" } );
        call.row = RowArgs( aValue.at( "row" ) );
    }
    else if( n == "show_configuration_dialog" )
    {
        Keys( aValue, { "call", "row", "scope" } );
        call.row = RowArgs( aValue.at( "row" ) );
        call.scope = Int( aValue.at( "scope" ), "scope" );
    }
    else if( n == "check_library" )
    {
        Keys( aValue, { "call", "lib", "reply" } );
        const JSON& lib = aValue.at( "lib" );

        if( !lib.is_null() )
        {
            Keys( lib, { "modify_hash" } );
            call.lib = Int( lib.at( "modify_hash" ), "modify_hash" );
        }

        if( !aValue.at( "reply" ).is_null() )
            call.reply = StatusArgs( aValue.at( "reply" ) );
    }
    else
    {
        Fail( "unknown call" );
    }

    return call;
}


JSON RunAdapter( const JSON& aInput )
{
    Keys( aInput, { "op", "calls" } );
    std::vector<ADAPTER_CALL> calls;

    for( const JSON& item : Calls( aInput.at( "calls" ) ) )
        calls.push_back( AdapterCall( item ) );

    LIBRARY_MANAGER          manager;
    ORACLE_ADAPTER           adapter( manager );
    LIBRARY_MANAGER_ADAPTER& base = adapter;
    JSON                     replies = JSON::array();

    for( const ADAPTER_CALL& call : calls )
    {
        JSON value = nullptr;

        if( call.name == "supports_configuration_dialog" )
        {
            value = base.SupportsConfigurationDialog( MakeRow( call.row ) );
        }
        else if( call.name == "show_configuration_dialog" )
        {
            value = base.ShowConfigurationDialog(
                    MakeRow( call.row ), static_cast<LIBRARY_TABLE_SCOPE>( call.scope ), nullptr );
        }
        else if( call.name == "check_library" )
        {
            std::optional<LIB_DATA> lib;

            if( call.lib )
            {
                lib.emplace();
                lib->modify_hash = *call.lib;
            }

            adapter.m_reply = call.reply;
            adapter.m_seen.clear();
            const std::optional<LIB_STATUS> result =
                    base.CheckLibrary( lib ? &*lib : nullptr );
            JSON seen = JSON::array();

            for( const std::optional<int>& hash : adapter.m_seen )
                seen.push_back( hash ? JSON( *hash ) : JSON( nullptr ) );

            value = JSON{ { "result", result ? StatusJSON( *result ) : JSON( nullptr ) },
                          { "load_one", seen } };
        }
        else
        {
            throw std::logic_error( "decoded adapter call has no invocation" );
        }

        replies.push_back( JSON{ { "call", call.name }, { "value", std::move( value ) } } );
    }

    return JSON{ { "calls", replies } };
}


JSON run( const JSON& aInput )
{
    const std::string op = Text( aInput, "op" );

    if( op == "load_status" )
    {
        Keys( aInput, { "op" } );
        return JSON{ { "values", JSON::array( { static_cast<int>( LOAD_STATUS::INVALID ),
                                                static_cast<int>( LOAD_STATUS::LOADING ),
                                                static_cast<int>( LOAD_STATUS::LOADED ),
                                                static_cast<int>( LOAD_STATUS::LOAD_ERROR ) } ) } };
    }

    if( op == "lib_status" )
        return RunLibStatus( aInput );

    if( op == "lib_source" )
        return RunLibSource( aInput );

    if( op == "lib_data" )
        return RunLibData( aInput );

    if( op == "manager" || op == "manager_fixture" )
        return RunManager( aInput );

    if( op == "adapter" || op == "adapter_fixture" )
        return RunAdapter( aInput );

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterLibraryManagerP001( REGISTRY& aRegistry )
{
    aRegistry.Add( LIBRARY_MANAGER_UNIT, "libraries/library_manager.h", run );
}
} // namespace oracle
