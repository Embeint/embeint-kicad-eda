// SPDX-License-Identifier: GPL-3.0-or-later
// Only the unchanged pinned parser supplies trees and source exceptions.
#include "registry.h"
#include "isolation.h"
#include "sexpr_codec.h"
#include <sexpr/sexpr.h>
#include <sexpr/sexpr_parser.h>
#include <sexpr/sexpr_exception.h>
#include <string_utils.h>
#include <wx/ffile.h>
#include <algorithm>
#include <bit>
#include <cstdio>
#include <map>
#include <memory>
#include <string>
#include <unistd.h>
namespace
{
using oracle::JSON;
constexpr const char* UNIT_ID = "libs.sexpr.application.ui.p001";
constexpr const char* WHITE = " \t\n\r\b\f\v";
void                  keys( const JSON& v, std::initializer_list<const char*> wanted )
{
    if( !v.is_object() )
        throw std::invalid_argument( "expected object" );
    if( v.size() != wanted.size() )
        throw std::invalid_argument( "unexpected or missing field" );
    for( const char* k : wanted )
        if( !v.contains( k ) )
            throw std::invalid_argument( "unexpected or missing field" );
}
std::string text( const JSON& v )
{
    if( !v.is_string() )
        throw std::invalid_argument( "expected string: kind" );
    return v.get<std::string>();
}
std::string unhex( const JSON& v )
{
    if( !v.is_string() )
        throw std::invalid_argument( "invalid hex" );
    auto s = v.get<std::string>();
    if( s.size() % 2 || s.size() > 131072 )
        throw std::invalid_argument( "invalid hex" );
    auto digit = []( char c )
    {
        if( c >= '0' && c <= '9' )
            return c - '0';
        if( c >= 'a' && c <= 'f' )
            return c - 'a' + 10;
        throw std::invalid_argument( "invalid hex" );
    };
    std::string out;
    for( size_t i = 0; i < s.size(); i += 2 )
        out.push_back( static_cast<char>( digit( s[i] ) * 16 + digit( s[i + 1] ) ) );
    return out;
}
std::string hex( const std::string& s )
{
    const char* chars = "0123456789abcdef";
    std::string out;
    for( unsigned char c : s )
    {
        out += chars[c >> 4];
        out += chars[c & 15];
    }
    return out;
}
JSON exception( const char* type, const char* what )
{
    return { { "exception", { { "type", type }, { "what", hex( what ) } } } };
}
bool whitespace( char c )
{
    return std::string( WHITE ).find( c ) != std::string::npos;
}
// Guard precisely an actually reached uninitialized double read. Two distinct
// initialized outputs distinguish no write from false-with-partial-assignment.
void checkedDouble( const std::string& token )
{
    double   a = 17, b = -29;
    wxString str( token );
    str.ToCDouble( &a );
    str.ToCDouble( &b );
    if( std::bit_cast<uint64_t>( a ) != std::bit_cast<uint64_t>( b ) )
        throw std::invalid_argument( "undefined sexpr operation" );
}
void guard( const std::string& s, size_t& pos, size_t depth )
{
    if( depth > 128 )
        throw std::invalid_argument( "parser recursion limit" );
    while( pos < s.size() )
    {
        char c = s[pos];
        if( whitespace( c ) )
        {
            ++pos;
            continue;
        }
        if( c == '(' )
        {
            ++pos;
            while( pos < s.size() && s[pos] != ')' )
            {
                if( whitespace( s[pos] ) )
                {
                    ++pos;
                    continue;
                }
                guard( s, pos, depth + 1 );
            }
            if( pos < s.size() )
                ++pos;
            return;
        }
        if( c == ')' )
            return;
        if( c == '"' )
        {
            ++pos;
            while( pos < s.size() )
            {
                if( s[pos] == '\\' )
                {
                    if( ++pos == s.size() )
                        return;
                    ++pos;
                    continue;
                }
                if( s[pos] == '"' )
                {
                    ++pos;
                    return;
                }
                ++pos;
            }
            return;
        }
        size_t end = s.find_first_of( std::string( WHITE ) + "()", pos );
        if( end == std::string::npos )
        {
            pos = s.size();
            return;
        }
        auto token = s.substr( pos, end - pos );
        bool numeric = token.find_first_not_of( "0123456789." ) == std::string::npos
                       || ( token.size() > 1 && token[0] == '-'
                            && token.find_first_not_of( "0123456789.", 1 ) == std::string::npos );
        if( numeric && token.find( '.' ) != std::string::npos )
            checkedDouble( token );
        pos = end;
        return;
    }
}
void guard( const std::string& s )
{
    size_t pos = 0;
    guard( s, pos, 0 );
}
struct Fixture
{
    std::string                     directory;
    std::string                     previous;
    std::map<wxString, std::string> files;
    Fixture()
    {
        char* old = getcwd( nullptr, 0 );
        if( !old )
            throw std::runtime_error( "parser fixture cwd" );
        previous = old;
        free( old );
        char  temp[] = "/tmp/kicad-sexpr-parser-XXXXXX";
        char* path = mkdtemp( temp );
        if( !path )
            throw std::runtime_error( "parser fixture directory" );
        directory = path;
        if( chdir( path ) )
        {
            rmdir( path );
            throw std::runtime_error( "parser fixture cwd" );
        }
    }
    void install( const JSON& values )
    {
        if( !values.is_array() || values.size() > 8 )
            throw std::invalid_argument( "expected bounded files" );
        for( const auto& value : values )
        {
            keys( value, { "name", "bytes" } );
            auto raw = unhex( value.at( "name" ) );
            auto name = From_UTF8( raw.c_str() );
            if( name.utf8_str().length() > 255 )
                throw std::invalid_argument( "fixture filename" );
            if( name.empty() || name == "." || name == ".." || name.Find( '/' ) != wxNOT_FOUND
                || name.Find( '\\' ) != wxNOT_FOUND || name.find( wxUniChar( 0 ) ) != wxString::npos )
                throw std::invalid_argument( "fixture filename" );
            if( files.contains( name ) )
                throw std::invalid_argument( "duplicate fixture filename" );
            auto    data = unhex( value.at( "bytes" ) );
            wxFFile file( name, "wb" );
            if( !file.IsOpened() || file.Write( data.data(), data.size() ) != data.size() )
                throw std::runtime_error( "parser fixture write" );
            files.emplace( name, std::move( data ) );
        }
    }
    ~Fixture()
    {
        for( const auto& [name, data] : files )
        {
            auto bytes = name.utf8_str();
            std::remove( bytes.data() );
        }
        if( !previous.empty() )
        {
            [[maybe_unused]] int status = chdir( previous.c_str() );
        }
        if( !directory.empty() )
            rmdir( directory.c_str() );
    }
};
JSON run( const JSON& input )
{
    if( !input.contains( "op" ) )
        throw std::invalid_argument( "missing: op" );
    if( !input.at( "op" ).is_string() )
        throw std::invalid_argument( "expected string: op" );
    if( input.at( "op" ) != "program" )
        throw std::invalid_argument( "unknown parser operation" );
    keys( input, { "op", "files", "steps" } );
    return oracle::RunIsolated(
            [&]()
            {
                Fixture fixture;
                fixture.install( input.at( "files" ) );
                if( !input.at( "steps" ).is_array() || input.at( "steps" ).size() > 256 )
                    throw std::invalid_argument( "expected bounded steps" );
                auto parser = std::make_unique<SEXPR::PARSER>();
                JSON out = JSON::array();
                for( const auto& step : input.at( "steps" ) )
                {
                    if( !step.is_object() )
                        throw std::invalid_argument( "expected object" );
                    if( !step.contains( "kind" ) )
                        throw std::invalid_argument( "missing: kind" );
                    auto kind = text( step.at( "kind" ) );
                    if( kind == "reset" )
                    {
                        keys( step, { "kind" } );
                        parser = std::make_unique<SEXPR::PARSER>();
                        out.push_back( { { "reset", true } } );
                        continue;
                    }
                    std::string bytes;
                    if( kind == "parse" )
                    {
                        keys( step, { "kind", "bytes" } );
                        bytes = unhex( step.at( "bytes" ) );
                        guard( bytes );
                    }
                    else if( kind == "parse_file" || kind == "get_file" )
                    {
                        keys( step, { "kind", "name" } );
                        bytes = unhex( step.at( "name" ) );
                        // All actual opens belong to this request's temporary cwd.
                        // Missing basenames still execute the genuine failure path.
                        auto decoded = From_UTF8( bytes.c_str() );
                        if( decoded == "." || decoded == ".." || decoded.Find( '/' ) != wxNOT_FOUND
                            || decoded.Find( '\\' ) != wxNOT_FOUND )
                            throw std::invalid_argument( "unowned fixture path" );
                        if( kind == "parse_file" )
                        {
                            auto name = From_UTF8( bytes.c_str() );
                            auto found = fixture.files.find( name );
                            if( found != fixture.files.end() && !found->second.empty() )
                                guard( found->second );
                        }
                    }
                    else
                        throw std::invalid_argument( "unknown parser step" );
                    try
                    {
                        if( kind == "get_file" )
                            out.push_back( { { "bytes", hex( SEXPR::PARSER::GetFileContents( bytes ) ) } } );
                        else
                        {
                            auto tree = kind == "parse" ? parser->Parse( bytes ) : parser->ParseFromFile( bytes );
                            out.push_back( { { "tree", tree ? oracle::DumpSexpr( tree.get() ) : JSON( nullptr ) } } );
                        }
                    }
                    catch( const SEXPR::PARSE_EXCEPTION& e )
                    {
                        out.push_back( exception( "SEXPR::PARSE_EXCEPTION", e.what() ) );
                    }
                    catch( const std::length_error& e )
                    {
                        out.push_back( exception( "std::length_error", e.what() ) );
                    }
                    catch( const std::bad_alloc& e )
                    {
                        out.push_back( exception( "std::bad_alloc", e.what() ) );
                    }
                }
                return JSON{ { "steps", out } };
            } );
}
} // namespace
namespace oracle
{
void RegisterSexprParser( REGISTRY& registry )
{
    registry.Add( UNIT_ID, "libs/sexpr/sexpr_parser.cpp", run );
}
} // namespace oracle
