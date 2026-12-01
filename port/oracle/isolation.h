// SPDX-License-Identifier: GPL-3.0-or-later
// Request isolation for adapters whose requests reach process-wide reference state.
//
// KiCad registers classes, properties and enum maps with function-local singletons during static
// initialisation (PROPERTY_MANAGER::Instance(), ENUM_MAP<T>::Instance()), and the oracle keeps
// those genuine initialisers. A request that may change such a singleton runs through
// RunIsolated: in a forked child of the oracle process, so it starts from the parent's state (the
// post-static-initialisation baseline, plus anything the adapter fixed at registration) and
// whatever it registers ends with the child. Every request in the parent therefore sees the same
// baseline, whatever ran before it.
//
// The child reports its outcome over a pipe as one JSON object and exits with _exit (no static
// destructors, no atexit handlers, so it never disturbs the parent's state or output). The parent
// rethrows the outcome exactly as the dispatcher would have seen it in-process: a result, an
// UNPORTED deferral, an invalid_input refusal or an execution_error. Fail-closed: a child that is
// killed by a signal, exits nonzero, or writes anything but one well-formed outcome is a harness
// failure (std::runtime_error, an execution_error reply), never a result or a deferral.
#pragma once

#include "registry.h"
#include <cerrno>
#include <cmath>
#include <cstdio>
#include <functional>
#include <iostream>
#include <stdexcept>
#include <string>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

namespace oracle
{
namespace isolation_detail
{
/// Whether every number in aValue is finite (the dispatcher refuses non-finite results, and a
/// dump would silently write them as null).
inline bool Finite( const JSON& aValue )
{
    if( aValue.is_number_float() )
        return std::isfinite( aValue.get<double>() );

    if( aValue.is_structured() )
    {
        for( const JSON& item : aValue )
        {
            if( !Finite( item ) )
                return false;
        }
    }

    return true;
}


inline void WriteAll( int aFd, const std::string& aText )
{
    size_t done = 0;

    while( done < aText.size() )
    {
        const ssize_t n = write( aFd, aText.data() + done, aText.size() - done );

        if( n < 0 && errno == EINTR )
            continue;

        if( n <= 0 )
            _exit( 5 );

        done += static_cast<size_t>( n );
    }
}


inline std::string ReadAll( int aFd )
{
    std::string text;
    char        buffer[4096];

    for( ;; )
    {
        const ssize_t n = read( aFd, buffer, sizeof( buffer ) );

        if( n < 0 && errno == EINTR )
            continue;

        if( n < 0 )
            throw std::runtime_error( "isolated request: reading the child's outcome failed" );

        if( n == 0 )
            return text;

        text.append( buffer, static_cast<size_t>( n ) );
    }
}


/// The child: run aRequest, write its outcome, and leave without running any destructor.
[[noreturn]] inline void RunChild( int aFd, const std::function<JSON()>& aRequest )
{
    std::string text;

    try
    {
        JSON outcome;

        try
        {
            JSON result = aRequest();

            if( !Finite( result ) )
                outcome = JSON{ { "execution_error", "non-finite shim result" } };
            else
                outcome = JSON{ { "result", std::move( result ) } };
        }
        catch( const UNPORTED& error )
        {
            outcome = JSON{ { "unported", JSON{ { "upstream", error.upstream }, { "unit", error.unit } } } };
        }
        catch( const std::invalid_argument& error )
        {
            outcome = JSON{ { "invalid_input", error.what() } };
        }
        catch( const JSON::exception& error )
        {
            outcome = JSON{ { "invalid_input", error.what() } };
        }
        catch( const std::exception& error )
        {
            outcome = JSON{ { "execution_error", error.what() } };
        }

        try
        {
            text = outcome.dump();
        }
        catch( const JSON::exception& )
        {
            text = JSON{ { "execution_error", "invalid JSON shim result" } }.dump();
        }
    }
    catch( ... )
    {
        _exit( 4 );
    }

    // Anything the request wrote to stdout stays visible in the protocol stream (and so fails
    // the comparison), exactly as it would without isolation.
    std::cout.flush();
    std::cerr.flush();
    std::fflush( nullptr );
    WriteAll( aFd, text );
    close( aFd );
    _exit( 0 );
}
} // namespace isolation_detail


/// Runs aRequest in a forked child of this process and returns (or rethrows) its outcome.
inline JSON RunIsolated( const std::function<JSON()>& aRequest )
{
    int fds[2];

    if( pipe( fds ) != 0 )
        throw std::runtime_error( "isolated request: pipe failed" );

    // Nothing buffered in the parent may be written twice.
    std::cout.flush();
    std::cerr.flush();
    std::fflush( nullptr );
    const pid_t pid = fork();

    if( pid < 0 )
    {
        close( fds[0] );
        close( fds[1] );
        throw std::runtime_error( "isolated request: fork failed" );
    }

    if( pid == 0 )
    {
        close( fds[0] );
        isolation_detail::RunChild( fds[1], aRequest );
    }

    close( fds[1] );
    std::string text;

    try
    {
        text = isolation_detail::ReadAll( fds[0] );
    }
    catch( ... )
    {
        close( fds[0] );
        waitpid( pid, nullptr, 0 );
        throw;
    }

    close( fds[0] );
    int status = 0;

    while( waitpid( pid, &status, 0 ) < 0 )
    {
        if( errno != EINTR )
            throw std::runtime_error( "isolated request: waiting for the child failed" );
    }

    if( WIFSIGNALED( status ) )
    {
        throw std::runtime_error( "isolated request: child killed by signal "
                                  + std::to_string( WTERMSIG( status ) ) );
    }

    if( !WIFEXITED( status ) || WEXITSTATUS( status ) != 0 )
    {
        throw std::runtime_error( "isolated request: child exited with status "
                                  + std::to_string( WIFEXITED( status ) ? WEXITSTATUS( status ) : -1 ) );
    }

    JSON outcome;

    try
    {
        outcome = JSON::parse( text );
    }
    catch( const JSON::exception& )
    {
        throw std::runtime_error( "isolated request: malformed child outcome" );
    }

    if( !outcome.is_object() || outcome.size() != 1 )
        throw std::runtime_error( "isolated request: malformed child outcome" );

    if( outcome.contains( "result" ) )
        return outcome.at( "result" );

    if( outcome.contains( "unported" ) )
    {
        const JSON& deferral = outcome.at( "unported" );

        if( deferral.is_object() && deferral.size() == 2 && deferral.contains( "upstream" )
            && deferral.contains( "unit" ) && deferral.at( "upstream" ).is_string()
            && deferral.at( "unit" ).is_string() )
        {
            throw UNPORTED( deferral.at( "upstream" ).get<std::string>(),
                            deferral.at( "unit" ).get<std::string>() );
        }
    }
    else if( outcome.contains( "invalid_input" ) && outcome.at( "invalid_input" ).is_string() )
    {
        throw std::invalid_argument( outcome.at( "invalid_input" ).get<std::string>() );
    }
    else if( outcome.contains( "execution_error" ) && outcome.at( "execution_error" ).is_string() )
    {
        throw std::runtime_error( outcome.at( "execution_error" ).get<std::string>() );
    }

    throw std::runtime_error( "isolated request: malformed child outcome" );
}
} // namespace oracle
