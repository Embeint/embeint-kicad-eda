// SPDX-License-Identifier: GPL-3.0-or-later
// The genuine pinned common/locale_io.cpp in the reference build's own configuration (Linux:
// _WIN32 undefined, USE_WXLOCALE 0), included unchanged so its file-statics can be read and
// replaced per request. Its setlocale calls reach the adapter's script through the oracle's
// -Wl,--wrap=setlocale.
#include "common_p001_access.h"

#if defined( _WIN32 )
#error "the reference configuration of locale_io.cpp is the Linux one"
#endif

#include <common/locale_io.cpp>

#include <memory>

namespace oracle::common_p001::unix_config
{
static std::vector<std::unique_ptr<LOCALE_IO>> g_live;


LOCALE_IO_STATE GetState()
{
    return { locale_count, locale_user_locale, nullptr };
}


void SetState( const LOCALE_IO_STATE& aState )
{
    locale_count = aState.count;
    locale_user_locale = aState.userLocale;
}


void Construct()
{
    // Reserve first so that storing the new object cannot throw after its constructor ran.
    g_live.reserve( g_live.size() + 1 );
    g_live.push_back( std::make_unique<LOCALE_IO>() );
}


void Destruct()
{
    g_live.pop_back();
}


size_t Live()
{
    return g_live.size();
}
} // namespace oracle::common_p001::unix_config
