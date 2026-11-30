// SPDX-License-Identifier: GPL-3.0-or-later
// The include/gal/cursors.h default-argument probe of unit include.gal.application.pure.p001
// (see gal_pure_cursor_probe.cpp).
#pragma once

#include <gal/cursors.h>

/// What the probe's recording CURSOR_STORE::GetCursor received.
struct GAL_PURE_CURSOR_CALL
{
    int  cursor = 0;
    bool hidpi = false;
    int  calls = 0;
};

/// Call GetCursor( aCursor ), with the header's default aHiDPI, on the renamed probe class.
GAL_PURE_CURSOR_CALL GalPureProbeGetCursorDefault( KICURSOR aCursor );
