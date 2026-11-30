// SPDX-License-Identifier: GPL-3.0-or-later
// The second ki::any module of unit include.application.pure.p003 (see
// include_pure_p003_any_module.h): the unchanged pinned ki_any.h, compiled with hidden
// visibility and localised after compilation, so the any objects made here carry this
// object's own Manager<T>::m_manage_fn while the adapter's any_cast<T> compares against its
// own. The adapter observes both the hash_code acceptance and the distinct managers.
#include "include_pure_p003_any_module.h"

#include <cstddef>
#include <utility>
#include <vector>


void IncludePureP003ModuleInt( ki::any* aOut, int aValue )
{
    *aOut = ki::any( std::in_place_type<int>, aValue );
}


void IncludePureP003ModuleDouble( ki::any* aOut, double aValue )
{
    *aOut = ki::any( std::in_place_type<double>, aValue );
}


void IncludePureP003ModuleVector( ki::any* aOut, unsigned long aCount, int aValue )
{
    *aOut = ki::any( std::in_place_type<std::vector<int>>, static_cast<std::size_t>( aCount ),
                     aValue );
}
