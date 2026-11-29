// SPDX-License-Identifier: GPL-3.0-or-later
//
// The pinned kinng.cpp's side of a recorded coverage gap of libs.kinng.src.application.ui.p001
// (port/findings/kinng-src-p001-port.md, "Coverage gap"); not a corpus case and no golden.
//
// A callback target with an observable destructor clears itself from inside its own call, then
// replies B touching only globals. C++ destroys the stored target inside SetCallback's
// assignment, so its destructor's Reply( "D" ) comes first, B overwrites it, and listenThread
// sends B. The Rust port drops the cleared target only when its call returns and sends D
// (rust/kicad-kinng/tests/threads.rs asserts that). This test fixes the C++ order against the
// unchanged pinned source, so the difference stays visible.

#include "kinng_recorded.h"

#include <cstdio>
#include <string>
#include <vector>

namespace
{
oracle_kinng::DRIVER* driver = nullptr;

// False while the target is installed and copied, so only the destruction SetCallback causes
// replies.
bool armed = false;

struct TARGET
{
    ~TARGET()
    {
        if( armed )
        {
            armed = false;
            driver->ReplyFromListener( "D" );
        }
    }

    void operator()( std::string* ) const
    {
        armed = true;
        driver->SetCallbackFromListener( nullptr );
        // Only globals from here on: nothing of the destroyed target is used.
        driver->ReplyFromListener( "B" );
    }
};
} // namespace


int main()
{
    oracle_kinng::HOST_SCRIPT script;
    script.open = { { 0, 1 } };
    script.create = { { 0, 2 } };
    script.setMs = { 0 };
    script.start = { 0 };
    script.send = { 0 };
    script.close = { 0 };

    oracle_kinng::DRIVER server( "ipc:///tmp/kicad/api.sock", script );
    driver = &server;
    server.SetCallback( TARGET{} );

    if( !server.Start() )
    {
        std::fprintf( stderr, "Start failed\n" );
        return 1;
    }

    oracle_kinng::RECV_REPLY request;
    request.hasData = true;
    request.data = "one";
    request.size = 3;

    if( !server.Deliver( request ) )
    {
        std::fprintf( stderr, "the listener was not in nng_recv\n" );
        return 1;
    }

    oracle_kinng::RECV_REPLY timeout;
    timeout.ret = 5; // NNG_ETIMEDOUT
    server.Stop( { timeout } );

    nlohmann::json events = server.TakeEvents();
    std::vector<std::string> sent;

    for( const nlohmann::json& event : events )
    {
        if( event.value( "call", "" ) == "nng_send" )
            sent.push_back( event.value( "data", "" ) );
    }

    // "42" is the hex of "B": the reply written after the destructor's "D" (44). armed is
    // false only if the destructor ran.
    if( sent != std::vector<std::string>{ "42" } || armed )
    {
        std::fprintf( stderr, "expected the destructor to run and one nng_send of B (42): %s\n",
                      events.dump().c_str() );
        return 1;
    }

    std::printf( "C++ sends B (42): %s\n", events.dump().c_str() );
    return 0;
}
