// SPDX-License-Identifier: GPL-3.0-or-later
// The --wrap fake layer of shims/kiplatform_unix_ui_p001.cpp, shared with the adapter of unit
// libs.kiplatform.os.common.application.ui.p001 (shims/kiplatform_os_common_ui_p001.cpp). The
// pinned os/common/io.cpp is compiled into the same kiplatform-unix-ui-reference archive as the
// os/unix bodies and reaches the operating system through the same wrapped functions, so both
// units' cases are armed and scripted by this one layer.
#pragma once

#include "registry.h"

#include <wx/string.h>

#include <cstddef>
#include <cstdint>
#include <functional>
#include <initializer_list>
#include <string>

namespace oracle
{
namespace kiplatform_unix_ui
{
// Reads the host script aHost (as the unix adapter's own cases do), then runs aBody in a
// forked child with the fakes armed, the scripted converters, log target and assertion handler
// installed, and errno zero. The reply is aBody's object with the recorded "calls" added; a
// refusal raised by a fake, or by aBody, is the request's invalid_input. Each case therefore
// starts from the parent's translation-unit state (os/common/io.cpp's s_counter is zero there).
JSON RunArmed( const JSON& aHost, const std::function<JSON()>& aBody );

// The label of a handle a fake returned ("FILE#3"), "unknown", or null for a null pointer.
JSON HandleName( const void* aPointer );

// The adapter's request decoding, with its bounds, refusals (invalid_input) and messages, which
// the Rust shims share (rust/kicad-kiplatform-unix-shim/src/json.rs).
void        CheckKeys( const JSON& aInput, std::initializer_list<const char*> aFields,
                       const char* aWhere );
const JSON& Member( const JSON& aInput, const char* aName );
bool        ReadBool( const JSON& aValue, const std::string& aName );
int64_t     ReadInteger( const JSON& aValue, const std::string& aName, int64_t aMin,
                         int64_t aMax );
std::string ReadText( const JSON& aValue, const std::string& aName );
std::string ReadHex( const JSON& aValue, const std::string& aName );
wxString    ReadUnits( const JSON& aValue, const std::string& aName );
[[noreturn]] void Refuse( const std::string& aMessage );
JSON        UnitsOf( const wxString& aText );
std::string HexOf( const void* aData, size_t aSize );
} // namespace kiplatform_unix_ui
} // namespace oracle
