// SPDX-License-Identifier: GPL-3.0-or-later
// The preprocessor-branch probe of unit include.application.pure.p003.
//
// - import_export.h is compiled first with COMPILING_DLL defined, so KIFACE_API takes its
//   APIEXPORT branch (the adapter's own translation unit has the APIIMPORT branch).
// - json_common.h is compiled with its libc++ >= 19.1.2 branch selected: every header it
//   includes (<version>, <wx/unichar.h>, <nlohmann/json.hpp>, <kicommon.h>) is included
//   first, then _LIBCPP_VERSION is defined as 190102 for json_common.h alone, so only the
//   header's own conditional sees it. That compiles the pinned std::char_traits<wxUniChar>
//   specialisation unchanged against libstdc++, whose generic char_traits template the
//   specialisation replaces for wxUniChar in this translation unit only (no other oracle
//   translation unit names std::char_traits<wxUniChar>' members; libstdc++'s generic template
//   would put them in __gnu_cxx::char_traits). The steps call its members directly; pointers
//   are into one buffer, and an access the C++ would make outside it is refused as undefined.
#define COMPILING_DLL
#include <import_export.h>

#define INCLUDE_PURE_P003_STR( x ) #x
#define INCLUDE_PURE_P003_XSTR( x ) INCLUDE_PURE_P003_STR( x )

namespace
{
const char* const DLL_APIEXPORT = INCLUDE_PURE_P003_XSTR( APIEXPORT );
const char* const DLL_APIIMPORT = INCLUDE_PURE_P003_XSTR( APIIMPORT );
const char* const DLL_APILOCAL = INCLUDE_PURE_P003_XSTR( APILOCAL );
const char* const DLL_APIVISIBLE = INCLUDE_PURE_P003_XSTR( APIVISIBLE );
const char* const DLL_KIFACE_API = INCLUDE_PURE_P003_XSTR( KIFACE_API );
const char* const DLL_KIFACE_LOCAL = INCLUDE_PURE_P003_XSTR( KIFACE_LOCAL );
} // namespace

#include "include_pure_p003_probe.h"
#include "include_pure_p003_input.h"
#include <cstdio>
#include <cwchar>
#include <ios>
#include <string>
#include <version>
#include <wx/unichar.h>
#include <nlohmann/json.hpp>
#include <kicommon.h>

#if defined( _LIBCPP_VERSION )
#error "the probe selects json_common.h's libc++ branch itself"
#endif
#define _LIBCPP_VERSION 190102
#include <json_common.h>
#undef _LIBCPP_VERSION


nlohmann::json IncludePureP003DllMacros()
{
    return nlohmann::json{ { "APIEXPORT", DLL_APIEXPORT },   { "APIIMPORT", DLL_APIIMPORT },
                           { "APILOCAL", DLL_APILOCAL },     { "APIVISIBLE", DLL_APIVISIBLE },
                           { "KIFACE_API", DLL_KIFACE_API }, { "KIFACE_LOCAL", DLL_KIFACE_LOCAL } };
}


namespace
{
using namespace include_pure_p003_input;
using TRAITS = std::char_traits<wxUniChar>;


std::vector<wxUniChar> readBuffer( const JSON& aValue )
{
    std::vector<wxUniChar> out;

    for( const JSON& v : readList( aValue ) )
        out.emplace_back( readUnsigned( v ) );

    return out;
}


JSON bufferJson( const std::vector<wxUniChar>& aBuffer )
{
    JSON out = JSON::array();

    for( const wxUniChar& c : aBuffer )
        out.push_back( c.GetValue() );

    return out;
}


/// A count or index: 0..INT_MAX.
size_t readCount( const JSON& aValue )
{
    return static_cast<size_t>( readBounded( aValue, 0, INT_MAX ) );
}


/// An index into aBuffer forming a pointer: at most one past the end.
size_t readIndex( const JSON& aValue, const std::vector<wxUniChar>& aBuffer )
{
    const size_t index = readCount( aValue );

    if( index > aBuffer.size() )
        refuse( "index out of range" );

    return index;
}


/// [aStart, aStart + aCount) must lie in aBuffer when aCount elements are accessed.
void requireRange( const std::vector<wxUniChar>& aBuffer, size_t aStart, size_t aCount )
{
    if( aCount > aBuffer.size() || aStart > aBuffer.size() - aCount )
        refuse( UNDEFINED );
}


JSON step( const JSON& aStep )
{
    const JSON&       s = object( aStep );
    const std::string op = readOp( s );

    if( op == "assign1" )
    {
        checkKeys( s, { "op", "a", "b" } );
        wxUniChar       a( readUnsigned( s.at( "a" ) ) );
        const wxUniChar b( readUnsigned( s.at( "b" ) ) );
        TRAITS::assign( a, b );
        return a.GetValue();
    }

    if( op == "eq" || op == "lt" )
    {
        checkKeys( s, { "op", "a", "b" } );
        const wxUniChar a( readUnsigned( s.at( "a" ) ) );
        const wxUniChar b( readUnsigned( s.at( "b" ) ) );
        return op == "eq" ? TRAITS::eq( a, b ) : TRAITS::lt( a, b );
    }

    if( op == "compare" )
    {
        checkKeys( s, { "op", "s1", "s2", "n" } );
        const std::vector<wxUniChar> s1 = readBuffer( s.at( "s1" ) );
        const std::vector<wxUniChar> s2 = readBuffer( s.at( "s2" ) );
        const size_t                 n = readCount( s.at( "n" ) );

        // The loop reads s1[i] and s2[i] until they differ or n elements were compared.
        for( size_t i = 0; i < n; ++i )
        {
            if( i >= s1.size() || i >= s2.size() )
                refuse( UNDEFINED );

            if( s1[i] != s2[i] )
                break;
        }

        return TRAITS::compare( s1.data(), s2.data(), n );
    }

    if( op == "length" )
    {
        checkKeys( s, { "op", "s" } );
        const std::vector<wxUniChar> buffer = readBuffer( s.at( "s" ) );
        bool                         terminated = false;

        for( const wxUniChar& c : buffer )
            terminated = terminated || c == wxUniChar( 0 );

        if( !terminated )
            refuse( UNDEFINED );

        return TRAITS::length( buffer.data() );
    }

    if( op == "find" )
    {
        checkKeys( s, { "op", "s", "n", "a" } );
        const std::vector<wxUniChar> buffer = readBuffer( s.at( "s" ) );
        const size_t                 n = readCount( s.at( "n" ) );
        const wxUniChar              a( readUnsigned( s.at( "a" ) ) );

        for( size_t i = 0; i < n; ++i )
        {
            if( i >= buffer.size() )
                refuse( UNDEFINED );

            if( buffer[i] == a )
                break;
        }

        const wxUniChar* found = TRAITS::find( buffer.data(), n, a );
        return found ? JSON( found - buffer.data() ) : JSON();
    }

    if( op == "move" || op == "copy" )
    {
        checkKeys( s, { "op", "buffer", "dest", "src", "n" } );
        std::vector<wxUniChar> buffer = readBuffer( s.at( "buffer" ) );
        const size_t           dest = readIndex( s.at( "dest" ), buffer );
        const size_t           src = readIndex( s.at( "src" ), buffer );
        const size_t           n = readCount( s.at( "n" ) );

        // move touches nothing when n is 0 or the pointers are equal; copy when n is 0.
        if( n > 0 && ( op == "copy" || dest != src ) )
        {
            requireRange( buffer, dest, n );
            requireRange( buffer, src, n );
        }

        wxUniChar* r = op == "move" ? TRAITS::move( buffer.data() + dest, buffer.data() + src, n )
                                    : TRAITS::copy( buffer.data() + dest, buffer.data() + src, n );
        return JSON{ { "r", r - buffer.data() }, { "buffer", bufferJson( buffer ) } };
    }

    if( op == "assign" )
    {
        checkKeys( s, { "op", "buffer", "start", "n", "a" } );
        std::vector<wxUniChar> buffer = readBuffer( s.at( "buffer" ) );
        const size_t           start = readIndex( s.at( "start" ), buffer );
        const size_t           n = readCount( s.at( "n" ) );
        const wxUniChar        a( readUnsigned( s.at( "a" ) ) );

        if( n > 0 )
            requireRange( buffer, start, n );

        wxUniChar* r = TRAITS::assign( buffer.data() + start, n, a );
        return JSON{ { "r", r - buffer.data() }, { "buffer", bufferJson( buffer ) } };
    }

    if( op == "not_eof" )
    {
        checkKeys( s, { "op", "c" } );
        return TRAITS::not_eof( readInt( s.at( "c" ) ) );
    }

    if( op == "to_char_type" )
    {
        checkKeys( s, { "op", "c" } );
        return TRAITS::to_char_type( readInt( s.at( "c" ) ) ).GetValue();
    }

    if( op == "to_int_type" )
    {
        checkKeys( s, { "op", "c" } );
        return TRAITS::to_int_type( wxUniChar( readUnsigned( s.at( "c" ) ) ) );
    }

    if( op == "eq_int_type" )
    {
        checkKeys( s, { "op", "a", "b" } );
        const int a = readInt( s.at( "a" ) );
        const int b = readInt( s.at( "b" ) );
        return TRAITS::eq_int_type( a, b );
    }

    if( op == "eof" )
    {
        checkKeys( s, { "op" } );
        return TRAITS::eof();
    }

    refuse( "unknown operation" );
}
} // namespace


nlohmann::json IncludePureP003CharTraits( const nlohmann::json& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    JSON results = JSON::array();

    for( const JSON& raw : readList( aInput.at( "steps" ) ) )
        results.push_back( step( raw ) );

    return results;
}
