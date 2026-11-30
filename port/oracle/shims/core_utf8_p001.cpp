// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned libs/core/utf8.cpp (unit libs.core.application.ui.p001): UTF8::uni_forward,
// IsUTF8, UTF8( const wxString& ), UTF8( const wchar_t* ), operator=( const wxString& ),
// operator+=( unsigned ), wx_str(), operator wxString() and operator<<( std::ostream&, const
// UTF8& ). The bodies are the unchanged utf8.cpp of the core archive kimath links (no second
// copy); this adapter only calls them.
//
// Byte strings are exchanged as lower-case hex and wxString/wchar_t text as its wchar_t units.
// A UTF8 is built from a std::string, so embedded NUL bytes reach m_s. uni_forward reads the
// request's bytes through std::string::c_str(), so the terminator follows them; its result is
// reported as the value of a local initialised to 0xFFFFFFFF (which uni_forward never stores:
// its largest value is 0x1FFFFF), or null for a null aResult. wxCHECK and wxFAIL_MSG call
// wxOnAssert when a handler is installed (wx 3.2's default one is, without a wxApp, and it
// returns); a recording handler wraps it for each request and the reply lists each call, which
// must come from utf8.cpp or wxWidgets' strconv.cpp. Streams are a std::ostream over a recording
// buffer (or none), configured as the color4d.cpp adapter's: state, exception mask, adjustfield,
// width and fill. Every evaluation the requests can reach is defined; requests beyond the
// harness bounds are refused before any call. The adapter decodes and encodes values exactly
// and never computes a reply itself.
#include "registry.h"
#include <core/utf8.h>
#include <wx/debug.h>
#include <wx/string.h>
#include <cstdint>
#include <ios>
#include <optional>
#include <ostream>
#include <stdexcept>
#include <streambuf>
#include <string>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* CORE_UTF8_UNIT = "libs.core.application.ui.p001";
constexpr size_t      MAX_ITEMS = 4096;
constexpr int64_t     MAX_WIDTH = 4096;
constexpr int64_t     MAX_CAPACITY = 4096;
constexpr unsigned    UNSTORED = 0xFFFFFFFFu;

[[noreturn]] void Fail( const std::string& aWhy )
{
    throw std::invalid_argument( aWhy );
}


void Keys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() )
        Fail( "expected object" );
    if( aInput.size() != aFields.size() )
        Fail( "unexpected or missing field" );
    for( const char* field : aFields )
        if( !aInput.contains( field ) )
            Fail( "unexpected or missing field" );
}


std::string ReadText( const JSON& aInput, const char* aName )
{
    if( !aInput.is_object() || !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        Fail( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


bool ReadBool( const JSON& aInput, const char* aName )
{
    if( !aInput.at( aName ).is_boolean() )
        Fail( std::string( "expected boolean: " ) + aName );
    return aInput.at( aName ).get<bool>();
}


// A JSON integer within [aMin, aMax].
int64_t ReadInteger( const JSON& aValue, int64_t aMin, int64_t aMax, const char* aName )
{
    if( !aValue.is_number_integer() )
        Fail( std::string( "expected integer: " ) + aName );
    if( aValue.is_number_unsigned() )
    {
        const uint64_t v = aValue.get<uint64_t>();
        if( aMax < 0 || v > static_cast<uint64_t>( aMax ) || ( aMin > 0 && v < uint64_t( aMin ) ) )
            Fail( std::string( "integer out of range: " ) + aName );
        return static_cast<int64_t>( v );
    }
    const int64_t v = aValue.get<int64_t>();
    if( v < aMin || v > aMax )
        Fail( std::string( "integer out of range: " ) + aName );
    return v;
}


std::string HexBytes( const std::string& aBytes )
{
    static const char* digits = "0123456789abcdef";
    std::string        out;
    for( unsigned char c : aBytes )
    {
        out.push_back( digits[c >> 4] );
        out.push_back( digits[c & 15] );
    }
    return out;
}


std::string ReadHex( const JSON& aValue, const char* aName )
{
    if( !aValue.is_string() )
        Fail( std::string( "expected hex: " ) + aName );
    const std::string text = aValue.get<std::string>();
    if( text.size() % 2 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos
        || text.size() / 2 > MAX_ITEMS )
        Fail( std::string( "invalid hex: " ) + aName );
    std::string out;
    for( size_t i = 0; i < text.size(); i += 2 )
        out.push_back( static_cast<char>( std::stoi( text.substr( i, 2 ), nullptr, 16 ) ) );
    return out;
}


const JSON& ReadArray( const JSON& aValue, const char* aName )
{
    if( !aValue.is_array() || aValue.size() > MAX_ITEMS )
        Fail( std::string( "expected array: " ) + aName );
    return aValue;
}


std::wstring ReadUnits( const JSON& aValue )
{
    std::wstring out;
    for( const JSON& unit : ReadArray( aValue, "units" ) )
        out.push_back( static_cast<wchar_t>( ReadInteger( unit, INT32_MIN, INT32_MAX, "units" ) ) );
    return out;
}


JSON UnitsOf( const wxString& aText )
{
    JSON out = JSON::array();
    for( wchar_t unit : aText.ToStdWstring() )
        out.push_back( static_cast<int32_t>( unit ) );
    return out;
}

// ---------------------------------------------------------------------------------------------
// wxOnAssert recording.

JSON*             g_assertions = nullptr;
bool              g_foreignAssertion = false;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc,
                      const wxString& aCond, const wxString& aMsg )
{
    if( g_assertions )
    {
        std::string file;
        if( aFile.EndsWith( wxS( "libs/core/utf8.cpp" ) ) )
            file = "utf8.cpp";
        else if( aFile.EndsWith( wxS( "src/common/strconv.cpp" ) ) )
            file = "strconv.cpp";
        else
            g_foreignAssertion = true;

        g_assertions->push_back( JSON{ { "file", file },
                                       { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one request, and only if a handler
/// is installed (wxCHECK_MSG and wxFAIL_MSG call wxOnAssert only then).
class ASSERTION_SCOPE
{
public:
    explicit ASSERTION_SCOPE( JSON& aCalls )
    {
        g_assertions = &aCalls;
        g_foreignAssertion = false;
        g_wrappedHandler = wxTheAssertHandler;

        if( g_wrappedHandler )
            wxSetAssertHandler( RecordAssertion );
    }

    ~ASSERTION_SCOPE()
    {
        if( g_wrappedHandler )
            wxSetAssertHandler( g_wrappedHandler );

        g_assertions = nullptr;
        g_wrappedHandler = nullptr;
    }

    static bool Foreign() { return g_foreignAssertion; }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};

// ---------------------------------------------------------------------------------------------
// Streams.

/// A buffer with no put area: overflow accepts up to the capacity (unbounded without one).
class SINK : public std::streambuf
{
public:
    explicit SINK( std::optional<size_t> aCapacity ) : m_capacity( aCapacity ) {}

    std::string bytes;

protected:
    int_type overflow( int_type aChar ) override
    {
        if( traits_type::eq_int_type( aChar, traits_type::eof() ) )
            return traits_type::not_eof( aChar );

        if( m_capacity && bytes.size() >= *m_capacity )
            return traits_type::eof();

        bytes.push_back( traits_type::to_char_type( aChar ) );
        return aChar;
    }

private:
    std::optional<size_t> m_capacity;
};


std::ios::iostate ReadState( const JSON& aValue )
{
    Keys( aValue, { "bad", "eof", "fail" } );
    std::ios::iostate state = std::ios::goodbit;

    if( ReadBool( aValue, "bad" ) )
        state |= std::ios::badbit;
    if( ReadBool( aValue, "eof" ) )
        state |= std::ios::eofbit;
    if( ReadBool( aValue, "fail" ) )
        state |= std::ios::failbit;

    return state;
}


JSON StateJSON( std::ios::iostate aState )
{
    return JSON{ { "bad", ( aState & std::ios::badbit ) != 0 },
                 { "eof", ( aState & std::ios::eofbit ) != 0 },
                 { "fail", ( aState & std::ios::failbit ) != 0 } };
}


JSON Stream( const JSON& aInput )
{
    Keys( aInput, { "op", "bytes", "stream" } );
    const UTF8  text( ReadHex( aInput.at( "bytes" ), "bytes" ) );
    const JSON& spec = aInput.at( "stream" );
    Keys( spec, { "state", "exceptions", "flags", "width", "fill", "buffer" } );
    const std::ios::iostate state = ReadState( spec.at( "state" ) );
    const std::ios::iostate mask = ReadState( spec.at( "exceptions" ) );
    const JSON&             flagList = spec.at( "flags" );
    std::ios::fmtflags      flags{};

    if( !flagList.is_array() || flagList.size() > 3 )
        Fail( "expected flags" );

    for( const JSON& flag : flagList )
    {
        const std::string  name = flag.is_string() ? flag.get<std::string>() : std::string();
        std::ios::fmtflags bit{};

        if( name == "left" )
            bit = std::ios::left;
        else if( name == "right" )
            bit = std::ios::right;
        else if( name == "internal" )
            bit = std::ios::internal;
        else
            Fail( "expected flags" );

        if( flags & bit )
            Fail( "expected flags" );

        flags |= bit;
    }

    const int64_t width = ReadInteger( spec.at( "width" ), -MAX_WIDTH, MAX_WIDTH, "width" );
    const char    fill = static_cast<char>( ReadInteger( spec.at( "fill" ), 0, 255, "fill" ) );
    const JSON&   buffer = spec.at( "buffer" );
    std::optional<size_t> capacity;

    if( !buffer.is_null() )
    {
        Keys( buffer, { "capacity" } );

        if( !buffer.at( "capacity" ).is_null() )
            capacity = ReadInteger( buffer.at( "capacity" ), 0, MAX_CAPACITY, "capacity" );
    }

    std::optional<SINK> sink;

    if( !buffer.is_null() )
        sink.emplace( capacity );

    std::ostream os( sink ? &*sink : nullptr );
    os.setf( flags );
    os.width( width );
    os.fill( fill );
    os.clear( state );
    bool setupThrew = false;

    try
    {
        os.exceptions( mask );
    }
    catch( const std::ios_base::failure& )
    {
        setupThrew = true;
    }

    const char* outcome = "returned";
    bool        same = false;

    try
    {
        same = &( os << text ) == &os;
    }
    catch( const std::ios_base::failure& )
    {
        outcome = "failure";
    }

    return JSON{ { "bytes", HexBytes( sink ? sink->bytes : std::string() ) },
                 { "state", StateJSON( os.rdstate() ) },
                 { "width", static_cast<int64_t>( os.width() ) },
                 { "outcome", outcome },
                 { "setup_threw", setupThrew },
                 { "self", same } };
}


JSON Evaluate( const std::string& aOp, const JSON& aInput )
{
    if( aOp == "uni_forward" )
    {
        Keys( aInput, { "op", "bytes", "result" } );
        const std::string bytes = ReadHex( aInput.at( "bytes" ), "bytes" );
        const bool        want = ReadBool( aInput, "result" );
        unsigned          result = UNSTORED;
        const int         count = UTF8::uni_forward(
                reinterpret_cast<const unsigned char*>( bytes.c_str() ), want ? &result : nullptr );
        return JSON{ { "count", count }, { "result", want ? JSON( result ) : JSON() } };
    }
    else if( aOp == "is_utf8" )
    {
        Keys( aInput, { "op", "bytes" } );
        const std::string bytes = ReadHex( aInput.at( "bytes" ), "bytes" );
        return JSON{ { "value", IsUTF8( bytes.c_str() ) } };
    }
    else if( aOp == "from_wxstring" || aOp == "from_wchar" )
    {
        Keys( aInput, { "op", "units" } );
        const std::wstring units = ReadUnits( aInput.at( "units" ) );
        if( aOp == "from_wxstring" )
        {
            const UTF8 made( wxString( units.data(), units.size() ) );
            return JSON{ { "bytes", HexBytes( made ) } };
        }
        const UTF8 made( units.c_str() );
        return JSON{ { "bytes", HexBytes( made ) } };
    }
    else if( aOp == "assign_wxstring" )
    {
        Keys( aInput, { "op", "initial", "units" } );
        UTF8               text( ReadHex( aInput.at( "initial" ), "initial" ) );
        const std::wstring units = ReadUnits( aInput.at( "units" ) );
        const wxString     value( units.data(), units.size() );
        const bool         same = &( text = value ) == &text;
        return JSON{ { "bytes", HexBytes( text ) }, { "self", same } };
    }
    else if( aOp == "append_unicode" )
    {
        Keys( aInput, { "op", "initial", "ws" } );
        UTF8                  text( ReadHex( aInput.at( "initial" ), "initial" ) );
        std::vector<unsigned> ws;
        for( const JSON& w : ReadArray( aInput.at( "ws" ), "ws" ) )
            ws.push_back( static_cast<unsigned>( ReadInteger( w, 0, UINT32_MAX, "ws" ) ) );
        bool same = true;
        for( unsigned w : ws )
        {
            const UTF8& returned = ( text += w );
            same = same && &returned == &text;
        }
        return JSON{ { "bytes", HexBytes( text ) }, { "self", same } };
    }
    else if( aOp == "wx_str" || aOp == "to_wxstring" )
    {
        Keys( aInput, { "op", "bytes" } );
        const UTF8 text( ReadHex( aInput.at( "bytes" ), "bytes" ) );
        if( aOp == "wx_str" )
            return JSON{ { "units", UnitsOf( text.wx_str() ) } };
        return JSON{ { "units", UnitsOf( static_cast<wxString>( text ) ) } };
    }
    else if( aOp == "stream" )
    {
        return Stream( aInput );
    }

    Fail( "unknown operation" );
}


JSON Run( const JSON& aInput )
{
    const std::string op = ReadText( aInput, "op" );
    JSON              assertions = JSON::array();
    JSON              result;

    {
        ASSERTION_SCOPE scope( assertions );
        result = Evaluate( op, aInput );

        if( ASSERTION_SCOPE::Foreign() )
            throw std::runtime_error( "unexpected wx assertion site" );
    }

    result["assertions"] = std::move( assertions );
    return result;
}
} // namespace


namespace oracle
{
void RegisterCoreUtf8P001( REGISTRY& aRegistry )
{
    aRegistry.Add( CORE_UTF8_UNIT, "libs/core/utf8.cpp", Run );
}
} // namespace oracle
