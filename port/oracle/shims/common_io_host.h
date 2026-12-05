// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <nlohmann/json.hpp>
// Armed only around an owned helper call. Link wrappers forward every call to
// the real distribution wx service; no reference result is computed here.
namespace common_io_host
{
void Begin( bool aQuiet );
nlohmann::json End();
}
