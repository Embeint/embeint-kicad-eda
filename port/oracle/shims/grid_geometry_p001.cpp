// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned GRID_GEOMETRY out-of-line members (libs/kimath/src/geometry/grid_geometry.cpp):
// Snap, Contains (with and without its default tolerance) and Area, called on grids built field
// by field from the request, the KIND given by its underlying int.
//
// The adapter decodes IEEE bit strings and integers and encodes every observable value exactly;
// it never computes a reply itself. Before Snap a guard evaluates the same expressions (the
// genuine GetRotated over trigo.cpp's RotatePoint, std::hypot, std::atan2, the divisions and
// std::round) and refuses the request when Snap would reach undefined behaviour: a static_cast<int>
// of a NaN or of a value whose truncation leaves the int range, the negation of INT_MIN, or a
// std::clamp whose upper bound is below its lower bound. Contains and Area are defined for every
// input.
//
// A KIND other than CARTESIAN or POLAR reaches wxFAIL_MSG, which calls wxOnAssert when a handler
// is installed. A recording handler wraps the process's handler for each operation (as the
// include/font adapter does) and the reply lists every call's line, function, condition and
// message; the handler returns, so the body continues to its return.
#include "registry.h"
#include <geometry/eda_angle.h>
#include <geometry/grid_geometry.h>
#include <math/vector2d.h>
#include <trigo.h>
#include <wx/debug.h>
#include <wx/string.h>
#include <bit>
#include <climits>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <sstream>
#include <stdexcept>
#include <string>

namespace
{
using oracle::JSON;
constexpr const char* GRID_GEOMETRY_UNIT = "libs.kimath.src.geometry.grid_geometry.application.ui.p001";


[[noreturn]] void undefined()
{
    throw std::invalid_argument( "undefined grid operation" );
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
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


int readInt( const JSON& aValue )
{
    if( !aValue.is_number_integer() || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > INT_MAX )
        || aValue.get<int64_t>() < INT_MIN || aValue.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return aValue.get<int>();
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


JSON bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


VECTOR2D readPoint( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2D( decodeBits( aValue[0] ), decodeBits( aValue[1] ) );
}


JSON point( const VECTOR2D& aValue )
{
    return JSON::array( { bits( aValue.x ), bits( aValue.y ) } );
}


// A grid: the underlying int of its KIND and the bits of every double member. priority is not
// read by the out-of-line bodies and keeps its default.
GRID_GEOMETRY readGrid( const JSON& aValue )
{
    checkKeys( aValue, { "kind", "origin", "pitch", "orientation", "extent" } );
    GRID_GEOMETRY grid;
    grid.kind = static_cast<GRID_GEOMETRY::KIND>( readInt( aValue.at( "kind" ) ) );
    grid.origin = readPoint( aValue.at( "origin" ) );
    grid.pitch = readPoint( aValue.at( "pitch" ) );
    grid.orientation = decodeBits( aValue.at( "orientation" ) );
    grid.extent = readPoint( aValue.at( "extent" ) );
    return grid;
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
        if( !aFile.EndsWith( wxS( "libs/kimath/src/geometry/grid_geometry.cpp" ) ) )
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

    /// An assertion from another source would be outside what this adapter models.
    static void Check()
    {
        if( g_foreignAssertion )
            throw std::runtime_error( "unexpected wx assertion site" );
    }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};

// ---------------------------------------------------------------------------------------------
// Snap's undefined operations.

// static_cast<int>( aValue ): defined only when the truncated value is an int.
int toInt( double aValue )
{
    if( !( aValue > -2147483649.0 && aValue < 2147483648.0 ) )
        undefined();
    return static_cast<int>( aValue );
}


// std::clamp's precondition !( hi < lo ).
void clampBounds( int aLo, int aHi )
{
    if( aHi < aLo )
        undefined();
}


void guardSnap( const GRID_GEOMETRY& aGrid, const VECTOR2D& aPoint )
{
    const VECTOR2D local =
            GetRotated( aPoint - aGrid.origin, EDA_ANGLE( -aGrid.orientation, RADIANS_T ) );

    if( aGrid.kind == GRID_GEOMETRY::KIND::POLAR )
    {
        if( aGrid.pitch.x <= 0.0 || aGrid.pitch.y <= 0.0 )
            return;

        const double r = std::hypot( local.x, local.y );
        const int    maxRIdx = toInt( aGrid.extent.x / aGrid.pitch.x );
        toInt( std::round( r / aGrid.pitch.x ) );
        clampBounds( 0, maxRIdx );
        double phi = std::atan2( local.y, local.x );

        if( phi < 0 )
            phi += 2 * M_PI;

        const int maxPIdx = toInt( aGrid.extent.y / aGrid.pitch.y );
        toInt( std::round( phi / aGrid.pitch.y ) );
        clampBounds( 0, maxPIdx );
    }
    else if( aGrid.kind == GRID_GEOMETRY::KIND::CARTESIAN )
    {
        if( aGrid.pitch.x <= 0.0 || aGrid.pitch.y <= 0.0 )
            return;

        const int nX = toInt( aGrid.extent.x / aGrid.pitch.x );
        const int nY = toInt( aGrid.extent.y / aGrid.pitch.y );
        toInt( std::round( local.x / aGrid.pitch.x ) );

        if( nX == INT_MIN )
            undefined();

        clampBounds( -nX, nX );
        toInt( std::round( local.y / aGrid.pitch.y ) );

        if( nY == INT_MIN )
            undefined();

        clampBounds( -nY, nY );
    }
}


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );
    JSON              calls = JSON::array();
    JSON              result;

    if( op == "snap" )
    {
        checkKeys( aInput, { "op", "grid", "point" } );
        const GRID_GEOMETRY grid = readGrid( aInput.at( "grid" ) );
        const VECTOR2D      p = readPoint( aInput.at( "point" ) );
        guardSnap( grid, p );
        ASSERTION_SCOPE scope( calls );
        result = JSON{ { "point", point( grid.Snap( p ) ) } };
    }
    else if( op == "contains" || op == "contains_default" )
    {
        const bool defaulted = op == "contains_default";

        if( defaulted )
            checkKeys( aInput, { "op", "grid", "point" } );
        else
            checkKeys( aInput, { "op", "grid", "point", "tolerance" } );

        const GRID_GEOMETRY grid = readGrid( aInput.at( "grid" ) );
        const VECTOR2D      p = readPoint( aInput.at( "point" ) );
        const double        tolerance = defaulted ? 0.0 : decodeBits( aInput.at( "tolerance" ) );
        ASSERTION_SCOPE     scope( calls );
        const bool          value = defaulted ? grid.Contains( p ) : grid.Contains( p, tolerance );
        result = JSON{ { "value", value } };
    }
    else if( op == "area" )
    {
        checkKeys( aInput, { "op", "grid" } );
        const GRID_GEOMETRY grid = readGrid( aInput.at( "grid" ) );
        ASSERTION_SCOPE     scope( calls );
        result = JSON{ { "area", bits( grid.Area() ) } };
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
void RegisterGridGeometry( REGISTRY& aRegistry )
{
    aRegistry.Add( GRID_GEOMETRY_UNIT, "geometry/grid_geometry.cpp", run );
}
} // namespace oracle
