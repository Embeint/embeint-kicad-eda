// SPDX-License-Identifier: GPL-3.0-or-later
// Compile the pinned libs/kinng/src/kinng.cpp, unchanged, in this translation unit. KiCad's code
// calls eight nng functions and wxLogTrace. No socket may be opened here, and nng's behaviour is
// not KiCad's, so the nng declarations (from the system libnng-dev headers, which also supply
// NNG_ETIMEDOUT, NNG_FLAG_ALLOC and NNG_OPT_RECVTIMEO) are renamed to recording functions
// defined below, and wxLogTrace to a recorder of its mask and the message KiCad formats.
// Nothing of libnng is linked; the live workflow checks no nng_* symbol is referenced.
#define nng_rep0_open oracle_kinng_nng_rep0_open
#define nng_listener_create oracle_kinng_nng_listener_create
#define nng_socket_set_ms oracle_kinng_nng_socket_set_ms
#define nng_listener_start oracle_kinng_nng_listener_start
#define nng_recv oracle_kinng_nng_recv
#define nng_free oracle_kinng_nng_free
#define nng_send oracle_kinng_nng_send
#define nng_close oracle_kinng_nng_close
#include <nng/nng.h>
#include <nng/protocol/reqrep0/rep.h>
#include <wx/log.h>
#include <wx/string.h>

namespace oracle_kinng
{
void Trace( const wxChar* aMask, const wxString& aMessage );
}

#undef wxLogTrace
#define wxLogTrace( aMask, aMessage ) ::oracle_kinng::Trace( aMask, aMessage )
#include <kinng.cpp>
#undef wxLogTrace
#undef nng_rep0_open
#undef nng_listener_create
#undef nng_socket_set_ms
#undef nng_listener_start
#undef nng_recv
#undef nng_free
#undef nng_send
#undef nng_close

#include "kinng_recorded.h"

#include <atomic>
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <thread>

namespace
{
// Read access to the private members through explicit instantiation, which ignores access.
template <typename Tag, typename Tag::Type Member>
struct Access
{
    friend typename Tag::Type Get( Tag ) { return Member; }
};

struct ThreadTag
{
    using Type = std::thread KINNG_REQUEST_SERVER::*;
    friend Type Get( ThreadTag );
};
struct ShutdownTag
{
    using Type = std::atomic<bool> KINNG_REQUEST_SERVER::*;
    friend Type Get( ShutdownTag );
};
struct UrlTag
{
    using Type = std::string KINNG_REQUEST_SERVER::*;
    friend Type Get( UrlTag );
};
struct CallbackTag
{
    using Type = std::function<void( std::string* )> KINNG_REQUEST_SERVER::*;
    friend Type Get( CallbackTag );
};
struct SharedTag
{
    using Type = std::string KINNG_REQUEST_SERVER::*;
    friend Type Get( SharedTag );
};
struct PendingTag
{
    using Type = std::string KINNG_REQUEST_SERVER::*;
    friend Type Get( PendingTag );
};
struct HasReplyTag
{
    using Type = bool KINNG_REQUEST_SERVER::*;
    friend Type Get( HasReplyTag );
};

template struct Access<ThreadTag, &KINNG_REQUEST_SERVER::m_thread>;
template struct Access<ShutdownTag, &KINNG_REQUEST_SERVER::m_shutdown>;
template struct Access<UrlTag, &KINNG_REQUEST_SERVER::m_socketUrl>;
template struct Access<CallbackTag, &KINNG_REQUEST_SERVER::m_callback>;
template struct Access<SharedTag, &KINNG_REQUEST_SERVER::m_sharedMessage>;
template struct Access<PendingTag, &KINNG_REQUEST_SERVER::m_pendingReply>;
template struct Access<HasReplyTag, &KINNG_REQUEST_SERVER::m_hasReply>;


[[noreturn]] void undriven( const char* aCall )
{
    // The header adapter never starts a listener, so no recorder may run.
    std::fprintf( stderr, "kinng oracle: %s called with no listener driver\n", aCall );
    std::abort();
}
} // namespace


namespace oracle_kinng
{
MEMBERS Members( KINNG_REQUEST_SERVER& aServer )
{
    return { ( aServer.*Get( ThreadTag{} ) ).joinable(),
             ( aServer.*Get( ShutdownTag{} ) ).load(),
             aServer.*Get( UrlTag{} ),
             static_cast<bool>( aServer.*Get( CallbackTag{} ) ),
             aServer.*Get( SharedTag{} ),
             aServer.*Get( PendingTag{} ),
             aServer.*Get( HasReplyTag{} ) };
}


bool InvokeCallback( KINNG_REQUEST_SERVER& aServer, std::string* aMessage )
{
    std::function<void( std::string* )>& callback = aServer.*Get( CallbackTag{} );

    if( !callback )
        return false;

    callback( aMessage );
    return true;
}


void Trace( const wxChar*, const wxString& )
{
    undriven( "wxLogTrace" );
}
} // namespace oracle_kinng


extern "C" {
int oracle_kinng_nng_rep0_open( nng_socket* )
{
    undriven( "nng_rep0_open" );
}

int oracle_kinng_nng_listener_create( nng_listener*, nng_socket, const char* )
{
    undriven( "nng_listener_create" );
}

int oracle_kinng_nng_socket_set_ms( nng_socket, const char*, nng_duration )
{
    undriven( "nng_socket_set_ms" );
}

int oracle_kinng_nng_listener_start( nng_listener, int )
{
    undriven( "nng_listener_start" );
}

int oracle_kinng_nng_recv( nng_socket, void*, size_t*, int )
{
    undriven( "nng_recv" );
}

void oracle_kinng_nng_free( void*, size_t )
{
    undriven( "nng_free" );
}

int oracle_kinng_nng_send( nng_socket, void*, size_t, int )
{
    undriven( "nng_send" );
}

int oracle_kinng_nng_close( nng_socket )
{
    undriven( "nng_close" );
}
}
