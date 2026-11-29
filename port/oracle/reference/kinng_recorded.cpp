// SPDX-License-Identifier: GPL-3.0-or-later
// Compile the pinned libs/kinng/src/kinng.cpp, unchanged, in this translation unit. KiCad's code
// calls eight nng functions and wxLogTrace. No socket may be opened here, and nng's behaviour is
// not KiCad's, so the nng declarations (from the system libnng-dev headers, which also supply
// NNG_ETIMEDOUT, NNG_FLAG_ALLOC, NNG_OPT_RECVTIMEO and NNG_ECLOSED) are renamed to recording
// functions defined below, and wxLogTrace to a recorder of its mask and the message KiCad formats.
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
#include <chrono>
#include <condition_variable>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <map>
#include <mutex>
#include <iterator>
#include <optional>
#include <pthread.h>
#include <thread>

namespace
{
using JSON = nlohmann::json;

/// The running scenario's m_mutex, whose unlocks by the listener loop can hold the listener.
std::atomic<pthread_mutex_t*> g_watchedMutex{ nullptr };
/// Set on the listener thread by its first recorder call.
thread_local bool t_listener = false;
/// Set while the callback's own Reply runs on the listener thread.
thread_local bool t_callbackReply = false;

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
struct ReadyTag
{
    using Type = std::condition_variable KINNG_REQUEST_SERVER::*;
    friend Type Get( ReadyTag );
};
struct MutexTag
{
    using Type = std::mutex KINNG_REQUEST_SERVER::*;
    friend Type Get( MutexTag );
};

template struct Access<ThreadTag, &KINNG_REQUEST_SERVER::m_thread>;
template struct Access<ShutdownTag, &KINNG_REQUEST_SERVER::m_shutdown>;
template struct Access<UrlTag, &KINNG_REQUEST_SERVER::m_socketUrl>;
template struct Access<CallbackTag, &KINNG_REQUEST_SERVER::m_callback>;
template struct Access<SharedTag, &KINNG_REQUEST_SERVER::m_sharedMessage>;
template struct Access<PendingTag, &KINNG_REQUEST_SERVER::m_pendingReply>;
template struct Access<HasReplyTag, &KINNG_REQUEST_SERVER::m_hasReply>;
template struct Access<ReadyTag, &KINNG_REQUEST_SERVER::m_replyReady>;
template struct Access<MutexTag, &KINNG_REQUEST_SERVER::m_mutex>;


/// Everything the recorders and the driver share. The recorders run on the listener thread.
struct SHARED
{
    std::mutex              mutex;
    std::condition_variable changed;

    oracle_kinng::HOST_SCRIPT* script = nullptr;
    KINNG_REQUEST_SERVER*      server = nullptr;

    bool atGate = false;  ///< the listener is blocked in nng_recv
    bool exited = false;  ///< the listener thread has finished

    std::optional<oracle_kinng::RECV_REPLY> release;  ///< the pending nng_recv's answer
    bool                                    stopping = false;
    std::deque<oracle_kinng::RECV_REPLY>    stopReplies;

    JSON                  events = JSON::array();
    std::string           exhausted;
    std::map<void*, int>  buffers;
    int                   nextBuffer = 0;

    std::deque<oracle_kinng::BARRIER>     barriers; ///< the step's barriers; only the first holds
    std::optional<oracle_kinng::HOLD_AT>  held;     ///< where the listener is held, if it is
};

SHARED g_shared;


[[noreturn]] void undriven( const char* aCall )
{
    std::fprintf( stderr, "kinng oracle: %s called with no scenario driver\n", aCall );
    std::abort();
}


std::string hex( const char* aBytes, size_t aSize )
{
    static const char digits[] = "0123456789abcdef";
    std::string       text;

    for( size_t i = 0; i < aSize; ++i )
    {
        const unsigned char byte = static_cast<unsigned char>( aBytes[i] );
        text.push_back( digits[byte >> 4] );
        text.push_back( digits[byte & 15] );
    }

    return text;
}


/// Marks the listener thread finished when it exits (thread-local destructors run after the
/// thread function returns and before join completes).
struct EXIT_GUARD
{
    ~EXIT_GUARD()
    {
        std::lock_guard<std::mutex> lock( g_shared.mutex );
        g_shared.exited = true;
        g_shared.changed.notify_all();
    }
};


/// Called first by every recorder: requires a driver and arms the exit guard on this thread.
void enterListener( const char* aCall )
{
    if( !g_shared.script )
        undriven( aCall );

    thread_local EXIT_GUARD guard;
    (void) guard;
    t_listener = true;
}


/// The scripted value of a call, or NNG_ECLOSED once its script is exhausted (the case fails).
template <typename T>
T next( std::deque<T>& aScript, const char* aCall, T aExhausted )
{
    if( aScript.empty() )
    {
        if( g_shared.exhausted.empty() )
            g_shared.exhausted = aCall;

        return aExhausted;
    }

    T value = aScript.front();
    aScript.pop_front();
    return value;
}


void record( JSON aEvent )
{
    g_shared.events.push_back( std::move( aEvent ) );
}


bool shutdownSet()
{
    return ( g_shared.server->*Get( ShutdownTag{} ) ).load();
}


/// Waiters on m_replyReady: glibc counts each in __wrefs in steps of 8, incremented when the
/// waiter enters pthread_cond_wait (it has then passed the predicate and the m_callback test).
unsigned replyWaiters( KINNG_REQUEST_SERVER& aServer )
{
    pthread_cond_t* cond = ( aServer.*Get( ReadyTag{} ) ).native_handle();
    return __atomic_load_n( &cond->__data.__wrefs, __ATOMIC_SEQ_CST ) >> 3;
}


/// Whether a thread is blocked locking m_mutex: glibc's lock word is 2 once a locker has found
/// it held and waits (1 while held without waiters).
bool mutexContended( KINNG_REQUEST_SERVER& aServer )
{
    pthread_mutex_t* mutex = ( aServer.*Get( MutexTag{} ) ).native_handle();
    return __atomic_load_n( &mutex->__data.__lock, __ATOMIC_SEQ_CST ) > 1;
}


/// Polls aDone for at most 30 s (the listener is held, so it only waits for the operation the
/// driver started on another thread).
template <typename F>
void await( F aDone, const char* aWhat )
{
    const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds( 30 );

    while( !aDone() )
    {
        if( std::chrono::steady_clock::now() > deadline )
        {
            std::fprintf( stderr, "kinng oracle: %s did not happen within 30 s\n", aWhat );
            std::_Exit( 4 );
        }

        std::this_thread::sleep_for( std::chrono::milliseconds( 1 ) );
    }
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


const char* PointName( HOLD_AT aPoint )
{
    switch( aPoint )
    {
    case HOLD_AT::STARTED: return "started";
    case HOLD_AT::RECV: return "recv";
    case HOLD_AT::IN_CALLBACK: return "callback";
    case HOLD_AT::CALLBACK_END: return "callback_end";
    case HOLD_AT::SEND: return "send";
    case HOLD_AT::UNLOCKED: break;
    }

    return "unlocked";
}


void Trace( const wxChar* aMask, const wxString& aMessage )
{
    enterListener( "wxLogTrace" );

    {
        std::lock_guard<std::mutex> lock( g_shared.mutex );
        record( { { "call", "wxLogTrace" },
                  { "mask", std::string( wxString( aMask ).ToUTF8().data() ) },
                  { "message", std::string( aMessage.ToUTF8().data() ) } } );
    }

    if( aMessage == wxS( "KINNG_REQUEST_SERVER listener has started" ) )
        DRIVER::Hold( HOLD_AT::STARTED );
}


void DRIVER::Hold( HOLD_AT aPoint )
{
    std::unique_lock<std::mutex> lock( g_shared.mutex );

    if( g_shared.barriers.empty() || g_shared.barriers.front().at != aPoint )
        return;

    g_shared.held = aPoint;
    g_shared.changed.notify_all();
    g_shared.changed.wait( lock, [] { return !g_shared.held.has_value(); } );
}


DRIVER::DRIVER( const std::string& aUrl, HOST_SCRIPT aScript ) :
        m_server( std::make_unique<KINNG_REQUEST_SERVER>( aUrl ) ),
        m_script( std::move( aScript ) )
{
    std::lock_guard<std::mutex> lock( g_shared.mutex );

    if( g_shared.script )
        throw std::logic_error( "kinng: one scenario driver at a time" );

    g_shared.script = &m_script;
    g_shared.server = m_server.get();
    g_shared.atGate = false;
    g_shared.exited = false;
    g_shared.release.reset();
    g_shared.stopping = false;
    g_shared.stopReplies.clear();
    g_shared.events = JSON::array();
    g_shared.exhausted.clear();
    g_shared.buffers.clear();
    g_shared.nextBuffer = 0;
    g_watchedMutex.store( ( m_server.get()->*Get( MutexTag{} ) ).native_handle() );
}


DRIVER::~DRIVER()
{
    {
        std::lock_guard<std::mutex> lock( g_shared.mutex );
        g_shared.barriers.clear();
    }

    joinHelpers();

    // A scenario refused part-way: stop the listener; any nng_recv it still makes is answered
    // as exhausted.
    if( m_server )
        stopWith( {}, true );

    std::lock_guard<std::mutex> lock( g_shared.mutex );

    for( const auto& [buffer, index] : g_shared.buffers )
        std::free( buffer );

    g_shared.buffers.clear();
    g_shared.script = nullptr;
    g_shared.server = nullptr;
    g_watchedMutex.store( nullptr );
}


void DRIVER::setBarriers( std::vector<BARRIER> aDuring )
{
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    g_shared.barriers.assign( std::make_move_iterator( aDuring.begin() ),
                              std::make_move_iterator( aDuring.end() ) );
}


const char* DRIVER::TakeUnreached()
{
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    const char* point = g_shared.barriers.empty() ? nullptr
                                                  : PointName( g_shared.barriers.front().at );
    g_shared.barriers.clear();
    return point;
}


void DRIVER::runBarrier( const BARRIER& aBarrier )
{
    // A Reply blocked on m_mutex during nng_send has the mutex now: it completes first.
    if( aBarrier.at == HOLD_AT::UNLOCKED && m_replyHelper.joinable() )
        m_replyHelper.join();

    for( const OP& op : aBarrier.ops )
    {
        if( op.stop )
        {
            // Stop() on another thread: it sets m_shutdown under m_mutex, notifies and blocks in
            // join until the listener exits. Any nng_recv the listener still made would be
            // answered as exhausted.
            {
                std::lock_guard<std::mutex> lock( g_shared.mutex );
                g_shared.stopping = true;
                g_shared.stopReplies.clear();
            }

            m_stopHelper = std::thread( [this] { m_server->Stop(); } );
            await( [] { return shutdownSet(); }, "Stop() setting m_shutdown" );
        }
        else if( aBarrier.at == HOLD_AT::SEND )
        {
            // The listener holds m_mutex in nng_send: Reply() on another thread blocks on it.
            m_replyHelper = std::thread( [this, data = op.data] { m_server->Reply( data ); } );
            await( [this] { return mutexContended( *m_server ); }, "Reply() blocking on m_mutex" );
        }
        else
        {
            m_server->Reply( op.data );
        }
    }
}


void DRIVER::joinHelpers()
{
    if( m_replyHelper.joinable() )
        m_replyHelper.join();

    if( m_stopHelper.joinable() )
        m_stopHelper.join();
}


LISTENER DRIVER::settle( bool aAllowWait )
{
    const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds( 30 );
    std::unique_lock<std::mutex> lock( g_shared.mutex );

    // Ends the step once the helpers have returned (a blocked Reply returns once the listener
    // unlocks m_mutex; a Stop once the listener has exited).
    const auto finish = [&]( LISTENER aState )
    {
        lock.unlock();
        joinHelpers();
        return aState;
    };

    for( ;; )
    {
        if( g_shared.held )
        {
            BARRIER barrier = std::move( g_shared.barriers.front() );
            g_shared.barriers.pop_front();
            lock.unlock();
            runBarrier( barrier );
            lock.lock();
            g_shared.held.reset();
            g_shared.changed.notify_all();
            continue;
        }

        if( m_stopHelper.joinable() )
        {
            // m_thread belongs to the joining Stop() until it returns; the step ends when the
            // listener has exited.
            if( g_shared.exited )
            {
                g_shared.stopping = false;
                return finish( LISTENER::NONE );
            }
        }
        else
        {
            if( !( m_server.get()->*Get( ThreadTag{} ) ).joinable() )
                return finish( LISTENER::NONE );

            if( g_shared.exited )
                return finish( LISTENER::EXITED );

            if( g_shared.atGate )
                return finish( LISTENER::RECV );

            if( aAllowWait && replyWaiters( *m_server ) > 0 )
            {
                lock.unlock();
                joinHelpers();
                // The waiter released m_mutex inside the wait: taking it orders everything the
                // listener did before (its m_callback test included) before this thread's next
                // step.
                std::lock_guard<std::mutex> serverLock( m_server.get()->*Get( MutexTag{} ) );
                return LISTENER::WAIT;
            }
        }

        if( std::chrono::steady_clock::now() > deadline )
        {
            std::fprintf( stderr, "kinng oracle: the listener did not block within 30 s\n" );
            std::_Exit( 4 );
        }

        g_shared.changed.wait_for( lock, std::chrono::milliseconds( 1 ) );
    }
}


bool DRIVER::Start( std::vector<BARRIER> aDuring )
{
    const bool wasJoinable = ( m_server.get()->*Get( ThreadTag{} ) ).joinable();
    setBarriers( std::move( aDuring ) );

    if( !wasJoinable )
    {
        std::lock_guard<std::mutex> lock( g_shared.mutex );
        g_shared.atGate = false;
        g_shared.exited = false;
    }

    const bool started = m_server->Start();

    if( !wasJoinable )
        m_state = settle( true );

    return started;
}


bool DRIVER::Running()
{
    return m_server->Running();
}


const std::string& DRIVER::SocketPath()
{
    return m_server->SocketPath();
}


bool DRIVER::Deliver( const RECV_REPLY& aReply, std::vector<BARRIER> aDuring )
{
    if( m_state != LISTENER::RECV )
        return false;

    setBarriers( std::move( aDuring ) );

    {
        std::unique_lock<std::mutex> lock( g_shared.mutex );
        g_shared.release = aReply;
        g_shared.changed.notify_all();
        g_shared.changed.wait( lock, [] { return !g_shared.release.has_value(); } );
    }

    m_state = settle( true );
    return true;
}


void DRIVER::Reply( const std::string& aReply, std::vector<BARRIER> aDuring )
{
    setBarriers( std::move( aDuring ) );
    m_server->Reply( aReply );

    // A waiting listener wakes, sends and blocks in its next nng_recv; anywhere else it does
    // not move.
    if( m_state == LISTENER::WAIT )
        m_state = settle( false );
}


void DRIVER::ReplyFromListener( const std::string& aReply )
{
    t_callbackReply = true;
    g_shared.server->Reply( aReply );
    t_callbackReply = false;
}


void DRIVER::SetCallback( std::function<void( std::string* )> aCallback )
{
    m_server->SetCallback( std::move( aCallback ) );
}


void DRIVER::SetCallbackFromListener( std::function<void( std::string* )> aCallback )
{
    g_shared.server->SetCallback( std::move( aCallback ) );
}


size_t DRIVER::stopWith( std::deque<RECV_REPLY> aReplies, bool aDestroy )
{
    {
        std::lock_guard<std::mutex> lock( g_shared.mutex );
        g_shared.stopping = true;
        g_shared.stopReplies = std::move( aReplies );
        g_shared.changed.notify_all();
    }

    if( aDestroy )
        m_server.reset();
    else
        m_server->Stop();

    std::lock_guard<std::mutex> lock( g_shared.mutex );
    const size_t unused = g_shared.stopReplies.size();
    g_shared.stopping = false;
    g_shared.stopReplies.clear();
    g_shared.server = m_server.get();
    m_state = LISTENER::NONE;
    return unused;
}


size_t DRIVER::Stop( std::deque<RECV_REPLY> aReplies )
{
    return stopWith( std::move( aReplies ), false );
}


size_t DRIVER::Destroy( std::deque<RECV_REPLY> aReplies )
{
    return stopWith( std::move( aReplies ), true );
}


void DRIVER::Record( JSON aEvent )
{
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    record( std::move( aEvent ) );
}


JSON DRIVER::TakeEvents()
{
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    JSON events = std::move( g_shared.events );
    g_shared.events = JSON::array();
    return events;
}


std::string DRIVER::Exhausted()
{
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    return g_shared.exhausted;
}
} // namespace oracle_kinng


// The listener loop's unlock of m_mutex (the end of the loop body, or the `break` on
// shutdown) can hold it before its next m_shutdown test. kinng.cpp's std::mutex::unlock calls
// pthread_mutex_unlock, so it is interposed here: every call goes to glibc's implementation
// (__pthread_mutex_unlock, the same function), and only an unlock of the scenario's m_mutex on
// the listener thread outside the callback's Reply then offers the UNLOCKED barrier. The wait's
// own release of the mutex happens inside glibc and is not seen.
__asm__( ".symver oracle_kinng_real_unlock, __pthread_mutex_unlock@GLIBC_2.2.5" );
extern "C" int oracle_kinng_real_unlock( pthread_mutex_t* aMutex );

extern "C" int pthread_mutex_unlock( pthread_mutex_t* aMutex ) noexcept
{
    const int ret = oracle_kinng_real_unlock( aMutex );

    if( aMutex == g_watchedMutex.load() && t_listener && !t_callbackReply )
        oracle_kinng::DRIVER::Hold( oracle_kinng::HOLD_AT::UNLOCKED );

    return ret;
}


extern "C" {
int oracle_kinng_nng_rep0_open( nng_socket* aSocket )
{
    enterListener( "nng_rep0_open" );
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    record( { { "call", "nng_rep0_open" } } );
    const auto [ret, id] = next( g_shared.script->open, "nng_rep0_open",
                                 std::pair<int, uint32_t>( NNG_ECLOSED, 0 ) );
    aSocket->id = id;
    return ret;
}

int oracle_kinng_nng_listener_create( nng_listener* aListener, nng_socket aSocket,
                                      const char* aUrl )
{
    enterListener( "nng_listener_create" );
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    record( { { "call", "nng_listener_create" },
              { "socket", aSocket.id },
              { "url", hex( aUrl, std::strlen( aUrl ) ) } } );
    const auto [ret, id] = next( g_shared.script->create, "nng_listener_create",
                                 std::pair<int, uint32_t>( NNG_ECLOSED, 0 ) );
    aListener->id = id;
    return ret;
}

int oracle_kinng_nng_socket_set_ms( nng_socket aSocket, const char* aOption,
                                    nng_duration aDuration )
{
    enterListener( "nng_socket_set_ms" );
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    record( { { "call", "nng_socket_set_ms" },
              { "socket", aSocket.id },
              { "option", std::string( aOption ) },
              { "duration", aDuration } } );
    return next( g_shared.script->setMs, "nng_socket_set_ms", static_cast<int>( NNG_ECLOSED ) );
}

int oracle_kinng_nng_listener_start( nng_listener aListener, int aFlags )
{
    enterListener( "nng_listener_start" );
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    record( { { "call", "nng_listener_start" }, { "listener", aListener.id }, { "flags", aFlags } } );
    return next( g_shared.script->start, "nng_listener_start", static_cast<int>( NNG_ECLOSED ) );
}

int oracle_kinng_nng_recv( nng_socket aSocket, void* aBuffer, size_t* aSize, int aFlags )
{
    enterListener( "nng_recv" );
    std::unique_lock<std::mutex> lock( g_shared.mutex );
    oracle_kinng::RECV_REPLY     reply;

    // The gate: block until the driver answers this call, or, once Stop() has set m_shutdown,
    // take the stop step's next answer.
    g_shared.atGate = true;
    g_shared.changed.notify_all();

    for( ;; )
    {
        if( g_shared.release )
        {
            reply = *g_shared.release;
            g_shared.release.reset();
            break;
        }

        if( g_shared.stopping && shutdownSet() )
        {
            if( !g_shared.stopReplies.empty() )
            {
                reply = g_shared.stopReplies.front();
                g_shared.stopReplies.pop_front();
            }
            else
            {
                if( g_shared.exhausted.empty() )
                    g_shared.exhausted = "nng_recv";

                reply.ret = NNG_ECLOSED;
            }

            break;
        }

        g_shared.changed.wait_for( lock, std::chrono::milliseconds( 1 ) );
    }

    g_shared.atGate = false;
    g_shared.changed.notify_all();
    record( { { "call", "nng_recv" }, { "socket", aSocket.id }, { "flags", aFlags } } );

    if( reply.hasData )
    {
        char* buffer = static_cast<char*>( std::malloc( reply.data.empty() ? 1 : reply.data.size() ) );

        if( !buffer )
            std::abort();

        std::memcpy( buffer, reply.data.data(), reply.data.size() );
        g_shared.buffers[buffer] = g_shared.nextBuffer++;
        *static_cast<char**>( aBuffer ) = buffer;
    }

    *aSize = reply.size;
    lock.unlock();
    oracle_kinng::DRIVER::Hold( oracle_kinng::HOLD_AT::RECV );
    return reply.ret;
}

void oracle_kinng_nng_free( void* aBuffer, size_t aSize )
{
    enterListener( "nng_free" );
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    JSON index = nullptr;

    if( aBuffer )
    {
        const auto found = g_shared.buffers.find( aBuffer );

        if( found == g_shared.buffers.end() )
            undriven( "nng_free of a buffer nng_recv did not return" );

        index = found->second;
        g_shared.buffers.erase( found );
        std::free( aBuffer );
    }

    record( { { "call", "nng_free" }, { "buffer", index }, { "size", aSize } } );
}

int oracle_kinng_nng_send( nng_socket aSocket, void* aData, size_t aSize, int aFlags )
{
    enterListener( "nng_send" );
    int ret = 0;

    {
        std::lock_guard<std::mutex> lock( g_shared.mutex );
        record( { { "call", "nng_send" },
                  { "socket", aSocket.id },
                  { "data", hex( static_cast<const char*>( aData ), aSize ) },
                  { "flags", aFlags } } );
        ret = next( g_shared.script->send, "nng_send", static_cast<int>( NNG_ECLOSED ) );
    }

    oracle_kinng::DRIVER::Hold( oracle_kinng::HOLD_AT::SEND );
    return ret;
}

int oracle_kinng_nng_close( nng_socket aSocket )
{
    enterListener( "nng_close" );
    std::lock_guard<std::mutex> lock( g_shared.mutex );
    record( { { "call", "nng_close" }, { "socket", aSocket.id } } );
    return next( g_shared.script->close, "nng_close", static_cast<int>( NNG_ECLOSED ) );
}
}
