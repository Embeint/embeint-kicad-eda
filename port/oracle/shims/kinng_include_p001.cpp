// SPDX-License-Identifier: GPL-3.0-or-later
// Unit libs.kinng.include.application.pure.p001: the pinned libs/kinng/include/kinng.h, on
// objects made by the genuine constructor of the pinned kinng.cpp (compiled unchanged in
// reference/kinng_recorded.cpp). Operations: the members a constructed server holds,
// SetCallback (observed by calling the stored m_callback directly) and SocketPath. No listener is
// started, so no nng call is made. The schema is in rust/kicad-kinng-shim/README.md; validation
// order and messages match the Rust adapter.
#include "registry.h"
#include "kinng_recorded.h"

#include <cstdint>
#include <functional>
#include <initializer_list>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

namespace
{
using oracle::JSON;
constexpr const char* KINNG_INCLUDE_UNIT = "libs.kinng.include.application.pure.p001";
constexpr size_t      MAX_BYTES = 4096;
constexpr size_t      MAX_STEPS = 64;
constexpr int64_t     MAX_TAG = 7;


void checkKeys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    bool ok = aInput.is_object() && aInput.size() == aFields.size();

    for( const char* field : aFields )
        ok = ok && aInput.contains( field );

    if( !ok )
        throw std::invalid_argument( "unexpected or missing field" );
}


int digit( char aChar )
{
    if( aChar >= '0' && aChar <= '9' )
        return aChar - '0';

    if( aChar >= 'a' && aChar <= 'f' )
        return aChar - 'a' + 10;

    return -1;
}


std::string readBytes( const JSON& aValue, const std::string& aName )
{
    const std::string message = "invalid bytes: " + aName;

    if( !aValue.is_string() )
        throw std::invalid_argument( message );

    const std::string& text = aValue.get_ref<const std::string&>();

    if( text.size() % 2 != 0 || text.size() > 2 * MAX_BYTES )
        throw std::invalid_argument( message );

    std::string bytes;

    for( size_t i = 0; i < text.size(); i += 2 )
    {
        const int high = digit( text[i] );
        const int low = digit( text[i + 1] );

        if( high < 0 || low < 0 )
            throw std::invalid_argument( message );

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


/// null (an empty function) or a JSON integer tag in [0, MAX_TAG]; -0 is an integer zero.
int readTag( const JSON& aValue )
{
    if( aValue.is_null() )
        return -1;

    if( aValue.is_number_unsigned() )
    {
        if( aValue.get<uint64_t>() > static_cast<uint64_t>( MAX_TAG ) )
            throw std::invalid_argument( "invalid tag" );

        return static_cast<int>( aValue.get<uint64_t>() );
    }

    if( aValue.is_number_integer() )
    {
        const int64_t tag = aValue.get<int64_t>();

        if( tag < 0 || tag > MAX_TAG )
            throw std::invalid_argument( "invalid tag" );

        return static_cast<int>( tag );
    }

    throw std::invalid_argument( "invalid tag" );
}


const JSON& readSteps( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_STEPS )
        throw std::invalid_argument( "invalid steps" );

    return aValue;
}


JSON members( KINNG_REQUEST_SERVER& aServer )
{
    const oracle_kinng::MEMBERS m = oracle_kinng::Members( aServer );
    return { { "joinable", m.joinable },
             { "shutdown", m.shutdown },
             { "socket_url", hex( m.socketUrl ) },
             { "callback_set", m.callbackSet },
             { "shared_message", hex( m.sharedMessage ) },
             { "pending_reply", hex( m.pendingReply ) },
             { "has_reply", m.hasReply } };
}


enum class STEP_KIND
{
    SET,
    INVOKE,
    SOCKET_PATH
};

struct STEP
{
    STEP_KIND   kind;
    int         tag = -1;
    std::string bytes;
};


STEP readStep( const JSON& aValue )
{
    if( !aValue.is_object() || aValue.size() != 1 )
        throw std::invalid_argument( "invalid step" );

    const auto         entry = aValue.begin();
    const std::string& key = entry.key();

    if( key == "set" )
        return { STEP_KIND::SET, readTag( entry.value() ), {} };

    if( key == "invoke" )
        return { STEP_KIND::INVOKE, -1, readBytes( entry.value(), "invoke" ) };

    if( key == "socket_path" && entry.value().is_boolean() && entry.value().get<bool>() )
        return { STEP_KIND::SOCKET_PATH, -1, {} };

    throw std::invalid_argument( "invalid step" );
}


JSON runInclude( const JSON& aInput )
{
    const JSON*       op = aInput.contains( "op" ) ? &aInput.at( "op" ) : nullptr;
    const std::string name = op && op->is_string() ? op->get<std::string>() : std::string();

    if( name == "construct" )
    {
        checkKeys( aInput, { "op", "url" } );
        const std::string    url = readBytes( aInput.at( "url" ), "url" );
        KINNG_REQUEST_SERVER server( url );
        return { { "socket_path", hex( server.SocketPath() ) }, { "members", members( server ) } };
    }

    if( name == "callbacks" )
    {
        checkKeys( aInput, { "op", "url", "steps" } );
        const std::string url = readBytes( aInput.at( "url" ), "url" );
        std::vector<STEP> steps;

        for( const JSON& step : readSteps( aInput.at( "steps" ) ) )
            steps.push_back( readStep( step ) );

        std::vector<JSON>    log;
        KINNG_REQUEST_SERVER server( url );
        const std::string*   first = &server.SocketPath();
        JSON                 replies = JSON::array();

        for( const STEP& step : steps )
        {
            switch( step.kind )
            {
            case STEP_KIND::SET:
                if( step.tag < 0 )
                {
                    server.SetCallback( std::function<void( std::string* )>() );
                }
                else
                {
                    const int tag = step.tag;
                    server.SetCallback(
                            [tag, &log]( std::string* aMessage )
                            {
                                log.push_back( { { "tag", tag }, { "message", hex( *aMessage ) } } );
                            } );
                }

                replies.push_back(
                        { { "callback_set", oracle_kinng::Members( server ).callbackSet } } );
                break;

            case STEP_KIND::INVOKE:
            {
                std::string message = step.bytes;
                const bool  called = oracle_kinng::InvokeCallback( server, &message );
                JSON        received = JSON::array();

                for( JSON& entry : log )
                    received.push_back( std::move( entry ) );

                log.clear();
                replies.push_back( { { "called", called }, { "received", received } } );
                break;
            }

            case STEP_KIND::SOCKET_PATH:
            {
                const std::string& path = server.SocketPath();
                replies.push_back(
                        { { "socket_path", hex( path ) }, { "same_reference", &path == first } } );
                break;
            }
            }
        }

        return { { "steps", replies }, { "members", members( server ) } };
    }

    throw std::invalid_argument( "unknown op" );
}
} // namespace


namespace oracle
{
void RegisterKinngInclude( REGISTRY& aRegistry )
{
    aRegistry.Add( KINNG_INCLUDE_UNIT, "libs/kinng/include/kinng.h", runInclude );
}
} // namespace oracle
