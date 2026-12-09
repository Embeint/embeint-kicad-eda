// SPDX-License-Identifier: GPL-3.0-or-later
// Observe the unchanged pinned header bodies. The native TLS object comes from the
// complete original text_eval_parser.cpp, rather than a replacement definition.
#include "registry.h"
#include "isolation.h"
#include <eda_units.h>
#include <text_eval/text_eval_parser.h>
#include <text_eval/text_eval_units.h>
#include <bit>
#include <climits>
#include <iomanip>
#include <sstream>
#include <map>
namespace {
using oracle::JSON;
using namespace calc_parser;
using UR=text_eval_units::UnitRegistry;
using U=text_eval_units::Unit;
constexpr const char* ID="include.text_eval.application.pure.p001";
void bad(){throw std::invalid_argument("invalid text evaluation input");}
void fields(const JSON&v,std::initializer_list<const char*> names){if(!v.is_object()||v.size()!=names.size())bad();for(auto n:names)if(!v.contains(n))bad();}
int integer(const JSON&v){if(!v.is_number_integer()||(v.is_number_unsigned()&&v.get<uint64_t>()>uint64_t(INT_MAX)))bad();auto n=v.get<int64_t>();if(n<INT_MIN||n>INT_MAX)bad();return int(n);}
bool boolean(const JSON&v){if(!v.is_boolean())bad();return v.get<bool>();}
std::string text(const JSON&v){if(!v.is_string())bad();return v.get<std::string>();}
uint64_t word(const std::string&s){uint64_t n=0;for(auto c:s){unsigned d;if(c>='0'&&c<='9')d=c-'0';else if(c>='a'&&c<='f')d=c-'a'+10;else{bad();return 0;}n=n*16+d;}return n;}
std::string bytes(const JSON&v){auto s=text(v);if(s.size()>32768||s.size()%2)bad();std::string b;for(size_t i=0;i<s.size();i+=2)b.push_back(char(word(s.substr(i,2))));return b;}
std::string hex(const std::string&s){std::ostringstream out;out<<std::hex<<std::setfill('0');for(unsigned char c:s)out<<std::setw(2)<<unsigned(c);return out.str();}
double scalar(const JSON&v){auto s=text(v);if(s.size()!=16)bad();return std::bit_cast<double>(word(s));}
std::string bits(double v){std::ostringstream out;out<<std::hex<<std::setfill('0')<<std::setw(16)<<std::bit_cast<uint64_t>(v);return out.str();}
VALUE value(const JSON&v){if(v.contains("number")){fields(v,{"number"});return scalar(v.at("number"));}fields(v,{"string"});return bytes(v.at("string"));}
JSON encode(const VALUE&v){if(std::holds_alternative<double>(v))return {{"number",bits(std::get<double>(v))}};return {{"string",hex(std::get<std::string>(v))}};}
JSON outcome(const RESULT<VALUE>&v){if(v)return {{"value",encode(v.GetValue())}};return {{"error",hex(v.GetError())}};}
JSON as_double(const VALUE&v){auto d=VALUE_UTILS::ToDouble(v);if(d)return {{"value",{{"number",bits(d.GetValue())}}}};return {{"error",hex(d.GetError())}};}
JSON collector(const ERROR_COLLECTOR&c){JSON e=JSON::array(),w=JSON::array();for(auto&s:c.GetErrors())e.push_back(hex(s));for(auto&s:c.GetWarnings())w.push_back(hex(s));return {{"errors",e},{"warnings",w},{"has_errors",c.HasErrors()},{"has_warnings",c.HasWarnings()},{"messages",hex(c.GetAllMessages())}};}
const JSON&list(const JSON&v){if(!v.is_array()||v.size()>128)bad();return v;}
std::unique_ptr<NODE> node(const JSON&v,bool raw,size_t depth,size_t&budget){
    if(v.is_null())return nullptr;if(depth>24||!budget)bad();--budget;
    auto kind=text(v.at("kind"));
    if(kind=="text"||kind=="var"||kind=="string"){
        fields(v,{"kind","value"});auto s=bytes(v.at("value"));
        if(kind=="text")return raw?std::unique_ptr<NODE>(NODE::CreateTextRaw(s)):NODE::CreateText(s);
        if(kind=="var")return raw?std::unique_ptr<NODE>(NODE::CreateVarRaw(s)):NODE::CreateVar(s);
        return raw?std::unique_ptr<NODE>(NODE::CreateStringRaw(s)):NODE::CreateString(s);
    }
    if(kind=="number"){fields(v,{"kind","value"});double n=scalar(v.at("value"));return raw?std::unique_ptr<NODE>(NODE::CreateNumberRaw(n)):NODE::CreateNumber(n);}
    if(kind=="calc"){fields(v,{"kind","left"});auto left=node(v.at("left"),raw,depth+1,budget);return raw?std::unique_ptr<NODE>(NODE::CreateCalcRaw(left.release())):NODE::CreateCalc(std::move(left));}
    if(kind=="binop"){
        fields(v,{"kind","left","right","op"});int op=integer(v.at("op"));if(op<0||op>255)bad();
        auto left=node(v.at("left"),raw,depth+1,budget);auto right=node(v.at("right"),raw,depth+1,budget);
        return raw?std::unique_ptr<NODE>(NODE::CreateBinOpRaw(left.release(),char(op),right.release())):NODE::CreateBinOp(std::move(left),char(op),std::move(right));
    }
    if(kind=="function"){
        fields(v,{"kind","name","args"});auto name=bytes(v.at("name"));auto args=std::make_unique<std::vector<std::unique_ptr<NODE>>>();for(auto&v:list(v.at("args")))args->push_back(node(v,raw,depth+1,budget));
        return raw?std::unique_ptr<NODE>(NODE::CreateFunctionRaw(name,args.release())):NODE::CreateFunction(name,std::move(*args));
    }
    bad();return nullptr;
}
JSON encode_node(const NODE*n){
    if(!n)return nullptr;std::string kind;switch(n->type){case NODE_TYPE::Text:kind="text";break;case NODE_TYPE::Calc:kind="calc";break;case NODE_TYPE::Var:kind="var";break;case NODE_TYPE::Number:kind="number";break;case NODE_TYPE::String:kind="string";break;case NODE_TYPE::BinOp:kind="binop";break;case NODE_TYPE::Function:kind="function";break;}
    JSON data;if(auto s=std::get_if<std::string>(&n->data))data={{"string",hex(*s)}};else if(auto v=std::get_if<double>(&n->data))data={{"number",bits(*v)}};else if(auto b=std::get_if<BIN_OP_DATA>(&n->data))data={{"left",encode_node(b->left.get())},{"right",encode_node(b->right.get())},{"op",uint8_t(b->op)}};else{auto&f=std::get<FUNC_DATA>(n->data);JSON args=JSON::array();for(auto&a:f.args)args.push_back(encode_node(a.get()));data={{"name",hex(f.name)},{"args",args}};}return {{"kind",kind},{"data",data}};
}
JSON program(const JSON&in){
    auto action=text(in.at("action"));
    if(action=="units"){
        fields(in,{"action","text","from","to","eda","value"});auto s=bytes(in.at("text"));U from=U(integer(in.at("from"))),to=U(integer(in.at("to")));EDA_UNITS eda=EDA_UNITS(integer(in.at("eda")));double n=scalar(in.at("value"));JSON info=nullptr;auto i=UR::getUnitInfo(from);if(i)info={{"unit",int(i->unit)},{"text",hex(std::string(i->unitString))},{"description",hex(std::string(i->description))},{"factor",bits(i->conversionToMM)}};JSON strings=JSON::array();for(auto&s:UR::getAllUnitStrings())strings.push_back(hex(s));
        return {{"parsed",int(UR::parseUnit(s))},{"valid",UR::isValidUnit(s)},{"string",hex(std::string(UR::getUnitString(from)))},{"strings",strings},{"info",info},{"eda_unit",int(UR::fromEdaUnits(eda))},{"factor",bits(UR::getConversionFactor(from,to))},{"converted",bits(UR::convertValue(n,from,to))},{"to_eda",bits(UR::convertToEdaUnits(n,s,eda))}};
    }
    if(action=="values"){
        fields(in,{"action","left","right","op"});auto l=value(in.at("left")),r=value(in.at("right"));int op=integer(in.at("op"));if(op<0||op>255)bad();
        return {{"left_double",as_double(l)},{"right_double",as_double(r)},{"left_string",hex(VALUE_UTILS::ToString(l))},{"right_string",hex(VALUE_UTILS::ToString(r))},{"left_char",uint8_t(VALUE_UTILS::ToChar(l))},{"right_char",uint8_t(VALUE_UTILS::ToChar(r))},{"left_truthy",VALUE_UTILS::IsTruthy(l)},{"right_truthy",VALUE_UTILS::IsTruthy(r)},{"concat",encode(VALUE_UTILS::ConcatStrings(l,r))},{"arithmetic",outcome(VALUE_UTILS::ArithmeticOp(l,r,char(op)))}};
    }
    if(action=="token"){
        fields(in,{"action","string","number"});auto s=MakeStringToken(bytes(in.at("string")));auto n=MakeNumberToken(scalar(in.at("number")));return {{"string",{{"text",hex(GetTokenString(s))},{"number",bits(GetTokenDouble(s))},{"is_string",s.isString}}},{"number",{{"text",hex(GetTokenString(n))},{"number",bits(GetTokenDouble(n))},{"is_string",n.isString}}}};
    }
    if(action=="errors"){
        fields(in,{"action","ops"});ERROR_COLLECTOR c;JSON steps=JSON::array();for(auto&op:list(in.at("ops"))){auto k=text(op.at("op"));if(k=="error"||k=="warning"){fields(op,{"op","text"});auto b=bytes(op.at("text"));if(k=="error")c.AddError(b);else c.AddWarning(b);}else if(k=="syntax"){fields(op,{"op","line","column"});c.AddSyntaxError(integer(op.at("line")),integer(op.at("column")));}else if(k=="parse"){fields(op,{"op"});c.AddParseFailure();}else if(k=="clear"){fields(op,{"op"});c.Clear();}else bad();steps.push_back(collector(c));}return {{"steps",steps},{"state",collector(c)}};
    }
    if(action=="result"){
        fields(in,{"action","value","error"});auto success=MakeValue<VALUE>(value(in.at("value")));auto failure=MakeError<VALUE>(bytes(in.at("error")));bool wrongValue=false,wrongError=false;try{failure.GetValue();}catch(const std::bad_variant_access&){wrongValue=true;}try{success.GetError();}catch(const std::bad_variant_access&){wrongError=true;}
        return {{"success",outcome(success)},{"failure",outcome(failure)},{"success_flags",{success.HasValue(),success.HasError(),bool(success)}},{"failure_flags",{failure.HasValue(),failure.HasError(),bool(failure)}},{"wrong_value",wrongValue},{"wrong_error",wrongError}};
    }
    if(action=="ast"){
        fields(in,{"action","nodes","raw","visitor"});bool raw=boolean(in.at("raw"));DOC doc;size_t budget=256;for(auto&n:list(in.at("nodes"))){auto p=node(n,raw,0,budget);if(raw)doc.AddNodeRaw(p.release());else doc.AddNode(std::move(p));}
        auto visitor=[&](const NODE&)->RESULT<VALUE>{auto&v=in.at("visitor");if(v.contains("error")){fields(v,{"error"});return MakeError<VALUE>(bytes(v.at("error")));}return MakeValue<VALUE>(value(v));};
        // Validate even an empty document's callback payload.
        NODE probe;visitor(probe);JSON nodes=JSON::array(),visits=JSON::array();for(auto&n:doc.GetNodes()){nodes.push_back(encode_node(n.get()));visits.push_back(n?outcome(n->Accept(visitor)):JSON(nullptr));}
        size_t iterated=0;for(auto it=doc.begin();it!=doc.end();++it)++iterated;return {{"nodes",nodes},{"iterated",iterated},{"has_errors",doc.HasErrors()},{"errors",doc.GetErrors()},{"summary",hex(doc.GetErrorSummary())},{"visits",visits}};
    }
    if(action=="contexts"){
        fields(in,{"action","ops"});std::map<int,std::unique_ptr<PARSE_CONTEXT>> contexts;std::array<ERROR_COLLECTOR,3> collectors;JSON steps=JSON::array();
        for(auto&op:list(in.at("ops"))){auto k=text(op.at("op"));if(k=="open"){fields(op,{"op","id","collector"});int id=integer(op.at("id")),c=integer(op.at("collector"));if(c<0||c>=3||contexts.contains(id))bad();contexts[id]=std::make_unique<PARSE_CONTEXT>(collectors[c]);if(&contexts[id]->errors!=&collectors[c])throw std::runtime_error("context collector mismatch");}else if(k=="close"){fields(op,{"op","id"});if(!contexts.erase(integer(op.at("id"))))bad();}else if(k=="error"){fields(op,{"op","text"});auto b=bytes(op.at("text"));if(g_errorCollector)g_errorCollector->AddError(b);}else bad();JSON active=nullptr,states=JSON::array();for(size_t i=0;i<collectors.size();++i){states.push_back(collector(collectors[i]));if(g_errorCollector==&collectors[i])active=i;}steps.push_back({{"active",active},{"collectors",states}});}return {{"steps",steps}};
    }
    bad();return nullptr;
}
JSON run(const JSON&in){return oracle::RunIsolated([&]{try{return program(in);}catch(const nlohmann::json::exception&){bad();return JSON();}});}
}
namespace oracle{void RegisterTextEvalFoundation(REGISTRY&r){r.Add(ID,"include/text_eval/text_eval_parser.h",run);}}
