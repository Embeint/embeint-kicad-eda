// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned TRANSFORM_TRS out-of-line members (libs/kimath/src/geometry/transform_trs.cpp),
// called on transforms built with the pinned inline transform_trs.h constructors.
//
// The adapter decodes 32-bit integer points, angles as the IEEE bits of their value in degrees
// and IEEE bit strings, and encodes every observable value exactly; it never computes a reply
// itself. The only undefined operation of these bodies is RescaleAround's int difference
// m_translate - aFixedPoint, which a guard refuses before the call. A KiROUND that saturates
// logs through kimathLogOverflow and returns the saturated value, which this adapter reports;
// it is registered through kimath_log::Logged, so such a reply also carries the wxOnAssert calls
// util.cpp made, in call order ("kimath_log"). The RescaleAround guard evaluates no pinned body,
// so nothing is paused.
#include "kimath_log.h"
#include "registry.h"
#include <geometry/eda_angle.h>
#include <geometry/transform_trs.h>
#include <math/vector2d.h>
#include <bit>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <locale>
#include <sstream>
#include <stdexcept>
#include <string>

namespace
{
using oracle::JSON;
constexpr const char* TRANSFORM_TRS_UNIT = "libs.kimath.src.geometry.transform_trs.application.ui.p001";


[[noreturn]] void undefined()
{
    throw std::invalid_argument( "undefined transform operation" );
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


VECTOR2I readPointI( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2I( readInt( aValue[0] ), readInt( aValue[1] ) );
}


VECTOR2D readPointD( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2D( decodeBits( aValue[0] ), decodeBits( aValue[1] ) );
}


JSON pointI( const VECTOR2I& aValue )
{
    return JSON::array( { aValue.x, aValue.y } );
}


JSON pointD( const VECTOR2D& aValue )
{
    return JSON::array( { bits( aValue.x ), bits( aValue.y ) } );
}


// A transform: "default" for TRANSFORM_TRS(), else the value constructor's four arguments.
TRANSFORM_TRS readTrs( const JSON& aValue )
{
    if( aValue.is_string() && aValue.get<std::string>() == "default" )
        return TRANSFORM_TRS();

    checkKeys( aValue, { "translate", "rotate", "scale" } );
    const VECTOR2D scale = readPointD( aValue.at( "scale" ) );
    return TRANSFORM_TRS( readPointI( aValue.at( "translate" ) ),
                          EDA_ANGLE( decodeBits( aValue.at( "rotate" ) ), DEGREES_T ), scale.x,
                          scale.y );
}


JSON trs( const TRANSFORM_TRS& aValue )
{
    return JSON{ { "translate", pointI( aValue.GetTranslate() ) },
                 { "rotate", bits( aValue.GetRotate().AsDegrees() ) },
                 { "scale", JSON::array( { bits( aValue.GetScaleX() ), bits( aValue.GetScaleY() ) } ) } };
}


JSON run( const JSON& aInput )
{
    const std::string op = readText( aInput, "op" );

    if( op == "apply_d" || op == "inverse_apply_d" )
    {
        checkKeys( aInput, { "op", "trs", "point" } );
        const TRANSFORM_TRS t = readTrs( aInput.at( "trs" ) );
        const VECTOR2D      p = readPointD( aInput.at( "point" ) );
        return JSON{ { "point", pointD( op == "apply_d" ? t.Apply( p ) : t.InverseApply( p ) ) } };
    }

    if( op == "apply_i" || op == "inverse_apply_i" )
    {
        checkKeys( aInput, { "op", "trs", "point" } );
        const TRANSFORM_TRS t = readTrs( aInput.at( "trs" ) );
        const VECTOR2I      p = readPointI( aInput.at( "point" ) );
        return JSON{ { "point", pointI( op == "apply_i" ? t.Apply( p ) : t.InverseApply( p ) ) } };
    }

    if( op == "rescale_around" )
    {
        checkKeys( aInput, { "op", "trs", "fixed", "sx", "sy" } );
        const TRANSFORM_TRS t = readTrs( aInput.at( "trs" ) );
        const VECTOR2I      fixed = readPointI( aInput.at( "fixed" ) );
        const double        sx = decodeBits( aInput.at( "sx" ) );
        const double        sy = decodeBits( aInput.at( "sy" ) );

        // VECTOR2D offset( m_translate.x - aFixedPoint.x, m_translate.y - aFixedPoint.y ).
        for( int64_t d : { int64_t( t.GetTranslate().x ) - fixed.x,
                           int64_t( t.GetTranslate().y ) - fixed.y } )
        {
            if( d < INT_MIN || d > INT_MAX )
                undefined();
        }

        return JSON{ { "trs", trs( t.RescaleAround( fixed, sx, sy ) ) } };
    }

    if( op == "is_identity" || op == "is_uniform_scale" || op == "has_unit_scale" )
    {
        checkKeys( aInput, { "op", "trs" } );
        const TRANSFORM_TRS t = readTrs( aInput.at( "trs" ) );
        const bool          value = op == "is_identity"        ? t.IsIdentity()
                                    : op == "is_uniform_scale" ? t.IsUniformScale()
                                                               : t.HasUnitScale();
        return JSON{ { "value", value } };
    }

    if( op == "apply_linear_scale" || op == "inverse_apply_linear_scale" )
    {
        checkKeys( aInput, { "op", "trs", "length" } );
        const TRANSFORM_TRS t = readTrs( aInput.at( "trs" ) );
        const double        length = decodeBits( aInput.at( "length" ) );
        return JSON{ { "value", bits( op == "apply_linear_scale" ? t.ApplyLinearScale( length )
                                                                 : t.InverseApplyLinearScale( length ) ) } };
    }

    if( op == "eq" )
    {
        checkKeys( aInput, { "op", "a", "b" } );
        return JSON{ { "value", readTrs( aInput.at( "a" ) ) == readTrs( aInput.at( "b" ) ) } };
    }

    if( op == "default" )
    {
        checkKeys( aInput, { "op" } );
        return JSON{ { "trs", trs( TRANSFORM_TRS() ) } };
    }

    throw std::invalid_argument( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterTransformTrs( REGISTRY& aRegistry )
{
    aRegistry.Add( TRANSFORM_TRS_UNIT, "geometry/transform_trs.cpp", kimath_log::Logged<run> );
}
} // namespace oracle
