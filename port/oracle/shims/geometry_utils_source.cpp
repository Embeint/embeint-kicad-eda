// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine geometry_utils.cpp replies. Checked preflight supplies no reference result.
#include "registry.h"
#include "kimath_log.h"
#include "isolation.h"
#include <geometry/geometry_utils.h>
#include <geometry/shape_null.h>
#include <geometry/shape_circle.h>
#include <geometry/shape_segment.h>
#include <array>
#include <bit>
#include <climits>
#include <memory>
#include <optional>
#include "geometry_utils_hit_guard.h"

namespace geometry_utils_reference
{
#include "geometry-utils-outcode.inc"
}

namespace
{
using oracle::JSON;
constexpr const char* GEOM_UNIT = "libs.kimath.src.geometry.geometry_utils.application.ui.p001";
constexpr const char* DOMAIN = "undefined geometry utils operation";
[[noreturn]] void undefined() { throw std::invalid_argument( DOMAIN ); }
template<typename T> T checked( __int128 x )
{
    if( x < std::numeric_limits<T>::lowest() || x > std::numeric_limits<T>::max() ) undefined();
    return T( x );
}
int32_t diff( int a, int b ) { return checked<int>( int64_t( a ) - b ); }
int64_t wide( __int128 x ) { return checked<int64_t>( x ); }
void keys( const JSON& v, std::initializer_list<const char*> required,
           std::initializer_list<const char*> optional = {} )
{
    if( !v.is_object() ) throw std::invalid_argument( "expected object" );
    for( auto k : required ) if( !v.contains( k ) ) throw std::invalid_argument( "unexpected or missing field" );
    for( const auto& [k,x] : v.items() )
        if( std::none_of( required.begin(), required.end(), [&]( auto r ) { return k == r; } )
            && std::none_of( optional.begin(), optional.end(), [&]( auto r ) { return k == r; } ) )
            throw std::invalid_argument( "unexpected or missing field" );
}
template<typename T> T integer( const JSON& v )
{
    if( !v.is_number_integer() ) throw std::invalid_argument( "integer out of range" );
    if( v.is_number_unsigned() )
    {
        if( v.get<uint64_t>() > uint64_t( std::numeric_limits<T>::max() ) ) throw std::invalid_argument( "integer out of range" );
    }
    else if( v.get<int64_t>() < std::numeric_limits<T>::lowest() || v.get<int64_t>() > std::numeric_limits<T>::max() )
        throw std::invalid_argument( "integer out of range" );
    return v.get<T>();
}
bool boolean( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected bool" );
    return v.get<bool>();
}
const JSON& array( const JSON& v, size_t limit )
{
    if( !v.is_array() ) throw std::invalid_argument( "expected array" );
    if( v.size() > limit ) throw std::invalid_argument( "input budget exceeded" );
    return v;
}
VECTOR2I point( const JSON& v )
{
    if( !v.is_array() || v.size() != 2 ) throw std::invalid_argument( "expected point" );
    return { integer<int>( v[0] ), integer<int>( v[1] ) };
}
EDA_ANGLE angle( const JSON& v )
{
    if( !v.is_string() ) throw std::invalid_argument( "invalid hex: angle" );
    auto s = v.get<std::string>();
    if( s.size() != 16 || s.find_first_not_of( "0123456789abcdef" ) != std::string::npos ) throw std::invalid_argument( "invalid hex: angle" );
    return EDA_ANGLE( std::bit_cast<double>( std::stoull( s, nullptr, 16 ) ), DEGREES_T );
}
BOX2I readBox( const JSON& v )
{
    keys( v, { "origin", "size" } );
    auto p = point( v.at( "origin" ) );
    auto& s = v.at( "size" );
    if( !s.is_array() || s.size() != 2 ) throw std::invalid_argument( "expected size" );
    BOX2I b;
    b.SetOrigin( p );
    b.SetSize( { integer<int64_t>( s[0] ), integer<int64_t>( s[1] ) } );
    return b;
}
JSON boxValue( const BOX2I& b ) { return JSON{ { "origin", { b.GetX(), b.GetY() } }, { "size", { b.GetWidth(), b.GetHeight() } } }; }
int right( const BOX2I& b ) { return int( wide( __int128( b.GetX() ) + b.GetWidth() ) ); }
int bottom( const BOX2I& b ) { return int( wide( __int128( b.GetY() ) + b.GetHeight() ) ); }
int outcode( const BOX2I& b, int x, int y )
{
    int c = y < b.GetY() ? 2 : y > bottom( b ) ? 1 : 0;
    if( x < b.GetX() ) c |= 4;
    else if( x > right( b ) ) c |= 8;
    return c;
}
struct CLIP_FRAME
{
    BOX2I box;
    std::array<int,4> values;
    std::array<int,4> refs;
    int& ref( int i )
    {
        if( refs[i] == 4 ) return const_cast<VECTOR2I&>( box.GetOrigin() ).x;
        if( refs[i] == 5 ) return const_cast<VECTOR2I&>( box.GetOrigin() ).y;
        return values[refs[i]];
    }
    auto key( const std::array<int,2>& c )
    {
        return std::array<int64_t,10>{ ref(0),ref(1),ref(2),ref(3),box.GetX(),box.GetY(),box.GetWidth(),box.GetHeight(),c[0],c[1] };
    }
};
std::optional<bool> clipStep( CLIP_FRAME& f, std::array<int,2>& c )
{
    if( !c[0] && !c[1] ) return false;
    if( c[0] & c[1] ) return true;
    int selected = c[0] ? c[0] : c[1];
    int x1=f.ref(0), y1=f.ref(1), x2=f.ref(2), y2=f.ref(3), x,y;
    auto ratio = []( int a, int b, int divisor, int origin )
    {
        int64_t product = wide( __int128( a ) * b );
        if( divisor == 0 || ( product == INT64_MIN && divisor == -1 ) ) undefined();
        return int( wide( __int128( origin ) + product / divisor ) );
    };
    if( selected & 3 )
    {
        y = selected & 1 ? bottom( f.box ) : f.box.GetY();
        x = ratio( diff( x2,x1 ), diff( y,y1 ), diff( y2,y1 ), x1 );
    }
    else
    {
        x = selected & 8 ? right( f.box ) : f.box.GetX();
        y = ratio( diff( y2,y1 ), diff( x,x1 ), diff( x2,x1 ), y1 );
    }
    int i = selected == c[0] ? 0 : 2;
    f.ref(i) = x;
    f.ref(i+1) = y;
    c[i/2] = outcode( f.box, f.ref(i), f.ref(i+1) );
    return {};
}
void guardClip( CLIP_FRAME f )
{
    std::array<int,2> c = { outcode( f.box, f.ref(0),f.ref(1) ), outcode( f.box, f.ref(2),f.ref(3) ) };
    auto probe = f;
    auto pc = c;
    bool probing = true;
    while( !clipStep( f,c ).has_value() )
    {
        if( probing )
        {
            for( int i=0;i<2;++i )
            {
                // An ahead-of-primary undefined path is not executed yet.
                try { if( clipStep( probe,pc ).has_value() ) { probing=false; break; } }
                catch( const std::invalid_argument& ) { probing=false; break; }
            }
            if( probing && f.key(c) == probe.key(pc) ) throw std::invalid_argument( "nonterminating ClipLine operation" );
        }
    }
}
void guardInflateAxis( int pos, int64_t size, int delta )
{
    if( size >= 0 )
    {
        if( size < -2 * int64_t( delta ) ) wide( __int128( pos ) + size/2 );
        else wide( __int128( wide( __int128( pos ) + size ) ) + delta );
    }
    else if( size > 2 * int64_t( delta ) ) wide( __int128( pos ) - size/2 );
    else wide( __int128( wide( __int128( pos ) + size ) ) - delta );
}
void guardInflate( const BOX2I& b, int d ) { guardInflateAxis(b.GetX(),b.GetWidth(),d); guardInflateAxis(b.GetY(),b.GetHeight(),d); }
void guardContains( const BOX2I& b, VECTOR2I p )
{
    for( auto [pos,s,q] : { std::tuple<int,int64_t,int>{b.GetX(),b.GetWidth(),p.x}, {b.GetY(),b.GetHeight(),p.y} } )
        if( s < 0 ) wide( __int128( int64_t(q)-pos ) + wide( -__int128(s) ) );
}
void guardNormalize( const BOX2I& b )
{
    for( auto [p,s] : { std::pair<int,int64_t>{b.GetX(),b.GetWidth()}, {b.GetY(),b.GetHeight()} } )
        if( s < 0 ) { wide( -__int128(s) ); wide( __int128(p)+s ); }
}
JSON scopes( const JSON& v )
{
    keys( v, { "op", "steps" } );
    std::array<std::unique_ptr<DISABLE_ARC_RADIUS_CORRECTION>,64> slots;
    JSON values = JSON::array();
    for( const auto& step : array( v.at("steps"),256 ) )
    {
        if( !step.contains("op") || !step.at("op").is_string() ) throw std::invalid_argument("expected string: op");
        std::string op = step.at("op");
        if( op == "query" ) { keys(step,{"op","error"}); values.push_back(GetCircleToPolyCorrection(integer<int>(step.at("error")))); continue; }
        keys(step,{"op","id"}, op=="copy"||op=="assign" ? std::initializer_list<const char*>{"source"} : std::initializer_list<const char*>{});
        if( (op=="copy"||op=="assign") && !step.contains("source") ) throw std::invalid_argument("unexpected or missing field");
        int id=integer<int>(step.at("id"));
        if( id<0 || id>=64 ) throw std::invalid_argument("invalid scope id");
        if( op=="construct" ) { if(slots[id]) throw std::invalid_argument("scope slot occupied"); slots[id]=std::make_unique<DISABLE_ARC_RADIUS_CORRECTION>(); }
        else if( op=="destroy" ) { if(!slots[id]) throw std::invalid_argument("scope slot empty"); slots[id].reset(); }
        else if( op=="copy"||op=="assign" )
        {
            int source=integer<int>(step.at("source"));
            if(source<0||source>=64) throw std::invalid_argument("invalid scope id");
            if(!slots[source]) throw std::invalid_argument("scope slot empty");
            if(op=="copy") { if(slots[id]) throw std::invalid_argument("scope slot occupied"); slots[id]=std::make_unique<DISABLE_ARC_RADIUS_CORRECTION>(*slots[source]); }
            else { if(!slots[id]) throw std::invalid_argument("scope slot empty"); *slots[id]=*slots[source]; }
        }
        else throw std::invalid_argument("unknown scope operation");
    }
    return JSON{{"values",values}};
}
// Explicit instantiation accesses the fixture member without rewriting the pin.
template<typename TAG, typename TAG::TYPE MEMBER> struct MEMBER_ACCESS
{
    friend typename TAG::TYPE access(TAG) { return MEMBER; }
};
struct CLOSED_TAG { using TYPE=bool SHAPE_LINE_CHAIN::*; friend TYPE access(CLOSED_TAG); };
template struct MEMBER_ACCESS<CLOSED_TAG,&SHAPE_LINE_CHAIN::m_closed>;
SHAPE_LINE_CHAIN chain( const JSON& v, size_t& budget )
{
    keys(v,{"points","closed"});
    const auto& input=array(v.at("points"),4096);
    budget+=input.size();
    if(budget>4096) throw std::invalid_argument("input budget exceeded");
    std::vector<VECTOR2I> pts;
    for(const auto& p:input) pts.push_back(point(p));
    const bool closed=boolean(v.at("closed"));
    SHAPE_LINE_CHAIN c;
    const_cast<std::vector<VECTOR2I>&>(c.CPoints())=pts;
    // The pinned plain-point fixture value is {-1,-1}; its named constant is private.
    const_cast<std::vector<std::pair<ssize_t,ssize_t>>&>(c.CShapes()).assign(pts.size(),{-1,-1});
    // Assign member state without SetClosed's merge; short/empty closed chains
    // are deliberate legal object-state fixtures, not constructor qualification.
    c.*access(CLOSED_TAG{})=closed;
    return c;
}
std::unique_ptr<SHAPE> shape( const JSON& v, size_t& budget, size_t depth )
{
    if(depth>8||budget>=4096) throw std::invalid_argument("input budget exceeded");
    ++budget;
    if(!v.contains("kind")||!v.at("kind").is_string()) throw std::invalid_argument("expected string: kind");
    const std::string kind=v.at("kind");
    if(kind=="null") { keys(v,{"kind"}); return std::make_unique<SHAPE_NULL>(); }
    if(kind=="circle") { keys(v,{"kind","center","radius"}); return std::make_unique<SHAPE_CIRCLE>(point(v.at("center")),integer<int>(v.at("radius"))); }
    if(kind=="segment") { keys(v,{"kind","a","b","width"}); return std::make_unique<SHAPE_SEGMENT>(point(v.at("a")),point(v.at("b")),integer<int>(v.at("width"))); }
    if(kind=="rect") { keys(v,{"kind","box"}); return std::make_unique<SHAPE_RECT>(readBox(v.at("box"))); }
    if(kind=="chain"||kind=="simple")
    {
        keys(v,{"kind","chain"}); auto c=chain(v.at("chain"),budget);
        if(kind=="chain") return std::make_unique<SHAPE_LINE_CHAIN>(c);
        return std::make_unique<SHAPE_SIMPLE>(c);
    }
    if(kind=="compound")
    {
        keys(v,{"kind","children"}); auto result=std::make_unique<SHAPE_COMPOUND>();
        for(const auto& child:array(v.at("children"),64))
        {
            auto item = child.is_null() ? std::unique_ptr<SHAPE>() : shape(child,budget,depth+1);
            // AddShape stores a direct null, but flattens a compound by calling
            // Clone on each subshape. A null in that reached list is dereferenced
            // before the later hit-test guards can run. Keep the genuine call
            // for every defined construction, including empty nested compounds.
            if( const auto* compound = dynamic_cast<const SHAPE_COMPOUND*>(item.get()) )
            {
                for( const SHAPE* subshape : compound->Shapes() )
                    if( !subshape ) undefined();
            }
            result->AddShape(item.release());
        }
        return result;
    }
    throw std::invalid_argument("unknown shape kind");
}
void guardBoxHit( const SHAPE_LINE_CHAIN& c, const BOX2I& b, bool contained,
                  EDA_ANGLE rotation, VECTOR2I center, bool rotated )
{
    oracle::kimath_log::PAUSE pause;
    if(!rotated||rotation.IsZero()) { geometry_utils_hit_guard::hit(c,SHAPE_RECT(b),contained); return; }
    right(b); bottom(b);
    if(rotation.IsCardinal())
    {
        const auto p=b.GetOrigin(),e=b.GetEnd();
        for(auto q:{p,VECTOR2I(p.x,e.y),e,VECTOR2I(e.x,p.y)}) shape_arc_guard::guardRotate(q,center,rotation);
        geometry_utils_hit_guard::hit(c,SHAPE_RECT(b.GetBoundingBoxRotated(center,rotation)),contained);
    }
    else
    {
        const std::vector<VECTOR2I> corners={b.GetOrigin(),{b.GetRight(),b.GetTop()},b.GetEnd(),{b.GetLeft(),b.GetBottom()}};
        SHAPE_SIMPLE s(corners);
        for(const auto& q:s.Vertices().CPoints()) shape_arc_guard::guardRotate(q,center,rotation);
        s.Rotate(rotation,center);
        geometry_utils_hit_guard::hit(c,s,contained);
    }
}
JSON run( const JSON& v )
{
    if( !v.contains("op") || !v.at("op").is_string() ) throw std::invalid_argument("expected string: op");
    const std::string op=v.at("op");
    if( op=="arc_count" || op=="delta_radius" )
    {
        if(op=="arc_count") keys(v,{"op","radius","error","angle"},{"diagnostic_host"});
        else keys(v,{"op","radius","count"},{"diagnostic_host"});
        int r=integer<int>(v.at("radius"));
        if(v.contains("diagnostic_host")) boolean(v.at("diagnostic_host"));
        int value= op=="arc_count" ? GetArcToSegmentCount(r,integer<int>(v.at("error")),angle(v.at("angle"))) : CircleToEndSegmentDeltaRadius(r,integer<int>(v.at("count")));
        return JSON{{"value",value}};
    }
    if(op=="correction_scope") return scopes(v);
    if(op=="outcode")
    {
        keys(v,{"op","box","point"});
        const auto b=readBox(v.at("box")); const auto p=point(v.at("point"));
        outcode(b,p.x,p.y);
        return JSON{{"value",geometry_utils_reference::clipOutCode(&b,p.x,p.y)}};
    }
    if(op=="clip")
    {
        keys(v,{"op","box","values","refs"});
        if(!v.at("values").is_array()||v.at("values").size()!=4) throw std::invalid_argument("expected four values");
        if(!v.at("refs").is_array()||v.at("refs").size()!=4) throw std::invalid_argument("expected four refs");
        CLIP_FRAME f{readBox(v.at("box")),{}, {}};
        for(int i=0;i<4;++i)
        {
            f.values[i]=integer<int>(v.at("values")[i]);
            const auto& r=v.at("refs")[i];
            if(r=="origin_x") f.refs[i]=4;
            else if(r=="origin_y") f.refs[i]=5;
            else { f.refs[i]=integer<int>(r); if(f.refs[i]<0||f.refs[i]>=4) throw std::invalid_argument("invalid reference"); }
        }
        guardClip(f);
        bool rejected=ClipLine(&f.box,f.ref(0),f.ref(1),f.ref(2),f.ref(3));
        return JSON{{"rejected",rejected},{"coordinates",{f.ref(0),f.ref(1),f.ref(2),f.ref(3)}},{"values",f.values},{"box",boxValue(f.box)}};
    }
    if(op=="hit_point")
    {
        keys(v,{"op","point","box","accuracy"});
        const auto p=point(v.at("point")); const auto b=readBox(v.at("box")); const int d=integer<int>(v.at("accuracy"));
        guardInflate(b,d); guardContains(b.GetInflated(d),p);
        return JSON{{"value",KIGEOM::BoxHitTest(p,b,d)}};
    }
    if(op=="hit_box")
    {
        keys(v,{"op","hitter","hittee","contained","accuracy"});
        const auto a=readBox(v.at("hitter")), b=readBox(v.at("hittee"));
        bool contained=boolean(v.at("contained")); int d=integer<int>(v.at("accuracy"));
        guardInflate(a,d); auto inflated=a.GetInflated(d);
        if(contained)
        {
            guardContains(inflated,b.GetOrigin());
            if(inflated.Contains(b.GetOrigin())) { right(b); bottom(b); guardContains(inflated,b.GetEnd()); }
        }
        else
        {
            guardNormalize(inflated); guardNormalize(b);
            auto x=inflated,y=b; x.Normalize(); y.Normalize();
            wide(__int128(x.GetX())+x.GetWidth()); wide(__int128(y.GetX())+y.GetWidth());
            wide(__int128(x.GetY())+x.GetHeight()); wide(__int128(y.GetY())+y.GetHeight());
        }
        return JSON{{"value",KIGEOM::BoxHitTest(a,b,contained,d)}};
    }
    if(op=="hit_chain_box"||op=="hit_rotated_box"||op=="hit_shape")
    {
        if(op=="hit_chain_box") keys(v,{"op","hitter","box","contained"});
        else if(op=="hit_rotated_box") keys(v,{"op","hitter","box","angle","center","contained"});
        else keys(v,{"op","hitter","shape","contained"});
        size_t budget=0;
        const auto c=chain(v.at("hitter"),budget);
        const bool contained=boolean(v.at("contained"));
        if(op=="hit_shape")
        {
            const auto s=shape(v.at("shape"),budget,0);
            { oracle::kimath_log::PAUSE pause; geometry_utils_hit_guard::hit(c,*s,contained); }
            return JSON{{"value",KIGEOM::ShapeHitTest(c,*s,contained)}};
        }
        const auto b=readBox(v.at("box"));
        const auto a=op=="hit_rotated_box"?angle(v.at("angle")):ANGLE_0;
        const auto center=op=="hit_rotated_box"?point(v.at("center")):VECTOR2I();
        guardBoxHit(c,b,contained,a,center,op=="hit_rotated_box");
        return JSON{{"value",op=="hit_rotated_box"?KIGEOM::BoxHitTest(c,b,a,center,contained):KIGEOM::BoxHitTest(c,b,contained)}};
    }
    throw std::invalid_argument("unknown operation");
}
JSON isolated( const JSON& v )
{
    return oracle::RunIsolated( [&] { return oracle::kimath_log::Logged<run>(v); } );
}
}
namespace oracle
{
void RegisterGeometryUtilsSource( REGISTRY& registry )
{
    registry.Add(GEOM_UNIT,"libs/kimath/src/geometry/geometry_utils.cpp",isolated);
}
}
