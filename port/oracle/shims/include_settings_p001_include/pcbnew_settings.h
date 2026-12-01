// SPDX-License-Identifier: GPL-3.0-or-later
// Stand-in for pcbnew/pcbnew_settings.h (unit pcbnew.application.ui.p066), found only by the
// include/settings adapter (shims/include_settings_p001.cpp), whose pinned cvpcb_settings.h
// includes it. The genuine header's include closure (pcb_display_options.h,
// project/board_project_settings.h) needs glm and common/io/idf, which the oracle build does not
// provide. cvpcb_settings.h needs two things from it: MAGNETIC_SETTINGS (the genuine pinned
// settings/snap_settings.h, included here) and its base class PCB_VIEWERS_SETTINGS_BASE.
//
// The base class is a stand-in for that unit's inline constructor and destructor: the
// constructor forwards to the adapter's APP_SETTINGS_BASE stand-in, and the destructor records
// that it ran, so a CVPCB_SETTINGS "destroy" reports the first body this unit does not own
// (Rust defers there too). The adapter renames the class (ORACLE_SETTINGS_P001_*); no genuine
// KiCad symbol is defined.
#pragma once

#include <settings/app_settings.h>
#include <settings/snap_settings.h>

#include <string>

/// Records a stand-in destructor reached (defined in shims/include_settings_p001.cpp).
void OracleSettingsP001Destroyed( const char* aDestructor );

class PCB_VIEWERS_SETTINGS_BASE : public APP_SETTINGS_BASE
{
public:
    PCB_VIEWERS_SETTINGS_BASE( const std::string& aFilename, int aSchemaVersion ) :
            APP_SETTINGS_BASE( aFilename, aSchemaVersion )
    {
    }

    virtual ~PCB_VIEWERS_SETTINGS_BASE()
    {
        OracleSettingsP001Destroyed( "PCB_VIEWERS_SETTINGS_BASE::~PCB_VIEWERS_SETTINGS_BASE" );
    }
};
