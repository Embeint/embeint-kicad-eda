// SPDX-License-Identifier: GPL-3.0-or-later
// Adapter for libs.kiplatform.os.common.application.ui.p001: libs/kiplatform/os/common/io.cpp
// at the pin, the Linux (!_WIN32) configuration, compiled unchanged into the
// kiplatform-unix-ui-reference archive with the os/unix bodies it calls (DuplicatePermissions,
// CaptureTargetAttributes, ApplyTargetAttributes, FlushToDisk and the MAPPED_FILE constructor
// that falls back to readIntoBuffer).
//
// Every C library and wxWidgets file call those objects make (open, fdopen, close, unlink,
// rename, lstat, realpath, fsync, getpid, strerror, fwrite, fopen, fseek, ftell, fread, fclose,
// flock, lseek, read, write, ftruncate, wxFileName::FileExists, wxRemoveFile, the log target)
// reaches the --wrap fake layer of shims/kiplatform_unix_ui_p001.cpp, which this adapter arms
// for each case through oracle::kiplatform_unix_ui::RunArmed: in a forked child, so each case
// starts with os/common/io.cpp's s_counter at zero, and with errno zero. The requests are fully
// decoded before a case is armed. Request bounds and messages are identical in the Rust shim
// (rust/kicad-kiplatform-common-shim).
#include "registry.h"
#include "kiplatform_unix_ui_p001_fakes.h"

#include <kiplatform/io.h>

#include <wx/string.h>

#include <array>
#include <cstdint>
#include <cstdio>
#include <memory>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>

namespace
{
using oracle::JSON;
namespace FAKES = oracle::kiplatform_unix_ui;
namespace IO = KIPLATFORM::IO;

constexpr const char* OS_COMMON_UI_UNIT = "libs.kiplatform.os.common.application.ui.p001";
// Request bounds, identical in the Rust shim.
constexpr size_t MAX_TARGETS = 8;
constexpr size_t MAX_STEPS = 32;
constexpr size_t LOCK_SLOTS = 3;


wxString units( const JSON& aArgs, const char* aName )
{
    return FAKES::ReadUnits( FAKES::Member( aArgs, aName ), aName );
}


// An optional wxString* out-parameter: null, or the units it holds before the call.
std::optional<wxString> outParam( const JSON& aArgs, const char* aName )
{
    const JSON& value = FAKES::Member( aArgs, aName );

    if( value.is_null() )
        return std::nullopt;

    return FAKES::ReadUnits( value, aName );
}


JSON outValue( const std::optional<wxString>& aOut )
{
    return aOut ? FAKES::UnitsOf( *aOut ) : JSON( nullptr );
}


wxString* outPointer( std::optional<wxString>& aOut )
{
    return aOut ? &*aOut : nullptr;
}


std::string bytes( const JSON& aArgs, const char* aName )
{
    return FAKES::ReadHex( FAKES::Member( aArgs, aName ), aName );
}


// ---- Private members, read through explicit instantiation (access checking does not apply
// to the names there).
template <typename TAG, typename TAG::TYPE MEMBER>
struct MEMBER_ACCESS
{
    friend typename TAG::TYPE Member( TAG ) { return MEMBER; }
};

struct LOCK_FD
{
    using TYPE = int IO::FILE_LOCK::*;
    friend TYPE Member( LOCK_FD );
};

struct LOCK_STATE
{
    using TYPE = IO::FILE_LOCK::STATE IO::FILE_LOCK::*;
    friend TYPE Member( LOCK_STATE );
};

struct IS_MAPPED
{
    using TYPE = bool IO::MAPPED_FILE::*;
    friend TYPE Member( IS_MAPPED );
};

struct FALLBACK
{
    using TYPE = std::vector<uint8_t> IO::MAPPED_FILE::*;
    friend TYPE Member( FALLBACK );
};

template struct MEMBER_ACCESS<LOCK_FD, &IO::FILE_LOCK::m_fd>;
template struct MEMBER_ACCESS<LOCK_STATE, &IO::FILE_LOCK::m_state>;
template struct MEMBER_ACCESS<IS_MAPPED, &IO::MAPPED_FILE::m_isMapped>;
template struct MEMBER_ACCESS<FALLBACK, &IO::MAPPED_FILE::m_fallbackBuffer>;


JSON lockMembers( const IO::FILE_LOCK& aLock )
{
    return { { "fd", aLock.*Member( LOCK_FD() ) },
             { "state", static_cast<int>( aLock.*Member( LOCK_STATE() ) ) } };
}


// ---- Operations ---------------------------------------------------------------------------

JSON makeSiblingTempPath( const JSON& aArgs, const JSON& aHost )
{
    FAKES::CheckKeys( aArgs, { "targets" }, "args" );
    const JSON& list = aArgs.at( "targets" );

    if( !list.is_array() || list.empty() || list.size() > MAX_TARGETS )
        FAKES::Refuse( "expected 1 to 8 targets" );

    std::vector<wxString> targets;

    for( const JSON& target : list )
        targets.push_back( FAKES::ReadUnits( target, "targets" ) );

    return FAKES::RunArmed( aHost,
                            [&]()
                            {
                                JSON out = JSON::array();

                                for( const wxString& target : targets )
                                    out.push_back( FAKES::UnitsOf( IO::MakeSiblingTempPath( target ) ) );

                                return JSON{ { "returned", out } };
                            } );
}


JSON openUniqueSiblingTempFile( const JSON& aArgs, const JSON& aHost )
{
    FAKES::CheckKeys( aArgs, { "target", "mode", "temp_out", "error" }, "args" );
    const wxString          target = units( aArgs, "target" );
    const wxString          mode = units( aArgs, "mode" );
    std::optional<wxString> tempOut = outParam( aArgs, "temp_out" );
    std::optional<wxString> error = outParam( aArgs, "error" );

    return FAKES::RunArmed( aHost,
                            [&]()
                            {
                                FILE* fp = IO::OpenUniqueSiblingTempFile(
                                        target, mode, outPointer( tempOut ), outPointer( error ) );
                                return JSON{ { "returned", FAKES::HandleName( fp ) },
                                             { "temp_out", outValue( tempOut ) },
                                             { "error", outValue( error ) } };
                            } );
}


JSON onePath( const JSON& aArgs, const JSON& aHost, const char* aName, bool aBool )
{
    FAKES::CheckKeys( aArgs, { aName }, "args" );
    const wxString path = units( aArgs, aName );

    return FAKES::RunArmed( aHost,
                            [&]()
                            {
                                if( aBool )
                                    return JSON{ { "returned", IO::FlushDirectory( path ) } };

                                return JSON{ { "returned",
                                               FAKES::UnitsOf( IO::ResolveSymlinkTarget( path ) ) } };
                            } );
}


JSON twoPaths( const JSON& aArgs, const JSON& aHost, const char* aFirst, const char* aSecond,
               bool ( *aFunction )( const wxString&, const wxString&, wxString* ) )
{
    FAKES::CheckKeys( aArgs, { aFirst, aSecond, "error" }, "args" );
    const wxString          first = units( aArgs, aFirst );
    const wxString          second = units( aArgs, aSecond );
    std::optional<wxString> error = outParam( aArgs, "error" );

    return FAKES::RunArmed( aHost,
                            [&]()
                            {
                                const bool returned = aFunction( first, second, outPointer( error ) );
                                return JSON{ { "returned", returned }, { "error", outValue( error ) } };
                            } );
}


JSON atomicWriteFile( const JSON& aArgs, const JSON& aHost )
{
    FAKES::CheckKeys( aArgs, { "target", "data", "error" }, "args" );
    const wxString          target = units( aArgs, "target" );
    const std::string       data = bytes( aArgs, "data" );
    std::optional<wxString> error = outParam( aArgs, "error" );

    return FAKES::RunArmed( aHost,
                            [&]()
                            {
                                const bool returned = IO::AtomicWriteFile( target, data.data(),
                                                                           data.size(),
                                                                           outPointer( error ) );
                                return JSON{ { "returned", returned }, { "error", outValue( error ) } };
                            } );
}


JSON mappedFile( const JSON& aArgs, const JSON& aHost )
{
    FAKES::CheckKeys( aArgs, { "name" }, "args" );
    const wxString name = units( aArgs, "name" );

    return FAKES::RunArmed(
            aHost,
            [&]()
            {
                try
                {
                    auto           file = std::make_unique<IO::MAPPED_FILE>( name );
                    const uint8_t* data = file->Data();
                    const auto&    fallback = ( *file ).*Member( FALLBACK() );
                    JSON           pointsTo = nullptr;

                    if( data && data == fallback.data() )
                        pointsTo = "fallback_buffer";
                    else if( data )
                        pointsTo = FAKES::HandleName( data );

                    JSON out = { { "data", data ? JSON( FAKES::HexOf( data, file->Size() ) )
                                                : JSON( nullptr ) },
                                 { "size", file->Size() },
                                 { "is_mapped", ( *file ).*Member( IS_MAPPED() ) },
                                 { "points_to", pointsTo },
                                 { "fallback", FAKES::HexOf( fallback.data(), fallback.size() ) } };
                    file.reset();
                    return out;
                }
                catch( const std::runtime_error& error )
                {
                    const std::string what = error.what();
                    return JSON{ { "exception", FAKES::HexOf( what.data(), what.size() ) } };
                }
            } );
}


// One step of a FILE_LOCK script, decoded before the case runs.
struct STEP
{
    std::string action;
    size_t      lock = 0;
    size_t      from = 0;
    wxString    path;
    std::string data;
};


size_t slot( const JSON& aStep, const char* aName )
{
    return static_cast<size_t>( FAKES::ReadInteger( FAKES::Member( aStep, aName ), aName, 0,
                                                    LOCK_SLOTS - 1 ) );
}


// Steps act on three FILE_LOCK slots; each must be live (or empty, to construct one) as the
// step needs, which is checked here, before any step runs.
std::vector<STEP> readSteps( const JSON& aArgs )
{
    FAKES::CheckKeys( aArgs, { "steps" }, "args" );
    const JSON& list = aArgs.at( "steps" );

    if( !list.is_array() || list.empty() || list.size() > MAX_STEPS )
        FAKES::Refuse( "expected 1 to 32 steps" );

    std::vector<STEP>                 steps;
    std::array<bool, LOCK_SLOTS>      live{};

    for( const JSON& entry : list )
    {
        STEP step;
        step.action = FAKES::ReadText( FAKES::Member( entry, "do" ), "do" );
        const std::string& a = step.action;

        if( a == "new" || a == "is_open" || a == "release" || a == "destroy"
            || a == "move_assign_self" )
        {
            FAKES::CheckKeys( entry, { "do", "lock" }, "step" );
        }
        else if( a == "move_new" || a == "move_assign" )
        {
            FAKES::CheckKeys( entry, { "do", "lock", "from" }, "step" );
        }
        else if( a == "acquire" || a == "inspect" )
        {
            FAKES::CheckKeys( entry, { "do", "lock", "path" }, "step" );
        }
        else if( a == "read_all" )
        {
            FAKES::CheckKeys( entry, { "do", "lock", "contents" }, "step" );
        }
        else if( a == "rewrite" )
        {
            FAKES::CheckKeys( entry, { "do", "lock", "data" }, "step" );
        }
        else
        {
            FAKES::Refuse( "unknown step: " + a );
        }

        step.lock = slot( entry, "lock" );

        if( a == "move_new" || a == "move_assign" )
            step.from = slot( entry, "from" );

        if( a == "acquire" || a == "inspect" )
            step.path = FAKES::ReadUnits( entry.at( "path" ), "path" );

        if( a == "read_all" )
            step.data = FAKES::ReadHex( entry.at( "contents" ), "contents" );

        if( a == "rewrite" )
            step.data = FAKES::ReadHex( entry.at( "data" ), "data" );

        const bool constructs = a == "new" || a == "move_new";

        if( constructs == live[step.lock] )
            FAKES::Refuse( constructs ? "lock slot in use" : "lock slot empty" );

        if( a == "move_new" || a == "move_assign" )
        {
            if( step.from == step.lock || !live[step.from] )
                FAKES::Refuse( "bad move source" );
        }

        if( constructs )
            live[step.lock] = true;

        if( a == "destroy" )
            live[step.lock] = false;

        steps.push_back( std::move( step ) );
    }

    return steps;
}


JSON fileLock( const JSON& aArgs, const JSON& aHost )
{
    const std::vector<STEP> steps = readSteps( aArgs );

    return FAKES::RunArmed(
            aHost,
            [&]()
            {
                std::array<std::optional<IO::FILE_LOCK>, LOCK_SLOTS> locks;
                JSON                                                  out = JSON::array();

                for( const STEP& step : steps )
                {
                    const std::string& a = step.action;
                    IO::FILE_LOCK*     lock = locks[step.lock] ? &*locks[step.lock] : nullptr;
                    JSON               reply = JSON::object();

                    if( a == "new" )
                    {
                        locks[step.lock].emplace();
                    }
                    else if( a == "move_new" )
                    {
                        locks[step.lock].emplace( std::move( *locks[step.from] ) );
                    }
                    else if( a == "acquire" )
                    {
                        bool created = false;
                        reply["returned"] = static_cast<int>( lock->Acquire( step.path, created ) );
                        reply["created"] = created;
                    }
                    else if( a == "inspect" )
                    {
                        bool held = false;
                        reply["returned"] = lock->OpenForInspect( step.path, held );
                        reply["held"] = held;
                    }
                    else if( a == "is_open" )
                    {
                        reply["returned"] = lock->IsOpen();
                    }
                    else if( a == "read_all" )
                    {
                        std::string contents = step.data;
                        reply["returned"] = lock->ReadAll( contents );
                        reply["contents"] = FAKES::HexOf( contents.data(), contents.size() );
                    }
                    else if( a == "rewrite" )
                    {
                        reply["returned"] = lock->Rewrite( step.data );
                    }
                    else if( a == "release" )
                    {
                        lock->Release();
                    }
                    else if( a == "move_assign" )
                    {
                        *lock = std::move( *locks[step.from] );
                    }
                    else if( a == "move_assign_self" )
                    {
                        // Through a reference, so the self-move is not diagnosed at compile time.
                        IO::FILE_LOCK& self = *lock;
                        *lock = std::move( self );
                    }
                    else
                    {
                        locks[step.lock].reset();
                    }

                    JSON members = JSON::array();

                    for( const std::optional<IO::FILE_LOCK>& each : locks )
                        members.push_back( each ? lockMembers( *each ) : JSON( nullptr ) );

                    reply["locks"] = members;
                    out.push_back( reply );
                }

                // The locks still alive are destroyed in reverse slot order, as the array is.
                for( size_t i = LOCK_SLOTS; i-- > 0; )
                    locks[i].reset();

                return JSON{ { "steps", out } };
            } );
}


JSON run( const JSON& aInput )
{
    FAKES::CheckKeys( aInput, { "op", "args", "host" }, "input" );
    const std::string op = FAKES::ReadText( aInput.at( "op" ), "op" );
    const JSON&       args = aInput.at( "args" );
    const JSON&       host = aInput.at( "host" );

    if( op == "make_sibling_temp_path" )
        return makeSiblingTempPath( args, host );
    if( op == "open_unique_sibling_temp_file" )
        return openUniqueSiblingTempFile( args, host );
    if( op == "resolve_symlink_target" )
        return onePath( args, host, "path", false );
    if( op == "flush_directory" )
        return onePath( args, host, "dir", true );
    if( op == "atomic_rename" )
        return twoPaths( args, host, "src", "dst", IO::AtomicRename );
    if( op == "commit_temp_file" )
        return twoPaths( args, host, "temp", "target", IO::CommitTempFile );
    if( op == "atomic_write_file" )
        return atomicWriteFile( args, host );
    if( op == "mapped_file" )
        return mappedFile( args, host );
    if( op == "file_lock" )
        return fileLock( args, host );

    FAKES::Refuse( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterKiplatformOsCommonUiP001( REGISTRY& aRegistry )
{
    aRegistry.Add( OS_COMMON_UI_UNIT, "libs/kiplatform/os/common/io.cpp", run );
}
} // namespace oracle
