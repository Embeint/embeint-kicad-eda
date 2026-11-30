// SPDX-License-Identifier: GPL-3.0-or-later
// The second ki::any module of unit include.application.pure.p003 (see
// include_pure_p003_any_module.h): the unchanged pinned ki_any.h, compiled with hidden
// visibility and localised after compilation, so the any objects made here carry this
// object's own Manager<T>::m_manage_fn while the adapter's any_cast<T> compares against its
// own. The adapter observes both the hash_code acceptance and the distinct managers, and, with
// the module's own anonymous-namespace Probe, a hash_code acceptance of a distinct type.
#include "include_pure_p003_any_module.h"

#include <cstddef>
#include <utility>
#include <vector>


namespace
{
/// The module's Probe: internal linkage, so a distinct type from the adapter's
/// anonymous-namespace Probe although both are N12_GLOBAL__N_15ProbeE.
struct Probe
{
    int value;
};
} // namespace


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


void IncludePureP003ModuleProbe( ki::any* aOut, int aValue )
{
    *aOut = ki::any( std::in_place_type<Probe>, Probe{ aValue } );
}
