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
#include <thread>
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

/// A point of a listener stretch where a barrier can hold the listener thread, in the order it
/// passes them.
enum class HOLD_AT
{
    STARTED,      ///< in wxLogTrace( "... listener has started" ), before the first m_shutdown test
    RECV,         ///< in nng_recv once it has its result, before it returns
    IN_CALLBACK,  ///< in the callback after it records the message, before its own Reply
    CALLBACK_END, ///< at the end of the callback; the listener locks m_mutex next
    SEND,         ///< in nng_send, with m_mutex held by the listener
    UNLOCKED      ///< just after the listener unlocks m_mutex, before the m_shutdown test
};

const char* PointName( HOLD_AT aPoint );

/// What another thread does while the listener is held: Reply( data ), or Stop().
struct OP
{
    bool        stop = false;
    std::string data;
};

/// Hold the listener at a point and run operations from other threads there.
struct BARRIER
{
    HOLD_AT         at;
    std::vector<OP> ops;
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
/// fixed. A step's barriers hold the listener at their points on the way; their operations run
/// on other threads (Reply on the driver thread, or on a helper when the listener holds
/// m_mutex; Stop on a helper, which joins) before the listener is released. One driver exists
/// at a time.
class DRIVER
{
public:
    DRIVER( const std::string& aUrl, HOST_SCRIPT aScript );
    ~DRIVER();

    bool     Start( std::vector<BARRIER> aDuring = {} );
    bool     Running();
    const std::string& SocketPath();
    /// Answers the pending nng_recv with aReply; false if the listener is not in nng_recv.
    bool     Deliver( const RECV_REPLY& aReply, std::vector<BARRIER> aDuring = {} );
    void     Reply( const std::string& aReply, std::vector<BARRIER> aDuring = {} );
    /// Holds the calling listener thread at aPoint if the step's next barrier is there.
    static void Hold( HOLD_AT aPoint );
    /// The point of the first barrier of the last step that was not reached, or null; clears
    /// the step's barriers.
    const char* TakeUnreached();
    void     SetCallback( std::function<void( std::string* )> aCallback );
    /// SetCallback() called by the running callback on the listener thread, through the server
    /// the listener runs in (still valid while ~KINNG_REQUEST_SERVER's Stop() joins).
    void     SetCallbackFromListener( std::function<void( std::string* )> aCallback );
    /// Reply() called by a callback on the listener thread (no rescheduling; its unlock of
    /// m_mutex is the callback's, not the listener loop's).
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
    void     setBarriers( std::vector<BARRIER> aDuring );
    void     runBarrier( const BARRIER& aBarrier );
    void     joinHelpers();

    std::unique_ptr<KINNG_REQUEST_SERVER> m_server;
    HOST_SCRIPT                           m_script;
    LISTENER                              m_state = LISTENER::NONE;
    std::thread                           m_stopHelper;  ///< a barrier's Stop(), joining
    std::thread                           m_replyHelper; ///< a barrier's Reply() blocked on m_mutex
};
} // namespace oracle_kinng
