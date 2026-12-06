// SPDX-License-Identifier: GPL-3.0-or-later
// Plain preflight interface. It produces no numerical reply; every reply uses genuine DIRECTION_45.
#pragma once
#include <math/vector2d.h>
namespace direction45_guard
{
// Run only in the adapter's isolated preflight child. Signed arithmetic in the unchanged
// owned source is UBSan-instrumented; dependent arc/chain arithmetic has explicit guards.
void Evaluate( int aDirection, const VECTOR2I& aP0, const VECTOR2I& aP1,
               bool aStartDiagonal, int aMode );
}
