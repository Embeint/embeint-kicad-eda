// SPDX-License-Identifier: GPL-3.0-or-later
// Interface of reference/kiplatform_printing_probe.cpp, which compiles the unchanged pinned
// libs/kiplatform/include/printing.h with namespace KIPLATFORM renamed, `_()` bound to a
// recording translator, and a recording PrintPDF body. Nothing here touches a genuine
// KIPLATFORM symbol.
#pragma once

#include <string>
#include <vector>

namespace kiplatform_printing_probe
{
// What the header's inline PrintResultToString asked `_()` for, and what it returned.
struct TRANSLATED
{
    std::vector<std::string> msgids;    // the narrow literals passed to `_()`, in order
    std::wstring             value;     // the returned wxString's units
};

// PrintResultToString( static_cast<PRINT_RESULT>( aResult ) ) with `_()` returning the
// wxString of aTranslation for any message id.
TRANSLATED CallPrintResultToString( int aResult, const std::wstring& aTranslation );

// What the PrintPDF body received, and what the call through the header returned.
struct PRINT_CALL
{
    int         calls = 0;
    std::string file;
    int         currentPage = 0;
    int         returned = 0;
};

// PrintPDF( aFile ) when !aExplicit, else PrintPDF( aFile, aCurrentPage ); the body returns
// static_cast<PRINT_RESULT>( aReturned ).
PRINT_CALL CallPrintPDF( const std::string& aFile, bool aExplicit, int aCurrentPage,
                         int aReturned );
} // namespace kiplatform_printing_probe
