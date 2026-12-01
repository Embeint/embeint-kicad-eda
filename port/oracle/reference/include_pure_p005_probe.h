// SPDX-License-Identifier: GPL-3.0-or-later
// The probes of unit include.application.pure.p005 (reference/include_pure_p005_probe.cpp):
// the default arguments of notifications_manager.h, paths.h and project_pcb.h, observed on
// renamed copies of those classes with recording bodies, and PCB_DISPLAY_OPTIONS, whose header
// needs three enumerations of include/project/board_project_settings.h.
#pragma once

#include <nlohmann/json.hpp>
#include <wx/string.h>

namespace include_pure_p005
{
/// NOTIFICATIONS_MANAGER::CreateOrUpdate( aKey, aTitle, aDescription ): the recorded arguments.
nlohmann::json CreateOrUpdateDefault( const wxString& aKey, const wxString& aTitle,
                                      const wxString& aDescription );

/// PATHS::GetStockDataPath(): the recorded argument.
nlohmann::json GetStockDataPathDefault();

/// PATHS::EnsurePathExists( aPath ): the recorded arguments.
nlohmann::json EnsurePathExistsDefault( const wxString& aPath );

/// PATHS::CalculateUserSettingsPath(): the recorded arguments.
nlohmann::json CalculateUserSettingsPathDefault();

/// PATHS::CalculateUserSettingsPath( aIncludeVer ): the recorded arguments.
nlohmann::json CalculateUserSettingsPathDefaultUseEnv( bool aIncludeVer );

/// PROJECT_PCB::Get3DCacheManager( nullptr ): the recorded arguments.
nlohmann::json Get3DCacheManagerDefault();

/// A default-constructed PCB_DISPLAY_OPTIONS, member by member (doubles as bit patterns).
nlohmann::json DisplayOptionsDefaults();

/// The enumerators of HIGH_CONTRAST_MODE, ZONE_DISPLAY_MODE and NET_COLOR_MODE.
nlohmann::json DisplayOptionEnums();
} // namespace include_pure_p005
