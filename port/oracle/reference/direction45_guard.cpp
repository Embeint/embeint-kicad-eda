// SPDX-License-Identifier: GPL-3.0-or-later
// Guarded evaluation of unchanged pinned direction_45.cpp; never supplies an oracle reply.
// Dependent arithmetic guards derive from the accepted shape-arc/line-chain adapters.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#include "direction45_guard.h"
#include "registry.h"
#include "kimath_log.h"
#include <geometry/direction45.h>
#include <geometry/shape_line_chain.h>
#include <trigo.h>
#define SHAPE_ARC_GUARD_REFUSAL "undefined initial trace operation"
#include "shims/shape_arc_guard.h"

namespace
{
using namespace shape_arc_guard;

bool guardedHit( const VECTOR2I& ref, const VECTOR2I& start, const VECTOR2I& end )
{
    int xmin=start.x, xmax=end.x, ymin=start.y, ymax=end.y;
    const VECTOR2I delta=subI( start, ref );
    if( xmax<xmin ) std::swap(xmax,xmin);
    if( ymax<ymin ) std::swap(ymax,ymin);
    if( I(int64_t(ymin)-ref.y)>0 || I(int64_t(ref.y)-ymax)>0
        || I(int64_t(xmin)-ref.x)>0 || I(int64_t(ref.x)-xmax)>0 ) return false;
    if( start.x==end.x && ref.y>ymin && ref.y<ymax )
    {
        if( delta.x==INT_MIN ) undefined();
        return std::abs(delta.x)<=0;
    }
    if( start.y==end.y && ref.x>xmin && ref.x<xmax )
    {
        if( delta.y==INT_MIN ) undefined();
        return std::abs(delta.y)<=0;
    }
    guardSquaredDistance(SEG(start,end),ref);
    return TestSegmentHit(ref,start,end,0);
}

void guardSimplify( const SHAPE_LINE_CHAIN& chain )
{
    if( chain.PointCount()<3 ) return;
    const auto& pts=chain.CPoints();
    const auto& shapes=chain.CShapes();
    const size_t n=pts.size();
    const bool closed=chain.IsClosed();
    auto index=[&](size_t i) { if(i>=shapes.size()) undefined(); };
    for(size_t start=0; start<n;)
    {
        index(start);
        if(!closed && start==n-2) break;
        size_t end=(start+2)%n;
        bool can=true;
        while(can && end!=start && (end>start || closed))
        {
            for(size_t test=(start+1)%n; test!=end; test=(test+1)%n)
            {
                index(test);
                // shape_line_chain.cpp's SHAPE_IS_PT is -1.
                if(shapes[test].first!=-1 || !guardedHit(pts[test],pts[start],pts[end]))
                { can=false; break; }
            }
            if(can) end=(end+1)%n;
        }
        if(end==(start+2)%n) ++start;
        else
        {
            const size_t next=(end+n-1)%n;
            if(next<=start) break;
            start=next;
        }
    }
}

// These are guard-only types around genuine objects, not substitutes used for replies.
// Their wrappers check callees before executing them. The owned body below is included raw
// from the pin with only its class names redirected to these private preflight types.
struct D45_GUARD_ARC : SHAPE_ARC
{
    D45_GUARD_ARC() = default;
    D45_GUARD_ARC( const VECTOR2I& center, const VECTOR2I& start, const EDA_ANGLE& angle )
    {
        VECTOR2D mid=start, end=start;
        RotatePoint(mid,VECTOR2D(center),-angle/2.0);
        RotatePoint(end,VECTOR2D(center),-angle);
        guardUpdateValues(start,KiROUND(mid),KiROUND(end));
        SHAPE_ARC::operator=(SHAPE_ARC(center,start,angle));
    }
    void ConstructFromStartEndAngle( const VECTOR2I& start, const VECTOR2I& end,
                                    const EDA_ANGLE& angle )
    {
        const VECTOR2D center=CalcArcCenter(start,end,angle);
        if(std::isnan(center.x)||std::isnan(center.y)) undefined();
        const VECTOR2I mid=guardRotate(start,VECTOR2I(center),-angle/2.0);
        guardUpdateValues(start,mid,end);
        SHAPE_ARC::ConstructFromStartEndAngle(start,end,angle);
    }
    void ConstructFromStartEndCenter( const VECTOR2I& start, const VECTOR2I& end,
                                     const VECTOR2I& center, bool clockwise )
    {
        EDA_ANGLE a(subI(start,center)), b(subI(end,center));
        a.Normalize(); b.Normalize();
        EDA_ANGLE angle=b-a;
        angle=clockwise ? angle.Normalize()-ANGLE_360 : angle.Normalize();
        const VECTOR2I mid=guardRotate(start,center,-angle/2.0);
        guardUpdateValues(start,mid,end);
        SHAPE_ARC::ConstructFromStartEndCenter(start,end,center,clockwise);
    }
};

struct D45_GUARD_CHAIN : SHAPE_LINE_CHAIN
{
    void Append( const VECTOR2I& point ) { SHAPE_LINE_CHAIN::Append(point); }
    void Append( const D45_GUARD_ARC& arc )
    {
        // These chains are open, contain at most one arc and two added plain points, and
        // have no caller-supplied shape indices. Append's index adjustments cannot overflow.
        guardConvertToPolyline(arc,SHAPE_ARC::DefaultAccuracyForPCB()/5);
        SHAPE_LINE_CHAIN::Append(arc);
    }
    void Simplify() { guardSimplify(*this); SHAPE_LINE_CHAIN::Simplify(); }
};

struct D45_GUARD_DIRECTION
{
    using CORNER_MODE=DIRECTION_45::CORNER_MODE;
    static constexpr int UNDEFINED=-1;
    int m_dir;
    bool IsDiagonal() const { return DIRECTION_45(static_cast<DIRECTION_45::Directions>(m_dir)).IsDiagonal(); }
    const D45_GUARD_CHAIN BuildInitialTrace( const VECTOR2I&, const VECTOR2I&, bool, CORNER_MODE ) const;
};
}

// Both headers in the source were included above before these class-name macros. No pinned
// byte is rewritten; the genuine DIRECTION_45 definition remains compiled once in kimath.
#define DIRECTION_45 D45_GUARD_DIRECTION
#define SHAPE_LINE_CHAIN D45_GUARD_CHAIN
#define SHAPE_ARC D45_GUARD_ARC
#include <geometry/direction_45.cpp>
#undef SHAPE_ARC
#undef SHAPE_LINE_CHAIN
#undef DIRECTION_45

namespace direction45_guard
{
void Evaluate(int direction,const VECTOR2I& p0,const VECTOR2I& p1,bool start,int mode)
{
    if(mode<0||mode>3)throw std::invalid_argument("undefined initial trace operation");
    oracle::kimath_log::PAUSE pause;
    const D45_GUARD_DIRECTION guard{direction};
    guard.BuildInitialTrace(p0,p1,start,static_cast<D45_GUARD_DIRECTION::CORNER_MODE>(mode));
}
}
