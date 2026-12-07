// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad geometry_utils.cpp, shape_rect.cpp, shape_segment.h and
// shape_collisions.cpp. Copyright (C) 2013-2017 CERN and The KiCad Developers.
// Native-only domain preflight. Every reply still executes the genuine source.
// Reuse the accepted primitive/callee guards, with this adapter's refusal text.
#pragma once
#define SHAPE_ARC_GUARD_REFUSAL "undefined geometry utils operation"
#include "shape_arc_guard.h"
#undef SHAPE_ARC_GUARD_REFUSAL
#include "shape_basic_guard.h"
#include <geometry/segment_index.h>
#include <geometry/shape_rect.h>
#include <geometry/shape_simple.h>
#include <geometry/shape_compound.h>

namespace geometry_utils_hit_guard
{
using namespace shape_basic_guard;

// This callback is used only by the extracted chain-pair guard traversal. It
// preserves the original SEG::Collide's reached subtractions and short circuits.
bool guardPair( const SEG& a, const SEG& b, int clearance, int* actual = nullptr )
{
    if( actual || clearance != 0 ) throw std::logic_error("unexpected geometry-utils pair guard contract");
    if( a.A == a.B ) guardSquaredDistance(b,a.A);
    else if( b.A == b.B ) guardSquaredDistance(a,b.A);
    else
    {
        guardIntersects(a,b,false,false,false);
        if( a.Intersects(b) ) return a.Collide(b,clearance);
        for( auto [s,p] : { std::pair<const SEG*,VECTOR2I>{&a,b.A}, {&a,b.B}, {&b,a.A}, {&b,a.B} } )
        {
            guardSquaredDistance(*s,p);
            if( s->SquaredDistance(p)==0 ) break;
        }
    }
    return a.Collide(b,clearance);
}

// The verified source fragment retains its actual spatial-index traversal.
// Its six straight-pair calls use guardPair; arc-free fixtures and null output
// pointers make the other native branches unreachable, without deleting them.
#include "geometry-utils-collision-guard.inc"

void pointInside( const SHAPE_LINE_CHAIN_BASE& c, VECTOR2I p )
{
    gPointInside(c,p,0,false);
}

void circleSeg( const SHAPE_CIRCLE& c, const SEG& seg )
{
    guardNearestPoint(seg,c.GetCenter());
    subI(seg.NearestPoint(c.GetCenter()),c.GetCenter());
}

void rectSeg( const SHAPE_RECT& r, const SEG& seg )
{
    // BBox(0) constructs a BOX2I from int origin/size. Its normalization widens
    // first, so neither an INT_MIN size nor an int endpoint wrap is UB.
    auto bbox=r.BBox();
    if( bbox.Contains(seg.A) || bbox.Contains(seg.B) ) return;
    const auto p=r.GetPosition();
    const int right=I(int64_t(p.x)+r.GetWidth()), bottom=I(int64_t(p.y)+r.GetHeight());
    const std::array<VECTOR2I,5> corners={p,VECTOR2I(p.x,bottom),VECTOR2I(right,bottom),VECTOR2I(right,p.y),p};
    for( int i=0;i<4;++i ) gSegSquaredDistance(SEG(corners[i],corners[i+1]),seg);
}

void hitSeg( const SHAPE& shape, const SEG& seg )
{
    if( auto c=dynamic_cast<const SHAPE_CIRCLE*>(&shape) ) circleSeg(*c,seg);
    else if( auto r=dynamic_cast<const SHAPE_RECT*>(&shape) ) rectSeg(*r,seg);
    else if( auto s=dynamic_cast<const SHAPE_SEGMENT*>(&shape) )
    {
        I(int64_t(s->GetWidth())+1); // source half-width rounding
        if( seg.A==seg.B ) guardSquaredDistance(s->GetSeg(),seg.A);
        else gSegSquaredDistance(s->GetSeg(),seg);
    }
    else if( auto c=dynamic_cast<const SHAPE_LINE_CHAIN*>(&shape) ) gCollideSeg(*c,c,seg,0,false,false);
    else if( auto c=dynamic_cast<const SHAPE_SIMPLE*>(&shape) ) gCollideSeg(c->Vertices(),&c->Vertices(),seg,0,false,false);
    else if( auto c=dynamic_cast<const SHAPE_COMPOUND*>(&shape) )
    {
        for( auto child:c->Shapes() )
        {
            if(!child) shape_arc_guard::undefined();
            hitSeg(*child,seg);
            if(child->Collide(seg)) break;
        }
    }
    else if(!dynamic_cast<const SHAPE_NULL*>(&shape)) throw std::logic_error("unexpected geometry-utils shape fixture");
}

// Preflight of Collide(shape, chain, 0, nullptr, nullptr). The actual source
// call determines every branch after a guarded primitive. No preflight value
// becomes a numerical reply or an Unported success.
void hitPair( const SHAPE& shape, const SHAPE_LINE_CHAIN& hitter )
{
    if(auto compound=dynamic_cast<const SHAPE_COMPOUND*>(&shape))
    {
        for(auto child:compound->Shapes())
        {
            if(!child) shape_arc_guard::undefined();
            hitPair(*child,hitter);
            if(child->Collide(&hitter)) break;
        }
    }
    else if(auto circle=dynamic_cast<const SHAPE_CIRCLE*>(&shape))
    {
        if(hitter.IsClosed())
        {
            pointInside(hitter,circle->GetCenter());
            if(hitter.PointInside(circle->GetCenter())) return;
        }
        for(size_t i=0;i<hitter.GetSegmentCount();++i)
        {
            auto seg=hitter.GetSegment(i);
            circleSeg(*circle,seg);
            if(circle->Collide(seg)) break;
        }
    }
    else if(auto rect=dynamic_cast<const SHAPE_RECT*>(&shape))
    {
        if(hitter.IsClosed())
        {
            pointInside(hitter,rect->Centre());
            if(hitter.PointInside(rect->Centre())) return;
        }
        for(size_t i=0;i<hitter.GetSegmentCount();++i)
        {
            auto seg=hitter.GetSegment(i);
            rectSeg(*rect,seg);
            if(rect->Collide(seg)) break;
        }
    }
    else if(auto segment=dynamic_cast<const SHAPE_SEGMENT*>(&shape))
        gCollideSeg(hitter,&hitter,segment->GetSeg(),segment->GetWidth()/2,false,false);
    else if(auto chain=dynamic_cast<const SHAPE_LINE_CHAIN_BASE*>(&shape))
    {
        if(hitter.IsClosed() && chain->GetPointCount()>0)
        {
            pointInside(hitter,chain->GetPoint(0));
            if(hitter.PointInside(chain->GetPoint(0))) return;
        }
        if(chain->IsClosed() && hitter.GetPointCount()>0)
        {
            pointInside(*chain,hitter.GetPoint(0));
            if(chain->PointInside(hitter.GetPoint(0))) return;
        }
        Collide(*chain,hitter,0,nullptr,nullptr,nullptr);
    }
    else if(!dynamic_cast<const SHAPE_NULL*>(&shape)) throw std::logic_error("unexpected geometry-utils shape fixture");
}

void hit( const SHAPE_LINE_CHAIN& hitter, const SHAPE& hittee, bool contained )
{
    if(hitter.IsClosed())
    {
        if(!contained) { hitPair(hittee,hitter); return; }
        if(auto compound=dynamic_cast<const SHAPE_COMPOUND*>(&hittee))
        {
            for(auto child:compound->Shapes())
            {
                if(!child) return;
                hitPair(*child,hitter);
                if(!child->Collide(&hitter)) return;
            }
        }
        else
        {
            hitPair(hittee,hitter);
            if(!hittee.Collide(&hitter)) return;
        }
    }
    for(int i=0;i<hitter.SegmentCount();++i)
    {
        auto seg=hitter.CSegment(i);
        hitSeg(hittee,seg);
        if(hittee.Collide(seg)) return;
    }
}
}
