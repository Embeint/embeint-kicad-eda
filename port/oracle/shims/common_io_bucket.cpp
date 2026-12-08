// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include <array_axis.h>
#include <jumper_group.h>
#include <model_preview_manager_windows_internal.h>
#include "common/pin_type.h"
#include "common/io/pads/pads_common.h"
#include "common/io/easyeda/easyeda_parser_structs.h"
#include <core/json_serializers.h>
#include <git/git_editor_snapshot.h>
#include <cmath>
#include <cstring>
#include <iomanip>
#include <sstream>
namespace oracle {
static void Fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto n : names ) if( !v.contains( n ) ) throw std::invalid_argument( "unexpected fields" );
}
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

static const JSON& List( const JSON& v, size_t max = 128 )
{
    if( !v.is_array() || v.size() > max ) throw std::invalid_argument( "expected bounded array" );
    return v;
}
static std::string Operation(const JSON& v, const char* key="do")
{if(!v.is_object()||!v.contains(key)||!v.at(key).is_string())throw std::invalid_argument("expected string");return v.at(key).get<std::string>();}
static int Int( const JSON& v ) { return Signed( v, INT32_MIN, INT32_MAX, "expected int32" ); }
static JSON Bits( double n )
{ uint64_t b; std::memcpy( &b, &n, 8 ); std::ostringstream s; s << std::hex << std::setfill('0') << std::setw(16) << b; return s.str(); }

template<class Tag, typename Tag::type Member> struct MemberAccess
{ friend typename Tag::type member( Tag ) { return Member; } };
#define AXIS_MEMBER( Tag, Type, Member ) struct Tag { using type = Type ARRAY_AXIS::*; friend type member( Tag ); }; template struct MemberAccess<Tag, &ARRAY_AXIS::Member>
AXIS_MEMBER( AxisType, ARRAY_AXIS::NUMBERING_TYPE, m_type );
AXIS_MEMBER( AxisStep, int, m_step );
AXIS_MEMBER( AxisLower, bool, m_useLowercase );
#undef AXIS_MEMBER
static JSON AxisState( const ARRAY_AXIS& axis )
{ return JSON::array( { int( axis.*member( AxisType() ) ), axis.GetOffset(), axis.*member(AxisStep()), axis.*member(AxisLower()) } ); }
static void GuardOffset( const ARRAY_AXIS& axis, const wxString& text )
{
    int64_t offset = 0;
    const auto type=axis.*member(AxisType());
    const bool alpha=!ARRAY_AXIS::TypeIsNumeric(type);
    const auto& alphabet=axis.GetAlphabet();
    for( size_t i=0; i<text.length(); ++i )
    {
        wxUniChar ch=text[i]; if( alpha && ch >= 'a' && ch <= 'z' ) ch=ch-'a'+'A';
        int index=alphabet.Find(ch,false); if(index==wxNOT_FOUND) return;
        if(alpha && i<text.length()-1) ++index;
        offset *= alphabet.length();
        if(offset<INT32_MIN || offset>INT32_MAX) throw std::invalid_argument("undefined axis arithmetic");
        offset += index;
        if(offset<INT32_MIN || offset>INT32_MAX) throw std::invalid_argument("undefined axis arithmetic");
    }
}
static JSON Axis( const JSON& v )
{
    Fields(v,{"op","steps"}); ARRAY_AXIS axis; JSON replies=JSON::array();
    for(const auto& step:List(v.at("steps")))
    {
        const auto op=Operation(step); JSON value=nullptr;
        if(op=="alphabet") { Fields(step,{"do"}); value=TextState(axis.GetAlphabet()); }
        else if(op=="offset") { Fields(step,{"do"}); value=axis.GetOffset(); }
        else if(op=="type") { Fields(step,{"do","value"}); int n=Int(step.at("value")); if(n<0||n>3) throw std::invalid_argument("undefined axis enum"); axis.SetAxisType(static_cast<ARRAY_AXIS::NUMBERING_TYPE>(n)); }
        else if(op=="set_offset") { Fields(step,{"do","value"}); axis.SetOffset(Int(step.at("value"))); }
        else if(op=="step") { Fields(step,{"do","value"}); axis.SetStep(Int(step.at("value"))); }
        else if(op=="name") { Fields(step,{"do","value"}); auto text=Text(step.at("value")); GuardOffset(axis,text); value=axis.SetOffset(text); }
        else if(op=="item") {
            Fields(step,{"do","value"}); int n=Int(step.at("value"));
            int64_t product=int64_t(axis.*member(AxisStep()))*n;
            if(product<INT32_MIN||product>INT32_MAX||product+axis.GetOffset()<INT32_MIN||product+axis.GetOffset()>INT32_MAX) throw std::invalid_argument("undefined axis arithmetic");
            value=TextState(axis.GetItemNumber(n));
        }
        else throw std::invalid_argument("unknown operation");
        replies.push_back({{"value",value},{"state",AxisState(axis)}});
    }
    return {{"initial",JSON::array({0,0,1,false})},{"replies",replies},{"state",AxisState(axis)}};
}
static std::set<wxString> Names(const JSON& v)
{ std::set<wxString> out; for(const auto& n:List(v)) out.insert(Text(n)); return out; }
static JSON Groups(const JUMPER_GROUP_SET& groups)
{ JSON out=JSON::array(); for(const auto& g:groups.GetAll()) { JSON names=JSON::array(); for(const auto& n:g.GetNames()) names.push_back(TextState(n)); out.push_back(names); } return out; }
static JSON Jumpers(const JSON& v)
{
    Fields(v,{"op","steps"}); JUMPER_GROUP_SET groups; JSON replies=JSON::array();
    for(const auto& step:List(v.at("steps"))) {
        const auto op=Operation(step); JSON value=nullptr;
        if(op=="add") { Fields(step,{"do","names","via_group"}); auto names=Names(step.at("names")); if(Flag(step.at("via_group"))) {auto group=JUMPER_GROUP::Make(std::move(names)); value=bool(group); if(group)groups.Add(std::move(*group));} else groups.Add(std::move(names)); }
        else if(op=="find") { Fields(step,{"do","name"}); const auto* found=groups.FindContaining(Text(step.at("name"))); if(found) { for(size_t i=0;i<groups.GetAll().size();++i) if(&groups.GetAll()[i]==found)value=i; } }
        else if(op=="clear") { Fields(step,{"do"}); groups.Clear(); }
        else throw std::invalid_argument("unknown operation");
        replies.push_back({{"value",value},{"groups",Groups(groups)},{"empty",groups.IsEmpty()}});
    }
    return replies;
}
static JSON Status(const MODEL_PREVIEW_STATUS& s)
{ return {{"component",int(s.component)},{"enablement",int(s.enablement)},{"guidance",int(s.guidance)},{"bundled_version",TextState(s.bundledVersion)},{"registered_version",TextState(s.registeredVersion)},{"requirement_id",TextState(s.requirementId)},{"detail",TextState(s.detail)},{"repair",s.canRepairRegistration}}; }
static JSON Classify(const JSON& v)
{
    Fields(v,{"op","bundled_present","foreign_owner","same_module","observations","bundled_version","registered_version","requirement_id"});
    const auto& obs=List(v.at("observations"),5); if(obs.size()!=5)throw std::invalid_argument("expected five observations");
    WINDOWS_MODEL_PREVIEW_SNAPSHOT s; s.bundledPresent=Flag(v.at("bundled_present")); s.foreignOwner=Flag(v.at("foreign_owner")); s.sameModule=Flag(v.at("same_module"));
    s.module=static_cast<MODEL_PREVIEW_OBSERVATION>(Int(obs.at(0))); s.associations=static_cast<MODEL_PREVIEW_OBSERVATION>(Int(obs.at(1))); s.surrogate=static_cast<MODEL_PREVIEW_OBSERVATION>(Int(obs.at(2))); s.classMetadata=static_cast<MODEL_PREVIEW_OBSERVATION>(Int(obs.at(3))); s.previewList=static_cast<MODEL_PREVIEW_OBSERVATION>(Int(obs.at(4)));
    s.bundledVersion=Text(v.at("bundled_version")); s.registeredVersion=Text(v.at("registered_version")); s.requirementId=Text(v.at("requirement_id"));
    return Status(ClassifyWindowsModelPreviewStatus(s));
}
static JSON PreviewPolicy(const JSON& v)
{
    Fields(v,{"op","enablement","guidance","repair","requirement_id","declined","decline"});
    MODEL_PREVIEW_STATUS s; s.enablement=static_cast<MODEL_PREVIEW_ENABLEMENT_STATE>(Int(v.at("enablement"))); s.guidance=static_cast<MODEL_PREVIEW_GUIDANCE>(Int(v.at("guidance"))); s.canRepairRegistration=Flag(v.at("repair")); s.requirementId=Text(v.at("requirement_id"));
    std::vector<wxString> declined; for(const auto& t:List(v.at("declined")))declined.push_back(Text(t));
    const bool before=ShouldPromptForModelPreviewSetup(s,declined);
    for(const auto& t:List(v.at("decline")))DeclineModelPreviewRequirement(Text(t),declined);
    JSON texts=JSON::array(); for(const auto& t:declined)texts.push_back(TextState(t));
    return {{"before",before},{"after",ShouldPromptForModelPreviewSetup(s,declined)},{"declined",texts}};
}
static JSON Common(const JSON& v)
{
    const auto op=Operation(v,"op");
    if(op=="axis")return Axis(v); if(op=="jumpers")return Jumpers(v); if(op=="classify")return Classify(v); if(op=="policy")return PreviewPolicy(v);
    if(op=="pin") {Fields(v,{"op","type"}); int type=Int(v.at("type")); if(type<0||type>=12)throw std::invalid_argument("undefined pin name index"); return TextState(GetCanonicalElectricalTypeName(static_cast<ELECTRICAL_PINTYPE>(type)));}
    throw std::invalid_argument("unknown operation");
}
static JSON PadsRelated(const JSON& v)
{
    Fields(v,{"pcb","schematic"}); PADS_COMMON::RELATED_FILES f{Text(v.at("pcb")),Text(v.at("schematic"))};
    return {{"pcb",f.HasPcb()},{"schematic",f.HasSchematic()},{"both",f.HasBoth()}};
}
static JSON GitSnapshot(const JSON& v)
{
    Fields(v,{"a","b"}); const auto& a=List(v.at("a"),2);const auto& b=List(v.at("b"),2);if(a.size()!=2||b.size()!=2)throw std::invalid_argument("expected stamp pair");
    FILE_STAMP x{Signed(a.at(0),INT64_MIN,INT64_MAX,"expected int64"),Signed(a.at(1),INT64_MIN,INT64_MAX,"expected int64")};
    FILE_STAMP y{Signed(b.at(0),INT64_MIN,INT64_MAX,"expected int64"),Signed(b.at(1),INT64_MIN,INT64_MAX,"expected int64")};
    FILE_STAMP d;EDITOR_SNAPSHOT snapshot;
    return {{"eq",x==y},{"ne",x!=y},{"default",{d.modified,d.size}},{"empty_files",snapshot.settings.files.empty()},{"empty_editors",snapshot.editors.empty()}};
}
template<class T> static JSON MapState(const std::optional<std::map<wxString,T>>& map)
{
    if(!map)return nullptr; JSON out=JSON::array();
    for(const auto& [key,value]:*map) {
        if constexpr(std::is_same_v<T,wxString>)out.push_back({TextState(key),TextState(value)});
        else out.push_back({TextState(key),JsonState(value)});
    }
    return out;
}
static JSON Snapshot(EASYEDA::DOC_TYPE d) {return int(d);}
static JSON Snapshot(const EASYEDA::HEAD& d)
{return {{"docType",int(d.docType)},{"editorVersion",TextState(d.editorVersion)},{"title",TextState(d.title)},{"description",TextState(d.description)},{"x",Bits(d.x)},{"y",Bits(d.y)},{"c_para",MapState(d.c_para)}};}
static JSON Snapshot(const EASYEDA::C_PARA& d)
{return {{"package",TextState(d.package)},{"pre",TextState(d.pre)},{"Contributor",TextState(d.Contributor)},{"link",TextState(d.link)},{"Model_3D",TextState(d.Model_3D)}};}
static JSON Snapshot(const EASYEDA::DOCUMENT& d)
{
    JSON shape=JSON::array();for(const auto& s:d.shape)shape.push_back(TextState(s));
    return {{"docType",d.docType?JSON(int(*d.docType)):JSON(nullptr)},{"head",Snapshot(d.head)},{"canvas",TextState(d.canvas)},{"title",TextState(d.title)},{"shape",shape},{"dataStr",d.dataStr?JsonState(*d.dataStr):JSON(nullptr)}};
}
static JSON Snapshot(const EASYEDA::DOCUMENT_PCB& d)
{JSON layers=JSON::array();for(const auto& s:d.layers)layers.push_back(TextState(s));return {{"c_para",MapState(d.c_para)},{"layers",layers},{"uuid",d.uuid?TextState(*d.uuid):JSON(nullptr)},{"DRCRULE",MapState(d.DRCRULE)}};}
static JSON Snapshot(const EASYEDA::DOCUMENT_SYM& d) {return {{"c_para",MapState(d.c_para)}};}
static JSON Snapshot(const EASYEDA::DOCUMENT_SCHEMATICS& d)
{JSON list=nullptr;if(d.schematics){list=JSON::array();for(const auto& doc:*d.schematics)list.push_back(Snapshot(doc));}return {{"schematics",list}};}
static void GuardDocType(const JSON& j)
{
    if(j.is_number_float()) {
        const double n=j.get<double>();
        if(!std::isfinite(n)||n<=double(INT32_MIN)-1.0||n>=double(INT32_MAX)+1.0)
            throw std::invalid_argument("undefined document type conversion");
    }
}
static void GuardHead(const JSON& j)
{auto it=j.find("docType");if(it!=j.end())GuardDocType(*it);}
static void GuardDocument(const JSON& j)
{
    auto it=j.find("docType");if(it!=j.end())GuardDocType(*it);
    it=j.find("head");if(it!=j.end()) {
        GuardHead(*it);
        try { (void)it->get<EASYEDA::HEAD>(); } catch(const JSON::exception&) { return; }
    }
    // Preserve earlier library-exception order before inspecting the bounded
    // embedded JSON text. This is an adapter limit, not a source precondition.
    try {
        for(const char* key:{"canvas","title"}) { it=j.find(key); if(it!=j.end())(void)it->get<wxString>(); }
        it=j.find("shape");if(it!=j.end())(void)it->get<wxArrayString>();
    } catch(const JSON::exception&) {return;}
    it=j.find("dataStr");if(it==j.end()||!it->is_string())return;
    const auto text=it->get<std::string>();
    size_t depth=0;bool quoted=false,escaped=false;
    for(unsigned char ch:text) {
        if(ch==0)break;
        if(quoted) {if(escaped)escaped=false;else if(ch=='\\')escaped=true;else if(ch=='"')quoted=false;continue;}
        if(ch=='"')quoted=true;
        else if(ch=='['||ch=='{') {if(++depth>32)throw std::invalid_argument("inner JSON nesting exceeds adapter limit");}
        else if((ch==']'||ch=='}')&&depth) --depth;
    }
}
template<class T> static void Guard(const JSON& j)
{
    if constexpr(std::is_same_v<T,EASYEDA::DOC_TYPE>)GuardDocType(j);
    else if constexpr(std::is_same_v<T,EASYEDA::HEAD>)GuardHead(j);
    else if constexpr(std::is_same_v<T,EASYEDA::DOCUMENT>)GuardDocument(j);
    else if constexpr(std::is_same_v<T,EASYEDA::DOCUMENT_SCHEMATICS>) {
        auto it=j.find("schematics");if(it==j.end()||!it->is_array())return;
        for(const auto& child:*it) {
            GuardDocument(child);
            // Earlier native exceptions stop iteration before any later cast.
            try { (void)child.get<EASYEDA::DOCUMENT>(); } catch(const JSON::exception&) {return;}
        }
    }
}
template<class T> static JSON Convert(const JSON& values)
{
    T value{};JSON initial=Snapshot(value),replies=JSON::array();
    for(const auto& wire:List(values,32)) {
        BUDGET budget;const JSON j=ReadJson(wire,budget);JSON error=nullptr;
        Guard<T>(j);
        try {j.get_to(value);} catch(const JSON::exception& e) {error={{"id",e.id},{"message",e.what()}};}
        replies.push_back({{"state",Snapshot(value)},{"error",error}});
    }
    return {{"initial",initial},{"replies",replies}};
}
static JSON Easyeda(const JSON& v)
{
    Fields(v,{"target","values"});const auto target=Operation(v,"target");const auto& values=List(v.at("values"),32);
    if(target=="doc_type")return Convert<EASYEDA::DOC_TYPE>(values);
    if(target=="head")return Convert<EASYEDA::HEAD>(values);
    if(target=="document")return Convert<EASYEDA::DOCUMENT>(values);
    if(target=="c_para")return Convert<EASYEDA::C_PARA>(values);
    if(target=="pcb")return Convert<EASYEDA::DOCUMENT_PCB>(values);
    if(target=="sym")return Convert<EASYEDA::DOCUMENT_SYM>(values);
    if(target=="schematics")return Convert<EASYEDA::DOCUMENT_SCHEMATICS>(values);
    if(target=="unwrap") {
        JSON replies=JSON::array();for(const auto& wire:values) {BUDGET b;JSON j=ReadJson(wire,b);bool changed=EASYEDA::UnwrapDataStr(j);replies.push_back({{"changed",changed},{"state",JsonState(j)}});}return replies;
    }
    throw std::invalid_argument("unknown operation");
}
static JSON EasyedaHeader(const JSON& v)
{
    Fields(v,{"doc_type","power_flag"});
    const auto doc=static_cast<EASYEDA::DOC_TYPE>(Int(v.at("doc_type")));
    const auto power=static_cast<EASYEDA::POWER_FLAG_STYLE>(Int(v.at("power_flag")));
    return {{"doc_type",int(doc)},{"power_flag",int(power)},{"head",Snapshot(EASYEDA::HEAD{})},{"document",Snapshot(EASYEDA::DOCUMENT{})},{"pcb",Snapshot(EASYEDA::DOCUMENT_PCB{})},{"sym",Snapshot(EASYEDA::DOCUMENT_SYM{})},{"schematics",Snapshot(EASYEDA::DOCUMENT_SCHEMATICS{})},{"c_para",Snapshot(EASYEDA::C_PARA{})}};
}
void RegisterCommonIoBucket(REGISTRY& registry)
{
    registry.Add("common.application.thin.replacement.p001","common/array_axis.cpp;common/jumper_group.cpp;common/model_preview_manager.cpp;common/model_preview_manager_windows_classifier.cpp;common/pin_type.h",Common);
    registry.Add("common.io.easyeda.application.pure.p001","common/io/easyeda/easyeda_parser_structs.h",EasyedaHeader);
    registry.Add("common.io.easyeda.application.thin.replacement.p001","common/io/easyeda/easyeda_parser_structs.cpp",Easyeda);
    registry.Add("common.io.pads.application.thin.replacement.p001","common/io/pads/pads_common.h",PadsRelated);
    registry.Add("include.git.application.pure.p001","include/git/git_editor_snapshot.h",GitSnapshot);
}
} // namespace oracle
