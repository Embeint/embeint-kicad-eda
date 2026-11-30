// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned common/gal/color4d.cpp (unit common.gal.application.ui.p001): every out-of-line
// KIGFX::COLOR4D member, the static colours and colorRefs(). The bodies are the unchanged
// color4d.cpp the font-reference archive already compiles; this adapter only calls them.
//
// The unit's other sources are genuine too: gal_display_options.cpp of the
// gal-display-options-reference archive (the constructor and NotifyChanged), and bitmap_texture.cpp
// and cursors.cpp of the common-gal-reference archive (see "gal_display_options.cpp,
// bitmap_texture.cpp and cursors.cpp" below).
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
#include <gal/bitmap_texture.h>
#include <gal/color4d.h>
#include <gal/gal_display_options.h>
#include <json_common.h>
#include <wx/colour.h>
#include <wx/cursor.h>
#include <wx/debug.h>
#include <wx/image.h>
#include <wx/log.h>
#include <wx/string.h>
#include <algorithm>
#include <array>
#include <bit>
#include <cstdint>
#include <cstdio>
#include <iomanip>
#include <ios>
#include <locale>
#include <optional>
#include <ostream>
#include <sstream>
#include <stdexcept>
#include <streambuf>
#include <string>
#include <vector>

#ifdef ORACLE_COMMON_GAL_CURSORS
#include <gal/cursors.h>
#include "reference/common_gal_pgm_deferred.h"
#endif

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
        if( aMax < 0 || number > static_cast<uint64_t>( aMax )
            || ( aMin > 0 && number < static_cast<uint64_t>( aMin ) ) )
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


// The toolkit cursor of CURSOR_STORE's constructor: while a get_cursor request is armed, the
// --wrap fake of wxCursor( const wxImage& ) builds an empty wxCursor (no display is needed);
// unarmed calls reach wxWidgets.
bool g_cursorArmed = false;


class CURSOR_SCOPE
{
public:
    CURSOR_SCOPE() { g_cursorArmed = true; }
    ~CURSOR_SCOPE() { g_cursorArmed = false; }

    CURSOR_SCOPE( const CURSOR_SCOPE& ) = delete;
    CURSOR_SCOPE& operator=( const CURSOR_SCOPE& ) = delete;
};

// ---------------------------------------------------------------------------------------------
// gal_display_options.cpp, bitmap_texture.cpp and cursors.cpp.

using KIGFX::GAL_DISPLAY_OPTIONS;
using KIGFX::GAL_DISPLAY_OPTIONS_OBSERVER;

constexpr size_t  OBSERVER_COUNT = 8;
constexpr size_t  MAX_STEPS = 64;
constexpr int64_t MAX_IMAGE_PIXELS = int64_t( 1 ) << 22; // a wxImage the fixture allocates
constexpr int64_t MAX_DATA_PIXELS = 4096;                // pixels exchanged as bytes
constexpr size_t  DIGEST_ABOVE = 96;                     // longer byte strings are hashed

// RgbToRgba's std::vector( aPixelCount * 4 ) always fails from ALLOCATION_BOUND bytes (the user
// address space of x86-64 with 5-level paging, part of which this process maps). Up to
// RESOURCE_BOUND bytes it is taken to succeed; in between, whether it throws std::bad_alloc or
// the loop runs depends on the process's memory, so such a request is not attempted.
constexpr uint64_t ALLOCATION_BOUND = uint64_t( 1 ) << 56;
constexpr uint64_t RESOURCE_BOUND = uint64_t( 1 ) << 20;

const char* const REMOVE_WITHOUT_LIST = "OBSERVABLE_BASE::remove_observer without a list";
const char* const RGBA_ACCESS = "RgbToRgba access outside its buffers";
const char* const BOX_OVERFLOW = "wxImage::ResampleBox int overflow";
const char* const HOTSPOT_OVERFLOW = "wxImage::Scale hotspot int overflow";
const char* const BICUBIC_CAST = "wxImage resample unsigned char conversion";
constexpr size_t  MAX_RUNS = 64; // runs in a {"runs": [[length, byte], ...]} fill


JSON DisplayOptionsJSON( const GAL_DISPLAY_OPTIONS& aOptions )
{
    return JSON{ { "antialiasing_mode", static_cast<int>( aOptions.antialiasing_mode ) },
                 { "grid_style", static_cast<int>( aOptions.m_gridStyle ) },
                 { "grid_snapping", static_cast<int>( aOptions.m_gridSnapping ) },
                 { "grid_line_width", Bits( aOptions.m_gridLineWidth ) },
                 { "grid_min_spacing", Bits( aOptions.m_gridMinSpacing ) },
                 { "grid_show_major", aOptions.m_gridShowMajor },
                 { "axes_enabled", aOptions.m_axesEnabled },
                 { "cross_hair_mode", static_cast<int>( aOptions.m_crossHairMode ) },
                 { "force_display_cursor", aOptions.m_forceDisplayCursor },
                 { "scale_factor", Bits( aOptions.m_scaleFactor ) } };
}


/// The trace records wxLogTrace delivers while a notify_changed request runs.
class TRACE_LOG : public wxLog
{
public:
    explicit TRACE_LOG( JSON& aEvents ) : m_events( aEvents ) {}

protected:
    void DoLogRecord( wxLogLevel aLevel, const wxString& aMessage,
                      const wxLogRecordInfo& aInfo ) override
    {
        wxString mask;
        aInfo.GetStrValue( wxLOG_KEY_TRACE_MASK, &mask );

        if( aLevel != wxLOG_Trace )
            throw std::runtime_error( "unexpected log record" );

        m_events.push_back( JSON{ { "trace", JSON{ { "mask", mask.utf8_string() },
                                                   { "message", aMessage.utf8_string() } } } } );
    }

private:
    JSON& m_events;
};


/// Installs TRACE_LOG as the active target, with KICAD_GAL_DISPLAY_OPTIONS allowed or not.
class TRACE_SCOPE
{
public:
    TRACE_SCOPE( JSON& aEvents, bool aAllowed ) :
            m_log( aEvents ), m_old( wxLog::SetActiveTarget( &m_log ) ), m_allowed( aAllowed )
    {
        if( wxLog::IsAllowedTraceMask( wxS( "KICAD_GAL_DISPLAY_OPTIONS" ) ) )
            throw std::runtime_error( "trace mask already allowed" );

        if( m_allowed )
            wxLog::AddTraceMask( wxS( "KICAD_GAL_DISPLAY_OPTIONS" ) );
    }

    ~TRACE_SCOPE()
    {
        if( m_allowed )
            wxLog::RemoveTraceMask( wxS( "KICAD_GAL_DISPLAY_OPTIONS" ) );

        wxLog::SetActiveTarget( m_old );
    }

    TRACE_SCOPE( const TRACE_SCOPE& ) = delete;
    TRACE_SCOPE& operator=( const TRACE_SCOPE& ) = delete;

private:
    TRACE_LOG m_log;
    wxLog*    m_old;
    bool      m_allowed;
};


struct OBSERVER_THREW
{
    int id;
};


/// A recording observer: what it is called with, then its scripted action.
class RECORDING_OBSERVER : public GAL_DISPLAY_OPTIONS_OBSERVER
{
public:
    void OnGalDisplayOptionsChanged( const GAL_DISPLAY_OPTIONS& aOptions ) override
    {
        m_events->push_back( JSON{ { "observer", m_id },
                                   { "same", &aOptions == m_options },
                                   { "grid_line_width", Bits( aOptions.m_gridLineWidth ) } } );

        if( m_throws )
            throw OBSERVER_THREW{ m_id };

        if( m_unsubscribe )
            m_options->Unsubscribe( m_unsubscribe );
    }

    int                           m_id = 0;
    JSON*                         m_events = nullptr;
    GAL_DISPLAY_OPTIONS*          m_options = nullptr;
    bool                          m_throws = false;
    GAL_DISPLAY_OPTIONS_OBSERVER* m_unsubscribe = nullptr;
};


size_t ReadObserver( const JSON& aValue, const char* aName )
{
    return static_cast<size_t>( ReadInteger( aValue, 0, OBSERVER_COUNT - 1, aName ) );
}


JSON RunNotifyChanged( const JSON& aInput )
{
    Keys( aInput, { "op", "trace", "grid_line_width", "actions", "program" } );
    const bool   trace = ReadBool( aInput, "trace" );
    const double gridLineWidth = DecodeBits( aInput.at( "grid_line_width" ) );
    const JSON&  actions = aInput.at( "actions" );
    const JSON&  program = aInput.at( "program" );

    if( !actions.is_array() || actions.size() != OBSERVER_COUNT )
        Fail( "expected actions" );

    if( !program.is_array() || program.size() > MAX_STEPS )
        Fail( "expected program" );

    JSON                                              events = JSON::array();
    GAL_DISPLAY_OPTIONS                               options;
    std::array<RECORDING_OBSERVER, OBSERVER_COUNT> observers;

    options.m_gridLineWidth = gridLineWidth;

    for( size_t i = 0; i < OBSERVER_COUNT; ++i )
    {
        observers[i].m_id = static_cast<int>( i );
        observers[i].m_events = &events;
        observers[i].m_options = &options;
        const JSON& action = actions.at( i );

        if( action.is_string() && action.get<std::string>() == "none" )
            continue;
        else if( action.is_string() && action.get<std::string>() == "throw" )
            observers[i].m_throws = true;
        else if( action.is_object() && action.size() == 1 && action.contains( "unsubscribe" ) )
            observers[i].m_unsubscribe = &observers[ReadObserver( action.at( "unsubscribe" ),
                                                                  "unsubscribe" )];
        else
            Fail( "expected action" );
    }

    // Validate the program and refuse an undefined step before running anything. The
    // unmanaged list exists from the first subscription to the end of the next notification:
    // Notify's leave_iteration() releases a list only this observable references.
    bool hasList = false;

    for( const JSON& step : program )
    {
        if( !step.is_object() || step.size() != 1 )
            Fail( "expected step" );

        if( step.contains( "subscribe" ) )
        {
            ReadObserver( step.at( "subscribe" ), "subscribe" );
            hasList = true;
        }
        else if( step.contains( "subscribe_null" ) )
        {
            if( !step.at( "subscribe_null" ).is_boolean() || !step.at( "subscribe_null" ) )
                Fail( "expected step" );
            hasList = true;
        }
        else if( step.contains( "unsubscribe" ) )
        {
            ReadObserver( step.at( "unsubscribe" ), "unsubscribe" );

            if( !hasList )
                Undefined( REMOVE_WITHOUT_LIST );
        }
        else if( step.contains( "notify" ) )
        {
            if( !step.at( "notify" ).is_boolean() || !step.at( "notify" ) )
                Fail( "expected step" );
            hasList = false;
        }
        else
        {
            Fail( "expected step" );
        }
    }

    TRACE_SCOPE scope( events, trace );

    for( const JSON& step : program )
    {
        if( step.contains( "subscribe" ) )
        {
            options.SubscribeUnmanaged( &observers[ReadObserver( step.at( "subscribe" ), "subscribe" )] );
        }
        else if( step.contains( "subscribe_null" ) )
        {
            options.SubscribeUnmanaged( nullptr );
        }
        else if( step.contains( "unsubscribe" ) )
        {
            options.Unsubscribe( &observers[ReadObserver( step.at( "unsubscribe" ), "unsubscribe" )] );
        }
        else
        {
            JSON outcome = JSON{ { "notify", "returned" } };

            try
            {
                options.NotifyChanged();
            }
            catch( const OBSERVER_THREW& threw )
            {
                outcome = JSON{ { "notify", "threw" }, { "observer", threw.id } };
            }

            events.push_back( std::move( outcome ) );
        }
    }

    return JSON{ { "events", std::move( events ) }, { "options", DisplayOptionsJSON( options ) } };
}


// The recorded wxImage::Scale of FitImageToTexture.
struct SCALE_SCRIPT
{
    bool  armed = false;
    JSON* calls = nullptr;
};

SCALE_SCRIPT g_scale;


class SCALE_SCOPE
{
public:
    explicit SCALE_SCOPE( JSON& aCalls )
    {
        g_scale.calls = &aCalls;
        g_scale.armed = true;
    }

    ~SCALE_SCOPE()
    {
        g_scale.armed = false;
        g_scale.calls = nullptr;
    }

    SCALE_SCOPE( const SCALE_SCOPE& ) = delete;
    SCALE_SCOPE& operator=( const SCALE_SCOPE& ) = delete;
};


std::vector<uint8_t> ReadBytes( const JSON& aValue, size_t aMax, const char* aName )
{
    const std::string message = std::string( "expected bytes: " ) + aName;

    if( !aValue.is_string() )
        Fail( message );

    const std::string text = aValue.get<std::string>();

    if( text.size() % 2 || text.size() / 2 > aMax
        || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        Fail( message );

    std::vector<uint8_t> out;

    for( size_t i = 0; i < text.size(); i += 2 )
        out.push_back( static_cast<uint8_t>( std::stoul( text.substr( i, 2 ), nullptr, 16 ) ) );

    return out;
}


std::string HexOf( const std::vector<uint8_t>& aBytes )
{
    return HexBytes( std::string( aBytes.begin(), aBytes.end() ) );
}


uint64_t ReadU64( const JSON& aValue, const char* aName )
{
    if( !aValue.is_number_unsigned() && !( aValue.is_number_integer() && aValue.get<int64_t>() >= 0 ) )
        Fail( std::string( "integer out of range: " ) + aName );

    return aValue.get<uint64_t>();
}


/// A genuine image of the request's size (1 <= width * height <= aMaxPixels), black when
/// aClear is set.
wxImage ReadImageSize( const JSON& aInput, int64_t aMaxPixels, bool aClear )
{
    const int64_t width = ReadInteger( aInput.at( "width" ), 1, INT32_MAX, "width" );
    const int64_t height = ReadInteger( aInput.at( "height" ), 1, INT32_MAX, "height" );

    if( width * height > aMaxPixels )
        Fail( "harness limit: image pixels" );

    wxImage image( static_cast<int>( width ), static_cast<int>( height ), aClear );

    if( !image.IsOk() )
        throw std::runtime_error( "image allocation failed" );

    return image;
}


/// Byte aIndex of a seeded fill: the top byte of ((aIndex + 1) * 0x9e3779b97f4a7c15) ^ aSeed.
uint8_t Seeded( uint64_t aSeed, uint64_t aIndex )
{
    return static_cast<uint8_t>( ( ( aIndex + 1 ) * 0x9e3779b97f4a7c15ULL ^ aSeed ) >> 56 );
}


/// Fills aCount bytes from a fill ({"seed": n}, {"value": byte}, or {"runs": [[length, byte],
/// ...]}: at most MAX_RUNS runs of positive lengths that add up to aCount).
void ReadFill( const JSON& aValue, unsigned char* aOut, size_t aCount, const char* aName )
{
    const std::string message = std::string( "expected fill: " ) + aName;

    if( !aValue.is_object() || aValue.size() != 1 )
        Fail( message );

    if( aValue.contains( "seed" ) )
    {
        const JSON& seed = aValue.at( "seed" );

        if( !seed.is_number_unsigned() && !( seed.is_number_integer() && seed.get<int64_t>() >= 0 ) )
            Fail( std::string( "integer out of range: " ) + aName );

        const uint64_t value = seed.get<uint64_t>();

        for( size_t i = 0; i < aCount; ++i )
            aOut[i] = Seeded( value, i );
    }
    else if( aValue.contains( "value" ) )
    {
        const auto value = static_cast<unsigned char>( ReadInteger( aValue.at( "value" ), 0, 255,
                                                                    aName ) );
        std::fill( aOut, aOut + aCount, value );
    }
    else if( aValue.contains( "runs" ) )
    {
        const JSON& runs = aValue.at( "runs" );

        if( !runs.is_array() || runs.empty() || runs.size() > MAX_RUNS )
            Fail( message );

        size_t filled = 0;

        for( const JSON& run : runs )
        {
            if( !run.is_array() || run.size() != 2 )
                Fail( message );

            const auto length = static_cast<size_t>(
                    ReadInteger( run.at( 0 ), 1, static_cast<int64_t>( aCount ), aName ) );
            const auto value =
                    static_cast<unsigned char>( ReadInteger( run.at( 1 ), 0, 255, aName ) );

            if( length > aCount - filled )
                Fail( message );

            std::fill( aOut + filled, aOut + filled + length, value );
            filled += length;
        }

        if( filled != aCount )
            Fail( message );
    }
    else
    {
        Fail( message );
    }
}


// wxWidgets 3.2.4's ResampleBicubic arithmetic (src/common/image.cpp: spline_cube,
// spline_weight, BicubicPrecalc, DoCalc, ResampleBicubicPrecalc and the sums of
// ResampleBicubic), in its expression order, for the Scale wrapper's preflight. Only the
// unsigned char conversions are checked here; the scaled image itself comes from wxWidgets.

double BicubicCube( double aValue )
{
    return aValue <= 0.0 ? 0.0 : aValue * aValue * aValue;
}


double BicubicWeight( double aValue )
{
    return ( BicubicCube( aValue + 2 ) - 4 * BicubicCube( aValue + 1 ) + 6 * BicubicCube( aValue )
             - 4 * BicubicCube( aValue - 1 ) ) / 6;
}


struct BICUBIC_PRECALC
{
    double weight[4];
    int    offset[4];
};


void BicubicCalc( BICUBIC_PRECALC& aPrecalc, double aSrcPixD, int aOldDim )
{
    const double dd = aSrcPixD - static_cast<int>( aSrcPixD );

    for( int k = -1; k <= 2; k++ )
    {
        aPrecalc.offset[k + 1] = aSrcPixD + k < 0.0
                                         ? 0
                                         : aSrcPixD + k >= aOldDim
                                                   ? aOldDim - 1
                                                   : static_cast<int>( aSrcPixD + k );

        aPrecalc.weight[k + 1] = BicubicWeight( k - dd );
    }
}


std::vector<BICUBIC_PRECALC> BicubicPrecalcs( int aOldDim, int aNewDim )
{
    std::vector<BICUBIC_PRECALC> precalcs( static_cast<size_t>( aNewDim ) );

    if( aNewDim > 1 )
    {
        const double scale_factor = static_cast<double>( aOldDim - 1 ) / ( aNewDim - 1 );

        for( int dstd = 0; dstd < aNewDim; dstd++ )
            BicubicCalc( precalcs[dstd], static_cast<double>( dstd ) * scale_factor, aOldDim );
    }
    else
    {
        BicubicCalc( precalcs[0], static_cast<double>( aOldDim - 1 ) / 2.0, aOldDim );
    }

    return precalcs;
}


/// Whether converting aValue to unsigned char is defined: finite and truncating into 0..255.
bool UcharDefined( double aValue )
{
    return aValue > -1.0 && aValue < 256.0;
}


/// Whether every unsigned char conversion of ResampleBicubic( aWidth, aHeight ) on aImage (a
/// valid image, positive sizes) is defined. On FitImageToTexture's path this always holds (see
/// port/findings/common-gal-p001-remaining-sources-port.md), so the check is defensive.
bool BicubicConversionsDefined( const wxImage& aImage, int aWidth, int aHeight )
{
    const int                          oldWidth = aImage.GetWidth();
    const unsigned char*               src_data = aImage.GetData();
    const unsigned char*               src_alpha = aImage.HasAlpha() ? aImage.GetAlpha() : nullptr;
    const std::vector<BICUBIC_PRECALC> vPrecalcs = BicubicPrecalcs( aImage.GetHeight(), aHeight );
    const std::vector<BICUBIC_PRECALC> hPrecalcs = BicubicPrecalcs( oldWidth, aWidth );

    for( const BICUBIC_PRECALC& vPrecalc : vPrecalcs )
    {
        for( const BICUBIC_PRECALC& hPrecalc : hPrecalcs )
        {
            double sum_r = 0, sum_g = 0, sum_b = 0, sum_a = 0;

            for( int k = -1; k <= 2; k++ )
            {
                const int y_offset = vPrecalc.offset[k + 1];

                for( int i = -1; i <= 2; i++ )
                {
                    const int    x_offset = hPrecalc.offset[i + 1];
                    const int    src_pixel_index = y_offset * oldWidth + x_offset;
                    const double pixel_weight = vPrecalc.weight[k + 1] * hPrecalc.weight[i + 1];

                    if( src_alpha )
                    {
                        const unsigned char a = src_alpha[src_pixel_index];
                        sum_r += src_data[src_pixel_index * 3 + 0] * pixel_weight * a;
                        sum_g += src_data[src_pixel_index * 3 + 1] * pixel_weight * a;
                        sum_b += src_data[src_pixel_index * 3 + 2] * pixel_weight * a;
                        sum_a += a * pixel_weight;
                    }
                    else
                    {
                        sum_r += src_data[src_pixel_index * 3 + 0] * pixel_weight;
                        sum_g += src_data[src_pixel_index * 3 + 1] * pixel_weight;
                        sum_b += src_data[src_pixel_index * 3 + 2] * pixel_weight;
                    }
                }
            }

            if( src_alpha )
            {
                if( sum_a != 0
                    && !( UcharDefined( sum_r / sum_a + 0.5 ) && UcharDefined( sum_g / sum_a + 0.5 )
                          && UcharDefined( sum_b / sum_a + 0.5 ) ) )
                {
                    return false;
                }

                if( !UcharDefined( sum_a ) )
                    return false;
            }
            else if( !( UcharDefined( sum_r + 0.5 ) && UcharDefined( sum_g + 0.5 )
                        && UcharDefined( sum_b + 0.5 ) ) )
            {
                return false;
            }
        }
    }

    return true;
}


/// Bytes as hex up to DIGEST_ABOVE of them, else "fnv1a64:" and their 64-bit FNV-1a hash.
std::string Digest( const unsigned char* aBytes, size_t aCount )
{
    if( aCount <= DIGEST_ABOVE )
        return HexBytes( std::string( aBytes, aBytes + aCount ) );

    uint64_t hash = 0xcbf29ce484222325ULL;

    for( size_t i = 0; i < aCount; ++i )
        hash = ( hash ^ aBytes[i] ) * 0x00000100000001b3ULL;

    char text[17];
    std::snprintf( text, sizeof( text ), "%016llx", static_cast<unsigned long long>( hash ) );
    return std::string( "fnv1a64:" ) + text;
}


/// The image FitImageToTexture returned when it is not the input: size, bytes, mask, hot spots.
JSON ImageJSON( const wxImage& aImage )
{
    if( !aImage.IsOk() )
        return JSON{ { "ok", false } };

    const size_t pixels = static_cast<size_t>( aImage.GetWidth() ) * aImage.GetHeight();
    JSON         mask = nullptr;
    JSON         hotspot = JSON::array();

    if( aImage.HasMask() )
        mask = JSON::array( { aImage.GetMaskRed(), aImage.GetMaskGreen(), aImage.GetMaskBlue() } );

    for( const wxString& name : { wxString( wxIMAGE_OPTION_CUR_HOTSPOT_X ),
                                  wxString( wxIMAGE_OPTION_CUR_HOTSPOT_Y ) } )
    {
        if( aImage.HasOption( name ) )
            hotspot.push_back( aImage.GetOptionInt( name ) );
        else
            hotspot.push_back( nullptr );
    }

    return JSON{ { "ok", true },
                 { "width", aImage.GetWidth() },
                 { "height", aImage.GetHeight() },
                 { "data", Digest( aImage.GetData(), 3 * pixels ) },
                 { "alpha", aImage.HasAlpha() ? JSON( Digest( aImage.GetAlpha(), pixels ) )
                                              : JSON( nullptr ) },
                 { "mask", std::move( mask ) },
                 { "hotspot", std::move( hotspot ) } };
}


/// The request's fit_image_to_texture image: black, or with its "pixels".
wxImage ReadFitImage( const JSON& aInput, int& aMax )
{
    const bool withPixels = aInput.contains( "pixels" );

    if( withPixels )
        Keys( aInput, { "op", "width", "height", "max", "pixels" } );
    else
        Keys( aInput, { "op", "width", "height", "max" } );

    wxImage image = ReadImageSize( aInput, MAX_IMAGE_PIXELS, true );
    aMax = static_cast<int>( ReadInteger( aInput.at( "max" ), INT32_MIN, INT32_MAX, "max" ) );

    if( !withPixels )
        return image;

    const JSON&  spec = aInput.at( "pixels" );
    const size_t pixels = static_cast<size_t>( image.GetWidth() ) * image.GetHeight();
    Keys( spec, { "data", "alpha", "mask", "hotspot" } );
    ReadFill( spec.at( "data" ), image.GetData(), 3 * pixels, "data" );

    if( !spec.at( "alpha" ).is_null() )
    {
        // A temporary buffer first, so that a malformed fill leaves no alpha behind.
        std::vector<unsigned char> alpha( pixels );
        ReadFill( spec.at( "alpha" ), alpha.data(), pixels, "alpha" );
        image.SetAlpha();
        std::copy( alpha.begin(), alpha.end(), image.GetAlpha() );
    }

    const JSON& mask = spec.at( "mask" );

    if( !mask.is_null() )
    {
        if( !mask.is_array() || mask.size() != 3 )
            Fail( "expected mask" );

        image.SetMaskColour( static_cast<unsigned char>( ReadInteger( mask.at( 0 ), 0, 255, "mask" ) ),
                             static_cast<unsigned char>( ReadInteger( mask.at( 1 ), 0, 255, "mask" ) ),
                             static_cast<unsigned char>( ReadInteger( mask.at( 2 ), 0, 255, "mask" ) ) );
    }

    const JSON& hotspot = spec.at( "hotspot" );

    if( !hotspot.is_null() )
    {
        if( !hotspot.is_array() || hotspot.size() != 2 )
            Fail( "expected hotspot" );

        const wxString names[] = { wxIMAGE_OPTION_CUR_HOTSPOT_X, wxIMAGE_OPTION_CUR_HOTSPOT_Y };

        for( size_t k = 0; k < 2; ++k )
        {
            if( !hotspot.at( k ).is_null() )
            {
                image.SetOption( names[k], static_cast<int>( ReadInteger( hotspot.at( k ), INT32_MIN,
                                                                          INT32_MAX, "hotspot" ) ) );
            }
        }
    }

    return image;
}


JSON RunRest( const std::string& op, const JSON& aInput )
{
    if( op == "display_options_new" )
    {
        Keys( aInput, { "op" } );
        GAL_DISPLAY_OPTIONS options;
        return JSON{ { "options", DisplayOptionsJSON( options ) } };
    }
    else if( op == "notify_changed" )
    {
        return RunNotifyChanged( aInput );
    }
    else if( op == "fit_image_to_texture" )
    {
        int           max = 0;
        const wxImage image = ReadFitImage( aInput, max );
        JSON          calls = JSON::array();
        wxImage       fitted;

        {
            SCALE_SCOPE scope( calls );
            fitted = KIGFX::FitImageToTexture( image, max );
        }

        if( fitted.IsSameAs( image ) )
            return JSON{ { "image", "input" }, { "scale_calls", std::move( calls ) } };

        return JSON{ { "image", "scaled" },
                     { "scale_calls", std::move( calls ) },
                     { "result", ImageJSON( fitted ) } };
    }
    else if( op == "rgb_to_rgba" )
    {
        Keys( aInput, { "op", "rgb", "alpha", "count" } );
        const std::vector<uint8_t> rgb = ReadBytes( aInput.at( "rgb" ), 3 * MAX_DATA_PIXELS, "rgb" );
        std::optional<std::vector<uint8_t>> alpha;

        if( !aInput.at( "alpha" ).is_null() )
            alpha = ReadBytes( aInput.at( "alpha" ), MAX_DATA_PIXELS, "alpha" );

        const uint64_t count = ReadU64( aInput.at( "count" ), "count" );

        // The pointer the body receives: an absent alpha is nullptr, and so is an empty one (an
        // empty std::vector that never allocated has a null data() in libstdc++). The body
        // reads only a non-null aAlpha.
        const uint8_t* alphaData = alpha ? alpha->data() : nullptr;

        // std::vector( count * 4 ) throws first when the wrapped size is above max_size() or
        // from ALLOCATION_BOUND bytes; otherwise every access the loop makes must be in bounds.
        // A loop that would not be is undefined once an allocation of at most RESOURCE_BOUND
        // bytes succeeds; a larger one is not attempted.
        const uint64_t size = count * 4;
        const bool     throwsFirst = size > static_cast<uint64_t>( PTRDIFF_MAX )
                                 || size >= ALLOCATION_BOUND;
        const bool     fits = count <= UINT64_MAX / 4 && count <= rgb.size() / 3
                          && ( !alphaData || count <= alpha->size() );

        if( !throwsFirst && !fits )
        {
            if( size > RESOURCE_BOUND )
                Fail( "harness limit: RgbToRgba allocation" );

            Undefined( RGBA_ACCESS );
        }

        try
        {
            const std::vector<uint8_t> rgba = KIGFX::RgbToRgba( rgb.data(), alphaData, count );
            return JSON{ { "rgba", HexOf( rgba ) } };
        }
        catch( const std::length_error& error )
        {
            return JSON{ { "length_error", error.what() } };
        }
        catch( const std::bad_alloc& )
        {
            return JSON{ { "bad_alloc", true } };
        }
    }
    else if( op == "image_to_rgba" )
    {
        Keys( aInput, { "op", "width", "height", "data", "alpha", "mask" } );
        wxImage                    image = ReadImageSize( aInput, MAX_DATA_PIXELS, false );
        const size_t               pixels = static_cast<size_t>( image.GetWidth() ) * image.GetHeight();
        const std::vector<uint8_t> data = ReadBytes( aInput.at( "data" ), 3 * MAX_DATA_PIXELS, "data" );

        if( data.size() != 3 * pixels )
            Fail( "expected bytes: data" );

        std::copy( data.begin(), data.end(), image.GetData() );

        if( !aInput.at( "alpha" ).is_null() )
        {
            const std::vector<uint8_t> alpha = ReadBytes( aInput.at( "alpha" ), MAX_DATA_PIXELS,
                                                          "alpha" );

            if( alpha.size() != pixels )
                Fail( "expected bytes: alpha" );

            image.SetAlpha();
            std::copy( alpha.begin(), alpha.end(), image.GetAlpha() );
        }

        if( !aInput.at( "mask" ).is_null() )
        {
            const JSON& mask = aInput.at( "mask" );

            if( !mask.is_array() || mask.size() != 3 )
                Fail( "expected mask" );

            image.SetMaskColour( static_cast<unsigned char>( ReadInteger( mask.at( 0 ), 0, 255, "mask" ) ),
                                 static_cast<unsigned char>( ReadInteger( mask.at( 1 ), 0, 255, "mask" ) ),
                                 static_cast<unsigned char>( ReadInteger( mask.at( 2 ), 0, 255, "mask" ) ) );
        }

        return JSON{ { "rgba", HexOf( KIGFX::ImageToRgba( image ) ) } };
    }
    else if( op == "get_stock_cursor" || op == "get_cursor" )
    {
#ifdef ORACLE_COMMON_GAL_CURSORS
        if( op == "get_stock_cursor" )
        {
            Keys( aInput, { "op", "cursor" } );
            const auto cursor = static_cast<KICURSOR>( ReadInteger( aInput.at( "cursor" ), INT32_MIN,
                                                                    INT32_MAX, "cursor" ) );
            return JSON{ { "value", static_cast<int>( CURSOR_STORE::GetStockCursor( cursor ) ) } };
        }

        Keys( aInput, { "op", "cursor", "hidpi" } );
        const auto cursor = static_cast<KICURSOR>( ReadInteger( aInput.at( "cursor" ), INT32_MIN,
                                                                INT32_MAX, "cursor" ) );
        const JSON& hidpi = aInput.at( "hidpi" );

        if( !hidpi.is_null() && !hidpi.is_boolean() )
            Fail( "expected boolean: hidpi" );

        // The first call constructs GetCursor's static store (genuine XPM images; the toolkit
        // cursor is the --wrap fake), then Pgm() is the deferral boundary.
        try
        {
            CURSOR_SCOPE scope;

            if( hidpi.is_null() )
                CURSOR_STORE::GetCursor( cursor );
            else
                CURSOR_STORE::GetCursor( cursor, hidpi.get<bool>() );
        }
        catch( const COMMON_GAL_PGM_DEFERRED& )
        {
            return JSON{ { "deferred", "Pgm" } };
        }

        throw std::runtime_error( "GetCursor returned past Pgm()" );
#else
        Fail( "harness limit: cursors.cpp needs the wxgtk ui adapter" );
#endif
    }

    Fail( "unknown operation" );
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

    return RunRest( op, aInput );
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

wxImage __real__ZNK7wxImage5ScaleEii20wxImageResizeQuality( const wxImage* aSelf, int aWidth,
                                                              int aHeight,
                                                              wxImageResizeQuality aQuality );

// wxImage::Scale, which FitImageToTexture calls: while a fit_image_to_texture request is armed,
// the recorder records its arguments and forwards to wxWidgets, after refusing what wxWidgets
// 3.2's Scale would evaluate with undefined behaviour: an int overflow in ResampleBoxPrecalc or
// in the hot-spot product, or an out-of-range unsigned char conversion in ResampleBicubic (a
// preflight of its exact sums, which never fires on FitImageToTexture's path). The returned
// image is always wxWidgets' own.
wxImage __wrap__ZNK7wxImage5ScaleEii20wxImageResizeQuality( const wxImage* aSelf, int aWidth,
                                                              int aHeight,
                                                              wxImageResizeQuality aQuality )
{
    if( !g_scale.armed )
        return __real__ZNK7wxImage5ScaleEii20wxImageResizeQuality( aSelf, aWidth, aHeight, aQuality );

    g_scale.calls->push_back( JSON::array( { aWidth, aHeight, static_cast<int>( aQuality ) } ) );

    const bool    valid = aSelf->IsOk() && aWidth > 0 && aHeight > 0;
    const int64_t oldWidth = valid ? aSelf->GetWidth() : 0;
    const int64_t oldHeight = valid ? aSelf->GetHeight() : 0;

    if( valid && ( oldWidth != aWidth || oldHeight != aHeight ) )
    {
        if( aQuality != wxIMAGE_QUALITY_HIGH )
            throw std::runtime_error( "unexpected wxImage::Scale quality" );

        if( aWidth < oldWidth && aHeight < oldHeight )
        {
            // ResampleBoxPrecalc's int v reaches oldDim * newDim.
            if( oldHeight * aHeight > INT32_MAX || oldWidth * aWidth > INT32_MAX )
                Undefined( BOX_OVERFLOW );
        }
        else if( !BicubicConversionsDefined( *aSelf, aWidth, aHeight ) )
        {
            Undefined( BICUBIC_CAST );
        }

        const wxString names[] = { wxIMAGE_OPTION_CUR_HOTSPOT_X, wxIMAGE_OPTION_CUR_HOTSPOT_Y };
        const int64_t  sizes[] = { aWidth, aHeight };

        for( size_t k = 0; k < 2; ++k )
        {
            if( aSelf->HasOption( names[k] ) )
            {
                const int64_t product = int64_t( aSelf->GetOptionInt( names[k] ) ) * sizes[k];

                if( product > INT32_MAX || product < INT32_MIN )
                    Undefined( HOTSPOT_OVERFLOW );
            }
        }
    }

    return __real__ZNK7wxImage5ScaleEii20wxImageResizeQuality( aSelf, aWidth, aHeight, aQuality );
}

void __real__ZN8wxCursorC1ERK7wxImage( wxCursor* aSelf, const wxImage& aImage );

// wxCursor( const wxImage& ), which CURSOR_STORE's constructor calls.
void __wrap__ZN8wxCursorC1ERK7wxImage( wxCursor* aSelf, const wxImage& aImage )
{
    if( !g_cursorArmed )
    {
        __real__ZN8wxCursorC1ERK7wxImage( aSelf, aImage );
        return;
    }

    new( aSelf ) wxCursor();
}
}


namespace oracle
{
void RegisterCommonGalP001( REGISTRY& aRegistry )
{
    aRegistry.Add( COMMON_GAL_UNIT,
                   "common/gal/color4d.cpp, gal_display_options.cpp, bitmap_texture.cpp, cursors.cpp",
                   kimath_log::Logged<Run> );
}
} // namespace oracle
