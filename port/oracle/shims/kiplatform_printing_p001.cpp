// SPDX-License-Identifier: GPL-3.0-or-later
// Adapter for libs.kiplatform.include.application.ui.p001: the public header
// libs/kiplatform/include/printing.h at the pin, included unchanged.
//
// It observes what the header defines: the PRINTING_TRACE mask, the PRINT_RESULT enumerator
// values and the inline PrintResultToString, called here with the genuine `_()`
// (wxGetTranslation) and no wxTranslations installed. Through
// reference/kiplatform_printing_probe.cpp, which compiles the same header text in a renamed
// namespace, it also observes the message id PrintResultToString translates and that the
// translation is what it returns, and the default argument aCurrentPage = 0 of PrintPDF. No
// platform body (os/unix/printing.cpp) is linked or called.
#include "registry.h"
#include "reference/kiplatform_printing_probe.h"

#include <printing.h>

#include <wx/string.h>
#include <wx/translation.h>

#include <cstdint>
#include <cwchar>
#include <initializer_list>
#include <limits>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <vector>

namespace
{
using oracle::JSON;
namespace PRINTING = KIPLATFORM::PRINTING;

constexpr const char* PRINTING_UNIT = "libs.kiplatform.include.application.ui.p001";
// Request bounds, identical in the Rust adapter.
constexpr size_t MAX_UNITS = 4096;
constexpr size_t MAX_BYTES = 4096;

static_assert( wxUSE_UNICODE_WCHAR && !wxUSE_UNICODE_UTF8 && sizeof( wchar_t ) == 4
                       && WCHAR_MIN < 0,
               "strings are encoded as signed 32-bit wchar_t units" );
// A scoped enumeration's underlying type is int unless stated: every int is a PRINT_RESULT.
static_assert( std::is_same_v<std::underlying_type_t<PRINTING::PRINT_RESULT>, int>,
               "PRINT_RESULT values travel as int32" );


void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() || aInput.size() != aFields.size() )
        throw std::invalid_argument( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
    }
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );

    return aInput.at( aName ).get<std::string>();
}


// An int32. nlohmann stores "-0" as a signed zero, accepted here.
int readInt32( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_number_integer() )
        throw std::invalid_argument( "integer out of range: " + aName );

    if( aValue.is_number_unsigned() )
    {
        if( aValue.get<uint64_t>() > uint64_t( std::numeric_limits<int32_t>::max() ) )
            throw std::invalid_argument( "integer out of range: " + aName );

        return static_cast<int>( aValue.get<uint64_t>() );
    }

    const int64_t number = aValue.get<int64_t>();

    if( number < std::numeric_limits<int32_t>::min() || number > std::numeric_limits<int32_t>::max() )
        throw std::invalid_argument( "integer out of range: " + aName );

    return static_cast<int>( number );
}


// A wxString as its signed 32-bit wchar_t units.
std::wstring readUnits( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_array() )
        throw std::invalid_argument( "expected array: " + aName );

    if( aValue.size() > MAX_UNITS )
        throw std::invalid_argument( "too many entries: " + aName );

    std::wstring units;

    for( const JSON& unit : aValue )
        units.push_back( static_cast<wchar_t>( readInt32( unit, aName ) ) );

    return units;
}


// Bytes travel as lower-case hex so every value is exact.
std::string readBytes( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_string() )
        throw std::invalid_argument( "invalid hex: " + aName );

    const std::string& text = aValue.get_ref<const std::string&>();

    if( text.size() % 2 != 0 || text.size() > 2 * MAX_BYTES
        || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
    {
        throw std::invalid_argument( "invalid hex: " + aName );
    }

    std::string bytes;

    for( size_t i = 0; i < text.size(); i += 2 )
        bytes.push_back( static_cast<char>( std::stoi( text.substr( i, 2 ), nullptr, 16 ) ) );

    return bytes;
}


JSON hex( const std::string& aBytes )
{
    static constexpr char digits[] = "0123456789abcdef";
    std::string text;

    for( const char byte : aBytes )
    {
        const unsigned char value = static_cast<unsigned char>( byte );
        text.push_back( digits[value >> 4] );
        text.push_back( digits[value & 15] );
    }

    return text;
}


JSON units( const std::wstring& aUnits )
{
    JSON array = JSON::array();

    for( const wchar_t unit : aUnits )
        array.push_back( static_cast<int32_t>( unit ) );

    return array;
}


JSON constants()
{
    using RESULT = PRINTING::PRINT_RESULT;
    JSON results = JSON::array();

    for( const auto& [name, value] : { std::pair{ "OK", RESULT::OK },
                                       std::pair{ "CANCELLED", RESULT::CANCELLED },
                                       std::pair{ "FILE_NOT_FOUND", RESULT::FILE_NOT_FOUND },
                                       std::pair{ "FAILED_TO_LOAD", RESULT::FAILED_TO_LOAD },
                                       std::pair{ "FAILED_TO_PRINT", RESULT::FAILED_TO_PRINT },
                                       std::pair{ "UNSUPPORTED", RESULT::UNSUPPORTED },
                                       std::pair{ "UNKNOWN_ERROR", RESULT::UNKNOWN_ERROR } } )
    {
        results.push_back( JSON::array( { name, static_cast<int>( value ) } ) );
    }

    return { { "print_result", results }, { "printing_trace", PRINTING_TRACE } };
}


// The genuine inline body with the genuine wxGetTranslation. No wxLocale exists in the oracle,
// so wxTranslations::Get() is null and `_()` returns its argument.
JSON toString( const JSON& aInput )
{
    checkKeys( aInput, { "op", "result" } );
    const int result = readInt32( aInput.at( "result" ), "result" );

    if( wxTranslations::Get() != nullptr )
        throw std::logic_error( "a wxTranslations object is installed" );

    const wxString value = PRINTING::PrintResultToString( static_cast<PRINTING::PRINT_RESULT>( result ) );
    return { { "value", units( std::wstring( value.wc_str(), value.length() ) ) } };
}


JSON toStringTranslated( const JSON& aInput )
{
    checkKeys( aInput, { "op", "result", "translation" } );
    const int          result = readInt32( aInput.at( "result" ), "result" );
    const std::wstring translation = readUnits( aInput.at( "translation" ), "translation" );

    const kiplatform_printing_probe::TRANSLATED call =
            kiplatform_printing_probe::CallPrintResultToString( result, translation );

    return { { "msgids", call.msgids }, { "value", units( call.value ) } };
}


JSON printPdf( const JSON& aInput )
{
    const bool explicitPage = aInput.contains( "current_page" );

    if( explicitPage )
        checkKeys( aInput, { "op", "file", "current_page", "returned" } );
    else
        checkKeys( aInput, { "op", "file", "returned" } );

    const std::string file = readBytes( aInput.at( "file" ), "file" );
    const int currentPage = explicitPage ? readInt32( aInput.at( "current_page" ), "current_page" ) : 0;
    const int returned = readInt32( aInput.at( "returned" ), "returned" );

    const kiplatform_printing_probe::PRINT_CALL call =
            kiplatform_printing_probe::CallPrintPDF( file, explicitPage, currentPage, returned );

    return { { "calls", call.calls },
             { "current_page", call.currentPage },
             { "file", hex( call.file ) },
             { "returned", call.returned } };
}


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );

    if( op == "constants" )
    {
        checkKeys( aInput, { "op" } );
        return constants();
    }

    if( op == "to_string" )
        return toString( aInput );

    if( op == "to_string_translated" )
        return toStringTranslated( aInput );

    if( op == "print_pdf" )
        return printPdf( aInput );

    throw std::invalid_argument( "unknown operation" );
}
} // namespace

namespace oracle
{
void RegisterKiplatformPrintingP001( REGISTRY& aRegistry )
{
    aRegistry.Add( PRINTING_UNIT, "libs/kiplatform/include/printing.h", run );
}
} // namespace oracle
