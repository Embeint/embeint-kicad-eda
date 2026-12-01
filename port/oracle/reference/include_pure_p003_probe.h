// SPDX-License-Identifier: GPL-3.0-or-later
// The probes of unit include.application.pure.p003 (shims/include_pure_p003.cpp):
//
// - include_pure_p003_defaults.cpp compiles the pinned gr_basic.h and hotkeys_basic.h with the
//   functions whose declarations carry default arguments renamed, and defines recording bodies
//   for the renamed functions only (no genuine gr_basic.cpp or hotkeys_basic.cpp symbol is
//   defined or linked), so a call that omits arguments reports the defaults the header supplies.
// - include_pure_p003_char_traits.cpp compiles the pinned import_export.h with COMPILING_DLL
//   defined, and the pinned json_common.h with its libc++ >= 19.1.2 branch selected (the
//   std::char_traits<wxUniChar> specialisation), and drives the specialisation's members.
#pragma once

#include <nlohmann/json.hpp>

/// Run the "defaults" calls: each omits the trailing arguments the request names.
nlohmann::json IncludePureP003Defaults( const nlohmann::json& aInput );

/// The import_export.h macro expansions with COMPILING_DLL defined.
nlohmann::json IncludePureP003DllMacros();

/// Run the "char_traits" steps on std::char_traits<wxUniChar>.
nlohmann::json IncludePureP003CharTraits( const nlohmann::json& aInput );
