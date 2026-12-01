// SPDX-License-Identifier: GPL-3.0-or-later
// The library-manager-reference archive's fail-closed definitions of Pgm() (common/pgm_base.cpp
// and each program's single_top.cpp), SETTINGS_MANAGER::Prj() (common/settings/settings_manager.cpp)
// and ExpandEnvVarSubstitutions (common/common.cpp).
//
// The pinned common/libraries/library_manager.cpp emits LIBRARY_MANAGER_ADAPTER's vtable with its
// destructor, and the out-of-line virtual members that vtable names (ProjectChanged, IsWritable,
// LibraryError) reach LIBRARY_MANAGER::Project() and URI expansion, which call these three. None
// of their sources is part of the oracle, and no request of the include.libraries.application.ui.p001
// adapter calls a member that reaches them (it constructs managers and adapters, destroys them and
// calls only header inline bodies). Each aborts with its name instead of fabricating a program,
// a project or an expansion.
//
// When the oracle also builds the common/gal cursor path (the wxgtk application ui adapter is
// present), common-gal-reference already defines the one Pgm(): common_gal_pgm_deferred.cpp's,
// which throws COMMON_GAL_PGM_DEFERRED. CMake then defines ORACLE_COMMON_GAL_PGM for this file and
// its own Pgm() is omitted, so the program has a single definition; it stays fail-closed for these
// unreachable paths either way (an uncaught deferral marker is a harness failure, never a reply).
#include <common.h>
#include <pgm_base.h>
#include <settings/settings_manager.h>

#include <cstdio>
#include <cstdlib>


#ifndef ORACLE_COMMON_GAL_PGM
PGM_BASE& Pgm()
{
    std::fputs( "Pgm() is not part of the oracle\n", stderr );
    std::abort();
}
#endif


PROJECT& SETTINGS_MANAGER::Prj() const
{
    std::fputs( "SETTINGS_MANAGER::Prj is not part of the oracle\n", stderr );
    std::abort();
}


const wxString ExpandEnvVarSubstitutions( const wxString&, const PROJECT*, bool )
{
    std::fputs( "ExpandEnvVarSubstitutions is not part of the oracle\n", stderr );
    std::abort();
}
