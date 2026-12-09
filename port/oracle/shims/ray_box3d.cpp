// SPDX-License-Identifier: GPL-3.0-or-later
// Fully initialized genuine public RAY state and real BBOX_3D construction.
#include "registry.h"
#include "isolation.h"
#include <3d_rendering/raytracing/shapes3D/bbox_3d.h>
#include <3d_rendering/raytracing/ray.h>
#include <bit>
#include <climits>
#include <iomanip>
#include <map>
#include <sstream>
namespace {
using oracle::JSON;
constexpr const char* UNIT_ID="3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001";
void fields(const JSON&v,std::initializer_list<const char*> names) {
    if(!v.is_object())throw std::invalid_argument("expected object");
    if(v.size()!=names.size())throw std::invalid_argument("unexpected or missing field");
    for(auto n:names)if(!v.contains(n))throw std::invalid_argument("unexpected or missing field");
}
long long integer(const JSON&v,long long low,long long high) {
    if(!v.is_number_integer()||(v.is_number_unsigned()&&v.get<uint64_t>()>uint64_t(LLONG_MAX)))throw std::invalid_argument("integer out of range");
    auto n=v.get<long long>();if(n<low||n>high)throw std::invalid_argument("integer out of range");return n;
}
uint32_t uint32(const JSON&v){return uint32_t(integer(v,0,UINT32_MAX));}
float scalar(const JSON&v) {
    if(!v.is_string())throw std::invalid_argument("expected binary32 bits");auto s=v.get<std::string>();
    if(s.size()!=8)throw std::invalid_argument("invalid binary32 bits");uint32_t n=0;
    for(char c:s){unsigned d;if(c>='0'&&c<='9')d=c-'0';else if(c>='a'&&c<='f')d=c-'a'+10;else throw std::invalid_argument("invalid binary32 bits");n=n*16+d;}
    return std::bit_cast<float>(n);
}
JSON bits(float v){std::ostringstream s;s<<std::hex<<std::setfill('0')<<std::setw(8)<<std::bit_cast<uint32_t>(v);return s.str();}
const JSON& array(const JSON&v,size_t n,const char*message){if(!v.is_array()||v.size()!=n)throw std::invalid_argument(message);return v;}
SFVEC3F vector(const JSON&v){auto&a=array(v,3,"expected vector");return {scalar(a[0]),scalar(a[1]),scalar(a[2])};}
JSON encode(const SFVEC3F&v){return JSON::array({bits(v.x),bits(v.y),bits(v.z)});}
RAY ray(const JSON&v) {
    fields(v,{"origin","direction","inverse","classification","ray_id","negative","slopes","offsets"});
    auto&neg=array(v.at("negative"),3,"expected three flags");auto&s=array(v.at("slopes"),6,"expected six scalars");auto&o=array(v.at("offsets"),6,"expected six scalars");
    RAY r{};r.m_Origin=vector(v.at("origin"));r.m_Dir=vector(v.at("direction"));r.m_InvDir=vector(v.at("inverse"));
    r.m_Classification=RAY_CLASSIFICATION(integer(v.at("classification"),INT_MIN,INT_MAX));r.rayID=uint32(v.at("ray_id"));
    for(size_t i=0;i<3;++i)r.m_dirIsNeg[i]=uint32(neg[i]);
    r.ibyj=scalar(s[0]);r.jbyi=scalar(s[1]);r.kbyj=scalar(s[2]);r.jbyk=scalar(s[3]);r.ibyk=scalar(s[4]);r.kbyi=scalar(s[5]);
    r.c_xy=scalar(o[0]);r.c_xz=scalar(o[1]);r.c_yx=scalar(o[2]);r.c_yz=scalar(o[3]);r.c_zx=scalar(o[4]);r.c_zy=scalar(o[5]);return r;
}
JSON encode(const RAY&r) {
    return {{"origin",encode(r.m_Origin)},{"direction",encode(r.m_Dir)},{"inverse",encode(r.m_InvDir)},
        {"classification",int(r.m_Classification)},{"ray_id",r.rayID},{"negative",{r.m_dirIsNeg[0],r.m_dirIsNeg[1],r.m_dirIsNeg[2]}},
        {"slopes",{bits(r.ibyj),bits(r.jbyi),bits(r.kbyj),bits(r.jbyk),bits(r.ibyk),bits(r.kbyi)}},
        {"offsets",{bits(r.c_xy),bits(r.c_xz),bits(r.c_yx),bits(r.c_yz),bits(r.c_zx),bits(r.c_zy)}}};
}
float* outputField(const JSON&v,BBOX_3D&box,RAY&ray) {
    fields(v,{"field"});if(!v.at("field").is_string())throw std::invalid_argument("expected output field");
    auto&min=const_cast<SFVEC3F&>(box.Min());auto&max=const_cast<SFVEC3F&>(box.Max());
    const std::map<std::string,float*> locations={
        {"box.min.x",&min.x},{"box.min.y",&min.y},{"box.min.z",&min.z},{"box.max.x",&max.x},{"box.max.y",&max.y},{"box.max.z",&max.z},
        {"ray.origin.x",&ray.m_Origin.x},{"ray.origin.y",&ray.m_Origin.y},{"ray.origin.z",&ray.m_Origin.z},
        {"ray.direction.x",&ray.m_Dir.x},{"ray.direction.y",&ray.m_Dir.y},{"ray.direction.z",&ray.m_Dir.z},
        {"ray.inverse.x",&ray.m_InvDir.x},{"ray.inverse.y",&ray.m_InvDir.y},{"ray.inverse.z",&ray.m_InvDir.z},
        {"ray.slopes.ibyj",&ray.ibyj},{"ray.slopes.jbyi",&ray.jbyi},{"ray.slopes.kbyj",&ray.kbyj},{"ray.slopes.jbyk",&ray.jbyk},{"ray.slopes.ibyk",&ray.ibyk},{"ray.slopes.kbyi",&ray.kbyi},
        {"ray.offsets.c_xy",&ray.c_xy},{"ray.offsets.c_xz",&ray.c_xz},{"ray.offsets.c_yx",&ray.c_yx},{"ray.offsets.c_yz",&ray.c_yz},{"ray.offsets.c_zx",&ray.c_zx},{"ray.offsets.c_zy",&ray.c_zy}};
    auto found=locations.find(v.at("field").get<std::string>());if(found==locations.end())throw std::invalid_argument("unknown output field");return found->second;
}
JSON program(const JSON&v) {
    fields(v,{"box","ray","ops"});fields(v.at("box"),{"min","max"});
    auto min=vector(v.at("box").at("min")),max=vector(v.at("box").at("max"));auto r=ray(v.at("ray"));
    // The source's real point constructor runs first. These const references
    // name mutable subobjects of this nonconst object, so the fixture writes are
    // defined public-reference access, preserving arbitrary/inverted/NaN bounds.
    BBOX_3D box(SFVEC3F(0.0f));const_cast<SFVEC3F&>(box.Min())=min;const_cast<SFVEC3F&>(box.Max())=max;
    auto&ops=v.at("ops");if(!ops.is_array())throw std::invalid_argument("expected array");
    if(ops.size()>256)throw std::invalid_argument("too many operations");JSON out=JSON::array();
    for(const auto&op:ops) {
        if(!op.is_object())throw std::invalid_argument("expected object");
        if(!op.contains("op")||!op.at("op").is_string())throw std::invalid_argument("expected op string");auto name=op.at("op").get<std::string>();
        if(name=="bounds"){fields(op,{"op"});out.push_back({{"min",encode(box.Min())},{"max",encode(box.Max())},{"distinct_storage",&box.Min()!=&box.Max()}});}
        else if(name=="ray"){fields(op,{"op"});out.push_back(encode(r));}
        else if(name=="intersect"){fields(op,{"op"});out.push_back(box.Intersect(r));}
        else if(name=="distance") {
            fields(op,{"op","out"});bool absent=op.at("out").is_null(),alias=op.at("out").is_object();float t=absent||alias?0.0f:scalar(op.at("out"));
            float* pointer=absent?nullptr:alias?outputField(op.at("out"),box,r):&t;
            // Both unchanged source overloads have identical ordered guards;
            // every admitted distance branch writes before returning true.
            // Refuse only the null dereference; a rejected ray calls the genuine
            // distance overload with its null pointer and preserves false.
            if(absent&&box.Intersect(r))throw std::invalid_argument("undefined ray box operation");
            bool hit=box.Intersect(r,pointer);out.push_back({{"hit",hit},{"out",absent?JSON(nullptr):bits(*pointer)}});
        }
        else throw std::invalid_argument("unknown operation");
    }
    return {{"steps",out},{"bounds",{{"min",encode(box.Min())},{"max",encode(box.Max())}}},{"ray",encode(r)}};
}
JSON run(const JSON&v){return oracle::RunIsolated([&]{return program(v);});}
}
namespace oracle {void RegisterRayBox3d(REGISTRY&r){r.Add(UNIT_ID,"3d-viewer/3d_rendering/raytracing/shapes3D/bbox_3d_ray.cpp",run);}}
