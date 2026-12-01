// SPDX-License-Identifier: GPL-3.0-or-later
// The unchanged pinned IDF headers supply every owned inline body. Genuine constructors
// from io-idf-reference initialise fixtures; their state is not constructor parity evidence.
// Private member pointers use explicit instantiation ([temp.spec]); no header is rewritten.
#include "registry.h"
#include <io/idf/idf_common.h>
#include <io/idf/idf_helpers.h>
#include <io/idf/idf_outlines.h>
#include <bit>
#include <climits>
#include <cstdint>
#include <iomanip>
#include <iterator>
#include <memory>
#include <sstream>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* IDF_HEADER_UNIT = "common.io.idf.application.pure.p001";
constexpr size_t LIMIT = 4096;
constexpr size_t BYTES_LIMIT = 65536;

template <typename TAG, typename TAG::TYPE MEMBER>
struct ACCESS
{
    friend typename TAG::TYPE member( TAG ) { return MEMBER; }
};

struct DIR
{
    using TYPE = double IDF_OUTLINE::*;
    friend TYPE member( DIR );
};
template struct ACCESS<DIR, &IDF_OUTLINE::dir>;

struct SEGMENTS
{
    using TYPE = std::list<IDF_SEGMENT*> IDF_OUTLINE::*;
    friend TYPE member( SEGMENTS );
};
template struct ACCESS<SEGMENTS, &IDF_OUTLINE::outline>;

struct OWNER
{
    using TYPE = IDF3::KEY_OWNER IDF_DRILL_DATA::*;
    friend TYPE member( OWNER );
};
template struct ACCESS<OWNER, &IDF_DRILL_DATA::owner>;

struct ERROR_MESSAGE
{
    using TYPE = std::string BOARD_OUTLINE::*;
    friend TYPE member( ERROR_MESSAGE );
};
template struct ACCESS<ERROR_MESSAGE, &BOARD_OUTLINE::errormsg>;

[[noreturn]] void fail( const char* aMessage )
{
    throw std::invalid_argument( aMessage );
}

void keys( const JSON& aValue, std::initializer_list<const char*> aFields )
{
    if( aValue.size() != aFields.size() )
        fail( "unexpected or missing field" );

    for( const char* name : aFields )
        if( !aValue.contains( name ) )
            fail( "unexpected or missing field" );
}

const JSON& object( const JSON& aValue )
{
    if( !aValue.is_object() )
        fail( "expected object" );
    return aValue;
}

const JSON& array( const JSON& aValue )
{
    if( !aValue.is_array() )
        fail( "expected array" );
    return aValue;
}

std::string operation( const JSON& aValue )
{
    if( !aValue.contains( "op" ) || !aValue.at( "op" ).is_string() )
        fail( "expected op string" );
    return aValue.at( "op" ).get<std::string>();
}

bool lowerHex( const std::string& aValue )
{
    for( char c : aValue )
        if( !( c >= '0' && c <= '9' ) && !( c >= 'a' && c <= 'f' ) )
            return false;
    return true;
}

double decodeBits( const JSON& aValue )
{
    if( !aValue.is_string() )
        fail( "expected hex" );
    const std::string s = aValue.get<std::string>();
    if( s.size() != 16 || !lowerHex( s ) )
        fail( "invalid hex" );
    return std::bit_cast<double>( static_cast<uint64_t>( std::stoull( s, nullptr, 16 ) ) );
}

std::string bits( double aValue )
{
    std::ostringstream s;
    s << std::hex << std::setfill( '0' ) << std::setw( 16 ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}

std::string decodeBytes( const JSON& aValue )
{
    if( !aValue.is_string() )
        fail( "expected bytes" );
    const std::string s = aValue.get<std::string>();
    if( s.size() > 2 * BYTES_LIMIT )
        fail( "too many bytes" );
    if( s.size() % 2 || !lowerHex( s ) )
        fail( "invalid bytes" );
    std::string out;
    out.reserve( s.size() / 2 );
    for( size_t i = 0; i < s.size(); i += 2 )
        out += static_cast<char>( std::stoul( s.substr( i, 2 ), nullptr, 16 ) );
    return out;
}

std::string hexBytes( const std::string& aValue )
{
    constexpr char HEX[] = "0123456789abcdef";
    std::string out;
    for( unsigned char c : aValue )
    {
        out += HEX[c >> 4];
        out += HEX[c & 15];
    }
    return out;
}

IDF_POINT readPoint( const JSON& aValue )
{
    array( aValue );
    if( aValue.size() != 2 )
        fail( "expected two components" );
    // Separate evaluations preserve the Rust validator's left-to-right error order.
    double x = decodeBits( aValue.at( 0 ) );
    double y = decodeBits( aValue.at( 1 ) );
    return IDF_POINT( x, y );
}

JSON point( const IDF_POINT& aPoint )
{
    return JSON::array( { bits( aPoint.x ), bits( aPoint.y ) } );
}

IDF_SEGMENT readSegment( const JSON& aValue )
{
    object( aValue );
    keys( aValue, { "start", "end", "center", "angle", "offset", "radius" } );
    IDF_SEGMENT s;
    s.startPoint = readPoint( aValue.at( "start" ) );
    s.endPoint = readPoint( aValue.at( "end" ) );
    s.center = readPoint( aValue.at( "center" ) );
    s.angle = decodeBits( aValue.at( "angle" ) );
    s.offsetAngle = decodeBits( aValue.at( "offset" ) );
    s.radius = decodeBits( aValue.at( "radius" ) );
    return s;
}

JSON segment( const IDF_SEGMENT* aSegment )
{
    if( !aSegment )
        return nullptr;
    return { { "start", point( aSegment->startPoint ) }, { "end", point( aSegment->endPoint ) },
             { "center", point( aSegment->center ) }, { "angle", bits( aSegment->angle ) },
             { "offset", bits( aSegment->offsetAngle ) }, { "radius", bits( aSegment->radius ) } };
}

JSON state( IDF_OUTLINE& aOutline )
{
    JSON segments = JSON::array();
    for( auto it = aOutline.begin(); it != aOutline.end(); ++it )
        segments.push_back( segment( *it ) );
    return { { "dir", bits( aOutline.*member( DIR{} ) ) }, { "segments", segments } };
}

struct STEP
{
    std::string op;
    size_t index = 0;
    std::unique_ptr<IDF_SEGMENT> segment;
};

STEP readStep( const JSON& aValue )
{
    object( aValue );
    STEP step;
    step.op = operation( aValue );
    if( step.op == "size" || step.op == "empty" || step.op == "front" || step.op == "back"
        || step.op == "iterate" || step.op == "end_distance" || step.op == "clear"
        || step.op == "reconstruct" )
        keys( aValue, { "op" } );
    else if( step.op == "set_front" || step.op == "set_back" || step.op == "set_at" )
    {
        if( step.op == "set_at" )
        {
            keys( aValue, { "op", "index", "segment" } );
            step.index = oracle::Integer( aValue, "index", 0, LIMIT );
        }
        else
            keys( aValue, { "op", "segment" } );
        if( !aValue.at( "segment" ).is_null() )
            step.segment = std::make_unique<IDF_SEGMENT>( readSegment( aValue.at( "segment" ) ) );
    }
    else
        fail( "unknown step" );
    return step;
}

JSON outline( const JSON& aInput )
{
    keys( aInput, { "op", "fixture", "steps" } );
    auto o = std::make_unique<IDF_OUTLINE>();
    const JSON& fixture = aInput.at( "fixture" );
    if( !fixture.is_null() )
    {
        object( fixture );
        keys( fixture, { "dir", "segments" } );
        o.get()->*member( DIR{} ) = decodeBits( fixture.at( "dir" ) );
        const JSON& list = array( fixture.at( "segments" ) );
        if( list.size() > LIMIT )
            fail( "too many segments" );
        for( const JSON& s : list )
        {
            std::unique_ptr<IDF_SEGMENT> item;
            if( !s.is_null() )
                item = std::make_unique<IDF_SEGMENT>( readSegment( s ) );
            ( o.get()->*member( SEGMENTS{} ) ).push_back( item.get() );
            item.release();
        }
    }
    const JSON& list = array( aInput.at( "steps" ) );
    if( list.size() > LIMIT )
        fail( "too many steps" );
    std::vector<STEP> steps;
    for( const JSON& s : list )
        steps.push_back( readStep( s ) );
    JSON initial = state( *o );
    JSON results = JSON::array();
    for( STEP& s : steps )
    {
        JSON value = nullptr;
        if( ( s.op == "front" || s.op == "back" || s.op == "set_front" || s.op == "set_back" )
            && o->empty() )
            fail( "undefined outline operation" );
        if( s.op == "set_at" && s.index >= o->size() )
            fail( "undefined outline operation" );
        if( s.op == "size" )
            value = o->size();
        else if( s.op == "empty" )
            value = o->empty();
        else if( s.op == "front" )
            value = segment( o->front() );
        else if( s.op == "back" )
            value = segment( o->back() );
        else if( s.op == "iterate" )
            value = state( *o ).at( "segments" );
        else if( s.op == "end_distance" )
            value = std::distance( o->begin(), o->end() );
        else if( s.op == "clear" )
            o->Clear();
        else if( s.op == "reconstruct" )
            o = std::make_unique<IDF_OUTLINE>();
        else
        {
            // Replacing the pointer itself is defined even when it is null. Delete the
            // displaced allocation first; the header accessor does not own that cleanup.
            auto it = o->begin();
            if( s.op == "set_back" )
                it = std::prev( o->end() );
            else if( s.op == "set_at" )
                std::advance( it, s.index );
            IDF_SEGMENT*& slot = s.op == "set_front" ? o->front()
                                : s.op == "set_back" ? o->back() : *it;
            delete slot;
            slot = s.segment.release();
        }
        results.push_back( { { "state", state( *o ) }, { "value", value } } );
    }
    return { { "initial", initial }, { "steps", results } };
}

JSON constants()
{
    JSON enums = JSON::object();
    // Enumerators below are actual scoped C++ expressions, never copied numeric results.
#define ENUM_VALUE( TYPE, NAME ) enums[#TYPE][#NAME] = static_cast<int>( IDF3::TYPE::NAME )
    ENUM_VALUE( FILE_STATE, FILE_START );
    ENUM_VALUE( FILE_STATE, FILE_HEADER );
    ENUM_VALUE( FILE_STATE, FILE_OUTLINE );
    ENUM_VALUE( FILE_STATE, FILE_PLACEMENT );
    ENUM_VALUE( FILE_STATE, FILE_INVALID );
    ENUM_VALUE( FILE_STATE, FILE_ERROR );
    ENUM_VALUE( IDF_VERSION, IDF_V2 );
    ENUM_VALUE( IDF_VERSION, IDF_V3 );
    ENUM_VALUE( KEY_OWNER, UNOWNED );
    ENUM_VALUE( KEY_OWNER, MCAD );
    ENUM_VALUE( KEY_OWNER, ECAD );
    ENUM_VALUE( KEY_HOLETYPE, PIN );
    ENUM_VALUE( KEY_HOLETYPE, VIA );
    ENUM_VALUE( KEY_HOLETYPE, MTG );
    ENUM_VALUE( KEY_HOLETYPE, TOOL );
    ENUM_VALUE( KEY_HOLETYPE, OTHER );
    ENUM_VALUE( KEY_PLATING, PTH );
    ENUM_VALUE( KEY_PLATING, NPTH );
    ENUM_VALUE( KEY_REFDES, BOARD );
    ENUM_VALUE( KEY_REFDES, NOREFDES );
    ENUM_VALUE( KEY_REFDES, PANEL );
    ENUM_VALUE( KEY_REFDES, REFDES );
    ENUM_VALUE( CAD_TYPE, CAD_ELEC );
    ENUM_VALUE( CAD_TYPE, CAD_MECH );
    ENUM_VALUE( CAD_TYPE, CAD_INVALID );
    ENUM_VALUE( IDF_LAYER, LYR_TOP );
    ENUM_VALUE( IDF_LAYER, LYR_BOTTOM );
    ENUM_VALUE( IDF_LAYER, LYR_BOTH );
    ENUM_VALUE( IDF_LAYER, LYR_INNER );
    ENUM_VALUE( IDF_LAYER, LYR_ALL );
    ENUM_VALUE( IDF_LAYER, LYR_INVALID );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_BOARD );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_OTHER );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_PLACE );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_ROUTE );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_PLACE_KEEPOUT );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_ROUTE_KEEPOUT );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_VIA_KEEPOUT );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_GROUP_PLACE );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_COMPONENT );
    ENUM_VALUE( OUTLINE_TYPE, OTLN_INVALID );
    ENUM_VALUE( COMP_TYPE, COMP_ELEC );
    ENUM_VALUE( COMP_TYPE, COMP_MECH );
    ENUM_VALUE( COMP_TYPE, COMP_INVALID );
    ENUM_VALUE( IDF_UNIT, UNIT_MM );
    ENUM_VALUE( IDF_UNIT, UNIT_THOU );
    ENUM_VALUE( IDF_UNIT, UNIT_TNM );
    ENUM_VALUE( IDF_UNIT, UNIT_INVALID );
    ENUM_VALUE( IDF_PLACEMENT, PS_UNPLACED );
    ENUM_VALUE( IDF_PLACEMENT, PS_PLACED );
    ENUM_VALUE( IDF_PLACEMENT, PS_MCAD );
    ENUM_VALUE( IDF_PLACEMENT, PS_ECAD );
    ENUM_VALUE( IDF_PLACEMENT, PS_INVALID );
#undef ENUM_VALUE
    return { { "enums", enums }, { "macros", {
        { "MIN_ANG", bits( MIN_ANG ) }, { "IDF_MIN_DIA_MM", bits( IDF_MIN_DIA_MM ) },
        { "IDF_MIN_DIA_THOU", bits( IDF_MIN_DIA_THOU ) }, { "IDF_MIN_DIA_TNM", IDF_MIN_DIA_TNM },
        { "IDF_THOU_TO_MM", bits( IDF_THOU_TO_MM ) }, { "IDF_TNM_TO_MM", bits( IDF_TNM_TO_MM ) } } } };
}

JSON run( const JSON& aInput )
{
    object( aInput );
    const std::string op = operation( aInput );
    if( op == "constants" )
    {
        keys( aInput, { "op" } );
        return constants();
    }
    if( op == "point" )
    {
        keys( aInput, { "op", "args" } );
        IDF_POINT p = aInput.at( "args" ).is_null() ? IDF_POINT() : readPoint( aInput.at( "args" ) );
        return { { "x", bits( p.x ) }, { "y", bits( p.y ) } };
    }
    if( op == "outline" )
        return outline( aInput );
    if( op == "drill_owner" || op == "drill_construct" )
    {
        keys( aInput, op == "drill_owner" ? std::initializer_list<const char*>{ "op", "owner" }
                                         : std::initializer_list<const char*>{ "op" } );
        int owner = op == "drill_owner" ? oracle::Integer( aInput, "owner", INT_MIN, INT_MAX ) : 0;
        IDF_DRILL_DATA drill;
        if( op == "drill_owner" )
            drill.*member( OWNER{} ) = static_cast<IDF3::KEY_OWNER>( owner );
        return { { "owner", static_cast<int>( drill.GetDrillOwner() ) } };
    }
    if( op == "board_error" || op == "board_construct" )
    {
        keys( aInput, op == "board_error" ? std::initializer_list<const char*>{ "op", "errormsg" }
                                         : std::initializer_list<const char*>{ "op" } );
        std::string error = op == "board_error" ? decodeBytes( aInput.at( "errormsg" ) ) : "";
        BOARD_OUTLINE board;
        if( op == "board_error" )
            board.*member( ERROR_MESSAGE{} ) = error;
        return { { "error", hexBytes( board.GetError() ) } };
    }
    fail( "unknown operation" );
}
} // namespace

namespace oracle
{
void RegisterIoIdfP001( REGISTRY& aRegistry )
{
    aRegistry.Add( IDF_HEADER_UNIT,
                   "IDF_POINT, IDF_OUTLINE, IDF_DRILL_DATA::GetDrillOwner, BOARD_OUTLINE::GetError",
                   run );
}
} // namespace oracle
