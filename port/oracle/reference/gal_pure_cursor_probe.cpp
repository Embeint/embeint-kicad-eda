// SPDX-License-Identifier: GPL-3.0-or-later
// Default-argument probe for unit include.gal.application.pure.p001: the pinned
// include/gal/cursors.h compiled unchanged with the class CURSOR_STORE renamed to
// GAL_PURE_PROBE_CURSOR_STORE, so that this translation unit can define a recording
// GetCursor without defining any genuine CURSOR_STORE symbol (the genuine members are
// common/gal/cursors.cpp of the common-gal-reference archive, unit
// common.gal.application.ui.p001, linked when the wxgtk ui adapter is built; the renamed class
// shares none of their symbols). Calling GetCursor( aCursor ) on the renamed
// class then observes the header's default aHiDPI exactly as a caller of the genuine class
// receives it. KICURSOR and WX_CURSOR_TYPE are the header's own declarations.
#define CURSOR_STORE GAL_PURE_PROBE_CURSOR_STORE
#include "gal_pure_cursor_probe.h"
#undef CURSOR_STORE

namespace
{
GAL_PURE_CURSOR_CALL g_lastCall;
} // namespace


const WX_CURSOR_TYPE GAL_PURE_PROBE_CURSOR_STORE::GetCursor( KICURSOR aCursorType, bool aHiDPI )
{
    g_lastCall.cursor = static_cast<int>( aCursorType );
    g_lastCall.hidpi = aHiDPI;
    ++g_lastCall.calls;
    return wxNullCursor;
}


GAL_PURE_CURSOR_CALL GalPureProbeGetCursorDefault( KICURSOR aCursor )
{
    g_lastCall = GAL_PURE_CURSOR_CALL();
    (void) GAL_PURE_PROBE_CURSOR_STORE::GetCursor( aCursor );
    return g_lastCall;
}
