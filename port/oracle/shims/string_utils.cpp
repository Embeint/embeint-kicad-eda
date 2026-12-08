// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include "isolation.h"
#include <string_utils.h>
#include <wx/arrstr.h>
#include <algorithm>
#include <climits>
#include <cstdio>
#include <cstring>
#include <memory>
#include <sys/stat.h>
#include <fcntl.h>
#include <ctime>
#include <unistd.h>

// These two source-owned helpers have external linkage but no header declaration.
bool ApplyModifier( double&, const wxString& );
bool convertSeparators( wxString* );

namespace
{
struct STRING_CLOCK_SCRIPT
{
    std::tm  value{};
    unsigned calls = 0;
};
STRING_CLOCK_SCRIPT* stringClock = nullptr;
struct STRING_CLOCK_SCOPE
{
    STRING_CLOCK_SCRIPT* previous;
    explicit STRING_CLOCK_SCOPE( STRING_CLOCK_SCRIPT& script ) :
            previous( stringClock )
    {
        stringClock = &script;
    }
    ~STRING_CLOCK_SCOPE() { stringClock = previous; }
};
} // namespace
extern "C" std::tm* __real__ZN10wxDateTime8GetTmNowEP2tm( std::tm* );
extern "C" std::tm* __wrap__ZN10wxDateTime8GetTmNowEP2tm( std::tm* output )
{
    if( !stringClock )
        return __real__ZN10wxDateTime8GetTmNowEP2tm( output );
    if( !output )
        throw std::invalid_argument( "null clock result" );
    ++stringClock->calls;
    *output = stringClock->value;
    return output;
}

// The project environment resolver is outside this bucket and absent from the
// own-library reference closure. A reached unavailable call fails explicitly;
// no project state or successful resolution is fabricated.
extern "C" wxString __wrap__Z19ResolveUriByEnvVarsRK8wxStringPK7PROJECT( const wxString&, const PROJECT* )
{
    throw oracle::UNPORTED( "ResolveUriByEnvVars", "common.application.ui.p003" );
}

namespace oracle
{
namespace
{
    constexpr const char* UNIT_ID = "common.application.ui.p035";
    const JSON&           at( const JSON& v, const char* key )
    {
        static const JSON null;
        return v.is_object() && v.contains( key ) ? v.at( key ) : null;
    }
    void fields( const JSON& v, std::initializer_list<const char*> names )
    {
        if( !v.is_object() || v.size() != names.size() )
            throw std::invalid_argument( "unexpected fields" );
        for( auto n : names )
            if( !v.contains( n ) )
                throw std::invalid_argument( "unexpected fields" );
    }
    void array( const JSON& v, size_t n )
    {
        if( !v.is_array() || v.size() > n )
            throw std::invalid_argument( "expected bounded array" );
    }
    int integer( const JSON& v )
    {
        if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT_MAX ) )
            throw std::invalid_argument( "expected int32" );
        auto n = v.get<int64_t>();
        if( n < INT_MIN || n > INT_MAX )
            throw std::invalid_argument( "expected int32" );
        return n;
    }
    uint64_t uint( const JSON& v )
    {
        if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
            throw std::invalid_argument( "expected uint64" );
        return v.get<uint64_t>();
    }
    bool boolean( const JSON& v )
    {
        if( !v.is_boolean() )
            throw std::invalid_argument( "expected boolean" );
        return v.get<bool>();
    }
    std::vector<unsigned char> bytes( const JSON& v )
    {
        array( v, 65536 );
        std::vector<unsigned char> out;
        for( const auto& x : v )
        {
            auto n = uint( x );
            if( n > 255 )
                throw std::invalid_argument( "expected byte" );
            out.push_back( n );
        }
        return out;
    }
    wxString text( const JSON& v )
    {
        array( v, 32768 );
        std::wstring units;
        for( const auto& c : v )
            units.push_back( static_cast<wchar_t>( integer( c ) ) );
        return wxString( units.data(), units.size() );
    }
    JSON text( const wxString& v )
    {
        JSON out = JSON::array();
        for( auto c : v )
            out.push_back( static_cast<int32_t>( c.GetValue() ) );
        return out;
    }
    JSON texts( const std::vector<wxString>& v )
    {
        JSON out = JSON::array();
        for( const auto& x : v )
            out.push_back( text( x ) );
        return out;
    }
    JSON string( const wxString& v )
    {
        return JSON{ { "text", text( v ) } };
    }
    JSON byte_string( const std::string& v )
    {
        JSON out = JSON::array();
        for( unsigned char c : v )
            out.push_back( c );
        return out;
    }
    double number( const JSON& v )
    {
        auto   b = uint( v );
        double n;
        std::memcpy( &n, &b, 8 );
        return n;
    }
    uint64_t bits( double v )
    {
        uint64_t b;
        std::memcpy( &b, &v, 8 );
        return b;
    }

    // Only guards run here: every returned result below comes from the complete,
    // unchanged pinned string_utils.cpp already owned by font-reference.
    void checked_number( int64_t n )
    {
        if( n < INT_MIN || n > INT_MAX )
            throw std::invalid_argument( "numeric comparison overflow" );
    }
    void guard_compare( const wxString& a, const wxString& b, bool ignore )
    {
        size_t i = 0, j = 0;
        while( i < a.length() && j < b.length() )
        {
            wxUniChar c1 = a[i], c2 = b[j];
            if( wxIsdigit( c1 ) && wxIsdigit( c2 ) )
            {
                int64_t n1 = 0, n2 = 0;
                do
                {
                    c1 = a[i];
                    checked_number( n1 * 10 );
                    n1 *= 10;
                    checked_number( n1 + static_cast<int>( c1 ) );
                    n1 += static_cast<int>( c1 );
                    checked_number( n1 - 48 );
                    n1 -= 48;
                    ++i;
                } while( i < a.length() && wxIsdigit( a[i] ) );
                do
                {
                    c2 = b[j];
                    checked_number( n2 * 10 );
                    n2 *= 10;
                    checked_number( n2 + static_cast<int>( c2 ) );
                    n2 += static_cast<int>( c2 );
                    checked_number( n2 - 48 );
                    n2 -= 48;
                    ++j;
                } while( j < b.length() && wxIsdigit( b[j] ) );
                if( n1 != n2 )
                    return;
                c1 = i < a.length() ? a[i] : wxUniChar( 0 );
                c2 = j < b.length() ? b[j] : wxUniChar( 0 );
            }
            if( ignore )
            {
                if( c1 != c2 && wxToupper( c1 ) != wxToupper( c2 ) )
                    return;
            }
            else if( c1 != c2 )
                return;
            if( i < a.length() )
                ++i;
            if( j < b.length() )
                ++j;
        }
    }
    void guard_trailing( const wxString& s )
    {
        int64_t n = 0, base = 1;
        for( size_t i = s.length(); i > 0; )
        {
            auto c = s[--i].GetValue();
            if( c < 48 || c > 57 )
                return;
            auto part = ( c - 48 ) * base;
            if( part > INT_MAX || n + part > INT_MAX )
                throw std::invalid_argument( "trailing integer overflow" );
            n += part;
            if( base * 10 > INT_MAX )
                throw std::invalid_argument( "trailing integer overflow" );
            base *= 10;
        }
    }
    void guard_unescape( const wxString& s, size_t depth = 0 )
    {
        if( depth > 128 )
            throw std::invalid_argument( "unescape recursion limit" );
        if( s.length() <= 2 )
            return;
        wxUniChar ch = 0;
        for( size_t i = 0; i < s.length(); ++i )
        {
            auto prev = ch;
            ch = s[i];
            if( ch != '{' )
                continue;
            wxString token;
            int      nesting = 1;
            bool     terminated = false;
            for( ++i; i < s.length(); ++i )
            {
                ch = s[i];
                if( ch == '{' )
                    ++nesting;
                else if( ch == '}' )
                    --nesting;
                if( nesting <= 0 )
                {
                    terminated = true;
                    break;
                }
                token << ch;
            }
            bool known = false;
            for( auto literal : { "dblquote", "quote", "lt", "gt", "backslash", "slash", "bar", "comma", "colon",
                                  "space", "dollar", "tab", "return", "brace" } )
                if( token == literal )
                    known = true;
            if( !terminated || prev == '$' || prev == '~' || prev == '^' || prev == '_' || !known )
                guard_unescape( token, depth + 1 );
        }
    }
    // Preserve escaped-dash rules while bounding only ranges actually reached by
    // ExpandStackedPinNotation. This copy supplies no expansion/output values.
    bool special( wxUniChar c )
    {
        return c == '[' || c == ']' || c == ',' || c == '-' || c == '\\';
    }
    bool escaped( const wxString& s, size_t i )
    {
        return s[i] == '\\' && i + 1 < s.length() && special( s[i + 1] );
    }
    wxString unescape_pin( const wxString& s )
    {
        wxString out;
        for( size_t i = 0; i < s.length(); ++i )
        {
            if( escaped( s, i ) )
                ++i;
            out << s[i];
        }
        return out;
    }
    std::pair<wxString, long> alpha_pin( const wxString& s )
    {
        size_t start = s.length();
        long   n = -1;
        for( size_t i = s.length(); i > 0; )
        {
            --i;
            if( !wxIsdigit( s[i] ) )
            {
                start = i + 1;
                break;
            }
            if( i == 0 )
                start = 0;
        }
        if( start < s.length() )
        {
            auto prefix = s.Left( start );
            s.Mid( start ).ToLong( &n );
            return { prefix, n };
        }
        return { wxString(), -1 };
    }
    void guard_pins( const wxString& s )
    {
        if( !s.StartsWith( "[" ) || !s.EndsWith( "]" ) )
            return;
        auto                  inner = s.Mid( 1, s.length() - 2 );
        std::vector<wxString> parts;
        wxString              current;
        for( size_t i = 0; i < inner.length(); ++i )
        {
            if( escaped( inner, i ) )
            {
                current << inner[i] << inner[i + 1];
                ++i;
            }
            else if( inner[i] == ',' )
            {
                parts.push_back( current );
                current.clear();
            }
            else
                current << inner[i];
        }
        parts.push_back( current );
        size_t count = 0;
        for( auto part : parts )
        {
            part.Trim( true ).Trim( false );
            if( part.empty() )
                continue;
            int dash = -1;
            for( size_t i = 0; i < part.length(); ++i )
            {
                if( escaped( part, i ) )
                    ++i;
                else if( part[i] == '-' )
                {
                    dash = i;
                    break;
                }
            }
            if( dash >= 0 )
            {
                auto a = unescape_pin( part.Left( dash ) ), b = unescape_pin( part.Mid( dash + 1 ) );
                a.Trim( true ).Trim( false );
                b.Trim( true ).Trim( false );
                auto [pa, na] = alpha_pin( a );
                auto [pb, nb] = alpha_pin( b );
                if( pa != pb || na == -1 || nb == -1 || na > nb )
                    return;
                if( nb == LONG_MAX )
                    throw std::invalid_argument( "pin range increment overflow" );
                auto n = static_cast<unsigned long>( nb ) - static_cast<unsigned long>( na ) + 1;
                if( n > 16384 - count )
                    throw std::invalid_argument( "pin expansion limit" );
                count += n;
            }
            else
            {
                if( count == 16384 )
                    throw std::invalid_argument( "pin expansion limit" );
                ++count;
            }
        }
    }
    size_t guard_alias( std::vector<unsigned char> buf, size_t source, size_t dest, int size )
    {
        if( size <= 0 )
            return 0;
        if( dest > buf.size() || static_cast<size_t>( size ) > buf.size() - dest )
            throw std::invalid_argument( "delimiter destination bounds" );
        size_t pos = source, dst = dest, limit = dest + size - 1;
        bool   inside = false;
        auto   read = [&]()
        {
            if( pos >= buf.size() )
                throw std::invalid_argument( "unterminated delimited source" );
            return buf[pos++];
        };
        for( ;; )
        {
            auto c = read();
            if( !c || dst >= limit )
                break;
            if( c == '"' )
            {
                if( inside )
                    break;
                inside = true;
            }
            else if( inside )
            {
                if( c == '\\' )
                {
                    c = read();
                    if( !c )
                        break;
                    if( c != '"' && c != '\\' )
                        buf[dst++] = '\\';
                    if( dst < limit )
                        buf[dst++] = c;
                }
                else
                    buf[dst++] = c;
            }
        }
        return pos - source;
    }
    struct URI_FIXTURE
    {
        int         cwd = -1;
        std::string directory;
        URI_FIXTURE()
        {
            cwd = open( ".", O_RDONLY | O_DIRECTORY );
            if( cwd < 0 )
                throw std::runtime_error( "fixture cwd" );
            char path[] = "/tmp/kicad-string-uri-XXXXXX";
            auto root = mkdtemp( path );
            if( !root )
                throw std::runtime_error( "fixture mkdir" );
            directory = root;
            if( chdir( root ) )
                throw std::runtime_error( "fixture chdir" );
            FILE* f = std::fopen( "file", "wb" );
            if( !f )
                throw std::runtime_error( "fixture file" );
            std::fclose( f );
            if( mkdir( "dir", 0700 ) )
                throw std::runtime_error( "fixture directory" );
        }
        ~URI_FIXTURE()
        {
            unlink( "file" );
            rmdir( "dir" );
            if( cwd >= 0 )
            {
                const int restored = fchdir( cwd );
                (void) restored;
                close( cwd );
            }
            if( !directory.empty() )
                rmdir( directory.c_str() );
        }
    };
    JSON operation( const JSON& v )
    {
        if( !at( v, "op" ).is_string() )
            throw std::invalid_argument( "missing operation" );
        auto op = v.at( "op" ).get<std::string>();
#define CHECK( ... ) fields( v, { "op", __VA_ARGS__ } )
#define ONE( name, call )                                                                                              \
    if( op == name )                                                                                                   \
    {                                                                                                                  \
        CHECK( "text" );                                                                                               \
        auto s = text( v.at( "text" ) );                                                                               \
        return string( call );                                                                                         \
    }
        if( op == "defaults" )
        {
            CHECK();
            std::string b = "/";
            wxString    w = "*", z = "1.000";
            ReplaceIllegalFileNameChars( b );
            ReplaceIllegalFileNameChars( w );
            StripTrailingZeros( z );
            return { { "wildcard", WildCompareString( "a", "A" ) },
                     { "compare", StrNumCmp( "a", "A" ) },
                     { "bytes", byte_string( b ) },
                     { "wide", text( w ) },
                     { "zeros", text( z ) },
                     { "pins", texts( ExpandStackedPinNotation( "[1,2]" ) ) },
                     { "uri", text( ConvertPathToFileUri( "~" ) ) } };
        }
        ONE( "overbar", ConvertToNewOverbarNotation( s ) );
        if( op == "unescape" )
        {
            CHECK( "text" );
            auto s = text( v.at( "text" ) );
            guard_unescape( s );
            return string( UnescapeString( s ) );
        }
        ONE( "escape_html", EscapeHTML( s ) );
        ONE( "escape_pin", EscapeStackedPinItem( s ) );
        ONE( "title", TitleCaps( s ) );
        ONE( "initial", InitialCaps( s ) );
        ONE( "unescape_html", UnescapeHTML( s ) );
        ONE( "remove_html", RemoveHTMLTags( s ) );
        ONE( "linkify", LinkifyHTML( s ) );
        ONE( "normalize_uri", NormalizeFileUri( s ) );
        if( op == "escape" )
        {
            CHECK( "text", "context" );
            auto c = integer( v.at( "context" ) );
            if( c < 0 || c > 15 )
                throw std::invalid_argument( "escape enum domain" );
            return string( EscapeString( text( v.at( "text" ) ), static_cast<ESCAPE_CONTEXT>( c ) ) );
        }
        if( op == "smart" )
        {
            CHECK( "text" );
            auto s = text( v.at( "text" ) );
            bool changed = ConvertSmartQuotesAndDashes( &s );
            return { { "text", text( s ) }, { "changed", changed } };
        }
        if( op == "graphemes" )
        {
            CHECK( "text" );
            return { { "texts", texts( SplitGraphemeClusters( text( v.at( "text" ) ) ) ) } };
        }
        if( op == "escaped_utf8" )
        {
            CHECK( "text" );
            return { { "bytes", byte_string( EscapedUTF8( text( v.at( "text" ) ) ) ) } };
        }
        if( op == "from_utf8" )
        {
            CHECK( "bytes", "length" );
            auto        b = bytes( v.at( "bytes" ) );
            std::string s( b.begin(), b.end() );
            return string( boolean( v.at( "length" ) ) ? From_UTF8( s ) : From_UTF8( s.c_str() ) );
        }
        if( op == "from_null" )
        {
            CHECK();
            return string( From_UTF8( static_cast<const char*>( nullptr ) ) );
        }
        if( op == "is_url" )
        {
            CHECK( "text" );
            return { { "value", IsURL( text( v.at( "text" ) ) ) } };
        }
        if( op == "printable" )
        {
            CHECK( "text" );
            return { { "value", PrintableCharCount( text( v.at( "text" ) ) ) } };
        }
        if( op == "empty" )
        {
            CHECK( "text" );
            return { { "value", NoPrintableChars( text( v.at( "text" ) ) ) } };
        }
        if( op == "full_filename" )
        {
            CHECK( "text" );
            return { { "value", IsFullFileNameValid( text( v.at( "text" ) ) ) } };
        }
        if( op == "trailing" )
        {
            CHECK( "text" );
            auto s = text( v.at( "text" ) );
            guard_trailing( s );
            return { { "value", GetTrailingInt( s ) } };
        }
        if( op == "illegal" )
        {
            CHECK();
            return string( GetIllegalFileNameWxChars() );
        }
        if( op == "replace_bytes" )
        {
            CHECK( "bytes", "replacement" );
            auto        b = bytes( v.at( "bytes" ) );
            std::string s( b.begin(), b.end() );
            bool        changed = ReplaceIllegalFileNameChars( s, integer( v.at( "replacement" ) ) );
            return { { "bytes", byte_string( s ) }, { "changed", changed } };
        }
        if( op == "replace_wide" )
        {
            CHECK( "text", "replacement" );
            auto s = text( v.at( "text" ) );
            bool changed = ReplaceIllegalFileNameChars( s, integer( v.at( "replacement" ) ) );
            return { { "text", text( s ) }, { "changed", changed } };
        }
        if( op == "split" )
        {
            CHECK( "text", "splitter", "initial" );
            const auto& initial = v.at( "initial" );
            array( initial, 100 );
            wxArrayString out;
            for( const auto& r : initial )
                out.Add( text( r ) );
            wxStringSplit( text( v.at( "text" ) ), out, static_cast<wchar_t>( integer( v.at( "splitter" ) ) ) );
            JSON values = JSON::array();
            for( auto& s : out )
                values.push_back( text( s ) );
            return { { "texts", values } };
        }
        if( op == "compare" )
        {
            CHECK( "first", "second", "ignore" );
            auto a = text( v.at( "first" ) ), b = text( v.at( "second" ) );
            bool ignore = boolean( v.at( "ignore" ) );
            guard_compare( a, b, ignore );
            return { { "value", StrNumCmp( a, b, ignore ? CMP_T::IGNORE_CASE : CMP_T::CASE_SENSITIVE ) } };
        }
        if( op == "wildcard" )
        {
            CHECK( "first", "second", "sensitive" );
            return { { "value", WildCompareString( text( v.at( "first" ) ), text( v.at( "second" ) ),
                                                   boolean( v.at( "sensitive" ) ) ) } };
        }
        if( op == "value_compare" )
        {
            CHECK( "first", "second" );
            auto a = text( v.at( "first" ) ), b = text( v.at( "second" ) );
            guard_unescape( a );
            guard_unescape( b );
            return { { "value", ValueStringCompare( a, b ) } };
        }
        if( op == "modifier" )
        {
            CHECK( "text", "bits" );
            double n = number( v.at( "bits" ) );
            bool   ok = ApplyModifier( n, text( v.at( "text" ) ) );
            return { { "value", ok }, { "bits", bits( n ) } };
        }
        if( op == "separators" )
        {
            CHECK( "text" );
            auto s = text( v.at( "text" ) );
            bool ok = convertSeparators( &s );
            return { { "text", text( s ) }, { "value", ok } };
        }
        if( op == "split_number" )
        {
            CHECK( "text" );
            wxString a, b, c;
            int      n = SplitString( text( v.at( "text" ) ), &a, &b, &c );
            return { { "begin", text( a ) }, { "digits", text( b ) }, { "end", text( c ) }, { "value", n } };
        }
        if( op == "split_alias" )
        {
            CHECK( "slots", "ids" );
            const auto& input = v.at( "slots" );
            array( input, 16 );
            std::vector<wxString> slots;
            for( const auto& s : input )
                slots.push_back( text( s ) );
            const auto& ids = v.at( "ids" );
            array( ids, 4 );
            if( ids.size() != 4 )
                throw std::invalid_argument( "split slot bounds" );
            std::vector<size_t> positions;
            for( const auto& id : ids )
            {
                auto n = uint( id );
                if( n >= slots.size() )
                    throw std::invalid_argument( "split slot bounds" );
                positions.push_back( n );
            }
            int n = SplitString( slots[positions[0]], &slots[positions[1]], &slots[positions[2]],
                                 &slots[positions[3]] );
            return { { "slots", texts( slots ) }, { "value", n } };
        }
        if( op == "quacks" )
        {
            CHECK( "text", "bits", "output" );
            auto s = text( v.at( "text" ) );
            guard_unescape( s );
            double n = number( v.at( "bits" ) );
            bool   ok = QuacksLikeADuck( s, boolean( v.at( "output" ) ) ? &n : nullptr );
            return { { "value", ok }, { "bits", bits( n ) } };
        }
        if( op == "strip_zeros" )
        {
            CHECK( "text", "allowed" );
            auto s = text( v.at( "text" ) );
            auto n = uint( v.at( "allowed" ) );
            if( n > UINT_MAX )
                throw std::invalid_argument( "expected uint32" );
            StripTrailingZeros( s, n );
            return string( s );
        }
        if( op == "format" )
        {
            CHECK( "bits", "kind", "precision" );
            double n = number( v.at( "bits" ) );
            if( !v.at( "kind" ).is_string() )
                throw std::invalid_argument( "format kind" );
            auto kind = v.at( "kind" ).get<std::string>();
            if( kind == "fmt" )
                return { { "bytes", byte_string( FormatDouble2Str( n ) ) } };
            if( kind == "ui" )
                return { { "bytes", byte_string( UIDouble2Str( n ) ) } };
            if( kind == "trimmed" )
            {
                int p = integer( v.at( "precision" ) );
                if( p > 100 )
                    throw std::invalid_argument( "decimal precision limit" );
                return string( FormatTrimmedDecimal( n, p ) );
            }
            throw std::invalid_argument( "format kind" );
        }
        if( op == "pin_display" )
        {
            CHECK( "text" );
            return { { "texts", texts( SplitStackedPinDisplayItems( text( v.at( "text" ) ) ) ) } };
        }
        if( op == "expand_pins" )
        {
            CHECK( "text", "valid", "output" );
            auto s = text( v.at( "text" ) );
            guard_pins( s );
            bool valid = boolean( v.at( "valid" ) );
            auto out = ExpandStackedPinNotation( s, boolean( v.at( "output" ) ) ? &valid : nullptr );
            return { { "texts", texts( out ) }, { "valid", valid } };
        }
        if( op == "path_uri" )
        {
            CHECK( "text", "project" );
            auto s = text( v.at( "text" ) );
            if( boolean( v.at( "project" ) ) )
                throw UNPORTED( "PROJECT::PROJECT", "common.application.ui.p031" );
            return RunIsolated(
                    [&]()
                    {
                        URI_FIXTURE fixture;
                        return string( ConvertPathToFileUri( s, nullptr ) );
                    } );
        }
        if( op == "clock" )
        {
            CHECK();
            throw UNPORTED( "wxDateTime::Now host", UNIT_ID );
        }
        if( op == "clock_script" )
        {
            CHECK( "date" );
            const auto& values = v.at( "date" );
            array( values, 6 );
            if( values.size() != 6 )
                throw std::invalid_argument( "clock date domain" );
            int d[6];
            for( size_t i = 0; i < 6; ++i )
                d[i] = integer( values[i] );
            if( d[0] < 1970 || d[0] > 2099 || d[1] < 1 || d[1] > 12 || d[3] < 0 || d[3] > 23 || d[4] < 0 || d[4] > 59
                || d[5] < 0 || d[5] > 59 )
                throw std::invalid_argument( "clock date domain" );
            int days[] = { 31, ( d[0] % 4 == 0 && ( d[0] % 100 != 0 || d[0] % 400 == 0 ) ) ? 29 : 28,
                           31, 30,
                           31, 30,
                           31, 31,
                           30, 31,
                           30, 31 };
            if( d[2] < 1 || d[2] > days[d[1] - 1] )
                throw std::invalid_argument( "clock date domain" );
            return RunIsolated(
                    [&]()
                    {
                        if( setenv( "TZ", "UTC0", 1 ) )
                            throw std::runtime_error( "clock timezone" );
                        tzset();
                        STRING_CLOCK_SCRIPT script;
                        script.value.tm_year = d[0] - 1900;
                        script.value.tm_mon = d[1] - 1;
                        script.value.tm_mday = d[2];
                        script.value.tm_hour = d[3];
                        script.value.tm_min = d[4];
                        script.value.tm_sec = d[5];
                        script.value.tm_isdst = -1;
                        STRING_CLOCK_SCOPE scope( script );
                        auto               result = GetISO8601CurrentDateTime();
                        return JSON{ { "text", text( result ) }, { "clock_calls", script.calls } };
                    } );
        }
        if( op == "delimited" )
        {
            CHECK( "bytes", "wide", "size" );
            auto b = bytes( v.at( "bytes" ) );
            b.push_back( 0 );
            bool is_wide = boolean( v.at( "wide" ) );
            int  size = integer( v.at( "size" ) );
            if( !is_wide && size > 65536 )
                throw std::invalid_argument( "delimiter capacity limit" );
            if( is_wide )
            {
                wxString out;
                int      n = ReadDelimitedText( &out, reinterpret_cast<const char*>( b.data() ) );
                return { { "text", text( out ) }, { "consumed", n } };
            }
            std::vector<char> out( std::max( size, 1 ), 0 );
            int               n = ReadDelimitedText( out.data(), reinterpret_cast<const char*>( b.data() ), size );
            return { { "bytes", byte_string( std::string( out.data() ) ) }, { "consumed", n } };
        }
        if( op == "delimited_alias" )
        {
            CHECK( "buffer", "source", "destination", "size" );
            auto   b = bytes( v.at( "buffer" ) );
            size_t src = uint( v.at( "source" ) ), dst = uint( v.at( "destination" ) );
            int    size = integer( v.at( "size" ) );
            guard_alias( b, src, dst, size );
            int n = size > 0 ? ReadDelimitedText( reinterpret_cast<char*>( b.data() + dst ),
                                                  reinterpret_cast<const char*>( b.data() + src ), size )
                             : ReadDelimitedText( nullptr, nullptr, size );
            return { { "buffer", b }, { "consumed", n } };
        }
        if( op == "purge" )
        {
            CHECK( "buffer", "offset", "null" );
            auto   b = bytes( v.at( "buffer" ) );
            size_t start = uint( v.at( "offset" ) );
            bool   null = boolean( v.at( "null" ) );
            if( !null )
            {
                size_t pos = start;
                auto   at = [&]( size_t i )
                {
                    if( i >= b.size() )
                        throw std::invalid_argument( "purge source bounds" );
                    return b[i];
                };
                while( at( pos ) && std::strchr( " \t\n\r\f\v", at( pos ) ) )
                    ++pos;
                auto end = std::find( b.begin() + pos, b.end(), 0 );
                if( end == b.end() )
                    throw std::invalid_argument( "unterminated purge source" );
                if( end == b.begin() )
                    throw std::invalid_argument( "purge before allocation" );
            }
            char* result = StrPurge( null ? nullptr : reinterpret_cast<char*>( b.data() + start ) );
            return { { "buffer", b },
                     { "offset", result ? JSON( result - reinterpret_cast<char*>( b.data() ) ) : JSON( nullptr ) } };
        }
        if( op == "lines_alias" )
        {
            CHECK( "bytes", "size", "word", "number", "count" );
            auto b = bytes( v.at( "bytes" ) );
            int  size = integer( v.at( "size" ) );
            if( size < 2 || size > 64 )
                throw std::invalid_argument( "aliased line capacity" );
            auto word = uint( v.at( "word" ) );
            if( word >= 16 )
                throw std::invalid_argument( "line counter bounds" );
            auto count = uint( v.at( "count" ) );
            if( count > 1000 )
                throw std::invalid_argument( "line request limit" );
            int initial = integer( v.at( "number" ) );
            // Public int storage may legally be inspected/changed through char*.
            // Simulate only reached mutations before entering undefined C++ domains.
            auto execute = [&]( bool probe )
            {
                std::array<int, 16> words;
                std::memset( words.data(), 0xcc, sizeof( words ) );
                words[word] = initial;
                char* buffer = reinterpret_cast<char*>( words.data() );
                FILE* raw = std::tmpfile();
                if( !raw )
                    throw std::runtime_error( "line fixture file" );
                struct CLOSER
                {
                    void operator()( FILE* file ) const { std::fclose( file ); }
                };
                std::unique_ptr<FILE, CLOSER> f( raw );
                if( !b.empty() && std::fwrite( b.data(), 1, b.size(), raw ) != b.size() )
                    throw std::runtime_error( "line fixture write" );
                std::rewind( raw );
                JSON out = JSON::array();
                for( uint64_t i = 0; i < count; ++i )
                {
                    char* line = nullptr;
                    if( probe )
                    {
                        for( ;; )
                        {
                            if( !std::fgets( buffer, size, raw ) )
                                break;
                            if( words[word] == INT_MAX )
                                throw std::invalid_argument( "line number overflow" );
                            ++words[word];
                            if( buffer[0] == '#' || buffer[0] == '\n' || buffer[0] == '\r' || buffer[0] == 0 )
                                continue;
                            if( !std::memchr( buffer, 0, sizeof( words ) ) )
                                throw std::invalid_argument( "unterminated line buffer" );
                            line = buffer;
                            char* end = std::strpbrk( buffer, "\n\r" );
                            if( end )
                                *end = 0;
                            break;
                        }
                    }
                    else
                        line = GetLine( raw, buffer, &words[word], size );
                    JSON bytes = JSON::array();
                    for( size_t j = 0; j < sizeof( words ); ++j )
                        bytes.push_back( static_cast<unsigned char>( buffer[j] ) );
                    out.push_back( JSON{ { "line", line ? byte_string( std::string( line ) ) : JSON( nullptr ) },
                                         { "position", std::ftell( raw ) },
                                         { "number", words[word] },
                                         { "buffer", bytes },
                                         { "same", line ? JSON( line == buffer ) : JSON( nullptr ) } } );
                }
                return out;
            };
            execute( true );
            return { { "lines", execute( false ) } };
        }
        if( op == "lines" )
        {
            CHECK( "bytes", "size", "number", "count" );
            auto b = bytes( v.at( "bytes" ) );
            int  size = integer( v.at( "size" ) );
            if( size > 65536 )
                throw std::invalid_argument( "line capacity limit" );
            auto count = uint( v.at( "count" ) );
            if( count > 1000 )
                throw std::invalid_argument( "line request limit" );
            bool has_number = !v.at( "number" ).is_null();
            int  line_number = has_number ? integer( v.at( "number" ) ) : 0;
            struct FILE_CLOSER
            {
                void operator()( FILE* f ) const
                {
                    if( f )
                        std::fclose( f );
                }
            };
            using FILE_PTR = std::unique_ptr<FILE, FILE_CLOSER>;
            FILE_PTR f( std::tmpfile() );
            if( !f )
                throw std::runtime_error( "line fixture file" );
            if( !b.empty() && std::fwrite( b.data(), 1, b.size(), f.get() ) != b.size() )
                throw std::runtime_error( "line fixture write" );
            std::rewind( f.get() );
            std::vector<char> buffer( std::max( size, 1 ), static_cast<char>( 0xcc ) );
            JSON              out = JSON::array();
            if( size == 1 && count > 0 )
                throw std::invalid_argument( "non-advancing fgets size" );
            // EOF is deterministic, but every skipped comment/blank line increments
            // the supplied counter. Preflight only that reached signed update.
            if( has_number && size > 1 )
            {
                int64_t available = INT_MAX - static_cast<int64_t>( line_number );
                size_t  upper = b.size() + count;
                if( available < static_cast<int64_t>( upper ) )
                {
                    FILE_PTR probe( std::tmpfile() );
                    if( !probe )
                        throw std::runtime_error( "line counter probe" );
                    if( !b.empty() )
                        std::fwrite( b.data(), 1, b.size(), probe.get() );
                    std::rewind( probe.get() );
                    auto    copy = buffer;
                    int64_t calls = 0;
                    for( uint64_t i = 0; i < count; ++i )
                    {
                        for( ;; )
                        {
                            if( !std::fgets( copy.data(), size, probe.get() ) )
                                break;
                            ++calls;
                            if( calls > available )
                                throw std::invalid_argument( "line number overflow" );
                            if( copy[0] != '#' && copy[0] != '\n' && copy[0] != '\r' && copy[0] != 0 )
                                break;
                        }
                    }
                }
            }
            for( uint64_t i = 0; i < count; ++i )
            {
                auto line = GetLine( f.get(), buffer.data(), has_number ? &line_number : nullptr, size );
                JSON raw = JSON::array();
                for( unsigned char c : buffer )
                    raw.push_back( c );
                out.push_back( JSON{ { "line", line ? byte_string( std::string( line ) ) : JSON( nullptr ) },
                                     { "position", std::ftell( f.get() ) },
                                     { "number", has_number ? JSON( line_number ) : JSON( nullptr ) },
                                     { "buffer", raw },
                                     { "same", line ? JSON( line == buffer.data() ) : JSON( nullptr ) } } );
            }
            return { { "lines", out } };
        }
        throw std::invalid_argument( "unknown string operation" );
#undef CHECK
#undef ONE
    }
    JSON run( const JSON& input )
    {
        fields( input, { "steps" } );
        const auto& steps = input.at( "steps" );
        array( steps, 256 );
        JSON out = JSON::array();
        for( const auto& step : steps )
            out.push_back( operation( step ) );
        return { { "steps", out } };
    }
} // namespace
void RegisterStringUtilities( REGISTRY& r )
{
    r.Add( UNIT_ID, "common/string_utils.cpp", run );
}
} // namespace oracle
