// SPDX-License-Identifier: GPL-3.0-or-later
// Replies come only from unchanged DIRECTION_45::BuildInitialTrace in the pinned kimath archive.
#include "registry.h"
#include "kimath_log.h"
#include "reference/direction45_guard.h"
#include <geometry/direction45.h>
#include <geometry/shape_line_chain.h>
#include <bit>
#include <cerrno>
#include <climits>
#include <csignal>
#include <cstdio>
#include <fcntl.h>
#include <iomanip>
#include <iostream>
#include <locale>
#include <sstream>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

namespace
{
using oracle::JSON;
constexpr const char* TRACE_UNIT="libs.kimath.src.geometry.direction_45.application.ui.p001";
void keys(const JSON& v)
{
    if(!v.is_object()) throw std::invalid_argument("expected object");
    if(!v.contains("p0")||!v.contains("p1")) throw std::invalid_argument("unexpected or missing field");
    for(const auto& [k,val]:v.items())
        if(k!="p0"&&k!="p1"&&k!="direction"&&k!="start_diagonal"&&k!="mode"&&k!="diagnostic_host")
            throw std::invalid_argument("unexpected or missing field");
}
int integer(const JSON& v)
{
    if(!v.is_number_integer()||(v.is_number_unsigned()&&v.get<uint64_t>()>INT_MAX)
       ||v.get<int64_t>()<INT_MIN||v.get<int64_t>()>INT_MAX)
        throw std::invalid_argument("integer out of range");
    return v.get<int>();
}
VECTOR2I point(const JSON& v)
{
    if(!v.is_array()||v.size()!=2) throw std::invalid_argument("expected point");
    return VECTOR2I(integer(v[0]),integer(v[1]));
}
bool boolean(const JSON& v,const char* field,bool fallback=false)
{
    if(!v.contains(field))return fallback;
    if(!v.at(field).is_boolean())throw std::invalid_argument(std::string("expected bool: ")+field);
    return v.at(field).get<bool>();
}

void preflight(int direction,const VECTOR2I& p0,const VECTOR2I& p1,bool start,int mode)
{
    // CORNER_MODE is unscoped and has no fixed underlying type: converting values
    // outside 0..3 is undefined before any BuildInitialTrace shortcut can run.
    if(mode<0||mode>3)throw std::invalid_argument("undefined initial trace operation");
    std::cout.flush(); std::cerr.flush(); std::fflush(nullptr);
    const pid_t pid=fork();
    if(pid<0)throw std::runtime_error("initial trace preflight fork failed");
    if(pid==0)
    {
        const rlimit core{0,0};setrlimit(RLIMIT_CORE,&core);
        alarm(10);
        // This instrumented preflight never produces a protocol reply. Its own diagnostic
        // assertions must not be confused with the later genuine call's observable events.
        const int sink=open("/dev/null",O_WRONLY);
        if(sink>=0){dup2(sink,STDOUT_FILENO);dup2(sink,STDERR_FILENO);close(sink);}
        try { direction45_guard::Evaluate(direction,p0,p1,start,mode);_exit(0); }
        catch(const std::invalid_argument&){_exit(10);}
        catch(...){_exit(11);} // Never resume the shared stdin loop from a preflight child.
    }
    int status=0;
    while(waitpid(pid,&status,0)<0)
        if(errno!=EINTR)throw std::runtime_error("initial trace preflight wait failed");
    if(WIFEXITED(status)&&WEXITSTATUS(status)==0)return;
    if((WIFEXITED(status)&&WEXITSTATUS(status)==10)
       ||(WIFSIGNALED(status)&&(WTERMSIG(status)==SIGILL||WTERMSIG(status)==SIGTRAP)))
        throw std::invalid_argument("undefined initial trace operation");
    throw std::runtime_error("initial trace preflight failed");
}

JSON pt(const VECTOR2I& p){return JSON{p.x,p.y};}
JSON box(const BOX2I& b){return JSON{{"pos",pt(b.GetPosition())},{"size",JSON{b.GetSize().x,b.GetSize().y}}};}
JSON bits(double x)
{
    std::ostringstream s;s.imbue(std::locale::classic());s<<std::hex<<std::setw(16)<<std::setfill('0')<<std::bit_cast<uint64_t>(x);return s.str();
}
JSON state(const SHAPE_LINE_CHAIN& c)
{
    JSON points=JSON::array(),shapes=JSON::array(),arcs=JSON::array();
    for(const auto& p:c.CPoints())points.push_back(pt(p));
    for(const auto& [a,b]:c.CShapes())shapes.push_back({a,b});
    for(const auto& a:c.CArcs())
        arcs.push_back(JSON{{"start",pt(a.GetP0())},{"mid",pt(a.GetArcMid())},{"end",pt(a.GetP1())},
                            {"width",a.GetWidth()},{"center",pt(a.GetCenter())},{"radius",bits(a.GetRadius())}});
    return JSON{{"points",points},{"shapes",shapes},{"arcs",arcs},{"closed",c.IsClosed()},
                {"width",c.Width()},{"cached_bbox",box(*c.GetCachedBBox())}};
}
JSON run(const JSON& v)
{
    keys(v);const VECTOR2I p0=point(v.at("p0")),p1=point(v.at("p1"));
    const int direction=v.contains("direction")?integer(v.at("direction")):-1;
    const bool start=boolean(v,"start_diagonal");
    const int mode=v.contains("mode")?integer(v.at("mode")):0;
    boolean(v,"diagnostic_host"); // Native host is genuine in both production/diagnostic requests.
    preflight(direction,p0,p1,start,mode);
    const DIRECTION_45 d(static_cast<DIRECTION_45::Directions>(direction));
    if(!v.contains("mode"))
    {
        if(!v.contains("start_diagonal"))return state(d.BuildInitialTrace(p0,p1));
        return state(d.BuildInitialTrace(p0,p1,start));
    }
    return state(d.BuildInitialTrace(p0,p1,start,static_cast<DIRECTION_45::CORNER_MODE>(mode)));
}
}
namespace oracle
{
void RegisterDirection45Source(REGISTRY& r)
{
    r.Add(TRACE_UNIT,"libs/kimath/src/geometry/direction_45.cpp",kimath_log::Logged<run>);
}
}
