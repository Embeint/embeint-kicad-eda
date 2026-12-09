// SPDX-License-Identifier: GPL-3.0-or-later
// Replies come only from the unchanged io-idf-reference source owner. The renamed
// projection checks reached ctype arguments and floating-to-int conversions first.
#include "registry.h"
#include "isolation.h"
#include <io/idf/idf_common.h>
#include <io/idf/idf_helpers.h>
#include <string_utils.h>
#include <algorithm>
#include <bit>
#include <cerrno>
#include <climits>
#include <cstdio>
#include <iomanip>
#include <list>
#include <memory>
#include <sstream>
#include <vector>

namespace idf_guard
{
[[noreturn]] void undefined()
{
    throw std::invalid_argument( "undefined IDF source operation" );
}
int space( char c )
{
    if( c < 0 && c != -1 )
        undefined();
    return std::isspace( c );
}
int upper( char c )
{
    if( c < 0 && c != -1 )
        undefined();
    return std::toupper( c );
}
int integer( double v )
{
    if( !std::isfinite( v ) || std::trunc( v ) < INT_MIN || std::trunc( v ) > INT_MAX )
        undefined();
    return static_cast<int>( v );
}
} // namespace idf_guard
#undef IDF_COMMON_H
#undef IDF_HELPERS_H
namespace idf_checked
{
#include <io/idf/idf_common.h>
#include <io/idf/idf_helpers.h>
#include "reference/idf_checked_common.inc"
#include "reference/idf_checked_helpers.inc"
} // namespace idf_checked
namespace
{
using oracle::JSON;
constexpr const char* UNIT_ID = "common.io.idf.application.thin.replacement.p001";
template <class TAG, typename TAG::TYPE M>
struct ACCESS
{
    friend typename TAG::TYPE member( TAG ) { return M; }
};
#define FIELD( Tag, Class, Type, Name )                                                                                \
    struct Tag                                                                                                         \
    {                                                                                                                  \
        using C = Class;                                                                                               \
        using V = Type;                                                                                                \
        using TYPE = V C::*;                                                                                           \
        friend TYPE    member( Tag );                                                                                  \
    };                                                                                                                 \
    template struct ACCESS<Tag, &Class::Name>;
#define SERVICE( Name, Prefix )                                                                                        \
    FIELD( Name##Dir, Prefix IDF_OUTLINE, double, dir )                                                                \
    FIELD( Name##List, Prefix IDF_OUTLINE, std::list<Prefix IDF_SEGMENT*>, outline )                                   \
    FIELD( Name##Dia, Prefix IDF_DRILL_DATA, double, dia )                                                             \
    FIELD( Name##X, Prefix IDF_DRILL_DATA, double, x )                                                                 \
    FIELD( Name##Y, Prefix IDF_DRILL_DATA, double, y )                                                                 \
    FIELD( Name##Plating, Prefix IDF_DRILL_DATA, Prefix IDF3::KEY_PLATING, plating )                                   \
    FIELD( Name##Ref, Prefix IDF_DRILL_DATA, Prefix IDF3::KEY_REFDES, kref )                                           \
    FIELD( Name##Hole, Prefix IDF_DRILL_DATA, Prefix IDF3::KEY_HOLETYPE, khole )                                       \
    FIELD( Name##RefText, Prefix IDF_DRILL_DATA, std::string, refdes )                                                 \
    FIELD( Name##HoleText, Prefix IDF_DRILL_DATA, std::string, holetype )                                              \
    FIELD( Name##Owner, Prefix IDF_DRILL_DATA, Prefix IDF3::KEY_OWNER, owner )                                         \
    struct Name##ReadNote                                                                                              \
    {                                                                                                                  \
        using TYPE = bool ( Prefix IDF_NOTE::* )( std::istream&, Prefix IDF3::FILE_STATE&, Prefix IDF3::IDF_UNIT );    \
        friend TYPE member( Name##ReadNote );                                                                          \
    };                                                                                                                 \
    template struct ACCESS<Name##ReadNote, &Prefix IDF_NOTE::readNote>;                                                \
    struct Name##WriteNote                                                                                             \
    {                                                                                                                  \
        using TYPE = bool ( Prefix IDF_NOTE::* )( std::ostream&, Prefix IDF3::IDF_UNIT );                              \
        friend TYPE member( Name##WriteNote );                                                                         \
    };                                                                                                                 \
    template struct ACCESS<Name##WriteNote, &Prefix IDF_NOTE::writeNote>;                                              \
    struct Name##ReadDrill                                                                                             \
    {                                                                                                                  \
        using TYPE = bool ( Prefix IDF_DRILL_DATA::* )( std::istream&, Prefix IDF3::IDF_UNIT, Prefix IDF3::FILE_STATE, \
                                                        Prefix IDF3::IDF_VERSION );                                    \
        friend TYPE member( Name##ReadDrill );                                                                         \
    };                                                                                                                 \
    template struct ACCESS<Name##ReadDrill, &Prefix IDF_DRILL_DATA::read>;                                             \
    struct Name##WriteDrill                                                                                            \
    {                                                                                                                  \
        using TYPE = void ( Prefix IDF_DRILL_DATA::* )( std::ostream&, Prefix IDF3::IDF_UNIT );                        \
        friend TYPE member( Name##WriteDrill );                                                                        \
    };                                                                                                                 \
    template struct ACCESS<Name##WriteDrill, &Prefix IDF_DRILL_DATA::write>;                                           \
    struct Name##Calc                                                                                                  \
    {                                                                                                                  \
        using TYPE = void ( Prefix IDF_SEGMENT::* )();                                                                 \
        friend TYPE member( Name##Calc );                                                                              \
    };                                                                                                                 \
    template struct ACCESS<Name##Calc, &Prefix IDF_SEGMENT::CalcCenterAndRadius>;                                      \
    struct Name                                                                                                        \
    {                                                                                                                  \
        using Point = Prefix     IDF_POINT;                                                                            \
        using Segment = Prefix   IDF_SEGMENT;                                                                          \
        using Outline = Prefix   IDF_OUTLINE;                                                                          \
        using Note = Prefix      IDF_NOTE;                                                                             \
        using Drill = Prefix     IDF_DRILL_DATA;                                                                       \
        using Error = Prefix     IDF_ERROR;                                                                            \
        using Unit = Prefix      IDF3::IDF_UNIT;                                                                       \
        using State = Prefix     IDF3::FILE_STATE;                                                                     \
        using Version = Prefix   IDF3::IDF_VERSION;                                                                    \
        using Owner = Prefix     IDF3::KEY_OWNER;                                                                      \
        using Plating = Prefix   IDF3::KEY_PLATING;                                                                    \
        using Layer = Prefix     IDF3::IDF_LAYER;                                                                      \
        using Placement = Prefix IDF3::IDF_PLACEMENT;                                                                  \
        static double            rad( const Point& a, const Point& b ) { return Prefix IDF3::CalcAngleRad( a, b ); }   \
        static double            deg( const Point& a, const Point& b ) { return Prefix IDF3::CalcAngleDeg( a, b ); }   \
        static void              extract( std::list<Segment*>& a, Outline& b ) { Prefix IDF3::GetOutline( a, b ); }    \
        static bool              token( const std::string& a, std::string& b, bool& c, int& d )                        \
        {                                                                                                              \
            return Prefix IDF3::GetIDFString( a, b, c, d );                                                            \
        }                                                                                                              \
        static bool compare( const std::string& a, const std::string& b )                                              \
        {                                                                                                              \
            return Prefix IDF3::CompareToken( a.c_str(), b );                                                          \
        }                                                                                                              \
        static bool        owner( const std::string& a, Owner& b ) { return Prefix IDF3::ParseOwner( a, b ); }         \
        static bool        layer( const std::string& a, Layer& b ) { return Prefix IDF3::ParseIDFLayer( a, b ); }      \
        static std::string ownerText( Owner a ) { return Prefix IDF3::GetOwnerString( a ); }                           \
        static std::string layerText( Layer a ) { return Prefix IDF3::GetLayerString( a ); }                           \
        static std::string placementText( Placement a ) { return Prefix IDF3::GetPlacementString( a ); }               \
        static bool        fetch( std::istream& a, std::string& b, bool& c, std::streampos& d )                        \
        {                                                                                                              \
            return Prefix IDF3::FetchIDFLine( a, b, c, d );                                                            \
        }                                                                                                              \
        static bool writeLayer( std::ostream& a, Layer b ) { return Prefix IDF3::WriteLayersText( a, b ); }            \
        static bool readNote( Note& a, std::istream& b, State& c, Unit d )                                             \
        {                                                                                                              \
            return ( a.*member( Name##ReadNote{} ) )( b, c, d );                                                       \
        }                                                                                                              \
        static bool writeNote( Note& a, std::ostream& b, Unit c )                                                      \
        {                                                                                                              \
            return ( a.*member( Name##WriteNote{} ) )( b, c );                                                         \
        }                                                                                                              \
        static bool readDrill( Drill& a, std::istream& b, Unit c, State d, Version e )                                 \
        {                                                                                                              \
            return ( a.*member( Name##ReadDrill{} ) )( b, c, d, e );                                                   \
        }                                                                                                              \
        static void   writeDrill( Drill& a, std::ostream& b, Unit c ) { ( a.*member( Name##WriteDrill{} ) )( b, c ); } \
        static void   calc( Segment& a ) { ( a.*member( Name##Calc{} ) )(); }                                          \
        static double dir( Outline& a ) { return a.*member( Name##Dir{} ); }                                           \
        static JSON   drill( Drill& a );                                                                               \
    };
SERVICE( Real, :: )
SERVICE( Checked, ::idf_checked:: )
#undef SERVICE
#undef FIELD

void keys( const JSON& v, std::initializer_list<const char*> fields )
{
    if( !v.is_object() )
        throw std::invalid_argument( "expected object" );
    if( v.size() != fields.size() )
        throw std::invalid_argument( "unexpected or missing field" );
    for( auto f : fields )
        if( !v.contains( f ) )
            throw std::invalid_argument( "unexpected or missing field" );
}
std::string text( const JSON& v, const char* error )
{
    if( !v.is_string() )
        throw std::invalid_argument( error );
    return v.get<std::string>();
}
std::string operation( const JSON& v )
{
    if( !v.is_object() )
        throw std::invalid_argument( "expected object" );
    if( !v.contains( "op" ) )
        throw std::invalid_argument( "expected op string" );
    return text( v.at( "op" ), "expected op string" );
}
int integer( const JSON& v, const char* k, int min = INT_MIN, int max = INT_MAX )
{
    return oracle::Integer( v, k, min, max );
}
bool boolean( const JSON& v, const char* k )
{
    if( !v.at( k ).is_boolean() )
        throw std::invalid_argument( "expected boolean" );
    return v.at( k ).get<bool>();
}
const JSON& array( const JSON& v )
{
    if( !v.is_array() )
        throw std::invalid_argument( "expected array" );
    return v;
}
int digit( char c )
{
    if( c >= '0' && c <= '9' )
        return c - '0';
    if( c >= 'a' && c <= 'f' )
        return c - 'a' + 10;
    return -1;
}
std::string bytes( const JSON& v )
{
    auto s = text( v, "expected bytes" );
    if( s.size() > 131072 )
        throw std::invalid_argument( "too many bytes" );
    if( s.size() % 2 )
        throw std::invalid_argument( "invalid bytes" );
    std::string out;
    for( size_t i = 0; i < s.size(); i += 2 )
    {
        int a = digit( s[i] ), b = digit( s[i + 1] );
        if( a < 0 || b < 0 )
            throw std::invalid_argument( "invalid bytes" );
        out += char( a * 16 + b );
    }
    return out;
}
std::string hex( const std::string& s )
{
    std::string out;
    const char* h = "0123456789abcdef";
    for( unsigned char c : s )
    {
        out += h[c >> 4];
        out += h[c & 15];
    }
    return out;
}
double number( const JSON& v )
{
    auto s = text( v, "expected hex" );
    if( s.size() != 16 )
        throw std::invalid_argument( "invalid hex" );
    uint64_t u = 0;
    for( char c : s )
    {
        int d = digit( c );
        if( d < 0 )
            throw std::invalid_argument( "invalid hex" );
        u = ( u << 4 ) | d;
    }
    return std::bit_cast<double>( u );
}
std::string bits( double x )
{
    std::ostringstream o;
    o << std::hex << std::setfill( '0' ) << std::setw( 16 ) << std::bit_cast<uint64_t>( x );
    return o.str();
}
template <class P>
typename P::Point readPoint( const JSON& v )
{
    array( v );
    if( v.size() != 2 )
        throw std::invalid_argument( "expected two components" );
    return typename P::Point( number( v[0] ), number( v[1] ) );
}
template <class T>
JSON point( const T& p )
{
    return JSON::array( { bits( p.x ), bits( p.y ) } );
}
template <class T>
JSON segment( const T& s )
{
    return { { "start", point( s.startPoint ) }, { "end", point( s.endPoint ) },      { "center", point( s.center ) },
             { "angle", bits( s.angle ) },       { "offset", bits( s.offsetAngle ) }, { "radius", bits( s.radius ) } };
}
template <class P>
typename P::Segment construct( const JSON& v )
{
    if( !v.is_object() )
        throw std::invalid_argument( "expected object" );
    if( !v.contains( "ctor" ) )
        throw std::invalid_argument( "unexpected or missing field" );
    auto kind = text( v.at( "ctor" ), "expected constructor" );
    using S = typename P::Segment;
    if( kind == "default" )
    {
        keys( v, { "ctor" } );
        return S();
    }
    if( kind == "line" )
    {
        keys( v, { "ctor", "a", "b" } );
        return S( readPoint<P>( v.at( "a" ) ), readPoint<P>( v.at( "b" ) ) );
    }
    if( kind == "arc" )
    {
        keys( v, { "ctor", "a", "b", "angle", "kicad" } );
        return S( readPoint<P>( v.at( "a" ) ), readPoint<P>( v.at( "b" ) ), number( v.at( "angle" ) ),
                  boolean( v, "kicad" ) );
    }
    if( kind == "members" )
    {
        keys( v, { "ctor", "value" } );
        auto& a = v.at( "value" );
        keys( a, { "start", "end", "center", "angle", "offset", "radius" } );
        S s;
        s.startPoint = readPoint<P>( a.at( "start" ) );
        s.endPoint = readPoint<P>( a.at( "end" ) );
        s.center = readPoint<P>( a.at( "center" ) );
        s.angle = number( a.at( "angle" ) );
        s.offsetAngle = number( a.at( "offset" ) );
        s.radius = number( a.at( "radius" ) );
        return s;
    }
    throw std::invalid_argument( "unknown constructor" );
}
#define DRILL( Name )                                                                                                  \
    JSON Name::drill( Drill& a )                                                                                       \
    {                                                                                                                  \
        return {                                                                                                       \
            { "dia", bits( a.*member( Name##Dia{} ) ) },       { "x", bits( a.*member( Name##X{} ) ) },                \
            { "y", bits( a.*member( Name##Y{} ) ) },           { "plating", int( a.*member( Name##Plating{} ) ) },     \
            { "kref", int( a.*member( Name##Ref{} ) ) },       { "khole", int( a.*member( Name##Hole{} ) ) },          \
            { "refdes", hex( a.*member( Name##RefText{} ) ) }, { "holetype", hex( a.*member( Name##HoleText{} ) ) },   \
            { "owner", int( a.*member( Name##Owner{} ) ) }                                                             \
        };                                                                                                             \
    }
DRILL( Real )
DRILL( Checked )
#undef DRILL
template <class E>
JSON exception( const E& e )
{
    return { { "exception", { { "message", hex( e.message ) }, { "what", hex( e.what() ) } } } };
}
template <class P, class F>
JSON body( F f )
{
    try
    {
        return f();
    }
    catch( const typename P::Error& e )
    {
        return exception( e );
    }
}
void configure( std::ostringstream& o, const JSON& v )
{
    keys( v, { "state", "flags", "width", "precision", "fill" } );
    o.width( integer( v, "width", -512, 512 ) );
    o.precision( integer( v, "precision", -10, 512 ) );
    o.fill( char( integer( v, "fill", 0, 255 ) ) );
    for( auto& f : array( v.at( "flags" ) ) )
    {
        auto s = text( f, "expected flag" );
        if( s == "scientific" )
            o.setf( std::ios::scientific );
        else if( s == "showpos" )
            o.setf( std::ios::showpos );
        else if( s == "showpoint" )
            o.setf( std::ios::showpoint );
        else if( s == "uppercase" )
            o.setf( std::ios::uppercase );
        else if( s == "left" )
            o.setf( std::ios::left );
        else if( s == "right" )
            o.setf( std::ios::right );
        else if( s == "internal" )
            o.setf( std::ios::internal );
        else
            throw std::invalid_argument( "invalid flag" );
    }
    o.clear( static_cast<std::ios::iostate>( integer( v, "state", 0, 7 ) ) );
}
JSON outputState( std::ostringstream& o )
{
    return { { "bytes", hex( o.str() ) },
             { "state", int( o.rdstate() ) },
             { "width", o.width() },
             { "precision", o.precision() },
             { "fixed", bool( o.flags() & std::ios::fixed ) } };
}
void configureInput( std::istringstream& i, const JSON& v )
{
    i.str( bytes( v.at( "bytes" ) ) );
    i.seekg( integer( v, "pos", 0, int( i.str().size() ) ) );
    i.clear( static_cast<std::ios::iostate>( integer( v, "state", 0, 7 ) ) );
}
JSON inputState( std::istringstream& i )
{
    return { { "pos", int64_t( i.rdbuf()->pubseekoff( 0, std::ios::cur, std::ios::in ) ) },
             { "state", int( i.rdstate() ) } };
}

template <class P>
struct PROGRAM
{
    typename P::Note    note;
    typename P::Drill   drill;
    typename P::Segment seg;
    typename P::Outline outline;
    JSON                snapshot()
    {
        double x, y, h, l;
        note.GetPosition( x, y );
        note.GetSize( h, l );
        JSON list = JSON::array();
        for( auto* s : outline )
        {
            list.push_back( s ? segment( *s ) : JSON( nullptr ) );
        }
        return { { "note",
                   { { "text", hex( note.GetText() ) },
                     { "x", bits( x ) },
                     { "y", bits( y ) },
                     { "height", bits( h ) },
                     { "length", bits( l ) } } },
                 { "drill", P::drill( drill ) },
                 { "segment", segment( seg ) },
                 { "outline", { { "dir", bits( P::dir( outline ) ) }, { "segments", list } } } };
    }
    JSON step( const JSON& v )
    {
        auto op = operation( v );
        if( op == "error" )
        {
            keys( v, { "op", "file", "method", "line", "message" } );
            std::string file, method;
            const char *f = nullptr, *m = nullptr;
            if( !v.at( "file" ).is_null() )
            {
                file = bytes( v.at( "file" ) );
                f = file.c_str();
            }
            if( !v.at( "method" ).is_null() )
            {
                method = bytes( v.at( "method" ) );
                m = method.c_str();
            }
            typename P::Error e( f, m, integer( v, "line" ), bytes( v.at( "message" ) ) );
            return { { "message", hex( e.message ) }, { "what", hex( e.what() ) } };
        }
        if( op == "note_new" )
        {
            keys( v, { "op" } );
            note = typename P::Note();
            return nullptr;
        }
        if( op == "note_set" )
        {
            keys( v, { "op", "text", "position", "size" } );
            note.SetText( bytes( v.at( "text" ) ) );
            auto a = readPoint<P>( v.at( "position" ) ), b = readPoint<P>( v.at( "size" ) );
            note.SetPosition( a.x, a.y );
            note.SetSize( b.x, b.y );
            return nullptr;
        }
        if( op == "drill_new" )
        {
            keys( v, { "op", "args" } );
            auto& a = v.at( "args" );
            if( a.is_null() )
                drill = typename P::Drill();
            else
            {
                keys( a, { "dia", "position", "plating", "refdes", "hole", "owner" } );
                auto p = readPoint<P>( a.at( "position" ) );
                drill = typename P::Drill( number( a.at( "dia" ) ), p.x, p.y,
                                           typename P::Plating( integer( a, "plating" ) ), bytes( a.at( "refdes" ) ),
                                           bytes( a.at( "hole" ) ), typename P::Owner( integer( a, "owner" ) ) );
            }
            return nullptr;
        }
        if( op == "note_read" || op == "drill_read" )
        {
            if( op == "note_read" )
                keys( v, { "op", "bytes", "pos", "state", "unit", "board" } );
            else
                keys( v, { "op", "bytes", "pos", "state", "unit", "board", "version" } );
            std::istringstream i;
            configureInput( i, v );
            auto unit = typename P::Unit( integer( v, "unit" ) );
            auto board = typename P::State( integer( v, "board" ) );
            JSON result = body<P>(
                    [&]() -> JSON
                    {
                        if( op == "note_read" )
                            return P::readNote( note, i, board, unit );
                        return P::readDrill( drill, i, unit, board, typename P::Version( integer( v, "version" ) ) );
                    } );
            return { { "return", result }, { "stream", inputState( i ) }, { "board", int( board ) } };
        }
        if( op == "note_write" || op == "drill_write" || op == "write_layer" )
        {
            keys( v, { "op", "value", "stream" } );
            std::ostringstream o;
            configure( o, v.at( "stream" ) );
            int  value = integer( v, "value" );
            JSON result = body<P>(
                    [&]() -> JSON
                    {
                        if( op == "note_write" )
                            return P::writeNote( note, o, typename P::Unit( value ) );
                        if( op == "write_layer" )
                            return P::writeLayer( o, typename P::Layer( value ) );
                        P::writeDrill( drill, o, typename P::Unit( value ) );
                        return nullptr;
                    } );
            return { { "return", result }, { "stream", outputState( o ) } };
        }
        if( op == "drill_get" )
        {
            keys( v, { "op", "dia", "position" } );
            auto p = readPoint<P>( v.at( "position" ) );
            bool match = drill.Matches( number( v.at( "dia" ) ), p.x, p.y );
            auto ref = drill.GetDrillRefDes();
            auto hole = drill.GetDrillHoleType();
            return { { "matches", match },
                     { "refdes", hex( ref ) },
                     { "hole", hex( hole ) },
                     { "dia", bits( drill.GetDrillDia() ) },
                     { "x", bits( drill.GetDrillXPos() ) },
                     { "y", bits( drill.GetDrillYPos() ) },
                     { "plating", int( drill.GetDrillPlating() ) } };
        }
        if( op == "point" )
        {
            keys( v, { "op", "a", "b", "radius" } );
            auto a = readPoint<P>( v.at( "a" ) ), b = readPoint<P>( v.at( "b" ) );
            return { { "matches", a.Matches( b, number( v.at( "radius" ) ) ) },
                     { "distance", bits( a.CalcDistance( b ) ) } };
        }
        if( op == "angle" )
        {
            keys( v, { "op", "a", "b" } );
            auto   a = readPoint<P>( v.at( "a" ) ), b = readPoint<P>( v.at( "b" ) );
            double rad = P::rad( a, b ), deg = P::deg( a, b );
            return { { "rad", bits( rad ) }, { "deg", bits( deg ) } };
        }
        if( op == "segment" )
        {
            keys( v, { "op", "value" } );
            seg = construct<P>( v.at( "value" ) );
            return nullptr;
        }
        if( op == "segment_eval" )
        {
            keys( v, { "op", "point", "radius", "calc", "swap" } );
            if( boolean( v, "calc" ) )
                P::calc( seg );
            if( boolean( v, "swap" ) )
                seg.SwapEnds();
            auto   p = readPoint<P>( v.at( "point" ) );
            double r = number( v.at( "radius" ) );
            return { { "circle", seg.IsCircle() },
                     { "minx", bits( seg.GetMinX() ) },
                     { "start", seg.MatchesStart( p, r ) },
                     { "end", seg.MatchesEnd( p, r ) } };
        }
        if( op == "outline_clear" )
        {
            keys( v, { "op" } );
            outline.Clear();
            return nullptr;
        }
        if( op == "outline_push" )
        {
            keys( v, { "op", "null" } );
            if( boolean( v, "null" ) )
                idf_guard::undefined();
            auto item = std::make_unique<typename P::Segment>( seg );
            bool accepted = outline.push( item.get() );
            if( accepted )
                item.release();
            return { { "accepted", accepted }, { "retained", !accepted } };
        }
        if( op == "outline_eval" )
        {
            keys( v, { "op", "circle" } );
            if( boolean( v, "circle" ) )
            {
                if( outline.empty() )
                    idf_guard::undefined();
                return outline.IsCircle();
            }
            return outline.IsCCW();
        }
        if( op == "outline_extract" )
        {
            keys( v, { "op", "segments" } );
            auto& list = array( v.at( "segments" ) );
            if( list.size() > 4096 )
                throw std::invalid_argument( "too many segments" );
            std::list<typename P::Segment*> lines;
            struct Cleanup
            {
                decltype( lines )& v;
                ~Cleanup()
                {
                    for( auto* p : v )
                        delete p;
                }
            } cleanup{ lines };
            for( auto& s : list )
                lines.push_back( new typename P::Segment( construct<P>( s ) ) );
            if( lines.empty() )
            {
                outline.Clear();
                idf_guard::undefined();
            }
            P::extract( lines, outline );
            JSON out = JSON::array();
            for( auto* s : lines )
                out.push_back( segment( *s ) );
            return out;
        }
        if( op == "token" )
        {
            keys( v, { "op", "line", "token", "quoted", "index" } );
            auto token = bytes( v.at( "token" ) );
            bool quoted = boolean( v, "quoted" );
            int  index = integer( v, "index" );
            bool result = P::token( bytes( v.at( "line" ) ), token, quoted, index );
            return { { "return", result }, { "token", hex( token ) }, { "quoted", quoted }, { "index", index } };
        }
        if( op == "compare" )
        {
            keys( v, { "op", "token", "input" } );
            return P::compare( bytes( v.at( "token" ) ), bytes( v.at( "input" ) ) );
        }
        if( op == "owner" || op == "layer" )
        {
            keys( v, { "op", "token", "value" } );
            auto token = bytes( v.at( "token" ) );
            int  value = integer( v, "value" );
            bool result;
            if( op == "owner" )
            {
                auto owner = typename P::Owner( value );
                result = P::owner( token, owner );
                value = int( owner );
            }
            else
            {
                auto layer = typename P::Layer( value );
                result = P::layer( token, layer );
                value = int( layer );
            }
            return { { "return", result }, { "value", value } };
        }
        if( op == "labels" )
        {
            keys( v, { "op", "owner", "layer", "placement" } );
            return { { "owner", hex( P::ownerText( typename P::Owner( integer( v, "owner" ) ) ) ) },
                     { "layer", hex( P::layerText( typename P::Layer( integer( v, "layer" ) ) ) ) },
                     { "placement", hex( P::placementText( typename P::Placement( integer( v, "placement" ) ) ) ) } };
        }
        if( op == "fetch" )
        {
            keys( v, { "op", "bytes", "pos", "state", "line", "comment", "filepos", "count" } );
            std::istringstream i;
            configureInput( i, v );
            auto           line = bytes( v.at( "line" ) );
            bool           comment = boolean( v, "comment" );
            std::streampos pos = integer( v, "filepos" );
            JSON           rows = JSON::array();
            for( int n = integer( v, "count", 0, 100 ); n > 0; --n )
            {
                bool result = P::fetch( i, line, comment, pos );
                rows.push_back( { { "return", result },
                                  { "line", hex( line ) },
                                  { "comment", comment },
                                  { "filepos", int64_t( pos ) },
                                  { "stream", inputState( i ) } } );
            }
            return rows;
        }
        throw std::invalid_argument( "unknown operation" );
    }
    JSON run( const JSON& v )
    {
        keys( v, { "op", "steps" } );
        if( operation( v ) != "program" )
            throw std::invalid_argument( "unknown operation" );
        auto& steps = array( v.at( "steps" ) );
        if( steps.size() > 4096 )
            throw std::invalid_argument( "too many steps" );
        JSON out = JSON::array();
        for( auto& s : steps )
        {
            auto value = body<P>(
                    [&]
                    {
                        return step( s );
                    } );
            out.push_back( { { "value", value }, { "state", snapshot() } } );
        }
        return { { "steps", out } };
    }
};
JSON run( const JSON& v )
{
    return oracle::RunIsolated(
            [&]()
            {
                PROGRAM<Checked> guard;
                guard.run( v );
                PROGRAM<Real> program;
                return program.run( v );
            } );
}
} // namespace
namespace oracle
{
void RegisterIdfCommon( REGISTRY& r )
{
    r.Add( UNIT_ID, "common/io/idf/idf_common.cpp; common/io/idf/idf_helpers.cpp", run );
}
} // namespace oracle
