// SPDX-License-Identifier: GPL-3.0-or-later
// Unit libs.kinng.src.application.ui.p001: the pinned libs/kinng/src/kinng.cpp, compiled
// unchanged in reference/kinng_recorded.cpp with its nng calls and wxLogTrace recorded. One
// operation, a scenario of calls on a genuine KINNG_REQUEST_SERVER whose genuine listener thread
// runs against a scripted nng host. After each step the driver lets the listener run until it
// blocks again (in nng_recv, on m_replyReady, or by returning), so the events each step records
// are fixed. The schema is in rust/kicad-kinng-shim/README.md; validation order and messages
// match the Rust adapter.
#include "registry.h"
#include "kinng_recorded.h"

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
using oracle_kinng::RECV_REPLY;
constexpr const char* KINNG_SRC_UNIT = "libs.kinng.src.application.ui.p001";
constexpr size_t      MAX_BYTES = 4096;
constexpr size_t      MAX_STEPS = 64;
constexpr int64_t     MAX_TAG = 7;
constexpr uint64_t    MAX_SIZE = std::numeric_limits<uint32_t>::max();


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

    reply.size = static_cast<size_t>(
            readInteger( aValue.at( "size" ), 0, static_cast<int64_t>( MAX_SIZE ), "invalid recv" ) );

    // m_sharedMessage.assign( buf, sz ) reads sz bytes from buf after a successful receive.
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


struct TARGET
{
    int                        tag;
    std::optional<std::string> reply;
};


std::optional<TARGET> readCallback( const JSON& aValue )
{
    if( aValue.is_null() )
        return std::nullopt;

    if( !aValue.is_object() )
        throw std::invalid_argument( "invalid callback" );

    bool withReply = false;

    if( aValue.size() == 1 && aValue.contains( "tag" ) )
        withReply = false;
    else if( aValue.size() == 2 && aValue.contains( "tag" ) && aValue.contains( "reply" ) )
        withReply = true;
    else
        throw std::invalid_argument( "invalid callback" );

    TARGET target{ static_cast<int>( readInteger( aValue.at( "tag" ), 0, MAX_TAG, "invalid tag" ) ),
                   std::nullopt };

    if( withReply )
        target.reply = readBytes( aValue.at( "reply" ), "invalid bytes: reply" );

    return target;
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
    std::optional<TARGET>  callback;
};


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

    if( kind == "start" || kind == "running" || kind == "socket_path" )
    {
        keys( { "do" } );
        step.kind = kind == "start" ? KIND::START : kind == "running" ? KIND::RUNNING
                                                                       : KIND::SOCKET_PATH;
    }
    else if( kind == "deliver" )
    {
        keys( { "do", "recv" } );
        step.kind = KIND::DELIVER;
        step.recv = readRecv( aValue.at( "recv" ) );
    }
    else if( kind == "reply" )
    {
        keys( { "do", "data" } );
        step.kind = KIND::REPLY;
        step.data = readBytes( aValue.at( "data" ), "invalid bytes: data" );
    }
    else if( kind == "set_callback" )
    {
        keys( { "do", "callback" } );
        step.kind = KIND::SET_CALLBACK;
        step.callback = readCallback( aValue.at( "callback" ) );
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

    oracle_kinng::DRIVER driver( url, std::move( script ) );
    JSON                 replies = JSON::array();

    for( const STEP& step : steps )
    {
        JSON reply = JSON::object();

        switch( step.kind )
        {
        case KIND::START:
            reply["do"] = "start";
            reply["returned"] = driver.Start();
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

            if( !driver.Deliver( step.recv ) )
                throw std::invalid_argument( "deliver needs a pending nng_recv" );

            break;

        case KIND::REPLY:
            reply["do"] = "reply";
            driver.Reply( step.data );
            break;

        case KIND::SET_CALLBACK:
            reply["do"] = "set_callback";

            if( !step.callback )
            {
                driver.SetCallback( std::function<void( std::string* )>() );
            }
            else
            {
                const TARGET          target = *step.callback;
                oracle_kinng::DRIVER* recorder = &driver;
                driver.SetCallback(
                        [target, recorder]( std::string* aMessage )
                        {
                            recorder->Record( { { "call", "callback" },
                                                { "tag", target.tag },
                                                { "message", hex( *aMessage ) } } );

                            if( target.reply )
                                recorder->ReplyFromListener( *target.reply );
                        } );
            }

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
