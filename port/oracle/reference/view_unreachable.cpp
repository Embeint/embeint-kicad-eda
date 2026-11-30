// SPDX-License-Identifier: GPL-3.0-or-later
// The pinned common/view/view_item.cpp, view_group.cpp and view_overlay.cpp are compiled for the
// genuine VIEW_ITEM, VIEW_GROUP and VIEW_OVERLAY vtables, constructors and members. They refer
// to five VIEW members that live in common/view/view.cpp with the whole VIEW (unit
// common.view.application.ui.p001, not part of this oracle): ~VIEW_ITEM calls VIEW::OnDestroy,
// and VIEW_GROUP::ViewDraw calls the other four. The view header adapter never destroys an
// item and never draws (ViewDraw dereferences its VIEW), so these definitions only satisfy the
// link: do not fabricate the VIEW's state; fail closed if any compared operation reaches one.
#include <view/view.h>
#include <cstdio>
#include <cstdlib>
#include <vector>

namespace
{
[[noreturn]] void unreachable( const char* aName )
{
    std::fprintf( stderr, "unexpected %s in the view header oracle\n", aName );
    std::abort();
}
} // namespace


void KIGFX::VIEW::OnDestroy( VIEW_ITEM* aItem )
{
    unreachable( "VIEW::OnDestroy" );
}


bool KIGFX::VIEW::IsHiddenOnOverlay( const VIEW_ITEM* aItem ) const
{
    unreachable( "VIEW::IsHiddenOnOverlay" );
}


bool KIGFX::VIEW::IsShownAtScale( double aLod ) const
{
    unreachable( "VIEW::IsShownAtScale" );
}


void KIGFX::VIEW::noteLodRead( int aLayer ) const
{
    unreachable( "VIEW::noteLodRead" );
}


void KIGFX::VIEW::SortLayers( std::vector<int>& aLayers ) const
{
    unreachable( "VIEW::SortLayers" );
}
