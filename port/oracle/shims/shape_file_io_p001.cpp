// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine pinned SHAPE_FILE_IO members of libs/kimath/src/geometry/shape_file_io.cpp (unit
// libs.kimath.src.geometry.shape_file_io.application.pure.p001), called in the kimath archive.
//
// A request describes a sandbox (directories and files with their bytes) and up to four
// SHAPE_FILE_IO objects used one after another: each is constructed (the default constructor, or
// the file constructor with a name and an optional mode), receives a list of calls and is then
// destroyed. The adapter reports each object's private state (m_file as null, stdout or another
// stream, m_groupActive, m_mode) after construction and after every call, the bytes on disk
// when an "observe" call asks, the bytes written to stdout and the final sandbox; it never
// computes a reply itself.
//
// File I/O is confined to a fresh mkdtemp directory per request, removed afterwards. The sandbox
// is the process's working directory while the request runs (restored afterwards), so the
// relative names reach the genuine fopen exactly as given; names are limited to plain relative
// components ([A-Za-z0-9._-], no "." or "..") before their first NUL. glibc documents stdin,
// stdout and stderr as ordinary assignable variables: while the request runs stdout is a regular
// file in the temporary directory (the protocol output is std::cout, whose stdio buffer was bound
// to the original stream at start-up), so the default constructor's stream and its m_file !=
// stdout test are the genuine ones. That capture and every sandbox file are fully buffered; the
// adapter refuses to run (execution_error) on a file system whose block size, glibc's buffer
// size, is under 4096 bytes, so the bounded output between two flushes (24 calls with names of
// at most 64 bytes) never fills a buffer and an "observe" sees exactly the flushed bytes.
//
// The assert()s are empty: the reference build defines NDEBUG. Two evaluations are undefined
// and refused as "undefined shape_file_io operation": the file constructor with mode 3 (a value
// of the enumeration naming no enumerator; 4 and above are not values) and a non-empty name,
// which returns before m_file is set, and Write with a null shape on a non-null m_file, which
// dereferences it. Both are decided before the call. Everything else is defined, including a
// write to a stream opened for reading (fprintf fails) and opening a directory "rb" (Linux
// allows it).
#include "registry.h"
#include <geometry/shape.h>
#include <geometry/shape_arc.h>
#include <geometry/shape_circle.h>
#include <geometry/shape_file_io.h>
#include <geometry/shape_line_chain.h>
#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <memory>
#include <optional>
#include <stdexcept>
#include <string>
#include <system_error>
#include <utility>
#include <vector>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

namespace
{
using oracle::JSON;
namespace fs = std::filesystem;
constexpr const char* SHAPE_FILE_IO_UNIT = "libs.kimath.src.geometry.shape_file_io.application.pure.p001";
constexpr size_t SANDBOX_ENTRIES = 8;
constexpr size_t SESSIONS = 4;
constexpr size_t OPS = 24;
constexpr size_t POINTS = 64;
constexpr size_t NAME_BYTES = 64;
constexpr size_t PATH_BYTES = 64;
constexpr size_t PATH_DEPTH = 4;
constexpr size_t CONTENT_BYTES = 1024;
using SHAPES = std::vector<std::pair<ssize_t, ssize_t>>;


[[noreturn]] void undefined()
{
    throw std::invalid_argument( "undefined shape_file_io operation" );
}


// ---------------------------------------------------------------------------------------------
// Private members, through explicit template instantiation of member pointers.

template <typename TAG, typename TAG::TYPE MEMBER>
struct MEMBER_ACCESS
{
    friend typename TAG::TYPE Get( TAG ) { return MEMBER; }
};

#define SFIO_MEMBER( NAME, CLASS, TYPE_, MEMBER )                                                  \
    struct NAME                                                                                    \
    {                                                                                              \
        using TYPE = TYPE_ CLASS::*;                                                               \
        friend TYPE Get( NAME );                                                                   \
    };                                                                                             \
    template struct MEMBER_ACCESS<NAME, &CLASS::MEMBER>

SFIO_MEMBER( FILE_TAG, SHAPE_FILE_IO, FILE*, m_file );
SFIO_MEMBER( GROUP_TAG, SHAPE_FILE_IO, bool, m_groupActive );
SFIO_MEMBER( MODE_TAG, SHAPE_FILE_IO, SHAPE_FILE_IO::IO_MODE, m_mode );
SFIO_MEMBER( POINTS_TAG, SHAPE_LINE_CHAIN, std::vector<VECTOR2I>, m_points );
SFIO_MEMBER( SHAPES_TAG, SHAPE_LINE_CHAIN, SHAPES, m_shapes );
SFIO_MEMBER( CLOSED_TAG, SHAPE_LINE_CHAIN, bool, m_closed );

// The private static SHAPES_ARE_PT (shape_line_chain.cpp).
struct ARE_PT_TAG
{
    using TYPE = const std::pair<ssize_t, ssize_t>*;
    friend TYPE Get( ARE_PT_TAG );
};
template struct MEMBER_ACCESS<ARE_PT_TAG, &SHAPE_LINE_CHAIN::SHAPES_ARE_PT>;


// ---------------------------------------------------------------------------------------------
// Decoding, in the Rust shim's order and with its messages.

void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() )
        throw std::invalid_argument( "expected object" );
    if( aInput.size() != aFields.size() )
        throw std::invalid_argument( "unexpected or missing field" );
    for( const char* field : aFields )
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
}


/// The object's keys are exactly aFields, or aFields and aOptional.
bool checkOptional( const JSON& aInput, std::initializer_list<const char*> aFields,
                    const char* aOptional )
{
    if( !aInput.is_object() )
        throw std::invalid_argument( "expected object" );
    const bool has = aInput.contains( aOptional );
    if( aInput.size() != aFields.size() + ( has ? 1 : 0 ) )
        throw std::invalid_argument( "unexpected or missing field" );
    for( const char* field : aFields )
        if( !aInput.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
    return has;
}


const JSON& array( const JSON& aInput, const char* aName, size_t aMax )
{
    const JSON& value = aInput.at( aName );
    if( !value.is_array() )
        throw std::invalid_argument( std::string( "expected array: " ) + aName );
    if( value.size() > aMax )
        throw std::invalid_argument( std::string( "too many entries: " ) + aName );
    return value;
}


std::string text( const JSON& aValue, const char* aName )
{
    if( !aValue.is_string() )
        throw std::invalid_argument( std::string( "expected string: " ) + aName );
    return aValue.get<std::string>();
}


int readInt( const JSON& aValue )
{
    if( !aValue.is_number_integer() )
        throw std::invalid_argument( "integer out of range" );
    if( aValue.is_number_unsigned() )
    {
        if( aValue.get<uint64_t>() > uint64_t( INT32_MAX ) )
            throw std::invalid_argument( "integer out of range" );
        return int( aValue.get<uint64_t>() );
    }
    const int64_t v = aValue.get<int64_t>();
    if( v < INT32_MIN || v > INT32_MAX )
        throw std::invalid_argument( "integer out of range" );
    return int( v );
}


VECTOR2I readPoint( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() != 2 )
        throw std::invalid_argument( "expected point" );
    return VECTOR2I( readInt( aValue[0] ), readInt( aValue[1] ) );
}


bool pathChar( char c )
{
    return ( c >= 'a' && c <= 'z' ) || ( c >= 'A' && c <= 'Z' ) || ( c >= '0' && c <= '9' )
           || c == '.' || c == '_' || c == '-';
}


/// A plain relative path: 1 to PATH_DEPTH components of [A-Za-z0-9._-], none "." or "..".
bool plainPath( const std::string& aPath )
{
    if( aPath.empty() || aPath.size() > PATH_BYTES )
        return false;
    size_t depth = 0;
    size_t start = 0;
    while( true )
    {
        const size_t end = std::min( aPath.find( '/', start ), aPath.size() );
        const std::string part = aPath.substr( start, end - start );
        if( part.empty() || part == "." || part == ".."
            || !std::all_of( part.begin(), part.end(), pathChar ) || ++depth > PATH_DEPTH )
        {
            return false;
        }
        if( end == aPath.size() )
            return true;
        start = end + 1;
    }
}


std::string parentOf( const std::string& aPath )
{
    const size_t slash = aPath.rfind( '/' );
    return slash == std::string::npos ? std::string() : aPath.substr( 0, slash );
}


/// A SHAPE_FILE_IO file name: empty, or a plain path before its first NUL (which may be
/// empty) followed by path characters, '/' and NUL only.
bool sessionPath( const std::string& aPath )
{
    if( aPath.size() > PATH_BYTES )
        return false;
    const size_t nul = std::min( aPath.find( '\0' ), aPath.size() );
    const std::string prefix = aPath.substr( 0, nul );
    if( !prefix.empty() && !plainPath( prefix ) )
        return false;
    return std::all_of( aPath.begin() + nul, aPath.end(),
                        []( char c ) { return pathChar( c ) || c == '/' || c == '\0'; } );
}


std::string decodeHex( const JSON& aValue )
{
    const std::string s = text( aValue, "content" );
    auto digit = []( char c ) -> int
    {
        return c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1;
    };
    if( s.size() % 2 || s.size() > 2 * CONTENT_BYTES )
        throw std::invalid_argument( "invalid hex" );
    std::string out;
    for( size_t i = 0; i < s.size(); i += 2 )
    {
        const int hi = digit( s[i] ), lo = digit( s[i + 1] );
        if( hi < 0 || lo < 0 )
            throw std::invalid_argument( "invalid hex" );
        out.push_back( char( hi * 16 + lo ) );
    }
    return out;
}


std::string hex( const std::string& aBytes )
{
    static const char* digits = "0123456789abcdef";
    std::string out;
    for( unsigned char c : aBytes )
    {
        out.push_back( digits[c >> 4] );
        out.push_back( digits[c & 15] );
    }
    return out;
}


std::string readName( const JSON& aValue )
{
    std::string name = text( aValue, "name" );
    if( name.size() > NAME_BYTES )
        throw std::invalid_argument( "name too long" );
    return name;
}


std::unique_ptr<SHAPE> readShape( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;
    if( !aValue.is_object() )
        throw std::invalid_argument( "expected object" );
    if( !aValue.contains( "kind" ) )
        throw std::invalid_argument( "expected string: kind" );
    const std::string kind = text( aValue.at( "kind" ), "kind" );

    if( kind == "line_chain" )
    {
        checkKeys( aValue, { "kind", "points", "closed" } );
        std::vector<VECTOR2I> points;
        for( const JSON& p : array( aValue, "points", POINTS ) )
            points.push_back( readPoint( p ) );
        if( !aValue.at( "closed" ).is_boolean() )
            throw std::invalid_argument( "expected bool: closed" );
        auto chain = std::make_unique<SHAPE_LINE_CHAIN>();
        ( *chain ).*Get( SHAPES_TAG() ) =
                SHAPES( points.size(), *Get( ARE_PT_TAG() ) );
        ( *chain ).*Get( POINTS_TAG() ) = std::move( points );
        ( *chain ).*Get( CLOSED_TAG() ) = aValue.at( "closed" ).get<bool>();
        return chain;
    }

    if( kind == "arc" )
    {
        checkKeys( aValue, { "kind" } );
        return std::make_unique<SHAPE_ARC>();
    }

    if( kind == "circle" )
    {
        checkKeys( aValue, { "kind", "center", "radius" } );
        const VECTOR2I center = readPoint( aValue.at( "center" ) );
        return std::make_unique<SHAPE_CIRCLE>( center, readInt( aValue.at( "radius" ) ) );
    }

    throw std::invalid_argument( "unknown shape" );
}


struct OP
{
    std::string                name; // begin_group, end_group, read, write, observe
    std::optional<std::string> argument;
    std::unique_ptr<SHAPE>     shape;
};


struct SESSION
{
    bool               standard = false; // SHAPE_FILE_IO()
    std::string        path;
    std::optional<int> mode;
    std::vector<OP>    ops;
};


struct SANDBOX_FILE
{
    std::string path;
    std::string content;
};


// ---------------------------------------------------------------------------------------------
// Execution environment.

/// The per-request temporary directory and the working directory, restored on every exit.
class SANDBOX_GUARD
{
public:
    SANDBOX_GUARD()
    {
        std::string pattern = ( fs::temp_directory_path() / "kicad-oracle-sfio-XXXXXX" ).string();
        if( !mkdtemp( pattern.data() ) )
            throw std::runtime_error( "mkdtemp failed" );
        m_root = pattern;
        std::error_code ec;
        fs::create_directory( Box(), ec );
        m_cwd = ec ? -1 : ::open( ".", O_RDONLY | O_DIRECTORY | O_CLOEXEC );
        if( m_cwd < 0 )
        {
            removeRoot();
            throw std::runtime_error( "cannot prepare the sandbox" );
        }
    }

    ~SANDBOX_GUARD()
    {
        if( m_entered && fchdir( m_cwd ) != 0 )
            std::abort(); // the process's working directory cannot be restored
        ::close( m_cwd );
        removeRoot();
    }

    SANDBOX_GUARD( const SANDBOX_GUARD& ) = delete;
    SANDBOX_GUARD& operator=( const SANDBOX_GUARD& ) = delete;

    void Enter()
    {
        if( chdir( Box().c_str() ) != 0 )
            throw std::runtime_error( "cannot enter the sandbox" );
        m_entered = true;
    }

    fs::path Box() const { return m_root / "box"; }
    fs::path Capture() const { return m_root / "stdout"; }

private:
    void removeRoot()
    {
        std::error_code ec;
        fs::remove_all( m_root, ec );
    }

    fs::path m_root;
    int      m_cwd = -1;
    bool     m_entered = false;
};


/// stdout pointed at the capture file while the request runs.
class STDOUT_GUARD
{
public:
    explicit STDOUT_GUARD( const fs::path& aCapture )
    {
        m_capture = std::fopen( aCapture.c_str(), "wb" );
        if( !m_capture )
            throw std::runtime_error( "cannot open the stdout capture" );
        struct stat st;
        if( fstat( fileno( m_capture ), &st ) != 0 || st.st_blksize < 4096 )
        {
            std::fclose( m_capture );
            throw std::runtime_error( "stdio buffer smaller than the request bound" );
        }
        m_saved = stdout;
        stdout = m_capture;
    }

    ~STDOUT_GUARD() { Release(); }

    STDOUT_GUARD( const STDOUT_GUARD& ) = delete;
    STDOUT_GUARD& operator=( const STDOUT_GUARD& ) = delete;

    /// Restores stdout and closes (flushes) the capture.
    void Release()
    {
        if( !m_capture )
            return;
        stdout = m_saved;
        std::fclose( m_capture );
        m_capture = nullptr;
    }

private:
    FILE* m_capture = nullptr;
    FILE* m_saved = nullptr;
};


std::optional<std::string> readRegular( const fs::path& aPath )
{
    std::error_code ec;
    if( !fs::is_regular_file( aPath, ec ) )
        return std::nullopt;
    std::ifstream in( aPath, std::ios::binary );
    if( !in )
        throw std::runtime_error( "cannot read a sandbox file" );
    return std::string( std::istreambuf_iterator<char>( in ), std::istreambuf_iterator<char>() );
}


JSON state( SHAPE_FILE_IO& aIo )
{
    FILE* file = aIo.*Get( FILE_TAG() );
    return JSON{ { "file", !file ? "null" : file == stdout ? "stdout" : "stream" },
                 { "group_active", aIo.*Get( GROUP_TAG() ) },
                 { "mode", int( aIo.*Get( MODE_TAG() ) ) } };
}


JSON run( const JSON& aInput )
{
    // Decode and validate the whole request before anything runs.
    checkKeys( aInput, { "sandbox", "sessions" } );
    const JSON& box = aInput.at( "sandbox" );
    checkKeys( box, { "dirs", "files" } );
    std::vector<std::string> dirs;
    for( const JSON& d : array( box, "dirs", SANDBOX_ENTRIES ) )
    {
        const std::string path = text( d, "dir" );
        const std::string parent = parentOf( path );
        if( !plainPath( path ) || std::find( dirs.begin(), dirs.end(), path ) != dirs.end()
            || ( !parent.empty() && std::find( dirs.begin(), dirs.end(), parent ) == dirs.end() ) )
        {
            throw std::invalid_argument( "invalid path" );
        }
        dirs.push_back( path );
    }
    std::vector<SANDBOX_FILE> files;
    for( const JSON& f : array( box, "files", SANDBOX_ENTRIES ) )
    {
        checkKeys( f, { "path", "content" } );
        const std::string path = text( f.at( "path" ), "path" );
        const std::string parent = parentOf( path );
        if( !plainPath( path ) || std::find( dirs.begin(), dirs.end(), path ) != dirs.end()
            || std::any_of( files.begin(), files.end(),
                            [&]( const SANDBOX_FILE& e ) { return e.path == path; } )
            || ( !parent.empty() && std::find( dirs.begin(), dirs.end(), parent ) == dirs.end() ) )
        {
            throw std::invalid_argument( "invalid path" );
        }
        files.push_back( { path, decodeHex( f.at( "content" ) ) } );
    }

    const JSON& sessionsJson = aInput.at( "sessions" );
    if( !sessionsJson.is_array() )
        throw std::invalid_argument( "expected array: sessions" );
    if( sessionsJson.empty() || sessionsJson.size() > SESSIONS )
        throw std::invalid_argument( "invalid session count" );
    std::vector<SESSION> sessions;
    size_t               totalOps = 0;
    for( const JSON& s : sessionsJson )
    {
        checkKeys( s, { "open", "ops" } );
        SESSION     session;
        const JSON& open = s.at( "open" );
        if( open.is_string() )
        {
            if( open.get<std::string>() != "default" )
                throw std::invalid_argument( "unknown open" );
            session.standard = true;
        }
        else
        {
            const bool hasMode = checkOptional( open, { "path" }, "mode" );
            session.path = text( open.at( "path" ), "path" );
            if( !sessionPath( session.path ) )
                throw std::invalid_argument( "invalid path" );
            if( hasMode )
                session.mode = oracle::Integer( open, "mode", 0, 3 );
        }
        for( const JSON& o : array( s, "ops", OPS ) )
        {
            if( ++totalOps > OPS )
                throw std::invalid_argument( "too many operations" );
            if( !o.is_object() )
                throw std::invalid_argument( "expected object" );
            if( !o.contains( "op" ) )
                throw std::invalid_argument( "expected string: op" );
            OP op;
            op.name = text( o.at( "op" ), "op" );
            if( op.name == "begin_group" )
            {
                if( checkOptional( o, { "op" }, "name" ) )
                    op.argument = readName( o.at( "name" ) );
            }
            else if( op.name == "end_group" || op.name == "read" || op.name == "observe" )
            {
                checkKeys( o, { "op" } );
            }
            else if( op.name == "write" )
            {
                const bool hasName = checkOptional( o, { "op", "shape" }, "name" );
                op.shape = readShape( o.at( "shape" ) );
                if( hasName )
                    op.argument = readName( o.at( "name" ) );
            }
            else
            {
                throw std::invalid_argument( "unknown operation" );
            }
            session.ops.push_back( std::move( op ) );
        }
        sessions.push_back( std::move( session ) );
    }

    // Build the sandbox and run the sessions in it.
    SANDBOX_GUARD sandbox;
    for( const std::string& d : dirs )
    {
        std::error_code ec;
        if( !fs::create_directory( sandbox.Box() / d, ec ) )
            throw std::runtime_error( "cannot create a sandbox directory" );
    }
    for( const SANDBOX_FILE& f : files )
    {
        std::ofstream out( sandbox.Box() / f.path, std::ios::binary );
        out.write( f.content.data(), std::streamsize( f.content.size() ) );
        if( !out )
            throw std::runtime_error( "cannot write a sandbox file" );
    }
    sandbox.Enter();
    STDOUT_GUARD capture( sandbox.Capture() );
    JSON         sessionReplies = JSON::array();

    for( SESSION& session : sessions )
    {
        std::optional<SHAPE_FILE_IO> io;
        if( session.standard )
        {
            io.emplace();
        }
        else if( !session.mode )
        {
            io.emplace( session.path );
        }
        else
        {
            if( *session.mode == 3 && !session.path.empty() )
                undefined();
            io.emplace( session.path, SHAPE_FILE_IO::IO_MODE( *session.mode ) );
        }

        JSON reply{ { "state", state( *io ) }, { "ops", JSON::array() } };
        const std::string target = session.path.substr( 0, session.path.find( '\0' ) );

        for( OP& op : session.ops )
        {
            JSON entry = JSON::object();
            if( op.name == "begin_group" )
            {
                if( op.argument )
                    io->BeginGroup( *op.argument );
                else
                    io->BeginGroup();
            }
            else if( op.name == "end_group" )
            {
                io->EndGroup();
            }
            else if( op.name == "read" )
            {
                SHAPE* shape = io->Read();
                entry["returned"] = shape ? JSON( "shape" ) : JSON( nullptr );
                delete shape;
            }
            else if( op.name == "write" )
            {
                if( !op.shape && ( *io ).*Get( FILE_TAG() ) )
                    undefined();
                if( op.argument )
                    io->Write( op.shape.get(), *op.argument );
                else
                    io->Write( op.shape.get() );
            }
            else
            {
                std::optional<std::string> content;
                if( session.standard )
                    content = readRegular( sandbox.Capture() );
                else if( !target.empty() )
                    content = readRegular( target );
                entry["content"] = content ? JSON( hex( *content ) ) : JSON( nullptr );
            }
            entry["state"] = state( *io );
            reply["ops"].push_back( std::move( entry ) );
        }

        io.reset();
        sessionReplies.push_back( std::move( reply ) );
    }

    capture.Release();
    const std::optional<std::string> written = readRegular( sandbox.Capture() );
    if( !written )
        throw std::runtime_error( "cannot read the stdout capture" );

    std::vector<std::pair<std::string, JSON>> entries;
    for( const fs::directory_entry& e : fs::recursive_directory_iterator( sandbox.Box() ) )
    {
        const std::string rel = fs::relative( e.path(), sandbox.Box() ).generic_string();
        if( e.is_directory() )
        {
            entries.emplace_back( rel, JSON{ { "path", rel }, { "kind", "dir" } } );
        }
        else
        {
            const std::optional<std::string> content = readRegular( e.path() );
            if( !content )
                throw std::runtime_error( "unexpected sandbox entry" );
            entries.emplace_back( rel, JSON{ { "path", rel }, { "kind", "file" },
                                             { "content", hex( *content ) } } );
        }
    }
    std::sort( entries.begin(), entries.end(),
               []( const auto& a, const auto& b ) { return a.first < b.first; } );
    JSON final = JSON::array();
    for( auto& [path, entry] : entries )
        final.push_back( std::move( entry ) );

    return JSON{ { "sessions", std::move( sessionReplies ) },
                 { "stdout", hex( *written ) },
                 { "sandbox", std::move( final ) } };
}
} // namespace


namespace oracle
{
void RegisterShapeFileIo( REGISTRY& aRegistry )
{
    aRegistry.Add( SHAPE_FILE_IO_UNIT, "libs/kimath/src/geometry/shape_file_io.cpp", run );
}
} // namespace oracle
