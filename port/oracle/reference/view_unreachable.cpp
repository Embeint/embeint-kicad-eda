// SPDX-License-Identifier: GPL-3.0-or-later
// The view-reference archive's fail-closed definitions for callees outside its pinned sources.
//
// It used to define the five VIEW members that view_item.cpp and view_group.cpp refer to
// (OnDestroy, IsHiddenOnOverlay, IsShownAtScale, SortLayers, noteLodRead) to abort, because the
// whole VIEW (common/view/view.cpp) was not part of the oracle. The include/view view.h adapter
// (unit include.view.application.ui.p001) compiles the pinned, unchanged view.cpp and
// view_controls.cpp into the archive, so those members are genuine now, and view.cpp's remaining
// link references resolve to genuine code (its GAL and PAINTER calls are virtual; its wxLogTrace
// masks come from the pinned common/trace_helpers.cpp). Nothing is left to fail closed: a later
// source whose callee is not part of the oracle defines it here, aborting with its name, and
// never fabricates the callee's behaviour.
#include <view/view.h>
