// SPDX-License-Identifier: GPL-3.0-or-later
// The include-ui-p010-reference archive's fail-closed definitions of PRINTOUT_SETTINGS::Save and
// PRINTOUT_SETTINGS::Load (unit common.application.ui.p030).
//
// PRINTOUT_SETTINGS's key function is Save, so its vtable and typeinfo are emitted with the
// pinned common/printout.cpp, which includes pcbnew's pcbplot.h and is not part of the oracle.
// Defining both virtual members here emits the vtable the inline constructor of include/printout.h
// installs, so the include.application.ui.p010 adapter constructs genuine objects. No request
// calls either member: each aborts with its name instead of fabricating printout.cpp's
// behaviour (copying three members to or from APP_SETTINGS_BASE::m_Printing).
#include <printout.h>

#include <cstdio>
#include <cstdlib>


void PRINTOUT_SETTINGS::Save( APP_SETTINGS_BASE* )
{
    std::fputs( "PRINTOUT_SETTINGS::Save is not part of the oracle\n", stderr );
    std::abort();
}


void PRINTOUT_SETTINGS::Load( APP_SETTINGS_BASE* )
{
    std::fputs( "PRINTOUT_SETTINGS::Load is not part of the oracle\n", stderr );
    std::abort();
}
