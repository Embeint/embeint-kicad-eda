// SPDX-License-Identifier: GPL-3.0-or-later
// Adapter for common.application.pure.p001: the genuine pinned common/dpi_scaling.cpp,
// common/executable_names.cpp and common/lseq.cpp (compiled unchanged into the oracle) and
// common/locale_io.cpp (included unchanged by reference/common_p001_locale_io.cpp), plus the
// Windows configurations of executable_names.cpp and locale_io.cpp
// (reference/common_p001_windows.cpp).
//
// The adapter decodes requests and encodes every observable value; it never computes a reply
// itself. LOCALE_IO's setlocale calls reach __wrap_setlocale (-Wl,--wrap=setlocale), which
// answers from the request's reply script and records each call; the Windows configuration's
// wxLocale is the recording ORACLE_WX_LOCALE. The Rust adapter (rust/kicad-common-p001-shim)
// mirrors the bounds, field checks and messages.
#include "registry.h"
#include "reference/common_p001_access.h"
#include <dpi_scaling.h>
#include <executable_names.h>
#include <layer_ids.h>
#include <lseq.h>
#include <bit>
#include <climits>
#include <clocale>
#include <cstdint>
#include <cstring>
#include <deque>
#include <initializer_list>
#include <limits>
#include <optional>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* COMMON_P001_UNIT = "common.application.pure.p001";
// Request bounds, identical in the Rust adapter.
constexpr size_t MAX_LAYERS = 4096;
constexpr size_t MAX_STEPS = 64;
constexpr size_t MAX_REPLIES = 64;
constexpr size_t MAX_TEXT_BYTES = 4096;

const char* const UNDEFINED = "undefined locale_io operation";
const char* const EXHAUSTED = "setlocale reply script exhausted";


// The host replies and the record of one locale_io request.
struct SCRIPT
{
    bool                                    armed = false;
    bool                                    silent = false;
    std::deque<std::optional<std::string>> replies;
    bool                                    exhausted = false;
    bool                                    undefined = false;
    unsigned int                            nextId = 1;
    JSON                                    calls = JSON::array();
    std::string                             replyStorage;
    std::set<oracle::common_p001::ORACLE_WX_LOCALE*> wxLocales;
};

SCRIPT g_script;


JSON hex( const std::string& aBytes )
{
    static constexpr char digits[] = "0123456789abcdef";
    std::string text;
    text.reserve( aBytes.size() * 2 );

    for( const char c : aBytes )
    {
        const unsigned char byte = static_cast<unsigned char>( c );
        text.push_back( digits[byte >> 4] );
        text.push_back( digits[byte & 15] );
    }

    return text;
}


JSON units( const wxString& aText )
{
    JSON out = JSON::array();

    for( wchar_t unit : aText.ToStdWstring() )
        out.push_back( static_cast<int64_t>( unit ) );

    return out;
}
} // namespace


extern "C" char* __real_setlocale( int aCategory, const char* aLocale );


// Unarmed calls reach the C library unchanged (shims/core_wx_stl_compat.cpp's own setlocale
// calls among them; wx's are in a shared library and not redirected). Armed calls
// take the next scripted reply. A null reply to the query setlocale( LC_NUMERIC, nullptr )
// would be assigned to a std::string (undefined), and an exhausted script has no reply: both
// return a non-null empty name to the query (null otherwise) and refuse the request after the
// step, so the genuine body never meets the undefined assignment.
extern "C" char* __wrap_setlocale( int aCategory, const char* aLocale )
{
    SCRIPT& s = g_script;

    if( !s.armed )
        return __real_setlocale( aCategory, aLocale );

    if( s.silent )
    {
        s.replyStorage = "C";
        return aLocale ? nullptr : s.replyStorage.data();
    }

    std::optional<std::string> reply;

    if( s.replies.empty() )
    {
        s.exhausted = true;

        if( !aLocale )
            reply = std::string();
    }
    else
    {
        reply = s.replies.front();
        s.replies.pop_front();

        if( !aLocale && !reply )
            s.undefined = true;
    }

    JSON call = { { "fn", "setlocale" } };
    call["category"] = aCategory == LC_NUMERIC ? JSON( "LC_NUMERIC" ) : JSON( aCategory );
    call["locale"] = aLocale ? hex( aLocale ) : JSON();
    call["reply"] = reply ? hex( *reply ) : JSON();
    s.calls.push_back( call );

    if( !reply )
    {
        if( aLocale )
            return nullptr;

        s.replyStorage.clear();
        return s.replyStorage.data();
    }

    s.replyStorage = *reply;
    return s.replyStorage.data();
}


namespace oracle::common_p001
{
ORACLE_WX_LOCALE::ORACLE_WX_LOCALE( const wxString& aName, const wxString& aShortName,
                                    const wxString& aLocale, bool aLoadDefault ) :
        m_id( g_script.silent ? 0 : g_script.nextId++ )
{
    g_script.wxLocales.insert( this );

    if( !g_script.silent )
    {
        g_script.calls.push_back( { { "fn", "wxLocale" },
                                    { "id", m_id },
                                    { "name", units( aName ) },
                                    { "short_name", units( aShortName ) },
                                    { "locale", units( aLocale ) },
                                    { "load_default", aLoadDefault } } );
    }
}


ORACLE_WX_LOCALE::ORACLE_WX_LOCALE( unsigned int aInjectedId ) : m_id( aInjectedId )
{
    g_script.wxLocales.insert( this );
}


ORACLE_WX_LOCALE::~ORACLE_WX_LOCALE()
{
    g_script.wxLocales.erase( this );

    if( !g_script.silent )
        g_script.calls.push_back( { { "fn", "~wxLocale" }, { "id", m_id } } );
}


void DeleteAllWxLocales()
{
    while( !g_script.wxLocales.empty() )
        delete *g_script.wxLocales.begin();
}
} // namespace oracle::common_p001


namespace
{
void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields,
                const std::string& aWhere )
{
    const std::string message =
            aWhere.empty() ? "unexpected or missing field" : "unexpected or missing field: " + aWhere;

    if( !aInput.is_object() || aInput.size() != aFields.size() )
        throw std::invalid_argument( message );

    for( const char* field : aFields )
    {
        if( !aInput.contains( field ) )
            throw std::invalid_argument( message );
    }
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );

    return aInput.at( aName ).get<std::string>();
}


// A JSON integer in int range; nlohmann stores "-0" as a signed zero, accepted here.
int readInt( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_number_integer()
        || ( aValue.is_number_unsigned()
             && aValue.get<uint64_t>() > static_cast<uint64_t>( INT_MAX ) )
        || ( !aValue.is_number_unsigned()
             && ( aValue.get<int64_t>() < INT_MIN || aValue.get<int64_t>() > INT_MAX ) ) )
    {
        throw std::invalid_argument( "integer out of range: " + aName );
    }

    return static_cast<int>( aValue.get<int64_t>() );
}


uint64_t readUnsigned( const JSON& aValue, const std::string& aName, uint64_t aMax )
{
    if( !aValue.is_number_integer() )
        throw std::invalid_argument( "integer out of range: " + aName );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();

        if( number > aMax )
            throw std::invalid_argument( "integer out of range: " + aName );

        return number;
    }

    const int64_t number = aValue.get<int64_t>();

    if( number != 0 )
        throw std::invalid_argument( "integer out of range: " + aName );

    return 0;
}


const JSON& readArray( const JSON& aInput, const char* aName, size_t aMax )
{
    const JSON& value = aInput.at( aName );

    if( !value.is_array() )
        throw std::invalid_argument( std::string( "expected array: " ) + aName );

    if( value.size() > aMax )
        throw std::invalid_argument( std::string( "too many entries: " ) + aName );

    return value;
}


std::string readBytes( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_string() )
        throw std::invalid_argument( "expected string: " + aName );

    const std::string& text = aValue.get_ref<const std::string&>();

    if( text.size() % 2 != 0 || text.size() > 2 * MAX_TEXT_BYTES
        || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
    {
        throw std::invalid_argument( "invalid hex: " + aName );
    }

    std::string bytes;
    bytes.reserve( text.size() / 2 );

    for( size_t i = 0; i < text.size(); i += 2 )
        bytes.push_back( static_cast<char>( std::stoi( text.substr( i, 2 ), nullptr, 16 ) ) );

    return bytes;
}


// A C string: no NUL byte.
std::string readCString( const JSON& aValue, const std::string& aName )
{
    std::string bytes = readBytes( aValue, aName );

    if( bytes.find( '\0' ) != std::string::npos )
        throw std::invalid_argument( "NUL byte: " + aName );

    return bytes;
}


JSON bits( double aValue )
{
    static constexpr char digits[] = "0123456789abcdef";
    const uint64_t        value = std::bit_cast<uint64_t>( aValue );
    std::string           text( 16, '0' );

    for( int i = 0; i < 16; ++i )
        text[15 - i] = digits[( value >> ( 4 * i ) ) & 15];

    return text;
}


JSON dpiScaling( const JSON& aInput )
{
    checkKeys( aInput, { "op", "function" }, "" );
    const std::string function = readText( aInput, "function" );
    double            value;

    if( function == "GetMaxScaleFactor" )
        value = DPI_SCALING::GetMaxScaleFactor();
    else if( function == "GetMinScaleFactor" )
        value = DPI_SCALING::GetMinScaleFactor();
    else if( function == "GetDefaultScaleFactor" )
        value = DPI_SCALING::GetDefaultScaleFactor();
    else
        throw std::invalid_argument( "unknown function" );

    return JSON{ { "value", bits( value ) } };
}


JSON executableNames( const JSON& aInput )
{
    checkKeys( aInput, { "op", "config" }, "" );
    const std::string config = readText( aInput, "config" );
    std::vector<std::pair<const char*, const wxString*>> names;

    if( config == "windows" )
    {
        names = oracle::common_p001::windows_config::ExecutableNames();
    }
    else if( config == "other" )
    {
        names = { { "CVPCB_EXE", &CVPCB_EXE },
                  { "PCBNEW_EXE", &PCBNEW_EXE },
                  { "EESCHEMA_EXE", &EESCHEMA_EXE },
                  { "GERBVIEW_EXE", &GERBVIEW_EXE },
                  { "PCB_CALCULATOR_EXE", &PCB_CALCULATOR_EXE },
                  { "PL_EDITOR_EXE", &PL_EDITOR_EXE } };
    }
    else
    {
        throw std::invalid_argument( "unknown configuration" );
    }

    JSON entries = JSON::array();

    for( const auto& [symbol, value] : names )
        entries.push_back( { { "symbol", symbol }, { "units", units( *value ) } } );

    return JSON{ { "names", entries } };
}


JSON testLayers( const JSON& aInput )
{
    checkKeys( aInput, { "op", "layers", "rhs", "lhs" }, "" );
    std::vector<PCB_LAYER_ID> layers;

    for( const JSON& layer : readArray( aInput, "layers", MAX_LAYERS ) )
        layers.push_back( static_cast<PCB_LAYER_ID>( readInt( layer, "layers" ) ) );

    // PCB_LAYER_ID has the fixed underlying type int: every int is a valid value.
    const PCB_LAYER_ID rhs = static_cast<PCB_LAYER_ID>( readInt( aInput.at( "rhs" ), "rhs" ) );
    const PCB_LAYER_ID lhs = static_cast<PCB_LAYER_ID>( readInt( aInput.at( "lhs" ), "lhs" ) );
    const LSEQ         seq( layers.begin(), layers.end() );
    return JSON{ { "value", seq.TestLayers( rhs, lhs ) } };
}


// Restores an unarmed, empty script and the source's initial statics, destroying every live
// object silently, however the request ends.
struct LOCALE_IO_CLEANUP
{
    ~LOCALE_IO_CLEANUP()
    {
        using namespace oracle::common_p001;
        g_script.armed = true;
        g_script.silent = true;

        while( unix_config::Live() )
            unix_config::Destruct();

        while( windows_config::Live() )
            windows_config::Destruct();

        DeleteAllWxLocales();
        unix_config::SetState( { 0, std::string(), nullptr } );
        windows_config::SetState( { 0, std::string(), nullptr } );
        g_script = SCRIPT();
    }
};


JSON localeIo( const JSON& aInput )
{
    using namespace oracle::common_p001;
    checkKeys( aInput, { "op", "config", "state", "live", "replies", "steps" }, "" );
    const std::string config = readText( aInput, "config" );
    bool              windows;

    if( config == "setlocale" )
        windows = false;
    else if( config == "wxlocale" )
        windows = true;
    else
        throw std::invalid_argument( "unknown configuration" );

    const JSON& initial = aInput.at( "state" );

    if( !initial.is_object() )
        throw std::invalid_argument( "expected object: state" );

    if( windows )
        checkKeys( initial, { "count", "user_locale", "wx_locale" }, "state" );
    else
        checkKeys( initial, { "count", "user_locale" }, "state" );

    const unsigned int count = static_cast<unsigned int>( readUnsigned(
            initial.at( "count" ), "state.count", std::numeric_limits<unsigned int>::max() ) );
    const std::string userLocale = readCString( initial.at( "user_locale" ), "state.user_locale" );
    bool              injectWxLocale = false;

    if( windows )
    {
        if( !initial.at( "wx_locale" ).is_boolean() )
            throw std::invalid_argument( "expected boolean: state.wx_locale" );

        injectWxLocale = initial.at( "wx_locale" ).get<bool>();
    }

    const size_t live = static_cast<size_t>( readUnsigned( aInput.at( "live" ), "live", MAX_STEPS ) );
    std::deque<std::optional<std::string>> replies;

    for( const JSON& reply : readArray( aInput, "replies", MAX_REPLIES ) )
    {
        if( reply.is_null() )
            replies.emplace_back();
        else
            replies.emplace_back( readCString( reply, "replies" ) );
    }

    std::vector<bool> steps;

    for( const JSON& step : readArray( aInput, "steps", MAX_STEPS ) )
    {
        if( step == "construct" )
            steps.push_back( true );
        else if( step == "destruct" )
            steps.push_back( false );
        else
            throw std::invalid_argument( "unknown step" );
    }

    size_t alive = live;

    for( bool construct : steps )
    {
        if( construct )
            ++alive;
        else if( alive-- == 0 )
            throw std::invalid_argument( "no live LOCALE_IO object" );
    }

    LOCALE_IO_CLEANUP cleanup;

    // The live objects of the injected history, created silently before the statics are set.
    g_script.armed = true;
    g_script.silent = true;

    for( size_t i = 0; i < live; ++i )
        windows ? windows_config::Construct() : unix_config::Construct();

    DeleteAllWxLocales();
    ORACLE_WX_LOCALE* injected = injectWxLocale ? new ORACLE_WX_LOCALE( 0u ) : nullptr;

    if( windows )
        windows_config::SetState( { count, userLocale, injected } );
    else
        unix_config::SetState( { count, userLocale, nullptr } );

    g_script.silent = false;
    g_script.replies = std::move( replies );
    JSON states = JSON::array();

    for( bool construct : steps )
    {
        if( construct )
            windows ? windows_config::Construct() : unix_config::Construct();
        else
            windows ? windows_config::Destruct() : unix_config::Destruct();

        if( g_script.undefined )
            throw std::invalid_argument( UNDEFINED );

        if( g_script.exhausted )
            throw std::invalid_argument( EXHAUSTED );

        const LOCALE_IO_STATE state = windows ? windows_config::GetState() : unix_config::GetState();
        JSON                  entry = { { "count", state.count }, { "user_locale", hex( state.userLocale ) } };

        if( windows )
            entry["wx_locale"] = state.wxLocale ? JSON( state.wxLocale->Id() ) : JSON();

        states.push_back( entry );
    }

    return JSON{ { "calls", g_script.calls },
                 { "states", states },
                 { "unused_replies", g_script.replies.size() } };
}


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );

    if( op == "dpi_scaling" )
        return dpiScaling( aInput );

    if( op == "executable_names" )
        return executableNames( aInput );

    if( op == "test_layers" )
        return testLayers( aInput );

    if( op == "locale_io" )
        return localeIo( aInput );

    throw std::invalid_argument( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterCommonPureP001( REGISTRY& aRegistry )
{
    aRegistry.Add( COMMON_P001_UNIT,
                   "common/{dpi_scaling,executable_names,locale_io,lseq}.cpp", run );
}
} // namespace oracle
