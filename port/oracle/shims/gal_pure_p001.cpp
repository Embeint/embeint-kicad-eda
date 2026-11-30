// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.gal.application.pure.p001: the pinned include/gal headers
// bitmap_texture.h, compositor.h, cursors.h, definitions.h, gal.h, gal_display_options.h and
// gal_print.h, included unchanged.
//
// - "constants": BITMAP_CACHE_MAX_BYTES, MAX_LAYERS_FOR_VIEW and every enumerator of
//   RENDER_TARGET, KICURSOR, GRID_STYLE, GAL_ANTIALIASING_MODE, GRID_SNAPPING and
//   CROSS_HAIR_MODE.
// - "enum": static_cast of an int to one of those enumerations, its value read back and the
//   enumerator it equals (if any). RENDER_TARGET, an unscoped enumeration without a fixed
//   underlying type, only has the values 0..7; any other value is refused as undefined before
//   the cast. The scoped enumerations have the underlying type int and take every int.
// - "compositor": constructs a TEST_COMPOSITOR, a COMPOSITOR subclass whose overrides record
//   their calls (the toolkit host), reads the protected m_width / m_height its COMPOSITOR()
//   left, runs a program of steps (the pure virtual members called through COMPOSITOR*, and
//   reads and writes of the protected members through the subclass), then deletes it through
//   COMPOSITOR*, which the virtual destructor dispatches to ~TEST_COMPOSITOR (recorded).
// - "display_options": constructs a genuine GAL_DISPLAY_OPTIONS (its constructor comes from
//   the pinned common/gal/gal_display_options.cpp, gal-display-options-reference), assigns
//   every public member from the request, runs SetCursorMode / GetCursorMode / member
//   snapshots, and deletes it through GAL_DISPLAY_OPTIONS*. The Rust port defers the
//   constructor to common.gal.application.ui.p001 and builds the same object from the assigned
//   members, so the reply depends only on the assignments and the inline members.
// - "observer": constructs a TEST_OBSERVER (a GAL_DISPLAY_OPTIONS_OBSERVER subclass) and
//   destroys it; its destructor (recorded) runs before the base's empty one.
// - "print": constructs a TEST_GAL_PRINT that owns a TEST_PRINT_CONTEXT or none, runs a
//   program of GAL_PRINT and PRINT_CONTEXT pure virtual calls through the base pointers (each
//   recorded, replies scripted by the step), then deletes it through GAL_PRINT*: its destructor
//   (recorded) runs, then its owned context is deleted through PRINT_CONTEXT* (recorded).
//   Calling a PRINT_CONTEXT member when GetPrintCtx() returned nullptr is undefined and
//   refused.
// - "cursor_default": calls GetCursor( aCursor ) on reference/gal_pure_cursor_probe.cpp's
//   renamed copy of CURSOR_STORE, whose recording GetCursor reports the default aHiDPI.
//
// Doubles are their IEEE bits as 16 lower-case hex digits; a colour is the bits of r, g, b, a
// assigned to a default COLOR4D's public members. rust/kicad-gal-pure-shim mirrors this file's
// validation order and messages.
#include "registry.h"
#include <gal/color4d.h>
#include <math/vector2d.h>
#include <memory>
#include <gal/bitmap_texture.h>
#include <gal/compositor.h>
#include <gal/cursors.h>
#include <gal/definitions.h>
#include <gal/gal.h>
#include <gal/gal_display_options.h>
#include <gal/gal_print.h>
#include "reference/gal_pure_cursor_probe.h"
#include <bit>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

namespace
{
using oracle::JSON;

constexpr const char* GAL_PURE_UNIT = "include.gal.application.pure.p001";
constexpr size_t      LIMIT = 4096;
constexpr const char* UNDEFINED = "undefined gal operation";

[[noreturn]] void refuse( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


void checkKeys( const JSON& aValue, std::initializer_list<const char*> aKeys )
{
    if( aValue.size() != aKeys.size() )
        refuse( "unexpected or missing field" );

    for( const char* key : aKeys )
        if( !aValue.contains( key ) )
            refuse( "unexpected or missing field" );
}


const JSON& field( const JSON& aValue, const char* aKey )
{
    if( !aValue.contains( aKey ) )
        refuse( "unexpected or missing field" );

    return aValue.at( aKey );
}


const JSON& object( const JSON& aValue )
{
    if( !aValue.is_object() )
        refuse( "expected object" );

    return aValue;
}


std::string readOp( const JSON& aValue )
{
    if( !aValue.contains( "op" ) || !aValue.at( "op" ).is_string() )
        refuse( "expected op string" );

    return aValue.at( "op" ).get<std::string>();
}


bool isInt64( const JSON& aValue )
{
    if( !aValue.is_number_integer() )
        return false;

    return !aValue.is_number_unsigned() || aValue.get<uint64_t>() <= uint64_t( INT64_MAX );
}


int readInt( const JSON& aValue )
{
    if( !isInt64( aValue ) )
        refuse( "integer out of range" );

    const int64_t n = aValue.get<int64_t>();

    if( n < INT_MIN || n > INT_MAX )
        refuse( "integer out of range" );

    return int( n );
}


unsigned int readUnsigned( const JSON& aValue )
{
    if( !isInt64( aValue ) )
        refuse( "integer out of range" );

    const int64_t n = aValue.get<int64_t>();

    if( n < 0 || n > int64_t( UINT_MAX ) )
        refuse( "integer out of range" );

    return static_cast<unsigned int>( n );
}


bool readBool( const JSON& aValue )
{
    if( !aValue.is_boolean() )
        refuse( "expected bool" );

    return aValue.get<bool>();
}


const JSON& array( const JSON& aValue )
{
    if( !aValue.is_array() )
        refuse( "expected array" );

    return aValue;
}


double decodeBits( const JSON& aValue )
{
    if( !aValue.is_string() )
        refuse( "expected hex" );

    const std::string text = aValue.get<std::string>();

    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        refuse( "invalid hex" );

    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


JSON bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


const JSON& readSteps( const JSON& aValue )
{
    const JSON& steps = array( aValue );

    if( steps.size() > LIMIT )
        refuse( "too many steps" );

    return steps;
}


VECTOR2D readSize( const JSON& aValue )
{
    const JSON& v = array( aValue );

    if( v.size() != 2 )
        refuse( "expected two components" );

    const double x = decodeBits( v[0] );
    const double y = decodeBits( v[1] );
    return VECTOR2D( x, y );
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


// ---------------------------------------------------------------------------------------------
// Enumerations.

struct NAMED
{
    const char* name;
    int         value;
};


const std::vector<NAMED>& enumerators( const std::string& aEnum )
{
    using namespace KIGFX;
    static const std::vector<NAMED> renderTarget = {
        { "TARGET_CACHED", TARGET_CACHED },     { "TARGET_NONCACHED", TARGET_NONCACHED },
        { "TARGET_OVERLAY", TARGET_OVERLAY },   { "TARGET_TEMP", TARGET_TEMP },
        { "TARGETS_NUMBER", TARGETS_NUMBER } };
#define K( n ) { #n, static_cast<int>( KICURSOR::n ) }
    static const std::vector<NAMED> kicursor = {
        K( DEFAULT ), K( ARROW ), K( ARROW64 ), K( MOVING ), K( MOVING64 ), K( WARNING ),
        K( WARNING64 ), K( PENCIL ), K( PENCIL64 ), K( REMOVE ), K( REMOVE64 ), K( HAND ),
        K( HAND64 ), K( BULLSEYE ), K( BULLSEYE64 ), K( VOLTAGE_PROBE ), K( VOLTAGE_PROBE64 ),
        K( CURRENT_PROBE ), K( CURRENT_PROBE64 ), K( TUNE ), K( TUNE64 ), K( TEXT ), K( TEXT64 ),
        K( MEASURE ), K( MEASURE64 ), K( ADD ), K( ADD64 ), K( SUBTRACT ), K( SUBTRACT64 ),
        K( XOR ), K( XOR64 ), K( ZOOM_IN ), K( ZOOM_IN64 ), K( ZOOM_OUT ), K( ZOOM_OUT64 ),
        K( LABEL_NET ), K( LABEL_NET64 ), K( LABEL_GLOBAL ), K( LABEL_GLOBAL64 ), K( COMPONENT ),
        K( COMPONENT64 ), K( SELECT_WINDOW ), K( SELECT_WINDOW64 ), K( SELECT_LASSO ),
        K( SELECT_LASSO64 ), K( LINE_BUS ), K( LINE_BUS64 ), K( LINE_GRAPHIC ),
        K( LINE_GRAPHIC64 ), K( LINE_WIRE ), K( LINE_WIRE64 ), K( LABEL_HIER ),
        K( LABEL_HIER64 ), K( PLACE ), K( PLACE64 ) };
#undef K
#define E( t, n ) { #n, static_cast<int>( t::n ) }
    static const std::vector<NAMED> gridStyle = { E( GRID_STYLE, DOTS ), E( GRID_STYLE, LINES ),
                                                  E( GRID_STYLE, SMALL_CROSS ) };
    static const std::vector<NAMED> antialiasing = { E( GAL_ANTIALIASING_MODE, AA_NONE ),
                                                     E( GAL_ANTIALIASING_MODE, AA_FAST ),
                                                     E( GAL_ANTIALIASING_MODE, AA_HIGHQUALITY ) };
    static const std::vector<NAMED> snapping = { E( GRID_SNAPPING, ALWAYS ),
                                                 E( GRID_SNAPPING, WITH_GRID ),
                                                 E( GRID_SNAPPING, NEVER ) };
    static const std::vector<NAMED> crossHair = { E( CROSS_HAIR_MODE, SMALL_CROSS ),
                                                  E( CROSS_HAIR_MODE, FULLSCREEN_CROSS ),
                                                  E( CROSS_HAIR_MODE, FULLSCREEN_DIAGONAL ) };
#undef E

    if( aEnum == "RENDER_TARGET" )
        return renderTarget;
    if( aEnum == "KICURSOR" )
        return kicursor;
    if( aEnum == "GRID_STYLE" )
        return gridStyle;
    if( aEnum == "GAL_ANTIALIASING_MODE" )
        return antialiasing;
    if( aEnum == "GRID_SNAPPING" )
        return snapping;
    if( aEnum == "CROSS_HAIR_MODE" )
        return crossHair;

    refuse( "unknown enumeration" );
}


JSON constants()
{
    JSON enums = JSON::object();

    for( const char* name : { "RENDER_TARGET", "KICURSOR", "GRID_STYLE", "GAL_ANTIALIASING_MODE",
                              "GRID_SNAPPING", "CROSS_HAIR_MODE" } )
    {
        JSON values = JSON::object();

        for( const NAMED& e : enumerators( name ) )
            values[e.name] = e.value;

        enums[name] = values;
    }

    return JSON{ { "bitmap_cache_max_bytes", KIGFX::BITMAP_CACHE_MAX_BYTES },
                 { "max_layers_for_view", MAX_LAYERS_FOR_VIEW },
                 { "enums", enums } };
}


// The value an enumeration holds after static_cast<E>( aValue ), read back as int.
template <typename E>
int roundTrip( int aValue )
{
    const E e = static_cast<E>( aValue );
    return static_cast<int>( e );
}


JSON runEnum( const JSON& aInput )
{
    checkKeys( aInput, { "op", "enum", "value" } );
    const JSON& nameValue = field( aInput, "enum" );

    if( !nameValue.is_string() )
        refuse( "expected enumeration name" );

    const std::string        name = nameValue.get<std::string>();
    const std::vector<NAMED>& named = enumerators( name );
    const int                value = readInt( field( aInput, "value" ) );
    int                      result = 0;

    if( name == "RENDER_TARGET" )
    {
        if( value < 0 || value > 7 )
            refuse( UNDEFINED );

        result = roundTrip<KIGFX::RENDER_TARGET>( value );
    }
    else if( name == "KICURSOR" )
        result = roundTrip<KICURSOR>( value );
    else if( name == "GRID_STYLE" )
        result = roundTrip<KIGFX::GRID_STYLE>( value );
    else if( name == "GAL_ANTIALIASING_MODE" )
        result = roundTrip<KIGFX::GAL_ANTIALIASING_MODE>( value );
    else if( name == "GRID_SNAPPING" )
        result = roundTrip<KIGFX::GRID_SNAPPING>( value );
    else
        result = roundTrip<KIGFX::CROSS_HAIR_MODE>( value );

    JSON match = nullptr;

    for( const NAMED& e : named )
    {
        if( e.value == result )
        {
            match = e.name;
            break;
        }
    }

    return JSON{ { "value", result }, { "named", match } };
}


// ---------------------------------------------------------------------------------------------
// COMPOSITOR.

class TEST_COMPOSITOR : public KIGFX::COMPOSITOR
{
public:
    explicit TEST_COMPOSITOR( JSON* aCalls ) : m_calls( aCalls ) {}

    ~TEST_COMPOSITOR() override { m_calls->push_back( JSON::array( { "~TEST_COMPOSITOR" } ) ); }

    void Initialize() override { m_calls->push_back( JSON::array( { "initialize" } ) ); }

    void Resize( unsigned int aWidth, unsigned int aHeight ) override
    {
        m_calls->push_back( JSON::array( { "resize", aWidth, aHeight } ) );
    }

    unsigned int CreateBuffer() override
    {
        m_calls->push_back( JSON::array( { "create_buffer" } ) );
        return m_reply;
    }

    unsigned int GetBuffer() const override
    {
        m_calls->push_back( JSON::array( { "get_buffer" } ) );
        return m_reply;
    }

    void SetBuffer( unsigned int aBufferHandle ) override
    {
        m_calls->push_back( JSON::array( { "set_buffer", aBufferHandle } ) );
    }

    void ClearBuffer( const KIGFX::COLOR4D& aColor ) override
    {
        m_calls->push_back( JSON::array( { "clear_buffer", bits( aColor.r ), bits( aColor.g ),
                                           bits( aColor.b ), bits( aColor.a ) } ) );
    }

    void Begin() override { m_calls->push_back( JSON::array( { "begin" } ) ); }

    void DrawBuffer( unsigned int aBufferHandle ) override
    {
        m_calls->push_back( JSON::array( { "draw_buffer", aBufferHandle } ) );
    }

    void Present() override { m_calls->push_back( JSON::array( { "present" } ) ); }

    JSON Size() const { return JSON::array( { m_width, m_height } ); }

    void SetSize( unsigned int aWidth, unsigned int aHeight )
    {
        m_width = aWidth;
        m_height = aHeight;
    }

    unsigned int m_reply = 0;

private:
    JSON* m_calls;
};


JSON runCompositor( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    const JSON& steps = readSteps( field( aInput, "steps" ) );
    JSON        calls = JSON::array();
    JSON        out = JSON::array();

    std::unique_ptr<TEST_COMPOSITOR> test = std::make_unique<TEST_COMPOSITOR>( &calls );
    const JSON                       initial = test->Size();
    KIGFX::COMPOSITOR*               base = test.get();

    for( const JSON& rawStep : steps )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( op == "size" )
        {
            checkKeys( step, { "op" } );
            out.push_back( test->Size() );
        }
        else if( op == "set_size" )
        {
            checkKeys( step, { "op", "width", "height" } );
            const unsigned int w = readUnsigned( field( step, "width" ) );
            const unsigned int h = readUnsigned( field( step, "height" ) );
            test->SetSize( w, h );
            out.push_back( nullptr );
        }
        else if( op == "initialize" || op == "begin" || op == "present" )
        {
            checkKeys( step, { "op" } );

            if( op == "initialize" )
                base->Initialize();
            else if( op == "begin" )
                base->Begin();
            else
                base->Present();

            out.push_back( nullptr );
        }
        else if( op == "resize" )
        {
            checkKeys( step, { "op", "width", "height" } );
            const unsigned int w = readUnsigned( field( step, "width" ) );
            const unsigned int h = readUnsigned( field( step, "height" ) );
            base->Resize( w, h );
            out.push_back( nullptr );
        }
        else if( op == "create_buffer" || op == "get_buffer" )
        {
            checkKeys( step, { "op", "reply" } );
            test->m_reply = readUnsigned( field( step, "reply" ) );
            const KIGFX::COMPOSITOR* constBase = base;
            out.push_back( op == "create_buffer" ? base->CreateBuffer()
                                                 : constBase->GetBuffer() );
        }
        else if( op == "set_buffer" || op == "draw_buffer" )
        {
            checkKeys( step, { "op", "handle" } );
            const unsigned int handle = readUnsigned( field( step, "handle" ) );

            if( op == "set_buffer" )
                base->SetBuffer( handle );
            else
                base->DrawBuffer( handle );

            out.push_back( nullptr );
        }
        else if( op == "clear_buffer" )
        {
            checkKeys( step, { "op", "color" } );
            const KIGFX::COLOR4D color = readColor( field( step, "color" ) );
            base->ClearBuffer( color );
            out.push_back( nullptr );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    // delete through COMPOSITOR*: the virtual destructor reaches ~TEST_COMPOSITOR.
    (void) test.release();
    delete base;
    return JSON{ { "initial", initial }, { "steps", out }, { "calls", calls } };
}


// ---------------------------------------------------------------------------------------------
// GAL_DISPLAY_OPTIONS.

JSON snapshot( const KIGFX::GAL_DISPLAY_OPTIONS& aOptions )
{
    return JSON{ { "antialiasing_mode", static_cast<int>( aOptions.antialiasing_mode ) },
                 { "grid_style", static_cast<int>( aOptions.m_gridStyle ) },
                 { "grid_snapping", static_cast<int>( aOptions.m_gridSnapping ) },
                 { "grid_line_width", bits( aOptions.m_gridLineWidth ) },
                 { "grid_min_spacing", bits( aOptions.m_gridMinSpacing ) },
                 { "grid_show_major", aOptions.m_gridShowMajor },
                 { "axes_enabled", aOptions.m_axesEnabled },
                 { "cross_hair_mode", static_cast<int>( aOptions.m_crossHairMode ) },
                 { "force_display_cursor", aOptions.m_forceDisplayCursor },
                 { "scale_factor", bits( aOptions.m_scaleFactor ) } };
}


JSON runDisplayOptions( const JSON& aInput )
{
    using namespace KIGFX;
    checkKeys( aInput, { "op", "members", "steps" } );
    const JSON& m = object( field( aInput, "members" ) );
    checkKeys( m, { "antialiasing_mode", "grid_style", "grid_snapping", "grid_line_width",
                    "grid_min_spacing", "grid_show_major", "axes_enabled", "cross_hair_mode",
                    "force_display_cursor", "scale_factor" } );

    // Every member is read before the object is built.
    const int    antialiasing = readInt( m.at( "antialiasing_mode" ) );
    const int    gridStyle = readInt( m.at( "grid_style" ) );
    const int    gridSnapping = readInt( m.at( "grid_snapping" ) );
    const double gridLineWidth = decodeBits( m.at( "grid_line_width" ) );
    const double gridMinSpacing = decodeBits( m.at( "grid_min_spacing" ) );
    const bool   gridShowMajor = readBool( m.at( "grid_show_major" ) );
    const bool   axesEnabled = readBool( m.at( "axes_enabled" ) );
    const int    crossHair = readInt( m.at( "cross_hair_mode" ) );
    const bool   forceCursor = readBool( m.at( "force_display_cursor" ) );
    const double scaleFactor = decodeBits( m.at( "scale_factor" ) );
    const JSON&  steps = readSteps( field( aInput, "steps" ) );

    std::unique_ptr<GAL_DISPLAY_OPTIONS> options = std::make_unique<GAL_DISPLAY_OPTIONS>();
    options->antialiasing_mode = static_cast<GAL_ANTIALIASING_MODE>( antialiasing );
    options->m_gridStyle = static_cast<GRID_STYLE>( gridStyle );
    options->m_gridSnapping = static_cast<GRID_SNAPPING>( gridSnapping );
    options->m_gridLineWidth = gridLineWidth;
    options->m_gridMinSpacing = gridMinSpacing;
    options->m_gridShowMajor = gridShowMajor;
    options->m_axesEnabled = axesEnabled;
    options->m_crossHairMode = static_cast<CROSS_HAIR_MODE>( crossHair );
    options->m_forceDisplayCursor = forceCursor;
    options->m_scaleFactor = scaleFactor;

    JSON out = JSON::array();

    for( const JSON& rawStep : steps )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( op == "set_cursor_mode" )
        {
            checkKeys( step, { "op", "mode" } );
            options->SetCursorMode( static_cast<CROSS_HAIR_MODE>( readInt( field( step, "mode" ) ) ) );
            out.push_back( nullptr );
        }
        else if( op == "get_cursor_mode" )
        {
            checkKeys( step, { "op" } );
            const GAL_DISPLAY_OPTIONS& constOptions = *options;
            out.push_back( static_cast<int>( constOptions.GetCursorMode() ) );
        }
        else if( op == "snapshot" )
        {
            checkKeys( step, { "op" } );
            out.push_back( snapshot( *options ) );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    const JSON final = snapshot( *options );
    options.reset();
    return JSON{ { "steps", out }, { "members", final } };
}


class TEST_OBSERVER : public KIGFX::GAL_DISPLAY_OPTIONS_OBSERVER
{
public:
    explicit TEST_OBSERVER( JSON* aCalls ) : m_calls( aCalls ) {}

    ~TEST_OBSERVER() override { m_calls->push_back( JSON::array( { "~TEST_OBSERVER" } ) ); }

    void OnGalDisplayOptionsChanged( const KIGFX::GAL_DISPLAY_OPTIONS& ) override
    {
        m_calls->push_back( JSON::array( { "on_gal_display_options_changed" } ) );
    }

private:
    JSON* m_calls;
};


JSON runObserver( const JSON& aInput )
{
    checkKeys( aInput, { "op" } );
    JSON calls = JSON::array();
    delete new TEST_OBSERVER( &calls );
    return JSON{ { "calls", calls } };
}


// ---------------------------------------------------------------------------------------------
// GAL_PRINT and PRINT_CONTEXT.

class TEST_PRINT_CONTEXT : public KIGFX::PRINT_CONTEXT
{
public:
    explicit TEST_PRINT_CONTEXT( JSON* aCalls ) : m_calls( aCalls ) {}

    ~TEST_PRINT_CONTEXT() override
    {
        m_calls->push_back( JSON::array( { "~TEST_PRINT_CONTEXT" } ) );
    }

    double GetNativeDPI() const override
    {
        m_calls->push_back( JSON::array( { "get_native_dpi" } ) );
        return m_dpi;
    }

    bool HasNativeLandscapeRotation() const override
    {
        m_calls->push_back( JSON::array( { "has_native_landscape_rotation" } ) );
        return m_rotation;
    }

    double m_dpi = 0.0;
    bool   m_rotation = false;

private:
    JSON* m_calls;
};


class TEST_GAL_PRINT : public KIGFX::GAL_PRINT
{
public:
    TEST_GAL_PRINT( JSON* aCalls, bool aContext ) : m_calls( aCalls )
    {
        if( aContext )
        {
            m_testContext = new TEST_PRINT_CONTEXT( aCalls );
            m_context.reset( m_testContext );
        }
    }

    ~TEST_GAL_PRINT() override { m_calls->push_back( JSON::array( { "~TEST_GAL_PRINT" } ) ); }

    KIGFX::GAL* GetGAL() override
    {
        m_calls->push_back( JSON::array( { "get_gal" } ) );
        return nullptr;
    }

    KIGFX::PRINT_CONTEXT* GetPrintCtx() const override
    {
        m_calls->push_back( JSON::array( { "get_print_ctx" } ) );
        return m_context.get();
    }

    void SetNativePaperSize( const VECTOR2D& aSize, bool aRotateIfLandscape ) override
    {
        m_calls->push_back( JSON::array( { "set_native_paper_size", bits( aSize.x ),
                                           bits( aSize.y ), aRotateIfLandscape } ) );
    }

    void SetSheetSize( const VECTOR2D& aSize ) override
    {
        m_calls->push_back( JSON::array( { "set_sheet_size", bits( aSize.x ), bits( aSize.y ) } ) );
    }

    TEST_PRINT_CONTEXT* m_testContext = nullptr;

private:
    JSON*                                 m_calls;
    std::unique_ptr<KIGFX::PRINT_CONTEXT> m_context;
};


JSON runPrint( const JSON& aInput )
{
    checkKeys( aInput, { "op", "context", "steps" } );
    const bool  context = readBool( field( aInput, "context" ) );
    const JSON& steps = readSteps( field( aInput, "steps" ) );
    JSON        calls = JSON::array();
    JSON        out = JSON::array();

    TEST_GAL_PRINT*                  test = new TEST_GAL_PRINT( &calls, context );
    std::unique_ptr<KIGFX::GAL_PRINT> print( test );

    for( const JSON& rawStep : steps )
    {
        const JSON&       step = object( rawStep );
        const std::string op = readOp( step );

        if( op == "get_gal" )
        {
            checkKeys( step, { "op" } );
            out.push_back( print->GetGAL() == nullptr ? JSON( nullptr ) : JSON( "gal" ) );
        }
        else if( op == "get_print_ctx" )
        {
            checkKeys( step, { "op" } );
            const KIGFX::GAL_PRINT& constPrint = *print;
            out.push_back( constPrint.GetPrintCtx() != nullptr );
        }
        else if( op == "get_native_dpi" )
        {
            checkKeys( step, { "op", "reply" } );
            const double reply = decodeBits( field( step, "reply" ) );
            const KIGFX::PRINT_CONTEXT* ctx = print->GetPrintCtx();

            if( !ctx )
                refuse( UNDEFINED );

            test->m_testContext->m_dpi = reply;
            out.push_back( bits( ctx->GetNativeDPI() ) );
        }
        else if( op == "has_native_landscape_rotation" )
        {
            checkKeys( step, { "op", "reply" } );
            const bool reply = readBool( field( step, "reply" ) );
            const KIGFX::PRINT_CONTEXT* ctx = print->GetPrintCtx();

            if( !ctx )
                refuse( UNDEFINED );

            test->m_testContext->m_rotation = reply;
            out.push_back( ctx->HasNativeLandscapeRotation() );
        }
        else if( op == "set_native_paper_size" )
        {
            checkKeys( step, { "op", "size", "rotate" } );
            const VECTOR2D size = readSize( field( step, "size" ) );
            const bool     rotate = readBool( field( step, "rotate" ) );
            print->SetNativePaperSize( size, rotate );
            out.push_back( nullptr );
        }
        else if( op == "set_sheet_size" )
        {
            checkKeys( step, { "op", "size" } );
            const VECTOR2D size = readSize( field( step, "size" ) );
            print->SetSheetSize( size );
            out.push_back( nullptr );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    // delete through GAL_PRINT*: ~TEST_GAL_PRINT, then its context through PRINT_CONTEXT*.
    print.reset();
    return JSON{ { "steps", out }, { "calls", calls } };
}


JSON runCursorDefault( const JSON& aInput )
{
    checkKeys( aInput, { "op", "cursor" } );
    const int                  cursor = readInt( field( aInput, "cursor" ) );
    const GAL_PURE_CURSOR_CALL call = GalPureProbeGetCursorDefault( static_cast<KICURSOR>( cursor ) );
    return JSON{ { "cursor", call.cursor }, { "hidpi", call.hidpi }, { "calls", call.calls } };
}


JSON run( const JSON& aInput )
{
    const JSON&       input = object( aInput );
    const std::string op = readOp( input );

    if( op == "constants" )
    {
        checkKeys( input, { "op" } );
        return constants();
    }

    if( op == "enum" )
        return runEnum( input );

    if( op == "compositor" )
        return runCompositor( input );

    if( op == "display_options" )
        return runDisplayOptions( input );

    if( op == "observer" )
        return runObserver( input );

    if( op == "print" )
        return runPrint( input );

    if( op == "cursor_default" )
        return runCursorDefault( input );

    refuse( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterGalPureP001( REGISTRY& aRegistry )
{
    aRegistry.Add( GAL_PURE_UNIT, "gal/definitions.h", run );
}
} // namespace oracle
