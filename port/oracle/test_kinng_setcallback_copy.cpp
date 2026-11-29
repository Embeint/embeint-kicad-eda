// SPDX-License-Identifier: GPL-3.0-or-later
//
// The pinned kinng.h's side of a recorded coverage gap of libs.kinng.include.application.pure.p001
// (port/findings/kinng-include-p001-port.md, "Coverage gap"); not a corpus case and no golden.
//
// SetCallback( std::function<void(std::string*)> aFunc ) { m_callback = aFunc; } takes the
// function by value and copies its target into m_callback, so the parameter's target is
// destroyed when the call ends. An installed plain-function-pointer callback replies B and then
// installs a copyable target whose destructor replies D; a guard lets the destructor reply only
// while that SetCallback runs. C++ destroys the parameter's copy at the call boundary, so D
// overwrites B in m_pendingReply, which the listener would send. The Rust port moves the target
// into storage, copies and destroys nothing, and leaves B (rust/kicad-kinng/tests/set_callback.rs
// asserts that). This test fixes the C++ outcome against the unchanged pinned header, so the
// difference stays visible. The callback is called through the adapters' probe, standing in for
// the listener (kinng.cpp's, another unit); nothing else of the server runs.

#include "kinng_recorded.h"

#include <cstdio>
#include <functional>
#include <string>

namespace
{
KINNG_REQUEST_SERVER* server = nullptr;

// True only while the replacement's SetCallback runs: its destructor replies once then.
bool armed = false;

// Copies of the replacement's target made while armed.
int copies = 0;

struct COPYABLE
{
    COPYABLE() = default;

    COPYABLE( const COPYABLE& )
    {
        if( armed )
            ++copies;
    }

    ~COPYABLE()
    {
        if( armed )
        {
            armed = false;
            server->Reply( "D" );
        }
    }

    void operator()( std::string* ) const {}
};


// The initially installed plain function pointer. Replacing it while it runs destroys nothing it
// uses (the defined self-replace of the source unit's corpus); it touches only globals.
void replyThenInstall( std::string* )
{
    server->Reply( "B" );

    // Built unarmed, so only what SetCallback itself copies and destroys can reply.
    std::function<void( std::string* )> replacement{ COPYABLE{} };

    armed = true;
    server->SetCallback( replacement );
    armed = false;
}
} // namespace


int main()
{
    KINNG_REQUEST_SERVER instance( "ipc:///tmp/kicad/api.sock" );
    server = &instance;
    instance.SetCallback( &replyThenInstall );

    std::string message = "one";

    if( !oracle_kinng::InvokeCallback( instance, &message ) )
    {
        std::fprintf( stderr, "the callback was not set\n" );
        return 1;
    }

    oracle_kinng::MEMBERS members = oracle_kinng::Members( instance );

    // The destructor of a copy SetCallback made replied D after B. copies counts at least the
    // parameter's target (or m_callback's); the exact count is libstdc++'s.
    if( members.pendingReply != "D" || !members.hasReply || !members.callbackSet || copies < 1 )
    {
        std::fprintf( stderr,
                      "expected D after B from SetCallback's copy: pending '%s', has %d, set %d, "
                      "copies %d\n",
                      members.pendingReply.c_str(), members.hasReply, members.callbackSet, copies );
        return 1;
    }

    std::printf( "C++ leaves D for the listener (%d copies while armed)\n", copies );
    return 0;
}
