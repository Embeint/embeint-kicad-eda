// SPDX-License-Identifier: GPL-3.0-or-later
// The genuine pinned common/executable_names.cpp and common/locale_io.cpp in their Windows
// configurations, compiled on the Linux reference host. Every header either source includes is
// included first, so the sources' own #include lines are no-ops and the configuration macros
// below reach nothing but the pinned bodies:
//
// - executable_names.cpp with __WINDOWS__ defined (the wxMSW macro its #ifdef tests), in
//   namespace windows_exe: its const wxString globals have internal linkage there;
// - locale_io.cpp with _WIN32 defined, so USE_WXLOCALE is 1, in namespace windows_locale. The
//   class LOCALE_IO is renamed to that namespace's own copy of its pinned declaration, and
//   wxLocale to the recording ORACLE_WX_LOCALE: the wxWidgets locale is the host's reply, and
//   the only thing the source does with it is new and delete. The three "C" arguments are still
//   converted by the genuine wxString( const char* ) constructor.
#include "common_p001_access.h"

#include <executable_names.h>
#include <locale_io.h>
#include <wx/intl.h>
#include <wx/string.h>
#include <clocale>
#include <memory>
#include <mutex>

#if defined( _WIN32 ) || defined( __WINDOWS__ )
#error "the Windows configurations are compiled on the Linux reference host"
#endif

namespace oracle::common_p001::windows_exe
{
#define __WINDOWS__ 1
#include <common/executable_names.cpp>
#undef __WINDOWS__
} // namespace oracle::common_p001::windows_exe


namespace oracle::common_p001::windows_locale
{
// The pinned include/locale_io.h declaration of LOCALE_IO (without KICOMMON_API).
class ORACLE_LOCALE_IO_WIN32
{
public:
    ORACLE_LOCALE_IO_WIN32();
    ~ORACLE_LOCALE_IO_WIN32();

    ORACLE_LOCALE_IO_WIN32( const ORACLE_LOCALE_IO_WIN32& ) = delete;
    ORACLE_LOCALE_IO_WIN32& operator=( const ORACLE_LOCALE_IO_WIN32& ) = delete;
};

#define LOCALE_IO ORACLE_LOCALE_IO_WIN32
#define wxLocale ORACLE_WX_LOCALE
#define _WIN32 1
#include <common/locale_io.cpp>
#undef _WIN32
#undef wxLocale
#undef LOCALE_IO

static_assert( USE_WXLOCALE == 1, "the Windows configuration uses wxLocale" );
} // namespace oracle::common_p001::windows_locale


namespace oracle::common_p001::windows_config
{
static std::vector<std::unique_ptr<windows_locale::ORACLE_LOCALE_IO_WIN32>> g_live;


LOCALE_IO_STATE GetState()
{
    return { windows_locale::locale_count, windows_locale::locale_user_locale,
             windows_locale::locale_wxLocale };
}


void SetState( const LOCALE_IO_STATE& aState )
{
    windows_locale::locale_count = aState.count;
    windows_locale::locale_user_locale = aState.userLocale;
    windows_locale::locale_wxLocale = aState.wxLocale;
}


void Construct()
{
    g_live.reserve( g_live.size() + 1 );
    g_live.push_back( std::make_unique<windows_locale::ORACLE_LOCALE_IO_WIN32>() );
}


void Destruct()
{
    g_live.pop_back();
}


size_t Live()
{
    return g_live.size();
}


std::vector<std::pair<const char*, const wxString*>> ExecutableNames()
{
    return { { "CVPCB_EXE", &windows_exe::CVPCB_EXE },
             { "PCBNEW_EXE", &windows_exe::PCBNEW_EXE },
             { "EESCHEMA_EXE", &windows_exe::EESCHEMA_EXE },
             { "GERBVIEW_EXE", &windows_exe::GERBVIEW_EXE },
             { "PCB_CALCULATOR_EXE", &windows_exe::PCB_CALCULATOR_EXE },
             { "PL_EDITOR_EXE", &windows_exe::PL_EDITOR_EXE } };
}
} // namespace oracle::common_p001::windows_config
