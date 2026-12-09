// SPDX-License-Identifier: GPL-3.0-or-later
// The complete unchanged source is compiled exactly once here, making its real
// action templates available without fabricated constructors or state classes.
#include "registry.h"
#include "isolation.h"
#include <io/cadstar/cadstar_parts_lib_parser.cpp>
#include "shims/cadstar_parts_codec.h"
#include <climits>
#include <cstdio>
#include <filesystem>
#include <memory>
#include <unistd.h>
namespace
{
using oracle::JSON;
using cadstar_codec::encode;
constexpr const char* UNIT_ID="common.io.cadstar.application.pure.p001";
void keys(const JSON&v,std::initializer_list<const char*> fields)
{
    if(!v.is_object())throw std::invalid_argument("expected object");
    if(v.size()!=fields.size())throw std::invalid_argument("unexpected or missing field");
    for(auto f:fields)if(!v.contains(f))throw std::invalid_argument("unexpected or missing field");
}
std::string text(const JSON&v){if(!v.is_string())throw std::invalid_argument("expected string");return v.get<std::string>();}
std::string operation(const JSON&v)
{
    if(!v.is_object())throw std::invalid_argument("expected object");
    if(!v.contains("op")||!v.at("op").is_string())throw std::invalid_argument("expected op string");return v.at("op").get<std::string>();
}
bool boolean(const JSON&v){if(!v.is_boolean())throw std::invalid_argument("expected boolean");return v.get<bool>();}
long integer(const JSON&v,long low=LONG_MIN,long high=LONG_MAX)
{
    if(!v.is_number_integer())throw std::invalid_argument("integer out of range");
    if(v.is_number_unsigned()&&v.get<uint64_t>()>static_cast<uint64_t>(LONG_MAX))throw std::invalid_argument("integer out of range");
    long n=v.get<long>();if(n<low||n>high)throw std::invalid_argument("integer out of range");return n;
}
std::optional<long> optionalLong(const JSON&v){return v.is_null()?std::nullopt:std::optional<long>(integer(v));}
std::string bytes(const JSON&v)
{
    if(!v.is_string())throw std::invalid_argument("expected bytes");auto s=v.get<std::string>();
    if(s.size()>131072)throw std::invalid_argument("too many bytes");
    auto digit=[](char c){if(c>='0'&&c<='9')return c-'0';if(c>='a'&&c<='f')return c-'a'+10;throw std::invalid_argument("invalid bytes");};
    if(s.size()%2)throw std::invalid_argument("invalid bytes");std::string out;
    for(size_t i=0;i<s.size();i+=2)out+=char(digit(s[i])*16+digit(s[i+1]));return out;
}
std::optional<std::string> optionalBytes(const JSON&v){return v.is_null()?std::nullopt:std::optional<std::string>(bytes(v));}
const JSON& array(const JSON&v){if(!v.is_array())throw std::invalid_argument("expected array");return v;}
CADSTAR_PART_PIN pin(const JSON&v)
{
    keys(v,{"id","position","kind","loading"});
    return CADSTAR_PART_PIN(integer(v.at("id")),CADSTAR_PIN_POSITION(integer(v.at("position"),INT_MIN,INT_MAX)),CADSTAR_PIN_TYPE(integer(v.at("kind"),INT_MIN,INT_MAX)),optionalLong(v.at("loading")));
}
class Capture
{
public:
    Capture():old(std::cerr.rdbuf(errors.rdbuf()))
    {
        std::fflush(stdout);saved=::dup(STDOUT_FILENO);file=std::tmpfile();
        if(saved<0||!file||::dup2(::fileno(file),STDOUT_FILENO)<0)
        {
            restore();if(file){std::fclose(file);file=nullptr;}
            throw std::runtime_error("capture unavailable");
        }
    }
    ~Capture(){restore();if(file)std::fclose(file);}
    void restore(){if(saved>=0){std::fflush(stdout);::dup2(saved,STDOUT_FILENO);::close(saved);saved=-1;}if(old){std::cerr.rdbuf(old);old=nullptr;}}
    std::pair<std::string,std::string> finish()
    {
        restore();if(std::fseek(file,0,SEEK_SET))throw std::runtime_error("capture seek failed");
        std::string data;char buf[4096];size_t n;
        while((n=std::fread(buf,1,sizeof(buf),file)))data.append(buf,n);
        if(std::ferror(file))throw std::runtime_error("capture read failed");return {data,errors.str()};
    }
private:
    std::ostringstream errors;std::streambuf*old=nullptr;int saved=-1;std::FILE*file=nullptr;
};
template<class Rule> JSON rule(const std::string&data,bool actions,CADSTAR_LIB_PARSER_STATE&state)
{
    tao::pegtl::string_input input(data,"from_content");JSON matched=nullptr,exception=nullptr;
    try
    {
        matched=actions?tao::pegtl::parse<Rule,CADSTAR_LIB_PARSER_ACTION>(input,state):tao::pegtl::parse<Rule>(input);
    }
    catch(const tao::pegtl::parse_error&e)
    {
        auto p=e.positions().front();exception={{"position",p.byte},{"message",encode(std::string(e.message()))}};
    }
    return {{"matched",matched},{"position",input.byte()},{"exception",exception}};
}
JSON rule(const std::string&name,const std::string&data,bool actions,CADSTAR_LIB_PARSER_STATE&state)
{
#define CADSTAR_RULE(Name,Type) if(name==Name)return rule<Type>(data,actions,state);
#include "reference/cadstar_parts_rules.inc"
#undef CADSTAR_RULE
    throw std::invalid_argument("unknown rule");
}
// Only an exhausted numeric sentry leaves the genuine helper's local long uninitialized.
void guardLong(const std::string&data)
{
    long a=17,b=-29;std::istringstream x(data),y(data);x>>a;y>>b;
    if(a!=b)throw std::invalid_argument("undefined CADSTAR operation");
}
class Fixture
{
public:
    explicit Fixture(const std::string&data)
    {
        char name[]="/tmp/kicad-cadstar-parts-XXXXXX";int fd=::mkstemp(name);
        if(fd<0)throw std::runtime_error("fixture creation failed");path=name;
        size_t done=0;
        while(done<data.size())
        {
            ssize_t n=::write(fd,data.data()+done,data.size()-done);
            if(n<0&&errno==EINTR)continue;
            if(n<=0){::close(fd);std::remove(path.c_str());throw std::runtime_error("fixture write failed");}done+=size_t(n);
        }
        if(::close(fd)){std::remove(path.c_str());throw std::runtime_error("fixture close failed");}
    }
    ~Fixture(){std::remove(path.c_str());}
    std::string path;
};
JSON readResult(CADSTAR_PARTS_LIB_PARSER&parser,const std::string&data)
{
    Capture capture;auto model=parser.ReadContent(data);auto [out,err]=capture.finish();
    return {{"model",encode(model)},{"stdout",encode(out)},{"stderr",encode(err)}};
}
JSON runProgram(const JSON&input)
{
    keys(input,{"ops"});auto&ops=array(input.at("ops"));if(ops.size()>128)throw std::invalid_argument("too many operations");
    CADSTAR_LIB_PARSER_STATE state;CADSTAR_PARTS_LIB_PARSER parser;JSON out=JSON::array();
    for(const auto&v:ops)
    {
        auto op=operation(v);JSON value;
        if(op=="reset"){keys(v,{"op"});state=CADSTAR_LIB_PARSER_STATE();value=nullptr;}
        else if(op=="rules")
        {
            keys(v,{"op"});value=JSON::array();
#define CADSTAR_RULE(Name,Type) value.push_back(Name);
#include "reference/cadstar_parts_rules.inc"
#undef CADSTAR_RULE
        }
        else if(op=="parse"){keys(v,{"op","bytes"});value=readResult(parser,bytes(v.at("bytes")));}
        else if(op=="header"){keys(v,{"op","bytes"});value=parser.CheckContentHeader(bytes(v.at("bytes")));}
        else if(op=="rule"){keys(v,{"op","name","bytes","actions"});value=rule(text(v.at("name")),bytes(v.at("bytes")),boolean(v.at("actions")),state);}
        else if(op=="long"){keys(v,{"op","bytes"});auto data=bytes(v.at("bytes"));guardLong(data);value=helperStringToLong(data);}
        else if(op=="pin"){keys(v,{"op","value"});value=encode(pin(v.at("value")));}
        else if(op=="symbol")
        {
            keys(v,{"op","name","alternate","pins"});auto&list=array(v.at("pins"));if(list.size()>1024)throw std::invalid_argument("too many pins");
            std::vector<CADSTAR_PART_PIN> pins;for(const auto&p:list)pins.push_back(pin(p));
            value=encode(CADSTAR_PART_SYMBOL_ENTRY(bytes(v.at("name")),optionalBytes(v.at("alternate")),pins));
        }
        else if(op=="file")
        {
            keys(v,{"op","bytes","mode","method"});auto method=text(v.at("method")),mode=text(v.at("mode"));
            if(mode!="data"&&mode!="missing")throw std::invalid_argument("unknown file mode");
            auto data=bytes(v.at("bytes"));std::unique_ptr<Fixture> fixture;
            if(mode=="data")fixture=std::make_unique<Fixture>(data);
            std::string path=fixture?fixture->path:"";
            if(method!="read_path"&&method!="read_string"&&method!="header_path"&&method!="header_string")throw std::invalid_argument("unknown file method");
            Capture capture;
            try
            {
                if(method=="read_path"||method=="read_string")
                {
                    auto model=method=="read_path"?parser.ReadFile(std::filesystem::path(path)):parser.ReadFile(path);
                    auto [out,err]=capture.finish();value={{"model",encode(model)},{"stdout",encode(out)},{"stderr",encode(err)}};
                }
                else{value=method=="header_path"?parser.CheckFileHeader(std::filesystem::path(path)):parser.CheckFileHeader(path);capture.finish();}
            }
            catch(const std::filesystem::filesystem_error&e){capture.finish();value={{"exception",{{"code",e.code().value()},{"category",encode(std::string(e.code().category().name()))},{"message",encode(std::string(e.what()))}}}};}
        }
        else throw std::invalid_argument("unknown operation");
        out.push_back({{"value",value},{"state",encode(state)}});
    }
    return {{"steps",out}};
}
JSON run(const JSON&input){return oracle::RunIsolated([&]{return runProgram(input);});}
}
namespace oracle{void RegisterCadstarParts(REGISTRY&r){r.Add(UNIT_ID,"common/io/cadstar/cadstar_parts_lib_parser.cpp; grammar and model headers",run);}}
