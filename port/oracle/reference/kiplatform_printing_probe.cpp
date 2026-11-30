// SPDX-License-Identifier: GPL-3.0-or-later
// Probe for libs.kiplatform.include.application.ui.p001.
//
// The unchanged pinned libs/kiplatform/include/printing.h is compiled here with namespace
// KIPLATFORM renamed, so this translation unit can supply a PrintPDF body without defining a
// genuine KIPLATFORM symbol (the genuine body, os/unix/printing.cpp, is not linked). The header
// text, its default argument and its inline PrintResultToString are exactly the pinned bytes;
// only the namespace name differs, and `_()` (wxGetTranslation in the genuine header) calls a
// recording translator, so the message id each result selects and the use of the translation
// are observed. The genuine header, with the genuine wxGetTranslation, is compiled in
// shims/kiplatform_printing_p001.cpp.
#include <wx/string.h>
#include <wx/translation.h>

#include <string>
#include <vector>

namespace
{
const wxString& ProbeTranslate( const char* aMsgid );
} // namespace

// wx/translation.h is included above, so the header's own include of it is a no-op and keeps
// this definition of `_`.
#undef _
#define _( s ) ProbeTranslate( s )
#define KIPLATFORM KIPLATFORM_PRINTING_P001_PROBE
#include <printing.h>
#undef KIPLATFORM
#undef _

#include "kiplatform_printing_probe.h"

#include <stdexcept>

namespace PROBE = KIPLATFORM_PRINTING_P001_PROBE;
using kiplatform_printing_probe::PRINT_CALL;
using kiplatform_printing_probe::TRANSLATED;

namespace
{
// The single call in progress. The oracle answers one request at a time.
std::vector<std::string> g_msgids;
wxString                 g_translation;
PRINT_CALL               g_print;


const wxString& ProbeTranslate( const char* aMsgid )
{
    g_msgids.emplace_back( aMsgid );
    return g_translation;
}


std::wstring Units( const wxString& aText )
{
    return std::wstring( aText.wc_str(), aText.length() );
}
} // namespace


PROBE::PRINTING::PRINT_RESULT PROBE::PRINTING::PrintPDF( const std::string& aFile,
                                                         int                aCurrentPage )
{
    g_print.calls++;
    g_print.file = aFile;
    g_print.currentPage = aCurrentPage;
    return static_cast<PRINT_RESULT>( g_print.returned );
}


TRANSLATED kiplatform_printing_probe::CallPrintResultToString( int                 aResult,
                                                               const std::wstring& aTranslation )
{
    g_msgids.clear();
    g_translation = wxString( aTranslation.data(), aTranslation.size() );

    if( Units( g_translation ) != aTranslation )
        throw std::logic_error( "wxString did not retain every unit" );

    const wxString value =
            PROBE::PRINTING::PrintResultToString( static_cast<PROBE::PRINTING::PRINT_RESULT>( aResult ) );

    TRANSLATED result;
    result.msgids = g_msgids;
    result.value = Units( value );
    return result;
}


PRINT_CALL kiplatform_printing_probe::CallPrintPDF( const std::string& aFile, bool aExplicit,
                                                    int aCurrentPage, int aReturned )
{
    g_print = PRINT_CALL();
    g_print.returned = aReturned;

    const PROBE::PRINTING::PRINT_RESULT result =
            aExplicit ? PROBE::PRINTING::PrintPDF( aFile, aCurrentPage )
                      : PROBE::PRINTING::PrintPDF( aFile );

    PRINT_CALL call = g_print;
    call.returned = static_cast<int>( result );
    return call;
}
