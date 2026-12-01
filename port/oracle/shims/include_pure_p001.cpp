// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.application.pure.p001: the pinned include/ headers
// 3d_enums.h, array_axis.h, array_options.h, base_set.h, base_units.h, bitmap_tracing.h,
// bitmaps.h, board_design_settings_defaults.h, build_version.h, clipboard.h, common.h and
// config_map.h, included unchanged (column_formatter.h is compiled by
// reference/include_pure_p001_formatter.cpp, the default arguments by
// reference/include_pure_p001_defaults.cpp).
//
// - "constants": every enumerator, the board defaults macros, the base_units.h constants and
//   scales, and BASE_SET()'s size.
// - "enum": static_cast of an int to an enumeration (an unscoped one without a fixed type is
//   refused outside its values before the cast), read back with the enumerators it equals, and
//   ARRAY_AXIS::TypeIsNumeric for NUMBERING_TYPE.
// - "iu_scale": one EDA_IU_SCALE conversion; a conversion of a double to int or int64_t out of
//   range, or IUToNm's overflowing product, is undefined and refused first (the guard evaluates
//   the header's expression).
// - "config_map": UTIL::GetConfigForVal / GetValFromConfig over a CFG_MAP<int> or
//   CFG_MAP<ROTATION_DIR>; aMap[0] of an empty map is undefined and refused.
// - "array_options": ARRAY_OPTIONS's constructor and inline members on a subclass that
//   implements the pure virtual members.
// - "array_grid" / "array_circular": the genuine constructors (whose ARRAY_AXIS() and the
//   overrides are the pinned common/array_axis.cpp and array_options.cpp of
//   array-options-reference), their inline members and one override. "fixture" mode omits the
//   axes from the reply (the Rust port supplies them in place of the deferred ARRAY_AXIS()).
//   The grid's GetTransform on its default axis size 0 is refused.
// - "base_set": a program over eight BASE_SET slots; each slot's state is its size and blocks
//   (dynamic_bitset::data()). Accesses outside the block storage, SIZE_MAX positions,
//   ParseHex counts outside the buffer, ParseHex with aStart at the start of its buffer (both
//   unprefixed overloads; "parse_hex_at" passes an interior pointer instead), overflowing
//   iterator differences and decrements are undefined and refused before they are evaluated.
// - "column_formatter", "defaults": the probes.
// - "clipboard_mime": CLIPBOARD_MIME_DATA's implicit default constructor.
//
// Doubles and 64-bit size_t values are 16 lower-case hex digits.
#include "registry.h"
#include "reference/include_pure_p001_input.h"
#include <3d_enums.h>
#include <array_axis.h>
#include <array_options.h>
#include <base_set.h>
#include <base_units.h>
#include <bitmap_tracing.h>
#include <bitmaps.h>
#include <board_design_settings_defaults.h>
#include <build_version.h>
#include <clipboard.h>
#include <common.h>
#include <config_map.h>
#include <array>
#include <compare>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

using namespace include_pure_p001_input;


// The private and protected members, through member pointers named in explicit
// instantiations ([temp.spec]: the usual access checking rules do not apply to names used to
// specify explicit instantiations).
template <typename TAG, typename TAG::TYPE MEMBER>
struct INCLUDE_PURE_P001_ROB
{
    friend typename TAG::TYPE get( TAG ) { return MEMBER; }
};

#define INCLUDE_PURE_P001_MEMBER( NAME, CLASS, MEMBER_TYPE, MEMBER )                              \
    struct NAME                                                                                   \
    {                                                                                             \
        using TYPE = MEMBER_TYPE CLASS::*;                                                        \
        friend TYPE get( NAME );                                                                  \
    };                                                                                            \
    template struct INCLUDE_PURE_P001_ROB<NAME, &CLASS::MEMBER>

INCLUDE_PURE_P001_MEMBER( P001_AXIS_TYPE, ARRAY_AXIS, ARRAY_AXIS::NUMBERING_TYPE, m_type );
INCLUDE_PURE_P001_MEMBER( P001_AXIS_OFFSET, ARRAY_AXIS, int, m_offset );
INCLUDE_PURE_P001_MEMBER( P001_AXIS_STEP, ARRAY_AXIS, int, m_step );
INCLUDE_PURE_P001_MEMBER( P001_AXIS_LOWER, ARRAY_AXIS, bool, m_useLowercase );
INCLUDE_PURE_P001_MEMBER( P001_OPT_TYPE, ARRAY_OPTIONS, ARRAY_OPTIONS::ARRAY_TYPE_T, m_type );
INCLUDE_PURE_P001_MEMBER( P001_OPT_NUMBER, ARRAY_OPTIONS, bool, m_shouldNumber );
INCLUDE_PURE_P001_MEMBER( P001_OPT_ARRANGE, ARRAY_OPTIONS, bool, m_arrangeSelection );
INCLUDE_PURE_P001_MEMBER( P001_OPT_REANNOTATE, ARRAY_OPTIONS, bool, m_reannotateFootprints );
INCLUDE_PURE_P001_MEMBER( P001_OPT_START, ARRAY_OPTIONS, bool, m_numberingStartIsSpecified );


namespace
{
const char* const INCLUDE_PURE_P001_UNIT = "include.application.pure.p001";


// ---------------------------------------------------------------------------------------------
// Constants and enumerations.

template <typename E>
using NAMED = std::vector<std::pair<const char*, E>>;

#define P001_E( TYPE, NAME ) { #NAME, TYPE::NAME }

const NAMED<ROTATION_DIR> ROTATION_DIRS = { P001_E( ROTATION_DIR, X_CW ),
                                            P001_E( ROTATION_DIR, X_CCW ),
                                            P001_E( ROTATION_DIR, Y_CW ),
                                            P001_E( ROTATION_DIR, Y_CCW ),
                                            P001_E( ROTATION_DIR, Z_CW ),
                                            P001_E( ROTATION_DIR, Z_CCW ) };
const NAMED<CAMERA_TYPE> CAMERA_TYPES = { P001_E( CAMERA_TYPE, TRACKBALL ) };
const NAMED<PROJECTION_TYPE> PROJECTION_TYPES = { P001_E( PROJECTION_TYPE, ORTHO ),
                                                  P001_E( PROJECTION_TYPE, PERSPECTIVE ) };
const NAMED<GRID3D_TYPE> GRID3D_TYPES = { P001_E( GRID3D_TYPE, NONE ),
                                          P001_E( GRID3D_TYPE, GRID_1MM ),
                                          P001_E( GRID3D_TYPE, GRID_2P5MM ),
                                          P001_E( GRID3D_TYPE, GRID_5MM ),
                                          P001_E( GRID3D_TYPE, GRID_10MM ) };
const NAMED<RENDER_ENGINE> RENDER_ENGINES = { P001_E( RENDER_ENGINE, OPENGL ),
                                              P001_E( RENDER_ENGINE, RAYTRACING ) };
const NAMED<MATERIAL_MODE> MATERIAL_MODES = { P001_E( MATERIAL_MODE, NORMAL ),
                                              P001_E( MATERIAL_MODE, DIFFUSE_ONLY ),
                                              P001_E( MATERIAL_MODE, CAD_MODE ) };
const NAMED<VIEW3D_TYPE> VIEW3D_TYPES = {
    P001_E( VIEW3D_TYPE, VIEW3D_TOP ),       P001_E( VIEW3D_TYPE, VIEW3D_BOTTOM ),
    P001_E( VIEW3D_TYPE, VIEW3D_LEFT ),      P001_E( VIEW3D_TYPE, VIEW3D_RIGHT ),
    P001_E( VIEW3D_TYPE, VIEW3D_FRONT ),     P001_E( VIEW3D_TYPE, VIEW3D_BACK ),
    P001_E( VIEW3D_TYPE, VIEW3D_FLIP ),      P001_E( VIEW3D_TYPE, VIEW3D_PAN_UP ),
    P001_E( VIEW3D_TYPE, VIEW3D_PAN_DOWN ),  P001_E( VIEW3D_TYPE, VIEW3D_PAN_LEFT ),
    P001_E( VIEW3D_TYPE, VIEW3D_PAN_RIGHT ), P001_E( VIEW3D_TYPE, VIEW3D_ZOOM_IN ),
    P001_E( VIEW3D_TYPE, VIEW3D_ZOOM_OUT ),  P001_E( VIEW3D_TYPE, VIEW3D_PIVOT_CENTER ),
    P001_E( VIEW3D_TYPE, VIEW3D_FIT_SCREEN )
};
const NAMED<ARRAY_AXIS::NUMBERING_TYPE> NUMBERING_TYPES = {
    P001_E( ARRAY_AXIS, NUMBERING_NUMERIC ), P001_E( ARRAY_AXIS, NUMBERING_HEX ),
    P001_E( ARRAY_AXIS, NUMBERING_ALPHA_NO_IOSQXZ ), P001_E( ARRAY_AXIS, NUMBERING_ALPHA_FULL )
};
const NAMED<ARRAY_OPTIONS::ARRAY_TYPE_T> ARRAY_TYPES = { P001_E( ARRAY_OPTIONS, ARRAY_GRID ),
                                                         P001_E( ARRAY_OPTIONS, ARRAY_CIRCULAR ) };
const NAMED<RESOLUTION_CONTEXT> RESOLUTION_CONTEXTS = {
    { "FOR_CANVAS", FOR_CANVAS },   { "FOR_GUI", FOR_GUI },   { "FOR_NETNAME", FOR_NETNAME },
    { "FOR_ERC_DRC", FOR_ERC_DRC }, { "INTERNAL", INTERNAL }, { "RESOLVED", RESOLVED },
    { "RAW_VALUE", RAW_VALUE },     { "FOR_URI", FOR_URI }
};
// COLUMN_FORMATTER::BOOL_FORMAT's enumerators (column_formatter.h is compiled by the
// formatter probe; its values are the enumerators' declaration order).
const std::vector<std::pair<const char*, int>> BOOL_FORMATS = { { "ZERO_ONE", 0 },
                                                                { "TRUE_FALSE", 1 } };


template <typename E>
JSON enumerators( const NAMED<E>& aNamed )
{
    JSON out = JSON::array();

    for( const auto& [name, value] : aNamed )
        out.push_back( JSON::array( { name, static_cast<int>( value ) } ) );

    return out;
}


JSON scaleFields( const EDA_IU_SCALE& aScale )
{
    return JSON::array( { bits( aScale.IU_PER_MM ), bits( aScale.IU_PER_MILS ),
                          bits( aScale.IU_PER_PS ), bits( aScale.IU_PER_PS_PER_MM ),
                          bits( aScale.MM_PER_IU ), bits( aScale.MILS_PER_IU ) } );
}


#define P001_D( NAME ) JSON::array( { #NAME, bits( NAME ) } )
#define P001_I( NAME ) JSON::array( { #NAME, static_cast<int>( NAME ) } )

JSON constants()
{
    JSON boolFormats = JSON::array();

    for( const auto& [name, value] : BOOL_FORMATS )
        boolFormats.push_back( JSON::array( { name, value } ) );

    const BASE_SET defaultSet;

    return JSON{
        { "enums",
          { { "ROTATION_DIR", enumerators( ROTATION_DIRS ) },
            { "CAMERA_TYPE", enumerators( CAMERA_TYPES ) },
            { "PROJECTION_TYPE", enumerators( PROJECTION_TYPES ) },
            { "GRID3D_TYPE", enumerators( GRID3D_TYPES ) },
            { "RENDER_ENGINE", enumerators( RENDER_ENGINES ) },
            { "MATERIAL_MODE", enumerators( MATERIAL_MODES ) },
            { "VIEW3D_TYPE", enumerators( VIEW3D_TYPES ) },
            { "NUMBERING_TYPE", enumerators( NUMBERING_TYPES ) },
            { "ARRAY_TYPE_T", enumerators( ARRAY_TYPES ) },
            { "BOOL_FORMAT", boolFormats },
            { "RESOLUTION_CONTEXT", enumerators( RESOLUTION_CONTEXTS ) } } },
        { "iu_per_mm", JSON::array( { bits( GERB_IU_PER_MM ), bits( PCB_IU_PER_MM ),
                                      bits( PL_IU_PER_MM ), bits( SCH_IU_PER_MM ) } ) },
        { "scales", JSON::array( { scaleFields( gerbIUScale ), scaleFields( pcbIUScale ),
                                   scaleFields( drawSheetIUScale ), scaleFields( schIUScale ),
                                   scaleFields( unityScale ) } ) },
        { "arc", JSON::array( { bits( ARC_LOW_DEF_MM ), bits( ARC_HIGH_DEF_MM ), ARC_LOW_DEF,
                                ARC_HIGH_DEF } ) },
        { "board_doubles",
          JSON::array( { P001_D( DEFAULT_SILK_LINE_WIDTH ), P001_D( DEFAULT_COPPER_LINE_WIDTH ),
                         P001_D( DEFAULT_EDGE_WIDTH ), P001_D( DEFAULT_COURTYARD_WIDTH ),
                         P001_D( DEFAULT_LINE_WIDTH ), P001_D( DEFAULT_SILK_TEXT_SIZE ),
                         P001_D( DEFAULT_COPPER_TEXT_SIZE ), P001_D( DEFAULT_TEXT_SIZE ),
                         P001_D( DEFAULT_SILK_TEXT_WIDTH ), P001_D( DEFAULT_COPPER_TEXT_WIDTH ),
                         P001_D( DEFAULT_TEXT_WIDTH ),
                         P001_D( DEFAULT_DIMENSION_EXTENSION_OFFSET ),
                         P001_D( MAX_MICROVIA_STACK_PITCH_MM ),
                         P001_D( DEFAULT_BOARD_THICKNESS_MM ),
                         P001_D( DEFAULT_PCB_EDGE_THICKNESS ),
                         P001_D( DEFAULT_SOLDERMASK_EXPANSION ),
                         P001_D( DEFAULT_SOLDERMASK_TO_COPPER_CLEARANCE ),
                         P001_D( DEFAULT_SOLDERMASK_MIN_WIDTH ),
                         P001_D( DEFAULT_SOLDERPASTE_CLEARANCE ),
                         P001_D( DEFAULT_SOLDERPASTE_RATIO ), P001_D( DEFAULT_CUSTOMTRACKWIDTH ),
                         P001_D( DEFAULT_CUSTOMDPAIRWIDTH ), P001_D( DEFAULT_CUSTOMDPAIRGAP ),
                         P001_D( DEFAULT_CUSTOMDPAIRVIAGAP ), P001_D( DEFAULT_MEANDER_SPACING ),
                         P001_D( DEFAULT_DP_MEANDER_SPACING ), P001_D( DEFAULT_MINCLEARANCE ),
                         P001_D( DEFAULT_MINCONNECTION ), P001_D( DEFAULT_TRACKMINWIDTH ),
                         P001_D( DEFAULT_VIASMINSIZE ), P001_D( DEFAULT_MINTHROUGHDRILL ),
                         P001_D( DEFAULT_MICROVIASMINSIZE ), P001_D( DEFAULT_MICROVIASMINDRILL ),
                         P001_D( DEFAULT_HOLETOHOLEMIN ), P001_D( DEFAULT_HOLECLEARANCE ),
                         P001_D( DEFAULT_COPPEREDGECLEARANCE ),
                         P001_D( LEGACY_COPPEREDGECLEARANCE ), P001_D( DEFAULT_SILKCLEARANCE ),
                         P001_D( DEFAULT_MINGROOVEWIDTH ), P001_D( MINIMUM_ERROR_SIZE_MM ),
                         P001_D( MAXIMUM_ERROR_SIZE_MM ), P001_D( MINIMUM_LINE_WIDTH_MM ),
                         P001_D( MAXIMUM_LINE_WIDTH_MM ), P001_D( DEFAULT_PAD_THT_WIDTH_MM ),
                         P001_D( DEFAULT_PAD_THT_HEIGHT_MM ),
                         P001_D( DEFAULT_PAD_DRILL_DIAMETER_MM ),
                         P001_D( DEFAULT_PAD_SMD_WIDTH_MM ), P001_D( DEFAULT_PAD_SMD_HEIGHT_MM ),
                         P001_D( DEFAULT_PAD_APERTURE_HEIGHT_MM ),
                         P001_D( DEFAULT_PAD_APERTURE_WIDTH_MM ),
                         P001_D( DEFAULT_PAD_NPTH_DIAMETER_MM ) } ) },
        { "board_ints", JSON::array( { P001_I( DEFAULT_DIMENSION_ARROW_LENGTH ),
                                       P001_I( DEFAULT_MINRESOLVEDSPOKES ),
                                       P001_I( MAXIMUM_CLEARANCE ) } ) },
        { "base_set_default", { { "size", defaultSet.size() },
                                { "blocks", defaultSet.num_blocks() } } },
    };
}


template <typename E>
JSON scopedCast( const NAMED<E>& aNamed, int aValue )
{
    const E    e = static_cast<E>( aValue );
    JSON       names = JSON::array();

    for( const auto& [name, value] : aNamed )
    {
        if( value == e )
            names.push_back( name );
    }

    return JSON{ { "value", static_cast<int>( e ) }, { "names", names } };
}


template <typename E>
JSON unscopedCast( const NAMED<E>& aNamed, int aValue, int aMax )
{
    if( aValue < 0 || aValue > aMax )
        refuse( UNDEFINED );

    return scopedCast( aNamed, aValue );
}


JSON runEnum( const JSON& aInput )
{
    checkKeys( aInput, { "op", "type", "value" } );
    const std::string type = readString( aInput.at( "type" ) );
    const int         value = readInt( aInput.at( "value" ) );

    if( type == "ROTATION_DIR" )
        return scopedCast( ROTATION_DIRS, value );
    if( type == "CAMERA_TYPE" )
        return scopedCast( CAMERA_TYPES, value );
    if( type == "PROJECTION_TYPE" )
        return scopedCast( PROJECTION_TYPES, value );
    if( type == "GRID3D_TYPE" )
        return scopedCast( GRID3D_TYPES, value );
    if( type == "RENDER_ENGINE" )
        return scopedCast( RENDER_ENGINES, value );
    if( type == "MATERIAL_MODE" )
        return scopedCast( MATERIAL_MODES, value );
    if( type == "VIEW3D_TYPE" )
        return scopedCast( VIEW3D_TYPES, value );

    if( type == "BOOL_FORMAT" )
    {
        // An enum class: every int is a value.
        JSON names = JSON::array();

        for( const auto& [name, v] : BOOL_FORMATS )
        {
            if( v == value )
                names.push_back( name );
        }

        return JSON{ { "value", value }, { "names", names } };
    }

    if( type == "NUMBERING_TYPE" )
    {
        JSON out = unscopedCast( NUMBERING_TYPES, value, 3 );
        out["numeric"] =
                ARRAY_AXIS::TypeIsNumeric( static_cast<ARRAY_AXIS::NUMBERING_TYPE>( value ) );
        return out;
    }

    if( type == "ARRAY_TYPE_T" )
        return unscopedCast( ARRAY_TYPES, value, 1 );
    if( type == "RESOLUTION_CONTEXT" )
        return unscopedCast( RESOLUTION_CONTEXTS, value, 7 );

    refuse( "unknown type" );
}


// ---------------------------------------------------------------------------------------------
// EDA_IU_SCALE.

/// (int)( aValue ) is defined when the truncation is an int.
void guardInt( double aValue )
{
    if( !( aValue > -2147483649.0 && aValue < 2147483648.0 ) )
        refuse( UNDEFINED );
}


double roundAway( double aValue )
{
    return aValue < 0 ? aValue - 0.5 : aValue + 0.5;
}


JSON runIuScale( const JSON& aInput )
{
    checkKeys( aInput, { "op", "scale", "fn", "arg" } );
    const JSON&                 scaleValue = aInput.at( "scale" );
    std::optional<EDA_IU_SCALE> custom;
    const EDA_IU_SCALE*         scale = nullptr;

    if( scaleValue.is_string() )
    {
        const std::string name = scaleValue.get<std::string>();

        if( name == "gerb" )
            scale = &gerbIUScale;
        else if( name == "pcb" )
            scale = &pcbIUScale;
        else if( name == "draw_sheet" )
            scale = &drawSheetIUScale;
        else if( name == "sch" )
            scale = &schIUScale;
        else if( name == "unity" )
            scale = &unityScale;
        else
            refuse( "unknown scale" );
    }
    else
    {
        const JSON& customValue = object( scaleValue );
        checkKeys( customValue, { "iu_per_mm" } );
        custom.emplace( decodeBits( customValue.at( "iu_per_mm" ) ) );
        scale = &*custom;
    }

    const JSON&        arg = aInput.at( "arg" );
    const std::string  fn = readString( aInput.at( "fn" ) );
    const EDA_IU_SCALE& s = *scale;
    JSON               value;

    if( fn == "IUTomm" )
    {
        value = bits( s.IUTomm( readInt( arg ) ) );
    }
    else if( fn == "mmToIU" )
    {
        const double mm = decodeBits( arg );
        guardInt( mm < 0 ? ( mm * s.IU_PER_MM - 0.5 ) : ( mm * s.IU_PER_MM + 0.5 ) );
        value = s.mmToIU( mm );
    }
    else if( fn == "MilsToIU" )
    {
        const int mils = readInt( arg );
        guardInt( roundAway( mils * s.IU_PER_MILS ) );
        value = s.MilsToIU( mils );
    }
    else if( fn == "IUToMils" )
    {
        const int iu = readInt( arg );
        guardInt( roundAway( iu / s.IU_PER_MILS ) );
        value = s.IUToMils( iu );
    }
    else if( fn == "IUToNm" )
    {
        const int    iu = readInt( arg );
        const double factor = 1000000.0 / s.IU_PER_MM;
        int64_t      product;

        if( !( factor >= -9223372036854775808.0 && factor < 9223372036854775808.0 )
            || __builtin_mul_overflow( static_cast<int64_t>( iu ), static_cast<int64_t>( factor ),
                                       &product ) )
        {
            refuse( UNDEFINED );
        }

        value = s.IUToNm( iu );
    }
    else if( fn == "NmToIU" )
    {
        const int64_t nm = readInt64( arg );
        guardInt( roundAway( static_cast<double>( nm ) * s.IU_PER_MM / 1000000.0 ) );
        value = s.NmToIU( nm );
    }
    else if( fn == "NmToIUD" )
    {
        value = bits( s.NmToIUD( readInt64( arg ) ) );
    }
    else
    {
        refuse( "unknown function" );
    }

    return JSON{ { "fields", scaleFields( s ) }, { "value", value } };
}


// ---------------------------------------------------------------------------------------------
// UTIL::CFG_MAP.

JSON runConfigMap( const JSON& aInput )
{
    checkKeys( aInput, { "op", "kind", "map", "lookups" } );
    const std::string kind = readString( aInput.at( "kind" ) );

    if( kind != "int" && kind != "rotation_dir" )
        refuse( "unknown kind" );

    UTIL::CFG_MAP<int>          map;
    UTIL::CFG_MAP<ROTATION_DIR> typed;

    for( const JSON& entry : readList( aInput.at( "map" ) ) )
    {
        const JSON& pair = array( entry );

        if( pair.size() != 2 )
            refuse( "expected pair" );

        const int  native = readInt( pair[0] );
        const long conf = readInt64( pair[1] );
        map.emplace_back( native, conf );
        typed.emplace_back( static_cast<ROTATION_DIR>( native ), conf );
    }

    JSON out = JSON::array();

    for( const JSON& lookupValue : readList( aInput.at( "lookups" ) ) )
    {
        const JSON& lookup = object( lookupValue );
        checkKeys( lookup, { "fn", "arg" } );
        const JSON&       arg = lookup.at( "arg" );
        const std::string fn = readString( lookup.at( "fn" ) );

        if( fn != "conf" && fn != "val" )
            refuse( "unknown function" );

        if( fn == "conf" )
        {
            const int val = readInt( arg );

            // aMap[0] of an empty vector is undefined.
            if( map.empty() )
                refuse( UNDEFINED );

            if( kind == "int" )
                out.push_back( UTIL::GetConfigForVal( map, val ) );
            else
                out.push_back( UTIL::GetConfigForVal( typed, static_cast<ROTATION_DIR>( val ) ) );
        }
        else
        {
            const long conf = readInt64( arg );

            if( map.empty() )
                refuse( UNDEFINED );

            if( kind == "int" )
                out.push_back( UTIL::GetValFromConfig( map, conf ) );
            else
                out.push_back( static_cast<int>( UTIL::GetValFromConfig( typed, conf ) ) );
        }
    }

    return out;
}


// ---------------------------------------------------------------------------------------------
// ARRAY_OPTIONS and its subclasses.

/// ARRAY_OPTIONS with its pure virtual members implemented (never called by a request).
struct PROBE_ARRAY_OPTIONS : ARRAY_OPTIONS
{
    using ARRAY_OPTIONS::ARRAY_OPTIONS;

    TRANSFORM GetTransform( int, const VECTOR2I& ) const override
    {
        throw std::logic_error( "not reached" );
    }

    int GetArraySize() const override { throw std::logic_error( "not reached" ); }

    wxString GetItemNumber( int ) const override { throw std::logic_error( "not reached" ); }
};


JSON optionsState( const ARRAY_OPTIONS& aOptions )
{
    return JSON::array( { static_cast<int>( aOptions.*get( P001_OPT_TYPE() ) ),
                          aOptions.*get( P001_OPT_NUMBER() ), aOptions.*get( P001_OPT_ARRANGE() ),
                          aOptions.*get( P001_OPT_REANNOTATE() ),
                          aOptions.*get( P001_OPT_START() ) } );
}


JSON optionsSteps( ARRAY_OPTIONS& aOptions, const JSON& aSteps )
{
    JSON out = JSON::array();

    for( const JSON& stepValue : aSteps )
    {
        const JSON&       step = object( stepValue );
        const std::string name = readString( field( step, "do" ) );

        if( name == "SetShouldNumber" || name == "SetShouldArrangeSelection"
            || name == "SetSShouldReannotateFootprints" || name == "SetNumberingStartIsSpecified" )
        {
            checkKeys( step, { "do", "value" } );
            const bool v = readBool( step.at( "value" ) );

            if( name == "SetShouldNumber" )
                aOptions.SetShouldNumber( v );
            else if( name == "SetShouldArrangeSelection" )
                aOptions.SetShouldArrangeSelection( v );
            else if( name == "SetSShouldReannotateFootprints" )
                aOptions.SetSShouldReannotateFootprints( v );
            else
                aOptions.SetNumberingStartIsSpecified( v );

            out.push_back( nullptr );
        }
        else if( name == "ShouldNumberItems" || name == "ShouldArrangeSelection"
                 || name == "ShouldReannotateFootprints" || name == "GetNumberingStartIsSpecified" )
        {
            checkKeys( step, { "do" } );

            if( name == "ShouldNumberItems" )
                out.push_back( aOptions.ShouldNumberItems() );
            else if( name == "ShouldArrangeSelection" )
                out.push_back( aOptions.ShouldArrangeSelection() );
            else if( name == "ShouldReannotateFootprints" )
                out.push_back( aOptions.ShouldReannotateFootprints() );
            else
                out.push_back( aOptions.GetNumberingStartIsSpecified() );
        }
        else
        {
            refuse( "unknown step" );
        }
    }

    return out;
}


JSON runArrayOptions( const JSON& aInput )
{
    checkKeys( aInput, { "op", "type", "steps" } );
    const int type = readInt( aInput.at( "type" ) );

    // ARRAY_TYPE_T is unscoped without a fixed type: values 0..1.
    if( type < 0 || type > 1 )
        refuse( UNDEFINED );

    const JSON&         steps = readList( aInput.at( "steps" ) );
    PROBE_ARRAY_OPTIONS options( static_cast<ARRAY_OPTIONS::ARRAY_TYPE_T>( type ) );
    const JSON          initial = optionsState( options );
    const JSON          results = optionsSteps( options, steps );
    return JSON{ { "initial", initial }, { "results", results }, { "state", optionsState( options ) } };
}


JSON vec( const VECTOR2I& aVector )
{
    return JSON::array( { aVector.x, aVector.y } );
}


JSON axis( const ARRAY_AXIS& aAxis )
{
    return JSON::array( { static_cast<int>( aAxis.*get( P001_AXIS_TYPE() ) ),
                          aAxis.*get( P001_AXIS_OFFSET() ), aAxis.*get( P001_AXIS_STEP() ),
                          aAxis.*get( P001_AXIS_LOWER() ) } );
}


bool readMode( const JSON& aInput )
{
    const std::string mode = readString( aInput.at( "mode" ) );

    if( mode == "production" )
        return true;

    if( mode != "fixture" )
        refuse( "unknown mode" );

    return false;
}


/// ARRAY_GRID_OPTIONS::GetTransform (getGridCoords) on an axis of size 0.
constexpr const char* GRID_COORDS_UNDEFINED =
        "undefined: ARRAY_GRID_OPTIONS::getGridCoords evaluates n % axisSize with axisSize 0";


/// One override call on the constructed options (GetTransform with its position), or none.
/// aGridAxis is a grid's axisSize ( m_horizontalThenVertical ? m_nx : m_ny ), or nullopt for
/// circular options.
///
/// No request changes the grid or circular members, so GetTransform runs on the default state.
/// The grid body's integer n % axisSize with axisSize 0 is undefined and refused first. The
/// circular body's 360.0 * n / double( m_nPts ) is a double division by 0 (NaN or an
/// infinity), which EDA_ANGLE::Normalize maps to 0, so with the default centre and
/// m_rotateItems false the genuine override gives a defined result.
JSON virtualCall( const ARRAY_OPTIONS& aOptions, const JSON& aCall, std::optional<int> aGridAxis )
{
    if( aCall.is_null() )
        return nullptr;

    const JSON& call = object( aCall );
    const bool  transform = call.contains( "fn" ) && call.at( "fn" ).is_string()
                           && call.at( "fn" ).get<std::string>() == "GetTransform";

    if( transform )
        checkKeys( call, { "fn", "n", "pos" } );
    else
        checkKeys( call, { "fn", "n" } );

    const int         n = readInt( call.at( "n" ) );
    const std::string fn = readString( call.at( "fn" ) );

    if( fn == "GetArraySize" )
        return aOptions.GetArraySize();

    if( fn == "GetItemNumber" )
        return aOptions.GetItemNumber( n ).utf8_string();

    if( fn == "GetTransform" )
    {
        const JSON& pos = array( call.at( "pos" ) );

        if( pos.size() != 2 )
            refuse( "expected pair" );

        const VECTOR2I position( readInt( pos.at( 0 ) ), readInt( pos.at( 1 ) ) );

        if( aGridAxis && ( *aGridAxis == 0 || ( *aGridAxis == -1 && n == INT_MIN ) ) )
            refuse( GRID_COORDS_UNDEFINED );

        const ARRAY_OPTIONS::TRANSFORM t = aOptions.GetTransform( n, position );
        return JSON{ { "offset", vec( t.m_offset ) },
                     { "rotation", bits( t.m_rotation.AsDegrees() ) } };
    }

    refuse( "unknown function" );
}


JSON runArrayGrid( const JSON& aInput )
{
    checkKeys( aInput, { "op", "mode", "steps", "call" } );
    const bool         production = readMode( aInput );
    const JSON&        steps = readList( aInput.at( "steps" ) );
    const JSON&        call = aInput.at( "call" );
    ARRAY_GRID_OPTIONS g;
    const JSON         results = optionsSteps( g, steps );
    JSON               state = {
        { "base", optionsState( g ) },
        { "centred", g.m_centred },
        { "nx", g.m_nx },
        { "ny", g.m_ny },
        { "horizontal_then_vertical", g.m_horizontalThenVertical },
        { "reverse_numbering_alternate", g.m_reverseNumberingAlternate },
        { "delta", vec( g.m_delta ) },
        { "offset", vec( g.m_offset ) },
        { "stagger", g.m_stagger },
        { "stagger_rows", g.m_stagger_rows },
        { "two_d_array_numbering", g.m_2dArrayNumbering },
    };

    if( production )
        state["axes"] = JSON::array( { axis( g.m_pri_axis ), axis( g.m_sec_axis ) } );

    // const int axisSize = m_horizontalThenVertical ? m_nx : m_ny; (long to int).
    const JSON called =
            virtualCall( g, call, int( g.m_horizontalThenVertical ? g.m_nx : g.m_ny ) );
    return JSON{ { "results", results }, { "state", state }, { "call", called } };
}


JSON runArrayCircular( const JSON& aInput )
{
    checkKeys( aInput, { "op", "mode", "steps", "call" } );
    const bool             production = readMode( aInput );
    const JSON&            steps = readList( aInput.at( "steps" ) );
    const JSON&            call = aInput.at( "call" );
    ARRAY_CIRCULAR_OPTIONS c;
    const JSON             results = optionsSteps( c, steps );
    JSON                   state = {
        { "base", optionsState( c ) },
        { "n_pts", c.m_nPts },
        { "angle", bits( c.m_angle.AsDegrees() ) },
        { "angle_offset", bits( c.m_angleOffset.AsDegrees() ) },
        { "clockwise", c.m_clockwise },
        { "centre", vec( c.m_centre ) },
        { "rotate_items", c.m_rotateItems },
    };

    if( production )
        state["axes"] = JSON::array( { axis( c.m_axis ) } );

    const JSON called = virtualCall( c, call, std::nullopt );
    return JSON{ { "results", results }, { "state", state }, { "call", called } };
}


// ---------------------------------------------------------------------------------------------
// BASE_SET.

/// ParseHex with aStart at the start of its buffer.
constexpr const char* PARSE_HEX_UNDEFINED =
        "undefined: BASE_SET::ParseHex forms aStart - 1 before the buffer";

constexpr size_t SLOTS = 8;
using SLOT_ARRAY = std::array<std::optional<BASE_SET>, SLOTS>;


size_t slotIndex( const JSON& aValue )
{
    const int n = readInt( aValue );

    if( n < 0 || size_t( n ) >= SLOTS )
        refuse( "slot out of range" );

    return size_t( n );
}


uint64_t readSize( const JSON& aValue )
{
    const uint64_t n = readUint64( aValue );

    if( n > MAX_BITS )
        refuse( "integer out of range" );

    return n;
}


uint64_t readPosition( const JSON& aValue )
{
    const uint64_t n = readUint64( aValue );

    if( n > MAX_BITS && n != UINT64_MAX )
        refuse( "integer out of range" );

    return n;
}


BASE_SET& filled( SLOT_ARRAY& aSlots, const JSON& aValue )
{
    std::optional<BASE_SET>& slot = aSlots[slotIndex( aValue )];

    if( !slot )
        refuse( "empty slot" );

    return *slot;
}


void store( SLOT_ARRAY& aSlots, const JSON& aValue, BASE_SET aSet )
{
    aSlots[slotIndex( aValue )] = std::move( aSet );
}


JSON state( const BASE_SET& aSet )
{
    JSON blocks = JSON::array();

    for( size_t i = 0; i < aSet.num_blocks(); ++i )
        blocks.push_back( hex64( aSet.data()[i] ) );

    return JSON{ { "size", aSet.size() }, { "blocks", blocks } };
}


/// The first position outside the block storage.
uint64_t storage( const BASE_SET& aSet )
{
    return uint64_t( aSet.num_blocks() ) * 64;
}


/// A position whose single-bit write is defined: SIZE_MAX wraps pos + 1 to 0.
void guardWrite( uint64_t aPos )
{
    if( aPos == UINT64_MAX )
        refuse( UNDEFINED );
}


size_t readCount( const JSON& aValue )
{
    const int n = readInt( aValue );

    if( n < 0 || size_t( n ) > LIMIT )
        refuse( "integer out of range" );

    return size_t( n );
}


uint64_t iterPos( const BASE_SET& aSet, const JSON& aValue )
{
    if( aValue.is_string() )
    {
        const std::string s = aValue.get<std::string>();

        if( s == "begin" )
            return 0;

        if( s == "end" )
            return aSet.size();

        refuse( "unknown position" );
    }

    return readUint64( aValue );
}


int ordering( std::strong_ordering aOrder )
{
    return aOrder < 0 ? -1 : aOrder > 0 ? 1 : 0;
}


template <typename IT, typename SET>
JSON iteratorProgram( SET aSet, const BASE_SET& aRead, uint64_t aA, uint64_t aB, int64_t aAdd,
                      bool aDeref )
{
    IT a( aSet, aA );
    IT b( aSet, aB );

    // operator- converts both positions to ptrdiff_t (modular) and subtracts: an overflow is
    // undefined.
    std::ptrdiff_t difference;

    if( __builtin_sub_overflow( static_cast<std::ptrdiff_t>( aA ), static_cast<std::ptrdiff_t>( aB ),
                                &difference ) )
    {
        refuse( UNDEFINED );
    }

    const std::ptrdiff_t diff = a - b;
    const bool           eq = a == b;
    const int            cmp = ordering( a <=> b );
    const IT             plus = a + aAdd;
    IT                   inc = a;
    ++inc;
    // operator+ and operator++ give no position accessor; it is recovered as a difference
    // from begin() on the same set, as both members compute.
    const IT  begin( aSet, 0 );
    JSON      deref = nullptr;

    if( aDeref )
    {
        if( aA >= storage( aRead ) )
            refuse( UNDEFINED );

        deref = *a;
    }

    return JSON{ { "a", hex64( aA ) },
                 { "b", hex64( aB ) },
                 { "diff", diff },
                 { "eq", eq },
                 { "cmp", cmp },
                 { "plus", hex64( static_cast<uint64_t>( plus - begin ) ) },
                 { "inc", hex64( static_cast<uint64_t>( inc - begin ) ) },
                 { "deref", deref } };
}


JSON baseSetStep( SLOT_ARRAY& aSlots, const JSON& aStep )
{
    const JSON&       s = object( aStep );
    const std::string name = readString( field( s, "do" ) );

    if( name == "new" )
    {
        checkKeys( s, { "do", "slot", "size" } );
        const uint64_t n = readSize( s.at( "size" ) );
        store( aSlots, s.at( "slot" ), BASE_SET( n ) );
        return nullptr;
    }

    if( name == "default" )
    {
        checkKeys( s, { "do", "slot" } );
        store( aSlots, s.at( "slot" ), BASE_SET() );
        return nullptr;
    }

    if( name == "copy" )
    {
        checkKeys( s, { "do", "slot", "from" } );
        BASE_SET copy( filled( aSlots, s.at( "from" ) ) );
        store( aSlots, s.at( "slot" ), copy );
        return nullptr;
    }

    if( name == "assign" )
    {
        checkKeys( s, { "do", "slot", "from" } );
        const BASE_SET copy( filled( aSlots, s.at( "from" ) ) );
        filled( aSlots, s.at( "slot" ) ) = copy;
        return nullptr;
    }

    if( name == "set" || name == "reset" || name == "flip" )
    {
        checkKeys( s, { "do", "slot", "pos" } );
        BASE_SET&      target = filled( aSlots, s.at( "slot" ) );
        const uint64_t pos = readPosition( s.at( "pos" ) );
        guardWrite( pos );

        if( name == "set" )
            target.set( pos );
        else if( name == "reset" )
            target.reset( pos );
        else
            target.flip( pos );

        return nullptr;
    }

    if( name == "set_value" )
    {
        checkKeys( s, { "do", "slot", "pos", "value" } );
        BASE_SET&      target = filled( aSlots, s.at( "slot" ) );
        const uint64_t pos = readPosition( s.at( "pos" ) );
        const bool     value = readBool( s.at( "value" ) );
        guardWrite( pos );
        target.set( pos, value );
        return nullptr;
    }

    if( name == "set_all" || name == "reset_all" || name == "flip_all" )
    {
        checkKeys( s, { "do", "slot" } );
        BASE_SET& target = filled( aSlots, s.at( "slot" ) );

        if( name == "set_all" )
            target.set();
        else if( name == "reset_all" )
            target.reset();
        else
            target.flip();

        return nullptr;
    }

    if( name == "not" )
    {
        checkKeys( s, { "do", "slot", "from" } );
        BASE_SET result = ~filled( aSlots, s.at( "from" ) );
        store( aSlots, s.at( "slot" ), std::move( result ) );
        return nullptr;
    }

    if( name == "and_assign" || name == "or_assign" || name == "xor_assign" )
    {
        checkKeys( s, { "do", "slot", "other" } );
        BASE_SET& other = filled( aSlots, s.at( "other" ) );
        BASE_SET& target = filled( aSlots, s.at( "slot" ) );

        if( name == "and_assign" )
            target &= other;
        else if( name == "or_assign" )
            target |= other;
        else
            target ^= other;

        return nullptr;
    }

    if( name == "and" || name == "or" || name == "xor" )
    {
        checkKeys( s, { "do", "slot", "lhs", "rhs" } );
        const BASE_SET& lhs = filled( aSlots, s.at( "lhs" ) );
        const BASE_SET& rhs = filled( aSlots, s.at( "rhs" ) );
        BASE_SET        result = name == "and" ? ( lhs & rhs ) : name == "or" ? ( lhs | rhs )
                                                                              : ( lhs ^ rhs );
        store( aSlots, s.at( "slot" ), std::move( result ) );
        return nullptr;
    }

    if( name == "resize" )
    {
        checkKeys( s, { "do", "slot", "size", "value" } );
        BASE_SET&      target = filled( aSlots, s.at( "slot" ) );
        const uint64_t n = readSize( s.at( "size" ) );
        const bool     value = readBool( s.at( "value" ) );
        target.resize( n, value );
        return nullptr;
    }

    if( name == "assign_index" )
    {
        checkKeys( s, { "do", "slot", "pos", "value" } );
        BASE_SET&      target = filled( aSlots, s.at( "slot" ) );
        const uint64_t pos = readPosition( s.at( "pos" ) );
        const bool     value = readBool( s.at( "value" ) );

        if( pos >= storage( target ) )
            refuse( UNDEFINED );

        target[pos] = value;
        return nullptr;
    }

    // Both unprefixed overloads would pass aStart at the start of the string's buffer; the
    // aStart - 1 ParseHex forms before its loop is then undefined ([expr.add]), so they are
    // refused before the call.
    if( name == "parse_hex" )
    {
        checkKeys( s, { "do", "slot", "bytes" } );
        filled( aSlots, s.at( "slot" ) );
        readBytes( s.at( "bytes" ) );
        refuse( PARSE_HEX_UNDEFINED );
    }

    if( name == "parse_hex_n" )
    {
        checkKeys( s, { "do", "slot", "bytes", "count" } );
        filled( aSlots, s.at( "slot" ) );
        const std::string buffer = readBytes( s.at( "bytes" ) );
        const int         count = readInt( s.at( "count" ) );

        // ParseHex reads aStart[aCount - 1] down to aStart[0].
        if( count < 0 || size_t( count ) > buffer.size() )
            refuse( UNDEFINED );

        refuse( PARSE_HEX_UNDEFINED );
    }

    // ParseHex( buffer.data() + prefix.size(), count ) on buffer = prefix + bytes (exactly that
    // many chars): aStart is inside the array with at least one element before it, and count is
    // at most the bytes after aStart, so every pointer the parser forms is inside the array.
    if( name == "parse_hex_at" )
    {
        checkKeys( s, { "do", "slot", "prefix", "bytes", "count" } );
        BASE_SET&         target = filled( aSlots, s.at( "slot" ) );
        const std::string prefix = readBytes( s.at( "prefix" ) );
        const std::string text = readBytes( s.at( "bytes" ) );
        const int         count = readInt( s.at( "count" ) );

        if( count < 0 || size_t( count ) > text.size() )
            refuse( "integer out of range" );

        if( prefix.empty() )
            refuse( PARSE_HEX_UNDEFINED );

        std::vector<char> buffer( prefix.begin(), prefix.end() );
        buffer.insert( buffer.end(), text.begin(), text.end() );
        return target.ParseHex( buffer.data() + prefix.size(), count );
    }

    if( name == "state" )
    {
        checkKeys( s, { "do", "slot" } );
        return state( filled( aSlots, s.at( "slot" ) ) );
    }

    if( name == "test" )
    {
        checkKeys( s, { "do", "slot", "pos" } );
        const BASE_SET& set = filled( aSlots, s.at( "slot" ) );
        const uint64_t  pos = readPosition( s.at( "pos" ) );

        if( pos >= storage( set ) )
            refuse( UNDEFINED );

        return bool( set[pos] );
    }

    if( name == "compare" || name == "lt" )
    {
        checkKeys( s, { "do", "a", "b" } );
        const BASE_SET& a = filled( aSlots, s.at( "a" ) );
        const BASE_SET& b = filled( aSlots, s.at( "b" ) );

        if( name == "compare" )
            return a.compare( b );

        return a < b;
    }

    if( name == "fmt_bin" || name == "fmt_hex" || name == "hash" || name == "set_bits"
        || name == "set_bits_reverse" )
    {
        checkKeys( s, { "do", "slot" } );
        const BASE_SET& set = filled( aSlots, s.at( "slot" ) );

        if( name == "fmt_bin" )
            return set.FmtBin();

        if( name == "fmt_hex" )
            return set.FmtHex();

        if( name == "hash" )
            return hex64( std::hash<BASE_SET>()( set ) );

        JSON out = JSON::array();

        if( name == "set_bits" )
        {
            for( auto it = set.set_bits_begin(); it != set.set_bits_end(); ++it )
                out.push_back( *it );
        }
        else
        {
            for( auto it = set.set_bits_rbegin(); it != set.set_bits_rend(); ++it )
                out.push_back( *it );
        }

        return out;
    }

    if( name == "set_bits_from" )
    {
        checkKeys( s, { "do", "slot", "index", "steps" } );
        const BASE_SET& set = filled( aSlots, s.at( "slot" ) );
        const uint64_t  index = readUint64( s.at( "index" ) );
        const size_t    steps = readCount( s.at( "steps" ) );
        BASE_SET::set_bits_iterator       it( set, index );
        const BASE_SET::set_bits_iterator end = set.set_bits_end();
        JSON out = JSON::array( { JSON::array( { hex64( *it ), it == end } ) } );

        for( size_t i = 0; i < steps; ++i )
        {
            ++it;
            out.push_back( JSON::array( { hex64( *it ), it == end } ) );
        }

        return out;
    }

    if( name == "set_bits_reverse_from" )
    {
        checkKeys( s, { "do", "slot", "index", "steps" } );
        const BASE_SET& set = filled( aSlots, s.at( "slot" ) );
        const int64_t   index = readInt64( s.at( "index" ) );
        const size_t    steps = readCount( s.at( "steps" ) );

        // The constructor reads test( index ) first; below the storage every later read is.
        if( index >= 0 && uint64_t( index ) >= storage( set ) )
            refuse( UNDEFINED );

        BASE_SET::set_bits_reverse_iterator it( set, index );
        JSON out = JSON::array( { *it } );

        for( size_t i = 0; i < steps; ++i )
        {
            // --m_index of SSIZE_MIN overflows.
            if( *it == INT64_MIN )
                refuse( UNDEFINED );

            ++it;
            out.push_back( *it );
        }

        return out;
    }

    if( name == "iter" )
    {
        checkKeys( s, { "do", "slot", "const", "a", "b", "add", "deref" } );
        BASE_SET&      set = filled( aSlots, s.at( "slot" ) );
        const bool     constant = readBool( s.at( "const" ) );
        const uint64_t a = iterPos( set, s.at( "a" ) );
        const uint64_t b = iterPos( set, s.at( "b" ) );
        const int64_t  add = readInt64( s.at( "add" ) );
        const bool     deref = readBool( s.at( "deref" ) );

        if( constant )
        {
            const BASE_SET& constSet = set;
            return iteratorProgram<BASE_SET::const_iterator>( &constSet, set, a, b, add, deref );
        }

        return iteratorProgram<BASE_SET::iterator>( &set, set, a, b, add, deref );
    }

    refuse( "unknown step" );
}


JSON runBaseSet( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    const JSON& steps = readList( aInput.at( "steps" ) );
    SLOT_ARRAY  slots;
    JSON        out = JSON::array();

    for( const JSON& step : steps )
        out.push_back( baseSetStep( slots, step ) );

    JSON finals = JSON::array();

    for( const std::optional<BASE_SET>& slot : slots )
        finals.push_back( slot ? state( *slot ) : JSON( nullptr ) );

    return JSON{ { "results", out }, { "slots", finals } };
}


// ---------------------------------------------------------------------------------------------
// CLIPBOARD_MIME_DATA.

JSON runClipboardMime( const JSON& aInput )
{
    checkKeys( aInput, { "op" } );
    const CLIPBOARD_MIME_DATA data;
    return JSON{ { "mime_type", data.m_mimeType.utf8_string() },
                 { "data_len", data.m_data.GetDataLen() },
                 { "buf_size", data.m_data.GetBufSize() },
                 { "image", data.m_image.has_value() } };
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

    if( op == "iu_scale" )
        return runIuScale( input );

    if( op == "config_map" )
        return runConfigMap( input );

    if( op == "array_options" )
        return runArrayOptions( input );

    if( op == "array_grid" )
        return runArrayGrid( input );

    if( op == "array_circular" )
        return runArrayCircular( input );

    if( op == "base_set" )
        return runBaseSet( input );

    if( op == "column_formatter" )
        return oracle::IncludePureP001ColumnFormatter( input );

    if( op == "clipboard_mime" )
        return runClipboardMime( input );

    if( op == "defaults" )
        return oracle::IncludePureP001Defaults( input );

    refuse( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterIncludePureP001( REGISTRY& aRegistry )
{
    aRegistry.Add( INCLUDE_PURE_P001_UNIT, "base_set.h", run );
}
} // namespace oracle
