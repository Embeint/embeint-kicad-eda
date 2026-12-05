// SPDX-License-Identifier: GPL-3.0-or-later
// Standalone bounded by test_common_io_liveness.py, never the main oracle.
#include <io/io_utils.h>
#include <wx/log.h>
#include <wx/wfstream.h>
#include <wx/txtstrm.h>
#include <nlohmann/json.hpp>
#include <iostream>
#include <string>

int main( int argc, char** argv )
{
    if( argc != 3 ) return 2;
    wxLogNull noLog;
    const wxString path = wxString::FromUTF8( argv[2] );
    if( std::string( argv[1] ) == "loop" )
    {
        // The exact pinned body, with the same two original prefixes. The
        // empty/nonempty prefix isn't reached while ReadLine returns empty.
        bool result = IO_UTILS::fileStartsWithPrefix( path, wxString(), true );
        std::cout << result << std::endl;
        return 0;
    }
    if( std::string( argv[1] ) != "trace" ) return 2;
    wxFFileInputStream input( path );
    wxTextInputStream text( input );
    nlohmann::json trace = nlohmann::json::array();
    const bool ok = input.IsOk();
    for( int i = 0; i < 3; ++i )
    {
        const bool before = input.Eof();
        const wxString line = text.ReadLine();
        trace.push_back( { { "before_eof", before }, { "empty", line.empty() },
                          { "after_eof", input.Eof() }, { "error", input.GetLastError() } } );
    }
    std::cout << nlohmann::json( { { "open_ok", ok }, { "trace", trace } } ) << std::endl;
}
