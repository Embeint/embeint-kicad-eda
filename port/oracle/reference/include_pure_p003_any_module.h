// SPDX-License-Identifier: GPL-3.0-or-later
// The second ki::any module of unit include.application.pure.p003 (a harness construct, not
// KiCad code): include_pure_p003_any_module.cpp compiles the unchanged pinned ki_any.h with
// hidden visibility, and the build localises every hidden symbol of its object (see
// port/oracle/CMakeLists.txt), so its any::Manager_Internal<T>::m_manage_fn and
// Manager_External<T>::m_manage_fn are instantiations distinct from the adapter's, as in a
// shared library built with -fvisibility=hidden -Bsymbolic. Only these functions are exported
// (see port/oracle/CMakeLists.txt for the standard-library RTTI that also stays global).
#pragma once

#include <ki_any.h>

#define INCLUDE_PURE_P003_MODULE_API extern "C" __attribute__( ( visibility( "default" ) ) )

/// *aOut = ki::any( std::in_place_type<int>, aValue ), with the module's manager.
INCLUDE_PURE_P003_MODULE_API void IncludePureP003ModuleInt( ki::any* aOut, int aValue );

/// *aOut = ki::any( std::in_place_type<double>, aValue ), with the module's manager.
INCLUDE_PURE_P003_MODULE_API void IncludePureP003ModuleDouble( ki::any* aOut, double aValue );

/// *aOut = ki::any( std::in_place_type<std::vector<int>>, aCount, aValue ), with the module's
/// manager.
INCLUDE_PURE_P003_MODULE_API void IncludePureP003ModuleVector( ki::any* aOut, unsigned long aCount,
                                                               int aValue );

/// *aOut = ki::any( std::in_place_type<Probe>, Probe{ aValue } ), with the module's manager,
/// where Probe is the module's own anonymous-namespace struct Probe { int value; }: a distinct
/// type from any other translation unit's anonymous-namespace Probe, with the same mangled name
/// (N12_GLOBAL__N_15ProbeE) and so the same type_info::hash_code.
INCLUDE_PURE_P003_MODULE_API void IncludePureP003ModuleProbe( ki::any* aOut, int aValue );
