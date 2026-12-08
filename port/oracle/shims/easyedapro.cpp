// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine unchanged EasyEDA Pro conversion source supplies every observed value.
#include "registry.h"
#include <io/easyedapro/easyedapro_parser.h>
#include <io/easyedapro/easyedapro_v3_parser.h>
#include <core/json_serializers.h>
#include <cmath>
#include <cstring>
#include <iomanip>
#include <sstream>
namespace oracle { namespace easyedapro_wire {
static int64_t Signed( const JSON& v, int64_t min, int64_t max, const char* message )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > uint64_t( max ) ) )
        throw std::invalid_argument( message );
    const auto n = v.get<int64_t>();
    if( n < min || n > max ) throw std::invalid_argument( message );
    return n;
}
static uint64_t Unsigned( const JSON& v, uint64_t max, const char* message )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        throw std::invalid_argument( message );
    const auto n = v.get<uint64_t>();
    if( n > max ) throw std::invalid_argument( message );
    return n;
}
static bool Flag( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected boolean" );
    return v.get<bool>();
}
static wxString Text( const JSON& v )
{
    if( !v.is_array() || v.size() > 128 ) throw std::invalid_argument( "expected at most 128 wide units" );
    std::wstring units;
    for( const auto& n : v ) units.push_back( static_cast<wchar_t>( Signed( n, INT32_MIN, INT32_MAX, "wide unit outside int32" ) ) );
    return wxString( units.data(), units.size() );
}
static JSON TextState( const wxString& text )
{
    JSON result = JSON::array();
    for( wchar_t unit : text.ToStdWstring() ) result.push_back( static_cast<int32_t>( unit ) );
    return result;
}
struct BUDGET { size_t nodes = 4096, bytes = 32768; };
static std::string Bytes( const JSON& v, size_t max, BUDGET& budget )
{
    if( !v.is_array() || v.size() > max ) throw std::invalid_argument( "invalid JSON wire bytes" );
    if( v.size() > budget.bytes ) throw std::invalid_argument( "JSON wire budget" );
    budget.bytes -= v.size();
    std::string result;
    for( const auto& n : v ) result.push_back( static_cast<char>( Unsigned( n, 255, "invalid JSON wire bytes" ) ) );
    return result;
}
static JSON ByteState( const std::string& bytes )
{
    JSON out = JSON::array(); for( unsigned char b : bytes ) out.push_back( b ); return out;
}
static JSON ReadJson( const JSON& v, BUDGET& budget, size_t depth = 0 )
{
    if( depth > 8 || !budget.nodes ) throw std::invalid_argument( "JSON wire budget" );
    --budget.nodes;
    if( !v.is_array() || v.empty() || !v.at( 0 ).is_string() ) throw std::invalid_argument( "invalid JSON wire" );
    const auto tag = v.at( 0 ).get<std::string>();
    if( v.size() != ( tag == "null" ? 1 : 2 ) ) throw std::invalid_argument( "invalid JSON wire" );
    if( tag == "null" ) return nullptr;
    const auto& value = v.at( 1 );
    if( tag == "bool" )
    { if( !value.is_boolean() ) throw std::invalid_argument( "invalid JSON wire" ); return value.get<bool>(); }
    if( tag == "i64" ) return Signed( value, INT64_MIN, INT64_MAX, "invalid JSON wire" );
    if( tag == "u64" ) return Unsigned( value, UINT64_MAX, "invalid JSON wire" );
    if( tag == "f64" )
    {
        if( !value.is_string() ) throw std::invalid_argument( "invalid JSON wire" );
        const auto s = value.get<std::string>();
        if( s.size() != 16 || s.find_first_not_of( "0123456789abcdefABCDEF" ) != std::string::npos ) throw std::invalid_argument( "invalid JSON wire" );
        uint64_t bits = std::stoull( s, nullptr, 16 ); double number; std::memcpy( &number, &bits, 8 ); return JSON( number );
    }
    if( tag == "str" ) return JSON( Bytes( value, 1024, budget ) );
    if( tag == "array" )
    {
        if( !value.is_array() || value.size() > 64 ) throw std::invalid_argument( "invalid JSON wire" );
        JSON out = JSON::array(); for( const auto& item : value ) out.push_back( ReadJson( item, budget, depth + 1 ) ); return out;
    }
    if( tag == "object" )
    {
        if( !value.is_array() || value.size() > 64 ) throw std::invalid_argument( "invalid JSON wire" );
        JSON out = JSON::object();
        for( const auto& pair : value )
        {
            if( !pair.is_array() || pair.size() != 2 ) throw std::invalid_argument( "invalid JSON wire" );
            const auto key = Bytes( pair.at( 0 ), 128, budget );
            out[key] = ReadJson( pair.at( 1 ), budget, depth + 1 );
        }
        return out;
    }
    throw std::invalid_argument( "invalid JSON wire" );
}
static JSON JsonState( const JSON& value )
{
    if( value.is_null() ) return JSON::array( { "null" } );
    if( value.is_boolean() ) return JSON::array( { "bool", value.get<bool>() } );
    if( value.is_number_unsigned() ) return JSON::array( { "u64", value.get<uint64_t>() } );
    if( value.is_number_integer() ) return JSON::array( { "i64", value.get<int64_t>() } );
    if( value.is_number_float() )
    {
        const auto n = value.get<double>(); uint64_t bits; std::memcpy( &bits, &n, 8 );
        std::ostringstream s; s << std::hex << std::setfill( '0' ) << std::setw( 16 ) << bits;
        return JSON::array( { "f64", s.str() } );
    }
    if( value.is_string() ) return JSON::array( { "str", ByteState( value.get<std::string>() ) } );
    JSON children = JSON::array();
    if( value.is_array() ) { for( const auto& v : value ) children.push_back( JsonState( v ) ); return JSON::array( { "array", children } ); }
    for( auto it = value.begin(); it != value.end(); ++it ) children.push_back( JSON::array( { ByteState( it.key() ), JsonState( it.value() ) } ) );
    return JSON::array( { "object", children } );
}

static std::string Bits( double n )
{ uint64_t b; std::memcpy( &b, &n, 8 ); std::ostringstream s; s << std::hex << std::setfill('0') << std::setw(16) << b; return s.str(); }
static JSON Position( const VECTOR2D& p ) { return JSON::array( { Bits( p.x ), Bits( p.y ) } ); }
using namespace EASYEDAPRO;
static JSON State( const SCH_ATTR& d ) {return {{"id",TextState(d.id)},{"parentId",TextState(d.parentId)},{"key",TextState(d.key)},{"value",TextState(d.value)},{"keyVisible",d.keyVisible},{"valVisible",d.valVisible},{"position",d.position?Position(*d.position):JSON(nullptr)},{"rotation",Bits(d.rotation)},{"fontStyle",TextState(d.fontStyle)}};}
static JSON State( const PCB_ATTR& d ) {return {{"id",TextState(d.id)},{"layer",d.layer},{"parentId",TextState(d.parentId)},{"textOrigin",d.textOrigin},{"position",Position(d.position)},{"key",TextState(d.key)},{"value",TextState(d.value)},{"keyVisible",d.keyVisible},{"valVisible",d.valVisible},{"fontName",TextState(d.fontName)},{"height",Bits(d.height)},{"strokeWidth",Bits(d.strokeWidth)},{"rotation",Bits(d.rotation)},{"inverted",d.inverted}};}
static JSON State( const SCH_COMPONENT& d ) {return {{"id",TextState(d.id)},{"name",TextState(d.name)},{"position",Position(d.position)},{"rotation",Bits(d.rotation)},{"mirror",d.mirror},{"customProps",JsonState(d.customProps)},{"unk1",d.unk1},{"unk2",d.unk2}};}
static JSON State( const SCH_WIRE& d ) {JSON a=JSON::array();for(const auto& r:d.geometry){JSON b=JSON::array();for(auto v:r)b.push_back(Bits(v));a.push_back(b);}return {{"id",TextState(d.id)},{"geometry",a},{"lineStyle",TextState(d.lineStyle)},{"unk1",d.unk1}};}
static JSON State( const SYM_PIN& d ) {return {{"id",TextState(d.id)},{"position",Position(d.position)},{"length",Bits(d.length)},{"rotation",Bits(d.rotation)},{"inverted",d.inverted}};}
static JSON State( const SYM_HEAD& d ) {return {{"origin",Position(d.origin)},{"version",TextState(d.version)},{"maxId",d.maxId},{"symbolType",int(d.symbolType)}};}
static JSON State( const PRJ_SHEET& d ) {return {{"id",d.id},{"name",TextState(d.name)},{"uuid",TextState(d.uuid)}};}
static JSON State( const PRJ_SCHEMATIC& d ) {JSON a=JSON::array();for(const auto& s:d.sheets)a.push_back(State(s));return {{"name",TextState(d.name)},{"sheets",a}};}
static JSON State( const PRJ_BOARD& d ) {return {{"schematic",TextState(d.schematic)},{"pcb",TextState(d.pcb)}};}
static JSON State( const PRJ_SYMBOL& d ) {return {{"source",TextState(d.source)},{"desc",TextState(d.desc)},{"tags",JsonState(d.tags)},{"custom_tags",JsonState(d.custom_tags)},{"title",TextState(d.title)},{"version",TextState(d.version)},{"type",int(d.type)}};}
static JSON State( const PRJ_FOOTPRINT& d ) {return {{"source",TextState(d.source)},{"desc",TextState(d.desc)},{"tags",JsonState(d.tags)},{"custom_tags",JsonState(d.custom_tags)},{"title",TextState(d.title)},{"version",TextState(d.version)},{"type",int(d.type)}};}
static JSON State( const PRJ_DEVICE& d ) {JSON a=JSON::array();for(const auto& [k,v]:d.attributes)a.push_back({TextState(k),TextState(v)});return {{"source",TextState(d.source)},{"description",TextState(d.description)},{"tags",JsonState(d.tags)},{"custom_tags",JsonState(d.custom_tags)},{"title",TextState(d.title)},{"version",TextState(d.version)},{"attributes",a}};}
static JSON State( const BLOB& d ) {return {{"objectId",TextState(d.objectId)},{"url",TextState(d.url)}};}
static JSON State( const POURED& d ) {return {{"pouredId",TextState(d.pouredId)},{"parentId",TextState(d.parentId)},{"unki",d.unki},{"isPoly",d.isPoly},{"polyData",JsonState(d.polyData)}};}

// Guard only float-to-int casts genuinely reached before a library exception.
// A caught library exception means the unchanged converter must run and report
// its own exception and partial mutations. No guard supplies source results.
static void GuardInt( const JSON& v )
{
    if( v.is_number_float() )
    {
        const double n=v.get<double>();
        if( !std::isfinite(n) || n <= double(INT32_MIN)-1.0 || n >= double(INT32_MAX)+1.0 )
            throw std::invalid_argument("undefined integer conversion");
    }
    (void)v.get<int>();
}
static void Str( const JSON& j ) { (void)j.get<std::string>(); }
static void Pair( const JSON& j,size_t a,size_t b ) { if(j.at(a).is_number())(void)j.at(b).is_number(); }
static void FlagInt( const JSON& j ) {if(j.is_number())GuardInt(j);}
static void Metadata( const JSON& j )
{
    if(j.contains("source")&&j.at("source").is_string())Str(j.at("source"));
    if(j.contains("desc"))Str(j.at("desc"));else if(j.contains("description"))Str(j.at("description"));
    if(j.contains("display_title"))Str(j.at("display_title"));else if(j.contains("title"))Str(j.at("title"));
    if(j.contains("version")&&j.at("version").is_string())Str(j.at("version"));
}
static void Sheet( const JSON& j )
{(void)j.value("name","");(void)j.value("uuid","");if(j.contains("id"))GuardInt(j.at("id"));}
static void Guard( const std::string& kind,const JSON& j )
{
    try
    {
        if(kind=="sch_attr")
        {Str(j.at(1));Str(j.at(2));Str(j.at(3));(void)j.at(4);FlagInt(j.at(5));FlagInt(j.at(6));}
        else if(kind=="pcb_attr")
        {Str(j.at(1));Str(j.at(3));GuardInt(j.at(4));Pair(j,5,6);Str(j.at(7));(void)j.at(8);FlagInt(j.at(9));FlagInt(j.at(10));(void)j.at(11);(void)j.at(12);(void)j.at(13);FlagInt(j.at(16));(void)j.at(17);FlagInt(j.at(18));}
        else if(kind=="sch_component")
        {Str(j.at(1));Str(j.at(2));Pair(j,3,4);(void)j.at(5);FlagInt(j.at(6));(void)j.at(7);FlagInt(j.at(8));}
        else if(kind=="sym_pin")
        {Str(j.at(1));Pair(j,4,5);(void)j.at(6);(void)j.at(7);FlagInt(j.at(9));}
        else if(kind=="sym_head")
        {
            const auto& config=j.at(1);if(!config.is_object())return;
            for(const char* key:{"originX","originY","maxId"})if(config.contains(key))GuardInt(config.at(key));
            (void)config.value("version","");if(config.contains("symbolType"))GuardInt(config.at("symbolType"));
        }
        else if(kind=="prj_sheet")Sheet(j);
        else if(kind=="prj_schematic")
        {
            (void)j.value("name","");const JSON sheets=j.value("sheets",JSON::array());
            for(const auto& v:sheets.get_ref<const JSON::array_t&>())Sheet(v);
        }
        else if(kind=="prj_symbol"||kind=="prj_footprint")
        {Metadata(j);if(j.contains("type"))FlagInt(j.at("type"));}
        else if(kind=="poured") {Str(j.at(1));Str(j.at(2));GuardInt(j.at(3));}
    }
    catch(const JSON::exception&) {return;}
}
template<class T> static JSON Program( const JSON& input,const std::string& kind )
{
    T data{};JSON steps=JSON::array();BUDGET budget;std::vector<JSON> values;
    for(const auto& wire:input.at("program"))
        values.push_back(ReadJson(wire,budget));
    for(const auto& j:values)
    {
        Guard(kind,j);JSON exception=nullptr;
        try {EASYEDAPRO::from_json(j,data);}
        catch(const JSON::exception& e) {exception={{"id",e.id},{"message",e.what()}};}
        steps.push_back({{"state",State(data)},{"exception",exception}});
    }
    return {{"steps",steps}};
}
static JSON Run( const JSON& input )
{
    if(!input.is_object()||input.size()!=2||!input.contains("kind")||!input.contains("program"))throw std::invalid_argument("unexpected fields");
    if(!input.at("kind").is_string())throw std::invalid_argument("expected kind string");
    const auto kind=input.at("kind").get<std::string>();
    if(kind=="enums")return {{"symbol",{int(SYMBOL_TYPE::NORMAL),int(SYMBOL_TYPE::POWER_PORT),int(SYMBOL_TYPE::NETPORT),int(SYMBOL_TYPE::SHEET_SYMBOL),int(SYMBOL_TYPE::SHORT)}},{"footprint",{int(FOOTPRINT_TYPE::NORMAL)}},{"flags",{IMPORT_POURED,IMPORT_POURED_ECOP}}};
    if(kind=="v3")
    {
        V3_DOC_PARSER parser(wxS("unopened.epro2"));
        return {{"project2",JsonState(parser.GetProject2())},{"libraryIndex",JsonState(parser.GetLibraryIndex())},{"skippedCount",parser.GetSkippedCount()}};
    }
    if(!input.at("program").is_array()||input.at("program").size()>64)throw std::invalid_argument("expected bounded program");
    if(kind=="sch_attr")return Program<SCH_ATTR>(input,kind);
    if(kind=="pcb_attr")return Program<PCB_ATTR>(input,kind);
    if(kind=="sch_component")return Program<SCH_COMPONENT>(input,kind);
    if(kind=="sch_wire")return Program<SCH_WIRE>(input,kind);
    if(kind=="sym_pin")return Program<SYM_PIN>(input,kind);
    if(kind=="sym_head")return Program<SYM_HEAD>(input,kind);
    if(kind=="prj_sheet")return Program<PRJ_SHEET>(input,kind);
    if(kind=="prj_schematic")return Program<PRJ_SCHEMATIC>(input,kind);
    if(kind=="prj_board")return Program<PRJ_BOARD>(input,kind);
    if(kind=="prj_symbol")return Program<PRJ_SYMBOL>(input,kind);
    if(kind=="prj_footprint")return Program<PRJ_FOOTPRINT>(input,kind);
    if(kind=="prj_device")return Program<PRJ_DEVICE>(input,kind);
    if(kind=="blob")return Program<BLOB>(input,kind);
    if(kind=="poured")return Program<POURED>(input,kind);
    throw std::invalid_argument("unknown kind");
}
} // namespace easyedapro_wire
void RegisterEasyedaPro( REGISTRY& registry )
{
    registry.Add("common.io.easyedapro.application.thin.replacement.p001","common/io/easyedapro/easyedapro_parser.cpp",easyedapro_wire::Run);
    registry.Add("common.io.easyedapro.application.pure.p001","common/io/easyedapro/easyedapro_parser.h",easyedapro_wire::Run);
}
} // namespace oracle
