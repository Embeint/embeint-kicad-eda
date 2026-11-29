// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned SHAPE_ARC out-of-line members (libs/kimath/src/geometry/shape_arc.cpp, unit
// libs.kimath.src.geometry.shape_arc.application.ui.p001).
//
// The adapter decodes 32-bit integer points, 64-bit integers and IEEE bit strings, calls the
// genuine shape_arc.cpp bodies in the kimath archive and encodes every observable value exactly;
// it never computes a reply itself. An arc is built from a specification, a list of calls is
// applied to it in order, and every call's reply, the final state (the private calculated
// members included, read through explicit template instantiation of member pointers) and every
// wxOnAssert call of shape_arc.cpp are returned.
//
// Before each constructor or call a guard (shape_arc_guard.h, shared with the shape header
// adapter) walks the pinned evaluation and refuses the request as "undefined shape_arc
// operation" when it would reach undefined behaviour: signed int or int64_t
// overflow, std::abs of the minimum, the negation of INT_MIN and floating-to-integer conversions
// of a NaN or of a value outside int (the implicit double -> int radius of CIRCLE and
// SHAPE_CIRCLE, SEG::Square of a double, m_width = aWidth, the seg360 count, the VECTOR2D ->
// VECTOR2I conversion of a NaN). The guards mirror the integer arithmetic of every body and of
// its seg.cpp, circle.cpp, trigo.cpp, shape_circle.h and BOX2 callees in evaluation order, as the
// accepted seg, circle, trigo and geometry header adapters do; where control flow or a later
// operand depends on a computed value, the guard takes it from the genuine function, called only
// after its own guard passed. Floating-point arithmetic, KiROUND (which saturates and logs),
// EuclideanNorm (rounded and capped), SquaredEuclideanNorm (saturating), BOX2::Inflate and
// BOX2::Contains (int64_t with clamps) are defined for every input reaching them. The
// geometry_utils.cpp callees of ConvertToPolyline are defined once their int arguments are.
// There is no verified-domain limit.
#include "registry.h"
#define SHAPE_ARC_GUARD_REFUSAL "undefined shape_arc operation"
#include "shape_arc_guard.h"
#include <geometry/circle.h>
#include <geometry/eda_angle.h>
#include <geometry/geometry_utils.h>
#include <geometry/seg.h>
#include <geometry/shape.h>
#include <geometry/shape_arc.h>
#include <geometry/shape_circle.h>
#include <geometry/shape_line_chain.h>
#include <math/box2.h>
#include <math/util.h>
#include <math/vector2d.h>
#include <trigo.h>
#include <wx/debug.h>
#include <algorithm>
#include <bit>
#include <climits>
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <iomanip>
#include <locale>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* SHAPE_ARC_UNIT = "libs.kimath.src.geometry.shape_arc.application.ui.p001";
using namespace shape_arc_guard;


// ---------------------------------------------------------------------------------------------
// SHAPE_ARC's private m_bbox (its private sliceContainsPoint is shape_arc_guard::slice).

template <typename TAG, typename TAG::TYPE MEMBER>
struct BBOX_ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};

struct BBOX_TAG
{
    using TYPE = BOX2I SHAPE_ARC::*;
    friend TYPE Get( BBOX_TAG );
};

template struct BBOX_ACCESS<BBOX_TAG, &SHAPE_ARC::m_bbox>;



// ---------------------------------------------------------------------------------------------
// Decoding and encoding.

void checkKeys( const JSON& aInput, std::initializer_list<const char*> aRequired,
                std::initializer_list<const char*> aOptional = {} )
{
    if( !aInput.is_object() )
        throw std::invalid_argument( "expected object" );
    for( const char* field : aRequired )
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [key, value] : aInput.items() )
    {
        bool known = false;
        for( const char* field : aRequired )
            known = known || key == field;
        for( const char* field : aOptional )
            known = known || key == field;
        if( !known )
            throw std::invalid_argument( "unexpected or missing field" );
    }
}


std::string readText( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aInput.at( aName ).get<std::string>();
}


bool readBool( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_boolean() )
        throw std::invalid_argument( std::string( "expected bool: " ) + aName );
    return aInput.at( aName ).get<bool>();
}


int readInt( const JSON& aValue )
{
    if( !aValue.is_number_integer() || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > INT_MAX )
        || aValue.get<int64_t>() < INT_MIN || aValue.get<int64_t>() > INT_MAX )
        throw std::invalid_argument( "integer out of range" );
    return aValue.get<int>();
}


int readInt( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return readInt( aInput.at( aName ) );
}


int64_t readI64( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    const JSON& v = aInput.at( aName );
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > uint64_t( INT64_MAX ) ) )
        throw std::invalid_argument( "integer out of range" );
    return v.get<int64_t>();
}


double readBits( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    const std::string text = aInput.at( aName ).get<std::string>();
    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( std::string( "invalid hex: " ) + aName );
    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


JSON bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


VECTOR2I readPoint( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2I( readInt( aValue[0] ), readInt( aValue[1] ) );
}


VECTOR2I readPoint( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) )
        throw std::invalid_argument( "unexpected or missing field" );
    return readPoint( aInput.at( aName ) );
}


SEG readSeg( const JSON& aInput, const char* aName )
{
    if( !aInput.contains( aName ) || !aInput.at( aName ).is_array() || aInput.at( aName ).size() != 2 )
        throw std::invalid_argument( "expected segment" );
    const VECTOR2I a = readPoint( aInput.at( aName )[0] );
    const VECTOR2I b = readPoint( aInput.at( aName )[1] );
    return SEG( a, b );
}


std::vector<VECTOR2I> readPrefill( const JSON& aInput )
{
    if( !aInput.contains( "prefill" ) || !aInput.at( "prefill" ).is_array() || aInput.at( "prefill" ).size() > 4 )
        throw std::invalid_argument( "expected prefill" );
    std::vector<VECTOR2I> out;
    for( const JSON& p : aInput.at( "prefill" ) )
        out.push_back( readPoint( p ) );
    return out;
}


JSON point( const VECTOR2I& aValue )
{
    return JSON::array( { aValue.x, aValue.y } );
}


JSON points( const std::vector<VECTOR2I>& aValues )
{
    JSON out = JSON::array();
    for( const VECTOR2I& p : aValues )
        out.push_back( point( p ) );
    return out;
}


JSON boxJson( const BOX2I& aBox )
{
    return JSON{ { "pos", point( aBox.GetPosition() ) },
                 { "size", JSON::array( { aBox.GetSize().x, aBox.GetSize().y } ) } };
}


JSON state( const SHAPE_ARC& aArc )
{
    return JSON{ { "start", point( aArc.GetP0() ) },
                 { "mid", point( aArc.GetArcMid() ) },
                 { "end", point( aArc.GetP1() ) },
                 { "width", aArc.GetWidth() },
                 { "center", point( aArc.GetCenter() ) },
                 { "radius", bits( aArc.GetRadius() ) },
                 { "bbox", boxJson( aArc.*Get( BBOX_TAG() ) ) } };
}


// ---------------------------------------------------------------------------------------------
// Construction and calls.

/// The wxOnAssert calls of shape_arc.cpp during one request, and the handler the recorder wraps.
JSON*             g_assertions = nullptr;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc, const wxString& aCond,
                      const wxString& aMsg )
{
    // kimathLogOverflow's wxFAIL_MSG (util.cpp) is the math util unit's; only shape_arc.cpp's
    // own assertion is recorded.
    if( g_assertions && aFile.EndsWith( wxS( "geometry/shape_arc.cpp" ) ) )
    {
        g_assertions->push_back( JSON{ { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one request, and only if a handler
/// is installed (wxASSERT_MSG calls wxOnAssert only then).
class ASSERTION_SCOPE
{
public:
    explicit ASSERTION_SCOPE( JSON& aCalls )
    {
        g_assertions = &aCalls;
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

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};


std::unique_ptr<SHAPE_ARC> buildArc( const JSON& aSpec )
{
    const std::string ctor = readText( aSpec, "ctor" );

    if( ctor == "default" )
    {
        checkKeys( aSpec, { "ctor" } );
        return std::make_unique<SHAPE_ARC>();
    }
    if( ctor == "three_point" )
    {
        checkKeys( aSpec, { "ctor", "start", "mid", "end", "width" } );
        const VECTOR2I start = readPoint( aSpec, "start" );
        const VECTOR2I mid = readPoint( aSpec, "mid" );
        const VECTOR2I end = readPoint( aSpec, "end" );
        const int      width = readInt( aSpec, "width" );
        guardUpdateValues( start, mid, end );
        return std::make_unique<SHAPE_ARC>( start, mid, end, width );
    }
    if( ctor == "center_angle" )
    {
        checkKeys( aSpec, { "ctor", "center", "start", "angle", "width" } );
        const VECTOR2I  center = readPoint( aSpec, "center" );
        const VECTOR2I  start = readPoint( aSpec, "start" );
        const EDA_ANGLE angle( readBits( aSpec, "angle" ), DEGREES_T );
        const int       width = readInt( aSpec, "width" );

        // RotatePoint( VECTOR2D&, ... ) and KiROUND are defined for every double.
        VECTOR2D mid = start;
        VECTOR2D end = start;
        RotatePoint( mid, VECTOR2D( center ), -angle / 2.0 );
        RotatePoint( end, VECTOR2D( center ), -angle );
        guardUpdateValues( start, KiROUND( mid ), KiROUND( end ) );
        return std::make_unique<SHAPE_ARC>( center, start, angle, width );
    }
    if( ctor == "segments" )
    {
        checkKeys( aSpec, { "ctor", "seg_a", "seg_b", "radius", "width" } );
        const SEG segA = readSeg( aSpec, "seg_a" );
        const SEG segB = readSeg( aSpec, "seg_b" );
        const int radius = readInt( aSpec, "radius" );
        const int width = readInt( aSpec, "width" );
        guardSegments( segA, segB, radius );
        return std::make_unique<SHAPE_ARC>( segA, segB, radius, width );
    }
    if( ctor == "copy" || ctor == "copy_width" )
    {
        if( ctor == "copy" )
            checkKeys( aSpec, { "ctor", "source" } );
        else
            checkKeys( aSpec, { "ctor", "source", "width" } );
        if( !aSpec.contains( "source" ) || !aSpec.at( "source" ).is_object() )
            throw std::invalid_argument( "expected object" );
        const std::unique_ptr<SHAPE_ARC> source = buildArc( aSpec.at( "source" ) );
        if( ctor == "copy" )
            return std::make_unique<SHAPE_ARC>( *source );
        return std::make_unique<SHAPE_ARC>( *source, readInt( aSpec, "width" ) );
    }
    throw std::invalid_argument( "unknown constructor" );
}


std::unique_ptr<SHAPE_ARC> buildArcField( const JSON& aCall, const char* aName )
{
    if( !aCall.contains( aName ) || !aCall.at( aName ).is_object() )
        throw std::invalid_argument( "expected object" );
    return buildArc( aCall.at( aName ) );
}


JSON collide( const SHAPE_ARC& aArc, const JSON& aCall, bool aPoint )
{
    if( aPoint )
        checkKeys( aCall, { "call", "point" }, { "clearance", "actual", "location" } );
    else
        checkKeys( aCall, { "call", "seg" }, { "clearance", "actual", "location" } );

    const VECTOR2I p = aPoint ? readPoint( aCall, "point" ) : VECTOR2I();
    const SEG      seg = aPoint ? SEG() : readSeg( aCall, "seg" );
    const bool     hasActual = aCall.contains( "actual" );
    const bool     hasLocation = aCall.contains( "location" );
    const int      clearance = aCall.contains( "clearance" ) ? readInt( aCall, "clearance" ) : 0;
    int            actual = hasActual ? readInt( aCall, "actual" ) : 0;
    VECTOR2I       location = hasLocation ? readPoint( aCall, "location" ) : VECTOR2I();

    if( aPoint )
        guardCollidePoint( aArc, p, clearance, hasActual, hasLocation );
    else
        guardCollideSeg( aArc, seg, clearance, hasActual, hasLocation );

    const bool returned = aPoint ? aArc.Collide( p, clearance, hasActual ? &actual : nullptr,
                                                 hasLocation ? &location : nullptr )
                                 : aArc.Collide( seg, clearance, hasActual ? &actual : nullptr,
                                                 hasLocation ? &location : nullptr );

    return JSON{ { "returned", returned },
                 { "actual", hasActual ? JSON( actual ) : JSON( nullptr ) },
                 { "location", hasLocation ? point( location ) : JSON( nullptr ) } };
}


JSON nearestPoints( const SHAPE_ARC& aArc, const JSON& aCall, const std::string& aKind )
{
    VECTOR2I a, b;
    int64_t  dist;
    bool     returned;

    if( aKind == "circle" )
    {
        checkKeys( aCall, { "call", "center", "radius", "a", "b", "dist" } );
        const SHAPE_CIRCLE circle( readPoint( aCall, "center" ), readInt( aCall, "radius" ) );
        a = readPoint( aCall, "a" );
        b = readPoint( aCall, "b" );
        dist = readI64( aCall, "dist" );
        guardNearestPointsCircle( aArc, circle, a, b );
        returned = aArc.NearestPoints( circle, a, b, dist );
    }
    else if( aKind == "seg" )
    {
        checkKeys( aCall, { "call", "seg", "a", "b", "dist" } );
        const SEG seg = readSeg( aCall, "seg" );
        a = readPoint( aCall, "a" );
        b = readPoint( aCall, "b" );
        dist = readI64( aCall, "dist" );
        guardNearestPointsSeg( aArc, seg, a, b );
        returned = aArc.NearestPoints( seg, a, b, dist );
    }
    else
    {
        checkKeys( aCall, { "call", "arc", "a", "b", "dist" } );
        const std::unique_ptr<SHAPE_ARC> other = buildArcField( aCall, "arc" );
        a = readPoint( aCall, "a" );
        b = readPoint( aCall, "b" );
        dist = readI64( aCall, "dist" );
        guardNearestPointsArc( aArc, *other, a, b );
        returned = aArc.NearestPoints( *other, a, b, dist );
    }

    return JSON{ { "returned", returned }, { "a", point( a ) }, { "b", point( b ) }, { "dist", dist } };
}


JSON intersect( const SHAPE_ARC& aArc, const JSON& aCall, const std::string& aKind )
{
    std::vector<VECTOR2I> buffer;
    int                   count;

    if( aKind == "line" )
    {
        checkKeys( aCall, { "call", "seg", "prefill" } );
        const SEG seg = readSeg( aCall, "seg" );
        buffer = readPrefill( aCall );

        if( seg.A != seg.B && aArc.GetRadius() < HALF_INT_MAX )
        {
            const CIRCLE circ = arcCircle( aArc.GetCenter(), aArc.GetRadius() );
            guardIntersectLine( circ, seg );
            for( const VECTOR2I& pt : circ.IntersectLine( seg ) )
                guardSlice( aArc, pt );
        }

        count = aArc.IntersectLine( seg, &buffer );
    }
    else if( aKind == "circle" )
    {
        checkKeys( aCall, { "call", "center", "radius", "prefill" } );
        const CIRCLE circle( readPoint( aCall, "center" ), readInt( aCall, "radius" ) );
        buffer = readPrefill( aCall );

        if( aArc.GetRadius() < HALF_INT_MAX )
        {
            const CIRCLE thiscirc = arcCircle( aArc.GetCenter(), aArc.GetRadius() );
            guardIntersectCircle( thiscirc, circle );
            for( const VECTOR2I& pt : thiscirc.Intersect( circle ) )
                guardSlice( aArc, pt );
        }

        count = aArc.Intersect( circle, &buffer );
    }
    else
    {
        checkKeys( aCall, { "call", "arc", "prefill" } );
        const std::unique_ptr<SHAPE_ARC> other = buildArcField( aCall, "arc" );
        buffer = readPrefill( aCall );

        if( aArc.GetRadius() < HALF_INT_MAX && other->GetRadius() < HALF_INT_MAX )
        {
            const CIRCLE thiscirc = arcCircle( aArc.GetCenter(), aArc.GetRadius() );
            const CIRCLE othercirc = arcCircle( other->GetCenter(), other->GetRadius() );
            guardIntersectCircle( thiscirc, othercirc );
            for( const VECTOR2I& pt : thiscirc.Intersect( othercirc ) )
                if( guardedSlice( aArc, pt ) )
                    guardSlice( *other, pt );
        }

        count = aArc.Intersect( *other, &buffer );
    }

    return JSON{ { "count", count }, { "buffer", points( buffer ) } };
}


JSON applyCall( std::unique_ptr<SHAPE_ARC>& aArc, const JSON& aCall )
{
    SHAPE_ARC&        arc = *aArc;
    const std::string name = readText( aCall, "call" );
    const auto        plain = [&]() { checkKeys( aCall, { "call" } ); };

    if( name == "construct_start_end_angle" )
    {
        checkKeys( aCall, { "call", "start", "end", "angle", "width" } );
        const VECTOR2I  start = readPoint( aCall, "start" );
        const VECTOR2I  end = readPoint( aCall, "end" );
        const EDA_ANGLE angle( readBits( aCall, "angle" ), DEGREES_T );
        const double    width = readBits( aCall, "width" );

        toInt( width );
        const VECTOR2D center = CalcArcCenter( start, end, angle );

        // std::clamp of a NaN between two distinct bounds breaks its ordering requirement
        // ([alg.clamp]/2), and converting it is undefined.
        if( std::isnan( center.x ) || std::isnan( center.y ) )
            undefined();

        const VECTOR2I mid = guardRotate( start, VECTOR2I( center ), -angle / 2.0 );
        guardUpdateValues( start, mid, end );
        SHAPE_ARC& result = arc.ConstructFromStartEndAngle( start, end, angle, width );
        return JSON( &result == &arc );
    }
    if( name == "construct_start_end_center" )
    {
        checkKeys( aCall, { "call", "start", "end", "center", "clockwise", "width" } );
        const VECTOR2I start = readPoint( aCall, "start" );
        const VECTOR2I end = readPoint( aCall, "end" );
        const VECTOR2I center = readPoint( aCall, "center" );
        const bool     clockwise = readBool( aCall, "clockwise" );
        const double   width = readBits( aCall, "width" );

        EDA_ANGLE startAngle( subI( start, center ) );
        EDA_ANGLE endAngle( subI( end, center ) );
        startAngle.Normalize();
        endAngle.Normalize();
        EDA_ANGLE angle = endAngle - startAngle;
        angle = clockwise ? angle.Normalize() - ANGLE_360 : angle.Normalize();

        const VECTOR2I mid = guardRotate( start, center, -angle / 2.0 );
        guardUpdateValues( start, mid, end );
        SHAPE_ARC& result = arc.ConstructFromStartEndCenter( start, end, center, clockwise, width );
        return JSON( &result == &arc );
    }
    if( name == "is_effective_line" )
    {
        plain();
        guardedEffectiveLine( arc.GetP0(), arc.GetArcMid(), arc.GetP1() );
        return JSON( arc.IsEffectiveLine() );
    }
    if( name == "collide_seg" || name == "collide_point" )
        return collide( arc, aCall, name == "collide_point" );
    if( name == "intersect_line" )
        return intersect( arc, aCall, "line" );
    if( name == "intersect_circle" )
        return intersect( arc, aCall, "circle" );
    if( name == "intersect_arc" )
        return intersect( arc, aCall, "arc" );
    if( name == "bbox" )
    {
        // A missing clearance is the default 0.
        checkKeys( aCall, { "call" }, { "clearance" } );
        return boxJson( arc.BBox( aCall.contains( "clearance" ) ? readInt( aCall, "clearance" ) : 0 ) );
    }
    if( name == "nearest_point" )
    {
        checkKeys( aCall, { "call", "point" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        const CIRCLE   fullCircle = arcCircle( arc.GetCenter(), arc.GetRadius() );
        const VECTOR2I nearestPt = guardNearOrFar( fullCircle, p, false );

        if( subI( nearestPt, arc.GetP0() ).SquaredEuclideanNorm() > 8
            && subI( nearestPt, arc.GetP1() ).SquaredEuclideanNorm() > 8 && !guardedSlice( arc, nearestPt ) )
        {
            subI( p, arc.GetP0() );
            subI( p, arc.GetP1() );
        }

        return point( arc.NearestPoint( p ) );
    }
    if( name == "nearest_points_circle" )
        return nearestPoints( arc, aCall, "circle" );
    if( name == "nearest_points_seg" )
        return nearestPoints( arc, aCall, "seg" );
    if( name == "nearest_points_arc" )
        return nearestPoints( arc, aCall, "arc" );
    if( name == "start_angle" )
        return plain(), bits( arc.GetStartAngle().AsDegrees() );
    if( name == "end_angle" )
        return plain(), bits( arc.GetEndAngle().AsDegrees() );
    if( name == "center" )
        return plain(), point( arc.GetCenter() );
    if( name == "radius" )
        return plain(), bits( arc.GetRadius() );
    if( name == "central_angle" )
    {
        plain();
        guardCentral( arc );
        return bits( arc.GetCentralAngle().AsDegrees() );
    }
    if( name == "length" )
    {
        plain();
        guardCentral( arc );
        if( arc.GetCentralAngle() == ANGLE_0 )
            subI( arc.GetP0(), arc.GetP1() );
        return bits( arc.GetLength() );
    }
    if( name == "convert_to_polyline" )
    {
        checkKeys( aCall, { "call" }, { "max_error", "actual" } );
        const int  maxError = aCall.contains( "max_error" ) ? readInt( aCall, "max_error" )
                                                            : SHAPE_ARC::DefaultAccuracyForPCB();
        const bool hasActual = aCall.contains( "actual" );
        int        actual = hasActual ? readInt( aCall, "actual" ) : 0;

        guardConvertToPolyline( arc, maxError );

        // Missing arguments are the defaults DefaultAccuracyForPCB() and nullptr.
        const SHAPE_LINE_CHAIN chain = arc.ConvertToPolyline( maxError, hasActual ? &actual : nullptr );
        std::vector<VECTOR2I> pts;
        for( int i = 0; i < chain.PointCount(); ++i )
            pts.push_back( chain.CPoint( i ) );
        return JSON{ { "points", points( pts ) },
                     { "closed", chain.IsClosed() },
                     { "width", chain.Width() },
                     { "actual", hasActual ? JSON( actual ) : JSON( nullptr ) } };
    }
    if( name == "move" )
    {
        checkKeys( aCall, { "call", "vector" } );
        const VECTOR2I v = readPoint( aCall, "vector" );
        guardUpdateValues( addI( arc.GetP0(), v ), addI( arc.GetArcMid(), v ), addI( arc.GetP1(), v ) );
        arc.Move( v );
        return nullptr;
    }
    if( name == "rotate" )
    {
        checkKeys( aCall, { "call", "angle" }, { "center" } );
        const EDA_ANGLE angle( readBits( aCall, "angle" ), DEGREES_T );
        const VECTOR2I  center = aCall.contains( "center" ) ? readPoint( aCall, "center" ) : VECTOR2I( 0, 0 );
        const VECTOR2I  start = guardRotate( arc.GetP0(), center, angle );
        const VECTOR2I  end = guardRotate( arc.GetP1(), center, angle );
        const VECTOR2I  mid = guardRotate( arc.GetArcMid(), center, angle );
        guardUpdateValues( start, mid, end );
        // A missing centre is SHAPE::Rotate's default { 0, 0 }.
        arc.Rotate( angle, center );
        return nullptr;
    }
    if( name == "mirror" )
    {
        checkKeys( aCall, { "call", "vector", "direction" } );
        const VECTOR2I    v = readPoint( aCall, "vector" );
        const std::string direction = readText( aCall, "direction" );

        if( direction != "left_right" && direction != "top_bottom" )
            throw std::invalid_argument( "unknown direction" );

        const bool leftRight = direction == "left_right";
        const auto reflect = [&]( int aC, int aV )
        {
            if( aC == INT_MIN )
                undefined();
            return I( int64_t( -aC ) + I( int64_t( 2 ) * aV ) );
        };

        VECTOR2I start = arc.GetP0(), mid = arc.GetArcMid(), end = arc.GetP1();

        if( leftRight )
        {
            start.x = reflect( start.x, v.x );
            end.x = reflect( end.x, v.x );
            mid.x = reflect( mid.x, v.x );
        }
        else
        {
            start.y = reflect( start.y, v.y );
            end.y = reflect( end.y, v.y );
            mid.y = reflect( mid.y, v.y );
        }

        guardUpdateValues( start, mid, end );
        arc.Mirror( v, leftRight ? FLIP_DIRECTION::LEFT_RIGHT : FLIP_DIRECTION::TOP_BOTTOM );
        return nullptr;
    }
    if( name == "mirror_seg" )
    {
        checkKeys( aCall, { "call", "seg" } );
        const SEG axis = readSeg( aCall, "seg" );
        guardReflectOrProject( axis, arc.GetP0(), true );
        guardReflectOrProject( axis, arc.GetP1(), true );
        guardReflectOrProject( axis, arc.GetArcMid(), true );
        guardUpdateValues( axis.ReflectPoint( arc.GetP0() ), axis.ReflectPoint( arc.GetArcMid() ),
                           axis.ReflectPoint( arc.GetP1() ) );
        arc.Mirror( axis );
        return nullptr;
    }
    if( name == "reverse" )
    {
        plain();
        arc.Reverse();
        return nullptr;
    }
    if( name == "reversed" )
    {
        plain();
        guardUpdateValues( arc.GetP1(), arc.GetArcMid(), arc.GetP0() );
        return state( arc.Reversed() );
    }
    if( name == "slice_contains_point" )
    {
        checkKeys( aCall, { "call", "point" } );
        const VECTOR2I p = readPoint( aCall, "point" );
        guardSlice( arc, p );
        return JSON( slice( arc, p ) );
    }
    if( name == "stream" )
    {
        plain();
        std::ostringstream s;
        s << arc;
        return s.str();
    }
    if( name == "clone" )
    {
        plain();
        // SHAPE_ARC::Clone (shape_arc.h) is new SHAPE_ARC( *this ), the out-of-line copy.
        const std::unique_ptr<SHAPE> copy( arc.Clone() );
        return state( static_cast<const SHAPE_ARC&>( *copy ) );
    }
    throw std::invalid_argument( "unknown call" );
}


JSON run( const JSON& aInput )
{
    checkKeys( aInput, { "arc", "calls" } );

    if( !aInput.at( "arc" ).is_object() || !aInput.at( "calls" ).is_array() || aInput.at( "calls" ).size() > 64 )
        throw std::invalid_argument( "expected arc object and calls array" );

    JSON                       assertions = JSON::array();
    ASSERTION_SCOPE            scope( assertions );
    std::unique_ptr<SHAPE_ARC> arc = buildArc( aInput.at( "arc" ) );
    JSON                       replies = JSON::array();

    for( const JSON& call : aInput.at( "calls" ) )
    {
        if( !call.is_object() )
            throw std::invalid_argument( "expected object" );
        replies.push_back( applyCall( arc, call ) );
    }

    return JSON{ { "replies", replies }, { "state", state( *arc ) }, { "assertions", assertions } };
}
} // namespace


namespace oracle
{
void RegisterShapeArcSource( REGISTRY& aRegistry )
{
    aRegistry.Add( SHAPE_ARC_UNIT, "geometry/shape_arc.cpp", run );
}
} // namespace oracle
