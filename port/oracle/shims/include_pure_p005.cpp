// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.application.pure.p005: the pinned include/ headers
// navlib_safe_init.h, newstroke_font.h, notifications_manager.h, origin_transforms.h, paths.h,
// policy_keys.h, progress_reporter.h, project_pcb.h, property_holder.h, pth_hole_size.h, ptree.h,
// r_divider_solver.h and refdes_utils.h, included unchanged (pcb_display_options.h and the
// renamed-class default argument probes are in reference/include_pure_p005_probe.cpp).
// occ_failure_message.h (OpenCASCADE), pcb_screen.h (BASE_SCREEN, BOARD_ITEM) and
// panel_text_variables.h (the generated dialog base) are not compiled: they have no body this
// adapter could observe in the reference environment.
//
// - "constants": every enumerator and macro of the headers, PROPERTY_HOLDER::MAGIC_VALUE, and
//   typeid( T ).name() of the property value types.
// - "defaults": the default member initializers of PTH_LEAD_DEF, PTH_HOLE_SIZE_RESULT,
//   R_DIVIDER_LEG and R_DIVIDER, NOTIFICATION's implicit default constructor and the
//   PCB_DISPLAY_OPTIONS constructor.
// - "default_args": a renamed member called with its defaulted arguments omitted.
// - "origin_static": ORIGIN_TRANSFORMS's protected static templates for int, long long and
//   double; a signed overflow (the subtraction or addition, or the negation of the most negative
//   value) is undefined and refused before evaluation.
// - "origin": the public templates ToDisplayAbs, ToDisplayRel, FromDisplayAbs and FromDisplayRel
//   on VECTOR2<int>, VECTOR2<long long> or VECTOR2D, through a recording subclass (each virtual
//   call is logged and answered with the next scripted reply) or through the genuine base class
//   (common/origin_transforms.cpp of properties-reference), which the Rust port defers.
// - "progress": PROGRESS_REPORTER through a recording subclass that does not override
//   SetIndeterminate (so the base body runs), deleted through the base pointer.
// - "pth_standard": PTH_HOLE_SIZE_STANDARD's pure virtual members through a recording subclass,
//   deleted through the base pointer.
// - "r_divider_eq": the defaulted operator== of R_DIVIDER_LEG and R_DIVIDER.
// - "property": a program over heap PROPERTY_HOLDER and PROPERTY_MIXIN objects. A step on a
//   deleted object, SafeCast/SafeDelete of a PROPERTY_MIXIN (read and deleted as another type)
//   and SafeDelete of a mixin's holder (a subobject) are undefined and refused. The bucket count
//   of the private m_properties is read through a member pointer named in an explicit
//   instantiation, so no header is altered. The "counted" value type (COUNTED) counts its copy
//   constructions in a per-request counter, which the "copies" step reads and resets.
//
// Doubles are 16 lower-case hex digits of their bits, floats 8; byte strings are hex; wxStrings
// are arrays of wchar_t units.
#include "registry.h"
#include "reference/include_pure_p005_probe.h"
#include <geometry/eda_angle.h>
#include <math/vector2d.h>
#include <navlib_safe_init.h>
#include <newstroke_font.h>
#include <notifications_manager.h>
#include <origin_transforms.h>
#include <paths.h>
#include <policy_keys.h>
#include <progress_reporter.h>
#include <project_pcb.h>
#include <property_holder.h>
#include <pth_hole_size.h>
#include <ptree.h>
#include <r_divider_solver.h>
#include <refdes_utils.h>
#include <any>
#include <bit>
#include <cstdint>
#include <cstring>
#include <deque>
#include <limits>
#include <optional>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <utility>
#include <vector>

namespace include_pure_p005
{
using nlohmann::json;

const char* const UNIT = "include.application.pure.p005";

/// Most steps, list elements or bytes in one request (shared with the Rust adapter).
const size_t LIMIT = 4096;

const char* const UNDEFINED = "undefined include operation";


// PROPERTY_HOLDER's private m_properties, through a member pointer named in an explicit
// instantiation ([temp.spec]: access checking does not apply to such names).
template <typename TAG, typename TAG::TYPE MEMBER>
struct ROB
{
    friend typename TAG::TYPE get( TAG ) { return MEMBER; }
};

struct PROPERTIES_TAG
{
    using TYPE = std::unordered_map<std::string, std::any> PROPERTY_HOLDER::*;
    friend TYPE get( PROPERTIES_TAG );
};

template struct ROB<PROPERTIES_TAG, &PROPERTY_HOLDER::m_properties>;


[[noreturn]] void Fail( const char* aMessage )
{
    throw std::invalid_argument( aMessage );
}


void Keys( const json& aValue, std::initializer_list<const char*> aFields )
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


const json& Field( const json& aValue, const char* aName )
{
    if( !aValue.is_object() || !aValue.contains( aName ) )
        Fail( "unexpected or missing field" );

    return aValue.at( aName );
}


const std::string& String( const json& aValue )
{
    if( !aValue.is_string() )
        Fail( "expected string" );

    return aValue.get_ref<const std::string&>();
}


bool Bool( const json& aValue )
{
    if( !aValue.is_boolean() )
        Fail( "expected bool" );

    return aValue.get<bool>();
}


long long Int64( const json& aValue )
{
    if( !aValue.is_number_integer() )
        Fail( "integer out of range" );

    if( aValue.is_number_unsigned() )
    {
        if( aValue.get<std::uint64_t>() > static_cast<std::uint64_t>( std::numeric_limits<long long>::max() ) )
            Fail( "integer out of range" );

        return static_cast<long long>( aValue.get<std::uint64_t>() );
    }

    return aValue.get<std::int64_t>();
}


int Int( const json& aValue )
{
    long long value = Int64( aValue );

    if( value < std::numeric_limits<int>::min() || value > std::numeric_limits<int>::max() )
        Fail( "integer out of range" );

    return static_cast<int>( value );
}


unsigned Unsigned( const json& aValue )
{
    long long value = Int64( aValue );

    if( value < 0 || value > std::numeric_limits<unsigned>::max() )
        Fail( "integer out of range" );

    return static_cast<unsigned>( value );
}


const json& List( const json& aValue )
{
    if( !aValue.is_array() )
        Fail( "expected array" );

    if( aValue.size() > LIMIT )
        Fail( "too many steps" );

    return aValue;
}


std::uint64_t HexBits( const json& aValue, size_t aDigits )
{
    if( !aValue.is_string() )
        Fail( "expected hex" );

    const std::string& text = aValue.get_ref<const std::string&>();

    if( text.size() != aDigits )
        Fail( "expected hex" );

    std::uint64_t bits = 0;

    for( char c : text )
    {
        int digit;

        if( c >= '0' && c <= '9' )
            digit = c - '0';
        else if( c >= 'a' && c <= 'f' )
            digit = c - 'a' + 10;
        else
            Fail( "expected hex" );

        bits = ( bits << 4 ) | static_cast<std::uint64_t>( digit );
    }

    return bits;
}


double Double( const json& aValue )
{
    return std::bit_cast<double>( HexBits( aValue, 16 ) );
}


float Float( const json& aValue )
{
    return std::bit_cast<float>( static_cast<std::uint32_t>( HexBits( aValue, 8 ) ) );
}


std::string Bytes( const json& aValue )
{
    if( !aValue.is_string() )
        Fail( "expected hex" );

    const std::string& text = aValue.get_ref<const std::string&>();

    if( text.size() % 2 != 0 || text.size() / 2 > LIMIT )
        Fail( "expected hex" );

    std::string bytes;

    for( size_t i = 0; i < text.size(); i += 2 )
    {
        int value = 0;

        for( size_t j = i; j < i + 2; ++j )
        {
            char c = text[j];
            int  digit;

            if( c >= '0' && c <= '9' )
                digit = c - '0';
            else if( c >= 'a' && c <= 'f' )
                digit = c - 'a' + 10;
            else
                Fail( "expected hex" );

            value = value * 16 + digit;
        }

        bytes.push_back( static_cast<char>( value ) );
    }

    return bytes;
}


wxString Text( const json& aValue )
{
    const json& units = List( aValue );
    std::wstring text;

    for( const json& unit : units )
        text.push_back( static_cast<wchar_t>( Int( unit ) ) );

    return wxString( text.data(), text.size() );
}


std::string HexOf( std::uint64_t aBits, int aDigits )
{
    static const char digits[] = "0123456789abcdef";
    std::string       text( aDigits, '0' );

    for( int i = aDigits - 1; i >= 0; --i, aBits >>= 4 )
        text[i] = digits[aBits & 0xF];

    return text;
}


std::string Hex( double aValue )
{
    return HexOf( std::bit_cast<std::uint64_t>( aValue ), 16 );
}


std::string Hex( float aValue )
{
    return HexOf( std::bit_cast<std::uint32_t>( aValue ), 8 );
}


std::string HexBytes( const char* aData, size_t aSize )
{
    std::string text;

    for( size_t i = 0; i < aSize; ++i )
        text += HexOf( static_cast<unsigned char>( aData[i] ), 2 );

    return text;
}


json Units( const wxString& aText )
{
    json units = json::array();

    for( wchar_t unit : aText.ToStdWstring() )
        units.push_back( static_cast<std::int32_t>( unit ) );

    return units;
}


// ---------------------------------------------------------------------------------------------
// constants and defaults

template <typename E>
json Pair( const char* aName, E aValue )
{
    return json::array( { aName, static_cast<long long>( aValue ) } );
}


json Constants()
{
    json result = DisplayOptionEnums();

    result["COORD_TYPES_T"] = json::array( { Pair( "NOT_A_COORD", ORIGIN_TRANSFORMS::NOT_A_COORD ),
                                             Pair( "ABS_X_COORD", ORIGIN_TRANSFORMS::ABS_X_COORD ),
                                             Pair( "ABS_Y_COORD", ORIGIN_TRANSFORMS::ABS_Y_COORD ),
                                             Pair( "REL_X_COORD", ORIGIN_TRANSFORMS::REL_X_COORD ),
                                             Pair( "REL_Y_COORD", ORIGIN_TRANSFORMS::REL_Y_COORD ) } );
    result["PTH_LEAD_SHAPE"] = json::array( { Pair( "ROUND", PTH_LEAD_SHAPE::ROUND ),
                                              Pair( "SQUARE", PTH_LEAD_SHAPE::SQUARE ),
                                              Pair( "RECTANGULAR", PTH_LEAD_SHAPE::RECTANGULAR ) } );
    result["PTH_HOLE_ROUNDING"] = json::array( { Pair( "NEAREST", PTH_HOLE_ROUNDING::NEAREST ),
                                                 Pair( "UP", PTH_HOLE_ROUNDING::UP ) } );
    result["R_DIVIDER_IMPEDANCE"] = json::array( { Pair( "SERIES", R_DIVIDER_IMPEDANCE::SERIES ),
                                                   Pair( "PARALLEL", R_DIVIDER_IMPEDANCE::PARALLEL ) } );
    result["R_DIVIDER_TARGET"] = json::array( { Pair( "VOLTAGE", R_DIVIDER_TARGET::VOLTAGE ),
                                                Pair( "RESISTOR_RATIO", R_DIVIDER_TARGET::RESISTOR_RATIO ) } );
    result["POLICY_CURL_SSL_REVOKE"] =
            json::array( { Pair( "DEFAULT", POLICY_CURL_SSL_REVOKE::DEFAULT ),
                           Pair( "BEST_EFFORT", POLICY_CURL_SSL_REVOKE::BEST_EFFORT ),
                           Pair( "NONE", POLICY_CURL_SSL_REVOKE::NONE ) } );
    result["MAGIC_VALUE"] = HexOf( PROPERTY_HOLDER::MAGIC_VALUE, 16 );
    result["UNIX_STRING_DIR_SEP"] = Units( wxString( UNIX_STRING_DIR_SEP ) );
    result["WIN_STRING_DIR_SEP"] = Units( wxString( WIN_STRING_DIR_SEP ) );
    result["KICAD_PATH_STR"] = Units( wxString( KICAD_PATH_STR ) );
    result["POLICY_KEY_DATACOLLECTION"] = Units( wxString( POLICY_KEY_DATACOLLECTION ) );
    result["POLICY_KEY_PCM"] = Units( wxString( POLICY_KEY_PCM ) );
    result["POLICY_KEY_REQUESTS_CURL_REVOKE"] = Units( wxString( POLICY_KEY_REQUESTS_CURL_REVOKE ) );
    result["type_names"] = json{ { "bool", typeid( bool ).name() },
                                 { "int", typeid( int ).name() },
                                 { "unsigned", typeid( unsigned ).name() },
                                 { "long long", typeid( long long ).name() },
                                 { "double", typeid( double ).name() },
                                 { "float", typeid( float ).name() },
                                 { "string", typeid( std::string ).name() },
                                 { "cstr", typeid( const char* ).name() },
                                 { "any", typeid( std::any ).name() },
                                 { "void", typeid( void ).name() } };
    return result;
}


json Leg( const R_DIVIDER_LEG& aLeg )
{
    return json{ { "Value", Hex( aLeg.Value ) }, { "A", Hex( aLeg.A ) }, { "B", Hex( aLeg.B ) },
                 { "Parallel", aLeg.Parallel } };
}


json Defaults()
{
    const PTH_LEAD_DEF         lead;
    const PTH_HOLE_SIZE_RESULT range;
    const R_DIVIDER_LEG        leg;
    const R_DIVIDER            divider;
    const NOTIFICATION         notification;

    return json{
        { "PTH_LEAD_DEF", { { "m_shape", static_cast<int>( lead.m_shape ) },
                            { "m_minX", lead.m_minX },
                            { "m_maxX", lead.m_maxX },
                            { "m_minY", lead.m_minY },
                            { "m_maxY", lead.m_maxY } } },
        { "PTH_HOLE_SIZE_RESULT", { { "m_leadMin", range.m_leadMin },
                                    { "m_leadMax", range.m_leadMax },
                                    { "m_holeMin", range.m_holeMin },
                                    { "m_holeMax", range.m_holeMax } } },
        { "R_DIVIDER_LEG", Leg( leg ) },
        { "R_DIVIDER", { { "Top", Leg( divider.Top ) },
                         { "Bottom", Leg( divider.Bottom ) },
                         { "Impedance", Hex( divider.Impedance ) },
                         { "TargetError", Hex( divider.TargetError ) },
                         { "ImpedanceError", Hex( divider.ImpedanceError ) } } },
        { "NOTIFICATION", { { "title", Units( notification.title ) },
                            { "description", Units( notification.description ) },
                            { "href", Units( notification.href ) },
                            { "key", Units( notification.key ) },
                            { "date", Units( notification.date ) } } },
        { "PCB_DISPLAY_OPTIONS", DisplayOptionsDefaults() }
    };
}


json DefaultArgs( const json& aInput )
{
    const std::string& call = String( Field( aInput, "call" ) );

    if( call == "CreateOrUpdate" )
    {
        Keys( aInput, { "op", "call", "key", "title", "description" } );
        // Parsed in order (argument evaluation order is unspecified).
        const wxString key = Text( aInput["key"] );
        const wxString title = Text( aInput["title"] );
        const wxString description = Text( aInput["description"] );
        return CreateOrUpdateDefault( key, title, description );
    }
    else if( call == "GetStockDataPath" )
    {
        Keys( aInput, { "op", "call" } );
        return GetStockDataPathDefault();
    }
    else if( call == "EnsurePathExists" )
    {
        Keys( aInput, { "op", "call", "path" } );
        return EnsurePathExistsDefault( Text( aInput["path"] ) );
    }
    else if( call == "CalculateUserSettingsPath" )
    {
        if( aInput.contains( "aIncludeVer" ) )
        {
            Keys( aInput, { "op", "call", "aIncludeVer" } );
            return CalculateUserSettingsPathDefaultUseEnv( Bool( aInput["aIncludeVer"] ) );
        }

        Keys( aInput, { "op", "call" } );
        return CalculateUserSettingsPathDefault();
    }
    else if( call == "Get3DCacheManager" )
    {
        Keys( aInput, { "op", "call" } );
        return Get3DCacheManagerDefault();
    }

    Fail( "unknown call" );
}


// ---------------------------------------------------------------------------------------------
// origin transforms

struct EXPOSED : ORIGIN_TRANSFORMS
{
    template <class T>
    static T ToRel( T aValue, bool aInvert )
    {
        return ORIGIN_TRANSFORMS::ToDisplayRel<T>( aValue, aInvert );
    }

    template <class T>
    static T FromRel( T aValue, bool aInvert )
    {
        return ORIGIN_TRANSFORMS::FromDisplayRel<T>( aValue, aInvert );
    }

    template <class T>
    static T ToAbs( T aValue, int aOrigin, bool aInvert )
    {
        return ORIGIN_TRANSFORMS::ToDisplayAbs<T>( aValue, aOrigin, aInvert );
    }

    template <class T>
    static T FromAbs( T aValue, int aOrigin, bool aInvert )
    {
        return ORIGIN_TRANSFORMS::FromDisplayAbs<T>( aValue, aOrigin, aInvert );
    }
};


/// Refuse the negation of the most negative value (undefined) before the template runs.
template <class T>
void CheckNegate( T aValue, bool aInvert )
{
    if constexpr( std::is_integral_v<T> )
    {
        if( aInvert && aValue == std::numeric_limits<T>::min() )
            Fail( UNDEFINED );
    }
}


template <class T>
json OriginStaticTyped( const std::string& aFn, T aValue, int aOrigin, bool aInvert,
                        json ( *aEncode )( T ) )
{
    if( aFn == "ToDisplayRel" )
    {
        CheckNegate( aValue, aInvert );
        return aEncode( EXPOSED::ToRel<T>( aValue, aInvert ) );
    }
    else if( aFn == "FromDisplayRel" )
    {
        CheckNegate( aValue, aInvert );
        return aEncode( EXPOSED::FromRel<T>( aValue, aInvert ) );
    }
    else if( aFn == "ToDisplayAbs" )
    {
        if constexpr( std::is_integral_v<T> )
        {
            T difference;

            if( __builtin_sub_overflow( aValue, static_cast<T>( aOrigin ), &difference ) )
                Fail( UNDEFINED );

            CheckNegate( difference, aInvert && difference != 0 );
        }

        return aEncode( EXPOSED::ToAbs<T>( aValue, aOrigin, aInvert ) );
    }
    else
    {
        if constexpr( std::is_integral_v<T> )
        {
            CheckNegate( aValue, aInvert );
            T inverted = ( aInvert && aValue != 0 ) ? -aValue : aValue;
            T sum;

            if( __builtin_add_overflow( inverted, static_cast<T>( aOrigin ), &sum ) )
                Fail( UNDEFINED );
        }

        return aEncode( EXPOSED::FromAbs<T>( aValue, aOrigin, aInvert ) );
    }
}


json EncodeInt( int aValue ) { return aValue; }
json EncodeLongLong( long long aValue ) { return aValue; }
json EncodeDouble( double aValue ) { return Hex( aValue ); }


json OriginStatic( const json& aInput )
{
    const std::string& fn = String( Field( aInput, "fn" ) );
    bool               absolute;

    if( fn == "ToDisplayRel" || fn == "FromDisplayRel" )
        absolute = false;
    else if( fn == "ToDisplayAbs" || fn == "FromDisplayAbs" )
        absolute = true;
    else
        Fail( "unknown fn" );

    if( absolute )
        Keys( aInput, { "op", "fn", "type", "value", "origin", "invert" } );
    else
        Keys( aInput, { "op", "fn", "type", "value", "invert" } );

    const std::string& type = String( aInput["type"] );
    int                origin = absolute ? Int( aInput["origin"] ) : 0;
    bool               invert = Bool( aInput["invert"] );
    json               value;

    if( type == "int" )
        value = OriginStaticTyped<int>( fn, Int( aInput["value"] ), origin, invert, EncodeInt );
    else if( type == "long long" )
        value = OriginStaticTyped<long long>( fn, Int64( aInput["value"] ), origin, invert,
                                              EncodeLongLong );
    else if( type == "double" )
        value = OriginStaticTyped<double>( fn, Double( aInput["value"] ), origin, invert,
                                           EncodeDouble );
    else
        Fail( "unknown type" );

    return json{ { "value", value } };
}


/// A scalar of an "origin" request: int, long long or double.
struct SCALAR
{
    int       type; // 0 int, 1 long long, 2 double
    int       i = 0;
    long long ll = 0;
    double    d = 0.0;
};


SCALAR Scalar( int aType, const json& aValue )
{
    SCALAR scalar{ aType };

    if( aType == 0 )
        scalar.i = Int( aValue );
    else if( aType == 1 )
        scalar.ll = Int64( aValue );
    else
        scalar.d = Double( aValue );

    return scalar;
}


json Encode( const SCALAR& aScalar )
{
    if( aScalar.type == 0 )
        return aScalar.i;
    else if( aScalar.type == 1 )
        return aScalar.ll;

    return Hex( aScalar.d );
}


/// ORIGIN_TRANSFORMS with every virtual member logged and answered from the scripted replies.
struct RECORDING_ORIGIN : ORIGIN_TRANSFORMS
{
    RECORDING_ORIGIN( const std::vector<SCALAR>& aReplies ) : m_replies( aReplies ) {}

    int ToDisplay( int aValue, COORD_TYPES_T aType ) const override
    {
        return Next( "ToDisplay", SCALAR{ 0, aValue }, aType ).i;
    }

    long long int ToDisplay( long long int aValue, COORD_TYPES_T aType ) const override
    {
        return Next( "ToDisplay", SCALAR{ 1, 0, aValue }, aType ).ll;
    }

    double ToDisplay( double aValue, COORD_TYPES_T aType ) const override
    {
        return Next( "ToDisplay", SCALAR{ 2, 0, 0, aValue }, aType ).d;
    }

    double ToDisplay( const EDA_ANGLE& aValue, COORD_TYPES_T aType ) const override
    {
        throw std::logic_error( "the templates never pass an angle" );
    }

    int FromDisplay( int aValue, COORD_TYPES_T aType ) const override
    {
        return Next( "FromDisplay", SCALAR{ 0, aValue }, aType ).i;
    }

    long long int FromDisplay( long long int aValue, COORD_TYPES_T aType ) const override
    {
        return Next( "FromDisplay", SCALAR{ 1, 0, aValue }, aType ).ll;
    }

    double FromDisplay( double aValue, COORD_TYPES_T aType ) const override
    {
        return Next( "FromDisplay", SCALAR{ 2, 0, 0, aValue }, aType ).d;
    }

    EDA_ANGLE FromDisplay( const EDA_ANGLE& aValue, COORD_TYPES_T aType ) const override
    {
        throw std::logic_error( "the templates never pass an angle" );
    }

    const SCALAR& Next( const char* aMethod, const SCALAR& aValue, COORD_TYPES_T aType ) const
    {
        static const char* const types[] = { "int", "long long", "double" };

        if( m_next >= m_replies.size() || m_replies[m_next].type != aValue.type )
            throw std::logic_error( "unexpected virtual call" );

        m_calls.push_back( json{ { "method", aMethod },
                                 { "type", types[aValue.type] },
                                 { "value", Encode( aValue ) },
                                 { "coord", static_cast<int>( aType ) } } );
        return m_replies[m_next++];
    }

    const std::vector<SCALAR>& m_replies;
    mutable size_t             m_next = 0;
    mutable json               m_calls = json::array();
};


template <class T>
json Vector( const VECTOR2<T>& aValue, int aType )
{
    SCALAR x{ aType }, y{ aType };

    if constexpr( std::is_same_v<T, int> )
    {
        x.i = aValue.x;
        y.i = aValue.y;
    }
    else if constexpr( std::is_same_v<T, long long> )
    {
        x.ll = aValue.x;
        y.ll = aValue.y;
    }
    else
    {
        x.d = aValue.x;
        y.d = aValue.y;
    }

    return json{ { "x", Encode( x ) }, { "y", Encode( y ) } };
}


template <class T>
json OriginTyped( const ORIGIN_TRANSFORMS& aTransforms, const std::string& aFn, T aX, T aY,
                  int aType )
{
    const VECTOR2<T> value( aX, aY );

    if( aFn == "ToDisplayAbs" )
        return Vector( aTransforms.ToDisplayAbs( value ), aType );
    else if( aFn == "ToDisplayRel" )
        return Vector( aTransforms.ToDisplayRel( value ), aType );
    else if( aFn == "FromDisplayAbs" )
        return Vector( aTransforms.FromDisplayAbs( value ), aType );

    return Vector( aTransforms.FromDisplayRel( value ), aType );
}


json Origin( const json& aInput )
{
    const std::string& host = String( Field( aInput, "host" ) );
    bool               recording;

    if( host == "recording" )
        recording = true;
    else if( host == "base" )
        recording = false;
    else
        Fail( "unknown host" );

    if( recording )
        Keys( aInput, { "op", "host", "fn", "type", "x", "y", "replies" } );
    else
        Keys( aInput, { "op", "host", "fn", "type", "x", "y" } );

    const std::string& fn = String( aInput["fn"] );

    if( fn != "ToDisplayAbs" && fn != "ToDisplayRel" && fn != "FromDisplayAbs"
        && fn != "FromDisplayRel" )
    {
        Fail( "unknown fn" );
    }

    const std::string& typeName = String( aInput["type"] );
    int                type;

    if( typeName == "int" )
        type = 0;
    else if( typeName == "long long" )
        type = 1;
    else if( typeName == "double" )
        type = 2;
    else
        Fail( "unknown type" );

    SCALAR x = Scalar( type, aInput["x"] );
    SCALAR y = Scalar( type, aInput["y"] );

    std::vector<SCALAR> replies;

    if( recording )
    {
        const json& list = List( aInput["replies"] );

        if( list.size() != 2 )
            Fail( "expected 2 replies" );

        for( const json& reply : list )
            replies.push_back( Scalar( type, reply ) );
    }

    RECORDING_ORIGIN        recorder( replies );
    const ORIGIN_TRANSFORMS base;
    const ORIGIN_TRANSFORMS& transforms = recording ? static_cast<const ORIGIN_TRANSFORMS&>( recorder )
                                                    : base;
    json value;

    if( type == 0 )
        value = OriginTyped<int>( transforms, fn, x.i, y.i, type );
    else if( type == 1 )
        value = OriginTyped<long long>( transforms, fn, x.ll, y.ll, type );
    else
        value = OriginTyped<double>( transforms, fn, x.d, y.d, type );

    if( recording )
        return json{ { "value", value }, { "calls", recorder.m_calls } };

    return json{ { "value", value } };
}


// ---------------------------------------------------------------------------------------------
// PROGRESS_REPORTER and PTH_HOLE_SIZE_STANDARD

/// Every pure virtual member logged; SetIndeterminate is not overridden.
struct RECORDING_PROGRESS : PROGRESS_REPORTER
{
    explicit RECORDING_PROGRESS( json& aLog ) : m_log( aLog ) {}

    ~RECORDING_PROGRESS() override { m_log.push_back( json::array( { "~RECORDING_PROGRESS" } ) ); }

    void SetNumPhases( int aNumPhases ) override
    {
        m_log.push_back( json::array( { "SetNumPhases", aNumPhases } ) );
    }

    void AddPhases( int aNumPhases ) override
    {
        m_log.push_back( json::array( { "AddPhases", aNumPhases } ) );
    }

    void BeginPhase( int aPhase ) override
    {
        m_log.push_back( json::array( { "BeginPhase", aPhase } ) );
    }

    void AdvancePhase() override { m_log.push_back( json::array( { "AdvancePhase" } ) ); }

    void AdvancePhase( const wxString& aMessage ) override
    {
        m_log.push_back( json::array( { "AdvancePhaseMessage", Units( aMessage ) } ) );
    }

    void Report( const wxString& aMessage ) override
    {
        m_log.push_back( json::array( { "Report", Units( aMessage ) } ) );
    }

    void SetCurrentProgress( double aProgress ) override
    {
        m_log.push_back( json::array( { "SetCurrentProgress", Hex( aProgress ) } ) );
    }

    void SetMaxProgress( int aMaxProgress ) override
    {
        m_log.push_back( json::array( { "SetMaxProgress", aMaxProgress } ) );
    }

    void AdvanceProgress() override { m_log.push_back( json::array( { "AdvanceProgress" } ) ); }

    bool KeepRefreshing( bool aWait ) override
    {
        m_log.push_back( json::array( { "KeepRefreshing", aWait } ) );
        return !aWait;
    }

    void SetTitle( const wxString& aTitle ) override
    {
        m_log.push_back( json::array( { "SetTitle", Units( aTitle ) } ) );
    }

    bool IsCancelled() const override
    {
        m_log.push_back( json::array( { "IsCancelled" } ) );
        return m_log.size() % 2 == 1;
    }

    json& m_log;
};


json Progress( const json& aInput )
{
    Keys( aInput, { "op", "steps" } );
    const json& steps = List( aInput["steps"] );

    // Validate every step before the reporter exists.
    for( const json& step : steps )
    {
        const std::string& what = String( Field( step, "do" ) );

        if( what == "SetNumPhases" || what == "AddPhases" || what == "BeginPhase"
            || what == "SetMaxProgress" )
        {
            Keys( step, { "do", "v" } );
            Int( step["v"] );
        }
        else if( what == "SetIndeterminate" )
        {
            Keys( step, { "do", "v" } );
            Bool( step["v"] );
        }
        else if( what == "SetCurrentProgress" )
        {
            Keys( step, { "do", "v" } );
            Double( step["v"] );
        }
        else if( what == "AdvancePhaseMessage" || what == "Report" || what == "SetTitle" )
        {
            Keys( step, { "do", "text" } );
            Text( step["text"] );
        }
        else if( what == "KeepRefreshing" )
        {
            if( step.contains( "wait" ) )
            {
                Keys( step, { "do", "wait" } );
                Bool( step["wait"] );
            }
            else
            {
                Keys( step, { "do" } );
            }
        }
        else if( what == "AdvancePhase" || what == "AdvanceProgress" || what == "IsCancelled" )
        {
            Keys( step, { "do" } );
        }
        else
        {
            Fail( "unknown step" );
        }
    }

    json                log = json::array();
    json                results = json::array();
    PROGRESS_REPORTER*  reporter = new RECORDING_PROGRESS( log );

    for( const json& step : steps )
    {
        const std::string& what = step["do"].get_ref<const std::string&>();
        json               result;

        if( what == "SetNumPhases" )
            reporter->SetNumPhases( Int( step["v"] ) );
        else if( what == "AddPhases" )
            reporter->AddPhases( Int( step["v"] ) );
        else if( what == "BeginPhase" )
            reporter->BeginPhase( Int( step["v"] ) );
        else if( what == "SetMaxProgress" )
            reporter->SetMaxProgress( Int( step["v"] ) );
        else if( what == "SetIndeterminate" )
            reporter->SetIndeterminate( Bool( step["v"] ) );
        else if( what == "SetCurrentProgress" )
            reporter->SetCurrentProgress( Double( step["v"] ) );
        else if( what == "AdvancePhaseMessage" )
            reporter->AdvancePhase( Text( step["text"] ) );
        else if( what == "Report" )
            reporter->Report( Text( step["text"] ) );
        else if( what == "SetTitle" )
            reporter->SetTitle( Text( step["text"] ) );
        else if( what == "KeepRefreshing" )
            result = step.contains( "wait" ) ? reporter->KeepRefreshing( Bool( step["wait"] ) )
                                             : reporter->KeepRefreshing();
        else if( what == "AdvancePhase" )
            reporter->AdvancePhase();
        else if( what == "AdvanceProgress" )
            reporter->AdvanceProgress();
        else
            result = static_cast<const PROGRESS_REPORTER*>( reporter )->IsCancelled();

        results.push_back( result );
    }

    delete reporter;
    return json{ { "results", results }, { "log", log } };
}


/// Every pure virtual member logged, answering with values taken from its arguments.
struct RECORDING_PTH : PTH_HOLE_SIZE_STANDARD
{
    explicit RECORDING_PTH( json& aLog ) : m_log( aLog ) {}

    ~RECORDING_PTH() override { m_log.push_back( json::array( { "~RECORDING_PTH" } ) ); }

    const wxString& GetID() const override
    {
        m_log.push_back( json::array( { "GetID" } ) );
        return m_id;
    }

    const wxString& GetDisplayName() const override
    {
        m_log.push_back( json::array( { "GetDisplayName" } ) );
        return m_name;
    }

    int GetLevelCount() const override
    {
        m_log.push_back( json::array( { "GetLevelCount" } ) );
        return 3;
    }

    wxString GetLevelName( int aLevel ) const override
    {
        m_log.push_back( json::array( { "GetLevelName", aLevel } ) );
        return aLevel < 0 ? m_name : m_id;
    }

    int GetMinHoleAddend( int aLevel ) const override
    {
        m_log.push_back( json::array( { "GetMinHoleAddend", aLevel } ) );
        return aLevel;
    }

    int GetMaxHoleAddend( int aLevel ) const override
    {
        m_log.push_back( json::array( { "GetMaxHoleAddend", aLevel } ) );
        return ~aLevel;
    }

    PTH_HOLE_SIZE_RESULT ComputeHoleSize( int aLevel, const PTH_LEAD_DEF& aLead ) const override
    {
        m_log.push_back( json::array( { "ComputeHoleSize", aLevel,
                                        static_cast<int>( aLead.m_shape ) } ) );
        PTH_HOLE_SIZE_RESULT result;
        result.m_leadMin = aLead.m_minX;
        result.m_leadMax = aLead.m_maxX;
        result.m_holeMin = aLead.m_minY;
        result.m_holeMax = aLead.m_maxY;
        return result;
    }

    json&    m_log;
    wxString m_id = wxS( "REC-ID" );
    wxString m_name = wxS( "Recording standard" );
};


json PthStandard( const json& aInput )
{
    Keys( aInput, { "op", "level", "lead" } );
    int         level = Int( aInput["level"] );
    const json& leadInput = aInput["lead"];
    Keys( leadInput, { "m_shape", "m_minX", "m_maxX", "m_minY", "m_maxY" } );

    PTH_LEAD_DEF lead;
    lead.m_shape = static_cast<PTH_LEAD_SHAPE>( Int( leadInput["m_shape"] ) );
    lead.m_minX = Int( leadInput["m_minX"] );
    lead.m_maxX = Int( leadInput["m_maxX"] );
    lead.m_minY = Int( leadInput["m_minY"] );
    lead.m_maxY = Int( leadInput["m_maxY"] );

    json                          log = json::array();
    const PTH_HOLE_SIZE_STANDARD* standard = new RECORDING_PTH( log );
    json                          result;

    result["id"] = Units( standard->GetID() );
    result["name"] = Units( standard->GetDisplayName() );
    result["levels"] = standard->GetLevelCount();
    result["level_name"] = Units( standard->GetLevelName( level ) );
    result["min"] = standard->GetMinHoleAddend( level );
    result["max"] = standard->GetMaxHoleAddend( level );

    PTH_HOLE_SIZE_RESULT range = standard->ComputeHoleSize( level, lead );
    result["range"] = json{ { "m_leadMin", range.m_leadMin },
                            { "m_leadMax", range.m_leadMax },
                            { "m_holeMin", range.m_holeMin },
                            { "m_holeMax", range.m_holeMax } };

    delete standard;
    result["log"] = log;
    return result;
}


// ---------------------------------------------------------------------------------------------
// R_DIVIDER

R_DIVIDER_LEG ParseLeg( const json& aInput )
{
    Keys( aInput, { "Value", "A", "B", "Parallel" } );
    R_DIVIDER_LEG leg;
    leg.Value = Double( aInput["Value"] );
    leg.A = Double( aInput["A"] );
    leg.B = Double( aInput["B"] );
    leg.Parallel = Bool( aInput["Parallel"] );
    return leg;
}


R_DIVIDER ParseDivider( const json& aInput )
{
    Keys( aInput, { "Top", "Bottom", "Impedance", "TargetError", "ImpedanceError" } );
    R_DIVIDER divider;
    divider.Top = ParseLeg( aInput["Top"] );
    divider.Bottom = ParseLeg( aInput["Bottom"] );
    divider.Impedance = Double( aInput["Impedance"] );
    divider.TargetError = Double( aInput["TargetError"] );
    divider.ImpedanceError = Double( aInput["ImpedanceError"] );
    return divider;
}


json RDividerEq( const json& aInput )
{
    Keys( aInput, { "op", "a", "b" } );
    const R_DIVIDER a = ParseDivider( aInput["a"] );
    const R_DIVIDER b = ParseDivider( aInput["b"] );

    return json{ { "top", a.Top == b.Top },
                 { "bottom", a.Bottom == b.Bottom },
                 { "divider", a == b },
                 { "reversed", b == a } };
}


// ---------------------------------------------------------------------------------------------
// PROPERTY_HOLDER and PROPERTY_MIXIN

/// A value whose copy constructor increments a counter of the request ("counted"): the
/// copies the headers make of a stored value are observed. The move constructor is defaulted.
struct COUNTED
{
    COUNTED( int aValue, long long* aCopies ) : value( aValue ), copies( aCopies ) {}

    COUNTED( const COUNTED& aOther ) : value( aOther.value ), copies( aOther.copies )
    {
        ++*copies;
    }

    COUNTED( COUNTED&& ) noexcept = default;
    COUNTED& operator=( const COUNTED& ) = delete;
    COUNTED& operator=( COUNTED&& ) = delete;

    int        value;
    long long* copies;
};


/// The value types of the property requests, by name.
enum class VT
{
    BOOL,
    INT,
    UNSIGNED,
    LONGLONG,
    DOUBLE,
    FLOAT,
    STRING,
    CSTR,
    ANY,
    VOID,
    COUNTED
};


VT TypeOf( const json& aName, bool aAllowVoid )
{
    const std::string& name = String( aName );

    if( name == "bool" )
        return VT::BOOL;
    else if( name == "int" )
        return VT::INT;
    else if( name == "unsigned" )
        return VT::UNSIGNED;
    else if( name == "long long" )
        return VT::LONGLONG;
    else if( name == "double" )
        return VT::DOUBLE;
    else if( name == "float" )
        return VT::FLOAT;
    else if( name == "string" )
        return VT::STRING;
    else if( name == "cstr" )
        return VT::CSTR;
    else if( name == "any" )
        return VT::ANY;
    else if( aAllowVoid && name == "void" )
        return VT::VOID;
    else if( name == "counted" )
        return VT::COUNTED;

    Fail( "unknown type" );
}


/// Call aFunction with a T of the type named (void excluded).
template <typename FUNCTION>
void WithType( VT aType, FUNCTION&& aFunction )
{
    switch( aType )
    {
    case VT::BOOL: aFunction.template operator()<bool>(); break;
    case VT::INT: aFunction.template operator()<int>(); break;
    case VT::UNSIGNED: aFunction.template operator()<unsigned>(); break;
    case VT::LONGLONG: aFunction.template operator()<long long>(); break;
    case VT::DOUBLE: aFunction.template operator()<double>(); break;
    case VT::FLOAT: aFunction.template operator()<float>(); break;
    case VT::STRING: aFunction.template operator()<std::string>(); break;
    case VT::CSTR: aFunction.template operator()<const char*>(); break;
    case VT::ANY: aFunction.template operator()<std::any>(); break;
    case VT::VOID: aFunction.template operator()<void>(); break;
    case VT::COUNTED: aFunction.template operator()<COUNTED>(); break;
    }
}


/// The values of a case: the NUL-terminated strings "cstr" values point to, alive for the whole
/// case, and the copy count of its "counted" values.
struct VALUES
{
    std::deque<std::string> strings;
    long long               copies = 0;
};


/// Parse a value of the type it names. An "any" holds a non-any value or nothing.
template <typename T>
T ParseTyped( const json& aValue, VALUES& aValues )
{
    if constexpr( std::is_same_v<T, bool> )
        return Bool( aValue );
    else if constexpr( std::is_same_v<T, int> )
        return Int( aValue );
    else if constexpr( std::is_same_v<T, unsigned> )
        return Unsigned( aValue );
    else if constexpr( std::is_same_v<T, long long> )
        return Int64( aValue );
    else if constexpr( std::is_same_v<T, double> )
        return Double( aValue );
    else if constexpr( std::is_same_v<T, float> )
        return Float( aValue );
    else if constexpr( std::is_same_v<T, std::string> )
        return Bytes( aValue );
    else if constexpr( std::is_same_v<T, const char*> )
    {
        aValues.strings.push_back( Bytes( aValue ) );
        return aValues.strings.back().c_str();
    }
    else if constexpr( std::is_same_v<T, COUNTED> )
    {
        return COUNTED( Int( aValue ), &aValues.copies );
    }
    else
    {
        // std::any: null or a typed non-any value.
        if( aValue.is_null() )
            return std::any();

        Keys( aValue, { "type", "v" } );
        VT       inner = TypeOf( aValue["type"], false );
        std::any held;

        if( inner == VT::ANY )
            Fail( "unknown type" );

        WithType( inner,
                  [&]<typename U>()
                  {
                      if constexpr( !std::is_void_v<U> && !std::is_same_v<U, std::any> )
                          held = ParseTyped<U>( aValue["v"], aValues );
                  } );
        return held;
    }
}


/// Call aFunction with the parsed typed value {"type": name, "v": value}.
template <typename FUNCTION>
void WithValue( const json& aValue, VALUES& aValues, FUNCTION&& aFunction )
{
    Keys( aValue, { "type", "v" } );
    VT type = TypeOf( aValue["type"], false );

    WithType( type,
              [&]<typename T>()
              {
                  if constexpr( !std::is_void_v<T> )
                      aFunction( ParseTyped<T>( aValue["v"], aValues ) );
              } );
}


json EncodeAny( const std::any& aValue );


template <typename T>
json EncodeTyped( const T& aValue )
{
    if constexpr( std::is_same_v<T, bool> )
        return json{ { "type", "bool" }, { "v", aValue } };
    else if constexpr( std::is_same_v<T, int> )
        return json{ { "type", "int" }, { "v", aValue } };
    else if constexpr( std::is_same_v<T, unsigned> )
        return json{ { "type", "unsigned" }, { "v", aValue } };
    else if constexpr( std::is_same_v<T, long long> )
        return json{ { "type", "long long" }, { "v", aValue } };
    else if constexpr( std::is_same_v<T, double> )
        return json{ { "type", "double" }, { "v", Hex( aValue ) } };
    else if constexpr( std::is_same_v<T, float> )
        return json{ { "type", "float" }, { "v", Hex( aValue ) } };
    else if constexpr( std::is_same_v<T, std::string> )
        return json{ { "type", "string" }, { "v", HexBytes( aValue.data(), aValue.size() ) } };
    else if constexpr( std::is_same_v<T, const char*> )
        return json{ { "type", "cstr" }, { "v", HexBytes( aValue, std::strlen( aValue ) ) } };
    else if constexpr( std::is_same_v<T, COUNTED> )
        return json{ { "type", "counted" }, { "v", aValue.value } };
    else
        return json{ { "type", "any" }, { "v", EncodeAny( aValue ) } };
}


json EncodeAny( const std::any& aValue )
{
    if( !aValue.has_value() )
        return json();

    json result;
    bool found = false;

    for( VT type : { VT::BOOL, VT::INT, VT::UNSIGNED, VT::LONGLONG, VT::DOUBLE, VT::FLOAT,
                     VT::STRING, VT::CSTR, VT::COUNTED } )
    {
        WithType( type,
                  [&]<typename T>()
                  {
                      if constexpr( !std::is_void_v<T> && !std::is_same_v<T, std::any> )
                      {
                          if( const T* held = std::any_cast<T>( &aValue ) )
                          {
                              result = EncodeTyped<T>( *held );
                              found = true;
                          }
                      }
                  } );
    }

    if( !found )
        throw std::logic_error( "a std::any of an unknown type" );

    return result;
}


struct SLOT
{
    bool             mixin;
    PROPERTY_HOLDER* holder = nullptr;
    PROPERTY_MIXIN*  mixinObject = nullptr;
    bool             alive = true;
};


struct PROGRAM
{
    std::vector<SLOT> slots;
    VALUES            values;

    ~PROGRAM()
    {
        for( SLOT& slot : slots )
        {
            if( slot.alive )
            {
                if( slot.mixin )
                    delete slot.mixinObject;
                else
                    delete slot.holder;
            }
        }
    }

    SLOT& Live( const json& aIndex )
    {
        long long index = Int64( aIndex );

        if( index < 0 || static_cast<unsigned long long>( index ) >= slots.size() )
            Fail( "no such slot" );

        SLOT& slot = slots[static_cast<size_t>( index )];

        if( !slot.alive )
            Fail( UNDEFINED );

        return slot;
    }
};


/// The holder operations shared by PROPERTY_HOLDER slots and GetPropertyHolder() results.
json HolderStep( PROGRAM& aProgram, const std::string& aWhat, const json& aStep,
                 const std::initializer_list<const char*>& aBase, PROPERTY_HOLDER* aMutable,
                 const PROPERTY_HOLDER& aHolder )
{
    auto fields = [&]( std::initializer_list<const char*> aExtra )
    {
        std::vector<const char*> all( aBase );
        all.insert( all.end(), aExtra );
        if( !aStep.is_object() || aStep.size() != all.size() )
            Fail( "unexpected or missing field" );
        for( const char* field : all )
            if( !aStep.contains( field ) )
                Fail( "unexpected or missing field" );
    };
    auto writable = [&]()
    {
        if( !aMutable )
            Fail( "const holder" );
        return aMutable;
    };

    if( aWhat == "set" || aWhat == "set_typed" )
    {
        fields( { "key", "value" } );
        PROPERTY_HOLDER*  holder = writable();
        const std::string key = Bytes( aStep["key"] );
        bool              result = false;

        WithValue( aStep["value"], aProgram.values,
                   [&]( auto&& aValue )
                   {
                       using T = std::decay_t<decltype( aValue )>;

                       if( aWhat == "set" )
                           result = holder->SetProperty( key, std::forward<T>( aValue ) );
                       else
                           result = holder->SetTypedProperty( key, std::forward<T>( aValue ) );
                   } );
        return json{ { "r", result } };
    }
    else if( aWhat == "get" )
    {
        fields( { "key", "type" } );
        const std::string key = Bytes( aStep["key"] );
        VT                type = TypeOf( aStep["type"], false );
        json              result;

        WithType( type,
                  [&]<typename T>()
                  {
                      if constexpr( !std::is_void_v<T> )
                      {
                          std::optional<T> value = aHolder.GetProperty<T>( key );
                          result = value ? EncodeTyped<T>( *value ) : json();
                      }
                  } );
        return json{ { "r", result } };
    }
    else if( aWhat == "get_or" )
    {
        fields( { "key", "value" } );
        const std::string key = Bytes( aStep["key"] );
        json              result;

        WithValue( aStep["value"], aProgram.values,
                   [&]( auto&& aValue )
                   {
                       using T = std::decay_t<decltype( aValue )>;
                       result = EncodeTyped<T>( aHolder.GetPropertyOr( key, std::forward<T>( aValue ) ) );
                   } );
        return json{ { "r", result } };
    }
    else if( aWhat == "has" )
    {
        fields( { "key" } );
        return json{ { "r", aHolder.HasProperty( Bytes( aStep["key"] ) ) } };
    }
    else if( aWhat == "remove" )
    {
        fields( { "key" } );
        PROPERTY_HOLDER* holder = writable();
        return json{ { "r", holder->RemoveProperty( Bytes( aStep["key"] ) ) } };
    }
    else if( aWhat == "clear" )
    {
        fields( {} );
        PROPERTY_HOLDER* holder = writable();
        return json{ { "r", holder->Clear() } };
    }
    else if( aWhat == "size" )
    {
        fields( {} );
        return json{ { "r", aHolder.Size() } };
    }
    else if( aWhat == "empty" )
    {
        fields( {} );
        return json{ { "r", aHolder.Empty() } };
    }
    else if( aWhat == "keys" )
    {
        fields( {} );
        json keys = json::array();

        for( const std::string& key : aHolder.GetKeys() )
            keys.push_back( HexBytes( key.data(), key.size() ) );

        return json{ { "r", keys } };
    }
    else if( aWhat == "type" )
    {
        fields( { "key" } );
        auto type = aHolder.GetPropertyType( Bytes( aStep["key"] ) );
        return json{ { "r", type ? json( type->get().name() ) : json() } };
    }
    else if( aWhat == "has_type" )
    {
        fields( { "key", "type" } );
        const std::string key = Bytes( aStep["key"] );
        VT                type = TypeOf( aStep["type"], true );
        bool              result = false;

        WithType( type, [&]<typename T>() { result = aHolder.HasPropertyOfType<T>( key ); } );
        return json{ { "r", result } };
    }
    else if( aWhat == "is_valid" )
    {
        fields( {} );
        return json{ { "r", aHolder.IsValid() } };
    }
    else if( aWhat == "state" )
    {
        fields( {} );
        json keys = json::array();

        for( const std::string& key : aHolder.GetKeys() )
            keys.push_back( HexBytes( key.data(), key.size() ) );

        const auto& properties = aHolder.*get( PROPERTIES_TAG() );
        return json{ { "valid", aHolder.IsValid() },
                     { "size", aHolder.Size() },
                     { "bucket_count", properties.bucket_count() },
                     { "keys", keys } };
    }

    Fail( "unknown step" );
}


/// The PROPERTY_MIXIN convenience members.
json MixinStep( PROGRAM& aProgram, const std::string& aWhat, const json& aStep,
                PROPERTY_MIXIN& aMixin )
{
    if( aWhat == "set" )
    {
        Keys( aStep, { "do", "slot", "key", "value" } );
        const std::string key = Bytes( aStep["key"] );

        WithValue( aStep["value"], aProgram.values,
                   [&]( auto&& aValue )
                   {
                       using T = std::decay_t<decltype( aValue )>;
                       aMixin.SetProperty( key, std::forward<T>( aValue ) );
                   } );
        return json::object();
    }
    else if( aWhat == "get" )
    {
        Keys( aStep, { "do", "slot", "key", "type" } );
        const std::string key = Bytes( aStep["key"] );
        VT                type = TypeOf( aStep["type"], false );
        json              result;

        WithType( type,
                  [&]<typename T>()
                  {
                      if constexpr( !std::is_void_v<T> )
                      {
                          std::optional<T> value = std::as_const( aMixin ).GetProperty<T>( key );
                          result = value ? EncodeTyped<T>( *value ) : json();
                      }
                  } );
        return json{ { "r", result } };
    }
    else if( aWhat == "get_or" )
    {
        Keys( aStep, { "do", "slot", "key", "value" } );
        const std::string key = Bytes( aStep["key"] );
        json              result;

        WithValue( aStep["value"], aProgram.values,
                   [&]( auto&& aValue )
                   {
                       using T = std::decay_t<decltype( aValue )>;
                       result = EncodeTyped<T>(
                               std::as_const( aMixin ).GetPropertyOr( key, std::forward<T>( aValue ) ) );
                   } );
        return json{ { "r", result } };
    }
    else if( aWhat == "has" )
    {
        Keys( aStep, { "do", "slot", "key" } );
        return json{ { "r", std::as_const( aMixin ).HasProperty( Bytes( aStep["key"] ) ) } };
    }
    else if( aWhat == "remove" )
    {
        Keys( aStep, { "do", "slot", "key" } );
        return json{ { "r", aMixin.RemoveProperty( Bytes( aStep["key"] ) ) } };
    }
    else if( aWhat == "has_type" )
    {
        Keys( aStep, { "do", "slot", "key", "type" } );
        const std::string key = Bytes( aStep["key"] );
        VT                type = TypeOf( aStep["type"], true );
        bool              result = false;

        WithType( type,
                  [&]<typename T>() { result = std::as_const( aMixin ).HasPropertyOfType<T>( key ); } );
        return json{ { "r", result } };
    }

    Fail( "not a PROPERTY_MIXIN member" );
}


json PropertyStep( PROGRAM& aProgram, const json& aStep )
{
    const std::string& what = String( Field( aStep, "do" ) );

    if( what == "new" )
    {
        Keys( aStep, { "do", "kind" } );
        const std::string& kind = String( aStep["kind"] );
        SLOT               slot{ kind == "mixin" };

        if( kind == "holder" )
            slot.holder = new PROPERTY_HOLDER();
        else if( kind == "mixin" )
            slot.mixinObject = new PROPERTY_MIXIN();
        else
            Fail( "unknown kind" );

        aProgram.slots.push_back( slot );
        return json{ { "slot", aProgram.slots.size() - 1 } };
    }
    else if( what == "copy" || what == "move" )
    {
        Keys( aStep, { "do", "from" } );
        SLOT& from = aProgram.Live( aStep["from"] );
        SLOT  slot{ from.mixin };

        if( from.mixin )
        {
            slot.mixinObject = what == "copy" ? new PROPERTY_MIXIN( *from.mixinObject )
                                              : new PROPERTY_MIXIN( std::move( *from.mixinObject ) );
        }
        else
        {
            slot.holder = what == "copy" ? new PROPERTY_HOLDER( *from.holder )
                                         : new PROPERTY_HOLDER( std::move( *from.holder ) );
        }

        aProgram.slots.push_back( slot );
        return json{ { "slot", aProgram.slots.size() - 1 } };
    }
    else if( what == "copy_assign" || what == "move_assign" )
    {
        Keys( aStep, { "do", "to", "from" } );
        SLOT& to = aProgram.Live( aStep["to"] );
        SLOT& from = aProgram.Live( aStep["from"] );

        if( to.mixin != from.mixin )
            Fail( "slot kind mismatch" );

        if( to.mixin )
        {
            if( what == "copy_assign" )
                *to.mixinObject = *from.mixinObject;
            else
                *to.mixinObject = std::move( *from.mixinObject );
        }
        else
        {
            if( what == "copy_assign" )
                *to.holder = *from.holder;
            else
                *to.holder = std::move( *from.holder );
        }

        return json::object();
    }
    else if( what == "safe_cast" )
    {
        Keys( aStep, { "do", "slot", "const" } );
        bool isConst = Bool( aStep["const"] );

        if( aStep["slot"].is_null() )
        {
            bool isNull = isConst ? PROPERTY_HOLDER::SafeCast( static_cast<const void*>( nullptr ) ) == nullptr
                                  : PROPERTY_HOLDER::SafeCast( static_cast<void*>( nullptr ) ) == nullptr;
            return json{ { "null", isNull } };
        }

        SLOT& slot = aProgram.Live( aStep["slot"] );

        if( slot.mixin )
            Fail( UNDEFINED );

        const void* result = isConst
                ? static_cast<const void*>( PROPERTY_HOLDER::SafeCast( static_cast<const void*>( slot.holder ) ) )
                : static_cast<const void*>( PROPERTY_HOLDER::SafeCast( static_cast<void*>( slot.holder ) ) );
        return json{ { "null", result == nullptr }, { "same", result == slot.holder } };
    }
    else if( what == "safe_delete_void" || what == "safe_delete" )
    {
        Keys( aStep, { "do", "slot" } );

        if( aStep["slot"].is_null() )
        {
            bool result = what == "safe_delete_void"
                                  ? PROPERTY_HOLDER::SafeDelete( static_cast<void*>( nullptr ) )
                                  : PROPERTY_HOLDER::SafeDelete( static_cast<PROPERTY_HOLDER*>( nullptr ) );
            return json{ { "r", result } };
        }

        SLOT& slot = aProgram.Live( aStep["slot"] );

        if( slot.mixin )
            Fail( UNDEFINED );

        bool result = what == "safe_delete_void"
                              ? PROPERTY_HOLDER::SafeDelete( static_cast<void*>( slot.holder ) )
                              : PROPERTY_HOLDER::SafeDelete( slot.holder );

        if( result )
            slot.alive = false;

        return json{ { "r", result } };
    }
    else if( what == "copies" )
    {
        // The copies of "counted" values since the start or the last "copies" step.
        Keys( aStep, { "do" } );
        long long copies = aProgram.values.copies;
        aProgram.values.copies = 0;
        return json{ { "r", copies } };
    }
    else if( what == "delete" )
    {
        Keys( aStep, { "do", "slot" } );
        SLOT& slot = aProgram.Live( aStep["slot"] );

        if( slot.mixin )
            delete slot.mixinObject;
        else
            delete slot.holder;

        slot.alive = false;
        return json::object();
    }

    // A member of a live object: a holder, or a mixin directly or through GetPropertyHolder().
    if( !aStep.is_object() || !aStep.contains( "slot" ) )
        Fail( "unexpected or missing field" );

    if( aStep.contains( "via" ) )
    {
        const std::string& via = String( aStep["via"] );
        SLOT&              slot = aProgram.Live( aStep["slot"] );

        if( !slot.mixin )
            Fail( "not a PROPERTY_MIXIN member" );

        if( via == "holder" )
        {
            PROPERTY_HOLDER& holder = slot.mixinObject->GetPropertyHolder();
            return HolderStep( aProgram, what, aStep, { "do", "slot", "via" }, &holder, holder );
        }
        else if( via == "const_holder" )
        {
            const PROPERTY_HOLDER& holder = std::as_const( *slot.mixinObject ).GetPropertyHolder();
            return HolderStep( aProgram, what, aStep, { "do", "slot", "via" }, nullptr, holder );
        }

        Fail( "unknown via" );
    }

    SLOT& slot = aProgram.Live( aStep["slot"] );

    if( slot.mixin )
        return MixinStep( aProgram, what, aStep, *slot.mixinObject );

    return HolderStep( aProgram, what, aStep, { "do", "slot" }, slot.holder, *slot.holder );
}


json Property( const json& aInput )
{
    Keys( aInput, { "op", "steps" } );
    const json& steps = List( aInput["steps"] );
    PROGRAM     program;
    json        results = json::array();

    for( const json& step : steps )
        results.push_back( PropertyStep( program, step ) );

    return json{ { "results", results } };
}


json Run( const json& aInput )
{
    if( !aInput.is_object() || !aInput.contains( "op" ) || !aInput["op"].is_string() )
        Fail( "expected op string" );

    const std::string& op = aInput["op"].get_ref<const std::string&>();

    if( op == "constants" )
    {
        Keys( aInput, { "op" } );
        return Constants();
    }
    else if( op == "defaults" )
    {
        Keys( aInput, { "op" } );
        return Defaults();
    }
    else if( op == "default_args" )
    {
        return DefaultArgs( aInput );
    }
    else if( op == "origin_static" )
    {
        return OriginStatic( aInput );
    }
    else if( op == "origin" )
    {
        return Origin( aInput );
    }
    else if( op == "progress" )
    {
        return Progress( aInput );
    }
    else if( op == "pth_standard" )
    {
        return PthStandard( aInput );
    }
    else if( op == "r_divider_eq" )
    {
        return RDividerEq( aInput );
    }
    else if( op == "property" )
    {
        return Property( aInput );
    }

    Fail( "unknown op" );
}
} // namespace include_pure_p005


namespace oracle
{
void RegisterIncludePureP005( REGISTRY& aRegistry )
{
    aRegistry.Add( include_pure_p005::UNIT, "include/property_holder.h", include_pure_p005::Run );
}
} // namespace oracle
