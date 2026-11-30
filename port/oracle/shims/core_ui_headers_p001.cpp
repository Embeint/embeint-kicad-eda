// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned libs/core/include/core UI-class header bodies (unit
// libs.core.include.core.application.ui.p001): kicad_algo.h's alg templates, MULTIVECTOR with
// its ITERATOR_BASE over boost::ptr_vector, raii.h's NULLER, WINDOW_THAWER and WINDOW_DISABLER,
// UTF8's inline members and uni_iter, and json_serializers.h's char_traits<wxUniChar>,
// adl_serializer<wxString> and adl_serializer<std::optional<T>>. Every header is included
// unchanged; the members utf8.h declares are the genuine libs/core/utf8.cpp of the reference core
// archive, which the Rust port defers to libs.core.application.ui.p001.
//
// raii.h's wxWindow is a recording class (RECORDING_WINDOW, substituted for the name while only
// raii.h is included: <wx/window.h> is included unchanged first, so its guard keeps the real
// class), so no window or display is needed: IsFrozen() replies come from the request and every
// call is recorded. MULTIVECTOR is instantiated with a recording item type whose Type(), <, ==
// and destructor append to the reply's event list, so the comparison sequence of ptr_vector's
// std::sort and unique and every deletion are compared; the adapter reads an iterator's
// protected state (m_parent, m_it, m_curType, m_filter) through explicit instantiations of member
// pointers (access checking does not apply there), only to report it and to refuse undefined
// steps. The adapter decodes and encodes values exactly and never computes a reply itself.
//
// Undefined continuations are refused before the call: a float-to-int static_cast out of range,
// a wrap loop that makes no progress, an invalidated (singular) or dangling iterator, a
// dereferenced or erased end position, a null wxWindow that WINDOW_THAWER dereferences, a null or
// out-of-range uni_iter step. A terminating wrap loop beyond 2^28 iterations, a request beyond
// the harness's bounds, and a uni_iter ordering (<, <=, >, >=) across two strings (unspecified in
// C++: the order of two allocations) are refused as harness limits. uni_iter == and != across
// strings are compared (unequal); a null uni_iter orders before a position (unspecified in C++;
// the pinned GCC x86-64 build's unsigned address order). wxCHECK_MSG and wxFAIL_MSG call wxOnAssert
// when a handler is installed (wx 3.2's default one is, without a wxApp); a recording handler
// wraps it for each request (as the color4d.h adapter does) and the reply lists each call.
#include "registry.h"
#include <wx/debug.h>
#include <wx/string.h>
#include <wx/window.h>
#include <boost/ptr_container/ptr_vector.hpp>
#include <algorithm>
#include <bit>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <iomanip>
#include <limits>
#include <locale>
#include <map>
#include <memory>
#include <optional>
#include <set>
#include <sstream>
#include <stdexcept>
#include <string>
#include <sys/types.h>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>

#include <core/json_serializers.h>
#include <core/kicad_algo.h>
#include <core/multivector.h>
#include <core/utf8.h>

namespace
{
using oracle::JSON;
constexpr const char* CORE_UI_UNIT = "libs.core.include.core.application.ui.p001";
constexpr uint64_t    WRAP_LOOP_LIMIT = uint64_t( 1 ) << 28;
constexpr size_t      MAX_ITEMS = 4096;
constexpr size_t      MAX_STEPS = 4096;
constexpr int         MAX_ID = 1 << 20;

[[noreturn]] void undefined( const std::string& aWhy )
{
    throw std::invalid_argument( "undefined: " + aWhy );
}


void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() )
        throw std::invalid_argument( "expected object" );
    if( aInput.size() != aFields.size() )
        throw std::invalid_argument( "unexpected or missing field" );
    for( const char* field : aFields )
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.is_object() || !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


// A field the request must have (checkKeys has usually checked it already).
const JSON& field( const JSON& aInput, const char* aName )
{
    if( !aInput.is_object() || !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return aInput.at( aName );
}


bool readBool( const JSON& aInput, const char* aName )
{
    if( !field( aInput, aName ).is_boolean() )
        throw std::invalid_argument( std::string( "expected boolean: " ) + aName );
    return aInput.at( aName ).get<bool>();
}


// A JSON integer within [aMin, aMax] as an int64_t.
int64_t integerIn( const JSON& aValue, int64_t aMin, int64_t aMax, const char* aName )
{
    if( !aValue.is_number_integer() )
        throw std::invalid_argument( std::string( "expected integer: " ) + aName );
    if( aValue.is_number_unsigned() )
    {
        const uint64_t v = aValue.get<uint64_t>();
        if( aMax < 0 || v > static_cast<uint64_t>( aMax ) || ( aMin > 0 && v < uint64_t( aMin ) ) )
            throw std::invalid_argument( std::string( "integer out of range: " ) + aName );
        return static_cast<int64_t>( v );
    }
    const int64_t v = aValue.get<int64_t>();
    if( v < aMin || v > aMax )
        throw std::invalid_argument( std::string( "integer out of range: " ) + aName );
    return v;
}


int64_t readInt( const JSON& aInput, const char* aName, int64_t aMin, int64_t aMax )
{
    return integerIn( field( aInput, aName ), aMin, aMax, aName );
}


uint64_t readU64( const JSON& aValue, const char* aName )
{
    if( !aValue.is_number_integer() || ( !aValue.is_number_unsigned() && aValue.get<int64_t>() < 0 ) )
        throw std::invalid_argument( std::string( "expected unsigned integer: " ) + aName );
    return aValue.get<uint64_t>();
}


std::string hexBytes( const std::string& aBytes )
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


std::string readHex( const JSON& aValue, const char* aName )
{
    if( !aValue.is_string() )
        throw std::invalid_argument( std::string( "expected hex: " ) + aName );
    const std::string text = aValue.get<std::string>();
    if( text.size() % 2 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos
        || text.size() / 2 > MAX_ITEMS )
        throw std::invalid_argument( std::string( "invalid hex: " ) + aName );
    std::string out;
    for( size_t i = 0; i < text.size(); i += 2 )
        out.push_back( static_cast<char>( std::stoi( text.substr( i, 2 ), nullptr, 16 ) ) );
    return out;
}


std::string hex64( uint64_t aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << aValue;
    return s.str();
}


double readDouble( const JSON& aValue, const char* aName )
{
    if( !aValue.is_string() )
        throw std::invalid_argument( std::string( "expected bits: " ) + aName );
    const std::string text = aValue.get<std::string>();
    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( std::string( "invalid bits: " ) + aName );
    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


std::string bits( double aValue )
{
    return hex64( std::bit_cast<uint64_t>( aValue ) );
}


const JSON& readArray( const JSON& aInput, const char* aName, size_t aMax = MAX_ITEMS )
{
    const JSON& value = field( aInput, aName );
    if( !value.is_array() || value.size() > aMax )
        throw std::invalid_argument( std::string( "expected array: " ) + aName );
    return value;
}


template <class T>
std::vector<T> readInts( const JSON& aInput, const char* aName )
{
    std::vector<T> out;
    for( const JSON& v : readArray( aInput, aName ) )
        out.push_back( static_cast<T>( integerIn( v, std::numeric_limits<T>::min(),
                                                  std::numeric_limits<T>::max(), aName ) ) );
    return out;
}


std::vector<double> readDoubles( const JSON& aInput, const char* aName )
{
    std::vector<double> out;
    for( const JSON& v : readArray( aInput, aName ) )
        out.push_back( readDouble( v, aName ) );
    return out;
}

// ---------------------------------------------------------------------------------------------
// wxOnAssert recording.

JSON*             g_assertions = nullptr;
JSON*             g_events = nullptr;
bool              g_foreignAssertion = false;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc,
                      const wxString& aCond, const wxString& aMsg )
{
    if( g_assertions )
    {
        std::string file;
        if( aFile.EndsWith( wxS( "libs/core/include/core/kicad_algo.h" ) ) )
            file = "kicad_algo.h";
        else if( aFile.EndsWith( wxS( "libs/core/include/core/multivector.h" ) ) )
            file = "multivector.h";
        else if( aFile.EndsWith( wxS( "libs/core/utf8.cpp" ) ) )
            file = "utf8.cpp";
        else if( aFile.EndsWith( wxS( "src/common/strconv.cpp" ) ) )
            file = "strconv.cpp";
        else
            g_foreignAssertion = true;

        JSON entry = JSON::array( { "assert", file, aLine, aFunc.utf8_string(),
                                    aCond.utf8_string(), aMsg.utf8_string() } );
        if( g_events )
            g_events->push_back( entry );
        else
            g_assertions->push_back( entry );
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

    static void Check()
    {
        if( g_foreignAssertion )
            throw std::runtime_error( "unexpected wx assertion site" );
    }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};

// ---------------------------------------------------------------------------------------------
// kicad_algo.h

JSON runOnPair( const JSON& aInput )
{
    checkKeys( aInput, { "op", "pair" } );
    const std::vector<int64_t> values = readInts<int64_t>( aInput, "pair" );
    if( values.size() != 2 )
        throw std::invalid_argument( "expected pair" );
    std::pair<ssize_t, ssize_t> pair( values[0], values[1] );
    JSON                        calls = JSON::array();
    alg::run_on_pair( pair,
                      [&]( ssize_t& aValue )
                      {
                          calls.push_back( aValue );
                          aValue = ~aValue;
                      } );
    return JSON{ { "calls", calls }, { "pair", JSON::array( { pair.first, pair.second } ) } };
}


JSON pairsOf( const JSON& aInput, bool aAll )
{
    checkKeys( aInput, { "op", "values" } );
    std::vector<int> values = readInts<int>( aInput, "values" );
    if( aAll && values.size() > 256 )
        throw std::invalid_argument( "harness limit: too many values" );
    JSON calls = JSON::array();
    auto record = [&]( int& aA, int& aB )
    {
        calls.push_back( JSON::array( { aA, aB } ) );
        aA ^= aB;
    };
    if( aAll )
        alg::for_all_pairs( values.begin(), values.end(), record );
    else
        alg::adjacent_pairs( values.begin(), values.end(), record );
    return JSON{ { "calls", calls }, { "values", values } };
}


JSON containsOf( const JSON& aInput )
{
    checkKeys( aInput, { "op", "kind", "values", "value" } );
    const std::string kind = readText( aInput, "kind" );
    bool              result;
    if( kind == "int" )
    {
        const std::vector<int> values = readInts<int>( aInput, "values" );
        result = alg::contains( values, static_cast<int>( readInt( aInput, "value", INT32_MIN,
                                                                   INT32_MAX ) ) );
    }
    else if( kind == "double" )
    {
        const std::vector<double> values = readDoubles( aInput, "values" );
        result = alg::contains( values, readDouble( aInput.at( "value" ), "value" ) );
    }
    else
    {
        throw std::invalid_argument( "unknown kind" );
    }
    return JSON{ { "result", result } };
}


// Defined iff trunc( v ) is in [-2^(N-1), 2^(N-1)).
bool castFits( double aValue, double aLimit )
{
    const double t = std::trunc( aValue );
    return t >= -aLimit && t < aLimit;
}


JSON pairContains( const JSON& aInput )
{
    checkKeys( aInput, { "op", "kind", "pair", "value" } );
    const std::string kind = readText( aInput, "kind" );
    const JSON&       pairValues = readArray( aInput, "pair", 2 );
    if( pairValues.size() != 2 )
        throw std::invalid_argument( "expected pair" );
    bool result;
    if( kind == "i64_i64" || kind == "i64_i32" )
    {
        const int64_t first = integerIn( pairValues[0], INT64_MIN, INT64_MAX, "pair" );
        const int64_t second = integerIn( pairValues[1], INT64_MIN, INT64_MAX, "pair" );
        const std::pair<ssize_t, ssize_t> pair( first, second );
        if( kind == "i64_i64" )
            result = alg::pair_contains( pair, static_cast<ssize_t>( readInt( aInput, "value",
                                                                              INT64_MIN, INT64_MAX ) ) );
        else
            result = alg::pair_contains( pair, static_cast<int>( readInt( aInput, "value",
                                                                          INT32_MIN, INT32_MAX ) ) );
    }
    else
    {
        const int first = static_cast<int>( integerIn( pairValues[0], INT32_MIN, INT32_MAX, "pair" ) );
        const int second = static_cast<int>( integerIn( pairValues[1], INT32_MIN, INT32_MAX, "pair" ) );
        const std::pair<int, int> pair( first, second );
        if( kind == "i32_f64" )
        {
            const double value = readDouble( aInput.at( "value" ), "value" );
            if( !castFits( value, 2147483648.0 ) )
                undefined( "static_cast<int>( double ) out of range" );
            result = alg::pair_contains( pair, value );
        }
        else if( kind == "i32_i64" )
        {
            result = alg::pair_contains( pair, static_cast<long long>( readInt( aInput, "value",
                                                                                INT64_MIN, INT64_MAX ) ) );
        }
        else if( kind == "i32_u32" )
        {
            result = alg::pair_contains( pair, static_cast<unsigned>( readInt( aInput, "value", 0,
                                                                               UINT32_MAX ) ) );
        }
        else
        {
            throw std::invalid_argument( "unknown kind" );
        }
    }
    return JSON{ { "result", result } };
}


// The refusals of within_wrapped_range's six loops, simulated before the genuine call: a
// floating loop that makes no progress never terminates; any loop beyond WRAP_LOOP_LIMIT steps
// is a harness limit. Integer loops are counted exactly.
template <class T>
void checkSubtract( T& aX, T aWrap )
{
    if constexpr( std::is_floating_point_v<T> )
    {
        uint64_t steps = 0;
        while( aX >= aWrap )
        {
            const T next = aX - aWrap;
            if( next == aX )
                undefined( "a wrap loop makes no progress and never terminates" );
            if( ++steps > WRAP_LOOP_LIMIT )
                throw std::invalid_argument( "harness limit: a wrap loop exceeds 2^28 iterations" );
            aX = next;
        }
    }
    else
    {
        if( aX >= aWrap )
        {
            if( static_cast<__int128>( aX ) / aWrap > static_cast<__int128>( WRAP_LOOP_LIMIT ) )
                throw std::invalid_argument( "harness limit: a wrap loop exceeds 2^28 iterations" );
            aX = aX % aWrap;
        }
    }
}


template <class T>
void checkAdd( T& aX, T aWrap )
{
    if constexpr( std::is_floating_point_v<T> )
    {
        uint64_t steps = 0;
        while( aX < 0 )
        {
            const T next = aX + aWrap;
            if( next == aX )
                undefined( "a wrap loop makes no progress and never terminates" );
            if( ++steps > WRAP_LOOP_LIMIT )
                throw std::invalid_argument( "harness limit: a wrap loop exceeds 2^28 iterations" );
            aX = next;
        }
    }
    else
    {
        if( aX < 0 )
        {
            const __int128 count = ( -static_cast<__int128>( aX ) + aWrap - 1 ) / aWrap;
            if( count > static_cast<__int128>( WRAP_LOOP_LIMIT ) )
                throw std::invalid_argument( "harness limit: a wrap loop exceeds 2^28 iterations" );
            const T r = aX % aWrap;
            aX = r == 0 ? 0 : r + aWrap;
        }
    }
}


template <class T>
bool wrapped( T aVal, T aMin, T aMax, T aWrap )
{
    if( aWrap > 0 )
    {
        T max = aMax, min = aMin, val = aVal;
        checkSubtract( max, aWrap );
        checkAdd( max, aWrap );
        checkSubtract( min, aWrap );
        checkAdd( min, aWrap );
        checkAdd( val, aWrap );
        checkSubtract( val, aWrap );
    }
    return alg::within_wrapped_range( aVal, aMin, aMax, aWrap );
}


JSON withinWrappedRange( const JSON& aInput )
{
    checkKeys( aInput, { "op", "kind", "val", "min", "max", "wrap" } );
    const std::string kind = readText( aInput, "kind" );
    bool              result;
    if( kind == "int" )
    {
        auto r = [&]( const char* n ) { return static_cast<int>( readInt( aInput, n, INT32_MIN, INT32_MAX ) ); };
        const int val = r( "val" ), min = r( "min" ), max = r( "max" ), wrap = r( "wrap" );
        result = wrapped<int>( val, min, max, wrap );
    }
    else if( kind == "int64" )
    {
        auto r = [&]( const char* n ) { return static_cast<int64_t>( readInt( aInput, n, INT64_MIN, INT64_MAX ) ); };
        const int64_t val = r( "val" ), min = r( "min" ), max = r( "max" ), wrap = r( "wrap" );
        result = wrapped<int64_t>( val, min, max, wrap );
    }
    else if( kind == "double" )
    {
        auto r = [&]( const char* n ) { return readDouble( aInput.at( n ), n ); };
        const double val = r( "val" ), min = r( "min" ), max = r( "max" ), wrap = r( "wrap" );
        result = wrapped<double>( val, min, max, wrap );
    }
    else
    {
        throw std::invalid_argument( "unknown kind" );
    }
    return JSON{ { "result", result } };
}


JSON removeDuplicates( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );
    if( op == "remove_duplicates" )
    {
        checkKeys( aInput, { "op", "values" } );
        std::vector<int> values = readInts<int>( aInput, "values" );
        alg::remove_duplicates( values );
        return JSON{ { "values", values } };
    }
    checkKeys( aInput, { "op", "values", "modulus" } );
    std::vector<int> values = readInts<int>( aInput, "values" );
    const int        modulus = static_cast<int>( readInt( aInput, "modulus", 1, 1000 ) );
    JSON             calls = JSON::array();
    alg::remove_duplicates( values,
                            [&]( int aA, int aB )
                            {
                                calls.push_back( JSON::array( { aA, aB } ) );
                                return aA % modulus == aB % modulus;
                            } );
    return JSON{ { "calls", calls }, { "values", values } };
}


JSON signbitOf( const JSON& aInput )
{
    checkKeys( aInput, { "op", "kind", "value" } );
    const std::string kind = readText( aInput, "kind" );
    const JSON&       v = aInput.at( "value" );
    bool              result;
    if( kind == "i8" )
        result = alg::signbit( static_cast<signed char>( integerIn( v, INT8_MIN, INT8_MAX, "value" ) ) );
    else if( kind == "i32" )
        result = alg::signbit( static_cast<int>( integerIn( v, INT32_MIN, INT32_MAX, "value" ) ) );
    else if( kind == "i64" )
        result = alg::signbit( static_cast<int64_t>( integerIn( v, INT64_MIN, INT64_MAX, "value" ) ) );
    else if( kind == "u32" )
        result = alg::signbit( static_cast<unsigned>( integerIn( v, 0, UINT32_MAX, "value" ) ) );
    else if( kind == "u64" )
        result = alg::signbit( readU64( v, "value" ) );
    else
        throw std::invalid_argument( "unknown kind" );
    return JSON{ { "result", result } };
}


JSON longestCommonSubset( const JSON& aInput )
{
    checkKeys( aInput, { "op", "kind", "a", "b" } );
    const std::string kind = readText( aInput, "kind" );
    size_t            result;
    if( kind == "int" )
    {
        const std::vector<int> a = readInts<int>( aInput, "a" ), b = readInts<int>( aInput, "b" );
        if( a.size() > 512 || b.size() > 512 )
            throw std::invalid_argument( "harness limit: containers above 512 elements" );
        result = alg::longest_common_subset( a, b );
    }
    else if( kind == "string" )
    {
        const std::string a = readHex( aInput.at( "a" ), "a" ), b = readHex( aInput.at( "b" ), "b" );
        if( a.size() > 512 || b.size() > 512 )
            throw std::invalid_argument( "harness limit: containers above 512 elements" );
        result = alg::longest_common_subset( a, b );
    }
    else
    {
        throw std::invalid_argument( "unknown kind" );
    }
    return JSON{ { "result", static_cast<uint64_t>( result ) } };
}


JSON lexicographical( const JSON& aInput )
{
    checkKeys( aInput, { "op", "kind", "a", "b" } );
    const std::string kind = readText( aInput, "kind" );
    int               result;
    if( kind == "int_int" )
    {
        const std::vector<int> a = readInts<int>( aInput, "a" ), b = readInts<int>( aInput, "b" );
        result = alg::lexicographical_compare_three_way( a.begin(), a.end(), b.begin(), b.end() );
    }
    else if( kind == "double_double" )
    {
        const std::vector<double> a = readDoubles( aInput, "a" ), b = readDoubles( aInput, "b" );
        result = alg::lexicographical_compare_three_way( a.begin(), a.end(), b.begin(), b.end() );
    }
    else if( kind == "int_double" )
    {
        const std::vector<int>    a = readInts<int>( aInput, "a" );
        const std::vector<double> b = readDoubles( aInput, "b" );
        result = alg::lexicographical_compare_three_way( a.begin(), a.end(), b.begin(), b.end() );
    }
    else if( kind == "char_char" )
    {
        const std::string a = readHex( aInput.at( "a" ), "a" ), b = readHex( aInput.at( "b" ), "b" );
        result = alg::lexicographical_compare_three_way( a.begin(), a.end(), b.begin(), b.end() );
    }
    else if( kind == "uchar_uchar" )
    {
        const std::string          ta = readHex( aInput.at( "a" ), "a" ), tb = readHex( aInput.at( "b" ), "b" );
        const std::vector<uint8_t> a( ta.begin(), ta.end() ), b( tb.begin(), tb.end() );
        result = alg::lexicographical_compare_three_way( a.begin(), a.end(), b.begin(), b.end() );
    }
    else
    {
        throw std::invalid_argument( "unknown kind" );
    }
    return JSON{ { "result", result } };
}

// ---------------------------------------------------------------------------------------------
// multivector.h

struct MV_ITEM
{
    int m_id;
    int m_type;
    int m_key;

    int Type() const
    {
        g_events->push_back( JSON::array( { "type", m_id } ) );
        return m_type;
    }

    bool operator<( const MV_ITEM& aOther ) const
    {
        g_events->push_back( JSON::array( { "less", m_id, aOther.m_id } ) );
        return m_key < aOther.m_key;
    }

    bool operator==( const MV_ITEM& aOther ) const
    {
        g_events->push_back( JSON::array( { "equal", m_id, aOther.m_id } ) );
        return m_key == aOther.m_key;
    }

    ~MV_ITEM() { g_events->push_back( JSON::array( { "delete", m_id } ) ); }
};

using MV_A = MULTIVECTOR<MV_ITEM, 1, 4>;
using MV_B = MULTIVECTOR<MV_ITEM, 10, 12>;


// Member pointers to ITERATOR_BASE's protected state and uni_iter's private pointer, obtained by
// explicit instantiation (where access checking does not apply), to report iterator state.
template <class TAG, typename TAG::type POINTER>
struct ROB
{
    friend typename TAG::type robbed( TAG ) { return POINTER; }
};

template <class C, class M>
using MEMBER_PTR = M C::*;

template <class MV, bool CONST>
struct ITER_OF
{
    using ITER = std::conditional_t<CONST, typename MV::CONST_ITERATOR, typename MV::ITERATOR>;
    using PARENT = std::conditional_t<CONST, const MV, MV>;
    using VEC_IT = std::conditional_t<CONST, typename MV::ITEM_PTR_VECTOR::const_iterator,
                                      typename MV::ITEM_PTR_VECTOR::iterator>;
};

template <class MV, bool CONST>
struct TAG_PARENT
{
    using type = MEMBER_PTR<typename ITER_OF<MV, CONST>::ITER, typename ITER_OF<MV, CONST>::PARENT*>;
    friend type robbed( TAG_PARENT );
};

template <class MV, bool CONST>
struct TAG_IT
{
    using type = MEMBER_PTR<typename ITER_OF<MV, CONST>::ITER, typename ITER_OF<MV, CONST>::VEC_IT>;
    friend type robbed( TAG_IT );
};

template <class MV, bool CONST>
struct TAG_FILTER
{
    using type = MEMBER_PTR<typename ITER_OF<MV, CONST>::ITER, bool>;
    friend type robbed( TAG_FILTER );
};

template <class MV, bool CONST>
struct TAG_TYPE
{
    using type = MEMBER_PTR<typename ITER_OF<MV, CONST>::ITER, int>;
    friend type robbed( TAG_TYPE );
};

struct TAG_UNI
{
    using type = MEMBER_PTR<UTF8::uni_iter, const unsigned char*>;
    friend type robbed( TAG_UNI );
};

template struct ROB<TAG_PARENT<MV_A, false>, &MV_A::ITERATOR::m_parent>;
template struct ROB<TAG_PARENT<MV_A, true>, &MV_A::CONST_ITERATOR::m_parent>;
template struct ROB<TAG_PARENT<MV_B, false>, &MV_B::ITERATOR::m_parent>;
template struct ROB<TAG_PARENT<MV_B, true>, &MV_B::CONST_ITERATOR::m_parent>;
template struct ROB<TAG_IT<MV_A, false>, &MV_A::ITERATOR::m_it>;
template struct ROB<TAG_IT<MV_A, true>, &MV_A::CONST_ITERATOR::m_it>;
template struct ROB<TAG_IT<MV_B, false>, &MV_B::ITERATOR::m_it>;
template struct ROB<TAG_IT<MV_B, true>, &MV_B::CONST_ITERATOR::m_it>;
template struct ROB<TAG_FILTER<MV_A, false>, &MV_A::ITERATOR::m_filter>;
template struct ROB<TAG_FILTER<MV_A, true>, &MV_A::CONST_ITERATOR::m_filter>;
template struct ROB<TAG_FILTER<MV_B, false>, &MV_B::ITERATOR::m_filter>;
template struct ROB<TAG_FILTER<MV_B, true>, &MV_B::CONST_ITERATOR::m_filter>;
template struct ROB<TAG_TYPE<MV_A, false>, &MV_A::ITERATOR::m_curType>;
template struct ROB<TAG_TYPE<MV_A, true>, &MV_A::CONST_ITERATOR::m_curType>;
template struct ROB<TAG_TYPE<MV_B, false>, &MV_B::ITERATOR::m_curType>;
template struct ROB<TAG_TYPE<MV_B, true>, &MV_B::CONST_ITERATOR::m_curType>;
template struct ROB<TAG_UNI, &UTF8::uni_iter::it>;

using ANY_ITER = std::variant<MV_A::ITERATOR, MV_A::CONST_ITERATOR, MV_B::ITERATOR,
                              MV_B::CONST_ITERATOR>;

struct ITER_RECORD
{
    ANY_ITER it;
    int      container;
    size_t   slot;     // the bucket m_it points into
    size_t   position; // m_it's position in that bucket while valid
    bool     singular;
};

struct CONTAINER_RECORD
{
    std::unique_ptr<MV_A> a;
    std::unique_ptr<MV_B> b;
    bool                  alive;
};


/// One MULTIVECTOR script: containers, iterators and the event list. The containers still alive
/// at the end are destroyed in id order (Finish), and their deletions are events too.
class MV_SCRIPT
{
public:
    explicit MV_SCRIPT( JSON& aEvents ) : m_events( aEvents ) {}

    void Step( const JSON& aStep );

    void Finish()
    {
        for( auto& [id, record] : m_containers )
        {
            record.a.reset();
            record.b.reset();
            record.alive = false;
        }
    }

private:
    template <class MV>
    static size_t slotOf( int aType )
    {
        return ( aType < MV::FIRST_TYPE || aType > MV::LAST_TYPE ) ? 0
                                                                   : size_t( aType - MV::FIRST_TYPE );
    }

    static int idIn( const JSON& aStep, const char* aName )
    {
        return static_cast<int>( readInt( aStep, aName, 0, MAX_ID ) );
    }

    CONTAINER_RECORD& container( const JSON& aStep, const char* aName = "c" )
    {
        auto found = m_containers.find( idIn( aStep, aName ) );
        if( found == m_containers.end() )
            throw std::invalid_argument( "unknown container" );
        if( !found->second.alive )
            undefined( "using a destroyed container" );
        return found->second;
    }

    ITER_RECORD& iterator( const JSON& aStep, const char* aName )
    {
        auto found = m_iters.find( idIn( aStep, aName ) );
        if( found == m_iters.end() )
            throw std::invalid_argument( "unknown iterator" );
        if( !m_containers.at( found->second.container ).alive )
            undefined( "iterator of a destroyed container" );
        return found->second;
    }

    static void requireValid( const ITER_RECORD& aRecord )
    {
        if( aRecord.singular )
            undefined( "invalidated iterator" );
    }

    int idOf( const void* aParent ) const
    {
        for( const auto& [id, record] : m_containers )
            if( record.alive && ( record.a.get() == aParent || record.b.get() == aParent ) )
                return id;
        throw std::runtime_error( "iterator parent not found" );
    }

    template <class MV, bool CONST>
    void store( int aId, typename ITER_OF<MV, CONST>::ITER aIt )
    {
        auto*        parent = aIt.*robbed( TAG_PARENT<MV, CONST>{} );
        const int    curType = aIt.*robbed( TAG_TYPE<MV, CONST>{} );
        const bool   filter = aIt.*robbed( TAG_FILTER<MV, CONST>{} );
        const auto   it = aIt.*robbed( TAG_IT<MV, CONST>{} );
        const size_t slot = slotOf<MV>( curType );
        // An in-range operator[] call: no assertion.
        auto&        bucket = ( *parent )[MV::FIRST_TYPE + static_cast<int>( slot )];
        const size_t position = static_cast<size_t>( it.base() - bucket.begin().base() );
        const int    parentId = idOf( parent );
        m_iters.insert_or_assign( aId, ITER_RECORD{ ANY_ITER( aIt ), parentId, slot, position, false } );
        m_events.push_back( JSON::array( { "iter", aId, parentId, curType, filter, position } ) );
    }

    void invalidate( int aContainer, size_t aSlot, size_t aFrom )
    {
        for( auto& [id, record] : m_iters )
            if( record.container == aContainer && record.slot == aSlot && record.position >= aFrom )
                record.singular = true;
    }

    template <class F>
    static void withIter( ITER_RECORD& aRecord, F&& aF )
    {
        switch( aRecord.it.index() )
        {
        case 0: aF.template operator()<MV_A, false>( std::get<0>( aRecord.it ) ); break;
        case 1: aF.template operator()<MV_A, true>( std::get<1>( aRecord.it ) ); break;
        case 2: aF.template operator()<MV_B, false>( std::get<2>( aRecord.it ) ); break;
        default: aF.template operator()<MV_B, true>( std::get<3>( aRecord.it ) ); break;
        }
    }

    template <class F>
    static void withContainer( CONTAINER_RECORD& aRecord, F&& aF )
    {
        if( aRecord.a )
            aF( *aRecord.a );
        else
            aF( *aRecord.b );
    }

    template <class MV>
    static size_t bucketSize( const MV& aMv, size_t aSlot )
    {
        return aMv[MV::FIRST_TYPE + static_cast<int>( aSlot )].size();
    }

    size_t sizeAt( const ITER_RECORD& aRecord )
    {
        size_t size = 0;
        withContainer( m_containers.at( aRecord.container ),
                       [&]( auto& aMv ) { size = bucketSize( aMv, aRecord.slot ); } );
        return size;
    }

    JSON&                           m_events;
    std::map<int, CONTAINER_RECORD> m_containers;
    std::map<int, ITER_RECORD>      m_iters;
    std::set<int>                   m_items;
};


void MV_SCRIPT::Step( const JSON& aStep )
{
    const std::string call = readText( aStep, "call" );

    if( call == "new" )
    {
        checkKeys( aStep, { "call", "c", "inst" } );
        const int         id = idIn( aStep, "c" );
        const std::string inst = readText( aStep, "inst" );
        if( m_containers.count( id ) )
            throw std::invalid_argument( "container id in use" );
        CONTAINER_RECORD record{ nullptr, nullptr, true };
        if( inst == "A" )
            record.a = std::make_unique<MV_A>();
        else if( inst == "B" )
            record.b = std::make_unique<MV_B>();
        else
            throw std::invalid_argument( "unknown instantiation" );
        m_containers.emplace( id, std::move( record ) );
    }
    else if( call == "push_back" )
    {
        checkKeys( aStep, { "call", "c", "item" } );
        CONTAINER_RECORD& record = container( aStep );
        const int         cid = idIn( aStep, "c" );
        const JSON&       item = readArray( aStep, "item", 3 );
        if( item.size() != 3 )
            throw std::invalid_argument( "expected item" );
        const int id = static_cast<int>( integerIn( item[0], 0, MAX_ID, "item" ) );
        const int type = static_cast<int>( integerIn( item[1], INT32_MIN, INT32_MAX, "item" ) );
        const int key = static_cast<int>( integerIn( item[2], INT32_MIN, INT32_MAX, "item" ) );
        if( !m_items.insert( id ).second )
            throw std::invalid_argument( "duplicate item id" );
        if( m_items.size() > MAX_ITEMS )
            throw std::invalid_argument( "harness limit: too many items" );
        withContainer( record,
                       [&]( auto& aMv )
                       {
                           using MV = std::decay_t<decltype( aMv )>;
                           const size_t slot = slotOf<MV>( type );
                           const auto&  bucket = aMv[MV::FIRST_TYPE + static_cast<int>( slot )];
                           // A reallocation invalidates every iterator into the bucket, else only
                           // the past-the-end one.
                           invalidate( cid, slot,
                                       bucket.size() == bucket.capacity() ? 0 : bucket.size() );
                           aMv.push_back( new MV_ITEM{ id, type, key } );
                       } );
    }
    else if( call == "begin" || call == "end" )
    {
        checkKeys( aStep, { "call", "c", "type", "const", "i" } );
        CONTAINER_RECORD& record = container( aStep );
        const int         type = static_cast<int>( readInt( aStep, "type", INT32_MIN, INT32_MAX ) );
        const bool        isConst = readBool( aStep, "const" );
        const int         iid = idIn( aStep, "i" );
        const bool        atEnd = call == "end";
        withContainer( record,
                       [&]( auto& aMv )
                       {
                           using MV = std::decay_t<decltype( aMv )>;
                           if( isConst )
                           {
                               const MV& constant = aMv;
                               store<MV, true>( iid, atEnd ? constant.end( type )
                                                           : constant.begin( type ) );
                           }
                           else
                           {
                               store<MV, false>( iid, atEnd ? aMv.end( type ) : aMv.begin( type ) );
                           }
                       } );
    }
    else if( call == "inc" )
    {
        checkKeys( aStep, { "call", "i" } );
        const int    iid = idIn( aStep, "i" );
        ITER_RECORD& record = iterator( aStep, "i" );
        requireValid( record );
        withIter( record,
                  [&]<class MV, bool CONST>( auto& aIt )
                  {
                      typename ITER_OF<MV, CONST>::ITER it = aIt;
                      ++it;
                      store<MV, CONST>( iid, it );
                  } );
    }
    else if( call == "deref" || call == "arrow" )
    {
        checkKeys( aStep, { "call", "i" } );
        ITER_RECORD& record = iterator( aStep, "i" );
        requireValid( record );
        if( record.position >= sizeAt( record ) )
            undefined( "dereferencing the end of a bucket" );
        const bool arrow = call == "arrow";
        withIter( record,
                  [&]<class MV, bool CONST>( auto& aIt )
                  {
                      const MV_ITEM* item = arrow ? aIt.operator->() : &*aIt;
                      m_events.push_back(
                              JSON::array( { "item", item->m_id, item->m_type, item->m_key } ) );
                  } );
    }
    else if( call == "ne" )
    {
        checkKeys( aStep, { "call", "i", "j" } );
        ITER_RECORD& a = iterator( aStep, "i" );
        ITER_RECORD& b = iterator( aStep, "j" );
        if( a.it.index() != b.it.index() )
            throw std::invalid_argument( "iterator types differ" );
        bool result = false;
        withIter( a,
                  [&]<class MV, bool CONST>( auto& aIt )
                  {
                      auto& bIt = std::get<typename ITER_OF<MV, CONST>::ITER>( b.it );
                      // operator!= reads the positions only when parent, filter and type agree.
                      const bool positions =
                              aIt.*robbed( TAG_PARENT<MV, CONST>{} ) == bIt.*robbed( TAG_PARENT<MV, CONST>{} )
                              && aIt.*robbed( TAG_FILTER<MV, CONST>{} ) == bIt.*robbed( TAG_FILTER<MV, CONST>{} )
                              && aIt.*robbed( TAG_TYPE<MV, CONST>{} ) == bIt.*robbed( TAG_TYPE<MV, CONST>{} );
                      if( positions && ( a.singular || b.singular ) )
                          undefined( "invalidated iterator" );
                      result = aIt != bIt;
                  } );
        m_events.push_back( JSON::array( { "ne", result } ) );
    }
    else if( call == "copy" )
    {
        checkKeys( aStep, { "call", "i", "j" } );
        const int    jid = idIn( aStep, "j" );
        ITER_RECORD& record = iterator( aStep, "i" );
        requireValid( record );
        withIter( record,
                  [&]<class MV, bool CONST>( auto& aIt )
                  {
                      typename ITER_OF<MV, CONST>::ITER copy( aIt );
                      store<MV, CONST>( jid, copy );
                  } );
    }
    else if( call == "erase" )
    {
        checkKeys( aStep, { "call", "c", "i", "j" } );
        CONTAINER_RECORD& target = container( aStep );
        const int         jid = idIn( aStep, "j" );
        ITER_RECORD&      record = iterator( aStep, "i" );
        const size_t      index = record.it.index();
        if( !( ( index == 0 && target.a ) || ( index == 2 && target.b ) ) )
            throw std::invalid_argument( "iterator types differ" );
        requireValid( record );
        if( record.position >= sizeAt( record ) )
            undefined( "erasing the end of a bucket" );
        // Erasing invalidates the iterators at or after the erased position of its bucket.
        invalidate( record.container, record.slot, record.position );
        if( index == 0 )
            store<MV_A, false>( jid, target.a->erase( std::get<0>( record.it ) ) );
        else
            store<MV_B, false>( jid, target.b->erase( std::get<2>( record.it ) ) );
    }
    else if( call == "clear" )
    {
        checkKeys( aStep, { "call", "c", "type" } );
        CONTAINER_RECORD& record = container( aStep );
        const int         cid = idIn( aStep, "c" );
        const int         type = static_cast<int>( readInt( aStep, "type", INT32_MIN, INT32_MAX ) );
        withContainer( record,
                       [&]( auto& aMv )
                       {
                           using MV = std::decay_t<decltype( aMv )>;
                           if( type != MV::UNDEFINED_TYPE )
                               invalidate( cid, slotOf<MV>( type ), 0 );
                           else
                               for( int i = 0; i < MV::TYPES_COUNT; ++i )
                                   invalidate( cid, size_t( i ), 0 );
                           aMv.clear( type );
                       } );
    }
    else if( call == "size" || call == "empty" )
    {
        checkKeys( aStep, { "call", "c", "type" } );
        CONTAINER_RECORD& record = container( aStep );
        const int         type = static_cast<int>( readInt( aStep, "type", INT32_MIN, INT32_MAX ) );
        withContainer( record,
                       [&]( auto& aMv )
                       {
                           if( call == "size" )
                               m_events.push_back( JSON::array(
                                       { "size", static_cast<uint64_t>( aMv.size( type ) ) } ) );
                           else
                               m_events.push_back( JSON::array( { "empty", aMv.empty( type ) } ) );
                       } );
    }
    else if( call == "sort" )
    {
        checkKeys( aStep, { "call", "c" } );
        withContainer( container( aStep ), []( auto& aMv ) { aMv.sort(); } );
    }
    else if( call == "unique" )
    {
        checkKeys( aStep, { "call", "c" } );
        CONTAINER_RECORD& record = container( aStep );
        const int         cid = idIn( aStep, "c" );
        withContainer( record,
                       [&]( auto& aMv )
                       {
                           using MV = std::decay_t<decltype( aMv )>;
                           std::vector<size_t> before;
                           for( int i = 0; i < MV::TYPES_COUNT; ++i )
                               before.push_back( bucketSize( aMv, size_t( i ) ) );
                           aMv.unique();
                           // Erasing the compacted tail invalidates its positions onwards.
                           for( int i = 0; i < MV::TYPES_COUNT; ++i )
                               if( before[i] > 1 )
                                   invalidate( cid, size_t( i ), bucketSize( aMv, size_t( i ) ) );
                       } );
    }
    else if( call == "index" )
    {
        checkKeys( aStep, { "call", "c", "type", "const" } );
        CONTAINER_RECORD& record = container( aStep );
        const int         type = static_cast<int>( readInt( aStep, "type", INT32_MIN, INT32_MAX ) );
        const bool        isConst = readBool( aStep, "const" );
        withContainer( record,
                       [&]( auto& aMv )
                       {
                           using MV = std::decay_t<decltype( aMv )>;
                           JSON ids = JSON::array();
                           if( isConst )
                           {
                               const MV& constant = aMv;
                               for( const MV_ITEM& item : constant[type] )
                                   ids.push_back( item.m_id );
                           }
                           else
                           {
                               for( MV_ITEM& item : aMv[type] )
                                   ids.push_back( item.m_id );
                           }
                           m_events.push_back( JSON::array( { "bucket", ids } ) );
                       } );
    }
    else if( call == "destroy" )
    {
        checkKeys( aStep, { "call", "c" } );
        CONTAINER_RECORD& record = container( aStep );
        record.a.reset();
        record.b.reset();
        record.alive = false;
    }
    else
    {
        throw std::invalid_argument( "unknown call" );
    }
}


JSON multivector( const JSON& aInput, JSON& aAssertions )
{
    checkKeys( aInput, { "op", "steps" } );
    const JSON& steps = readArray( aInput, "steps", MAX_STEPS );
    JSON        events = JSON::array();
    // Items are deleted while the script unwinds too, so the event list outlives the script.
    struct EVENTS_SCOPE
    {
        ~EVENTS_SCOPE() { g_events = nullptr; }
    } eventsScope;
    g_events = &events;
    {
        ASSERTION_SCOPE scope( aAssertions );
        MV_SCRIPT       script( events );
        for( const JSON& step : steps )
            script.Step( step );
        script.Finish();
        ASSERTION_SCOPE::Check();
    }
    return JSON{ { "events", events } };
}

// ---------------------------------------------------------------------------------------------
// utf8.h

std::wstring wideOf( const JSON& aUnits )
{
    if( !aUnits.is_array() || aUnits.size() > MAX_ITEMS )
        throw std::invalid_argument( "expected units" );
    std::wstring out;
    for( const JSON& unit : aUnits )
        out.push_back( static_cast<wchar_t>( integerIn( unit, INT32_MIN, INT32_MAX, "units" ) ) );
    return out;
}


JSON unitsOf( const wxString& aText )
{
    JSON out = JSON::array();
    for( wchar_t unit : aText.ToStdWstring() )
        out.push_back( static_cast<int32_t>( unit ) );
    return out;
}


struct U_ITER
{
    UTF8::uni_iter it;
    int            owner; // -1: the null pointer of uni_iter()
    bool           valid;
};


/// One UTF8 script: strings, uni_iters and the event list.
class UTF8_SCRIPT
{
public:
    explicit UTF8_SCRIPT( JSON& aEvents ) : m_events( aEvents ) {}

    void Step( const JSON& aStep );

private:
    static int idIn( const JSON& aStep, const char* aName )
    {
        return static_cast<int>( readInt( aStep, aName, 0, MAX_ID ) );
    }

    UTF8& text( const JSON& aStep, const char* aName = "s" )
    {
        auto found = m_strings.find( idIn( aStep, aName ) );
        if( found == m_strings.end() )
            throw std::invalid_argument( "unknown string" );
        if( !found->second )
            undefined( "using a destroyed string" );
        return *found->second;
    }

    /// A non-const std::string member call invalidates the string's uni_iters.
    void mutate( int aId )
    {
        for( auto& [id, record] : m_iters )
            if( record.owner == aId )
                record.valid = false;
    }

    U_ITER& iterator( const JSON& aStep, const char* aName )
    {
        auto found = m_iters.find( idIn( aStep, aName ) );
        if( found == m_iters.end() )
            throw std::invalid_argument( "unknown uni_iter" );
        if( !found->second.valid )
            undefined( "invalidated uni_iter" );
        return found->second;
    }

    size_t offsetOf( const UTF8::uni_iter& aIt, int aOwner )
    {
        const unsigned char* p = aIt.*robbed( TAG_UNI{} );
        return static_cast<size_t>(
                p - reinterpret_cast<const unsigned char*>( m_strings.at( aOwner )->c_str() ) );
    }

    void store( int aId, const UTF8::uni_iter& aIt, int aOwner )
    {
        m_iters.insert_or_assign( aId, U_ITER{ aIt, aOwner, true } );
        JSON owner = nullptr, offset = nullptr;
        if( aOwner >= 0 )
        {
            owner = aOwner;
            offset = static_cast<uint64_t>( offsetOf( aIt, aOwner ) );
        }
        m_events.push_back( JSON::array( { "uiter", aId, owner, offset } ) );
    }

    JSON&                                m_events;
    std::map<int, std::unique_ptr<UTF8>> m_strings;
    std::map<int, U_ITER>                m_iters;
};


void UTF8_SCRIPT::Step( const JSON& aStep )
{
    const std::string call = readText( aStep, "call" );

    if( call == "new" )
    {
        const std::string from = readText( aStep, "from" );
        const int         id = idIn( aStep, "s" );
        if( m_strings.count( id ) )
            throw std::invalid_argument( "string id in use" );
        std::unique_ptr<UTF8> made;
        if( from == "default" )
        {
            checkKeys( aStep, { "call", "s", "from" } );
            made = std::make_unique<UTF8>();
        }
        else if( from == "cstr" || from == "string" )
        {
            checkKeys( aStep, { "call", "s", "from", "bytes" } );
            const std::string bytes = readHex( aStep.at( "bytes" ), "bytes" );
            if( from == "cstr" )
                made = std::make_unique<UTF8>( bytes.c_str() );
            else
                made = std::make_unique<UTF8>( bytes );
        }
        else if( from == "copy" )
        {
            checkKeys( aStep, { "call", "s", "from", "src" } );
            made = std::make_unique<UTF8>( text( aStep, "src" ) );
        }
        else if( from == "wxstring" || from == "wchar" )
        {
            checkKeys( aStep, { "call", "s", "from", "units" } );
            const std::wstring units = wideOf( aStep.at( "units" ) );
            if( from == "wxstring" )
                made = std::make_unique<UTF8>( wxString( units.data(), units.size() ) );
            else
                made = std::make_unique<UTF8>( units.c_str() );
        }
        else
        {
            throw std::invalid_argument( "unknown constructor" );
        }
        m_strings.emplace( id, std::move( made ) );
        return;
    }

    if( call == "destroy" )
    {
        checkKeys( aStep, { "call", "s" } );
        text( aStep );
        const int id = idIn( aStep, "s" );
        mutate( id );
        m_strings[id].reset();
        return;
    }

    if( call == "unew" )
    {
        checkKeys( aStep, { "call", "u" } );
        store( idIn( aStep, "u" ), UTF8::uni_iter(), -1 );
        return;
    }

    if( call == "ubegin" || call == "uend" )
    {
        checkKeys( aStep, { "call", "s", "u" } );
        UTF8& s = text( aStep );
        store( idIn( aStep, "u" ), call == "ubegin" ? s.ubegin() : s.uend(), idIn( aStep, "s" ) );
        return;
    }

    if( call == "ucopy" )
    {
        checkKeys( aStep, { "call", "u", "v" } );
        U_ITER&              record = iterator( aStep, "u" );
        const UTF8::uni_iter copy( record.it );
        store( idIn( aStep, "v" ), copy, record.owner );
        return;
    }

    if( call == "uinc" || call == "upostinc" || call == "uderef" || call == "uarrow" )
    {
        const bool post = call == "upostinc";
        if( post )
            checkKeys( aStep, { "call", "u", "v" } );
        else
            checkKeys( aStep, { "call", "u" } );
        U_ITER& record = iterator( aStep, "u" );
        if( record.owner < 0 )
            undefined( "uni_forward reads through a null uni_iter" );
        const bool step = call == "uinc" || post;
        if( step && offsetOf( record.it, record.owner ) == m_strings.at( record.owner )->size() )
            undefined( "uni_iter steps past the end" );
        const int uid = idIn( aStep, "u" );
        const int owner = record.owner;
        if( call == "uinc" )
        {
            ++record.it;
            store( uid, record.it, owner );
        }
        else if( post )
        {
            UTF8::uni_iter       it = record.it;
            const UTF8::uni_iter before = it++;
            store( idIn( aStep, "v" ), before, owner );
            store( uid, it, owner );
        }
        else
        {
            // operator* and operator-> return their local `unsigned result`, which uni_forward
            // leaves unwritten for an invalid sequence (it then returns 0; never otherwise): the
            // genuine uni_forward without a result pointer (no assertion) tells which.
            if( UTF8::uni_forward( record.it.*robbed( TAG_UNI{} ), nullptr ) == 0 )
                undefined( "reading the uninitialized result uni_forward did not store" );
            const unsigned code = call == "uderef" ? *record.it : record.it.operator->();
            m_events.push_back( JSON::array( { "code", code } ) );
        }
        return;
    }

    if( call == "uminus" )
    {
        checkKeys( aStep, { "call", "u", "n", "v" } );
        U_ITER&   record = iterator( aStep, "u" );
        const int n = static_cast<int>( readInt( aStep, "n", INT32_MIN, INT32_MAX ) );
        if( record.owner < 0 )
        {
            if( n != 0 )
                undefined( "pointer arithmetic outside the string" );
        }
        else
        {
            const int64_t target = static_cast<int64_t>( offsetOf( record.it, record.owner ) ) - n;
            if( target < 0 || target > static_cast<int64_t>( m_strings.at( record.owner )->size() ) )
                undefined( "pointer arithmetic outside the string" );
        }
        const int owner = record.owner;
        store( idIn( aStep, "v" ), record.it - n, owner );
        return;
    }

    if( call == "ucmp" )
    {
        checkKeys( aStep, { "call", "u", "v", "cmp" } );
        const U_ITER&     a = iterator( aStep, "u" );
        const U_ITER&     b = iterator( aStep, "v" );
        const std::string cmp = readText( aStep, "cmp" );
        // == and != between any two uni_iters are defined (positions in different live strings
        // compare unequal). <, <=, > and >= across strings are unspecified: the reference's
        // result is the order of two allocations, which the port cannot reproduce.
        const bool ordering = cmp == "lt" || cmp == "le" || cmp == "gt" || cmp == "ge";
        if( ordering && a.owner >= 0 && b.owner >= 0 && a.owner != b.owner )
            throw std::invalid_argument(
                    "harness limit: ordering pointers into different strings is unspecified" );
        bool result;
        if( cmp == "eq" )
            result = a.it == b.it;
        else if( cmp == "ne" )
            result = a.it != b.it;
        else if( cmp == "lt" )
            result = a.it < b.it;
        else if( cmp == "le" )
            result = a.it <= b.it;
        else if( cmp == "gt" )
            result = a.it > b.it;
        else if( cmp == "ge" )
            result = a.it >= b.it;
        else
            throw std::invalid_argument( "unknown comparison" );
        m_events.push_back( JSON::array( { "cmp", result } ) );
        return;
    }

    if( call == "uni_forward" )
    {
        checkKeys( aStep, { "call", "bytes", "result" } );
        const std::string bytes = readHex( aStep.at( "bytes" ), "bytes" );
        const bool        want = readBool( aStep, "result" );
        unsigned          result = 0;
        const int         count = UTF8::uni_forward(
                reinterpret_cast<const unsigned char*>( bytes.c_str() ), want ? &result : nullptr );
        m_events.push_back( JSON::array( { "uni_forward", count, want ? JSON( result ) : JSON() } ) );
        return;
    }

    if( call == "is_utf8" )
    {
        checkKeys( aStep, { "call", "bytes" } );
        const std::string bytes = readHex( aStep.at( "bytes" ), "bytes" );
        m_events.push_back( JSON::array( { "is_utf8", IsUTF8( bytes.c_str() ) } ) );
        return;
    }

    // The members of one string.
    const int sid = idIn( aStep, "s" );
    UTF8&     s = text( aStep );

    if( call == "c_str" || call == "empty" || call == "length" || call == "size"
        || call == "as_string" || call == "bytes" || call == "clear" || call == "wx_str"
        || call == "to_wxstring" || call == "stream" )
    {
        checkKeys( aStep, { "call", "s" } );
        if( call == "c_str" )
        {
            m_events.push_back( JSON::array( { "c_str", hexBytes( std::string( s.c_str() ) ) } ) );
        }
        else if( call == "empty" )
        {
            m_events.push_back( JSON::array( { "empty", s.empty() } ) );
        }
        else if( call == "length" )
        {
            m_events.push_back( JSON::array( { "length", static_cast<uint64_t>( s.length() ) } ) );
        }
        else if( call == "size" )
        {
            m_events.push_back( JSON::array( { "size", static_cast<uint64_t>( s.size() ) } ) );
        }
        else if( call == "as_string" )
        {
            const std::string& bytes = s;
            m_events.push_back( JSON::array( { "string", hexBytes( bytes ) } ) );
        }
        else if( call == "bytes" )
        {
            m_events.push_back( JSON::array( { "bytes", hexBytes( std::string( s.begin(), s.end() ) ) } ) );
        }
        else if( call == "clear" )
        {
            mutate( sid );
            s.clear();
        }
        else if( call == "wx_str" )
        {
            m_events.push_back( JSON::array( { "wx", unitsOf( s.wx_str() ) } ) );
        }
        else if( call == "to_wxstring" )
        {
            m_events.push_back( JSON::array( { "wx", unitsOf( static_cast<wxString>( s ) ) } ) );
        }
        else
        {
            std::ostringstream out;
            out << s;
            m_events.push_back( JSON::array( { "stream", hexBytes( out.str() ) } ) );
        }
    }
    else if( call == "find" )
    {
        checkKeys( aStep, { "call", "s", "c" } );
        const char c = static_cast<char>( readInt( aStep, "c", 0, 255 ) );
        m_events.push_back( JSON::array( { "find", static_cast<uint64_t>( s.find( c ) ) } ) );
    }
    else if( call == "find_from" )
    {
        checkKeys( aStep, { "call", "s", "c", "pos" } );
        const char     c = static_cast<char>( readInt( aStep, "c", 0, 255 ) );
        const uint64_t pos = readU64( aStep.at( "pos" ), "pos" );
        m_events.push_back( JSON::array( { "find", static_cast<uint64_t>( s.find( c, pos ) ) } ) );
    }
    else if( call == "compare" || call == "eq_string" || call == "eq_cstr" )
    {
        checkKeys( aStep, { "call", "s", "bytes" } );
        const std::string bytes = readHex( aStep.at( "bytes" ), "bytes" );
        if( call == "compare" )
            m_events.push_back( JSON::array( { "compare", s.compare( bytes ) } ) );
        else if( call == "eq_string" )
            m_events.push_back( JSON::array( { "eq", s == bytes } ) );
        else
            m_events.push_back( JSON::array( { "eq", s == bytes.c_str() } ) );
    }
    else if( call == "eq_utf8" || call == "ne_utf8" || call == "lt_utf8" || call == "gt_utf8" )
    {
        checkKeys( aStep, { "call", "s", "t" } );
        const UTF8& t = text( aStep, "t" );
        const bool  result = call == "eq_utf8"   ? s == t
                             : call == "ne_utf8" ? s != t
                             : call == "lt_utf8" ? s < t
                                                 : s > t;
        m_events.push_back( JSON::array( { call.substr( 0, 2 ), result } ) );
    }
    else if( call == "find_first_of" || call == "find_first_of_from" )
    {
        const bool from = call == "find_first_of_from";
        if( from )
            checkKeys( aStep, { "call", "s", "bytes", "pos" } );
        else
            checkKeys( aStep, { "call", "s", "bytes" } );
        const std::string bytes = readHex( aStep.at( "bytes" ), "bytes" );
        const uint64_t    result = from ? s.find_first_of( bytes, readU64( aStep.at( "pos" ), "pos" ) )
                                        : s.find_first_of( bytes );
        m_events.push_back( JSON::array( { "find", result } ) );
    }
    else if( call == "append_utf8" || call == "assign" || call == "move_assign" )
    {
        checkKeys( aStep, { "call", "s", "t" } );
        UTF8&     t = text( aStep, "t" );
        const int tid = idIn( aStep, "t" );
        if( call == "append_utf8" )
        {
            mutate( sid );
            s += t;
        }
        else if( call == "assign" )
        {
            mutate( sid );
            s = t;
        }
        else
        {
            // The self-move guard skips the std::string move entirely.
            if( sid != tid )
            {
                mutate( sid );
                mutate( tid );
            }
            s = std::move( t );
        }
    }
    else if( call == "append_char" || call == "assign_char" )
    {
        checkKeys( aStep, { "call", "s", "c" } );
        const char c = static_cast<char>( readInt( aStep, "c", 0, 255 ) );
        mutate( sid );
        if( call == "append_char" )
            s += c;
        else
            s = c;
    }
    else if( call == "append_cstr" || call == "assign_cstr" || call == "assign_string" )
    {
        checkKeys( aStep, { "call", "s", "bytes" } );
        const std::string bytes = readHex( aStep.at( "bytes" ), "bytes" );
        mutate( sid );
        if( call == "append_cstr" )
            s += bytes.c_str();
        else if( call == "assign_cstr" )
            s = bytes.c_str();
        else
            s = bytes;
    }
    else if( call == "append_unicode" )
    {
        checkKeys( aStep, { "call", "s", "w" } );
        const unsigned w = static_cast<unsigned>( readInt( aStep, "w", 0, UINT32_MAX ) );
        mutate( sid );
        s += w;
    }
    else if( call == "assign_wxstring" )
    {
        checkKeys( aStep, { "call", "s", "units" } );
        const std::wstring units = wideOf( aStep.at( "units" ) );
        mutate( sid );
        s = wxString( units.data(), units.size() );
    }
    else if( call == "substr" )
    {
        std::string out;
        try
        {
            if( aStep.size() == 2 )
            {
                checkKeys( aStep, { "call", "s" } );
                out = s.substr();
            }
            else if( aStep.size() == 3 )
            {
                checkKeys( aStep, { "call", "s", "pos" } );
                out = s.substr( readU64( aStep.at( "pos" ), "pos" ) );
            }
            else
            {
                checkKeys( aStep, { "call", "s", "pos", "len" } );
                const uint64_t pos = readU64( aStep.at( "pos" ), "pos" );
                const uint64_t len = readU64( aStep.at( "len" ), "len" );
                out = s.substr( pos, len );
            }
        }
        catch( const std::out_of_range& error )
        {
            m_events.push_back( JSON::array( { "out_of_range", error.what() } ) );
            return;
        }
        m_events.push_back( JSON::array( { "substr", hexBytes( out ) } ) );
    }
    else
    {
        throw std::invalid_argument( "unknown call" );
    }
}


JSON utf8Script( const JSON& aInput, JSON& aAssertions )
{
    checkKeys( aInput, { "op", "steps" } );
    const JSON& steps = readArray( aInput, "steps", MAX_STEPS );
    JSON        events = JSON::array();
    {
        ASSERTION_SCOPE scope( aAssertions );
        UTF8_SCRIPT     script( events );
        for( const JSON& step : steps )
            script.Step( step );
        ASSERTION_SCOPE::Check();
    }
    return JSON{ { "events", events } };
}
} // namespace

// ---------------------------------------------------------------------------------------------
// raii.h, over a recording wxWindow.

namespace
{
/// The wxWindow members raii.h calls, recorded; IsFrozen() replies come from the request.
class RECORDING_WINDOW
{
public:
    RECORDING_WINDOW( JSON& aCalls, std::vector<bool> aFrozen ) :
            m_calls( aCalls ), m_frozen( std::move( aFrozen ) )
    {}

    bool IsFrozen()
    {
        m_calls.push_back( "IsFrozen" );
        if( m_next >= m_frozen.size() )
            throw std::invalid_argument( "missing IsFrozen reply" );
        return m_frozen[m_next++];
    }

    void Thaw() { m_calls.push_back( "Thaw" ); }

    void Freeze() { m_calls.push_back( "Freeze" ); }

    bool Disable()
    {
        m_calls.push_back( "Disable" );
        return true;
    }

    bool Enable( bool aEnable = true )
    {
        m_calls.push_back( aEnable ? "Enable" : "Enable(false)" );
        return true;
    }

    void Raise() { m_calls.push_back( "Raise" ); }

    void CheckUsed() const
    {
        if( m_next != m_frozen.size() )
            throw std::invalid_argument( "unused IsFrozen reply" );
    }

private:
    JSON&             m_calls;
    std::vector<bool> m_frozen;
    size_t            m_next = 0;
};
} // namespace

// <wx/window.h> is already included, so only raii.h's own uses of the name are redirected.
#define wxWindow RECORDING_WINDOW
#include <core/raii.h>
#undef wxWindow

namespace
{
struct TAG_THAWER_COUNT
{
    using type = MEMBER_PTR<WINDOW_THAWER, int>;
    friend type robbed( TAG_THAWER_COUNT );
};

template struct ROB<TAG_THAWER_COUNT, &WINDOW_THAWER::m_freezeCount>;


JSON nuller( const JSON& aInput )
{
    checkKeys( aInput, { "op", "ptr" } );
    void* pointer = reinterpret_cast<void*>(
            static_cast<uintptr_t>( readU64( aInput.at( "ptr" ), "ptr" ) ) );
    uint64_t inside;
    {
        NULLER guard( pointer );
        inside = reinterpret_cast<uintptr_t>( pointer );
    }
    return JSON{ { "inside", inside },
                 { "after", static_cast<uint64_t>( reinterpret_cast<uintptr_t>( pointer ) ) } };
}


JSON windowThawer( const JSON& aInput )
{
    checkKeys( aInput, { "op", "window" } );
    const JSON& window = aInput.at( "window" );
    if( window.is_null() )
        undefined( "dereferencing a null wxWindow" );
    checkKeys( window, { "frozen" } );
    std::vector<bool> frozen;
    for( const JSON& reply : readArray( window, "frozen", 1024 ) )
    {
        if( !reply.is_boolean() )
            throw std::invalid_argument( "expected boolean: frozen" );
        frozen.push_back( reply.get<bool>() );
    }
    JSON             calls = JSON::array();
    RECORDING_WINDOW recorder( calls, std::move( frozen ) );
    int              count;
    {
        WINDOW_THAWER thawer( &recorder );
        recorder.CheckUsed();
        count = thawer.*robbed( TAG_THAWER_COUNT{} );
    }
    return JSON{ { "calls", calls }, { "freeze_count", count } };
}


JSON windowDisabler( const JSON& aInput )
{
    checkKeys( aInput, { "op", "window", "steps" } );
    const bool       hasWindow = readBool( aInput, "window" );
    JSON             calls = JSON::array();
    RECORDING_WINDOW recorder( calls, {} );
    std::vector<std::string> steps;
    for( const JSON& step : readArray( aInput, "steps", 64 ) )
    {
        if( !step.is_string() || ( step != "suspend" && step != "resume" ) )
            throw std::invalid_argument( "invalid steps" );
        steps.push_back( step.get<std::string>() );
    }
    {
        WINDOW_DISABLER disabler( hasWindow ? &recorder : nullptr );
        for( const std::string& step : steps )
        {
            if( step == "suspend" )
                disabler.SuspendForTrueModal();
            else
                disabler.ResumeAfterTrueModal();
        }
    }
    return JSON{ { "calls", calls } };
}

// ---------------------------------------------------------------------------------------------
// json_serializers.h

/// An nlohmann::json from its typed tree: ["null"], ["boolean", b], ["integer", i64],
/// ["unsigned", u64], ["float", bits], ["string", hex], ["binary", hex], ["array", [trees]],
/// ["object", [[hex key, tree], ...]].
JSON readTree( const JSON& aNode, int aDepth = 0 )
{
    if( aDepth > 32 )
        throw std::invalid_argument( "JSON tree too deep" );
    if( !aNode.is_array() || aNode.empty() || !aNode[0].is_string() )
        throw std::invalid_argument( "invalid JSON tree" );
    const std::string tag = aNode[0].get<std::string>();
    if( tag == "null" && aNode.size() == 1 )
        return JSON( nullptr );
    if( aNode.size() != 2 )
        throw std::invalid_argument( "invalid JSON tree" );
    const JSON& value = aNode[1];
    if( tag == "boolean" && value.is_boolean() )
        return JSON( value.get<bool>() );
    if( tag == "integer" )
        return JSON( integerIn( value, INT64_MIN, INT64_MAX, "integer" ) );
    if( tag == "unsigned" )
        return JSON( readU64( value, "unsigned" ) );
    if( tag == "float" )
        return JSON( readDouble( value, "float" ) );
    if( tag == "string" )
        return JSON( readHex( value, "string" ) );
    if( tag == "binary" )
    {
        const std::string bytes = readHex( value, "binary" );
        return JSON::binary( std::vector<std::uint8_t>( bytes.begin(), bytes.end() ) );
    }
    if( tag == "array" && value.is_array() && value.size() <= 64 )
    {
        JSON out = JSON::array();
        for( const JSON& element : value )
            out.push_back( readTree( element, aDepth + 1 ) );
        return out;
    }
    if( tag == "object" && value.is_array() && value.size() <= 64 )
    {
        JSON out = JSON::object();
        for( const JSON& member : value )
        {
            if( !member.is_array() || member.size() != 2 )
                throw std::invalid_argument( "invalid JSON tree" );
            const std::string key = readHex( member[0], "key" );
            if( out.contains( key ) )
                throw std::invalid_argument( "duplicate key" );
            out[key] = readTree( member[1], aDepth + 1 );
        }
        return out;
    }
    throw std::invalid_argument( "invalid JSON tree" );
}


JSON writeTree( const JSON& aValue )
{
    switch( aValue.type() )
    {
    case JSON::value_t::null: return JSON::array( { "null" } );
    case JSON::value_t::boolean: return JSON::array( { "boolean", aValue.get<bool>() } );
    case JSON::value_t::number_integer:
        return JSON::array( { "integer", aValue.get<int64_t>() } );
    case JSON::value_t::number_unsigned:
        return JSON::array( { "unsigned", aValue.get<uint64_t>() } );
    case JSON::value_t::number_float: return JSON::array( { "float", bits( aValue.get<double>() ) } );
    case JSON::value_t::string:
        return JSON::array( { "string", hexBytes( aValue.get<std::string>() ) } );
    case JSON::value_t::binary:
    {
        const auto& bytes = aValue.get_binary();
        return JSON::array( { "binary", hexBytes( std::string( bytes.begin(), bytes.end() ) ) } );
    }
    case JSON::value_t::array:
    {
        JSON out = JSON::array();
        for( const JSON& element : aValue )
            out.push_back( writeTree( element ) );
        return JSON::array( { "array", out } );
    }
    case JSON::value_t::object:
    {
        JSON out = JSON::array();
        for( const auto& [key, element] : aValue.items() )
            out.push_back( JSON::array( { hexBytes( key ), writeTree( element ) } ) );
        return JSON::array( { "object", out } );
    }
    default: throw std::runtime_error( "unexpected JSON value type" );
    }
}


wxString wxOf( const JSON& aUnits )
{
    const std::wstring units = wideOf( aUnits );
    return wxString( units.data(), units.size() );
}


JSON exceptionOf( const nlohmann::json::exception& aError )
{
    return JSON{ { "id", aError.id }, { "what", aError.what() } };
}


// The value types of the optional serializer cases.
using OPT_WX = std::optional<wxString>;
using OPT_STRING = std::optional<std::string>;
using OPT_BOOL = std::optional<bool>;
using OPT_OPT_WX = std::optional<std::optional<wxString>>;


JSON encodeWx( const OPT_WX& aValue )
{
    return aValue ? unitsOf( *aValue ) : JSON();
}


JSON encodeOptional( const std::string& aType, const OPT_WX* aWx, const OPT_STRING* aString,
                     const OPT_BOOL* aBool, const OPT_OPT_WX* aNested )
{
    if( aType == "wxstring" )
        return encodeWx( *aWx );
    if( aType == "string" )
        return *aString ? JSON( hexBytes( **aString ) ) : JSON();
    if( aType == "bool" )
        return *aBool ? JSON( **aBool ) : JSON();
    if( !*aNested )
        return JSON();
    return JSON{ { "inner", encodeWx( **aNested ) } };
}


template <class T>
void decodeOptional( const JSON& aValue, std::optional<T>& aOut );

template <>
void decodeOptional( const JSON& aValue, OPT_WX& aOut )
{
    aOut = aValue.is_null() ? OPT_WX() : OPT_WX( wxOf( aValue ) );
}

template <>
void decodeOptional( const JSON& aValue, OPT_STRING& aOut )
{
    aOut = aValue.is_null() ? OPT_STRING() : OPT_STRING( readHex( aValue, "value" ) );
}

template <>
void decodeOptional( const JSON& aValue, OPT_BOOL& aOut )
{
    if( !aValue.is_null() && !aValue.is_boolean() )
        throw std::invalid_argument( "expected boolean: value" );
    aOut = aValue.is_null() ? OPT_BOOL() : OPT_BOOL( aValue.get<bool>() );
}

template <>
void decodeOptional( const JSON& aValue, OPT_OPT_WX& aOut )
{
    if( aValue.is_null() )
    {
        aOut = std::nullopt;
        return;
    }
    checkKeys( aValue, { "inner" } );
    OPT_WX inner;
    decodeOptional( aValue.at( "inner" ), inner );
    aOut = inner;
}


template <class T>
JSON optionalToJson( const JSON& aInput, const std::string& aType )
{
    T value;
    decodeOptional( aInput.at( "value" ), value );
    JSON j = readTree( aInput.at( "initial" ) );
    nlohmann::adl_serializer<T>::to_json( j, value );
    return JSON{ { "json", writeTree( j ) } };
}


template <class T>
JSON optionalFromJson( const JSON& aInput, const std::string& aType,
                       JSON ( *aEncode )( const std::string&, const T& ) )
{
    T value;
    decodeOptional( aInput.at( "initial" ), value );
    const JSON j = readTree( aInput.at( "json" ) );
    JSON       result = JSON::object();
    try
    {
        nlohmann::adl_serializer<T>::from_json( j, value );
    }
    catch( const nlohmann::json::exception& error )
    {
        result["exception"] = exceptionOf( error );
    }
    result["value"] = aEncode( aType, value );
    return result;
}


JSON encodeAny( const std::string& aType, const OPT_WX& aValue )
{
    return encodeOptional( aType, &aValue, nullptr, nullptr, nullptr );
}

JSON encodeAny( const std::string& aType, const OPT_STRING& aValue )
{
    return encodeOptional( aType, nullptr, &aValue, nullptr, nullptr );
}

JSON encodeAny( const std::string& aType, const OPT_BOOL& aValue )
{
    return encodeOptional( aType, nullptr, nullptr, &aValue, nullptr );
}

JSON encodeAny( const std::string& aType, const OPT_OPT_WX& aValue )
{
    return encodeOptional( aType, nullptr, nullptr, nullptr, &aValue );
}


JSON jsonSerializer( const std::string& aOp, const JSON& aInput )
{
    if( aOp == "char_traits" )
    {
        using TRAITS = nlohmann::detail::char_traits<wxUniChar>;
        const std::string fn = readText( aInput, "fn" );
        if( fn == "eof" )
        {
            checkKeys( aInput, { "op", "fn" } );
            return JSON{ { "result", static_cast<uint64_t>( TRAITS::eof() ) } };
        }
        checkKeys( aInput, { "op", "fn", "value" } );
        const uint32_t value = static_cast<uint32_t>( readInt( aInput, "value", 0, UINT32_MAX ) );
        if( fn == "to_int_type" )
            return JSON{ { "result", TRAITS::to_int_type( wxUniChar( value ) ) } };
        if( fn == "to_char_type" )
            return JSON{ { "result", TRAITS::to_char_type( value ).GetValue() } };
        throw std::invalid_argument( "unknown function" );
    }
    if( aOp == "wxstring_to_json" )
    {
        checkKeys( aInput, { "op", "units", "initial" } );
        const wxString s = wxOf( aInput.at( "units" ) );
        JSON           j = readTree( aInput.at( "initial" ) );
        nlohmann::adl_serializer<wxString>::to_json( j, s );
        return JSON{ { "json", writeTree( j ) } };
    }
    if( aOp == "wxstring_from_json" )
    {
        checkKeys( aInput, { "op", "json", "initial" } );
        wxString   s = wxOf( aInput.at( "initial" ) );
        const JSON j = readTree( aInput.at( "json" ) );
        JSON       result = JSON::object();
        try
        {
            nlohmann::adl_serializer<wxString>::from_json( j, s );
        }
        catch( const nlohmann::json::exception& error )
        {
            result["exception"] = exceptionOf( error );
        }
        result["units"] = unitsOf( s );
        return result;
    }
    if( aOp == "optional_to_json" )
    {
        checkKeys( aInput, { "op", "t", "value", "initial" } );
        const std::string t = readText( aInput, "t" );
        if( t == "wxstring" )
            return optionalToJson<OPT_WX>( aInput, t );
        if( t == "string" )
            return optionalToJson<OPT_STRING>( aInput, t );
        if( t == "bool" )
            return optionalToJson<OPT_BOOL>( aInput, t );
        if( t == "optional_wxstring" )
            return optionalToJson<OPT_OPT_WX>( aInput, t );
        throw std::invalid_argument( "unknown type" );
    }
    checkKeys( aInput, { "op", "t", "json", "initial" } );
    const std::string t = readText( aInput, "t" );
    if( t == "wxstring" )
        return optionalFromJson<OPT_WX>( aInput, t, encodeAny );
    if( t == "string" )
        return optionalFromJson<OPT_STRING>( aInput, t, encodeAny );
    if( t == "bool" )
        return optionalFromJson<OPT_BOOL>( aInput, t, encodeAny );
    if( t == "optional_wxstring" )
        return optionalFromJson<OPT_OPT_WX>( aInput, t, encodeAny );
    throw std::invalid_argument( "unknown type" );
}

// ---------------------------------------------------------------------------------------------

JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );
    JSON              assertions = JSON::array();
    JSON              result;

    if( op == "multivector" )
    {
        result = multivector( aInput, assertions );
    }
    else if( op == "utf8" )
    {
        result = utf8Script( aInput, assertions );
    }
    else
    {
        ASSERTION_SCOPE scope( assertions );
        if( op == "run_on_pair" )
            result = runOnPair( aInput );
        else if( op == "adjacent_pairs" || op == "for_all_pairs" )
            result = pairsOf( aInput, op == "for_all_pairs" );
        else if( op == "contains" )
            result = containsOf( aInput );
        else if( op == "pair_contains" )
            result = pairContains( aInput );
        else if( op == "within_wrapped_range" )
            result = withinWrappedRange( aInput );
        else if( op == "remove_duplicates" || op == "remove_duplicates_by" )
            result = removeDuplicates( aInput );
        else if( op == "signbit" )
            result = signbitOf( aInput );
        else if( op == "longest_common_subset" )
            result = longestCommonSubset( aInput );
        else if( op == "lexicographical_compare_three_way" )
            result = lexicographical( aInput );
        else if( op == "nuller" )
            result = nuller( aInput );
        else if( op == "window_thawer" )
            result = windowThawer( aInput );
        else if( op == "window_disabler" )
            result = windowDisabler( aInput );
        else if( op == "char_traits" || op == "wxstring_to_json" || op == "wxstring_from_json"
                 || op == "optional_to_json" || op == "optional_from_json" )
            result = jsonSerializer( op, aInput );
        else
            throw std::invalid_argument( "unknown operation" );
        ASSERTION_SCOPE::Check();
    }

    result["assertions"] = std::move( assertions );
    return result;
}
} // namespace


namespace oracle
{
void RegisterCoreUiHeadersP001( REGISTRY& aRegistry )
{
    aRegistry.Add( CORE_UI_UNIT, "libs/core/include/core/kicad_algo.h", run );
}
} // namespace oracle
