// SPDX-License-Identifier: GPL-3.0-or-later
// The default-argument probe of unit include.application.pure.p003.
//
// gr_basic.h and hotkeys_basic.h declare functions defined in common/gr_basic.cpp and
// common/hotkeys_basic.cpp (other units) with default arguments that belong to these headers.
// This file compiles both pinned headers unchanged, except that the declarations carrying
// default arguments are renamed (their dependencies are included first, so only the headers'
// own declarations see the renaming macros), and defines recording bodies for the renamed
// functions only. A call that omits arguments then reports what the header supplied. No
// genuine GRSetColorPen, GRSetBrush, GRLine, KeyNameFromKeyCode or AddHotkeyName symbol is
// defined, and gr_basic.cpp and hotkeys_basic.cpp are not linked.
#include "include_pure_p003_probe.h"
#include "include_pure_p003_input.h"
#include <gal/color4d.h>
#include <math/box2.h>
#include <map>
#include <vector>
#include <wx/dc.h>
#include <wx/pen.h>
#include <wx/string.h>
#include <i18n_utility.h>

#define GRSetColorPen INCLUDE_PURE_P003_PROBE_GRSetColorPen
#define GRSetBrush INCLUDE_PURE_P003_PROBE_GRSetBrush
#define GRLine INCLUDE_PURE_P003_PROBE_GRLine
#include <gr_basic.h>
#undef GRSetColorPen
#undef GRSetBrush
#undef GRLine

#define KeyNameFromKeyCode INCLUDE_PURE_P003_PROBE_KeyNameFromKeyCode
#define AddHotkeyName INCLUDE_PURE_P003_PROBE_AddHotkeyName
#include <hotkeys_basic.h>
#undef KeyNameFromKeyCode
#undef AddHotkeyName

namespace
{
using namespace include_pure_p003_input;

/// The drawing contexts a request can name (never dereferenced).
char g_dcs[4];

struct PROBE_STATE
{
    JSON     calls = JSON::array();
    bool     foundReply = false;
    wxString reply;
};

PROBE_STATE* g_probe = nullptr;


JSON dcId( wxDC* aDC )
{
    if( !aDC )
        return nullptr;

    return reinterpret_cast<char*>( aDC ) - g_dcs;
}


JSON color( const KIGFX::COLOR4D& aColor )
{
    return JSON::array( { bits( aColor.r ), bits( aColor.g ), bits( aColor.b ), bits( aColor.a ) } );
}


JSON units( const wxString& aText )
{
    JSON out = JSON::array();

    for( wchar_t c : aText.ToStdWstring() )
        out.push_back( static_cast<long long>( c ) );

    return out;
}


void record( JSON aCall )
{
    if( g_probe )
        g_probe->calls.push_back( std::move( aCall ) );
}
} // namespace


void INCLUDE_PURE_P003_PROBE_GRSetColorPen( wxDC* DC, const COLOR4D& Color, int width,
                                            wxPenStyle stype )
{
    record( JSON::array( { "GRSetColorPen", dcId( DC ), color( Color ), width,
                           static_cast<int>( stype ) } ) );
}


void INCLUDE_PURE_P003_PROBE_GRSetBrush( wxDC* DC, const COLOR4D& Color, bool fill )
{
    record( JSON::array( { "GRSetBrush", dcId( DC ), color( Color ), fill } ) );
}


void INCLUDE_PURE_P003_PROBE_GRLine( wxDC* aDC, const VECTOR2I& aStart, const VECTOR2I& aEnd,
                                     int aWidth, const COLOR4D& aColor, wxPenStyle aStyle )
{
    record( JSON::array( { "GRLine", dcId( aDC ), JSON::array( { aStart.x, aStart.y } ),
                           JSON::array( { aEnd.x, aEnd.y } ), aWidth, color( aColor ),
                           static_cast<int>( aStyle ) } ) );
}


void INCLUDE_PURE_P003_PROBE_GRLine( wxDC* DC, int x1, int y1, int x2, int y2, int width,
                                     const COLOR4D& Color, wxPenStyle aStyle )
{
    record( JSON::array( { "GRLineXY", dcId( DC ), x1, y1, x2, y2, width, color( Color ),
                           static_cast<int>( aStyle ) } ) );
}


wxString INCLUDE_PURE_P003_PROBE_KeyNameFromKeyCode( int aKeycode, bool* aIsFound )
{
    record( JSON::array( { "KeyNameFromKeyCode", aKeycode,
                           aIsFound ? JSON( "pointer" ) : JSON() } ) );

    if( aIsFound )
        *aIsFound = g_probe ? g_probe->foundReply : false;

    return g_probe ? g_probe->reply : wxString();
}


wxString INCLUDE_PURE_P003_PROBE_AddHotkeyName( const wxString& aText, int aHotKey,
                                                HOTKEY_ACTION_TYPE aStyle )
{
    record( JSON::array( { "AddHotkeyName", units( aText ), aHotKey,
                           static_cast<int>( aStyle ) } ) );
    return g_probe ? g_probe->reply : wxString();
}


namespace
{
wxDC* readDC( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;

    return reinterpret_cast<wxDC*>( &g_dcs[readBounded( aValue, 0, 3 )] );
}


KIGFX::COLOR4D readColor( const JSON& aValue )
{
    const JSON& v = array( aValue );

    if( v.size() != 4 )
        refuse( "expected four components" );

    KIGFX::COLOR4D c;
    c.r = decodeBits( v[0] );
    c.g = decodeBits( v[1] );
    c.b = decodeBits( v[2] );
    c.a = decodeBits( v[3] );
    return c;
}


VECTOR2I readPoint( const JSON& aValue )
{
    const JSON& v = array( aValue );

    if( v.size() != 2 )
        refuse( "expected two components" );

    const int x = readInt( v[0] );
    const int y = readInt( v[1] );
    return VECTOR2I( x, y );
}


/// wxPenStyle's values are -128..127 (enumerators -1..116).
wxPenStyle readPenStyle( const JSON& aValue )
{
    const int style = readInt( aValue );

    if( style < -128 || style > 127 )
        refuse( UNDEFINED );

    return static_cast<wxPenStyle>( style );
}


/// HOTKEY_ACTION_TYPE's values are 0..1.
HOTKEY_ACTION_TYPE readActionType( const JSON& aValue )
{
    const int style = readInt( aValue );

    if( style < 0 || style > 1 )
        refuse( UNDEFINED );

    return static_cast<HOTKEY_ACTION_TYPE>( style );
}


wxString readText( const JSON& aValue )
{
    std::wstring text;

    for( const JSON& v : readList( aValue ) )
        text.push_back( static_cast<wchar_t>( readInt( v ) ) );

    return wxString( text.data(), text.size() );
}


/// The trailing arguments a call passes explicitly (at most aMax).
const JSON& readArgs( const JSON& aCall, size_t aMax )
{
    const JSON& args = array( field( aCall, "args" ) );

    if( args.size() > aMax )
        refuse( "too many arguments" );

    return args;
}
} // namespace


nlohmann::json IncludePureP003Defaults( const nlohmann::json& aInput )
{
    checkKeys( aInput, { "op", "calls" } );
    PROBE_STATE state;
    JSON        results = JSON::array();

    g_probe = &state;

    struct DETACH
    {
        ~DETACH() { g_probe = nullptr; }
    } detach;

    for( const JSON& raw : readList( aInput.at( "calls" ) ) )
    {
        const JSON&       call = object( raw );
        const std::string fn = readString( field( call, "fn" ) );

        if( fn == "GRSetColorPen" )
        {
            checkKeys( call, { "fn", "dc", "color", "args" } );
            wxDC*                dc = readDC( call.at( "dc" ) );
            const KIGFX::COLOR4D c = readColor( call.at( "color" ) );
            const JSON&          args = readArgs( call, 2 );

            if( args.size() == 0 )
                INCLUDE_PURE_P003_PROBE_GRSetColorPen( dc, c );
            else if( args.size() == 1 )
                INCLUDE_PURE_P003_PROBE_GRSetColorPen( dc, c, readInt( args[0] ) );
            else
            {
                // Decoded in argument order before the call (argument evaluation order is
                // unspecified, and each decoder may refuse).
                const int        width = readInt( args[0] );
                const wxPenStyle style = readPenStyle( args[1] );
                INCLUDE_PURE_P003_PROBE_GRSetColorPen( dc, c, width, style );
            }

            results.push_back( nullptr );
        }
        else if( fn == "GRSetBrush" )
        {
            checkKeys( call, { "fn", "dc", "color", "args" } );
            wxDC*                dc = readDC( call.at( "dc" ) );
            const KIGFX::COLOR4D c = readColor( call.at( "color" ) );
            const JSON&          args = readArgs( call, 1 );

            if( args.size() == 0 )
                INCLUDE_PURE_P003_PROBE_GRSetBrush( dc, c );
            else
                INCLUDE_PURE_P003_PROBE_GRSetBrush( dc, c, readBool( args[0] ) );

            results.push_back( nullptr );
        }
        else if( fn == "GRLine" )
        {
            checkKeys( call, { "fn", "dc", "start", "end", "width", "color", "args" } );
            wxDC*                dc = readDC( call.at( "dc" ) );
            const VECTOR2I       start = readPoint( call.at( "start" ) );
            const VECTOR2I       end = readPoint( call.at( "end" ) );
            const int            width = readInt( call.at( "width" ) );
            const KIGFX::COLOR4D c = readColor( call.at( "color" ) );
            const JSON&          args = readArgs( call, 1 );

            if( args.size() == 0 )
                INCLUDE_PURE_P003_PROBE_GRLine( dc, start, end, width, c );
            else
            {
                const wxPenStyle style = readPenStyle( args[0] );
                INCLUDE_PURE_P003_PROBE_GRLine( dc, start, end, width, c, style );
            }

            results.push_back( nullptr );
        }
        else if( fn == "GRLineXY" )
        {
            checkKeys( call, { "fn", "dc", "x1", "y1", "x2", "y2", "width", "color", "args" } );
            wxDC*                dc = readDC( call.at( "dc" ) );
            const int            x1 = readInt( call.at( "x1" ) );
            const int            y1 = readInt( call.at( "y1" ) );
            const int            x2 = readInt( call.at( "x2" ) );
            const int            y2 = readInt( call.at( "y2" ) );
            const int            width = readInt( call.at( "width" ) );
            const KIGFX::COLOR4D c = readColor( call.at( "color" ) );
            const JSON&          args = readArgs( call, 1 );

            if( args.size() == 0 )
                INCLUDE_PURE_P003_PROBE_GRLine( dc, x1, y1, x2, y2, width, c );
            else
            {
                const wxPenStyle style = readPenStyle( args[0] );
                INCLUDE_PURE_P003_PROBE_GRLine( dc, x1, y1, x2, y2, width, c, style );
            }

            results.push_back( nullptr );
        }
        else if( fn == "KeyNameFromKeyCode" )
        {
            checkKeys( call, { "fn", "code", "args", "found_reply", "reply" } );
            const int   code = readInt( call.at( "code" ) );
            const JSON& args = readArgs( call, 1 );
            state.foundReply = readBool( call.at( "found_reply" ) );
            state.reply = readText( call.at( "reply" ) );

            if( args.size() == 0 )
            {
                const wxString name = INCLUDE_PURE_P003_PROBE_KeyNameFromKeyCode( code );
                results.push_back( JSON{ { "name", units( name ) }, { "found", nullptr } } );
            }
            else if( args[0].is_null() )
            {
                const wxString name = INCLUDE_PURE_P003_PROBE_KeyNameFromKeyCode( code, nullptr );
                results.push_back( JSON{ { "name", units( name ) }, { "found", nullptr } } );
            }
            else
            {
                bool           found = readBool( args[0] );
                const wxString name = INCLUDE_PURE_P003_PROBE_KeyNameFromKeyCode( code, &found );
                results.push_back( JSON{ { "name", units( name ) }, { "found", found } } );
            }
        }
        else if( fn == "AddHotkeyName" )
        {
            checkKeys( call, { "fn", "text", "hotkey", "args", "reply" } );
            const wxString text = readText( call.at( "text" ) );
            const int      hotkey = readInt( call.at( "hotkey" ) );
            const JSON&    args = readArgs( call, 1 );
            state.reply = readText( call.at( "reply" ) );

            if( args.size() == 0 )
            {
                results.push_back( units( INCLUDE_PURE_P003_PROBE_AddHotkeyName( text, hotkey ) ) );
            }
            else
            {
                const HOTKEY_ACTION_TYPE style = readActionType( args[0] );
                results.push_back(
                        units( INCLUDE_PURE_P003_PROBE_AddHotkeyName( text, hotkey, style ) ) );
            }
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "results", results }, { "calls", state.calls } };
}
