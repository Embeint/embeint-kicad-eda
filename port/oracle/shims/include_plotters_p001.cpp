// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.plotters.application.ui.p001: the inline bodies of the pinned
// include/plotters/plotter.h, plotter_dxf.h, plotter_gerber.h and plotter_png.h.
//
// PLOTTER and the three format plotters keep every out-of-line member, their constructors and
// their vtables' key functions in common/plotters/*.cpp, whose closures (fonts, shapes, GAL,
// Cairo drawing) the oracle does not link. This translation unit therefore compiles the four
// unchanged pinned headers with the class names PLOTTER, DXF_PLOTTER, GERBER_PLOTTER and
// PNG_PLOTTER renamed (ORACLE_P001_*), so no definition here is a genuine plotter symbol, and
// defines the renamed classes' out-of-line members as stand-ins: the constructors and SetUnits
// leave the members to the fixture (they stand in for the deferred constructors). The thirteen
// out-of-line overrides a scripted call can reach (the format plotters' PenTo, SetDash,
// SetColor, SetCurrentLineWidth and the Gerber layer polarity, coordinate format and block
// members) are deferral boundaries: the genuine header body that dispatched to one ran, the
// member's own body is not linked, so the stand-in records the member and its arguments and the
// program ends there ("deferred" in the reply; Rust returns its typed Unported deferral for the
// same member). Every other stand-in fails closed with "unreachable: <member>"; no request
// reaches one. The header inline bodies compiled here are the pinned text.
//
// Each request's fixture is a subclass that sets the protected base and format members from the
// request (PNG_PLOTTER's private members are set by its stand-in constructor from the pending
// request state, read through the header's public accessors, and the members no accessor reads
// through the addresses that constructor records). The `base` fixture overrides only the pure
// virtual functions; its PenTo records each call, and the others are a limit of this harness
// (no KiCad body exists for them): a call reaching one is refused as "call not available". A
// call that is no member of the fixture's static type is refused as "call not a member". Each scripted call goes through
// PLOTTER& (virtual members dispatch to the format plotter's inline overrides) or, for a format
// plotter's own members, its static type. PAGE_INFO values are genuine: the protected constructor
// and the default constructor of the base's member come from the unchanged pinned
// common/page_info.cpp (page-info-reference archive, with common/eda_units.cpp for Mm2mils).
//
// FOOTPRINT, RENDER_SETTINGS, PROJECT and the void* auxiliary data are never dereferenced:
// handles 0 to 3 of each kind are the distinct addresses of bytes owned by the request, converted
// with reinterpret_cast. A call through a null PLOTTER*, and GetPlotterArcLowDef/HighDef where
// m_IUsPerDecimil * 8 (or * 2) truncated is no int, are undefined and refused with "undefined
// plotter operation". rust/kicad-plotters-shim mirrors this file's validation order and
// messages.
#include "registry.h"

#define PLOTTER ORACLE_P001_PLOTTER
#define DXF_PLOTTER ORACLE_P001_DXF_PLOTTER
#define GERBER_PLOTTER ORACLE_P001_GERBER_PLOTTER
#define PNG_PLOTTER ORACLE_P001_PNG_PLOTTER
#include <plotters/plotter.h>
#include <plotters/plotter_dxf.h>
#include <plotters/plotter_gerber.h>
#include <plotters/plotter_png.h>

#include <page_info.h>
#include <wx/debug.h>
#include <wx/string.h>
#include <bit>
#include <climits>
#include <cstddef>
#include <cstdint>
#include <initializer_list>
#include <iomanip>
#include <locale>
#include <memory>
#include <optional>
#include <set>
#include <sstream>
#include <stdexcept>
#include <string>
#include <tuple>
#include <vector>

#if !wxUSE_UNICODE_WCHAR
#error "texts are modelled on the wchar_t wxString build"
#endif

static_assert( sizeof( wchar_t ) == 4 && WCHAR_MIN < 0, "texts are signed 32-bit wchar_t units" );
static_assert( wxPAPER_NONE == 0 && wxPAPER_A1 >= 64 && wxPAPER_A1 <= 127,
               "wxPaperSize holds exactly the values 0 to 127" );
static_assert( CHAR_MIN == -128 && CHAR_MAX == 127, "m_penState is a signed char" );

namespace
{
[[noreturn]] void Unreachable( const char* aMember )
{
    throw std::logic_error( std::string( "unreachable: " ) + aMember );
}

/// What the PNG stand-in constructor assigns to the private members.
struct PNG_PENDING
{
    int     dpi = 0;
    int     width = 0;
    int     height = 0;
    bool    antialias = false;
    COLOR4D background;
    COLOR4D current;
};

PNG_PENDING g_pngPending;

/// The PNG_PLOTTER private members no header accessor reads, recorded by the stand-in
/// constructor of the one PNG fixture alive during a request.
struct PNG_PRIVATE
{
    cairo_surface_t* const* surface = nullptr;
    cairo_t* const*         context = nullptr;
    const COLOR4D*          currentColor = nullptr;
};

PNG_PRIVATE g_pngPrivate;

/// The deferred callees the DXF constructor body reaches, in order.
std::vector<std::string> g_dxfCalls;

/// A scripted call reached an out-of-line member this unit defers: the header body that
/// dispatched to it is genuine, the member's own body is not linked. RunCalls ends the program
/// there and reports the member and the arguments it received.
struct DEFERRED_CALL
{
    std::string  callee;
    oracle::JSON args;
    const void*  data = nullptr; ///< The void* aData argument, named by the request's handle pool.
    bool         hasData = false;
};

oracle::JSON ColorJSON( const COLOR4D& aColor );

[[noreturn]] void Deferred( const char* aCallee, oracle::JSON aArgs )
{
    throw DEFERRED_CALL{ aCallee, std::move( aArgs ) };
}

[[noreturn]] void Deferred( const char* aCallee, oracle::JSON aArgs, const void* aData )
{
    throw DEFERRED_CALL{ aCallee, std::move( aArgs ), aData, true };
}

oracle::JSON PenArgs( const VECTOR2I& aPos, char aPlume )
{
    return oracle::JSON::array( { aPos.x, aPos.y, static_cast<int>( aPlume ) } );
}
} // namespace

// ---------------------------------------------------------------------------------------------
// Stand-ins for the renamed classes' out-of-line members.

PLOTTER::PLOTTER( const PROJECT* aProject ) :
        m_project( aProject )
{
    g_dxfCalls.push_back( "PLOTTER::PLOTTER" );
}

PLOTTER::~PLOTTER() = default;

bool PLOTTER::OpenFile( const wxString& ) { Unreachable( "PLOTTER::OpenFile" ); }
void PLOTTER::Arc( const VECTOR2D&, const VECTOR2D&, const VECTOR2D&, FILL_T, int )
{
    Unreachable( "PLOTTER::Arc" );
}
void PLOTTER::Arc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, FILL_T, int )
{
    Unreachable( "PLOTTER::Arc" );
}
void PLOTTER::BezierCurve( const VECTOR2I&, const VECTOR2I&, const VECTOR2I&, const VECTOR2I&,
                           int, int )
{
    Unreachable( "PLOTTER::BezierCurve" );
}
void PLOTTER::PlotPoly( const SHAPE_LINE_CHAIN&, FILL_T, int, void* )
{
    Unreachable( "PLOTTER::PlotPoly" );
}
void PLOTTER::PlotImage( const wxImage&, const VECTOR2I&, double, double )
{
    Unreachable( "PLOTTER::PlotImage" );
}
void PLOTTER::ThickSegment( const VECTOR2I&, const VECTOR2I&, int, void* )
{
    Unreachable( "PLOTTER::ThickSegment" );
}
void PLOTTER::ThickArc( const EDA_SHAPE&, void*, int ) { Unreachable( "PLOTTER::ThickArc" ); }
void PLOTTER::ThickArc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, int, void* )
{
    Unreachable( "PLOTTER::ThickArc" );
}
void PLOTTER::ThickRect( const VECTOR2I&, const VECTOR2I&, int, void* )
{
    Unreachable( "PLOTTER::ThickRect" );
}
void PLOTTER::ThickCircle( const VECTOR2I&, int, int, void* )
{
    Unreachable( "PLOTTER::ThickCircle" );
}
void PLOTTER::FilledCircle( const VECTOR2I&, int, void* ) { Unreachable( "PLOTTER::FilledCircle" ); }
void PLOTTER::ThickOval( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, int, void* )
{
    Unreachable( "PLOTTER::ThickOval" );
}
void PLOTTER::ThickPoly( const SHAPE_POLY_SET&, int, void* ) { Unreachable( "PLOTTER::ThickPoly" ); }
void PLOTTER::Text( const VECTOR2I&, const COLOR4D&, const wxString&, const EDA_ANGLE&,
                    const VECTOR2I&, enum GR_TEXT_H_ALIGN_T, enum GR_TEXT_V_ALIGN_T, int, bool,
                    bool, bool, KIFONT::FONT*, const KIFONT::METRICS&, void* )
{
    Unreachable( "PLOTTER::Text" );
}
void PLOTTER::PlotText( const VECTOR2I&, const COLOR4D&, const wxString&, const TEXT_ATTRIBUTES&,
                        KIFONT::FONT*, const KIFONT::METRICS&, void* )
{
    Unreachable( "PLOTTER::PlotText" );
}
void PLOTTER::polyArc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, FILL_T, int )
{
    Unreachable( "PLOTTER::polyArc" );
}
VECTOR2D PLOTTER::userToDeviceCoordinates( const VECTOR2I& )
{
    Unreachable( "PLOTTER::userToDeviceCoordinates" );
}
VECTOR2D PLOTTER::userToDeviceSize( const VECTOR2I& ) { Unreachable( "PLOTTER::userToDeviceSize" ); }
double PLOTTER::userToDeviceSize( double ) const { Unreachable( "PLOTTER::userToDeviceSize" ); }

// DXF_PLOTTER: its constructor is the header's inline one (PLOTTER() and SetUnits are the
// stand-ins); StartPlot is the key function.
bool DXF_PLOTTER::StartPlot( const wxString& ) { Unreachable( "DXF_PLOTTER::StartPlot" ); }
bool DXF_PLOTTER::EndPlot() { Unreachable( "DXF_PLOTTER::EndPlot" ); }
void DXF_PLOTTER::SetDash( int aLineWidth, LINE_STYLE aLineStyle )
{
    Deferred( "DXF_PLOTTER::SetDash",
              oracle::JSON::array( { aLineWidth, static_cast<int>( aLineStyle ) } ) );
}
void DXF_PLOTTER::SetColor( const COLOR4D& aColor )
{
    Deferred( "DXF_PLOTTER::SetColor", oracle::JSON::array( { ColorJSON( aColor ) } ) );
}
void DXF_PLOTTER::SetViewport( const VECTOR2I&, double, double, bool )
{
    Unreachable( "DXF_PLOTTER::SetViewport" );
}
void DXF_PLOTTER::Rect( const VECTOR2I&, const VECTOR2I&, FILL_T, int, int )
{
    Unreachable( "DXF_PLOTTER::Rect" );
}
void DXF_PLOTTER::Circle( const VECTOR2I&, int, FILL_T, int ) { Unreachable( "DXF_PLOTTER::Circle" ); }
void DXF_PLOTTER::Arc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, FILL_T, int )
{
    Unreachable( "DXF_PLOTTER::Arc" );
}
void DXF_PLOTTER::PlotPoly( const std::vector<VECTOR2I>&, FILL_T, int, void* )
{
    Unreachable( "DXF_PLOTTER::PlotPoly" );
}
void DXF_PLOTTER::PlotPoly( const SHAPE_LINE_CHAIN&, FILL_T, int, void* )
{
    Unreachable( "DXF_PLOTTER::PlotPoly" );
}
void DXF_PLOTTER::ThickSegment( const VECTOR2I&, const VECTOR2I&, int, void* )
{
    Unreachable( "DXF_PLOTTER::ThickSegment" );
}
void DXF_PLOTTER::ThickArc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, int,
                            void* )
{
    Unreachable( "DXF_PLOTTER::ThickArc" );
}
void DXF_PLOTTER::ThickRect( const VECTOR2I&, const VECTOR2I&, int, void* )
{
    Unreachable( "DXF_PLOTTER::ThickRect" );
}
void DXF_PLOTTER::ThickCircle( const VECTOR2I&, int, int, void* )
{
    Unreachable( "DXF_PLOTTER::ThickCircle" );
}
void DXF_PLOTTER::FilledCircle( const VECTOR2I&, int, void* )
{
    Unreachable( "DXF_PLOTTER::FilledCircle" );
}
void DXF_PLOTTER::ThickPoly( const SHAPE_POLY_SET&, int, void* )
{
    Unreachable( "DXF_PLOTTER::ThickPoly" );
}
void DXF_PLOTTER::PenTo( const VECTOR2I& aPos, char aPlume )
{
    Deferred( "DXF_PLOTTER::PenTo", PenArgs( aPos, aPlume ) );
}
void DXF_PLOTTER::FlashPadCircle( const VECTOR2I&, int, void* )
{
    Unreachable( "DXF_PLOTTER::FlashPadCircle" );
}
void DXF_PLOTTER::FlashPadOval( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* )
{
    Unreachable( "DXF_PLOTTER::FlashPadOval" );
}
void DXF_PLOTTER::FlashPadRect( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* )
{
    Unreachable( "DXF_PLOTTER::FlashPadRect" );
}
void DXF_PLOTTER::FlashPadRoundRect( const VECTOR2I&, const VECTOR2I&, int, const EDA_ANGLE&,
                                     void* )
{
    Unreachable( "DXF_PLOTTER::FlashPadRoundRect" );
}
void DXF_PLOTTER::FlashPadCustom( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&,
                                  SHAPE_POLY_SET*, void* )
{
    Unreachable( "DXF_PLOTTER::FlashPadCustom" );
}
void DXF_PLOTTER::FlashPadTrapez( const VECTOR2I&, const VECTOR2I*, const EDA_ANGLE&, void* )
{
    Unreachable( "DXF_PLOTTER::FlashPadTrapez" );
}
void DXF_PLOTTER::FlashRegularPolygon( const VECTOR2I&, int, int, const EDA_ANGLE&, void* )
{
    Unreachable( "DXF_PLOTTER::FlashRegularPolygon" );
}
void DXF_PLOTTER::Text( const VECTOR2I&, const COLOR4D&, const wxString&, const EDA_ANGLE&,
                        const VECTOR2I&, GR_TEXT_H_ALIGN_T, GR_TEXT_V_ALIGN_T, int, bool, bool,
                        bool, KIFONT::FONT*, const KIFONT::METRICS&, void* )
{
    Unreachable( "DXF_PLOTTER::Text" );
}
void DXF_PLOTTER::PlotText( const VECTOR2I&, const COLOR4D&, const wxString&,
                            const TEXT_ATTRIBUTES&, KIFONT::FONT*, const KIFONT::METRICS&, void* )
{
    Unreachable( "DXF_PLOTTER::PlotText" );
}
void DXF_PLOTTER::SetUnits( DXF_UNITS aUnit )
{
    g_dxfCalls.push_back( "DXF_PLOTTER::SetUnits(" + std::to_string( static_cast<int>( aUnit ) )
                          + ")" );
}

// GERBER_PLOTTER: StartPlot is the key function.
GERBER_PLOTTER::GERBER_PLOTTER() = default;
bool GERBER_PLOTTER::StartPlot( const wxString& ) { Unreachable( "GERBER_PLOTTER::StartPlot" ); }
bool GERBER_PLOTTER::EndPlot() { Unreachable( "GERBER_PLOTTER::EndPlot" ); }
void GERBER_PLOTTER::SetCurrentLineWidth( int aWidth, void* aData )
{
    Deferred( "GERBER_PLOTTER::SetCurrentLineWidth", oracle::JSON::array( { aWidth } ), aData );
}
void GERBER_PLOTTER::SetViewport( const VECTOR2I&, double, double, bool )
{
    Unreachable( "GERBER_PLOTTER::SetViewport" );
}
void GERBER_PLOTTER::Rect( const VECTOR2I&, const VECTOR2I&, FILL_T, int, int )
{
    Unreachable( "GERBER_PLOTTER::Rect" );
}
void GERBER_PLOTTER::Circle( const VECTOR2I&, int, FILL_T, int )
{
    Unreachable( "GERBER_PLOTTER::Circle" );
}
void GERBER_PLOTTER::Arc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, FILL_T,
                          int )
{
    Unreachable( "GERBER_PLOTTER::Arc" );
}
void GERBER_PLOTTER::ThickSegment( const VECTOR2I&, const VECTOR2I&, int, void* )
{
    Unreachable( "GERBER_PLOTTER::ThickSegment" );
}
void GERBER_PLOTTER::ThickRect( const VECTOR2I&, const VECTOR2I&, int, void* )
{
    Unreachable( "GERBER_PLOTTER::ThickRect" );
}
void GERBER_PLOTTER::ThickCircle( const VECTOR2I&, int, int, void* )
{
    Unreachable( "GERBER_PLOTTER::ThickCircle" );
}
void GERBER_PLOTTER::FilledCircle( const VECTOR2I&, int, void* )
{
    Unreachable( "GERBER_PLOTTER::FilledCircle" );
}
void GERBER_PLOTTER::ThickPoly( const SHAPE_POLY_SET&, int, void* )
{
    Unreachable( "GERBER_PLOTTER::ThickPoly" );
}
void GERBER_PLOTTER::PlotPoly( const std::vector<VECTOR2I>&, FILL_T, int, void* )
{
    Unreachable( "GERBER_PLOTTER::PlotPoly" );
}
void GERBER_PLOTTER::PlotPoly( const SHAPE_LINE_CHAIN&, FILL_T, int, void* )
{
    Unreachable( "GERBER_PLOTTER::PlotPoly" );
}
void GERBER_PLOTTER::PenTo( const VECTOR2I& aPos, char aPlume )
{
    Deferred( "GERBER_PLOTTER::PenTo", PenArgs( aPos, aPlume ) );
}
void GERBER_PLOTTER::Text( const VECTOR2I&, const COLOR4D&, const wxString&, const EDA_ANGLE&,
                           const VECTOR2I&, enum GR_TEXT_H_ALIGN_T, enum GR_TEXT_V_ALIGN_T, int,
                           bool, bool, bool, KIFONT::FONT*, const KIFONT::METRICS&, void* )
{
    Unreachable( "GERBER_PLOTTER::Text" );
}
void GERBER_PLOTTER::PlotText( const VECTOR2I&, const COLOR4D&, const wxString&,
                               const TEXT_ATTRIBUTES&, KIFONT::FONT*, const KIFONT::METRICS&,
                               void* )
{
    Unreachable( "GERBER_PLOTTER::PlotText" );
}
void GERBER_PLOTTER::FlashPadCircle( const VECTOR2I&, int, void* )
{
    Unreachable( "GERBER_PLOTTER::FlashPadCircle" );
}
void GERBER_PLOTTER::FlashPadOval( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* )
{
    Unreachable( "GERBER_PLOTTER::FlashPadOval" );
}
void GERBER_PLOTTER::FlashPadRect( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* )
{
    Unreachable( "GERBER_PLOTTER::FlashPadRect" );
}
void GERBER_PLOTTER::FlashPadRoundRect( const VECTOR2I&, const VECTOR2I&, int, const EDA_ANGLE&,
                                        void* )
{
    Unreachable( "GERBER_PLOTTER::FlashPadRoundRect" );
}
void GERBER_PLOTTER::FlashPadCustom( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&,
                                     SHAPE_POLY_SET*, void* )
{
    Unreachable( "GERBER_PLOTTER::FlashPadCustom" );
}
void GERBER_PLOTTER::FlashPadTrapez( const VECTOR2I&, const VECTOR2I*, const EDA_ANGLE&, void* )
{
    Unreachable( "GERBER_PLOTTER::FlashPadTrapez" );
}
void GERBER_PLOTTER::FlashRegularPolygon( const VECTOR2I&, int, int, const EDA_ANGLE&, void* )
{
    Unreachable( "GERBER_PLOTTER::FlashRegularPolygon" );
}
void GERBER_PLOTTER::SetLayerPolarity( bool aPositive )
{
    Deferred( "GERBER_PLOTTER::SetLayerPolarity", oracle::JSON::array( { aPositive } ) );
}
void GERBER_PLOTTER::SetGerberCoordinatesFormat( int aResolution, bool aUseInches )
{
    Deferred( "GERBER_PLOTTER::SetGerberCoordinatesFormat",
              oracle::JSON::array( { aResolution, aUseInches } ) );
}
void GERBER_PLOTTER::StartBlock( void* aData )
{
    Deferred( "GERBER_PLOTTER::StartBlock", oracle::JSON::array(), aData );
}
void GERBER_PLOTTER::EndBlock( void* aData )
{
    Deferred( "GERBER_PLOTTER::EndBlock", oracle::JSON::array(), aData );
}
void GERBER_PLOTTER::ThickArc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, int,
                               void* )
{
    Unreachable( "GERBER_PLOTTER::ThickArc" );
}

// PNG_PLOTTER: the destructor is the key function. The stand-in constructor sets the private
// members from the pending request state and records the addresses of those no accessor reads;
// nothing here touches Cairo.
PNG_PLOTTER::PNG_PLOTTER() :
        m_surface( nullptr ),
        m_context( nullptr ),
        m_dpi( g_pngPending.dpi ),
        m_width( g_pngPending.width ),
        m_height( g_pngPending.height ),
        m_antialias( g_pngPending.antialias ),
        m_backgroundColor( g_pngPending.background ),
        m_currentColor( g_pngPending.current )
{
    g_pngPrivate = PNG_PRIVATE{ &m_surface, &m_context, &m_currentColor };
}
PNG_PLOTTER::~PNG_PLOTTER()
{
    g_pngPrivate = PNG_PRIVATE{};
}
bool PNG_PLOTTER::OpenFile( const wxString& ) { Unreachable( "PNG_PLOTTER::OpenFile" ); }
bool PNG_PLOTTER::StartPlot( const wxString& ) { Unreachable( "PNG_PLOTTER::StartPlot" ); }
bool PNG_PLOTTER::EndPlot() { Unreachable( "PNG_PLOTTER::EndPlot" ); }
void PNG_PLOTTER::SetCurrentLineWidth( int aWidth, void* aData )
{
    Deferred( "PNG_PLOTTER::SetCurrentLineWidth", oracle::JSON::array( { aWidth } ), aData );
}
void PNG_PLOTTER::SetColor( const COLOR4D& aColor )
{
    Deferred( "PNG_PLOTTER::SetColor", oracle::JSON::array( { ColorJSON( aColor ) } ) );
}
void PNG_PLOTTER::SetDash( int aLineWidth, LINE_STYLE aLineStyle )
{
    Deferred( "PNG_PLOTTER::SetDash",
              oracle::JSON::array( { aLineWidth, static_cast<int>( aLineStyle ) } ) );
}
void PNG_PLOTTER::SetViewport( const VECTOR2I&, double, double, bool )
{
    Unreachable( "PNG_PLOTTER::SetViewport" );
}
void PNG_PLOTTER::Rect( const VECTOR2I&, const VECTOR2I&, FILL_T, int, int )
{
    Unreachable( "PNG_PLOTTER::Rect" );
}
void PNG_PLOTTER::Circle( const VECTOR2I&, int, FILL_T, int ) { Unreachable( "PNG_PLOTTER::Circle" ); }
void PNG_PLOTTER::Arc( const VECTOR2D&, const EDA_ANGLE&, const EDA_ANGLE&, double, FILL_T, int )
{
    Unreachable( "PNG_PLOTTER::Arc" );
}
void PNG_PLOTTER::PenTo( const VECTOR2I& aPos, char aPlume )
{
    Deferred( "PNG_PLOTTER::PenTo", PenArgs( aPos, aPlume ) );
}
void PNG_PLOTTER::PlotPoly( const std::vector<VECTOR2I>&, FILL_T, int, void* )
{
    Unreachable( "PNG_PLOTTER::PlotPoly" );
}
void PNG_PLOTTER::PlotImage( const wxImage&, const VECTOR2I&, double, double )
{
    Unreachable( "PNG_PLOTTER::PlotImage" );
}
void PNG_PLOTTER::FlashPadCircle( const VECTOR2I&, int, void* )
{
    Unreachable( "PNG_PLOTTER::FlashPadCircle" );
}
void PNG_PLOTTER::FlashPadOval( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* )
{
    Unreachable( "PNG_PLOTTER::FlashPadOval" );
}
void PNG_PLOTTER::FlashPadRect( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* )
{
    Unreachable( "PNG_PLOTTER::FlashPadRect" );
}
void PNG_PLOTTER::FlashPadRoundRect( const VECTOR2I&, const VECTOR2I&, int, const EDA_ANGLE&,
                                     void* )
{
    Unreachable( "PNG_PLOTTER::FlashPadRoundRect" );
}
void PNG_PLOTTER::FlashPadCustom( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&,
                                  SHAPE_POLY_SET*, void* )
{
    Unreachable( "PNG_PLOTTER::FlashPadCustom" );
}
void PNG_PLOTTER::FlashPadTrapez( const VECTOR2I&, const VECTOR2I*, const EDA_ANGLE&, void* )
{
    Unreachable( "PNG_PLOTTER::FlashPadTrapez" );
}
void PNG_PLOTTER::FlashRegularPolygon( const VECTOR2I&, int, int, const EDA_ANGLE&, void* )
{
    Unreachable( "PNG_PLOTTER::FlashRegularPolygon" );
}
VECTOR2D PNG_PLOTTER::userToDeviceCoordinates( const VECTOR2I& )
{
    Unreachable( "PNG_PLOTTER::userToDeviceCoordinates" );
}
VECTOR2D PNG_PLOTTER::userToDeviceSize( const VECTOR2I& )
{
    Unreachable( "PNG_PLOTTER::userToDeviceSize" );
}
double PNG_PLOTTER::userToDeviceSize( double ) const
{
    Unreachable( "PNG_PLOTTER::userToDeviceSize" );
}

namespace
{
using oracle::JSON;
constexpr const char* PLOTTERS_UNIT = "include.plotters.application.ui.p001";
constexpr const char* UNDEFINED = "undefined plotter operation";
constexpr size_t      MAX_UNITS = 4096;
constexpr size_t      MAX_LIST = 64;
constexpr size_t      MAX_BYTES = 256;
constexpr size_t      MAX_CALLS = 64;
constexpr int64_t     HANDLES = 4;
constexpr int64_t     BOX_LIMIT = int64_t( 1 ) << 20;

[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}

// ---------------------------------------------------------------------------------------------
// Decoding, in the order and with the messages of rust/kicad-plotters-shim.

/// An object with exactly the given fields.
void Keys( const JSON& aValue, std::initializer_list<const char*> aFields )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    if( aValue.size() != aFields.size() )
        Fail( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aValue.contains( field ) )
            Fail( "unexpected or missing field" );
    }
}


/// An object with exactly aFields, or those and aOptional; whether aOptional is present.
bool KeysOptional( const JSON& aValue, std::initializer_list<const char*> aFields,
                   const char* aOptional )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    const bool has = aValue.contains( aOptional );

    if( aValue.size() != aFields.size() + ( has ? 1 : 0 ) )
        Fail( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aValue.contains( field ) )
            Fail( "unexpected or missing field" );
    }

    return has;
}


const JSON& Field( const JSON& aValue, const char* aName )
{
    if( !aValue.contains( aName ) )
        Fail( "unexpected or missing field" );

    return aValue.at( aName );
}


std::string Text( const JSON& aValue, const char* aField )
{
    if( !aValue.contains( aField ) || !aValue.at( aField ).is_string() )
        Fail( std::string( "expected string: " ) + aField );

    return aValue.at( aField ).get<std::string>();
}


bool Bool( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_boolean() )
        Fail( "expected bool: " + aName );

    return aValue.get<bool>();
}


int64_t Integer( const JSON& aValue, int64_t aMin, int64_t aMax, const std::string& aMessage )
{
    if( !aValue.is_number_integer() )
        Fail( aMessage );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();

        if( aMax < 0 || number > static_cast<uint64_t>( aMax ) )
            Fail( aMessage );

        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();

    if( number < aMin || number > aMax )
        Fail( aMessage );

    return number;
}


int Int32( const JSON& aValue, const std::string& aName )
{
    return static_cast<int>(
            Integer( aValue, INT_MIN, INT_MAX, "integer out of range: " + aName ) );
}


unsigned Uint32( const JSON& aValue, const std::string& aName )
{
    return static_cast<unsigned>(
            Integer( aValue, 0, UINT_MAX, "integer out of range: " + aName ) );
}


uint64_t Uint64( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_number_unsigned() )
        Fail( "integer out of range: " + aName );

    return aValue.get<uint64_t>();
}


/// wxString( const wchar_t*, size_t ): every unit, embedded NULs included.
wxString WxText( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_array() || aValue.size() > MAX_UNITS )
        Fail( "expected units: " + aName );

    std::vector<wchar_t> units;

    for( const JSON& unit : aValue )
        units.push_back( static_cast<wchar_t>( Int32( unit, aName ) ) );

    return wxString( units.data(), units.size() );
}


JSON UnitsJSON( const wxString& aText )
{
    JSON           units = JSON::array();
    const wchar_t* data = aText.wx_str();

    for( size_t i = 0; i < aText.length(); ++i )
        units.push_back( static_cast<int32_t>( data[i] ) );

    return units;
}


const JSON& List( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_array() || aValue.size() > MAX_LIST )
        Fail( "expected list: " + aName );

    return aValue;
}


int HexDigit( char aChar )
{
    if( aChar >= '0' && aChar <= '9' )
        return aChar - '0';

    if( aChar >= 'a' && aChar <= 'f' )
        return aChar - 'a' + 10;

    return -1;
}


/// A std::string as lower-case hex of its bytes.
std::string Bytes( const JSON& aValue, const std::string& aName )
{
    const std::string message = "invalid hex: " + aName;

    if( !aValue.is_string() )
        Fail( message );

    const std::string hex = aValue.get<std::string>();

    if( hex.size() % 2 != 0 || hex.size() > 2 * MAX_BYTES )
        Fail( message );

    std::string bytes;

    for( size_t i = 0; i < hex.size(); i += 2 )
    {
        const int high = HexDigit( hex[i] );
        const int low = HexDigit( hex[i + 1] );

        if( high < 0 || low < 0 )
            Fail( message );

        bytes.push_back( static_cast<char>( high * 16 + low ) );
    }

    return bytes;
}


JSON BytesJSON( const std::string& aBytes )
{
    static const char digits[] = "0123456789abcdef";
    std::string       hex;

    for( char c : aBytes )
    {
        const unsigned char byte = static_cast<unsigned char>( c );
        hex.push_back( digits[byte >> 4] );
        hex.push_back( digits[byte & 0x0F] );
    }

    return hex;
}


/// A double as the 16 lower-case hex digits of its bits.
double Double( const JSON& aValue, const std::string& aName )
{
    const std::string message = "invalid hex: " + aName;

    if( !aValue.is_string() )
        Fail( message );

    const std::string text = aValue.get<std::string>();

    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        Fail( message );

    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


JSON Bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


VECTOR2I Point( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        Fail( "expected point: " + aName );

    const int x = Int32( aValue[0], aName );
    const int y = Int32( aValue[1], aName );
    return VECTOR2I( x, y );
}


JSON PointJSON( const VECTOR2I& aPoint )
{
    return JSON::array( { aPoint.x, aPoint.y } );
}


/// null or a handle 0 to 3; null is -1.
int64_t Handle( const JSON& aValue, const std::string& aName )
{
    if( aValue.is_null() )
        return -1;

    return Integer( aValue, 0, HANDLES - 1, "expected handle: " + aName );
}


JSON HandleJSON( int64_t aHandle )
{
    return aHandle < 0 ? JSON( nullptr ) : JSON( aHandle );
}


COLOR4D Color( const JSON& aValue )
{
    Keys( aValue, { "r", "g", "b", "a", "text" } );
    COLOR4D color;
    color.r = Double( Field( aValue, "r" ), "r" );
    color.g = Double( Field( aValue, "g" ), "g" );
    color.b = Double( Field( aValue, "b" ), "b" );
    color.a = Double( Field( aValue, "a" ), "a" );

    if( Bool( Field( aValue, "text" ), "text" ) )
        color.m_text = std::make_shared<wxString>( wxS( "text" ) );

    return color;
}


JSON ColorJSON( const COLOR4D& aColor )
{
    return JSON{ { "r", Bits( aColor.r ) },
                 { "g", Bits( aColor.g ) },
                 { "b", Bits( aColor.b ) },
                 { "a", Bits( aColor.a ) },
                 { "text", aColor.m_text != nullptr } };
}


/// PAGE_INFO's protected constructor, reached through a subclass; the value is sliced to a
/// PAGE_INFO.
class ORACLE_PAGE : public PAGE_INFO
{
public:
    ORACLE_PAGE( const VECTOR2D& aSizeMils, const PAGE_SIZE_TYPE& aType, wxPaperSize aPaperId,
                 const wxString& aDescription ) :
            PAGE_INFO( aSizeMils, aType, aPaperId, aDescription )
    {
    }
};


PAGE_INFO Page( const JSON& aValue )
{
    Keys( aValue, { "type", "size", "paper_id", "description" } );
    const PAGE_SIZE_TYPE type = static_cast<PAGE_SIZE_TYPE>( Int32( Field( aValue, "type" ), "type" ) );
    const JSON&          size = Field( aValue, "size" );

    if( !size.is_array() || size.size() != 2 )
        Fail( "expected size" );

    const double x = Double( size[0], "size" );
    const double y = Double( size[1], "size" );
    const int    paper = static_cast<int>(
            Integer( Field( aValue, "paper_id" ), 0, 127, "integer out of range: paper_id" ) );
    const wxString description = WxText( Field( aValue, "description" ), "description" );
    return ORACLE_PAGE( VECTOR2D( x, y ), type, static_cast<wxPaperSize>( paper ), description );
}


JSON PageJSON( const PAGE_INFO& aPage )
{
    return JSON{ { "type", static_cast<int>( aPage.GetType() ) },
                 { "size", JSON::array( { Bits( aPage.GetWidthMils() ),
                                          Bits( aPage.GetHeightMils() ) } ) },
                 { "portrait", aPage.IsPortrait() },
                 { "paper_id", static_cast<int>( aPage.GetPaperId() ) },
                 { "description", UnitsJSON( aPage.GetPageFormatDescription() ) } };
}


/// {"pos": [x, y], "size": [w, h]}, each within +/-2^20: BOX2I( pos, size ).
BOX2I Box( const JSON& aValue )
{
    Keys( aValue, { "pos", "size" } );
    int64_t values[4] = {};
    int     index = 0;

    for( const char* name : { "pos", "size" } )
    {
        const JSON& pair = Field( aValue, name );

        if( !pair.is_array() || pair.size() != 2 )
            Fail( "expected box" );

        for( const JSON& item : pair )
            values[index++] = Integer( item, -BOX_LIMIT, BOX_LIMIT, "integer out of range: box" );
    }

    return BOX2I( VECTOR2I( static_cast<int>( values[0] ), static_cast<int>( values[1] ) ),
                  VECTOR2L( values[2], values[3] ) );
}


std::vector<std::pair<PCB_LAYER_ID, wxString>> Layers( const JSON& aValue, const std::string& aName )
{
    std::vector<std::pair<PCB_LAYER_ID, wxString>> layers;

    for( const JSON& item : List( aValue, aName ) )
    {
        if( !item.is_array() || item.size() != 2 )
            Fail( "expected layer: " + aName );

        const int      layer = Int32( item[0], aName );
        const wxString name = WxText( item[1], aName );
        layers.emplace_back( static_cast<PCB_LAYER_ID>( layer ), name );
    }

    return layers;
}


JSON LayersJSON( const std::vector<std::pair<PCB_LAYER_ID, wxString>>& aLayers )
{
    JSON out = JSON::array();

    for( const auto& [layer, name] : aLayers )
        out.push_back( JSON::array( { static_cast<int>( layer ), UnitsJSON( name ) } ) );

    return out;
}


/// Distinct, never dereferenced addresses standing for host objects, owned by one request.
struct HANDLE_POOL
{
    unsigned char footprints[HANDLES] = {};
    unsigned char settings[HANDLES] = {};
    unsigned char projects[HANDLES] = {};
    unsigned char data[HANDLES] = {};

    template <typename T>
    T* Pointer( int64_t aIndex, unsigned char* aPool )
    {
        return aIndex < 0 ? nullptr : reinterpret_cast<T*>( &aPool[aIndex] );
    }

    template <typename T>
    int64_t Name( const T* aPointer, unsigned char* aPool )
    {
        if( !aPointer )
            return -1;

        for( int64_t i = 0; i < HANDLES; ++i )
        {
            if( aPointer == reinterpret_cast<const T*>( &aPool[i] ) )
                return i;
        }

        throw std::logic_error( "stored pointer is no handle" );
    }
};


/// The decoded base members, in the order the request lists them.
struct BASE_IN
{
    double                                         plotScale = 0;
    double                                         iusPerDecimil = 0;
    double                                         iuPerDeviceUnit = 0;
    VECTOR2I                                       plotOffset;
    bool                                           plotMirror = false;
    bool                                           mirrorIsHorizontal = false;
    bool                                           yaxisReversed = false;
    bool                                           colorMode = false;
    bool                                           negativeMode = false;
    int                                            currentPenWidth = 0;
    char                                           penState = 0;
    VECTOR2I                                       penLastpos;
    wxString                                       creator;
    wxString                                       filename;
    wxString                                       title;
    wxString                                       author;
    wxString                                       subject;
    std::optional<PAGE_INFO>                       page;
    VECTOR2I                                       paperSize;
    std::vector<wxString>                          headerExtraLines;
    int64_t                                        renderSettings = -1;
    int64_t                                        project = -1;
    std::vector<std::pair<PCB_LAYER_ID, wxString>> layersToExport;
    int                                            layer = 0;
    std::vector<int64_t>                           plottedFootprints;
};


BASE_IN Base( const JSON& aValue )
{
    Keys( aValue, { "plot_scale", "ius_per_decimil", "iu_per_device_unit", "plot_offset",
                    "plot_mirror", "mirror_is_horizontal", "yaxis_reversed", "color_mode",
                    "negative_mode", "current_pen_width", "pen_state", "pen_lastpos", "creator",
                    "filename", "title", "author", "subject", "page", "paper_size",
                    "header_extra_lines", "render_settings", "project", "layers_to_export",
                    "layer", "plotted_footprints", "output_file" } );
    BASE_IN in;
    in.plotScale = Double( Field( aValue, "plot_scale" ), "plot_scale" );
    in.iusPerDecimil = Double( Field( aValue, "ius_per_decimil" ), "ius_per_decimil" );
    in.iuPerDeviceUnit = Double( Field( aValue, "iu_per_device_unit" ), "iu_per_device_unit" );
    in.plotOffset = Point( Field( aValue, "plot_offset" ), "plot_offset" );
    in.plotMirror = Bool( Field( aValue, "plot_mirror" ), "plot_mirror" );
    in.mirrorIsHorizontal = Bool( Field( aValue, "mirror_is_horizontal" ), "mirror_is_horizontal" );
    in.yaxisReversed = Bool( Field( aValue, "yaxis_reversed" ), "yaxis_reversed" );
    in.colorMode = Bool( Field( aValue, "color_mode" ), "color_mode" );
    in.negativeMode = Bool( Field( aValue, "negative_mode" ), "negative_mode" );
    in.currentPenWidth = Int32( Field( aValue, "current_pen_width" ), "current_pen_width" );
    in.penState = static_cast<char>(
            Integer( Field( aValue, "pen_state" ), -128, 127, "integer out of range: pen_state" ) );
    in.penLastpos = Point( Field( aValue, "pen_lastpos" ), "pen_lastpos" );
    in.creator = WxText( Field( aValue, "creator" ), "creator" );
    in.filename = WxText( Field( aValue, "filename" ), "filename" );
    in.title = WxText( Field( aValue, "title" ), "title" );
    in.author = WxText( Field( aValue, "author" ), "author" );
    in.subject = WxText( Field( aValue, "subject" ), "subject" );
    in.page = Page( Field( aValue, "page" ) );
    in.paperSize = Point( Field( aValue, "paper_size" ), "paper_size" );

    for( const JSON& line : List( Field( aValue, "header_extra_lines" ), "header_extra_lines" ) )
        in.headerExtraLines.push_back( WxText( line, "header_extra_lines" ) );

    in.renderSettings = Handle( Field( aValue, "render_settings" ), "render_settings" );
    in.project = Handle( Field( aValue, "project" ), "project" );
    in.layersToExport = Layers( Field( aValue, "layers_to_export" ), "layers_to_export" );
    in.layer = Int32( Field( aValue, "layer" ), "layer" );

    for( const JSON& item : List( Field( aValue, "plotted_footprints" ), "plotted_footprints" ) )
        in.plottedFootprints.push_back( Handle( item, "plotted_footprints" ) );

    if( !Field( aValue, "output_file" ).is_null() )
        Fail( "expected null: output_file" );

    return in;
}


struct DXF_IN
{
    bool                    textAsLines = false;
    COLOR4D                 currentColor;
    int                     currentLineType = 0;
    int                     plotUnits = 0;
    double                  unitScalingFactor = 0;
    unsigned                measurementDirective = 0;
    unsigned                insUnits = 0;
    uint64_t                handle = 0;
    std::string             modelSpaceHandle;
    struct LAYOUT
    {
        std::string name, blockName, blockRecordHandle, layoutHandle;
        bool        isPaperSpace = false;
    };
    std::vector<LAYOUT>     layouts;
    std::string             namedObjectDictHandle;
    std::string             layoutDictHandle;
    std::string             plotStyleNameDictHandle;
    std::string             plotStyleNormalHandle;
};


DXF_IN Dxf( const JSON& aValue )
{
    Keys( aValue, { "text_as_lines", "current_color", "current_line_type", "plot_units",
                    "unit_scaling_factor", "measurement_directive", "ins_units", "handle",
                    "model_space_handle", "dxf_layouts", "named_object_dict_handle",
                    "layout_dict_handle", "plot_style_name_dict_handle",
                    "plot_style_normal_handle" } );
    DXF_IN in;
    in.textAsLines = Bool( Field( aValue, "text_as_lines" ), "text_as_lines" );
    in.currentColor = Color( Field( aValue, "current_color" ) );
    in.currentLineType = Int32( Field( aValue, "current_line_type" ), "current_line_type" );
    in.plotUnits = Int32( Field( aValue, "plot_units" ), "plot_units" );
    in.unitScalingFactor = Double( Field( aValue, "unit_scaling_factor" ), "unit_scaling_factor" );
    in.measurementDirective =
            Uint32( Field( aValue, "measurement_directive" ), "measurement_directive" );
    in.insUnits = Uint32( Field( aValue, "ins_units" ), "ins_units" );
    in.handle = Uint64( Field( aValue, "handle" ), "handle" );
    in.modelSpaceHandle = Bytes( Field( aValue, "model_space_handle" ), "model_space_handle" );

    for( const JSON& layout : List( Field( aValue, "dxf_layouts" ), "dxf_layouts" ) )
    {
        Keys( layout,
              { "name", "block_name", "block_record_handle", "layout_handle", "is_paper_space" } );
        DXF_IN::LAYOUT item;
        item.name = Bytes( Field( layout, "name" ), "name" );
        item.blockName = Bytes( Field( layout, "block_name" ), "block_name" );
        item.blockRecordHandle =
                Bytes( Field( layout, "block_record_handle" ), "block_record_handle" );
        item.layoutHandle = Bytes( Field( layout, "layout_handle" ), "layout_handle" );
        item.isPaperSpace = Bool( Field( layout, "is_paper_space" ), "is_paper_space" );
        in.layouts.push_back( item );
    }

    in.namedObjectDictHandle =
            Bytes( Field( aValue, "named_object_dict_handle" ), "named_object_dict_handle" );
    in.layoutDictHandle = Bytes( Field( aValue, "layout_dict_handle" ), "layout_dict_handle" );
    in.plotStyleNameDictHandle =
            Bytes( Field( aValue, "plot_style_name_dict_handle" ), "plot_style_name_dict_handle" );
    in.plotStyleNormalHandle =
            Bytes( Field( aValue, "plot_style_normal_handle" ), "plot_style_normal_handle" );
    return in;
}


struct GERBER_IN
{
    std::string objectAttributesDictionary;
    int         apertureAttribute = 0;
    wxString    workFilename;
    int         currentApertureIdx = 0;
    bool        hasRoundRect = false;
    bool        hasRotOval = false;
    bool        hasRotRect = false;
    bool        hasOutline4P = false;
    bool        hasChamferedRect = false;
    bool        unitInch = false;
    int         unitFmt = 0;
    bool        disableApertMacros = false;
    bool        useX2format = false;
    bool        useNetAttributes = false;
};


GERBER_IN Gerber( const JSON& aValue )
{
    Keys( aValue, { "object_attributes_dictionary", "aperture_attribute", "work_filename",
                    "current_aperture_idx", "has_aperture_round_rect", "has_aperture_rot_oval",
                    "has_aperture_rot_rect", "has_aperture_outline_4p",
                    "has_aperture_chamfered_rect", "gerber_unit_inch", "gerber_unit_fmt",
                    "gerber_disable_apert_macros", "use_x2_format", "use_net_attributes" } );
    GERBER_IN in;
    in.objectAttributesDictionary =
            Bytes( Field( aValue, "object_attributes_dictionary" ), "object_attributes_dictionary" );
    in.apertureAttribute = Int32( Field( aValue, "aperture_attribute" ), "aperture_attribute" );
    in.workFilename = WxText( Field( aValue, "work_filename" ), "work_filename" );
    in.currentApertureIdx = Int32( Field( aValue, "current_aperture_idx" ), "current_aperture_idx" );
    in.hasRoundRect = Bool( Field( aValue, "has_aperture_round_rect" ), "has_aperture_round_rect" );
    in.hasRotOval = Bool( Field( aValue, "has_aperture_rot_oval" ), "has_aperture_rot_oval" );
    in.hasRotRect = Bool( Field( aValue, "has_aperture_rot_rect" ), "has_aperture_rot_rect" );
    in.hasOutline4P = Bool( Field( aValue, "has_aperture_outline_4p" ), "has_aperture_outline_4p" );
    in.hasChamferedRect =
            Bool( Field( aValue, "has_aperture_chamfered_rect" ), "has_aperture_chamfered_rect" );
    in.unitInch = Bool( Field( aValue, "gerber_unit_inch" ), "gerber_unit_inch" );
    in.unitFmt = Int32( Field( aValue, "gerber_unit_fmt" ), "gerber_unit_fmt" );
    in.disableApertMacros =
            Bool( Field( aValue, "gerber_disable_apert_macros" ), "gerber_disable_apert_macros" );
    in.useX2format = Bool( Field( aValue, "use_x2_format" ), "use_x2_format" );
    in.useNetAttributes = Bool( Field( aValue, "use_net_attributes" ), "use_net_attributes" );
    return in;
}


PNG_PENDING Png( const JSON& aValue )
{
    Keys( aValue, { "dpi", "width", "height", "antialias", "background_color", "current_color" } );
    PNG_PENDING in;
    in.dpi = Int32( Field( aValue, "dpi" ), "dpi" );
    in.width = Int32( Field( aValue, "width" ), "width" );
    in.height = Int32( Field( aValue, "height" ), "height" );
    in.antialias = Bool( Field( aValue, "antialias" ), "antialias" );
    in.background = Color( Field( aValue, "background_color" ) );
    in.current = Color( Field( aValue, "current_color" ) );
    return in;
}

// ---------------------------------------------------------------------------------------------
// Fixtures.

/// The base fixture: only the pure virtual functions are overridden; PenTo records its calls.
class ORACLE_BASE : public PLOTTER
{
public:
    PLOT_FORMAT GetPlotterType() const override { Unreachable( "fixture GetPlotterType" ); }
    bool StartPlot( const wxString& ) override { Unreachable( "fixture StartPlot" ); }
    bool EndPlot() override { Unreachable( "fixture EndPlot" ); }
    void SetCurrentLineWidth( int, void* ) override { Unreachable( "fixture SetCurrentLineWidth" ); }
    void SetColor( const COLOR4D& ) override { Unreachable( "fixture SetColor" ); }
    void SetDash( int, LINE_STYLE ) override { Unreachable( "fixture SetDash" ); }
    void SetViewport( const VECTOR2I&, double, double, bool ) override
    {
        Unreachable( "fixture SetViewport" );
    }
    void Rect( const VECTOR2I&, const VECTOR2I&, FILL_T, int, int ) override
    {
        Unreachable( "fixture Rect" );
    }
    void Circle( const VECTOR2I&, int, FILL_T, int ) override { Unreachable( "fixture Circle" ); }
    void PenTo( const VECTOR2I& aPos, char aPlume ) override
    {
        m_pen.push_back( JSON::array( { aPos.x, aPos.y, static_cast<int>( aPlume ) } ) );
    }
    void PlotPoly( const std::vector<VECTOR2I>&, FILL_T, int, void* ) override
    {
        Unreachable( "fixture PlotPoly" );
    }
    void FlashPadCircle( const VECTOR2I&, int, void* ) override
    {
        Unreachable( "fixture FlashPadCircle" );
    }
    void FlashPadOval( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* ) override
    {
        Unreachable( "fixture FlashPadOval" );
    }
    void FlashPadRect( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, void* ) override
    {
        Unreachable( "fixture FlashPadRect" );
    }
    void FlashPadRoundRect( const VECTOR2I&, const VECTOR2I&, int, const EDA_ANGLE&,
                            void* ) override
    {
        Unreachable( "fixture FlashPadRoundRect" );
    }
    void FlashPadCustom( const VECTOR2I&, const VECTOR2I&, const EDA_ANGLE&, SHAPE_POLY_SET*,
                         void* ) override
    {
        Unreachable( "fixture FlashPadCustom" );
    }
    void FlashPadTrapez( const VECTOR2I&, const VECTOR2I*, const EDA_ANGLE&, void* ) override
    {
        Unreachable( "fixture FlashPadTrapez" );
    }
    void FlashRegularPolygon( const VECTOR2I&, int, int, const EDA_ANGLE&, void* ) override
    {
        Unreachable( "fixture FlashRegularPolygon" );
    }

    JSON TakePen()
    {
        JSON pen = std::move( m_pen );
        m_pen = JSON::array();
        return pen;
    }

private:
    JSON m_pen = JSON::array();
};


/// A plotter of type T whose protected members the adapter sets and reads.
template <typename T>
class FIXTURE : public T
{
public:
    void LoadBase( const BASE_IN& aIn, HANDLE_POOL& aPool )
    {
        this->m_plotScale = aIn.plotScale;
        this->m_IUsPerDecimil = aIn.iusPerDecimil;
        this->m_iuPerDeviceUnit = aIn.iuPerDeviceUnit;
        this->m_plotOffset = aIn.plotOffset;
        this->m_plotMirror = aIn.plotMirror;
        this->m_mirrorIsHorizontal = aIn.mirrorIsHorizontal;
        this->m_yaxisReversed = aIn.yaxisReversed;
        this->m_outputFile = nullptr;
        this->m_colorMode = aIn.colorMode;
        this->m_negativeMode = aIn.negativeMode;
        this->m_currentPenWidth = aIn.currentPenWidth;
        this->m_penState = aIn.penState;
        this->m_penLastpos = aIn.penLastpos;
        this->m_creator = aIn.creator;
        this->m_filename = aIn.filename;
        this->m_title = aIn.title;
        this->m_author = aIn.author;
        this->m_subject = aIn.subject;
        this->m_pageInfo = *aIn.page;
        this->m_paperSize = aIn.paperSize;
        this->m_headerExtraLines.Clear();

        for( const wxString& line : aIn.headerExtraLines )
            this->m_headerExtraLines.Add( line );

        this->m_renderSettings =
                aPool.template Pointer<RENDER_SETTINGS>( aIn.renderSettings, aPool.settings );
        this->m_project = aPool.template Pointer<const PROJECT>( aIn.project, aPool.projects );
        this->m_layersToExport = aIn.layersToExport;
        this->m_layer = static_cast<PCB_LAYER_ID>( aIn.layer );
        this->m_plottedFootprints.clear();

        for( int64_t footprint : aIn.plottedFootprints )
        {
            this->m_plottedFootprints.insert(
                    aPool.template Pointer<const FOOTPRINT>( footprint, aPool.footprints ) );
        }
    }

    JSON BaseJSON( HANDLE_POOL& aPool ) const
    {
        JSON lines = JSON::array();

        for( const wxString& line : this->m_headerExtraLines )
            lines.push_back( UnitsJSON( line ) );

        JSON footprints = JSON::array();

        for( const FOOTPRINT* footprint : this->m_plottedFootprints )
            footprints.push_back( HandleJSON( aPool.Name( footprint, aPool.footprints ) ) );

        if( this->m_outputFile )
            throw std::logic_error( "output file is not null" );

        return JSON{ { "plot_scale", Bits( this->m_plotScale ) },
                     { "ius_per_decimil", Bits( this->m_IUsPerDecimil ) },
                     { "iu_per_device_unit", Bits( this->m_iuPerDeviceUnit ) },
                     { "plot_offset", PointJSON( this->m_plotOffset ) },
                     { "plot_mirror", this->m_plotMirror },
                     { "mirror_is_horizontal", this->m_mirrorIsHorizontal },
                     { "yaxis_reversed", this->m_yaxisReversed },
                     { "output_file", nullptr },
                     { "color_mode", this->m_colorMode },
                     { "negative_mode", this->m_negativeMode },
                     { "current_pen_width", this->m_currentPenWidth },
                     { "pen_state", static_cast<int>( this->m_penState ) },
                     { "pen_lastpos", PointJSON( this->m_penLastpos ) },
                     { "creator", UnitsJSON( this->m_creator ) },
                     { "filename", UnitsJSON( this->m_filename ) },
                     { "title", UnitsJSON( this->m_title ) },
                     { "author", UnitsJSON( this->m_author ) },
                     { "subject", UnitsJSON( this->m_subject ) },
                     { "page", PageJSON( this->m_pageInfo ) },
                     { "paper_size", PointJSON( this->m_paperSize ) },
                     { "header_extra_lines", lines },
                     { "render_settings",
                       HandleJSON( aPool.Name( this->m_renderSettings, aPool.settings ) ) },
                     { "project", HandleJSON( aPool.Name( this->m_project, aPool.projects ) ) },
                     { "layers_to_export", LayersJSON( this->m_layersToExport ) },
                     { "layer", static_cast<int>( this->m_layer ) },
                     { "plotted_footprints", footprints } };
    }

    /// m_IUsPerDecimil * aFactor truncated to int is defined (GetPlotterArcLowDef: 8, High: 2).
    bool ArcDefDefined( double aFactor ) const
    {
        const double product = this->m_IUsPerDecimil * aFactor;
        return product > -2147483649.0 && product < 2147483648.0;
    }
};


class DXF_FIXTURE : public FIXTURE<DXF_PLOTTER>
{
public:
    void LoadDxf( const DXF_IN& aIn )
    {
        m_textAsLines = aIn.textAsLines;
        m_currentColor = aIn.currentColor;
        m_currentLineType = static_cast<LINE_STYLE>( aIn.currentLineType );
        m_plotUnits = static_cast<DXF_UNITS>( aIn.plotUnits );
        m_unitScalingFactor = aIn.unitScalingFactor;
        m_measurementDirective = aIn.measurementDirective;
        m_insUnits = aIn.insUnits;
        m_handle = aIn.handle;
        m_modelSpaceHandle = aIn.modelSpaceHandle;
        m_dxfLayouts.clear();

        for( const DXF_IN::LAYOUT& layout : aIn.layouts )
        {
            m_dxfLayouts.push_back( DXF_LAYOUT{ layout.name, layout.blockName,
                                                layout.blockRecordHandle, layout.layoutHandle,
                                                layout.isPaperSpace } );
        }

        m_namedObjectDictHandle = aIn.namedObjectDictHandle;
        m_layoutDictHandle = aIn.layoutDictHandle;
        m_plotStyleNameDictHandle = aIn.plotStyleNameDictHandle;
        m_plotStyleNormalHandle = aIn.plotStyleNormalHandle;
    }

    JSON DxfJSON() const
    {
        JSON layouts = JSON::array();

        for( const DXF_LAYOUT& layout : m_dxfLayouts )
        {
            layouts.push_back( JSON{ { "name", BytesJSON( layout.name ) },
                                     { "block_name", BytesJSON( layout.blockName ) },
                                     { "block_record_handle", BytesJSON( layout.blockRecordHandle ) },
                                     { "layout_handle", BytesJSON( layout.layoutHandle ) },
                                     { "is_paper_space", layout.isPaperSpace } } );
        }

        return JSON{ { "text_as_lines", m_textAsLines },
                     { "current_color", ColorJSON( m_currentColor ) },
                     { "current_line_type", static_cast<int>( m_currentLineType ) },
                     { "plot_units", static_cast<int>( m_plotUnits ) },
                     { "unit_scaling_factor", Bits( m_unitScalingFactor ) },
                     { "measurement_directive", m_measurementDirective },
                     { "ins_units", m_insUnits },
                     { "handle", m_handle },
                     { "model_space_handle", BytesJSON( m_modelSpaceHandle ) },
                     { "dxf_layouts", layouts },
                     { "named_object_dict_handle", BytesJSON( m_namedObjectDictHandle ) },
                     { "layout_dict_handle", BytesJSON( m_layoutDictHandle ) },
                     { "plot_style_name_dict_handle", BytesJSON( m_plotStyleNameDictHandle ) },
                     { "plot_style_normal_handle", BytesJSON( m_plotStyleNormalHandle ) } };
    }
};


class GERBER_FIXTURE : public FIXTURE<GERBER_PLOTTER>
{
public:
    void LoadGerber( const GERBER_IN& aIn )
    {
        m_objectAttributesDictionary = aIn.objectAttributesDictionary;
        m_apertureAttribute = aIn.apertureAttribute;
        workFile = nullptr;
        finalFile = nullptr;
        m_workFilename = aIn.workFilename;
        m_currentApertureIdx = aIn.currentApertureIdx;
        m_hasApertureRoundRect = aIn.hasRoundRect;
        m_hasApertureRotOval = aIn.hasRotOval;
        m_hasApertureRotRect = aIn.hasRotRect;
        m_hasApertureOutline4P = aIn.hasOutline4P;
        m_hasApertureChamferedRect = aIn.hasChamferedRect;
        m_gerberUnitInch = aIn.unitInch;
        m_gerberUnitFmt = aIn.unitFmt;
        m_gerberDisableApertMacros = aIn.disableApertMacros;
        m_useX2format = aIn.useX2format;
        m_useNetAttributes = aIn.useNetAttributes;
    }

    JSON GerberJSON() const
    {
        if( workFile || finalFile )
            throw std::logic_error( "Gerber file is not null" );

        return JSON{ { "object_attributes_dictionary", BytesJSON( m_objectAttributesDictionary ) },
                     { "aperture_attribute", m_apertureAttribute },
                     { "work_file", nullptr },
                     { "final_file", nullptr },
                     { "work_filename", UnitsJSON( m_workFilename ) },
                     { "apertures", m_apertures.size() },
                     { "current_aperture_idx", m_currentApertureIdx },
                     { "has_aperture_round_rect", m_hasApertureRoundRect },
                     { "has_aperture_rot_oval", m_hasApertureRotOval },
                     { "has_aperture_rot_rect", m_hasApertureRotRect },
                     { "has_aperture_outline_4p", m_hasApertureOutline4P },
                     { "has_aperture_chamfered_rect", m_hasApertureChamferedRect },
                     { "gerber_unit_inch", m_gerberUnitInch },
                     { "gerber_unit_fmt", m_gerberUnitFmt },
                     { "gerber_disable_apert_macros", m_gerberDisableApertMacros },
                     { "use_x2_format", m_useX2format },
                     { "use_net_attributes", m_useNetAttributes },
                     { "am_freepoly_list", m_am_freepoly_list.AmCount() } };
    }
};


class PNG_FIXTURE : public FIXTURE<PNG_PLOTTER>
{
public:
    /// The private members: through the header's accessors, and m_currentColor and the Cairo
    /// handles (identities: the fixture holds none) through the addresses the stand-in
    /// constructor recorded.
    JSON PngJSON() const
    {
        if( !g_pngPrivate.currentColor )
            throw std::logic_error( "PNG private members not recorded" );

        if( *g_pngPrivate.surface || *g_pngPrivate.context )
            throw std::logic_error( "Cairo handle is not null" );

        return JSON{ { "resolution", GetResolution() },
                     { "pixel_width", GetPixelWidth() },
                     { "pixel_height", GetPixelHeight() },
                     { "antialias", GetAntialias() },
                     { "background_color", ColorJSON( GetBackgroundColor() ) },
                     { "y_axis_reversed", GetYAxisReversed() },
                     { "current_color", ColorJSON( *g_pngPrivate.currentColor ) },
                     { "surface", nullptr },
                     { "context", nullptr } };
    }
};

// ---------------------------------------------------------------------------------------------
// Calls.

enum class KIND
{
    BASE,
    DXF,
    GERBER,
    PNG
};


KIND Kind( const JSON& aInput )
{
    const std::string kind = Text( aInput, "kind" );

    if( kind == "base" )
        return KIND::BASE;

    if( kind == "dxf" )
        return KIND::DXF;

    if( kind == "gerber" )
        return KIND::GERBER;

    if( kind == "png" )
        return KIND::PNG;

    Fail( "unknown kind" );
}


bool In( const std::string& aName, std::initializer_list<const char*> aNames )
{
    for( const char* name : aNames )
    {
        if( aName == name )
            return true;
    }

    return false;
}


#define COMMON_CALLS                                                                               \
    { "set_negative", "set_color_mode", "get_color_mode", "set_render_settings",                   \
      "render_settings", "set_page_settings", "page_settings", "set_plot_mirrored",                \
      "get_plot_mirrored", "get_current_line_width", "set_creator", "set_title", "set_author",     \
      "set_subject", "add_line_to_header", "clear_header_lines_list", "set_layers_to_export",      \
      "get_layer", "set_layer", "mark_footprint_plotted", "was_footprint_plotted",                 \
      "clear_plotted_footprints", "get_ius_per_decimil", "get_plotter_arc_low_def",                \
      "get_plotter_arc_high_def", "hyperlink_box", "hyperlink_menu", "bookmark", "set_text_mode",  \
      "set_svg_coordinates_format", "set_plot_bbox", "get_plot_offset_user_units",                 \
      "get_plot_scale", "get_plotter_type" }

#define PEN_CALLS { "move_to", "line_to", "finish_to", "pen_finish" }

#define BASE_DEFAULT_CALLS                                                                         \
    { "set_layer_polarity", "set_gerber_coordinates_format", "start_block", "end_block" }


/// PLOTTER's pure virtual functions among the calls (with get_plotter_type in COMMON_CALLS).
#define PURE_VIRTUAL_CALLS { "set_current_line_width", "set_dash", "set_color" }


/// Whether aName is a member of aKind's static type (PLOTTER for the base fixture).
bool Member( KIND aKind, const std::string& aName )
{
    if( In( aName, COMMON_CALLS ) || In( aName, PEN_CALLS ) || In( aName, BASE_DEFAULT_CALLS )
        || In( aName, PURE_VIRTUAL_CALLS ) )
    {
        return true;
    }

    switch( aKind )
    {
    case KIND::BASE: return false;
    case KIND::DXF:
        return In( aName, { "get_units", "get_unit_scaling", "get_measurement_directive",
                            "get_ins_units" } );
    case KIND::GERBER:
        return In( aName, { "use_x2_format", "use_x2_net_attributes", "disable_apert_macros" } );
    case KIND::PNG:
        return In( aName, { "set_resolution", "get_resolution", "set_pixel_size",
                            "get_pixel_width", "get_pixel_height", "set_background_color",
                            "get_background_color", "set_antialias", "get_antialias",
                            "set_y_axis_reversed", "get_y_axis_reversed" } );
    }

    throw std::logic_error( "kind out of range" );
}


/// Refuses a call this harness cannot run on a fixture of aKind: one that is no member of its
/// static type (malformed), or a pure virtual function of the base fixture, which has no KiCad
/// body (a limit of this harness). A call reaching a format plotter's out-of-line override runs
/// up to that deferral boundary.
void CheckCall( KIND aKind, const std::string& aName )
{
    if( !Member( aKind, aName ) )
        Fail( "call not a member: " + aName );

    if( aKind == KIND::BASE && ( aName == "get_plotter_type" || In( aName, PURE_VIRTUAL_CALLS ) ) )
        Fail( "call not available: " + aName );
}


/// One decoded call.
struct CALL
{
    std::string                                    name;
    bool                                           flag = false;
    int                                            number = 0;
    int                                            second = 0;
    unsigned                                       precision = 0;
    int64_t                                        handle = -1;
    bool                                           hasOptional = false;
    wxString                                       text;
    wxString                                       text2;
    std::vector<wxString>                          texts;
    std::optional<PAGE_INFO>                       page;
    std::vector<std::pair<PCB_LAYER_ID, wxString>> layers;
    VECTOR2I                                       point;
    BOX2I                                          box;
    COLOR4D                                        color;
};


CALL Call( const JSON& aValue )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    CALL call;
    call.name = Text( aValue, "call" );
    const std::string& n = call.name;

    if( In( n, { "get_color_mode", "render_settings", "page_settings", "get_plot_mirrored",
                 "get_current_line_width", "clear_header_lines_list", "get_layer",
                 "clear_plotted_footprints", "get_ius_per_decimil", "get_plotter_arc_low_def",
                 "get_plotter_arc_high_def", "pen_finish", "get_plot_offset_user_units",
                 "get_plot_scale", "get_plotter_type", "get_units", "get_unit_scaling",
                 "get_measurement_directive", "get_ins_units", "get_resolution",
                 "get_pixel_width", "get_pixel_height", "get_background_color", "get_antialias",
                 "get_y_axis_reversed" } ) )
    {
        Keys( aValue, { "call" } );
    }
    else if( In( n, { "set_negative", "set_color_mode", "set_plot_mirrored", "set_layer_polarity",
                      "use_x2_format", "use_x2_net_attributes", "disable_apert_macros",
                      "set_antialias", "set_y_axis_reversed" } ) )
    {
        Keys( aValue, { "call", "value" } );
        call.flag = Bool( Field( aValue, "value" ), "value" );
    }
    else if( In( n, { "set_creator", "set_title", "set_author", "set_subject",
                      "add_line_to_header" } ) )
    {
        Keys( aValue, { "call", "text" } );
        call.text = WxText( Field( aValue, "text" ), "text" );
    }
    else if( In( n, { "set_render_settings", "mark_footprint_plotted", "was_footprint_plotted",
                      "start_block", "end_block" } ) )
    {
        const char* key = In( n, { "start_block", "end_block" } ) ? "data" : "handle";
        Keys( aValue, { "call", key } );
        call.handle = Handle( Field( aValue, key ), key );
    }
    else if( n == "set_page_settings" )
    {
        Keys( aValue, { "call", "page" } );
        call.page = Page( Field( aValue, "page" ) );
    }
    else if( n == "set_layers_to_export" )
    {
        Keys( aValue, { "call", "layers" } );
        call.layers = Layers( Field( aValue, "layers" ), "layers" );
    }
    else if( In( n, { "set_layer", "set_text_mode", "set_resolution" } ) )
    {
        const char* key = n == "set_layer" ? "layer" : n == "set_text_mode" ? "mode" : "dpi";
        Keys( aValue, { "call", key } );
        call.number = Int32( Field( aValue, key ), key );
    }
    else if( n == "set_svg_coordinates_format" )
    {
        Keys( aValue, { "call", "precision" } );
        call.precision = Uint32( Field( aValue, "precision" ), "precision" );
    }
    else if( In( n, { "move_to", "line_to", "finish_to" } ) )
    {
        Keys( aValue, { "call", "pos" } );
        call.point = Point( Field( aValue, "pos" ), "pos" );
    }
    else if( n == "hyperlink_box" )
    {
        Keys( aValue, { "call", "box", "url" } );
        call.box = Box( Field( aValue, "box" ) );
        call.text = WxText( Field( aValue, "url" ), "url" );
    }
    else if( n == "hyperlink_menu" )
    {
        Keys( aValue, { "call", "box", "urls" } );
        call.box = Box( Field( aValue, "box" ) );

        for( const JSON& url : List( Field( aValue, "urls" ), "urls" ) )
            call.texts.push_back( WxText( url, "urls" ) );
    }
    else if( n == "bookmark" )
    {
        call.hasOptional = KeysOptional( aValue, { "call", "box", "name" }, "group" );
        call.box = Box( Field( aValue, "box" ) );
        call.text = WxText( Field( aValue, "name" ), "name" );

        if( call.hasOptional )
            call.text2 = WxText( Field( aValue, "group" ), "group" );
    }
    else if( n == "set_plot_bbox" )
    {
        Keys( aValue, { "call", "box" } );
        call.box = Box( Field( aValue, "box" ) );
    }
    else if( n == "set_gerber_coordinates_format" )
    {
        call.hasOptional = KeysOptional( aValue, { "call", "resolution" }, "inches" );
        call.number = Int32( Field( aValue, "resolution" ), "resolution" );

        if( call.hasOptional )
            call.flag = Bool( Field( aValue, "inches" ), "inches" );
    }
    else if( n == "set_current_line_width" )
    {
        call.hasOptional = KeysOptional( aValue, { "call", "width" }, "data" );
        call.number = Int32( Field( aValue, "width" ), "width" );

        if( call.hasOptional )
            call.handle = Handle( Field( aValue, "data" ), "data" );
    }
    else if( n == "set_dash" )
    {
        Keys( aValue, { "call", "width", "style" } );
        call.number = Int32( Field( aValue, "width" ), "width" );
        call.second = Int32( Field( aValue, "style" ), "style" );
    }
    else if( In( n, { "set_color", "set_background_color" } ) )
    {
        Keys( aValue, { "call", "color" } );
        call.color = Color( Field( aValue, "color" ) );
    }
    else if( n == "set_pixel_size" )
    {
        Keys( aValue, { "call", "width", "height" } );
        call.number = Int32( Field( aValue, "width" ), "width" );
        call.second = Int32( Field( aValue, "height" ), "height" );
    }
    else
    {
        Fail( "unknown call" );
    }

    return call;
}


std::vector<CALL> Calls( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_CALLS )
        Fail( "expected calls" );

    std::vector<CALL> calls;

    for( const JSON& item : aValue )
        calls.push_back( Call( item ) );

    return calls;
}


/// The scripted PLOTTER member, through PLOTTER&; returns its observable value. aArcDefined
/// tells whether GetPlotterArcLowDef/HighDef are defined for the fixture's m_IUsPerDecimil.
template <typename F>
JSON InvokeBase( F& aFixture, const CALL& aCall, HANDLE_POOL& aPool )
{
    PLOTTER&           p = aFixture;
    const std::string& n = aCall.name;

    if( n == "set_negative" )
        return p.SetNegative( aCall.flag ), JSON( nullptr );

    if( n == "set_color_mode" )
        return p.SetColorMode( aCall.flag ), JSON( nullptr );

    if( n == "get_color_mode" )
        return p.GetColorMode();

    if( n == "set_render_settings" )
    {
        p.SetRenderSettings( aPool.Pointer<RENDER_SETTINGS>( aCall.handle, aPool.settings ) );
        return nullptr;
    }

    if( n == "render_settings" )
        return HandleJSON( aPool.Name( p.RenderSettings(), aPool.settings ) );

    if( n == "set_page_settings" )
        return p.SetPageSettings( *aCall.page ), JSON( nullptr );

    if( n == "page_settings" )
        return PageJSON( p.PageSettings() );

    if( n == "set_plot_mirrored" )
        return p.SetPlotMirrored( aCall.flag ), JSON( nullptr );

    if( n == "get_plot_mirrored" )
        return p.GetPlotMirrored();

    if( n == "get_current_line_width" )
        return p.GetCurrentLineWidth();

    if( n == "set_creator" )
        return p.SetCreator( aCall.text ), JSON( nullptr );

    if( n == "set_title" )
        return p.SetTitle( aCall.text ), JSON( nullptr );

    if( n == "set_author" )
        return p.SetAuthor( aCall.text ), JSON( nullptr );

    if( n == "set_subject" )
        return p.SetSubject( aCall.text ), JSON( nullptr );

    if( n == "add_line_to_header" )
        return p.AddLineToHeader( aCall.text ), JSON( nullptr );

    if( n == "clear_header_lines_list" )
        return p.ClearHeaderLinesList(), JSON( nullptr );

    if( n == "set_layers_to_export" )
        return p.SetLayersToExport( aCall.layers ), JSON( nullptr );

    if( n == "get_layer" )
        return static_cast<int>( p.GetLayer() );

    if( n == "set_layer" )
        return p.SetLayer( static_cast<PCB_LAYER_ID>( aCall.number ) ), JSON( nullptr );

    if( n == "mark_footprint_plotted" )
    {
        p.MarkFootprintPlotted( aPool.Pointer<const FOOTPRINT>( aCall.handle, aPool.footprints ) );
        return nullptr;
    }

    if( n == "was_footprint_plotted" )
        return p.WasFootprintPlotted( aPool.Pointer<const FOOTPRINT>( aCall.handle, aPool.footprints ) );

    if( n == "clear_plotted_footprints" )
        return p.ClearPlottedFootprints(), JSON( nullptr );

    if( n == "get_ius_per_decimil" )
        return Bits( p.GetIUsPerDecimil() );

    if( n == "get_plotter_arc_low_def" )
    {
        if( !aFixture.ArcDefDefined( 8 ) )
            Fail( UNDEFINED );

        return p.GetPlotterArcLowDef();
    }

    if( n == "get_plotter_arc_high_def" )
    {
        if( !aFixture.ArcDefDefined( 2 ) )
            Fail( UNDEFINED );

        return p.GetPlotterArcHighDef();
    }

    if( n == "move_to" )
        return p.MoveTo( aCall.point ), JSON( nullptr );

    if( n == "line_to" )
        return p.LineTo( aCall.point ), JSON( nullptr );

    if( n == "finish_to" )
        return p.FinishTo( aCall.point ), JSON( nullptr );

    if( n == "pen_finish" )
        return p.PenFinish(), JSON( nullptr );

    if( n == "hyperlink_box" )
        return p.HyperlinkBox( aCall.box, aCall.text ), JSON( nullptr );

    if( n == "hyperlink_menu" )
        return p.HyperlinkMenu( aCall.box, aCall.texts ), JSON( nullptr );

    if( n == "bookmark" )
    {
        // Without a group, the default argument wxEmptyString of PLOTTER::Bookmark.
        if( aCall.hasOptional )
            p.Bookmark( aCall.box, aCall.text, aCall.text2 );
        else
            p.Bookmark( aCall.box, aCall.text );

        return nullptr;
    }

    if( n == "set_layer_polarity" )
        return p.SetLayerPolarity( aCall.flag ), JSON( nullptr );

    if( n == "set_text_mode" )
        return p.SetTextMode( static_cast<PLOT_TEXT_MODE>( aCall.number ) ), JSON( nullptr );

    if( n == "set_gerber_coordinates_format" )
    {
        // Without inches, the default argument aUseInches = false of PLOTTER's declaration.
        if( aCall.hasOptional )
            p.SetGerberCoordinatesFormat( aCall.number, aCall.flag );
        else
            p.SetGerberCoordinatesFormat( aCall.number );

        return nullptr;
    }

    if( n == "set_svg_coordinates_format" )
        return p.SetSvgCoordinatesFormat( aCall.precision ), JSON( nullptr );

    if( n == "set_plot_bbox" )
        return p.SetPlotBBox( aCall.box ), JSON( nullptr );

    if( n == "start_block" )
        return p.StartBlock( aPool.Pointer<void>( aCall.handle, aPool.data ) ), JSON( nullptr );

    if( n == "end_block" )
        return p.EndBlock( aPool.Pointer<void>( aCall.handle, aPool.data ) ), JSON( nullptr );

    if( n == "get_plot_offset_user_units" )
        return PointJSON( p.GetPlotOffsetUserUnits() );

    if( n == "get_plot_scale" )
        return Bits( p.GetPlotScale() );

    if( n == "get_plotter_type" )
        return static_cast<int>( p.GetPlotterType() );

    if( n == "set_current_line_width" )
    {
        // Without data, the default argument aData = nullptr.
        if( aCall.hasOptional )
            p.SetCurrentLineWidth( aCall.number, aPool.Pointer<void>( aCall.handle, aPool.data ) );
        else
            p.SetCurrentLineWidth( aCall.number );

        return nullptr;
    }

    if( n == "set_dash" )
        return p.SetDash( aCall.number, static_cast<LINE_STYLE>( aCall.second ) ), JSON( nullptr );

    if( n == "set_color" )
        return p.SetColor( aCall.color ), JSON( nullptr );

    throw std::logic_error( "decoded call has no invocation" );
}


JSON Invoke( DXF_FIXTURE& aFixture, const CALL& aCall, HANDLE_POOL& aPool )
{
    const std::string& n = aCall.name;

    if( n == "get_units" )
        return static_cast<int>( aFixture.GetUnits() );

    if( n == "get_unit_scaling" )
        return Bits( aFixture.GetUnitScaling() );

    if( n == "get_measurement_directive" )
        return aFixture.GetMeasurementDirective();

    if( n == "get_ins_units" )
        return aFixture.GetInsUnits();

    return InvokeBase( aFixture, aCall, aPool );
}


JSON Invoke( GERBER_FIXTURE& aFixture, const CALL& aCall, HANDLE_POOL& aPool )
{
    const std::string& n = aCall.name;

    if( n == "use_x2_format" )
        return aFixture.UseX2format( aCall.flag ), JSON( nullptr );

    if( n == "use_x2_net_attributes" )
        return aFixture.UseX2NetAttributes( aCall.flag ), JSON( nullptr );

    if( n == "disable_apert_macros" )
        return aFixture.DisableApertMacros( aCall.flag ), JSON( nullptr );

    return InvokeBase( aFixture, aCall, aPool );
}


JSON Invoke( PNG_FIXTURE& aFixture, const CALL& aCall, HANDLE_POOL& aPool )
{
    const std::string& n = aCall.name;

    if( n == "set_resolution" )
        return aFixture.SetResolution( aCall.number ), JSON( nullptr );

    if( n == "get_resolution" )
        return aFixture.GetResolution();

    if( n == "set_pixel_size" )
        return aFixture.SetPixelSize( aCall.number, aCall.second ), JSON( nullptr );

    if( n == "get_pixel_width" )
        return aFixture.GetPixelWidth();

    if( n == "get_pixel_height" )
        return aFixture.GetPixelHeight();

    if( n == "set_background_color" )
        return aFixture.SetBackgroundColor( aCall.color ), JSON( nullptr );

    if( n == "get_background_color" )
        return ColorJSON( aFixture.GetBackgroundColor() );

    if( n == "set_antialias" )
        return aFixture.SetAntialias( aCall.flag ), JSON( nullptr );

    if( n == "get_antialias" )
        return aFixture.GetAntialias();

    if( n == "set_y_axis_reversed" )
        return aFixture.SetYAxisReversed( aCall.flag ), JSON( nullptr );

    if( n == "get_y_axis_reversed" )
        return aFixture.GetYAxisReversed();

    return InvokeBase( aFixture, aCall, aPool );
}


JSON Invoke( FIXTURE<ORACLE_BASE>& aFixture, const CALL& aCall, HANDLE_POOL& aPool )
{
    return InvokeBase( aFixture, aCall, aPool );
}


JSON StateJSON( FIXTURE<ORACLE_BASE>& aFixture, HANDLE_POOL& aPool )
{
    return JSON{ { "base", aFixture.BaseJSON( aPool ) } };
}


JSON StateJSON( DXF_FIXTURE& aFixture, HANDLE_POOL& aPool )
{
    return JSON{ { "base", aFixture.BaseJSON( aPool ) }, { "dxf", aFixture.DxfJSON() } };
}


JSON StateJSON( GERBER_FIXTURE& aFixture, HANDLE_POOL& aPool )
{
    return JSON{ { "base", aFixture.BaseJSON( aPool ) }, { "gerber", aFixture.GerberJSON() } };
}


JSON StateJSON( PNG_FIXTURE& aFixture, HANDLE_POOL& aPool )
{
    return JSON{ { "base", aFixture.BaseJSON( aPool ) }, { "png", aFixture.PngJSON() } };
}


JSON TakePen( FIXTURE<ORACLE_BASE>& aFixture )
{
    return aFixture.TakePen();
}


template <typename F>
JSON TakePen( F& )
{
    return JSON::array();
}


template <typename F>
JSON RunCalls( F& aFixture, const std::vector<CALL>& aCalls, HANDLE_POOL& aPool )
{
    const JSON initial = StateJSON( aFixture, aPool );
    JSON       replies = JSON::array();

    for( const CALL& call : aCalls )
    {
        JSON value;

        try
        {
            value = Invoke( aFixture, call, aPool );
        }
        catch( const DEFERRED_CALL& aDeferred )
        {
            // The program ends at the deferral boundary: the call's header body ran up to the
            // out-of-line member, whose body this unit defers (Rust returns its Unported).
            JSON args = aDeferred.args;

            if( aDeferred.hasData )
                args.push_back( HandleJSON( aPool.Name( aDeferred.data, aPool.data ) ) );

            return JSON{ { "initial", initial },
                         { "calls", replies },
                         { "deferred", JSON{ { "call", call.name },
                                             { "callee", aDeferred.callee },
                                             { "args", std::move( args ) },
                                             { "state", StateJSON( aFixture, aPool ) } } } };
        }

        JSON pen = TakePen( aFixture );
        replies.push_back( JSON{ { "call", call.name },
                                 { "value", std::move( value ) },
                                 { "pen", std::move( pen ) },
                                 { "state", StateJSON( aFixture, aPool ) } } );
    }

    return JSON{ { "initial", initial }, { "calls", replies } };
}


// ---------------------------------------------------------------------------------------------
// Constants.

JSON Pairs( std::initializer_list<std::pair<const char*, int>> aPairs )
{
    JSON out = JSON::array();

    for( const auto& [name, value] : aPairs )
        out.push_back( JSON::array( { name, value } ) );

    return out;
}


#define ENUM( type, name ) { #name, static_cast<int>( type::name ) }
#define DXF_COLOR( name ) ENUM( DXF_COLOR_T, name )

JSON Constants()
{
    return JSON{
        { "plot_format",
          Pairs( { ENUM( PLOT_FORMAT, UNDEFINED ), ENUM( PLOT_FORMAT, FIRST_FORMAT ),
                   ENUM( PLOT_FORMAT, HPGL ), ENUM( PLOT_FORMAT, GERBER ),
                   ENUM( PLOT_FORMAT, POST ), ENUM( PLOT_FORMAT, DXF ), ENUM( PLOT_FORMAT, PDF ),
                   ENUM( PLOT_FORMAT, SVG ), ENUM( PLOT_FORMAT, PNG ),
                   ENUM( PLOT_FORMAT, LAST_FORMAT ) } ) },
        { "dxf_units", Pairs( { ENUM( DXF_UNITS, INCH ), ENUM( DXF_UNITS, MM ) } ) },
        { "dxf_outline_mode",
          Pairs( { ENUM( DXF_OUTLINE_MODE, SKETCH ), ENUM( DXF_OUTLINE_MODE, FILLED ) } ) },
        { "plot_text_mode",
          Pairs( { ENUM( PLOT_TEXT_MODE, STROKE ), ENUM( PLOT_TEXT_MODE, NATIVE ),
                   ENUM( PLOT_TEXT_MODE, PHANTOM ), ENUM( PLOT_TEXT_MODE, DEFAULT ) } ) },
        { "dxf_layer_output_mode",
          Pairs( { ENUM( DXF_LAYER_OUTPUT_MODE, Layer_Name ),
                   ENUM( DXF_LAYER_OUTPUT_MODE, Layer_Color_Name ),
                   ENUM( DXF_LAYER_OUTPUT_MODE, Current_Layer_Name ),
                   ENUM( DXF_LAYER_OUTPUT_MODE, Current_Layer_Color_Name ) } ) },
        { "dxf_color", Pairs( {
        DXF_COLOR( BLACK ), DXF_COLOR( RED ), DXF_COLOR( YELLOW ), DXF_COLOR( GREEN ),
        DXF_COLOR( CYAN ), DXF_COLOR( BLUE ), DXF_COLOR( MAGENTA ), DXF_COLOR( WHITE ),
        DXF_COLOR( BROWN ), DXF_COLOR( ORANGE ), DXF_COLOR( LIGHTRED ), DXF_COLOR( LIGHTYELLOW ),
        DXF_COLOR( LIGHTGREEN ), DXF_COLOR( LIGHTCYAN ), DXF_COLOR( LIGHTBLUE ),
        DXF_COLOR( LIGHTMAGENTA ), DXF_COLOR( LIGHTORANGE ), DXF_COLOR( LIGHTGRAY ),
        DXF_COLOR( DARKRED ), DXF_COLOR( DARKYELLOW ), DXF_COLOR( DARKGREEN ),
        DXF_COLOR( DARKCYAN ), DXF_COLOR( DARKBLUE ), DXF_COLOR( DARKMAGENTA ),
        DXF_COLOR( DARKBROWN ), DXF_COLOR( DARKORANGE ), DXF_COLOR( DARKGRAY ),
        DXF_COLOR( PURERED ), DXF_COLOR( PUREYELLOW ), DXF_COLOR( PUREGREEN ),
        DXF_COLOR( PURECYAN ), DXF_COLOR( PUREBLUE ), DXF_COLOR( PUREMAGENTA ),
        DXF_COLOR( PUREORANGE ), DXF_COLOR( PUREGRAY ), DXF_COLOR( REDONE ), DXF_COLOR( REDTWO ),
        DXF_COLOR( REDTHREE ), DXF_COLOR( REDFOUR ), DXF_COLOR( REDFIVE ), DXF_COLOR( REDSIX ),
        DXF_COLOR( ORANGEONE ), DXF_COLOR( ORANGETWO ), DXF_COLOR( ORANGETHREE ),
        DXF_COLOR( ORANGEFOUR ), DXF_COLOR( ORANGEFIVE ), DXF_COLOR( REDSEVEN ),
        DXF_COLOR( REDEIGHT ), DXF_COLOR( ORANGESIX ), DXF_COLOR( REDNINE ),
        DXF_COLOR( ORANGESEVEN ), DXF_COLOR( ORANGEEIGHT ), DXF_COLOR( ORANGENINE ),
        DXF_COLOR( ORANGETEN ), DXF_COLOR( ORANGEELEVEN ), DXF_COLOR( ORANGETWELVE ),
        DXF_COLOR( ORANGETHIRTEEN ), DXF_COLOR( ORANGEFOURTEEN ), DXF_COLOR( YELLOWONE ),
        DXF_COLOR( YELLOWTWO ), DXF_COLOR( YELLOWTHREE ), DXF_COLOR( YELLOWFOUR ),
        DXF_COLOR( YELLOWFIVE ), DXF_COLOR( YELLOWSIX ), DXF_COLOR( YELLOWSEVEN ),
        DXF_COLOR( YELLOWEIGHT ), DXF_COLOR( YELLOWNINE ), DXF_COLOR( YELLOWTEN ),
        DXF_COLOR( YELLOWELEVEN ), DXF_COLOR( YELLOWTWELVE ), DXF_COLOR( YELLOWTHIRTEEN ),
        DXF_COLOR( YELLOWFOURTEEN ), DXF_COLOR( GREENONE ), DXF_COLOR( GREENTWO ),
        DXF_COLOR( GREENTHREE ), DXF_COLOR( GREENFOUR ), DXF_COLOR( GREENFIVE ),
        DXF_COLOR( GREENSIX ), DXF_COLOR( GREENSEVEN ), DXF_COLOR( GREENEIGHT ),
        DXF_COLOR( GREENNINE ), DXF_COLOR( GREENTEN ), DXF_COLOR( GREENELEVEN ),
        DXF_COLOR( GREENTWELVE ), DXF_COLOR( GREENTHIRTEEN ), DXF_COLOR( GREENFOURTEEN ),
        DXF_COLOR( GREENFIFTEEN ), DXF_COLOR( GREENSIXTEEN ), DXF_COLOR( GREENSEVENTEEN ),
        DXF_COLOR( GREENEIGHTEEN ), DXF_COLOR( GREENNINETEEN ), DXF_COLOR( GREENTWENTY ),
        DXF_COLOR( GREENTWENTYONE ), DXF_COLOR( GREENTWENTYTWO ), DXF_COLOR( GREENTWENTYTHREE ),
        DXF_COLOR( GREENTWENTYFOUR ), DXF_COLOR( GREENTWENTYFIVE ), DXF_COLOR( GREENTWENTYSIX ),
        DXF_COLOR( GREENTWENTYSEVEN ), DXF_COLOR( GREENTWENTYEIGHT ),
        DXF_COLOR( GREENTWENTYNINE ), DXF_COLOR( GREENTHIRTY ), DXF_COLOR( GREENTHIRTYONE ),
        DXF_COLOR( GREENTHIRTYTWO ), DXF_COLOR( GREENTHIRTYTHREE ), DXF_COLOR( GREENTHIRTYFOUR ),
        DXF_COLOR( GREENTHIRTYFIVE ), DXF_COLOR( GREENTHIRTYSIX ), DXF_COLOR( GREENTHIRTYSEVEN ),
        DXF_COLOR( GREENTHIRTYEIGHT ), DXF_COLOR( GREENTHIRTYNINE ), DXF_COLOR( GREENFORTY ),
        DXF_COLOR( GREENFORTYONE ), DXF_COLOR( GREENFORTYTWO ), DXF_COLOR( GREENFORTYTHREE ),
        DXF_COLOR( GREENFORTYFOUR ), DXF_COLOR( GREENFORTYFIVE ), DXF_COLOR( GREENFORTYSIX ),
        DXF_COLOR( GREENFORTYSEVEN ), DXF_COLOR( GREENFORTYEIGHT ), DXF_COLOR( GREENFORTYNINE ),
        DXF_COLOR( GREENFIFTY ), DXF_COLOR( GREENFIFTYONE ), DXF_COLOR( GREENFIFTYTWO ),
        DXF_COLOR( GREENFIFTYTHREE ), DXF_COLOR( GREENFIFTYFOUR ), DXF_COLOR( GREENFIFTYFIVE ),
        DXF_COLOR( GREENFIFTYSIX ), DXF_COLOR( GREENFIFTYSEVEN ), DXF_COLOR( GREENFIFTYEIGHT ),
        DXF_COLOR( GREENFIFTYNINE ), DXF_COLOR( GREENSIXTY ), DXF_COLOR( GREENSIXTYONE ),
        DXF_COLOR( GREENSIXTYTWO ), DXF_COLOR( GREENSIXTYTHREE ), DXF_COLOR( GREENSIXTYFOUR ),
        DXF_COLOR( GREENSIXTYFIVE ), DXF_COLOR( CYANONE ), DXF_COLOR( CYANTWO ),
        DXF_COLOR( CYANTHREE ), DXF_COLOR( CYANFOUR ), DXF_COLOR( CYANFIVE ),
        DXF_COLOR( CYANSIX ), DXF_COLOR( CYANSEVEN ), DXF_COLOR( BLUEONE ), DXF_COLOR( BLUETWO ),
        DXF_COLOR( BLUETHREE ), DXF_COLOR( BLUEFOUR ), DXF_COLOR( BLUEFIVE ),
        DXF_COLOR( BLUESIX ), DXF_COLOR( BLUESEVEN ), DXF_COLOR( BLUEEIGHT ),
        DXF_COLOR( BLUENINE ), DXF_COLOR( BLUETEN ), DXF_COLOR( BLUEELEVEN ),
        DXF_COLOR( BLUETWELVE ), DXF_COLOR( BLUETHIRTEEN ), DXF_COLOR( BLUEFOURTEEN ),
        DXF_COLOR( BLUEFIFTEEN ), DXF_COLOR( BLUESIXTEEN ), DXF_COLOR( BLUESEVENTEEN ),
        DXF_COLOR( BLUEEIGHTEEN ), DXF_COLOR( BLUENINETEEN ), DXF_COLOR( BLUETWENTY ),
        DXF_COLOR( BLUETWENTYONE ), DXF_COLOR( BLUETWENTYTWO ), DXF_COLOR( BLUETWENTYTHREE ),
        DXF_COLOR( BLUETWENTYFOUR ), DXF_COLOR( BLUETWENTYFIVE ), DXF_COLOR( BLUETWENTYSIX ),
        DXF_COLOR( BLUETWENTYSEVEN ), DXF_COLOR( BLUETWENTYEIGHT ), DXF_COLOR( BLUETWENTYNINE ),
        DXF_COLOR( BLUETHIRTY ), DXF_COLOR( BLUETHIRTYONE ), DXF_COLOR( BLUETHIRTYTWO ),
        DXF_COLOR( BLUETHIRTYETHREE ), DXF_COLOR( BLUETHIRTYFOUR ), DXF_COLOR( VIOLETONE ),
        DXF_COLOR( VIOLETTWO ), DXF_COLOR( VIOLETTHREE ), DXF_COLOR( VIOLETFOUR ),
        DXF_COLOR( VIOLETFIVE ), DXF_COLOR( VIOLETSIX ), DXF_COLOR( VIOLETSEVEN ),
        DXF_COLOR( VIOLETEIGHT ), DXF_COLOR( VIOLETNINE ), DXF_COLOR( VIOLETTEN ),
        DXF_COLOR( VIOLETELEVEN ), DXF_COLOR( VIOLETTWELVE ), DXF_COLOR( VIOLETTHIRTEEN ),
        DXF_COLOR( VIOLETFOURTEEN ), DXF_COLOR( VIOLETFIFTEEN ), DXF_COLOR( VIOLETSIXTEEN ),
        DXF_COLOR( VIOLETSEVENTEEN ), DXF_COLOR( VIOLETEIGHTEEN ), DXF_COLOR( VIOLETNINETEEN ),
        DXF_COLOR( VIOLETTWENTY ), DXF_COLOR( VIOLETTWENTYONE ), DXF_COLOR( VIOLETTWENTYTWO ),
        DXF_COLOR( VIOLETTWENTYTHREE ), DXF_COLOR( VIOLETTWENTYFOUR ),
        DXF_COLOR( VIOLETTWENTYFIVE ), DXF_COLOR( VIOLETTWENTYSIX ),
        DXF_COLOR( VIOLETTWENTYSEVEN ), DXF_COLOR( VIOLETTWENTYEIGHT ),
        DXF_COLOR( VIOLETTWENTYNINE ), DXF_COLOR( VIOLETTHIRTY ), DXF_COLOR( MAGENTAONE ),
        DXF_COLOR( MAGENTATWO ), DXF_COLOR( MAGENTATHREE ), DXF_COLOR( MAGENTAFOUR ),
        DXF_COLOR( MAGENTAFIVE ), DXF_COLOR( MAGENTASIX ), DXF_COLOR( MAGENTASEVEN ),
        DXF_COLOR( MAGENTAEIGHT ), DXF_COLOR( MAGENTANINE ), DXF_COLOR( MAGENTATEN ),
        DXF_COLOR( MAGENTAELEVEN ), DXF_COLOR( MAGENTATWELVE ), DXF_COLOR( MAGENTATHIRTEEN ),
        DXF_COLOR( MAGENTAFOURTEEN ), DXF_COLOR( REDTEN ), DXF_COLOR( REDELEVEN ),
        DXF_COLOR( VIOLETTHIRTYONE ), DXF_COLOR( REDTWELVE ), DXF_COLOR( REDTHIRTEEN ),
        DXF_COLOR( REDFOURTEEN ), DXF_COLOR( REDFIFTEEN ), DXF_COLOR( REDSIXTEEN ),
        DXF_COLOR( REDSEVENTEEN ), DXF_COLOR( REDEIGHTEEN ), DXF_COLOR( REDNINETEEN ),
        DXF_COLOR( REDTWENTY ), DXF_COLOR( REDTWENTYONE ), DXF_COLOR( REDTWENTYTWO ),
        DXF_COLOR( REDTWENTYTHREE ), DXF_COLOR( REDTWENTYFOUR ), DXF_COLOR( REDTWENTYFIVE ),
        DXF_COLOR( REDTWENTYSIX ), DXF_COLOR( REDTWENTYSEVEN ), DXF_COLOR( REDTWENTYEIGHT ),
        DXF_COLOR( REDTWENTYNINE ), DXF_COLOR( REDTHIRTY ), DXF_COLOR( REDTHIRTYONE ),
        DXF_COLOR( GRAYONE ), DXF_COLOR( GRAYTWO ), DXF_COLOR( GRAYTHREE ), DXF_COLOR( GRAYFOUR ),
        DXF_COLOR( NBCOLORS )
                       } ) },
        { "dxf_color_bounds", JSON::array( { static_cast<int>( DXF_COLOR_T::BLACK ),
                                             static_cast<int>( DXF_COLOR_T::NBCOLORS ) } ) },
        { "line_style",
          Pairs( { ENUM( LINE_STYLE, DEFAULT ), ENUM( LINE_STYLE, SOLID ),
                   ENUM( LINE_STYLE, FIRST_TYPE ), ENUM( LINE_STYLE, DASH ),
                   ENUM( LINE_STYLE, DOT ), ENUM( LINE_STYLE, DASHDOT ),
                   ENUM( LINE_STYLE, DASHDOTDOT ), ENUM( LINE_STYLE, LAST_TYPE ) } ) },
        { "fill_t",
          Pairs( { ENUM( FILL_T, NO_FILL ), ENUM( FILL_T, FILLED_SHAPE ),
                   ENUM( FILL_T, FILLED_WITH_BG_BODYCOLOR ), ENUM( FILL_T, FILLED_WITH_COLOR ),
                   ENUM( FILL_T, HATCH ), ENUM( FILL_T, REVERSE_HATCH ),
                   ENUM( FILL_T, CROSS_HATCH ) } ) },
        { "page_size_type",
          Pairs( { ENUM( PAGE_SIZE_TYPE, A5 ), ENUM( PAGE_SIZE_TYPE, A4 ),
                   ENUM( PAGE_SIZE_TYPE, A3 ), ENUM( PAGE_SIZE_TYPE, A2 ),
                   ENUM( PAGE_SIZE_TYPE, A1 ), ENUM( PAGE_SIZE_TYPE, A0 ),
                   ENUM( PAGE_SIZE_TYPE, A ), ENUM( PAGE_SIZE_TYPE, B ), ENUM( PAGE_SIZE_TYPE, C ),
                   ENUM( PAGE_SIZE_TYPE, D ), ENUM( PAGE_SIZE_TYPE, E ),
                   ENUM( PAGE_SIZE_TYPE, GERBER ), ENUM( PAGE_SIZE_TYPE, USLetter ),
                   ENUM( PAGE_SIZE_TYPE, USLegal ), ENUM( PAGE_SIZE_TYPE, USLedger ),
                   ENUM( PAGE_SIZE_TYPE, User ) } ) },
        // The static const members are read as values (not odr-used).
        { "plotter", JSON{ { "do_not_set_line_width", int( PLOTTER::DO_NOT_SET_LINE_WIDTH ) },
                           { "use_default_line_width", int( PLOTTER::USE_DEFAULT_LINE_WIDTH ) },
                           { "marker_count", unsigned( PLOTTER::MARKER_COUNT ) } } },
        { "png", JSON{ { "default_dpi", int( DEFAULT_PNG_DPI ) },
                       { "min_dpi", int( MIN_PNG_DPI ) },
                       { "max_dpi", int( MAX_PNG_DPI ) } } },
        { "extensions", JSON{ { "dxf", UnitsJSON( DXF_PLOTTER::GetDefaultFileExtension() ) },
                              { "gerber", UnitsJSON( GERBER_PLOTTER::GetDefaultFileExtension() ) },
                              { "png", UnitsJSON( PNG_PLOTTER::GetDefaultFileExtension() ) } } }
    };
}

#undef DXF_COLOR
#undef ENUM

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
        if( !aFile.EndsWith( wxS( "include/plotters/plotter.h" ) ) )
            g_foreignAssertion = true;

        g_assertions->push_back( JSON{ { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one call, and only if a handler is
/// installed (wxFAIL calls wxOnAssert only then).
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


JSON PlotParams( const JSON& aCalls )
{
    if( !aCalls.is_array() || aCalls.size() > MAX_CALLS )
        Fail( "expected calls" );

    std::vector<std::string> names;

    for( const JSON& item : aCalls )
    {
        if( !item.is_string()
            || !In( item.get<std::string>(), { "get_dxf_plot_mode", "get_text_mode" } ) )
        {
            Fail( "unknown call" );
        }

        names.push_back( item.get<std::string>() );
    }

    PLOT_PARAMS        params;
    const PLOT_PARAMS& p = params;
    JSON               replies = JSON::array();

    for( const std::string& name : names )
    {
        JSON assertions = JSON::array();
        JSON value;

        if( name == "get_dxf_plot_mode" )
        {
            ASSERTION_SCOPE scope( assertions );
            value = static_cast<int>( p.GetDXFPlotMode() );
            ASSERTION_SCOPE::Check();
        }
        else
        {
            value = static_cast<int>( p.GetTextMode() );
        }

        replies.push_back( JSON{ { "call", name }, { "value", value }, { "assertions", assertions } } );
    }

    return JSON{ { "calls", replies } };
}


/// Reads the members DXF_PLOTTER's constructor body sets.
class DXF_READER : public DXF_PLOTTER
{
public:
    JSON Fields() const
    {
        return JSON{ { "text_as_lines", m_textAsLines },
                     { "current_color", ColorJSON( m_currentColor ) },
                     { "current_line_type", static_cast<int>( m_currentLineType ) },
                     { "handle", m_handle } };
    }
};


JSON run( const JSON& aInput )
{
    const std::string op = Text( aInput, "op" );

    if( op == "constants" )
    {
        Keys( aInput, { "op" } );
        return Constants();
    }

    if( op == "plot_params" )
    {
        Keys( aInput, { "op", "calls" } );
        return PlotParams( Field( aInput, "calls" ) );
    }

    if( op == "plotter" )
    {
        Keys( aInput, { "op", "kind", "state", "calls" } );
        const KIND  kind = Kind( aInput );
        const JSON& state = Field( aInput, "state" );

        if( !state.is_object() )
            Fail( "expected object" );

        const char* extra = kind == KIND::DXF      ? "dxf"
                            : kind == KIND::GERBER ? "gerber"
                            : kind == KIND::PNG    ? "png"
                                                   : nullptr;

        if( extra )
            Keys( state, { "base", extra } );
        else
            Keys( state, { "base" } );

        const BASE_IN            base = Base( Field( state, "base" ) );
        std::optional<DXF_IN>    dxf;
        std::optional<GERBER_IN> gerber;
        std::optional<PNG_PENDING> png;

        if( kind == KIND::DXF )
            dxf = Dxf( Field( state, extra ) );
        else if( kind == KIND::GERBER )
            gerber = Gerber( Field( state, extra ) );
        else if( kind == KIND::PNG )
            png = Png( Field( state, extra ) );

        const std::vector<CALL> calls = Calls( Field( aInput, "calls" ) );

        for( const CALL& call : calls )
            CheckCall( kind, call.name );

        HANDLE_POOL pool;

        switch( kind )
        {
        case KIND::BASE:
        {
            FIXTURE<ORACLE_BASE> fixture;
            fixture.LoadBase( base, pool );
            return RunCalls( fixture, calls, pool );
        }
        case KIND::DXF:
        {
            DXF_FIXTURE fixture;
            fixture.LoadBase( base, pool );
            fixture.LoadDxf( *dxf );
            return RunCalls( fixture, calls, pool );
        }
        case KIND::GERBER:
        {
            GERBER_FIXTURE fixture;
            fixture.LoadBase( base, pool );
            fixture.LoadGerber( *gerber );
            return RunCalls( fixture, calls, pool );
        }
        case KIND::PNG:
        {
            g_pngPending = *png;
            PNG_FIXTURE fixture;
            fixture.LoadBase( base, pool );
            return RunCalls( fixture, calls, pool );
        }
        }

        throw std::logic_error( "kind out of range" );
    }

    if( op == "dxf_construct" )
    {
        // The header's constructor over the stand-in PLOTTER() and SetUnits: the members its body
        // sets and the deferred callees it reaches, in order.
        Keys( aInput, { "op" } );
        g_dxfCalls.clear();
        DXF_READER dxf;
        JSON       result = dxf.Fields();
        result["deferred_calls"] = g_dxfCalls;
        return result;
    }

    if( op == "null_plotter" )
    {
        // Every member reached through a null pointer of the static type is undefined, the
        // non-virtual inline accessors and the out-of-line overrides included.
        Keys( aInput, { "op", "kind", "call" } );
        const KIND kind = Kind( aInput );
        const CALL call = Call( Field( aInput, "call" ) );

        if( !Member( kind, call.name ) )
            Fail( "call not a member: " + call.name );

        Fail( UNDEFINED );
    }

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterIncludePlottersP001( REGISTRY& aRegistry )
{
    aRegistry.Add( PLOTTERS_UNIT, "plotters/plotter.h", run );
}
} // namespace oracle
