// SPDX-License-Identifier: GPL-3.0-or-later
// Exact callee arithmetic guards reused from the accepted line-chain p001 adapter.
// Replies always come from genuine pinned bodies, never from these guard walks.
#pragma once
#define SHAPE_ARC_GUARD_REFUSAL "undefined p006 operation"
#include "shape_arc_guard.h"
#include <geometry/shape_line_chain.h>
namespace { namespace shape_basic_guard {
using namespace shape_arc_guard;
using SLC = SHAPE_LINE_CHAIN;
void gSegNearestPoints( const SEG& aThis, const SEG& aSeg )
{
    guardIntersects( aThis, aSeg, false, false, true );
    if( aThis.Intersect( aSeg ) )
        return;
    guardNearestPoint( aSeg, aThis.A );
    guardNearestPoint( aSeg, aThis.B );
    guardNearestPoint( aThis, aSeg.A );
    guardNearestPoint( aThis, aSeg.B );
    subI( aSeg.NearestPoint( aThis.A ), aThis.A );
    subI( aSeg.NearestPoint( aThis.B ), aThis.B );
    subI( aThis.NearestPoint( aSeg.A ), aSeg.A );
    subI( aThis.NearestPoint( aSeg.B ), aSeg.B );
}

void gSegSquaredDistance( const SEG& aThis, const SEG& aSeg )
{
    if( aThis.A == aThis.B )
    {
        guardSquaredDistance( aSeg, aThis.A );
        return;
    }

    if( aSeg.A == aSeg.B )
    {
        guardSquaredDistance( aThis, aSeg.A );
        return;
    }

    guardIntersects( aThis, aSeg, false, false, false );
    if( aThis.Intersects( aSeg ) )
        return;

    guardNearestPoint( aSeg, aThis.A );
    guardNearestPoint( aSeg, aThis.B );
    guardNearestPoint( aThis, aSeg.A );
    guardNearestPoint( aThis, aSeg.B );
    subI( aSeg.NearestPoint( aThis.A ), aThis.A );
    subI( aSeg.NearestPoint( aThis.B ), aThis.B );
    subI( aThis.NearestPoint( aSeg.A ), aSeg.A );
    subI( aThis.NearestPoint( aSeg.B ), aSeg.B );
}

bool gRay( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt )
{
    const int pointCount = static_cast<int>( aBase.GetPointCount() );
    bool      inside = false;

    for( int i = 0; i < pointCount; )
    {
        const VECTOR2I p1 = aBase.GetPoint( i++ );
        const VECTOR2I p2 = aBase.GetPoint( i == pointCount ? 0 : i );
        const VECTOR2I diff = subI( p2, p1 );

        if( diff.y == 0 )
            continue;

        const int d = rescale( diff.x, I( int64_t( aPt.y ) - p1.y ), diff.y );

        if( ( p1.y >= aPt.y ) != ( p2.y >= aPt.y ) && I( int64_t( aPt.x ) - p1.x ) < d )
            inside = !inside;
    }

    return inside;
}

void gEdgeContainingPoint( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt, int aAccuracy )
{
    const int64_t threshold = I( int64_t( aAccuracy ) + 1 );
    const size_t  pointCount = aBase.GetPointCount();

    if( pointCount == 0 )
        return;

    if( pointCount == 1 )
    {
        guardSquaredDistanceV( aBase.GetPoint( 0 ), aPt );
        return;
    }

    for( size_t i = 0; i < aBase.GetSegmentCount(); i++ )
    {
        const SEG s = aBase.GetSegment( i );
        if( s.A == aPt || s.B == aPt )
            return;
        guardSquaredDistance( s, aPt );
        if( s.SquaredDistance( aPt ) <= threshold * threshold )
            return;
    }
}

void gPointInside( const SHAPE_LINE_CHAIN_BASE& aBase, const VECTOR2I& aPt, int aAccuracy,
                   bool aUseBBoxCache )
{
    if( aUseBBoxCache && aBase.GetCachedBBox() && !aBase.GetCachedBBox()->Contains( aPt ) )
        return;
    if( !aBase.IsClosed() || aBase.GetPointCount() < 3 )
        return;
    if( gRay( aBase, aPt ) || aAccuracy <= 1 )
        return;
    gEdgeContainingPoint( aBase, aPt, aAccuracy );
}

void gCollidePoint( const SHAPE_LINE_CHAIN_BASE& aBase, const SLC* aChain, const VECTOR2I& aP,
                    int aClearance, bool aActual, bool aLocation )
{
    if( aBase.IsClosed() )
    {
        gPointInside( aBase, aP, aClearance, false );
        if( aBase.PointInside( aP, aClearance ) )
            return;
    }

    int64_t       closest = VECTOR2I::ECOORD_MAX;
    const int64_t clearanceSq = SEG::Square( aClearance );

    for( size_t i = 0; i < aBase.GetSegmentCount(); i++ )
    {
        if( aChain && aChain->IsArcSegment( i ) )
            continue;

        const SEG s = aBase.GetSegment( i );
        guardNearestPoint( s, aP );
        const int64_t distSq = subI( s.NearestPoint( aP ), aP ).SquaredEuclideanNorm();

        if( distSq < closest )
        {
            closest = distSq;
            if( closest == 0 )
                break;
            if( closest < clearanceSq && !aActual )
                break;
        }
    }

    if( closest == 0 || closest < clearanceSq )
    {
        if( aActual )
            toInt( sqrt( closest ) );
        return;
    }

    if( !aChain )
        return;

    for( const SHAPE_ARC& arc : aChain->CArcs() )
    {
        guardCollidePoint( arc, aP, aClearance, aActual, aLocation );
        int      actual = 0;
        VECTOR2I location;
        if( arc.Collide( aP, aClearance, aActual ? &actual : nullptr,
                         aLocation ? &location : nullptr ) )
            return;
    }
}

void gCollideSeg( const SHAPE_LINE_CHAIN_BASE& aBase, const SLC* aChain, const SEG& aSeg,
                  int aClearance, bool aActual, bool aLocation )
{
    if( aBase.IsClosed() )
    {
        gPointInside( aBase, aSeg.A, 0, false );
        if( aBase.PointInside( aSeg.A ) )
            return;
    }

    int64_t       closest = VECTOR2I::ECOORD_MAX;
    const int64_t clearanceSq = SEG::Square( aClearance );

    for( size_t i = 0; i < aBase.GetSegmentCount(); i++ )
    {
        if( aChain && aChain->IsArcSegment( i ) )
            continue;

        const SEG s = aBase.GetSegment( i );
        gSegSquaredDistance( s, aSeg );
        const int64_t distSq = s.SquaredDistance( aSeg );

        if( distSq < closest )
        {
            if( aLocation )
                gSegNearestPoints( s, aSeg );

            closest = distSq;
            if( closest == 0 )
                break;
            if( closest < clearanceSq && !aActual )
                break;
        }
    }

    if( closest == 0 || closest < clearanceSq )
    {
        if( aActual )
            toInt( sqrt( closest ) );
        return;
    }

    if( !aChain )
        return;

    for( const SHAPE_ARC& arc : aChain->CArcs() )
    {
        guardCollideSeg( arc, aSeg, aClearance, aActual || aLocation, aLocation );
        int      dist = 0;
        VECTOR2I pos;
        if( arc.Collide( aSeg, aClearance, aActual || aLocation ? &dist : nullptr,
                         aLocation ? &pos : nullptr )
            && !aActual )
            return;
    }
}
} }
