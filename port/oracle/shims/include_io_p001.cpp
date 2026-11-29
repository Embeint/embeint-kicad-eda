// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.io.generated.ui.p001: the inline bodies of the pinned
// include/io/io_base.h. Descriptors are genuine IO_BASE::IO_FILE_DESC objects built with the
// header's constructors, called with exactly the arguments the request supplies, so omitted
// trailing arguments take the header's defaults. A plugin is ORACLE_IO, a subclass defined here
// that overrides only the pure virtual GetLibraryDesc (returning a copy of its descriptor), so
// every other member keeps IO_BASE's inline default; each scripted call goes through an
// IO_BASE& and so through the vtable. The protected members are read by the subclass after each
// call. IO_BASE's vtable and typeinfo are emitted with its key function in the unchanged pinned
// common/io/io_base.cpp (io-base-reference archive); no out-of-line io_base.cpp body is called.
//
// REPORTER, PROGRESS_REPORTER and wxWindow are incomplete here, as in the header: IO_BASE only
// stores, copies and compares those pointers. Handles 0 to 3 of each kind are the distinct
// addresses of bytes owned by the request, converted with reinterpret_cast and never
// dereferenced; a reply names a stored pointer by its handle. A call through a null IO_BASE*
// is undefined and refused with "undefined io operation". rust/kicad-io-shim mirrors this
// file's validation order and messages.
#include "registry.h"
#include <io/io_base.h>
#include <wx/string.h>
#include <climits>
#include <cstddef>
#include <cstdint>
#include <initializer_list>
#include <stdexcept>
#include <string>
#include <vector>

#if !wxUSE_UNICODE_WCHAR
#error "descriptions and names are modelled on the wchar_t wxString build"
#endif

static_assert( sizeof( wchar_t ) == 4 && WCHAR_MIN < 0, "texts are signed 32-bit wchar_t units" );

namespace
{
using oracle::JSON;
constexpr const char* IO_UNIT = "include.io.generated.ui.p001";
constexpr const char* UNDEFINED = "undefined io operation";
constexpr size_t      MAX_UNITS = 4096;
constexpr size_t      MAX_STRINGS = 64;
constexpr size_t      MAX_BYTES = 256;
constexpr size_t      MAX_CALLS = 64;
constexpr int64_t     HANDLES = 4;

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


int HexDigit( char aChar )
{
    if( aChar >= '0' && aChar <= '9' )
        return aChar - '0';

    if( aChar >= 'a' && aChar <= 'f' )
        return aChar - 'a' + 10;

    return -1;
}


/// A std::string as lower-case hex of its bytes.
std::string Bytes( const JSON& aValue, const char* aField )
{
    const std::string message = std::string( "invalid hex: " ) + aField;

    if( !aValue.is_string() )
        Fail( message );

    const std::string hex = aValue.get<std::string>();

    if( hex.size() % 2 != 0 || hex.size() > 2 * MAX_BYTES )
        Fail( message );

    std::string bytes;

    for( size_t i = 0; i < hex.size(); i += 2 )
    {
        const int high = HexDigit( hex[i] );
        const int low = HexDigit( hex[i + 1] );

        if( high < 0 || low < 0 )
            Fail( message );

        bytes.push_back( static_cast<char>( high * 16 + low ) );
    }

    return bytes;
}


std::vector<std::string> Strings( const JSON& aValue, const char* aField )
{
    if( !aValue.is_array() || aValue.size() > MAX_STRINGS )
        Fail( std::string( "expected strings: " ) + aField );

    std::vector<std::string> strings;

    for( const JSON& item : aValue )
        strings.push_back( Bytes( item, aField ) );

    return strings;
}


JSON StringsJSON( const std::vector<std::string>& aStrings )
{
    static const char digits[] = "0123456789abcdef";
    JSON              result = JSON::array();

    for( const std::string& bytes : aStrings )
    {
        std::string hex;

        for( char c : bytes )
        {
            const unsigned char byte = static_cast<unsigned char>( c );
            hex.push_back( digits[byte >> 4] );
            hex.push_back( digits[byte & 0x0F] );
        }

        result.push_back( hex );
    }

    return result;
}


/// The constructor arguments of one IO_FILE_DESC, two to six of them, in order.
struct DESC_ARGS
{
    size_t                   count = 0;
    std::vector<wchar_t>     description;
    std::vector<std::string> fileExtensions;
    std::vector<std::string> extsInFolder;
    bool                     isFile = false;
    bool                     canRead = false;
    bool                     canWrite = false;
};


DESC_ARGS Args( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() < 2 || aValue.size() > 6 )
        Fail( "expected 2 to 6 constructor arguments" );

    DESC_ARGS args;
    args.count = aValue.size();
    args.description = Units( aValue[0], "description" );
    args.fileExtensions = Strings( aValue[1], "file_extensions" );

    if( args.count > 2 )
        args.extsInFolder = Strings( aValue[2], "extensions_in_dir" );

    if( args.count > 3 )
        args.isFile = Bool( aValue[3], "is_file" );

    if( args.count > 4 )
        args.canRead = Bool( aValue[4], "can_read" );

    if( args.count > 5 )
        args.canWrite = Bool( aValue[5], "can_write" );

    return args;
}


/// The header constructor with exactly the supplied arguments; the rest take its defaults.
IO_BASE::IO_FILE_DESC MakeDesc( const DESC_ARGS& aArgs )
{
    const wxString description = WxText( aArgs.description );

    switch( aArgs.count )
    {
    case 2: return IO_BASE::IO_FILE_DESC( description, aArgs.fileExtensions );
    case 3: return IO_BASE::IO_FILE_DESC( description, aArgs.fileExtensions, aArgs.extsInFolder );
    case 4:
        return IO_BASE::IO_FILE_DESC( description, aArgs.fileExtensions, aArgs.extsInFolder,
                                      aArgs.isFile );
    case 5:
        return IO_BASE::IO_FILE_DESC( description, aArgs.fileExtensions, aArgs.extsInFolder,
                                      aArgs.isFile, aArgs.canRead );
    case 6:
        return IO_BASE::IO_FILE_DESC( description, aArgs.fileExtensions, aArgs.extsInFolder,
                                      aArgs.isFile, aArgs.canRead, aArgs.canWrite );
    default: throw std::logic_error( "decoded argument count out of range" );
    }
}


JSON DescJSON( const IO_BASE::IO_FILE_DESC& aDesc )
{
    // operator bool() is not explicit; the conversion calls it.
    const bool valid = aDesc;
    return JSON{ { "description", UnitsJSON( aDesc.m_Description ) },
                 { "file_extensions", StringsJSON( aDesc.m_FileExtensions ) },
                 { "extensions_in_dir", StringsJSON( aDesc.m_ExtensionsInDir ) },
                 { "is_file", aDesc.m_IsFile },
                 { "can_read", aDesc.m_CanRead },
                 { "can_write", aDesc.m_CanWrite },
                 { "bool", valid } };
}


/// Distinct, never dereferenced addresses standing for host objects, owned by one request.
struct HANDLE_POOL
{
    unsigned char reporters[HANDLES] = {};
    unsigned char progress[HANDLES] = {};
    unsigned char windows[HANDLES] = {};

    REPORTER* Reporter( int64_t aIndex )
    {
        return aIndex < 0 ? nullptr : reinterpret_cast<REPORTER*>( &reporters[aIndex] );
    }

    PROGRESS_REPORTER* Progress( int64_t aIndex )
    {
        return aIndex < 0 ? nullptr : reinterpret_cast<PROGRESS_REPORTER*>( &progress[aIndex] );
    }

    wxWindow* Window( int64_t aIndex )
    {
        return aIndex < 0 ? nullptr : reinterpret_cast<wxWindow*>( &windows[aIndex] );
    }

    template <typename T>
    JSON Name( const T* aPointer, unsigned char* aPool )
    {
        if( !aPointer )
            return nullptr;

        for( int64_t i = 0; i < HANDLES; ++i )
        {
            if( aPointer == reinterpret_cast<T*>( &aPool[i] ) )
                return i;
        }

        throw std::logic_error( "stored pointer is no handle" );
    }
};


/// null or a handle 0 to 3; null is -1.
int64_t Handle( const JSON& aValue, const char* aField )
{
    if( aValue.is_null() )
        return -1;

    return Integer( aValue, 0, HANDLES - 1, std::string( "expected handle: " ) + aField );
}


/// An IO_BASE whose dynamic type keeps every inline default but the pure GetLibraryDesc.
class ORACLE_IO : public IO_BASE
{
public:
    ORACLE_IO( const wxString& aName, const IO_FILE_DESC& aDesc ) :
            IO_BASE( aName ),
            m_desc( aDesc )
    {
    }

    const IO_FILE_DESC GetLibraryDesc() const override { return m_desc; }

    JSON State( HANDLE_POOL& aPool ) const
    {
        return JSON{ { "name", UnitsJSON( m_name ) },
                     { "reporter", aPool.Name( m_reporter, aPool.reporters ) },
                     { "progress_reporter", aPool.Name( m_progressReporter, aPool.progress ) } };
    }

private:
    IO_FILE_DESC m_desc;
};


struct CALL
{
    std::string          name;
    int64_t              handle = -1;
    std::vector<wchar_t> path;
};


CALL Call( const JSON& aValue )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    CALL call;
    call.name = Text( aValue, "call" );

    if( call.name == "get_name" || call.name == "is_pcb_io" || call.name == "get_library_file_desc"
        || call.name == "cancel_load" || call.name == "resume_load"
        || call.name == "uses_other_libraries" || call.name == "leak_cache_at_exit"
        || call.name == "stop_background_refresh" || call.name == "supports_configuration_dialog" )
    {
        Keys( aValue, { "call" } );
    }
    else if( call.name == "set_reporter" || call.name == "set_progress_reporter" )
    {
        Keys( aValue, { "call", "reporter" } );
        call.handle = Handle( aValue.at( "reporter" ), "reporter" );
    }
    else if( call.name == "create_configuration_dialog" )
    {
        Keys( aValue, { "call", "parent", "library_path" } );
        call.handle = Handle( aValue.at( "parent" ), "parent" );
        call.path = Units( aValue.at( "library_path" ), "library_path" );
    }
    else
    {
        Fail( "unknown call" );
    }

    return call;
}


std::vector<CALL> Calls( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_CALLS )
        Fail( "expected calls" );

    std::vector<CALL> calls;

    for( const JSON& item : aValue )
        calls.push_back( Call( item ) );

    return calls;
}


/// One scripted call through IO_BASE&; returns its observable value.
JSON Invoke( IO_BASE& aIo, const CALL& aCall, HANDLE_POOL& aPool )
{
    if( aCall.name == "get_name" )
        return UnitsJSON( aIo.GetName() );

    if( aCall.name == "is_pcb_io" )
        return aIo.IsPCB_IO();

    if( aCall.name == "set_reporter" )
    {
        aIo.SetReporter( aPool.Reporter( aCall.handle ) );
        return nullptr;
    }

    if( aCall.name == "set_progress_reporter" )
    {
        aIo.SetProgressReporter( aPool.Progress( aCall.handle ) );
        return nullptr;
    }

    if( aCall.name == "get_library_file_desc" )
        return DescJSON( aIo.GetLibraryFileDesc() );

    if( aCall.name == "cancel_load" )
    {
        aIo.CancelLoad();
        return nullptr;
    }

    if( aCall.name == "resume_load" )
    {
        aIo.ResumeLoad();
        return nullptr;
    }

    if( aCall.name == "uses_other_libraries" )
        return aIo.UsesOtherLibraries();

    if( aCall.name == "leak_cache_at_exit" )
    {
        aIo.LeakCacheAtExit();
        return nullptr;
    }

    if( aCall.name == "stop_background_refresh" )
    {
        aIo.StopBackgroundRefresh();
        return nullptr;
    }

    if( aCall.name == "supports_configuration_dialog" )
        return aIo.SupportsConfigurationDialog();

    if( aCall.name == "create_configuration_dialog" )
    {
        // DIALOG_SHIM is incomplete here; a non-null dialog would only be named, never
        // deleted (the default returns nullptr).
        DIALOG_SHIM* dialog =
                aIo.CreateConfigurationDialog( aPool.Window( aCall.handle ), WxText( aCall.path ) );
        return JSON{ { "dialog", dialog ? JSON( "non-null" ) : JSON( nullptr ) } };
    }

    throw std::logic_error( "decoded call has no invocation" );
}


JSON run( const JSON& aInput )
{
    const std::string op = Text( aInput, "op" );

    if( op == "file_desc" )
    {
        Keys( aInput, { "op", "args" } );
        const DESC_ARGS args = Args( aInput.at( "args" ) );
        return JSON{ { "desc", DescJSON( MakeDesc( args ) ) } };
    }

    if( op == "file_desc_default" )
    {
        Keys( aInput, { "op" } );
        return JSON{ { "desc", DescJSON( IO_BASE::IO_FILE_DESC() ) } };
    }

    if( op == "plugin" )
    {
        Keys( aInput, { "op", "name", "library_desc", "calls" } );
        const std::vector<wchar_t> name = Units( aInput.at( "name" ), "name" );
        const DESC_ARGS            desc = Args( aInput.at( "library_desc" ) );
        const std::vector<CALL>    calls = Calls( aInput.at( "calls" ) );
        HANDLE_POOL                pool;
        ORACLE_IO                  plugin( WxText( name ), MakeDesc( desc ) );
        IO_BASE&                   io = plugin;
        JSON                       replies = JSON::array();
        const JSON                 initial = plugin.State( pool );

        for( const CALL& call : calls )
        {
            JSON value = Invoke( io, call, pool );
            replies.push_back( JSON{ { "call", call.name },
                                     { "value", std::move( value ) },
                                     { "state", plugin.State( pool ) } } );
        }

        return JSON{ { "initial", initial }, { "calls", replies } };
    }

    if( op == "null_plugin" )
    {
        // Every IO_BASE member reached through a null IO_BASE* is undefined, the non-virtual
        // GetName (which reads m_name) included.
        Keys( aInput, { "op", "call" } );
        Call( aInput.at( "call" ) );
        Fail( UNDEFINED );
    }

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterIncludeIoP001( REGISTRY& aRegistry )
{
    aRegistry.Add( IO_UNIT, "io/io_base.h", run );
}
} // namespace oracle
