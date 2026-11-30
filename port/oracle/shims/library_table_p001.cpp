// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.libraries.application.thin.replacement.p001: the inline
// bodies of the pinned include/libraries/library_table.h. Errors are genuine LIBRARY_ERROR and
// LIBRARY_TABLE_OK objects; rows are genuine LIBRARY_TABLE_ROW objects built with the header's
// defaulted constructor, then scripted through the inline setters and getters, the default
// arguments of SetDisabled, SetHidden and SetOk included. The row state is every member, read
// through the inline getters (every member has one).
//
// LIBRARY_TABLE has no inline constructor: a table is built with the genuine buffer
// constructor of the unchanged pinned common/libraries/library_table.cpp, which parses the
// text with the unchanged library_table_parser.cpp (library-table-reference archive), and is
// then scripted through the inline accessors, the mutable Rows() and the inline row members of
// its rows. Its state is every member with an inline getter; m_loadedStamp has none (the buffer
// constructor never sets it, and SetPath only resets it). The buffer is converted with
// wxString::ToStdString() in the oracle's C locale, as the constructor does.
//
// No wxTranslations object is installed, so `_()` returns its argument; the adapter refuses to
// run (a harness failure) if one is, or if the parser's traceLibraries mask is enabled. A wx
// assertion raised while a table is built is a harness failure too: none is reachable from the
// parser's actions. Rows()[i] with i out of range and pop_back on no rows are undefined and are
// refused with "undefined library table operation". rust/kicad-libraries-shim mirrors this
// file's validation order and messages.
#include "registry.h"
#include <libraries/library_table.h>
#include <trace_helpers.h>
#include <wx/debug.h>
#include <wx/log.h>
#include <wx/string.h>
#include <wx/translation.h>
#include <climits>
#include <cstddef>
#include <cstdint>
#include <initializer_list>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#if !wxUSE_UNICODE_WCHAR
#error "texts are modelled on the wchar_t wxString build"
#endif

static_assert( sizeof( wchar_t ) == 4 && WCHAR_MIN < 0, "texts are signed 32-bit wchar_t units" );
static_assert( sizeof( LIBRARY_TABLE_SCOPE ) == sizeof( int )
                       && sizeof( LIBRARY_TABLE_TYPE ) == sizeof( int ),
               "the table enumerations have the fixed underlying type int" );

namespace
{
using oracle::JSON;
constexpr const char* LIBRARY_TABLE_UNIT = "include.libraries.application.thin.replacement.p001";
constexpr const char* UNDEFINED = "undefined library table operation";
constexpr size_t      MAX_UNITS = 4096;
constexpr size_t      MAX_BUFFER = 16384;
constexpr size_t      MAX_CALLS = 64;
constexpr int64_t     MAX_INDEX = 4095;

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


std::vector<wchar_t> Units( const JSON& aValue, const char* aField, size_t aMax = MAX_UNITS )
{
    if( !aValue.is_array() || aValue.size() > aMax )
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


JSON ErrorJSON( const LIBRARY_ERROR& aError )
{
    return JSON{ { "message", UnitsJSON( aError.message ) },
                 { "details", UnitsJSON( aError.details ) } };
}


JSON RowJSON( const LIBRARY_TABLE_ROW& aRow )
{
    return JSON{ { "nickname", UnitsJSON( aRow.Nickname() ) },
                 { "uri", UnitsJSON( aRow.URI() ) },
                 { "type", UnitsJSON( aRow.Type() ) },
                 { "options", UnitsJSON( aRow.Options() ) },
                 { "description", UnitsJSON( aRow.Description() ) },
                 { "disabled", aRow.Disabled() },
                 { "hidden", aRow.Hidden() },
                 { "ok", aRow.IsOk() },
                 { "error_description", UnitsJSON( aRow.ErrorDescription() ) },
                 { "scope", static_cast<int>( aRow.Scope() ) } };
}


JSON RowsJSON( const std::deque<LIBRARY_TABLE_ROW>& aRows )
{
    JSON rows = JSON::array();

    for( const LIBRARY_TABLE_ROW& row : aRows )
        rows.push_back( RowJSON( row ) );

    return rows;
}


JSON VersionJSON( const std::optional<int>& aVersion )
{
    return aVersion ? JSON( *aVersion ) : JSON( nullptr );
}


JSON TableJSON( const LIBRARY_TABLE& aTable )
{
    return JSON{ { "path", UnitsJSON( aTable.Path() ) },
                 { "scope", static_cast<int>( aTable.Scope() ) },
                 { "type", static_cast<int>( aTable.Type() ) },
                 { "version", VersionJSON( aTable.Version() ) },
                 { "ok", aTable.IsOk() },
                 { "error_description", UnitsJSON( aTable.ErrorDescription() ) },
                 { "rows", RowsJSON( aTable.Rows() ) } };
}


/// One decoded row call.
struct ROW_CALL
{
    std::string          name;
    std::vector<wchar_t> text;
    int                  number = 0;
    bool                 flag = false;
};


ROW_CALL RowCall( const JSON& aValue )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    ROW_CALL call;
    call.name = Text( aValue, "call" );
    const std::string& n = call.name;

    if( n == "nickname" || n == "uri" || n == "type" || n == "options" || n == "description"
        || n == "error_description" || n == "scope" || n == "disabled" || n == "hidden"
        || n == "is_ok" || n == "set_disabled_default" || n == "set_hidden_default"
        || n == "set_ok_default" || n == "copy" )
    {
        Keys( aValue, { "call" } );
    }
    else if( n == "set_nickname" || n == "set_uri" || n == "set_type" || n == "set_options"
             || n == "set_description" || n == "set_error_description" )
    {
        Keys( aValue, { "call", "text" } );
        call.text = Units( aValue.at( "text" ), "text" );
    }
    else if( n == "set_scope" )
    {
        Keys( aValue, { "call", "scope" } );
        call.number = Int( aValue.at( "scope" ), "scope" );
    }
    else if( n == "set_disabled" || n == "set_hidden" || n == "set_ok" )
    {
        Keys( aValue, { "call", "value" } );
        call.flag = Bool( aValue.at( "value" ), "value" );
    }
    else
    {
        Fail( "unknown call" );
    }

    return call;
}


/// One scripted call on a row; returns its observable value.
JSON InvokeRow( LIBRARY_TABLE_ROW& aRow, const ROW_CALL& aCall )
{
    const std::string& n = aCall.name;
    const wxString     text = WxText( aCall.text );

    if( n == "set_nickname" )
        aRow.SetNickname( text );
    else if( n == "nickname" )
        return UnitsJSON( aRow.Nickname() );
    else if( n == "set_uri" )
        aRow.SetURI( text );
    else if( n == "uri" )
        return UnitsJSON( aRow.URI() );
    else if( n == "set_type" )
        aRow.SetType( text );
    else if( n == "type" )
        return UnitsJSON( aRow.Type() );
    else if( n == "set_options" )
        aRow.SetOptions( text );
    else if( n == "options" )
        return UnitsJSON( aRow.Options() );
    else if( n == "set_description" )
        aRow.SetDescription( text );
    else if( n == "description" )
        return UnitsJSON( aRow.Description() );
    else if( n == "set_scope" )
        aRow.SetScope( static_cast<LIBRARY_TABLE_SCOPE>( aCall.number ) );
    else if( n == "scope" )
        return static_cast<int>( aRow.Scope() );
    else if( n == "set_disabled" )
        aRow.SetDisabled( aCall.flag );
    else if( n == "set_disabled_default" )
        aRow.SetDisabled();
    else if( n == "disabled" )
        return aRow.Disabled();
    else if( n == "set_hidden" )
        aRow.SetHidden( aCall.flag );
    else if( n == "set_hidden_default" )
        aRow.SetHidden();
    else if( n == "hidden" )
        return aRow.Hidden();
    else if( n == "set_ok" )
        aRow.SetOk( aCall.flag );
    else if( n == "set_ok_default" )
        aRow.SetOk();
    else if( n == "is_ok" )
        return aRow.IsOk();
    else if( n == "set_error_description" )
        aRow.SetErrorDescription( text );
    else if( n == "error_description" )
        return UnitsJSON( aRow.ErrorDescription() );
    else if( n == "copy" )
    {
        const LIBRARY_TABLE_ROW copy = aRow;
        return RowJSON( copy );
    }
    else
        throw std::logic_error( "decoded row call has no invocation" );

    return nullptr;
}


std::vector<ROW_CALL> RowCalls( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_CALLS )
        Fail( "expected calls" );

    std::vector<ROW_CALL> calls;

    for( const JSON& item : aValue )
        calls.push_back( RowCall( item ) );

    return calls;
}


/// One decoded table call.
struct TABLE_CALL
{
    std::string          name;
    std::vector<wchar_t> text;
    int                  number = 0;
    std::optional<int>   version;
    int64_t              index = 0;
    ROW_CALL             row;
};


TABLE_CALL TableCall( const JSON& aValue )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    TABLE_CALL call;
    call.name = Text( aValue, "call" );
    const std::string& n = call.name;

    if( n == "path" || n == "type" || n == "scope" || n == "version" || n == "is_ok"
        || n == "error_description" || n == "set_ok" || n == "rows" || n == "rows_push"
        || n == "rows_pop" || n == "rows_clear" || n == "copy" )
    {
        Keys( aValue, { "call" } );
    }
    else if( n == "set_path" )
    {
        Keys( aValue, { "call", "text" } );
        call.text = Units( aValue.at( "text" ), "text" );
    }
    else if( n == "set_type" )
    {
        Keys( aValue, { "call", "type" } );
        call.number = Int( aValue.at( "type" ), "type" );
    }
    else if( n == "set_scope" )
    {
        Keys( aValue, { "call", "scope" } );
        call.number = Int( aValue.at( "scope" ), "scope" );
    }
    else if( n == "set_version" )
    {
        Keys( aValue, { "call", "version" } );

        if( !aValue.at( "version" ).is_null() )
            call.version = Int( aValue.at( "version" ), "version" );
    }
    else if( n == "row" )
    {
        Keys( aValue, { "call", "index", "row" } );
        call.index = Integer( aValue.at( "index" ), 0, MAX_INDEX, "expected index" );
        call.row = RowCall( aValue.at( "row" ) );
    }
    else
    {
        Fail( "unknown call" );
    }

    return call;
}


std::vector<TABLE_CALL> TableCalls( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_CALLS )
        Fail( "expected calls" );

    std::vector<TABLE_CALL> calls;

    for( const JSON& item : aValue )
        calls.push_back( TableCall( item ) );

    return calls;
}


/// One scripted call on a table; returns its observable value.
JSON InvokeTable( LIBRARY_TABLE& aTable, const TABLE_CALL& aCall )
{
    const std::string&   n = aCall.name;
    const LIBRARY_TABLE& constTable = aTable;

    if( n == "path" )
        return UnitsJSON( aTable.Path() );

    if( n == "set_path" )
    {
        aTable.SetPath( WxText( aCall.text ) );
        return nullptr;
    }

    if( n == "type" )
        return static_cast<int>( aTable.Type() );

    if( n == "set_type" )
    {
        aTable.SetType( static_cast<LIBRARY_TABLE_TYPE>( aCall.number ) );
        return nullptr;
    }

    if( n == "scope" )
        return static_cast<int>( aTable.Scope() );

    if( n == "set_scope" )
    {
        aTable.SetScope( static_cast<LIBRARY_TABLE_SCOPE>( aCall.number ) );
        return nullptr;
    }

    if( n == "version" )
        return VersionJSON( aTable.Version() );

    if( n == "set_version" )
    {
        aTable.SetVersion( aCall.version );
        return nullptr;
    }

    if( n == "is_ok" )
        return aTable.IsOk();

    if( n == "error_description" )
        return UnitsJSON( aTable.ErrorDescription() );

    if( n == "set_ok" )
    {
        aTable.SetOk();
        return nullptr;
    }

    if( n == "rows" )
        return RowsJSON( constTable.Rows() );

    if( n == "rows_push" )
    {
        aTable.Rows().emplace_back();
        return nullptr;
    }

    if( n == "rows_pop" )
    {
        if( aTable.Rows().empty() )
            Fail( UNDEFINED );

        aTable.Rows().pop_back();
        return nullptr;
    }

    if( n == "rows_clear" )
    {
        aTable.Rows().clear();
        return nullptr;
    }

    if( n == "row" )
    {
        std::deque<LIBRARY_TABLE_ROW>& rows = aTable.Rows();

        if( static_cast<uint64_t>( aCall.index ) >= rows.size() )
            Fail( UNDEFINED );

        return InvokeRow( rows[static_cast<size_t>( aCall.index )], aCall.row );
    }

    if( n == "copy" )
    {
        const LIBRARY_TABLE copy = aTable;
        return TableJSON( copy );
    }

    throw std::logic_error( "decoded table call has no invocation" );
}


// wx assertions while the genuine constructor runs: none is reachable, so any is a harness
// failure rather than a modelled result.
bool              g_tableAssertion = false;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc,
                      const wxString& aCond, const wxString& aMsg )
{
    g_tableAssertion = true;
}


/// The genuine buffer constructor, with the conditions its result is modelled under checked.
LIBRARY_TABLE MakeTable( bool aFromClipboard, const wxString& aBuffer, int aScope )
{
    if( wxTranslations::Get() != nullptr )
        throw std::logic_error( "a wxTranslations object is installed" );

    if( wxLog::IsAllowedTraceMask( traceLibraries ) )
        throw std::logic_error( "the KICAD_LIBRARIES trace mask is enabled" );

    g_tableAssertion = false;
    g_wrappedHandler = wxSetAssertHandler( RecordAssertion );
    std::optional<LIBRARY_TABLE> table;

    try
    {
        table.emplace( aFromClipboard, aBuffer, static_cast<LIBRARY_TABLE_SCOPE>( aScope ) );
    }
    catch( ... )
    {
        wxSetAssertHandler( g_wrappedHandler );
        throw;
    }

    wxSetAssertHandler( g_wrappedHandler );

    if( g_tableAssertion )
        throw std::logic_error( "unexpected wx assertion in the library table parser" );

    return std::move( *table );
}


JSON run( const JSON& aInput )
{
    const std::string op = Text( aInput, "op" );

    if( op == "error" )
    {
        Keys( aInput, { "op", "args" } );
        const JSON& args = aInput.at( "args" );

        if( !args.is_array() || args.size() < 1 || args.size() > 2 )
            Fail( "expected 1 or 2 constructor arguments" );

        const wxString message = WxText( Units( args[0], "message" ) );

        if( args.size() == 1 )
            return JSON{ { "error", ErrorJSON( LIBRARY_ERROR( message ) ) } };

        const wxString details = WxText( Units( args[1], "details" ) );
        return JSON{ { "error", ErrorJSON( LIBRARY_ERROR( message, details ) ) } };
    }

    if( op == "table_ok" )
    {
        Keys( aInput, { "op" } );
        // Sliced to the base, as every use of a LIBRARY_TABLE_OK as a LIBRARY_ERROR is.
        const LIBRARY_ERROR error = LIBRARY_TABLE_OK();
        return JSON{ { "error", ErrorJSON( error ) } };
    }

    if( op == "row" )
    {
        Keys( aInput, { "op", "calls" } );
        const std::vector<ROW_CALL> calls = RowCalls( aInput.at( "calls" ) );
        LIBRARY_TABLE_ROW           row;
        const JSON                  initial = RowJSON( row );
        JSON                        replies = JSON::array();

        for( const ROW_CALL& call : calls )
        {
            JSON value = InvokeRow( row, call );
            replies.push_back( JSON{ { "call", call.name },
                                     { "value", std::move( value ) },
                                     { "state", RowJSON( row ) } } );
        }

        return JSON{ { "initial", initial }, { "calls", replies } };
    }

    if( op == "table" )
    {
        Keys( aInput, { "op", "from_clipboard", "buffer", "scope", "calls" } );
        const bool                    fromClipboard = Bool( aInput.at( "from_clipboard" ),
                                                            "from_clipboard" );
        const std::vector<wchar_t>    buffer = Units( aInput.at( "buffer" ), "buffer", MAX_BUFFER );
        const int                     scope = Int( aInput.at( "scope" ), "scope" );
        const std::vector<TABLE_CALL> calls = TableCalls( aInput.at( "calls" ) );
        LIBRARY_TABLE                 table = MakeTable( fromClipboard, WxText( buffer ), scope );
        const JSON                    initial = TableJSON( table );
        JSON                          replies = JSON::array();

        for( const TABLE_CALL& call : calls )
        {
            JSON value = InvokeTable( table, call );
            replies.push_back( JSON{ { "call", call.name },
                                     { "value", std::move( value ) },
                                     { "state", TableJSON( table ) } } );
        }

        return JSON{ { "initial", initial }, { "calls", replies } };
    }

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterLibraryTableP001( REGISTRY& aRegistry )
{
    aRegistry.Add( LIBRARY_TABLE_UNIT, "libraries/library_table.h", run );
}
} // namespace oracle
