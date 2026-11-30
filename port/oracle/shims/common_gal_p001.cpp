// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned common/gal/color4d.cpp (unit common.gal.application.ui.p001): every out-of-line
// KIGFX::COLOR4D member, the static colours and colorRefs(). The bodies are the unchanged
// color4d.cpp the font-reference archive already compiles; this adapter only calls them.
//
// A colour is built with the default constructor and its public members are then assigned the
// request's IEEE bit strings, so every double reaches the bodies without the header's asserting
// constructor; "text" is null or the wchar_t units of a new shared m_text. Strings are exchanged
// as wchar_t units, byte strings as lower-case hex. The adapter decodes and encodes values
// exactly and never computes a reply itself.
//
// wxColour::FromString, which SetFromWxString calls directly (GCC devirtualizes the call on its
// local wxColour), is the one toolkit service the bodies use. It is linked with --wrap: while an
// operation is armed, the fake records the string it was given and returns the request's
// "wx_colour" script (null: false; channels: wxColour::Set( r, g, b, a ), true), so the reply
// lists every call; unarmed calls reach wxWidgets. KiROUND's overflow report (ToHexString) is
// recorded by kimath_log::Logged. wxConvWhateverWorks' strict UTF-8 assertion (operator<< of a
// text above U+10FFFF) is recorded by a handler that wraps the process's one, which returns.
//
// Undefined evaluations are refused before the real call with "undefined: <operation>", by
// walking the same evaluation on the request's values: a double converted to unsigned char
// (ToColour, and ToCSSString, operator<< and to_json without a text) or unsigned (LegacyMix)
// out of range, FromHSV's hue loop that never ends or its (int) conversion out of range
// (Saturate's hue is the genuine ToHSV's), and a signed overflow in FindNearestLegacyColor. A
// terminating hue above 360 * 2^24 is refused as "harness limit: <operation>".
#include "registry.h"
#include "kimath_log.h"
#include <gal/color4d.h>
#include <json_common.h>
#include <wx/colour.h>
#include <wx/debug.h>
#include <wx/string.h>
#include <array>
#include <bit>
#include <cstdint>
#include <iomanip>
#include <ios>
#include <locale>
#include <optional>
#include <ostream>
#include <sstream>
#include <stdexcept>
#include <streambuf>
#include <string>

namespace
{
using oracle::JSON;
using KIGFX::COLOR4D;
constexpr const char* COMMON_GAL_UNIT = "common.gal.application.ui.p001";
constexpr size_t      MAX_UNITS = 4096;
constexpr int64_t     MAX_WIDTH = 4096;
constexpr int64_t     MAX_CAPACITY = 4096;
constexpr double      HUE_LOOP_BOUND = 6039797760.0; // 360 * 2^24

const char* const CHANNEL_CAST = "static_cast<wxColourBase::ChannelType>( x * 255 + 0.5 )";
const char* const UNSIGNED_CAST = "(unsigned) ( 255.0 * x )";
const char* const HUE_LOOP = "while( hh >= 360.0 ) hh -= 360.0";
const char* const HUE_CAST = "(int) hh";
const char* const DISTANCE = "int distance in FindNearestLegacyColor";


[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


[[noreturn]] void Undefined( const char* aOperation )
{
    Fail( std::string( "undefined: " ) + aOperation );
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
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        Fail( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


bool ReadBool( const JSON& aInput, const char* aName )
{
    if( !aInput.at( aName ).is_boolean() )
        Fail( std::string( "expected boolean: " ) + aName );
    return aInput.at( aName ).get<bool>();
}


double DecodeBits( const JSON& aValue )
{
    if( !aValue.is_string() )
        Fail( "expected hex" );
    const std::string text = aValue.get<std::string>();
    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        Fail( "invalid hex" );
    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


std::string Hex64( uint64_t aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << aValue;
    return s.str();
}


JSON Bits( double aValue )
{
    return Hex64( std::bit_cast<uint64_t>( aValue ) );
}


std::string HexBytes( const std::string& aBytes )
{
    static const char digits[] = "0123456789abcdef";
    std::string       out;

    for( unsigned char c : aBytes )
    {
        out.push_back( digits[c >> 4] );
        out.push_back( digits[c & 15] );
    }

    return out;
}


/// A JSON integer within [aMin, aMax] (refused before any narrowing).
int64_t ReadInteger( const JSON& aValue, int64_t aMin, int64_t aMax, const char* aName )
{
    const std::string message = std::string( "integer out of range: " ) + aName;

    if( !aValue.is_number_integer() )
        Fail( message );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();
        if( aMax < 0 || number > static_cast<uint64_t>( aMax ) )
            Fail( message );
        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();
    if( number < aMin || number > aMax )
        Fail( message );
    return number;
}


/// A wxString of the request's wchar_t units (at most MAX_UNITS, each a 32-bit value).
wxString ReadUnits( const JSON& aValue, const char* aName )
{
    if( !aValue.is_array() || aValue.size() > MAX_UNITS )
        Fail( std::string( "expected units: " ) + aName );

    std::wstring units;

    for( const JSON& unit : aValue )
        units.push_back( static_cast<wchar_t>( ReadInteger( unit, INT32_MIN, INT32_MAX, aName ) ) );

    return wxString( units.data(), units.size() );
}


JSON UnitsOf( const wxString& aText )
{
    JSON           out = JSON::array();
    const wchar_t* data = aText.wc_str();

    for( size_t i = 0; i < aText.length(); ++i )
        out.push_back( static_cast<int32_t>( data[i] ) );

    return out;
}


// A colour: the bits of r, g, b and a assigned to a default-constructed COLOR4D, and m_text.
COLOR4D ReadColor( const JSON& aValue )
{
    Keys( aValue, { "r", "g", "b", "a", "text" } );
    COLOR4D color;
    color.r = DecodeBits( aValue.at( "r" ) );
    color.g = DecodeBits( aValue.at( "g" ) );
    color.b = DecodeBits( aValue.at( "b" ) );
    color.a = DecodeBits( aValue.at( "a" ) );

    if( !aValue.at( "text" ).is_null() )
        color.m_text = std::make_shared<wxString>( ReadUnits( aValue.at( "text" ), "text" ) );

    return color;
}


JSON ColorJSON( const COLOR4D& aColor )
{
    return JSON{ { "r", Bits( aColor.r ) },
                 { "g", Bits( aColor.g ) },
                 { "b", Bits( aColor.b ) },
                 { "a", Bits( aColor.a ) },
                 { "text", aColor.m_text ? UnitsOf( *aColor.m_text ) : JSON() } };
}


std::array<unsigned char, 4> ReadChannels( const JSON& aValue, const char* aName )
{
    if( !aValue.is_object() )
        Fail( std::string( "expected channels: " ) + aName );

    Keys( aValue, { "r", "g", "b", "a" } );
    std::array<unsigned char, 4> out{};
    const char*                  names[] = { "r", "g", "b", "a" };

    for( size_t i = 0; i < 4; ++i )
        out[i] = static_cast<unsigned char>( ReadInteger( aValue.at( names[i] ), 0, 255, aName ) );

    return out;
}


JSON ColourJSON( const wxColour& aColour )
{
    return JSON{ { "r", aColour.Red() },
                 { "g", aColour.Green() },
                 { "b", aColour.Blue() },
                 { "a", aColour.Alpha() } };
}

// ---------------------------------------------------------------------------------------------
// The scripted wxColour::FromString.

struct COLOUR_SCRIPT
{
    bool                                        armed = false;
    std::optional<std::array<unsigned char, 4>> reply;
    JSON*                                       calls = nullptr;
};

COLOUR_SCRIPT g_colour;


/// Arms the fake for one operation with the request's "wx_colour" script.
class COLOUR_SCOPE
{
public:
    COLOUR_SCOPE( const JSON& aScript, JSON& aCalls )
    {
        g_colour.reply.reset();

        if( !aScript.is_null() )
            g_colour.reply = ReadChannels( aScript, "wx_colour" );

        g_colour.calls = &aCalls;
        g_colour.armed = true;
    }

    ~COLOUR_SCOPE()
    {
        g_colour.armed = false;
        g_colour.calls = nullptr;
        g_colour.reply.reset();
    }

    COLOUR_SCOPE( const COLOUR_SCOPE& ) = delete;
    COLOUR_SCOPE& operator=( const COLOUR_SCOPE& ) = delete;
};

// ---------------------------------------------------------------------------------------------
// wxOnAssert recording for wxConvWhateverWorks (operator<<).

JSON*             g_assertions = nullptr;
bool              g_foreignAssertion = false;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc,
                      const wxString& aCond, const wxString& aMsg )
{
    if( g_assertions )
    {
        if( !aFile.EndsWith( wxS( "src/common/strconv.cpp" ) ) )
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
/// handler is installed (wxFAIL_MSG calls wxOnAssert only then).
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

// ---------------------------------------------------------------------------------------------
// Domain walks: whether the real evaluation is defined.

void CheckChannels( const COLOR4D& aColor )
{
    for( double x : { aColor.r, aColor.g, aColor.b, aColor.a } )
    {
        const double v = x * 255 + 0.5;

        if( !( v > -1.0 && v < 256.0 ) )
            Undefined( CHANNEL_CAST );
    }
}


void CheckLegacyMix( const COLOR4D& aLeft, const COLOR4D& aRight )
{
    for( double x : { aLeft.r, aRight.r, aLeft.g, aRight.g, aLeft.b, aRight.b } )
    {
        const double v = 255.0 * x;

        if( !( v > -1.0 && v < 4294967296.0 ) )
            Undefined( UNSIGNED_CAST );
    }
}


void CheckHsv( double aHue, double aSaturation )
{
    if( aSaturation <= 0.0 )
        return;

    double hh = aHue;

    if( hh >= 360.0 )
    {
        if( hh - 360.0 == hh )
            Undefined( HUE_LOOP );

        if( hh > HUE_LOOP_BOUND )
            Fail( std::string( "harness limit: " ) + HUE_LOOP );

        while( hh >= 360.0 )
            hh -= 360.0;
    }

    hh /= 60.0;

    if( !( hh > -2147483649.0 && hh < 2147483648.0 ) )
        Undefined( HUE_CAST );
}


void CheckNearest( int64_t aR, int64_t aG, int64_t aB )
{
    auto fits = []( int64_t v )
    {
        return v >= INT32_MIN && v <= INT32_MAX;
    };

    for( int i = 0; i < NBCOLORS; ++i )
    {
        const StructColors& c = colorRefs()[i];
        int64_t             sum = 0;
        bool                first = true;

        for( auto [target, channel] : { std::pair<int64_t, int64_t>{ aR, c.m_Red },
                                        { aG, c.m_Green },
                                        { aB, c.m_Blue } } )
        {
            const int64_t d = target - channel;

            if( !fits( d ) || !fits( d * d ) )
                Undefined( DISTANCE );

            sum = first ? d * d : sum + d * d;
            first = false;

            if( !fits( sum ) )
                Undefined( DISTANCE );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Operations.

JSON Run( const JSON& aInput )
{
    const std::string op = ReadText( aInput, "op" );

    auto other = [&]()
    {
        return ReadColor( aInput.at( "other" ) );
    };

    if( op == "color_refs" )
    {
        Keys( aInput, { "op" } );
        JSON entries = JSON::array();

        for( int i = 0; i < NBCOLORS; ++i )
        {
            const StructColors& c = colorRefs()[i];
            entries.push_back( JSON::array( { c.m_Blue, c.m_Green, c.m_Red,
                                              static_cast<int>( c.m_Numcolor ), c.m_ColorName,
                                              static_cast<int>( c.m_LightColor ) } ) );
        }

        return JSON{ { "entries", entries } };
    }
    else if( op == "statics" )
    {
        Keys( aInput, { "op" } );
        return JSON{ { "unspecified", ColorJSON( COLOR4D::UNSPECIFIED ) },
                     { "white", ColorJSON( COLOR4D::WHITE ) },
                     { "black", ColorJSON( COLOR4D::BLACK ) },
                     { "clear", ColorJSON( COLOR4D::CLEAR ) } };
    }
    else if( op == "from_eda_color" )
    {
        Keys( aInput, { "op", "value" } );
        // EDA_COLOR_T has no fixed underlying type: its values are those of a 21-bit field.
        const int64_t value = ReadInteger( aInput.at( "value" ), INT32_MIN, INT32_MAX, "value" );

        if( value < -( 1 << 20 ) || value > ( 1 << 20 ) - 1 )
            Undefined( "static_cast<EDA_COLOR_T>" );

        return JSON{ { "color", ColorJSON( COLOR4D( static_cast<EDA_COLOR_T>( value ) ) ) } };
    }
    else if( op == "from_wx_colour" )
    {
        Keys( aInput, { "op", "colour" } );
        const auto     c = ReadChannels( aInput.at( "colour" ), "colour" );
        const wxColour colour( c[0], c[1], c[2], c[3] );
        return JSON{ { "color", ColorJSON( COLOR4D( colour ) ) } };
    }
    else if( op == "from_wx_string" )
    {
        Keys( aInput, { "op", "text", "wx_colour" } );
        const wxString text = ReadUnits( aInput.at( "text" ), "text" );
        JSON           calls = JSON::array();
        COLOUR_SCOPE   scope( aInput.at( "wx_colour" ), calls );
        const COLOR4D  color( text );
        return JSON{ { "color", ColorJSON( color ) }, { "wx_calls", calls } };
    }
    else if( op == "set_from_wx_string" )
    {
        Keys( aInput, { "op", "color", "text", "wx_colour" } );
        COLOR4D        color = ReadColor( aInput.at( "color" ) );
        const wxString text = ReadUnits( aInput.at( "text" ), "text" );
        JSON           calls = JSON::array();
        COLOUR_SCOPE   scope( aInput.at( "wx_colour" ), calls );
        const bool     returned = color.SetFromWxString( text );
        return JSON{ { "color", ColorJSON( color ) }, { "returned", returned },
                     { "wx_calls", calls } };
    }
    else if( op == "set_from_hex_string" )
    {
        Keys( aInput, { "op", "color", "text" } );
        COLOR4D        color = ReadColor( aInput.at( "color" ) );
        const wxString text = ReadUnits( aInput.at( "text" ), "text" );
        const bool     returned = color.SetFromHexString( text );
        return JSON{ { "color", ColorJSON( color ) }, { "returned", returned } };
    }
    else if( op == "to_css_string" || op == "to_hex_string" || op == "to_colour" )
    {
        Keys( aInput, { "op", "color" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );

        if( op == "to_hex_string" )
            return JSON{ { "text", UnitsOf( color.ToHexString() ) } };

        CheckChannels( color );

        if( op == "to_css_string" )
            return JSON{ { "text", UnitsOf( color.ToCSSString() ) } };

        return JSON{ { "colour", ColourJSON( color.ToColour() ) } };
    }
    else if( op == "legacy_mix" )
    {
        Keys( aInput, { "op", "color", "other" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );
        const COLOR4D with = other();
        CheckLegacyMix( color, with );
        return JSON{ { "color", ColorJSON( color.LegacyMix( with ) ) } };
    }
    else if( op == "to_hsl" )
    {
        Keys( aInput, { "op", "color" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );
        double        h = 0.0, s = 0.0, l = 0.0;
        color.ToHSL( h, s, l );
        return JSON{ { "h", Bits( h ) }, { "s", Bits( s ) }, { "l", Bits( l ) } };
    }
    else if( op == "from_hsl" )
    {
        Keys( aInput, { "op", "color", "h", "s", "l" } );
        COLOR4D      color = ReadColor( aInput.at( "color" ) );
        const double h = DecodeBits( aInput.at( "h" ) );
        const double s = DecodeBits( aInput.at( "s" ) );
        const double l = DecodeBits( aInput.at( "l" ) );
        color.FromHSL( h, s, l );
        return JSON{ { "color", ColorJSON( color ) } };
    }
    else if( op == "to_hsv" )
    {
        Keys( aInput, { "op", "color", "always" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );
        const bool    always = ReadBool( aInput, "always" );
        double        h = 0.0, s = 0.0, v = 0.0;
        color.ToHSV( h, s, v, always );
        return JSON{ { "h", Bits( h ) }, { "s", Bits( s ) }, { "v", Bits( v ) } };
    }
    else if( op == "from_hsv" )
    {
        Keys( aInput, { "op", "color", "h", "s", "v" } );
        COLOR4D      color = ReadColor( aInput.at( "color" ) );
        const double h = DecodeBits( aInput.at( "h" ) );
        const double s = DecodeBits( aInput.at( "s" ) );
        const double v = DecodeBits( aInput.at( "v" ) );
        CheckHsv( h, s );
        color.FromHSV( h, s, v );
        return JSON{ { "color", ColorJSON( color ) } };
    }
    else if( op == "saturate" )
    {
        Keys( aInput, { "op", "color", "factor" } );
        COLOR4D      color = ReadColor( aInput.at( "color" ) );
        const double factor = DecodeBits( aInput.at( "factor" ) );

        if( !( color.r == color.g && color.r == color.b ) )
        {
            // Saturate calls FromHSV( h, aFactor, 1.0 ) with the hue of ToHSV( h, s, v, true ).
            double h = 0.0, s = 0.0, v = 0.0;
            color.ToHSV( h, s, v, true );
            CheckHsv( h, factor );
        }

        const bool self = &color.Saturate( factor ) == &color;
        return JSON{ { "color", ColorJSON( color ) }, { "self", self } };
    }
    else if( op == "desaturate" )
    {
        Keys( aInput, { "op", "color" } );
        COLOR4D    color = ReadColor( aInput.at( "color" ) );
        const bool self = &color.Desaturate() == &color;
        return JSON{ { "color", ColorJSON( color ) }, { "self", self } };
    }
    else if( op == "distance" || op == "relative_luminance" || op == "contrast_ratio" )
    {
        if( op == "relative_luminance" )
        {
            Keys( aInput, { "op", "color" } );
            return JSON{ { "value",
                           Bits( ReadColor( aInput.at( "color" ) ).RelativeLuminance() ) } };
        }

        Keys( aInput, { "op", "color", "other" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );
        const COLOR4D with = other();
        const double  value = op == "distance" ? color.Distance( with )
                                               : COLOR4D::ContrastRatio( color, with );
        return JSON{ { "value", Bits( value ) } };
    }
    else if( op == "find_nearest" )
    {
        Keys( aInput, { "op", "r", "g", "b" } );
        const int64_t r = ReadInteger( aInput.at( "r" ), INT32_MIN, INT32_MAX, "r" );
        const int64_t g = ReadInteger( aInput.at( "g" ), INT32_MIN, INT32_MAX, "g" );
        const int64_t b = ReadInteger( aInput.at( "b" ), INT32_MIN, INT32_MAX, "b" );
        CheckNearest( r, g, b );
        return JSON{ { "value", static_cast<int>( COLOR4D::FindNearestLegacyColor(
                                        static_cast<int>( r ), static_cast<int>( g ),
                                        static_cast<int>( b ) ) ) } };
    }
    else if( op == "from_css_rgba" )
    {
        Keys( aInput, { "op", "color", "r", "g", "b", "alpha" } );
        COLOR4D       color = ReadColor( aInput.at( "color" ) );
        const int64_t r = ReadInteger( aInput.at( "r" ), INT32_MIN, INT32_MAX, "r" );
        const int64_t g = ReadInteger( aInput.at( "g" ), INT32_MIN, INT32_MAX, "g" );
        const int64_t b = ReadInteger( aInput.at( "b" ), INT32_MIN, INT32_MAX, "b" );
        const double  alpha = DecodeBits( aInput.at( "alpha" ) );
        const bool    self = &color.FromCSSRGBA( static_cast<int>( r ), static_cast<int>( g ),
                                                 static_cast<int>( b ), alpha )
                          == &color;
        return JSON{ { "color", ColorJSON( color ) }, { "self", self } };
    }
    else if( op == "compare" || op == "equals" || op == "not_equals" || op == "less" )
    {
        Keys( aInput, { "op", "color", "other" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );
        const COLOR4D with = other();

        if( op == "compare" )
            return JSON{ { "value", color.Compare( with ) } };

        const bool value = op == "equals"       ? color == with
                           : op == "not_equals" ? color != with
                                                : color < with;
        return JSON{ { "value", value } };
    }
    else if( op == "insert" )
    {
        Keys( aInput, { "op", "color", "stream" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );
        const JSON&   spec = aInput.at( "stream" );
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

        if( !color.m_text )
            CheckChannels( color );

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

        JSON        assertions = JSON::array();
        const char* outcome = "returned";

        {
            ASSERTION_SCOPE scope( assertions );

            try
            {
                os << color;
            }
            catch( const std::ios_base::failure& )
            {
                outcome = "failure";
            }

            if( ASSERTION_SCOPE::Foreign() )
                throw std::runtime_error( "unexpected wx assertion site" );
        }

        return JSON{ { "bytes", HexBytes( sink ? sink->bytes : std::string() ) },
                     { "state", StateJSON( os.rdstate() ) },
                     { "width", static_cast<int64_t>( os.width() ) },
                     { "outcome", outcome },
                     { "setup_threw", setupThrew },
                     { "assertions", assertions } };
    }
    else if( op == "to_json" )
    {
        Keys( aInput, { "op", "color" } );
        const COLOR4D color = ReadColor( aInput.at( "color" ) );

        if( !color.m_text )
            CheckChannels( color );

        nlohmann::json json;
        KIGFX::to_json( json, color );

        if( !json.is_string() )
            throw std::runtime_error( "to_json did not produce a string" );

        return JSON{ { "bytes", HexBytes( json.get_ref<const std::string&>() ) } };
    }
    else if( op == "from_json" )
    {
        Keys( aInput, { "op", "color", "json", "wx_colour" } );
        COLOR4D     color = ReadColor( aInput.at( "color" ) );
        const JSON& json = aInput.at( "json" );
        JSON        calls = JSON::array();
        JSON        result;

        {
            COLOUR_SCOPE scope( aInput.at( "wx_colour" ), calls );

            try
            {
                KIGFX::from_json( json, color );
            }
            catch( const nlohmann::json::type_error& error )
            {
                result["type_error"] = JSON{ { "id", error.id }, { "what", error.what() } };
            }
        }

        result["color"] = ColorJSON( color );
        result["wx_calls"] = std::move( calls );
        return result;
    }

    Fail( "unknown operation" );
}
} // namespace


extern "C"
{
bool __real__ZN8wxColour10FromStringERK8wxString( wxColour* aSelf, const wxString& aText );

// wxColour::FromString, scripted while an operation is armed.
bool __wrap__ZN8wxColour10FromStringERK8wxString( wxColour* aSelf, const wxString& aText )
{
    if( !g_colour.armed )
        return __real__ZN8wxColour10FromStringERK8wxString( aSelf, aText );

    g_colour.calls->push_back( UnitsOf( aText ) );

    if( !g_colour.reply )
        return false;

    const auto& c = *g_colour.reply;
    aSelf->Set( c[0], c[1], c[2], c[3] );
    return true;
}
}


namespace oracle
{
void RegisterCommonGalP001( REGISTRY& aRegistry )
{
    aRegistry.Add( COMMON_GAL_UNIT, "common/gal/color4d.cpp", kimath_log::Logged<Run> );
}
} // namespace oracle
