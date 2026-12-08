// SPDX-License-Identifier: GPL-3.0-or-later
// Adapter only: every result comes from the unchanged pinned csv.cpp/io_utils.cpp.
#include "registry.h"
#include "common_io_host.h"
#include <io/csv.h>
#include <io/io_utils.h>
#include <wx/debug.h>
#include <wx/log.h>
#include <wx/stream.h>
#include <wx/string.h>
#include <wx/wfstream.h>
#include <wx/txtstrm.h>
#include <clocale>
#include <cstdint>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <unistd.h>
#include <vector>

namespace
{
using oracle::JSON;
constexpr size_t LIMIT = 65536;
void Keys( const JSON& v, std::initializer_list<const char*> keys )
{
    if( !v.is_object() ) throw std::invalid_argument( "expected object" );
    if( v.size() != keys.size() ) throw std::invalid_argument( "unexpected or missing field" );
    for( auto key : keys ) if( !v.contains( key ) ) throw std::invalid_argument( "unexpected or missing field" );
}
const JSON& Array( const JSON& v )
{
    if( !v.is_array() || v.size() > 2 * LIMIT ) throw std::invalid_argument( "expected bounded array" );
    return v;
}
std::string Text( const JSON& v )
{
    if( !v.is_string() ) throw std::invalid_argument( "expected string" );
    return v.get<std::string>();
}
bool Bool( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected boolean" );
    return v.get<bool>();
}
uint64_t U64( const JSON& v )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        throw std::invalid_argument( "expected unsigned integer" );
    return v.get<uint64_t>();
}
wxString Wide( const JSON& v )
{
    std::wstring out;
    for( const auto& u : Array( v ) )
    {
        if( !u.is_number_integer() || ( u.is_number_unsigned() && u.get<uint64_t>() > INT32_MAX )
            || u.get<int64_t>() < INT32_MIN || u.get<int64_t>() > INT32_MAX )
            throw std::invalid_argument( "invalid wchar" );
        out.push_back( static_cast<wchar_t>( u.get<int32_t>() ) );
    }
    return wxString( out.data(), out.size() );
}
JSON Units( const wxString& v )
{
    JSON out = JSON::array();
    for( wchar_t u : v.ToStdWstring() ) out.push_back( static_cast<int32_t>( u ) );
    return out;
}
std::vector<std::vector<wxString>> Rows( const JSON& v )
{
    std::vector<std::vector<wxString>> out;
    size_t total = 0;
    for( const auto& r : Array( v ) )
    {
        out.emplace_back();
        for( const auto& c : Array( r ) )
        {
            out.back().push_back( Wide( c ) );
            total += out.back().back().size() + 1;
            if( total > LIMIT ) throw std::invalid_argument( "too many cells or units" );
        }
    }
    return out;
}
JSON RowsOut( const std::vector<std::vector<wxString>>& rows )
{
    JSON out = JSON::array();
    for( const auto& row : rows )
    {
        JSON r = JSON::array();
        for( const auto& col : row ) r.push_back( Units( col ) );
        out.push_back( r );
    }
    return out;
}
std::string Bytes( const JSON& v )
{
    const auto hex = Text( v );
    if( hex.size() % 2 || hex.size()/2 > LIMIT || hex.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        throw std::invalid_argument( "invalid bytes" );
    std::string out;
    for( size_t i = 0; i < hex.size(); i += 2 ) out.push_back( static_cast<char>( std::stoi( hex.substr( i, 2 ), nullptr, 16 ) ) );
    return out;
}
std::string Hex( const std::string& bytes )
{
    const char* digits = "0123456789abcdef";
    std::string out;
    for( unsigned char b : bytes ) { out.push_back( digits[b >> 4] ); out.push_back( digits[b & 15] ); }
    return out;
}
struct AssertCapture
{
    static thread_local JSON* events;
    wxAssertHandler_t previous;
    JSON list = JSON::array();
    static void Handler( const wxString&, int, const wxString&, const wxString&, const wxString& )
    {
        if( events ) events->push_back( "wxOnAssert" );
    }
    AssertCapture() : previous( wxSetAssertHandler( Handler ) ) { events = &list; }
    ~AssertCapture() { events = nullptr; wxSetAssertHandler( previous ); }
};
thread_local JSON* AssertCapture::events = nullptr;

class RecordingStream : public wxOutputStream
{
public:
    uint64_t capacity;
    std::string data;
    JSON events = JSON::array();
    explicit RecordingStream( uint64_t cap ) : capacity( cap ) {}
protected:
    size_t OnSysWrite( const void* buffer, size_t size ) override
    {
        size_t count = std::min<uint64_t>( size, capacity - data.size() );
        const char* bytes = static_cast<const char*>( buffer );
        data.append( bytes, count );
        events.push_back( JSON{ { "request", Hex( std::string( bytes, size ) ) }, { "written", count } } );
        if( count < size ) m_lasterror = wxSTREAM_WRITE_ERROR;
        return count;
    }
};
struct FileFixture
{
    std::filesystem::path root;
    std::filesystem::path path;
    FileFixture( const std::string& mode, const std::string& bytes )
    {
        char name[] = "/tmp/kicad-common-io-XXXXXX";
        char* result = mkdtemp( name );
        if( !result ) throw std::runtime_error( "mkdtemp failed" );
        root = result;
        path = root / "input";
        if( mode == "file" )
        {
            std::ofstream out( path, std::ios::binary );
            out.write( bytes.data(), bytes.size() );
            if( !out ) throw std::runtime_error( "fixture write failed" );
        }
        else if( mode == "directory" ) std::filesystem::create_directory( path );
        else if( mode != "missing" ) throw std::invalid_argument( "unknown file mode" );
    }
    ~FileFixture() { std::error_code ec; std::filesystem::remove_all( root, ec ); }
};
JSON Run( const JSON& v )
{
    if( !v.is_object() || !v.contains( "op" ) ) throw std::invalid_argument( "expected op" );
    const auto op = Text( v.at( "op" ) );
    AssertCapture asserts;
    if( op == "write" )
    {
        Keys( v, { "op", "capacity", "steps" } );
        const uint64_t capacity = U64( v.at( "capacity" ) );
        RecordingStream stream( capacity );
        CSV_WRITER writer( stream );
        JSON states = JSON::array();
        for( const auto& s : Array( v.at( "steps" ) ) )
        {
            if( !s.is_object() || !s.contains( "op" ) ) throw std::invalid_argument( "expected op" );
            const auto action = Text( s.at( "op" ) );
            if( action == "delimiter" || action == "escape" )
            {
                Keys( s, { "op", "value" } );
                const auto value = Wide( s.at( "value" ) );
                if( action == "delimiter" ) writer.SetDelimiter( value ); else writer.SetEscape( value );
            }
            else if( action == "line" )
            {
                Keys( s, { "op", "cols" } );
                std::vector<wxString> cols;
                for( const auto& c : Array( s.at( "cols" ) ) ) cols.push_back( Wide( c ) );
                writer.WriteLine( cols );
            }
            else if( action == "lines" ) { Keys( s, { "op", "rows" } ); writer.WriteLines( Rows( s.at( "rows" ) ) ); }
            else if( action == "reset" ) { Keys( s, { "op" } ); stream.Reset(); }
            else throw std::invalid_argument( "unknown writer action" );
            states.push_back( JSON{ { "data", Hex( stream.data ) }, { "last", stream.LastWrite() },
                                   { "error", stream.GetLastError() }, { "ok", stream.IsOk() } } );
        }
        return JSON{ { "states", states }, { "writes", stream.events }, { "asserts", asserts.list } };
    }
    if( op == "decode" )
    {
        Keys( v, { "op", "text", "initial", "locale" } );
        auto input = Wide( v.at( "text" ) );
        auto data = Rows( v.at( "initial" ) );
        const auto locale = Text( v.at( "locale" ) );
        if( locale != "C" && locale != "C.UTF-8" ) throw std::invalid_argument( "unknown locale" );
        // Restore process state for every following request, including exceptions.
        struct LocaleGuard { ~LocaleGuard() { std::setlocale( LC_CTYPE, "C" ); } } guard;
        if( !std::setlocale( LC_CTYPE, locale.c_str() ) ) throw std::runtime_error( "locale unavailable" );
        const bool result = AutoDecodeCSV( input, data );
        return JSON{ { "value", result }, { "data", RowsOut( data ) }, { "asserts", asserts.list } };
    }
    if( op == "prefix" || op == "header" || op == "hash" )
    {
        if( op == "prefix" ) Keys( v, { "op", "mode", "bytes", "prefix", "ignore" } );
        if( op == "header" ) Keys( v, { "op", "mode", "bytes", "header", "offset" } );
        if( op == "hash" ) Keys( v, { "op", "mode", "bytes" } );
        const auto mode = Text( v.at( "mode" ) );
        const auto bytes = Bytes( v.at( "bytes" ) );
        // Validate all inputs before creating any fixture.
        wxString prefix;
        bool ignore = false;
        std::string header;
        uint64_t offset = 0;
        if( op == "prefix" ) { prefix = Wide( v.at( "prefix" ) ); ignore = Bool( v.at( "ignore" ) ); }
        if( op == "header" ) { header = Bytes( v.at( "header" ) ); offset = U64( v.at( "offset" ) ); }
        if( mode != "file" && mode != "missing" && mode != "directory" ) throw std::invalid_argument( "unknown file mode" );
        if( op == "prefix" && mode == "directory" && ignore )
            throw std::invalid_argument( "nonterminating directory prefix probe" );
        // A forced UTF8 converter fills all ten bytes without producing a
        // character, then retries the same buffer forever. This is a harness
        // liveness refusal; the pinned production function remains unchanged.
        if( op == "prefix" && mode == "file" && ignore && bytes.size() >= 10
            && bytes.compare( 0, 10, "\xEF\xBB\xBF\xFF\xFF\xFF\xFF\xFF\xFF\xFF" ) == 0 )
            throw std::invalid_argument( "nonterminating BOM prefix probe" );
        FileFixture fixture( mode, bytes );
        wxLogNull noLog; // The hash body's open/read failure is not a modal test dialog.
        const wxString path = wxString::FromUTF8( fixture.path.string() );
        JSON value;
        common_io_host::Begin( op != "hash" );
        if( op == "prefix" ) value = IO_UTILS::fileStartsWithPrefix( path, prefix, ignore );
        if( op == "header" ) value = IO_UTILS::fileHasBinaryHeader( path, std::vector<uint8_t>( header.begin(), header.end() ), offset );
        if( op == "hash" )
        {
            auto result = IO_UTILS::fileHashMMH3( path );
            value = result ? JSON( Units( *result ) ) : JSON( nullptr );
        }
        return JSON{ { "value", value }, { "asserts", asserts.list }, { "events", common_io_host::End() } };
    }
    throw std::invalid_argument( "unknown op" );
}
}
namespace oracle
{
void RegisterCommonIoP001( REGISTRY& registry )
{
    registry.Add( "common.io.application.ui.p001", "common/io/csv.cpp; common/io/io_utils.cpp", Run );
    registry.Add( "common.io.application.thin.replacement.p001", "common/io/csv.h", Run );
}
}

// These wrappers only observe explicit calls from the unchanged reference TUs.
// Calls originating inside the shared wx library are intentionally not renamed.
namespace common_io_host
{
thread_local bool active = false;
thread_local bool quiet = false;
thread_local wxFFileInputStream* file = nullptr;
thread_local JSON events = JSON::array();
void Begin( bool aQuiet ) { active = true; quiet = aQuiet; file = nullptr; events = JSON::array(); }
JSON End() { active = false; file = nullptr; return events; }
}
extern "C"
{
void __real__ZN18wxFFileInputStreamC1ERK8wxStringS2_( wxFFileInputStream*, const wxString&, const wxString& );
void __wrap__ZN18wxFFileInputStreamC1ERK8wxStringS2_( wxFFileInputStream* self, const wxString& path, const wxString& mode )
{
    __real__ZN18wxFFileInputStreamC1ERK8wxStringS2_( self, path, mode );
    if( common_io_host::active )
    {
        common_io_host::file = self;
        common_io_host::events.push_back( JSON{ { "op", "open" }, { "quiet", common_io_host::quiet } } );
    }
}
void __real__ZN18wxFFileInputStreamD1Ev( wxFFileInputStream* );
void __wrap__ZN18wxFFileInputStreamD1Ev( wxFFileInputStream* self )
{
    if( common_io_host::active && self == common_io_host::file )
    {
        common_io_host::events.push_back( JSON{ { "op", "close" } } );
        common_io_host::file = nullptr;
    }
    __real__ZN18wxFFileInputStreamD1Ev( self );
}
bool __real__ZNK18wxFFileInputStream4IsOkEv( const wxFFileInputStream* );
bool __wrap__ZNK18wxFFileInputStream4IsOkEv( const wxFFileInputStream* self )
{
    const bool result = __real__ZNK18wxFFileInputStream4IsOkEv( self );
    if( common_io_host::active && self == common_io_host::file ) common_io_host::events.push_back( JSON{ { "op", "is_ok" }, { "value", result } } );
    return result;
}
bool __real__ZNK13wxInputStream3EofEv( const wxInputStream* );
bool __wrap__ZNK13wxInputStream3EofEv( const wxInputStream* self )
{
    const bool result = __real__ZNK13wxInputStream3EofEv( self );
    if( common_io_host::active && self == common_io_host::file ) common_io_host::events.push_back( JSON{ { "op", "eof" }, { "value", result } } );
    return result;
}
wxFileOffset __real__ZNK18wxFFileInputStream9GetLengthEv( const wxFFileInputStream* );
wxFileOffset __wrap__ZNK18wxFFileInputStream9GetLengthEv( const wxFFileInputStream* self )
{
    const auto result = __real__ZNK18wxFFileInputStream9GetLengthEv( self );
    if( common_io_host::active && self == common_io_host::file ) common_io_host::events.push_back( JSON{ { "op", "length" }, { "value", result } } );
    return result;
}
wxFileOffset __real__ZN13wxInputStream5SeekIEl10wxSeekMode( wxInputStream*, wxFileOffset, wxSeekMode );
wxFileOffset __wrap__ZN13wxInputStream5SeekIEl10wxSeekMode( wxInputStream* self, wxFileOffset offset, wxSeekMode mode )
{
    const auto result = __real__ZN13wxInputStream5SeekIEl10wxSeekMode( self, offset, mode );
    if( common_io_host::active && self == common_io_host::file ) common_io_host::events.push_back( JSON{ { "op", "seek" }, { "offset", offset }, { "value", result } } );
    return result;
}
wxInputStream& __real__ZN13wxInputStream4ReadEPvm( wxInputStream*, void*, size_t );
wxInputStream& __wrap__ZN13wxInputStream4ReadEPvm( wxInputStream* self, void* buffer, size_t size )
{
    auto& result = __real__ZN13wxInputStream4ReadEPvm( self, buffer, size );
    if( common_io_host::active && self == common_io_host::file ) common_io_host::events.push_back( JSON{ { "op", "read" }, { "size", size }, { "last", self->LastRead() }, { "error", self->GetLastError() }, { "data", Hex( std::string( static_cast<char*>( buffer ), self->LastRead() ) ) } } );
    return result;
}
bool __real__ZN13wxInputStream7ReadAllEPvm( wxInputStream*, void*, size_t );
bool __wrap__ZN13wxInputStream7ReadAllEPvm( wxInputStream* self, void* buffer, size_t size )
{
    const bool result = __real__ZN13wxInputStream7ReadAllEPvm( self, buffer, size );
    if( common_io_host::active && self == common_io_host::file ) common_io_host::events.push_back( JSON{ { "op", "read_all" }, { "size", size }, { "value", result }, { "last", self->LastRead() }, { "error", self->GetLastError() }, { "data", self->LastRead() ? Hex( std::string( static_cast<char*>( buffer ), self->LastRead() ) ) : "" } } );
    return result;
}
wxString __real__ZN17wxTextInputStream8ReadLineEv( wxTextInputStream* );
wxString __wrap__ZN17wxTextInputStream8ReadLineEv( wxTextInputStream* self )
{
    auto result = __real__ZN17wxTextInputStream8ReadLineEv( self );
    if( common_io_host::active ) common_io_host::events.push_back( JSON{ { "op", "read_line" }, { "value", Units( result ) } } );
    return result;
}
wxString& __real__ZN8wxString4TrimEb( wxString*, bool );
wxString& __wrap__ZN8wxString4TrimEb( wxString* self, bool right )
{
    auto& result = __real__ZN8wxString4TrimEb( self, right );
    if( common_io_host::active ) common_io_host::events.push_back( JSON{ { "op", "trim" }, { "right", right }, { "value", Units( result ) } } );
    return result;
}
}
