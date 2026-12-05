// SPDX-License-Identifier: GPL-3.0-or-later
// include.tool.application.ui.p005: explicit adapter-local out-of-line call
// boundaries. These renamed dependencies are defined in another TU as in the
// pinned source, with IPO disabled. No owned inline header body is changed.
#include "shims/tool_framework_names.h"
#include <wx/window.h>
#include <tool/tools_holder.h>
namespace tool_p005
{
void PushBoundary( const TOOL_EVENT& );
void PopBoundary( const TOOL_EVENT& );
} // namespace tool_p005
void TOOLS_HOLDER::PushTool( const TOOL_EVENT& event )
{
    tool_p005::PushBoundary( event );
}
void TOOLS_HOLDER::PopTool( const TOOL_EVENT& event )
{
    tool_p005::PopBoundary( event );
}
