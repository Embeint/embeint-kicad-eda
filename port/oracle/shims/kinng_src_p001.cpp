// SPDX-License-Identifier: GPL-3.0-or-later
// Unit libs.kinng.src.application.ui.p001: the pinned libs/kinng/src/kinng.cpp, compiled
// unchanged in reference/kinng_recorded.cpp with its nng calls and wxLogTrace recorded. One
// operation, a scenario of calls on a genuine KINNG_REQUEST_SERVER whose genuine listener thread
// runs against a scripted nng host. After each step the driver lets the listener run until it
// blocks again (in nng_recv, on m_replyReady, or by returning), so the events each step records
// are fixed. A step's barriers hold the listener at named points on the way while other threads
// call Reply or Stop. The schema is in rust/kicad-kinng-shim/README.md; validation order and
// messages match the Rust adapter.
#include "registry.h"
#include "kinng_recorded.h"

#include <algorithm>
#include <array>
#include <cstdint>
#include <deque>
#include <functional>
#include <initializer_list>
#include <limits>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace
{
using oracle::JSON;
using oracle_kinng::BARRIER;
using oracle_kinng::HOLD_AT;
using oracle_kinng::OP;
using oracle_kinng::RECV_REPLY;
constexpr const char* KINNG_SRC_UNIT = "libs.kinng.src.application.ui.p001";
constexpr size_t      MAX_BYTES = 4096;
constexpr size_t      MAX_STEPS = 64;
constexpr int64_t     MAX_TAG = 7;
constexpr size_t      MAX_OPS = 8;
constexpr size_t      MAX_CHAIN = 4;


bool hasKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    bool ok = aInput.is_object() && aInput.size() == aFields.size();

    for( const char* field : aFields )
        ok = ok && aInput.contains( field );

    return ok;
}


int digit( char aChar )
{
    if( aChar >= '0' && aChar <= '9' )
        return aChar - '0';

    if( aChar >= 'a' && aChar <= 'f' )
        return aChar - 'a' + 10;

    return -1;
}


std::string readBytes( const JSON& aValue, const std::string& aMessage )
{
    if( !aValue.is_string() )
        throw std::invalid_argument( aMessage );

    const std::string& text = aValue.get_ref<const std::string&>();

    if( text.size() % 2 != 0 || text.size() > 2 * MAX_BYTES )
        throw std::invalid_argument( aMessage );

    std::string bytes;

    for( size_t i = 0; i < text.size(); i += 2 )
    {
        const int high = digit( text[i] );
        const int low = digit( text[i + 1] );

        if( high < 0 || low < 0 )
            throw std::invalid_argument( aMessage );

        bytes.push_back( static_cast<char>( ( high << 4 ) | low ) );
    }

    return bytes;
}


std::string hex( const std::string& aBytes )
{
    static const char digits[] = "0123456789abcdef";
    std::string       text;

    for( char c : aBytes )
    {
        const unsigned char byte = static_cast<unsigned char>( c );
        text.push_back( digits[byte >> 4] );
        text.push_back( digits[byte & 15] );
    }

    return text;
}


/// A JSON integer in [aMin, aMax]; -0 is an integer zero.
int64_t readInteger( const JSON& aValue, int64_t aMin, int64_t aMax, const char* aMessage )
{
    if( aValue.is_number_unsigned() )
    {
        const uint64_t n = aValue.get<uint64_t>();

        if( aMax < 0 || n > static_cast<uint64_t>( aMax ) || static_cast<int64_t>( n ) < aMin )
            throw std::invalid_argument( aMessage );

        return static_cast<int64_t>( n );
    }

    if( aValue.is_number_integer() )
    {
        const int64_t n = aValue.get<int64_t>();

        if( n < aMin || n > aMax )
            throw std::invalid_argument( aMessage );

        return n;
    }

    throw std::invalid_argument( aMessage );
}


/// A JSON integer in [0, UINT64_MAX] (a size_t on the reference target); -0 is an integer zero.
uint64_t readU64( const JSON& aValue, const char* aMessage )
{
    if( aValue.is_number_unsigned() )
        return aValue.get<uint64_t>();

    if( aValue.is_number_integer() && aValue.get<int64_t>() == 0 )
        return 0;

    throw std::invalid_argument( aMessage );
}


int readI32( const JSON& aValue, const char* aMessage )
{
    return static_cast<int>( readInteger( aValue, std::numeric_limits<int32_t>::min(),
                                          std::numeric_limits<int32_t>::max(), aMessage ) );
}


const JSON& hostList( const JSON& aHost, const char* aName )
{
    const JSON& list = aHost.at( aName );

    if( !list.is_array() || list.size() > MAX_STEPS )
        throw std::invalid_argument( "invalid host" );

    return list;
}


std::deque<std::pair<int, uint32_t>> readPairs( const JSON& aHost, const char* aName )
{
    std::deque<std::pair<int, uint32_t>> result;

    for( const JSON& entry : hostList( aHost, aName ) )
    {
        if( !entry.is_array() || entry.size() != 2 )
            throw std::invalid_argument( "invalid host" );

        const int ret = readI32( entry[0], "invalid host" );
        const auto id = static_cast<uint32_t>(
                readInteger( entry[1], 0, std::numeric_limits<uint32_t>::max(), "invalid host" ) );
        result.emplace_back( ret, id );
    }

    return result;
}


std::deque<int> readRets( const JSON& aHost, const char* aName )
{
    std::deque<int> result;

    for( const JSON& entry : hostList( aHost, aName ) )
        result.push_back( readI32( entry, "invalid host" ) );

    return result;
}


RECV_REPLY readRecv( const JSON& aValue )
{
    if( !hasKeys( aValue, { "ret", "data", "size" } ) )
        throw std::invalid_argument( "invalid recv" );

    RECV_REPLY reply;
    reply.ret = readI32( aValue.at( "ret" ), "invalid recv" );

    if( !aValue.at( "data" ).is_null() )
    {
        reply.hasData = true;
        reply.data = readBytes( aValue.at( "data" ), "invalid recv" );
    }

    reply.size = readU64( aValue.at( "size" ), "invalid recv" );

    // m_sharedMessage.assign( buf, sz ) reads sz bytes from buf after a successful receive;
    // after an error the size is only passed to nng_free.
    const bool defined = reply.ret != 0
                         || ( reply.hasData ? reply.size <= reply.data.size() : reply.size == 0 );

    if( !defined )
        throw std::invalid_argument( "undefined nng_recv reply" );

    return reply;
}


std::deque<RECV_REPLY> readRecvList( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_STEPS )
        throw std::invalid_argument( "invalid recv" );

    std::deque<RECV_REPLY> result;

    for( const JSON& entry : aValue )
        result.push_back( readRecv( entry ) );

    return result;
}


/// A scripted callback target: its tag, optional reply, and the SetCallback it makes on its own
/// server from the listener thread (none, an empty function, or the target at index next).
struct TARGET
{
    enum class THEN
    {
        NONE,
        CLEAR,
        REPLACE
    };

    int                        tag;
    std::optional<std::string> reply;
    THEN                       then = THEN::NONE;
    size_t                     next = 0;
};

/// Every step's target chain: MAX_STEPS steps of at most MAX_CHAIN targets.
constexpr size_t MAX_TARGETS = MAX_STEPS * MAX_CHAIN;

/// The running scenario's targets, filled while it is read and unchanged while it runs.
std::vector<TARGET> g_targets;

/// The running scenario's driver, set before any target can run.
oracle_kinng::DRIVER* g_driver = nullptr;

using CALLBACK_FN = void ( * )( std::string* );

void runTarget( size_t aIndex, std::string* aMessage );


/// The target at index I as a plain function, so m_callback stores only a function pointer:
/// when the running target clears or replaces m_callback, nothing it still uses is destroyed
/// (no closure state; the table and the driver are globals that outlive the call).
template <size_t I>
void scriptedTarget( std::string* aMessage )
{
    runTarget( I, aMessage );
}


template <size_t... I>
constexpr std::array<CALLBACK_FN, sizeof...( I )> targetTable( std::index_sequence<I...> )
{
    return { &scriptedTarget<I>... };
}


constexpr std::array<CALLBACK_FN, MAX_TARGETS> TARGETS =
        targetTable( std::make_index_sequence<MAX_TARGETS>() );


std::function<void( std::string* )> callbackAt( std::optional<size_t> aIndex )
{
    if( !aIndex )
        return std::function<void( std::string* )>();

    return std::function<void( std::string* )>( TARGETS.at( *aIndex ) );
}


/// Records the message; makes the target's SetCallback on the server running it (the stored
/// function pointer is replaced while this function, which it pointed to, keeps running); holds
/// at the callback barrier; replies from the listener; holds at callback_end.
void runTarget( size_t aIndex, std::string* aMessage )
{
    const TARGET& target = g_targets.at( aIndex );
    g_driver->Record( { { "call", "callback" },
                        { "tag", target.tag },
                        { "message", hex( *aMessage ) } } );

    if( target.then == TARGET::THEN::CLEAR )
        g_driver->SetCallbackFromListener( callbackAt( std::nullopt ) );
    else if( target.then == TARGET::THEN::REPLACE )
        g_driver->SetCallbackFromListener( callbackAt( target.next ) );

    oracle_kinng::DRIVER::Hold( HOLD_AT::IN_CALLBACK );

    if( target.reply )
        g_driver->ReplyFromListener( *target.reply );

    oracle_kinng::DRIVER::Hold( HOLD_AT::CALLBACK_END );
}


/// null (an empty function) or a target {"tag":T} with optional "reply" and "set_callback"
/// (null or a target), added to g_targets; aDepth is the target's place in its chain, from 1.
/// Checked in order: the keys, tag, reply, then set_callback.
std::optional<size_t> readCallback( const JSON& aValue, size_t aDepth )
{
    if( aValue.is_null() )
        return std::nullopt;

    const auto invalid = [] { return std::invalid_argument( "invalid callback" ); };

    if( !aValue.is_object() || !aValue.contains( "tag" ) )
        throw invalid();

    for( const auto& [key, value] : aValue.items() )
    {
        if( key != "tag" && key != "reply" && key != "set_callback" )
            throw invalid();
    }

    TARGET target{ static_cast<int>( readInteger( aValue.at( "tag" ), 0, MAX_TAG, "invalid tag" ) ),
                   std::nullopt };

    if( aValue.contains( "reply" ) )
        target.reply = readBytes( aValue.at( "reply" ), "invalid bytes: reply" );

    if( aValue.contains( "set_callback" ) )
    {
        const JSON& next = aValue.at( "set_callback" );

        if( next.is_null() )
        {
            target.then = TARGET::THEN::CLEAR;
        }
        else if( aDepth >= MAX_CHAIN )
        {
            throw invalid();
        }
        else if( const std::optional<size_t> index = readCallback( next, aDepth + 1 ) )
        {
            target.then = TARGET::THEN::REPLACE;
            target.next = *index;
        }
    }

    if( g_targets.size() >= MAX_TARGETS )
        throw std::logic_error( "too many callback targets" );

    g_targets.push_back( std::move( target ) );
    return g_targets.size() - 1;
}


enum class KIND
{
    START,
    RUNNING,
    SOCKET_PATH,
    DELIVER,
    REPLY,
    SET_CALLBACK,
    STOP,
    DESTROY
};

struct STEP
{
    KIND                   kind;
    RECV_REPLY             recv;
    std::deque<RECV_REPLY> recvList;
    std::string            data;
    std::optional<size_t>  callback; ///< index in g_targets; none is an empty function
    std::vector<BARRIER>   during;
};


std::optional<HOLD_AT> pointNamed( const JSON& aValue )
{
    if( !aValue.is_string() )
        return std::nullopt;

    const std::string& name = aValue.get_ref<const std::string&>();

    for( HOLD_AT point : { HOLD_AT::STARTED, HOLD_AT::RECV, HOLD_AT::IN_CALLBACK,
                           HOLD_AT::CALLBACK_END, HOLD_AT::SEND, HOLD_AT::UNLOCKED } )
    {
        if( name == oracle_kinng::PointName( point ) )
            return point;
    }

    return std::nullopt;
}


/// The barriers of a step whose stretch can pass aAllowed, from its optional "during" list.
/// Refused as racy (the C++ outcome is not determined by the schedule): two Stops in one step
/// (both would join the thread), and anything but a single Reply in nng_send (two replies
/// blocked on m_mutex race for it; a blocked Stop's store races with the listener's unlocked
/// m_shutdown test once it unlocks). Each outcome of those races is the schedule with the
/// operations at the "unlocked" barrier instead, in the order they won.
std::vector<BARRIER> readDuring( const JSON& aStep, std::initializer_list<HOLD_AT> aAllowed )
{
    std::vector<BARRIER> barriers;

    if( !aStep.contains( "during" ) )
        return barriers;

    const auto invalid = [] { return std::invalid_argument( "invalid during" ); };
    const JSON& list = aStep.at( "during" );

    if( !list.is_array() || list.size() > aAllowed.size() )
        throw invalid();

    for( const JSON& entry : list )
    {
        if( !hasKeys( entry, { "at", "ops" } ) )
            throw invalid();

        const std::optional<HOLD_AT> at = pointNamed( entry.at( "at" ) );

        if( !at || std::find( aAllowed.begin(), aAllowed.end(), *at ) == aAllowed.end()
            || ( !barriers.empty() && !( barriers.back().at < *at ) ) )
        {
            throw invalid();
        }

        const JSON& ops = entry.at( "ops" );

        if( !ops.is_array() || ops.empty() || ops.size() > MAX_OPS )
            throw invalid();

        BARRIER barrier{ *at, {} };

        for( const JSON& op : ops )
        {
            const JSON* kind = op.is_object() && op.contains( "do" ) ? &op.at( "do" ) : nullptr;
            const std::string name = kind && kind->is_string() ? kind->get<std::string>() : "";

            if( name == "reply" && hasKeys( op, { "do", "data" } ) )
                barrier.ops.push_back( OP{ false, readBytes( op.at( "data" ), "invalid during" ) } );
            else if( name == "stop" && hasKeys( op, { "do" } ) )
                barrier.ops.push_back( OP{ true, {} } );
            else
                throw invalid();
        }

        barriers.push_back( std::move( barrier ) );
    }

    size_t stops = 0;
    bool   racySend = false;

    for( const BARRIER& barrier : barriers )
    {
        for( const OP& op : barrier.ops )
            stops += op.stop ? 1 : 0;

        if( barrier.at == HOLD_AT::SEND && ( barrier.ops.size() != 1 || barrier.ops[0].stop ) )
            racySend = true;
    }

    if( stops > 1 || racySend )
        throw std::invalid_argument( "racy schedule" );

    return barriers;
}


STEP readStep( const JSON& aValue )
{
    const auto invalid = [] { return std::invalid_argument( "invalid step" ); };

    if( !aValue.is_object() || !aValue.contains( "do" ) || !aValue.at( "do" ).is_string() )
        throw invalid();

    const std::string kind = aValue.at( "do" ).get<std::string>();
    STEP              step{};

    const auto keys = [&]( std::initializer_list<const char*> aFields )
    {
        if( !hasKeys( aValue, aFields ) )
            throw invalid();
    };

    // start, deliver and reply may also have a "during" list.
    const auto keysDuring = [&]( std::initializer_list<const char*> aFields )
    {
        const size_t during = aValue.contains( "during" ) ? 1 : 0;
        bool         ok = aValue.size() == aFields.size() + during;

        for( const char* field : aFields )
            ok = ok && aValue.contains( field );

        if( !ok )
            throw invalid();
    };

    if( kind == "start" )
    {
        keysDuring( { "do" } );
        step.kind = KIND::START;
        step.during = readDuring( aValue, { HOLD_AT::STARTED } );
    }
    else if( kind == "running" || kind == "socket_path" )
    {
        keys( { "do" } );
        step.kind = kind == "running" ? KIND::RUNNING : KIND::SOCKET_PATH;
    }
    else if( kind == "deliver" )
    {
        keysDuring( { "do", "recv" } );
        step.kind = KIND::DELIVER;
        step.recv = readRecv( aValue.at( "recv" ) );
        step.during = readDuring( aValue, { HOLD_AT::RECV, HOLD_AT::IN_CALLBACK,
                                            HOLD_AT::CALLBACK_END, HOLD_AT::SEND,
                                            HOLD_AT::UNLOCKED } );
    }
    else if( kind == "reply" )
    {
        keysDuring( { "do", "data" } );
        step.kind = KIND::REPLY;
        step.data = readBytes( aValue.at( "data" ), "invalid bytes: data" );
        step.during = readDuring( aValue, { HOLD_AT::SEND, HOLD_AT::UNLOCKED } );
    }
    else if( kind == "set_callback" )
    {
        keys( { "do", "callback" } );
        step.kind = KIND::SET_CALLBACK;
        step.callback = readCallback( aValue.at( "callback" ), 1 );
    }
    else if( kind == "stop" || kind == "destroy" )
    {
        keys( { "do", "recv" } );
        step.kind = kind == "stop" ? KIND::STOP : KIND::DESTROY;
        step.recvList = readRecvList( aValue.at( "recv" ) );
    }
    else
    {
        throw invalid();
    }

    return step;
}


const char* listenerName( oracle_kinng::LISTENER aState )
{
    switch( aState )
    {
    case oracle_kinng::LISTENER::RECV: return "recv";
    case oracle_kinng::LISTENER::WAIT: return "wait";
    case oracle_kinng::LISTENER::EXITED: return "exited";
    case oracle_kinng::LISTENER::NONE: break;
    }

    return "none";
}


JSON runSource( const JSON& aInput )
{
    const JSON* op = aInput.contains( "op" ) ? &aInput.at( "op" ) : nullptr;

    if( !op || !op->is_string() || op->get<std::string>() != "scenario" )
        throw std::invalid_argument( "unknown op" );

    if( !hasKeys( aInput, { "op", "url", "host", "steps" } ) )
        throw std::invalid_argument( "unexpected or missing field" );

    g_targets.clear();
    const std::string url = readBytes( aInput.at( "url" ), "invalid bytes: url" );
    const JSON&       host = aInput.at( "host" );

    if( !hasKeys( host, { "open", "listener_create", "socket_set_ms", "listener_start", "send",
                          "close" } ) )
    {
        throw std::invalid_argument( "invalid host" );
    }

    oracle_kinng::HOST_SCRIPT script;
    script.open = readPairs( host, "open" );
    script.create = readPairs( host, "listener_create" );
    script.setMs = readRets( host, "socket_set_ms" );
    script.start = readRets( host, "listener_start" );
    script.send = readRets( host, "send" );
    script.close = readRets( host, "close" );

    const JSON& stepList = aInput.at( "steps" );

    if( !stepList.is_array() || stepList.size() > MAX_STEPS )
        throw std::invalid_argument( "invalid steps" );

    std::vector<STEP> steps;

    for( const JSON& step : stepList )
        steps.push_back( readStep( step ) );

    size_t destroys = 0;

    for( const STEP& step : steps )
        destroys += step.kind == KIND::DESTROY ? 1 : 0;

    if( destroys != 1 || steps.back().kind != KIND::DESTROY )
        throw std::invalid_argument( "destroy must be the last step" );

    // g_driver outlives the driver: its destructor's Stop can still run a target.
    struct CURRENT_DRIVER
    {
        ~CURRENT_DRIVER() { g_driver = nullptr; }
    } current;

    oracle_kinng::DRIVER driver( url, std::move( script ) );
    g_driver = &driver;
    JSON replies = JSON::array();

    for( const STEP& step : steps )
    {
        JSON reply = JSON::object();

        switch( step.kind )
        {
        case KIND::START:
            reply["do"] = "start";
            reply["returned"] = driver.Start( step.during );
            break;

        case KIND::RUNNING:
            reply["do"] = "running";
            reply["returned"] = driver.Running();
            break;

        case KIND::SOCKET_PATH:
            reply["do"] = "socket_path";
            reply["socket_path"] = hex( driver.SocketPath() );
            break;

        case KIND::DELIVER:
            reply["do"] = "deliver";

            if( !driver.Deliver( step.recv, step.during ) )
                throw std::invalid_argument( "deliver needs a pending nng_recv" );

            break;

        case KIND::REPLY:
            reply["do"] = "reply";
            driver.Reply( step.data, step.during );
            break;

        case KIND::SET_CALLBACK:
            reply["do"] = "set_callback";

            driver.SetCallback( callbackAt( step.callback ) );
            break;

        case KIND::STOP:
            reply["do"] = "stop";
            reply["unused_recv"] = driver.Stop( step.recvList );
            break;

        case KIND::DESTROY:
            reply["do"] = "destroy";
            reply["unused_recv"] = driver.Destroy( step.recvList );
            break;
        }

        if( const char* point = driver.TakeUnreached() )
            throw std::invalid_argument( std::string( "barrier not reached: " ) + point );

        reply["events"] = driver.TakeEvents();
        reply["listener"] = listenerName( driver.State() );
        replies.push_back( std::move( reply ) );
    }

    const std::string exhausted = driver.Exhausted();

    if( !exhausted.empty() )
        throw std::invalid_argument( "host replies exhausted: " + exhausted );

    const oracle_kinng::HOST_SCRIPT& left = driver.Remaining();
    return { { "steps", replies },
             { "unused_host",
               { { "open", left.open.size() },
                 { "listener_create", left.create.size() },
                 { "socket_set_ms", left.setMs.size() },
                 { "listener_start", left.start.size() },
                 { "send", left.send.size() },
                 { "close", left.close.size() } } } };
}
} // namespace


namespace oracle
{
void RegisterKinngSource( REGISTRY& aRegistry )
{
    aRegistry.Add( KINNG_SRC_UNIT, "libs/kinng/src/kinng.cpp", runSource );
}
} // namespace oracle
