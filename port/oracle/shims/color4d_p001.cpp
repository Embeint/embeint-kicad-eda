// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned KIGFX::COLOR4D header bodies (include/gal/color4d.h): the default and the
// four-component constructors, Brighten, Darken, Invert, Brightened, Darkened, Mix, WithAlpha,
// Inverted, GetBrightness, std::hash<KIGFX::COLOR4D> and the EDA_COLOR_T enumerators. The
// out-of-line members (common/gal/color4d.cpp) belong to another unit and are not called.
//
// A colour is built with the default constructor and its public members are then assigned the
// request's IEEE bit strings, so every double (negative, above one, infinite, NaN with any sign and
// payload, signalling) reaches the bodies without passing the constructor's assertions; "text"
// sets m_text to a new shared wxString, so the reply shows whether a body keeps the pointer. The
// adapter decodes and encodes values exactly and never computes a reply itself.
//
// Each operation runs in its own non-inlinable, IPA-opaque function (noipa), so the inline
// bodies are compiled once each, in a fixed context whose instruction order the Rust port
// records (the operand order of an SSE2 instruction decides which of two NaN operands survives).
//
// Every inline body is defined for every input: double arithmetic and comparisons only, no
// integer conversion. A failed wxASSERT calls wxOnAssert when a handler is installed (wx 3.2's
// default one is, without a wxApp). A recording handler wraps the process's handler for each
// operation (as the grid_geometry.cpp adapter does) and the reply lists every call's line,
// function, condition and message; the handler returns, so the body continues to its return.
#include "registry.h"
#include <gal/color4d.h>
#include <wx/debug.h>
#include <wx/string.h>
#include <bit>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <iomanip>
#include <locale>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>

namespace
{
using oracle::JSON;
using KIGFX::COLOR4D;
constexpr const char* COLOR4D_UNIT = "include.gal.application.ui.p001";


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
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


double decodeBits( const JSON& aValue )
{
    if( !aValue.is_string() )
        throw std::invalid_argument( "expected hex" );
    const std::string text = aValue.get<std::string>();
    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( "invalid hex" );
    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


std::string hex64( uint64_t aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << aValue;
    return s.str();
}


JSON bits( double aValue )
{
    return hex64( std::bit_cast<uint64_t>( aValue ) );
}


// A colour: the bits of r, g, b and a, assigned to the members of a default-constructed COLOR4D,
// and whether m_text holds a string.
COLOR4D readColor( const JSON& aValue )
{
    checkKeys( aValue, { "r", "g", "b", "a", "text" } );
    if( !aValue.at( "text" ).is_boolean() )
        throw std::invalid_argument( "expected boolean: text" );
    COLOR4D color;
    color.r = decodeBits( aValue.at( "r" ) );
    color.g = decodeBits( aValue.at( "g" ) );
    color.b = decodeBits( aValue.at( "b" ) );
    color.a = decodeBits( aValue.at( "a" ) );
    if( aValue.at( "text" ).get<bool>() )
        color.m_text = std::make_shared<wxString>( wxS( "text" ) );
    return color;
}


JSON color( const COLOR4D& aColor )
{
    return JSON{ { "r", bits( aColor.r ) },
                 { "g", bits( aColor.g ) },
                 { "b", bits( aColor.b ) },
                 { "a", bits( aColor.a ) },
                 { "text", aColor.m_text != nullptr } };
}

// ---------------------------------------------------------------------------------------------
// The bodies, each compiled once in its own function.

[[gnu::noipa]] COLOR4D defaultColor()
{
    return COLOR4D();
}


[[gnu::noipa]] COLOR4D construct( double aRed, double aGreen, double aBlue, double aAlpha )
{
    return COLOR4D( aRed, aGreen, aBlue, aAlpha );
}


// The in-place bodies return *this; the reply reports that the reference is the operand.
[[gnu::noipa]] bool brighten( COLOR4D& aColor, double aFactor )
{
    return &aColor.Brighten( aFactor ) == &aColor;
}


[[gnu::noipa]] bool darken( COLOR4D& aColor, double aFactor )
{
    return &aColor.Darken( aFactor ) == &aColor;
}


[[gnu::noipa]] bool invert( COLOR4D& aColor )
{
    return &aColor.Invert() == &aColor;
}


[[gnu::noipa]] COLOR4D brightened( const COLOR4D& aColor, double aFactor )
{
    return aColor.Brightened( aFactor );
}


[[gnu::noipa]] COLOR4D darkened( const COLOR4D& aColor, double aFactor )
{
    return aColor.Darkened( aFactor );
}


[[gnu::noipa]] COLOR4D mix( const COLOR4D& aColor, const COLOR4D& aOther, double aFactor )
{
    return aColor.Mix( aOther, aFactor );
}


[[gnu::noipa]] COLOR4D withAlpha( const COLOR4D& aColor, double aAlpha )
{
    return aColor.WithAlpha( aAlpha );
}


[[gnu::noipa]] COLOR4D inverted( const COLOR4D& aColor )
{
    return aColor.Inverted();
}


[[gnu::noipa]] double brightness( const COLOR4D& aColor )
{
    return aColor.GetBrightness();
}


[[gnu::noipa]] std::size_t hashOf( const COLOR4D& aColor )
{
    return std::hash<COLOR4D>()( aColor );
}


// Every EDA_COLOR_T enumerator in declaration order, as its int value.
JSON edaColors()
{
    const std::pair<const char*, EDA_COLOR_T> values[] = {
        { "UNSPECIFIED_COLOR", UNSPECIFIED_COLOR },
        { "BLACK", BLACK },
        { "DARKDARKGRAY", DARKDARKGRAY },
        { "DARKGRAY", DARKGRAY },
        { "LIGHTGRAY", LIGHTGRAY },
        { "WHITE", WHITE },
        { "LIGHTYELLOW", LIGHTYELLOW },
        { "DARKBLUE", DARKBLUE },
        { "DARKGREEN", DARKGREEN },
        { "DARKCYAN", DARKCYAN },
        { "DARKRED", DARKRED },
        { "DARKMAGENTA", DARKMAGENTA },
        { "DARKBROWN", DARKBROWN },
        { "BLUE", BLUE },
        { "GREEN", GREEN },
        { "CYAN", CYAN },
        { "RED", RED },
        { "MAGENTA", MAGENTA },
        { "BROWN", BROWN },
        { "LIGHTBLUE", LIGHTBLUE },
        { "LIGHTGREEN", LIGHTGREEN },
        { "LIGHTCYAN", LIGHTCYAN },
        { "LIGHTRED", LIGHTRED },
        { "LIGHTMAGENTA", LIGHTMAGENTA },
        { "YELLOW", YELLOW },
        { "PUREBLUE", PUREBLUE },
        { "PUREGREEN", PUREGREEN },
        { "PURECYAN", PURECYAN },
        { "PURERED", PURERED },
        { "PUREMAGENTA", PUREMAGENTA },
        { "PUREYELLOW", PUREYELLOW },
        { "LIGHTERORANGE", LIGHTERORANGE },
        { "DARKORANGE", DARKORANGE },
        { "ORANGE", ORANGE },
        { "LIGHTORANGE", LIGHTORANGE },
        { "PUREORANGE", PUREORANGE },
        { "NBCOLORS", NBCOLORS },
        { "HIGHLIGHT_FLAG", HIGHLIGHT_FLAG },
        { "MASKCOLOR", MASKCOLOR },
    };
    JSON out = JSON::array();
    for( const auto& [name, value] : values )
        out.push_back( JSON::array( { name, static_cast<int>( value ) } ) );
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
        if( !aFile.EndsWith( wxS( "include/gal/color4d.h" ) ) )
            g_foreignAssertion = true;

        g_assertions->push_back( JSON{ { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one operation, and only if a
/// handler is installed (wxASSERT calls wxOnAssert only then).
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

    /// An assertion from another source would be outside what this adapter models.
    static void Check()
    {
        if( g_foreignAssertion )
            throw std::runtime_error( "unexpected wx assertion site" );
    }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );
    JSON              calls = JSON::array();
    JSON              result;

    if( op == "default" )
    {
        checkKeys( aInput, { "op" } );
        ASSERTION_SCOPE scope( calls );
        result = JSON{ { "color", color( defaultColor() ) } };
    }
    else if( op == "construct" )
    {
        checkKeys( aInput, { "op", "r", "g", "b", "a" } );
        const double r = decodeBits( aInput.at( "r" ) );
        const double g = decodeBits( aInput.at( "g" ) );
        const double b = decodeBits( aInput.at( "b" ) );
        const double a = decodeBits( aInput.at( "a" ) );
        ASSERTION_SCOPE scope( calls );
        result = JSON{ { "color", color( construct( r, g, b, a ) ) } };
    }
    else if( op == "brighten" || op == "darken" )
    {
        checkKeys( aInput, { "op", "color", "factor" } );
        COLOR4D      c = readColor( aInput.at( "color" ) );
        const double factor = decodeBits( aInput.at( "factor" ) );
        ASSERTION_SCOPE scope( calls );
        const bool self = op == "brighten" ? brighten( c, factor ) : darken( c, factor );
        result = JSON{ { "color", color( c ) }, { "self", self } };
    }
    else if( op == "invert" )
    {
        checkKeys( aInput, { "op", "color" } );
        COLOR4D         c = readColor( aInput.at( "color" ) );
        ASSERTION_SCOPE scope( calls );
        const bool      self = invert( c );
        result = JSON{ { "color", color( c ) }, { "self", self } };
    }
    else if( op == "brightened" || op == "darkened" || op == "with_alpha" )
    {
        const char* name = op == "with_alpha" ? "alpha" : "factor";
        checkKeys( aInput, { "op", "color", name } );
        const COLOR4D c = readColor( aInput.at( "color" ) );
        const double  value = decodeBits( aInput.at( name ) );
        ASSERTION_SCOPE scope( calls );
        const COLOR4D out = op == "brightened" ? brightened( c, value )
                            : op == "darkened" ? darkened( c, value )
                                               : withAlpha( c, value );
        result = JSON{ { "color", color( out ) } };
    }
    else if( op == "mix" )
    {
        checkKeys( aInput, { "op", "color", "other", "factor" } );
        const COLOR4D c = readColor( aInput.at( "color" ) );
        const COLOR4D other = readColor( aInput.at( "other" ) );
        const double  factor = decodeBits( aInput.at( "factor" ) );
        ASSERTION_SCOPE scope( calls );
        result = JSON{ { "color", color( mix( c, other, factor ) ) } };
    }
    else if( op == "inverted" )
    {
        checkKeys( aInput, { "op", "color" } );
        const COLOR4D   c = readColor( aInput.at( "color" ) );
        ASSERTION_SCOPE scope( calls );
        result = JSON{ { "color", color( inverted( c ) ) } };
    }
    else if( op == "brightness" )
    {
        checkKeys( aInput, { "op", "color" } );
        const COLOR4D   c = readColor( aInput.at( "color" ) );
        ASSERTION_SCOPE scope( calls );
        result = JSON{ { "value", bits( brightness( c ) ) } };
    }
    else if( op == "hash" )
    {
        checkKeys( aInput, { "op", "color" } );
        const COLOR4D   c = readColor( aInput.at( "color" ) );
        ASSERTION_SCOPE scope( calls );
        result = JSON{ { "hash", hex64( hashOf( c ) ) } };
    }
    else if( op == "eda_colors" )
    {
        checkKeys( aInput, { "op" } );
        result = JSON{ { "values", edaColors() } };
    }
    else
    {
        throw std::invalid_argument( "unknown operation" );
    }

    ASSERTION_SCOPE::Check();
    result["assertions"] = std::move( calls );
    return result;
}
} // namespace


namespace oracle
{
void RegisterColor4D( REGISTRY& aRegistry )
{
    aRegistry.Add( COLOR4D_UNIT, "include/gal/color4d.h", run );
}
} // namespace oracle
