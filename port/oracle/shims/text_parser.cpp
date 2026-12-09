// SPDX-License-Identifier: GPL-3.0-or-later
// One complete unchanged wrapper TU is the unique native owner of the generated
// parser. The adapter calls its generated entry points and inspects its live stack.
#include "text_parser.h"
#include "isolation.h"
#include <array>
#include <bit>
#include <climits>
#include <cstdlib>
#include <iomanip>
#include <sstream>

#ifndef KICAD_TEXT_EVAL_WRAPPER_SOURCE
#error "the unchanged pinned text_eval_wrapper.cpp is required"
#endif
#include KICAD_TEXT_EVAL_WRAPPER_SOURCE

namespace
{
using oracle::JSON;
using namespace calc_parser;
constexpr const char* UNIT_ID = "build.common.text_eval.generated.pure.p001";
static_assert( sizeof( KI_EVAL::yyParser ) == 104832 );

[[noreturn]] void Bad()
{
    throw std::invalid_argument( "invalid text parser input" );
}

void Fields( const JSON& aValue, std::initializer_list<const char*> aNames )
{
    if( !aValue.is_object() || aValue.size() != aNames.size() )
        Bad();
    for( const char* name : aNames )
        if( !aValue.contains( name ) )
            Bad();
}

int Integer( const JSON& aValue )
{
    if( !aValue.is_number_integer()
        || ( aValue.is_number_unsigned() && aValue.get<uint64_t>() > uint64_t( INT_MAX ) ) )
        Bad();
    int64_t n = aValue.get<int64_t>();
    if( n < INT_MIN || n > INT_MAX )
        Bad();
    return int( n );
}

std::string Text( const JSON& aValue )
{
    if( !aValue.is_string() )
        Bad();
    return aValue.get<std::string>();
}

uint64_t Word( const std::string& aText )
{
    uint64_t n = 0;
    for( char c : aText )
    {
        unsigned digit;
        if( c >= '0' && c <= '9' )
            digit = c - '0';
        else if( c >= 'a' && c <= 'f' )
            digit = c - 'a' + 10;
        else
            Bad();
        n = n * 16 + digit;
    }
    return n;
}

std::string Bytes( const JSON& aValue )
{
    std::string text = Text( aValue );
    if( text.size() > 32768 || text.size() % 2 )
        Bad();
    std::string bytes;
    for( size_t i = 0; i < text.size(); i += 2 )
        bytes.push_back( char( Word( text.substr( i, 2 ) ) ) );
    return bytes;
}

std::string Hex( const std::string& aBytes )
{
    std::ostringstream out;
    out << std::hex << std::setfill( '0' );
    for( unsigned char c : aBytes )
        out << std::setw( 2 ) << unsigned( c );
    return out.str();
}

std::string Bits( double aValue )
{
    std::ostringstream out;
    out << std::hex << std::setfill( '0' ) << std::setw( 16 )
        << std::bit_cast<uint64_t>( aValue );
    return out.str();
}

TOKEN_TYPE Token( const JSON& aValue )
{
    Fields( aValue, { "text", "number", "is_string" } );
    TOKEN_TYPE token = MakeStringToken( Bytes( aValue.at( "text" ) ) );
    std::string number = Text( aValue.at( "number" ) );
    if( number.size() != 16 || !aValue.at( "is_string" ).is_boolean() )
        Bad();
    token.dValue = std::bit_cast<double>( Word( number ) );
    token.isString = aValue.at( "is_string" ).get<bool>();
    return token;
}

JSON EncodeToken( const TOKEN_TYPE& aToken )
{
    return { { "text", Hex( GetTokenString( aToken ) ) },
             { "number", Bits( GetTokenDouble( aToken ) ) }, { "is_string", aToken.isString } };
}

JSON EncodeNode( const NODE* aNode )
{
    if( !aNode )
        return nullptr;
    std::string kind;
    switch( aNode->type )
    {
    case NODE_TYPE::Text: kind = "text"; break;
    case NODE_TYPE::Calc: kind = "calc"; break;
    case NODE_TYPE::Var: kind = "var"; break;
    case NODE_TYPE::Number: kind = "number"; break;
    case NODE_TYPE::String: kind = "string"; break;
    case NODE_TYPE::BinOp: kind = "binop"; break;
    case NODE_TYPE::Function: kind = "function"; break;
    }
    JSON data;
    if( const auto* s = std::get_if<std::string>( &aNode->data ) )
        data = { { "string", Hex( *s ) } };
    else if( const auto* n = std::get_if<double>( &aNode->data ) )
        data = { { "number", Bits( *n ) } };
    else if( const auto* b = std::get_if<BIN_OP_DATA>( &aNode->data ) )
        data = { { "left", EncodeNode( b->left.get() ) },
                 { "right", EncodeNode( b->right.get() ) }, { "op", uint8_t( b->op ) } };
    else
    {
        const auto& f = std::get<FUNC_DATA>( aNode->data );
        JSON args = JSON::array();
        for( const auto& arg : f.args )
            args.push_back( EncodeNode( arg.get() ) );
        data = { { "name", Hex( f.name ) }, { "args", args } };
    }
    return { { "kind", kind }, { "data", data } };
}

JSON EncodeDocument( const DOC* aDocument )
{
    if( !aDocument )
        return nullptr;
    JSON nodes = JSON::array();
    for( const auto& node : aDocument->GetNodes() )
        nodes.push_back( EncodeNode( node.get() ) );
    return nodes;
}

JSON EncodeCollector( const ERROR_COLLECTOR& aCollector )
{
    JSON errors = JSON::array(), warnings = JSON::array();
    for( const auto& s : aCollector.GetErrors() )
        errors.push_back( Hex( s ) );
    for( const auto& s : aCollector.GetWarnings() )
        warnings.push_back( Hex( s ) );
    return { { "errors", errors }, { "warnings", warnings },
             { "has_errors", aCollector.HasErrors() },
             { "has_warnings", aCollector.HasWarnings() },
             { "messages", Hex( aCollector.GetAllMessages() ) } };
}

struct CALLBACK_STATE
{
    bool success = false;
    JSON events = JSON::array();
};

// Native-only callback bridge: requests execute in a forked child and never share
// this state with another request. Portable Rust receives an explicit host object.
thread_local CALLBACK_STATE* callbacks = nullptr;

void* Allocate( size_t aSize )
{
    callbacks->events.push_back( { { "alloc", aSize } } );
    if( !callbacks->success )
        return nullptr;
    void* allocation = std::malloc( aSize );
    if( !allocation )
        throw std::bad_alloc();
    return allocation;
}

void Free( void* aPointer )
{
    callbacks->events.push_back( { { "free", true } } );
    std::free( aPointer );
}

struct PROGRAM
{
    KI_EVAL::yyParser* parser = nullptr;
    std::array<std::unique_ptr<DOC>, 3> documents;
    std::array<ERROR_COLLECTOR, 3> collectors;
    CALLBACK_STATE state;

    PROGRAM() { callbacks = &state; }

    ~PROGRAM()
    {
        // The generated initializer intentionally abandons semantic pointers on
        // reset. Preserve that behavior; process isolation bounds those leaks.
        g_errorCollector = nullptr;
        KI_EVAL::ParseFree( parser, std::free );
        callbacks = nullptr;
    }

    JSON Snapshot( const JSON& aValue ) const
    {
        JSON p = nullptr;
        if( parser )
        {
            JSON stack = JSON::array();
            for( const auto* entry = parser->yystack; entry <= parser->yytos; ++entry )
            {
                JSON minor = nullptr;
                if( entry != parser->yystack )
                {
                    if( entry->major < 24 )
                        minor = EncodeToken( entry->minor.yy0 );
                    else if( entry->major <= 25 )
                        minor = EncodeDocument( entry->minor.yy56 );
                    else if( entry->major <= 32 )
                        minor = EncodeNode( entry->minor.yy48 );
                    else if( entry->major == 33 )
                    {
                        minor = JSON::array();
                        for( const auto& n : *entry->minor.yy58 )
                            minor.push_back( EncodeNode( n.get() ) );
                    }
                    else
                        throw std::runtime_error( "unexpected generated stack symbol" );
                }
                stack.push_back( { { "state", entry->stateno }, { "major", entry->major },
                                   { "minor", minor } } );
            }
            p = { { "errors", parser->yyerrcnt }, { "stack", stack } };
        }
        JSON docs = JSON::array(), errors = JSON::array();
        for( const auto& doc : documents )
            docs.push_back( EncodeDocument( doc.get() ) );
        for( const auto& c : collectors )
            errors.push_back( EncodeCollector( c ) );
        return { { "parser", p }, { "documents", docs }, { "collectors", errors },
                 { "events", state.events }, { "value", aValue } };
    }
};

JSON Lookup( const JSON& aOp )
{
    Fields( aOp, { "op", "kind", "state", "token" } );
    int state = Integer( aOp.at( "state" ) ), token = Integer( aOp.at( "token" ) );
    if( state < 0 || state > 255 || token < 0 || token > 255 )
        Bad();
    std::string kind = Text( aOp.at( "kind" ) );
    if( kind == "shift" )
    {
        // Match the generated function's terminal assertions; pending reductions
        // return the state before inspecting their lookahead argument.
        if( state <= YY_MAX_SHIFT && token >= YYNTOKEN )
            Bad();
        return KI_EVAL::yy_find_shift_action( token, state );
    }
    if( kind == "reduce" )
    {
        if( state > YY_REDUCE_COUNT || token == YYNOCODE )
            Bad();
        int i = KI_EVAL::yy_reduce_ofst[state] + token;
        if( i < 0 || i >= YY_ACTTAB_COUNT || KI_EVAL::yy_lookahead[i] != token )
            Bad();
        return KI_EVAL::yy_find_reduce_action( state, token );
    }
    Bad();
}

JSON Program( const JSON& aInput )
{
    Fields( aInput, { "action", "ops" } );
    if( Text( aInput.at( "action" ) ) != "parse" || !aInput.at( "ops" ).is_array()
        || aInput.at( "ops" ).size() > 512 )
        Bad();
    PROGRAM program;
    JSON steps = JSON::array();
    for( const auto& op : aInput.at( "ops" ) )
    {
        std::string name = Text( op.at( "op" ) );
        JSON value = nullptr;
        if( name == "alloc" )
        {
            Fields( op, { "op", "success" } );
            if( program.parser || !op.at( "success" ).is_boolean() )
                Bad();
            program.state.success = op.at( "success" ).get<bool>();
            program.parser = static_cast<KI_EVAL::yyParser*>( KI_EVAL::ParseAlloc( Allocate ) );
            if( program.parser )
            {
                // ParseInit leaves this otherwise-unused callback slot indeterminate.
                // Initialize harness-owned storage before a destructor can fetch it.
                program.parser->pDocument = nullptr;
            }
        }
        else if( name == "free" )
        {
            Fields( op, { "op" } );
            KI_EVAL::ParseFree( program.parser, Free );
            program.parser = nullptr;
        }
        else if( name == "init" || name == "finalize" )
        {
            Fields( op, { "op" } );
            if( !program.parser )
                Bad();
            if( name == "init" )
                KI_EVAL::ParseInit( program.parser );
            else
                KI_EVAL::ParseFinalize( program.parser );
        }
        else if( name == "feed" )
        {
            Fields( op, { "op", "major", "token", "slot", "collector" } );
            int major = Integer( op.at( "major" ) );
            int slot = Integer( op.at( "slot" ) ), collector = Integer( op.at( "collector" ) );
            if( !program.parser || static_cast<unsigned char>( major ) >= YYNTOKEN
                || slot < 0 || slot >= 3 || collector < -1 || collector >= 3 )
                Bad();
            TOKEN_TYPE token = Token( op.at( "token" ) );
            g_errorCollector = collector < 0 ? nullptr : &program.collectors[collector];
            KI_EVAL::Parse( program.parser, major, token, &program.documents[slot] );
            g_errorCollector = nullptr;
        }
        else if( name == "fallback" )
        {
            Fields( op, { "op", "token" } );
            value = KI_EVAL::ParseFallback( Integer( op.at( "token" ) ) );
        }
        else if( name == "lookup" )
            value = Lookup( op );
        else
            Bad();
        steps.push_back( program.Snapshot( value ) );
    }
    return { { "steps", steps } };
}

JSON Run( const JSON& aInput )
{
    return oracle::RunIsolated( [&]
    {
        try
        {
            return Program( aInput );
        }
        catch( const nlohmann::json::exception& )
        {
            Bad();
        }
    } );
}
}

namespace oracle
{
void RegisterTextParser( REGISTRY& aRegistry )
{
    aRegistry.Add( UNIT_ID, "@build/common/text_eval/text_eval.c", Run );
}
}
