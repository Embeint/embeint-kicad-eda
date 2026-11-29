// SPDX-License-Identifier: GPL-3.0-or-later
// Access to the genuine pinned common/locale_io.cpp and common/executable_names.cpp of unit
// common.application.pure.p001, as compiled in their two preprocessor configurations:
//
// - common_p001_locale_io.cpp includes the unchanged locale_io.cpp as the reference build
//   compiles it on Linux (_WIN32 undefined, so USE_WXLOCALE 0: setlocale);
// - common_p001_windows.cpp includes the unchanged locale_io.cpp with _WIN32 defined
//   (USE_WXLOCALE 1: wxLocale) and the unchanged executable_names.cpp with __WINDOWS__
//   defined, each inside its own namespace; the Linux executable_names.cpp is compiled
//   directly as its own translation unit.
//
// Each file-static of locale_io.cpp lives in the including translation unit, so the accessors
// below read and replace it there. LOCALE_IO objects are created with new and destroyed with
// delete, most recent first, so every destructor runs on a live object.
#pragma once

#include <wx/string.h>
#include <cstddef>
#include <string>
#include <utility>
#include <vector>

namespace oracle::common_p001
{
// Replaces wxLocale in the Windows configuration of locale_io.cpp. It records its construction
// arguments and its destruction in the active script (shims/common_pure_p001.cpp) unless the
// script is silent; an injected object (the request's live initial wxLocale) has id 0.
class ORACLE_WX_LOCALE
{
public:
    ORACLE_WX_LOCALE( const wxString& aName, const wxString& aShortName,
                      const wxString& aLocale, bool aLoadDefault );
    explicit ORACLE_WX_LOCALE( unsigned int aInjectedId );
    ~ORACLE_WX_LOCALE();

    ORACLE_WX_LOCALE( const ORACLE_WX_LOCALE& ) = delete;
    ORACLE_WX_LOCALE& operator=( const ORACLE_WX_LOCALE& ) = delete;

    unsigned int Id() const { return m_id; }

private:
    unsigned int m_id;
};

// Delete every recorder object still alive (leaked objects included), silently.
void DeleteAllWxLocales();

// The statics of one configuration of locale_io.cpp and its live LOCALE_IO objects.
struct LOCALE_IO_STATE
{
    unsigned int      count;
    std::string       userLocale;
    ORACLE_WX_LOCALE* wxLocale; // Windows configuration only; always null for setlocale
};

namespace unix_config
{
LOCALE_IO_STATE GetState();
void            SetState( const LOCALE_IO_STATE& aState );
void            Construct();  // new LOCALE_IO
void            Destruct();   // delete the most recent live LOCALE_IO
size_t          Live();
} // namespace unix_config

namespace windows_config
{
LOCALE_IO_STATE GetState();
void            SetState( const LOCALE_IO_STATE& aState );
void            Construct();
void            Destruct();
size_t          Live();

// The six executable_names.cpp constants with __WINDOWS__ defined, in declaration order.
std::vector<std::pair<const char*, const wxString*>> ExecutableNames();
} // namespace windows_config
} // namespace oracle::common_p001
