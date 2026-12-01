// SPDX-License-Identifier: GPL-3.0-or-later
// The common-gal-reference archive's fail-closed Pgm() (common/pgm_base.cpp, unit
// common.generated.ui.p002, not ported and not part of the oracle).
//
// The genuine pinned common/gal/cursors.cpp of the archive calls Pgm().GetCommonSettings() in
// CURSOR_STORE::GetCursor, after constructing its static store. Pgm() is that call's deferral
// boundary: it throws COMMON_GAL_PGM_DEFERRED, which the common/gal adapter reports as the
// deferral the Rust port returns for the same call, instead of fabricating a PGM_BASE.
// GetCommonSettings is virtual, so only Pgm() is referenced.
#include "common_gal_pgm_deferred.h"

class PGM_BASE;

PGM_BASE& Pgm()
{
    throw COMMON_GAL_PGM_DEFERRED{};
}
