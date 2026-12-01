// SPDX-License-Identifier: GPL-3.0-or-later
// Probes of unit include.application.pure.p005.
//
// Default arguments: notifications_manager.h, paths.h and project_pcb.h are compiled unchanged
// with their class names renamed (NOTIFICATIONS_MANAGER, PATHS and PROJECT_PCB), so this file
// defines recording bodies of the renamed classes only, never a genuine symbol of
// common/notifications_manager.cpp, common/paths.cpp or pcbnew/project_pcb.cpp (none is
// linked). Calling a renamed member with its trailing arguments omitted shows the value the
// header's default argument supplies.
//
// PCB_DISPLAY_OPTIONS: pcb_display_options.h includes project/board_project_settings.h, which
// needs glm and common/io/idf headers outside the reference environment. Its include guard is
// defined here so the genuine header body is skipped, and the three enumerations
// PCB_DISPLAY_OPTIONS uses (HIGH_CONTRAST_MODE, ZONE_DISPLAY_MODE, NET_COLOR_MODE) come from
// include_pure_p005_board_enums.h, which CMake writes at configure time with the exact bytes of
// those three definitions extracted from the pinned header. pcb_display_options.h itself is
// compiled unchanged.
#include "include_pure_p005_probe.h"

#include <bit>
#include <cstdint>
#include <string>

#define NOTIFICATIONS_MANAGER INCLUDE_PURE_P005_NOTIFICATIONS_MANAGER
#define PATHS INCLUDE_PURE_P005_PATHS
#define PROJECT_PCB INCLUDE_PURE_P005_PROJECT_PCB
#include <notifications_manager.h>
#include <paths.h>
#include <project_pcb.h>
#undef NOTIFICATIONS_MANAGER
#undef PATHS
#undef PROJECT_PCB

#define KICAD_BOARD_PROJECT_SETTINGS_H
#include "include_pure_p005_board_enums.h"
#include <pcb_display_options.h>

namespace
{
using nlohmann::json;

/// The arguments the last recording body received.
json g_recorded;


json Units( const wxString& aText )
{
    json units = json::array();

    for( wchar_t unit : aText.ToStdWstring() )
        units.push_back( static_cast<std::int32_t>( unit ) );

    return units;
}


std::string Hex( double aValue )
{
    static const char digits[] = "0123456789abcdef";
    std::uint64_t     bits = std::bit_cast<std::uint64_t>( aValue );
    std::string       text( 16, '0' );

    for( int i = 15; i >= 0; --i, bits >>= 4 )
        text[i] = digits[bits & 0xF];

    return text;
}
} // namespace


INCLUDE_PURE_P005_NOTIFICATIONS_MANAGER::INCLUDE_PURE_P005_NOTIFICATIONS_MANAGER()
{
}


void INCLUDE_PURE_P005_NOTIFICATIONS_MANAGER::CreateOrUpdate( const wxString& aKey,
                                                              const wxString& aTitle,
                                                              const wxString& aDescription,
                                                              const wxString& aHref )
{
    g_recorded = json{ { "key", Units( aKey ) },
                       { "title", Units( aTitle ) },
                       { "description", Units( aDescription ) },
                       { "href", Units( aHref ) } };
}


wxString INCLUDE_PURE_P005_PATHS::GetStockDataPath( bool aRespectRunFromBuildDir )
{
    g_recorded = json{ { "aRespectRunFromBuildDir", aRespectRunFromBuildDir } };
    return wxString();
}


bool INCLUDE_PURE_P005_PATHS::EnsurePathExists( const wxString& aPath, bool aPathToFile )
{
    g_recorded = json{ { "aPath", Units( aPath ) }, { "aPathToFile", aPathToFile } };
    return false;
}


wxString INCLUDE_PURE_P005_PATHS::CalculateUserSettingsPath( bool aIncludeVer, bool aUseEnv )
{
    g_recorded = json{ { "aIncludeVer", aIncludeVer }, { "aUseEnv", aUseEnv } };
    return wxString();
}


S3D_CACHE* INCLUDE_PURE_P005_PROJECT_PCB::Get3DCacheManager( PROJECT* aProject, bool updateProjDir )
{
    g_recorded = json{ { "aProject", aProject ? json( "non-null" ) : json() },
                       { "updateProjDir", updateProjDir } };
    return nullptr;
}


namespace include_pure_p005
{
json CreateOrUpdateDefault( const wxString& aKey, const wxString& aTitle,
                            const wxString& aDescription )
{
    INCLUDE_PURE_P005_NOTIFICATIONS_MANAGER manager;
    manager.CreateOrUpdate( aKey, aTitle, aDescription );
    return g_recorded;
}


json GetStockDataPathDefault()
{
    INCLUDE_PURE_P005_PATHS::GetStockDataPath();
    return g_recorded;
}


json EnsurePathExistsDefault( const wxString& aPath )
{
    INCLUDE_PURE_P005_PATHS::EnsurePathExists( aPath );
    return g_recorded;
}


json CalculateUserSettingsPathDefault()
{
    INCLUDE_PURE_P005_PATHS::CalculateUserSettingsPath();
    return g_recorded;
}


json CalculateUserSettingsPathDefaultUseEnv( bool aIncludeVer )
{
    INCLUDE_PURE_P005_PATHS::CalculateUserSettingsPath( aIncludeVer );
    return g_recorded;
}


json Get3DCacheManagerDefault()
{
    INCLUDE_PURE_P005_PROJECT_PCB::Get3DCacheManager( nullptr );
    return g_recorded;
}


json DisplayOptionsDefaults()
{
    const PCB_DISPLAY_OPTIONS options;

    return json{ { "m_ZoneDisplayMode", static_cast<int>( options.m_ZoneDisplayMode ) },
                 { "m_ContrastModeDisplay", static_cast<int>( options.m_ContrastModeDisplay ) },
                 { "m_NetColorMode", static_cast<int>( options.m_NetColorMode ) },
                 { "m_TrackOpacity", Hex( options.m_TrackOpacity ) },
                 { "m_ViaOpacity", Hex( options.m_ViaOpacity ) },
                 { "m_PadOpacity", Hex( options.m_PadOpacity ) },
                 { "m_ZoneOpacity", Hex( options.m_ZoneOpacity ) },
                 { "m_ImageOpacity", Hex( options.m_ImageOpacity ) },
                 { "m_FilledShapeOpacity", Hex( options.m_FilledShapeOpacity ) },
                 { "m_OutsideGroupOpacity", Hex( options.m_OutsideGroupOpacity ) },
                 { "m_FlipBoardView", options.m_FlipBoardView } };
}


json DisplayOptionEnums()
{
    auto pair = []( const char* aName, auto aValue )
    {
        return json::array( { aName, static_cast<int>( aValue ) } );
    };

    return json{
        { "HIGH_CONTRAST_MODE",
          json::array( { pair( "NORMAL", HIGH_CONTRAST_MODE::NORMAL ),
                         pair( "DIMMED", HIGH_CONTRAST_MODE::DIMMED ),
                         pair( "HIDDEN", HIGH_CONTRAST_MODE::HIDDEN ) } ) },
        { "ZONE_DISPLAY_MODE",
          json::array( { pair( "SHOW_FILLED", ZONE_DISPLAY_MODE::SHOW_FILLED ),
                         pair( "SHOW_ZONE_OUTLINE", ZONE_DISPLAY_MODE::SHOW_ZONE_OUTLINE ),
                         pair( "SHOW_FRACTURE_BORDERS", ZONE_DISPLAY_MODE::SHOW_FRACTURE_BORDERS ),
                         pair( "SHOW_TRIANGULATION", ZONE_DISPLAY_MODE::SHOW_TRIANGULATION ) } ) },
        { "NET_COLOR_MODE",
          json::array( { pair( "OFF", NET_COLOR_MODE::OFF ),
                         pair( "RATSNEST", NET_COLOR_MODE::RATSNEST ),
                         pair( "ALL", NET_COLOR_MODE::ALL ) } ) }
    };
}
} // namespace include_pure_p005
