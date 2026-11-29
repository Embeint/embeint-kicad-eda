// SPDX-License-Identifier: GPL-3.0-or-later
// The pinned libs/kinng class, compiled unchanged in kinng_recorded.cpp against recording nng and
// wxLogTrace functions, read-only access to its private members, and the scenario driver that
// runs a genuine KINNG_REQUEST_SERVER and its genuine listener thread on a deterministic schedule.
#pragma once

#include <kinng.h>
#include <nlohmann/json.hpp>

#include <cstddef>
#include <cstdint>
#include <deque>
#include <functional>
#include <memory>
#include <string>
#include <utility>
#include <vector>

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

/// One scripted nng_recv result: the return value, the buffer it writes (or none) and the size.
struct RECV_REPLY
{
    int         ret = 0;
    bool        hasData = false;
    std::string data;
    size_t      size = 0;
};

/// The scripted results of the other nng calls, consumed in call order.
struct HOST_SCRIPT
{
    std::deque<std::pair<int, uint32_t>> open;   ///< nng_rep0_open: return value, socket id
    std::deque<std::pair<int, uint32_t>> create; ///< nng_listener_create: return, listener id
    std::deque<int>                      setMs;
    std::deque<int>                      start;
    std::deque<int>                      send;
    std::deque<int>                      close;
};

/// Where the listener thread is blocked after a step.
enum class LISTENER
{
    NONE,   ///< no joinable thread
    RECV,   ///< blocked in nng_recv
    WAIT,   ///< waiting on m_replyReady
    EXITED  ///< listenThread() returned; the thread is still joinable
};

/// Runs one scenario. Every listener event (nng call, trace, callback) is recorded in order.
/// After each step the listener is let run until it blocks again, so what each step records is
/// fixed. One driver exists at a time.
class DRIVER
{
public:
    DRIVER( const std::string& aUrl, HOST_SCRIPT aScript );
    ~DRIVER();

    bool     Start();
    bool     Running();
    const std::string& SocketPath();
    /// Answers the pending nng_recv with aReply; false if the listener is not in nng_recv.
    bool     Deliver( const RECV_REPLY& aReply );
    void     Reply( const std::string& aReply );
    void     SetCallback( std::function<void( std::string* )> aCallback );
    /// Reply() called by a callback on the listener thread (no rescheduling).
    void     ReplyFromListener( const std::string& aReply );
    /// Stop(), answering any nng_recv the listener makes after m_shutdown is set from
    /// aReplies; returns how many were not used.
    size_t   Stop( std::deque<RECV_REPLY> aReplies );
    /// Destroys the server (~KINNG_REQUEST_SERVER) the same way.
    size_t   Destroy( std::deque<RECV_REPLY> aReplies );

    LISTENER State() const { return m_state; }

    /// Appends a callback event (called on the listener thread).
    void Record( nlohmann::json aEvent );
    /// The events recorded since the last call.
    nlohmann::json TakeEvents();
    /// The first nng call whose script was exhausted, or empty.
    std::string Exhausted();
    const HOST_SCRIPT& Remaining() const { return m_script; }

private:
    friend struct DRIVER_ACCESS;
    size_t   stopWith( std::deque<RECV_REPLY> aReplies, bool aDestroy );
    LISTENER settle( bool aAllowWait );

    std::unique_ptr<KINNG_REQUEST_SERVER> m_server;
    HOST_SCRIPT                           m_script;
    LISTENER                              m_state = LISTENER::NONE;
};
} // namespace oracle_kinng
