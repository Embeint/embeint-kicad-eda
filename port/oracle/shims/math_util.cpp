// SPDX-License-Identifier: GPL-3.0-or-later
// Calls the real pinned kimath util.cpp. No result arithmetic lives in this adapter.
//
// The two logging functions are called for real and their wx host calls are observed:
// - kimathLogOverflow's wxFAIL_MSG: kimath_log.h's LOG_SCOPE records each wxOnAssert call
//   from util.cpp and calls the process's own handler, which prints and returns.
// - kimathLogDebug's level query and wxVLogWarning: the request sets the global log level and
//   wxLog::EnableLogging for the call (both restored afterwards), and a recording log target,
//   active for the call only, records each record that reaches it (level, formatted message,
//   source line, function and component), then passes it to the previous target.
// The variadic call is built from typed arguments ("lld": long long, "f": binary64 bits) and
// any format string. When both level queries enable the message, wx 3.2.4 passes the format
// (converted as wxString( const char* ) does) unchanged to glibc's vswprintf; a call C leaves
// undefined there (an invalid conversion specification, or a vararg that is missing, of
// another type or, for an unsigned conversion, negative) is refused before the call, with the
// same rules as the Rust port (rust/kicad-math/src/math_util/printf.rs). When the level
// queries disable the message the format is never read and the call is made.
#include "kimath_log.h"
#include "registry.h"
#include <math/util.h>
#include <wx/log.h>
#include <algorithm>
#include <bit>
#include <climits>
#include <cstdint>
#include <initializer_list>
#include <limits>
#include <string>
#include <variant>
#include <vector>

#if !defined( __SIZEOF_INT128__ ) || defined( _MSC_VER )
#error "math util oracle requires the Linux int128 branch"
#endif
static_assert( sizeof( int ) == 4 && sizeof( int64_t ) == 8 && CHAR_BIT == 8 );

namespace
{
using oracle::JSON;
constexpr const char* MATH_UTIL_UNIT = "libs.kimath.src.math.util.application.ui.p001";

void Keys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() )
        throw std::invalid_argument( "expected object" );

    if( aInput.size() != aFields.size() )
        throw std::invalid_argument( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
    }
}

std::string Text( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );

    return aInput.at( aName ).get<std::string>();
}

int64_t Signed( const JSON& aInput, const char* aName, int64_t aMin, int64_t aMax )
{
    const JSON& value = aInput.at( aName );

    if( !value.is_number_integer()
        || ( value.is_number_unsigned() && value.get<uint64_t>() > uint64_t( aMax ) ) )
    {
        throw std::invalid_argument( std::string( "integer out of range: " ) + aName );
    }

    const int64_t number = value.get<int64_t>();

    if( number < aMin || number > aMax )
        throw std::invalid_argument( std::string( "integer out of range: " ) + aName );

    return number;
}

uint64_t Unsigned( const JSON& aInput, const char* aName )
{
    const JSON& value = aInput.at( aName );

    if( !value.is_number_integer() || ( !value.is_number_unsigned() && value.get<int64_t>() < 0 ) )
        throw std::invalid_argument( std::string( "integer out of range: " ) + aName );

    return value.get<uint64_t>();
}

using LOG_ARG = std::variant<long long, double>;
constexpr size_t MAX_LOG_ARGS = 4;


/// "args": up to four {"lld": integer} or {"f": 16 lowercase hex digits} objects.
std::vector<LOG_ARG> LogArgs( const JSON& aInput )
{
    const JSON& list = aInput.at( "args" );

    if( !list.is_array() || list.size() > MAX_LOG_ARGS )
        throw std::invalid_argument( "invalid args" );

    std::vector<LOG_ARG> args;

    for( const JSON& arg : list )
    {
        if( arg.is_object() && arg.size() == 1 && arg.contains( "lld" ) )
        {
            args.emplace_back( static_cast<long long>( Signed( arg, "lld", INT64_MIN, INT64_MAX ) ) );
        }
        else if( arg.is_object() && arg.size() == 1 && arg.contains( "f" ) )
        {
            const std::string bits = Text( arg, "f" );

            if( bits.size() != 16 || bits.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
                throw std::invalid_argument( "invalid hex: f" );

            args.emplace_back( std::bit_cast<double>( std::stoull( bits, nullptr, 16 ) ) );
        }
        else
        {
            throw std::invalid_argument( "invalid args" );
        }
    }

    return args;
}


/// The format kimathLogDebug's wxVLogWarning formats: wxString( const char* ) stops at the first
/// NUL and, in the C locale, yields an empty string when any byte is above 0x7F.
std::string WxCFormat( const std::string& aFormat )
{
    const std::string text = aFormat.substr( 0, aFormat.find( '\0' ) );

    for( unsigned char c : text )
    {
        if( c > 0x7f )
            return std::string();
    }

    return text;
}


/// A width, precision or position as written (glibc read_int: above INT_MAX the value is lost).
enum class COUNT
{
    ABSENT,
    VALUE,
    OVERFLOW,
    STAR
};


/// What a specification takes: nothing (%%, %m), a long long (signed or unsigned
/// conversion), a double, or a type the transport never carries.
enum class TAKES
{
    NOTHING,
    SIGNED_LL,
    UNSIGNED_LL,
    DOUBLE,
    OTHER
};


struct SPEC
{
    bool     numbered = false;
    bool     positionOverflow = false;
    uint64_t position = 0;
    bool     percent = false;
    TAKES    takes = TAKES::NOTHING;
    bool     quadLength = false; // L or q
};


COUNT ReadInt( const std::string& aText, size_t& aAt, uint64_t& aValue )
{
    bool overflow = false;
    aValue = 0;

    while( aAt < aText.size() && aText[aAt] >= '0' && aText[aAt] <= '9' )
    {
        if( !overflow )
        {
            aValue = aValue * 10 + uint64_t( aText[aAt] - '0' );
            overflow = aValue > uint64_t( INT_MAX );
        }

        aAt++;
    }

    return overflow ? COUNT::OVERFLOW : COUNT::VALUE;
}


/// One specification after its '%', read as glibc's __parse_one_specwc reads it and
/// classified as the Rust port's takes() does. An undefined specification throws.
SPEC ParseSpec( const std::string& aText, size_t& aAt )
{
    const auto at = [&]( size_t aIndex ) -> char
    {
        return aIndex < aText.size() ? aText[aIndex] : '\0';
    };
    const auto digit = [&]( size_t aIndex )
    {
        return at( aIndex ) >= '0' && at( aIndex ) <= '9';
    };
    // A count followed by '$' that is not a literal zero.
    const auto numberedCount = [&]( COUNT aCount, uint64_t aValue )
    {
        return !( aCount == COUNT::VALUE && aValue == 0 ) && at( aAt ) == '$';
    };
    SPEC     spec;
    uint64_t n = 0;

    if( digit( aAt ) )
    {
        const size_t begin = aAt;
        const COUNT  count = ReadInt( aText, aAt, n );

        if( numberedCount( count, n ) )
        {
            aAt++;
            spec.numbered = true;
            spec.positionOverflow = count == COUNT::OVERFLOW;
            spec.position = n;
        }
        else
        {
            aAt = begin;
        }
    }

    std::string flags;

    for( char c = at( aAt ); c == ' ' || c == '+' || c == '-' || c == '#' || c == '0' || c == '\''
                             || c == 'I';
         c = at( aAt ) )
    {
        flags += c;
        aAt++;
    }

    bool       star = false;
    const auto starField = [&]()
    {
        // '*' or '*m$'; digits not followed by '$' are left for the conversion.
        aAt++;
        const size_t begin = aAt;
        star = true;

        if( digit( aAt ) )
        {
            uint64_t    m = 0;
            const COUNT count = ReadInt( aText, aAt, m );

            if( numberedCount( count, m ) )
            {
                aAt++;
                return COUNT::STAR;
            }
        }

        aAt = begin;
        return COUNT::STAR;
    };

    COUNT width = COUNT::ABSENT;

    if( at( aAt ) == '*' )
        width = starField();
    else if( digit( aAt ) )
        width = ReadInt( aText, aAt, n );

    COUNT precision = COUNT::ABSENT;

    if( at( aAt ) == '.' )
    {
        aAt++;

        if( at( aAt ) == '*' )
            precision = starField();
        else if( digit( aAt ) )
            precision = ReadInt( aText, aAt, n );
        else
            precision = COUNT::VALUE; // "%.?" is "%.0?"
    }

    std::string length;
    bool        badBitWidth = false;

    switch( at( aAt ) )
    {
    case 'h':
    case 'l':
        length = std::string( 1, at( aAt ) );
        aAt++;

        if( at( aAt ) == length[0] )
        {
            length += at( aAt );
            aAt++;
        }

        break;

    case 'L':
    case 'q':
    case 'j':
    case 'z':
    case 'Z':
    case 't':
        length = std::string( 1, at( aAt ) == 'Z' ? 'z' : at( aAt ) );
        aAt++;
        break;

    case 'w':
    {
        aAt++;

        if( at( aAt ) == 'f' )
            aAt++;

        uint64_t bits = 0;
        COUNT    count = COUNT::VALUE;

        if( digit( aAt ) )
            count = ReadInt( aText, aAt, bits );

        length = "w";
        badBitWidth = count != COUNT::VALUE
                      || ( bits != 8 && bits != 16 && bits != 32 && bits != 64 );
        break;
    }

    default:
        break;
    }

    const char conversion = at( aAt );

    if( conversion != '\0' )
        aAt++;

    const auto only = [&]( const char* aAllowed )
    {
        return flags.find_first_not_of( aAllowed ) == std::string::npos;
    };
    const std::invalid_argument undefined( "undefined conversion specification" );

    switch( conversion )
    {
    case '%':
        if( spec.numbered || !flags.empty() || width != COUNT::ABSENT
            || precision != COUNT::ABSENT || !length.empty() )
        {
            throw undefined;
        }

        spec.percent = true;
        return spec;

    case 'd':
    case 'i':
    case 'u':
    case 'o':
    case 'x':
    case 'X':
    case 'b':
    case 'B':
    {
        const bool decimal = conversion == 'd' || conversion == 'i' || conversion == 'u';

        if( !only( decimal ? "-+ 0'I" : "-+ 0#" ) || badBitWidth )
            throw undefined;

        spec.quadLength = length == "L" || length == "q";

        if( star || ( length != "ll" && !spec.quadLength ) )
            spec.takes = TAKES::OTHER;
        else if( conversion == 'd' || conversion == 'i' )
            spec.takes = TAKES::SIGNED_LL;
        else
            spec.takes = TAKES::UNSIGNED_LL;

        return spec;
    }

    case 'f':
    case 'F':
    case 'e':
    case 'E':
    case 'g':
    case 'G':
    case 'a':
    case 'A':
    {
        const bool grouped = conversion == 'f' || conversion == 'F' || conversion == 'g'
                             || conversion == 'G';

        if( !only( grouped ? "-+ 0#'" : "-+ 0#" ) )
            throw undefined;

        if( length.empty() || length == "l" )
            spec.takes = star ? TAKES::OTHER : TAKES::DOUBLE;
        else if( length == "L" )
            spec.takes = TAKES::OTHER; // long double
        else
            throw undefined;

        return spec;
    }

    case 'm':
        if( !only( "-+ #" ) || !length.empty() )
            throw undefined;

        spec.takes = star ? TAKES::OTHER : TAKES::NOTHING;
        return spec;

    case 'c':
    case 's':
    case 'C':
    case 'S':
    case 'p':
    case 'n':
        // A character, string, pointer or %n count: never a transported vararg.
        spec.takes = TAKES::OTHER;
        return spec;

    default:
        throw undefined;
    }
}


/// Refuses a kimathLogDebug format and vararg list whose vswprintf evaluation C leaves
/// undefined, with the same rules in the same order as the Rust port's parse() and bind():
/// first any undefined specification, then any undefined binding.
void CheckFormat( const std::string& aFormat, const std::vector<LOG_ARG>& aArgs )
{
    std::vector<SPEC> specs;

    for( size_t at = aFormat.find( '%' ); at != std::string::npos; at = aFormat.find( '%', at ) )
    {
        at++;
        specs.push_back( ParseSpec( aFormat, at ) );
    }

    const std::invalid_argument undefined( "undefined format arguments" );
    const auto                  matches = [&]( TAKES aTakes, const LOG_ARG& aArg )
    {
        if( aTakes == TAKES::DOUBLE )
            return std::holds_alternative<double>( aArg );

        const long long* value = std::get_if<long long>( &aArg );
        return value && ( aTakes == TAKES::SIGNED_LL || *value >= 0 );
    };
    bool numbered = false;

    for( const SPEC& spec : specs )
        numbered = numbered || ( !spec.percent && spec.numbered );

    if( !numbered )
    {
        size_t next = 0;

        for( const SPEC& spec : specs )
        {
            if( spec.takes == TAKES::NOTHING )
                continue;

            if( spec.takes == TAKES::OTHER || next >= aArgs.size()
                || !matches( spec.takes, aArgs[next] ) )
            {
                throw undefined;
            }

            next++;
        }

        return;
    }

    // Numbered: every conversion but %% numbered, %m excluded, no gaps (POSIX fprintf).
    // glibc's positional parser gives L and q integers PA_INT on LP64, so the argument is
    // fetched with va_arg( int ) when the last specification naming it is one of them; a long
    // long specification of that argument would then read uninitialized storage.
    std::vector<int>  kinds( aArgs.size(), -1 );
    std::vector<bool> intFetch( aArgs.size(), false );
    std::vector<bool> longReader( aArgs.size(), false );

    for( const SPEC& spec : specs )
    {
        if( spec.percent )
            continue;

        if( !spec.numbered || spec.positionOverflow
            || ( spec.takes != TAKES::SIGNED_LL && spec.takes != TAKES::UNSIGNED_LL
                 && spec.takes != TAKES::DOUBLE )
            || spec.position > aArgs.size() )
        {
            throw undefined;
        }

        const size_t index = spec.position - 1;
        const int    kind = spec.takes == TAKES::DOUBLE ? 1 : 0;

        if( ( kinds[index] != -1 && kinds[index] != kind ) || !matches( spec.takes, aArgs[index] ) )
            throw undefined;

        kinds[index] = kind;
        intFetch[index] = kind == 0 && spec.quadLength;

        if( kind == 0 && !spec.quadLength )
            longReader[index] = true;
    }

    size_t highest = 0;

    for( size_t i = 0; i < kinds.size(); i++ )
    {
        if( kinds[i] != -1 )
            highest = i + 1;
    }

    for( size_t i = 0; i < highest; i++ )
    {
        if( kinds[i] == -1 )
            throw undefined;
    }

    for( size_t i = 0; i < kinds.size(); i++ )
    {
        if( intFetch[i] && longReader[i] )
            throw undefined;
    }
}


/// Calls kimathLogDebug( aFormat, args... ) with the typed arguments in order.
template <typename... BOUND>
void CallLogDebug( const char* aFormat, const std::vector<LOG_ARG>& aArgs, size_t aIndex,
                   BOUND... aBound )
{
    if( aIndex == aArgs.size() )
    {
        kimathLogDebug( aFormat, aBound... );
        return;
    }

    if constexpr( sizeof...( BOUND ) < MAX_LOG_ARGS )
    {
        if( const long long* value = std::get_if<long long>( &aArgs[aIndex] ) )
            CallLogDebug( aFormat, aArgs, aIndex + 1, aBound..., *value );
        else
            CallLogDebug( aFormat, aArgs, aIndex + 1, aBound..., std::get<double>( aArgs[aIndex] ) );
    }
    else
    {
        throw std::logic_error( "too many log arguments" );
    }
}


/// Sets the global log level and wxLog::EnableLogging for one call, then restores both.
class LOG_LEVEL_SCOPE
{
public:
    LOG_LEVEL_SCOPE( wxLogLevel aLevel, bool aLogging ) :
            m_level( wxLog::GetLogLevel() ), m_logging( wxLog::EnableLogging( aLogging ) )
    {
        wxLog::SetLogLevel( aLevel );
    }

    ~LOG_LEVEL_SCOPE()
    {
        wxLog::SetLogLevel( m_level );
        wxLog::EnableLogging( m_logging );
    }

    LOG_LEVEL_SCOPE( const LOG_LEVEL_SCOPE& ) = delete;
    LOG_LEVEL_SCOPE& operator=( const LOG_LEVEL_SCOPE& ) = delete;

private:
    wxLogLevel m_level;
    bool       m_logging;
};


/// The active log target for one call: records each record, then passes it to the target that
/// was active (or would have been created) before, which is restored afterwards.
class RECORDING_TARGET : public wxLog
{
public:
    explicit RECORDING_TARGET( JSON& aEvents ) :
            m_events( aEvents ), m_previous( wxLog::GetActiveTarget() )
    {
        wxLog::SetActiveTarget( this );
    }

    ~RECORDING_TARGET() override { wxLog::SetActiveTarget( m_previous ); }

    RECORDING_TARGET( const RECORDING_TARGET& ) = delete;
    RECORDING_TARGET& operator=( const RECORDING_TARGET& ) = delete;

protected:
    void DoLogRecord( wxLogLevel aLevel, const wxString& aMsg,
                      const wxLogRecordInfo& aInfo ) override
    {
        m_events.push_back( JSON{ { "call", "wxLog" },
                                  { "level", aLevel },
                                  { "message", aMsg.utf8_string() },
                                  { "line", aInfo.line },
                                  { "function", aInfo.func ? aInfo.func : "" },
                                  { "component", aInfo.component ? aInfo.component : "" } } );

        if( m_previous )
            m_previous->LogRecord( aLevel, aMsg, aInfo );
    }

private:
    JSON&  m_events;
    wxLog* m_previous;
};


JSON Run( const JSON& aInput )
{
    const std::string op = Text( aInput, "op" );

    if( op == "hypot_wide" )
    {
        Keys( aInput, { "op", "x", "y" } );
        const uint64_t x = Unsigned( aInput, "x" );
        const uint64_t y = Unsigned( aInput, "y" );
        return JSON{ { "value", RoundedHypotWide( x, y ) } };
    }

    if( op == "rescale_i32" || op == "rescale_i64_int128" )
    {
        Keys( aInput, { "op", "numerator", "value", "denominator" } );
        const bool narrow = op == "rescale_i32";
        const int64_t min = narrow ? std::numeric_limits<int>::min() : INT64_MIN;
        const int64_t max = narrow ? std::numeric_limits<int>::max() : INT64_MAX;
        const int64_t n = Signed( aInput, "numerator", min, max );
        const int64_t v = Signed( aInput, "value", min, max );
        const int64_t d = Signed( aInput, "denominator", min, max );

        // The products and rounding adjustment fit their native intermediate widths.
        // Division by zero is the only undefined arithmetic evaluation on this branch.
        if( d == 0 )
            throw std::invalid_argument( "zero denominator" );

        if( narrow )
            return JSON{ { "value", rescale<int>( int( n ), int( v ), int( d ) ) } };

        return JSON{ { "value", rescale<int64_t>( n, v, d ) } };
    }

    if( op == "log_debug" )
    {
        Keys( aInput, { "op", "format", "args", "log_level", "logging" } );
        const std::string          format = Text( aInput, "format" );
        const std::vector<LOG_ARG> args = LogArgs( aInput );
        const int64_t level = Signed( aInput, "log_level", 0, wxLOG_Max );

        if( !aInput.at( "logging" ).is_boolean() )
            throw std::invalid_argument( "expected boolean: logging" );

        const bool logging = aInput.at( "logging" ).get<bool>();

        // Formatting happens only past both level queries (wxLOG_Debug, then wxLOG_Warning).
        if( logging && level >= wxLOG_Debug )
            CheckFormat( WxCFormat( format ), args );

        JSON events = JSON::array();
        {
            LOG_LEVEL_SCOPE  levels( static_cast<wxLogLevel>( level ), logging );
            RECORDING_TARGET target( events );
            CallLogDebug( format.c_str(), args, 0 );
        }
        return JSON{ { "kimath_log", events } };
    }

    if( op == "log_overflow" )
    {
        Keys( aInput, { "op", "bits", "type_name" } );
        const std::string bits = Text( aInput, "bits" );

        if( bits.size() != 16 || bits.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
            throw std::invalid_argument( "invalid hex: bits" );

        const std::string typeName = Text( aInput, "type_name" );
        const double      value = std::bit_cast<double>( std::stoull( bits, nullptr, 16 ) );
        JSON              events = JSON::array();
        {
            oracle::kimath_log::LOG_SCOPE scope( events );
            // The const char* stops at the first NUL.
            kimathLogOverflow( value, typeName.c_str() );
        }
        return JSON{ { "kimath_log", events } };
    }

    throw std::invalid_argument( "unknown operation" );
}
} // namespace

namespace oracle
{
void RegisterMathUtil( REGISTRY& aRegistry )
{
    aRegistry.Add( MATH_UTIL_UNIT, "libs/kimath/src/math/util.cpp", Run );
}
} // namespace oracle
