// SPDX-License-Identifier: GPL-3.0-or-later
// The pinned libs/kinng class, compiled unchanged in kinng_recorded.cpp against recording nng and
// wxLogTrace functions, and read-only access to its private members for the adapters.
#pragma once

#include <kinng.h>
#include <string>

namespace oracle_kinng
{
/// Every member of a KINNG_REQUEST_SERVER.
struct MEMBERS
{
    bool        joinable;      ///< m_thread.joinable()
    bool        shutdown;      ///< m_shutdown.load()
    std::string socketUrl;     ///< m_socketUrl
    bool        callbackSet;   ///< static_cast<bool>( m_callback )
    std::string sharedMessage; ///< m_sharedMessage
    std::string pendingReply;  ///< m_pendingReply
    bool        hasReply;      ///< m_hasReply
};

MEMBERS Members( KINNG_REQUEST_SERVER& aServer );

/// m_callback( aMessage ) when the callback is set (a probe: KiCad calls it only from the
/// listener); returns whether it was.
bool InvokeCallback( KINNG_REQUEST_SERVER& aServer, std::string* aMessage );
} // namespace oracle_kinng
