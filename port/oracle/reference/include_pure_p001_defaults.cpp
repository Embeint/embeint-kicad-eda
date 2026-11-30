// SPDX-License-Identifier: GPL-3.0-or-later
// Probe of unit include.application.pure.p001 for the default arguments of the pinned
// include/build_version.h, clipboard.h and common.h.
//
// The functions carrying default arguments are defined in other units' sources
// (common/build_version.cpp, clipboard.cpp, common.cpp; not compiled here). This translation
// unit includes the unchanged pinned headers with only those declarations renamed and defines
// recording bodies for the renamed functions, never a genuine symbol: a call that omits
// trailing arguments records what the header's declaration supplied. Pointer arguments are
// host tokens (addresses inside g_tokens, never dereferenced).
#define GetVersionInfoData INCLUDE_PURE_P001_GetVersionInfoData
#include <build_version.h>
#undef GetVersionInfoData
#define AddPngToClipboardData INCLUDE_PURE_P001_AddPngToClipboardData
#include <clipboard.h>
#undef AddPngToClipboardData
#define EnsureFileDirectoryExists INCLUDE_PURE_P001_EnsureFileDirectoryExists
#define ExpandEnvVarSubstitutions INCLUDE_PURE_P001_ExpandEnvVarSubstitutions
#define ExpandTextVars INCLUDE_PURE_P001_ExpandTextVars
#define ExpandPathVariables INCLUDE_PURE_P001_ExpandPathVariables
#define ResolveProjectPath INCLUDE_PURE_P001_ResolveProjectPath
#include <common.h>
#undef ResolveProjectPath
#undef ExpandPathVariables
#undef ExpandTextVars
#undef ExpandEnvVarSubstitutions
#undef EnsureFileDirectoryExists

#include "reference/include_pure_p001_input.h"
#include "registry.h"
#include <wx/filename.h>

using namespace include_pure_p001_input;

namespace
{
constexpr int TOKENS = 4;

char g_tokens[TOKENS];

/// The running request's events (one request at a time).
JSON* g_events = nullptr;


JSON token( const void* aPointer )
{
    if( !aPointer )
        return nullptr;

    return static_cast<const char*>( aPointer ) - g_tokens;
}


std::string utf8( const wxString& aText )
{
    return aText.utf8_string();
}


void record( JSON aEvent )
{
    g_events->push_back( std::move( aEvent ) );
}


/// A host token: an index below TOKENS, or null.
template <typename T>
T* pointer( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;

    const int n = readInt( aValue );

    if( n < 0 || n >= TOKENS )
        refuse( "integer out of range" );

    return reinterpret_cast<T*>( &g_tokens[n] );
}


wxString wx( const JSON& aValue )
{
    const std::string text = readString( aValue );
    return wxString::FromUTF8( text.data(), text.size() );
}
} // namespace


// The recording bodies of the renamed declarations.

wxString INCLUDE_PURE_P001_GetVersionInfoData( const wxString& aTitle, bool aHtml, bool aBrief )
{
    record( JSON::array( { "GetVersionInfoData", utf8( aTitle ), aHtml, aBrief } ) );
    return wxString();
}


bool INCLUDE_PURE_P001_AddPngToClipboardData( wxDataObjectComposite* aData,
                                              const wxMemoryBuffer& aPngData,
                                              const wxImage* aFallbackImage )
{
    record( JSON::array( { "AddPngToClipboardData", token( aData ), aPngData.GetDataLen(),
                           token( aFallbackImage ) } ) );
    return true;
}


bool INCLUDE_PURE_P001_EnsureFileDirectoryExists( wxFileName* aTargetFullFileName,
                                                  const wxString& aBaseFilename,
                                                  REPORTER* aReporter )
{
    record( JSON::array( { "EnsureFileDirectoryExists", token( aTargetFullFileName ),
                           utf8( aBaseFilename ), token( aReporter ) } ) );
    return true;
}


const wxString INCLUDE_PURE_P001_ExpandEnvVarSubstitutions( const wxString& aString,
                                                            const PROJECT* aProject,
                                                            bool aAllowEscapes )
{
    record( JSON::array( { "ExpandEnvVarSubstitutions", utf8( aString ), token( aProject ),
                           aAllowEscapes } ) );
    return wxString();
}


wxString INCLUDE_PURE_P001_ExpandTextVars( const wxString& aSource,
                                           const std::function<bool( wxString* )>* aResolver,
                                           RESOLUTION_CONTEXT aContext, int aDepth )
{
    record( JSON::array( { "ExpandTextVars", utf8( aSource ), token( aResolver ),
                           static_cast<int>( aContext ), aDepth } ) );
    return wxString();
}


wxString INCLUDE_PURE_P001_ExpandPathVariables( const wxString& aPath, const PROJECT* aProject,
                                                const std::function<bool( wxString* )>* aTextResolver )
{
    record( JSON::array( { "ExpandPathVariables", utf8( aPath ), token( aProject ),
                           token( aTextResolver ) } ) );
    return wxString();
}


wxString INCLUDE_PURE_P001_ResolveProjectPath( const wxString& aPath, const PROJECT* aProject,
                                               const std::function<bool( wxString* )>* aTextResolver )
{
    record( JSON::array( { "ResolveProjectPath", utf8( aPath ), token( aProject ),
                           token( aTextResolver ) } ) );
    return wxString();
}


namespace
{
using RESOLVER = const std::function<bool( wxString* )>;


void call( const JSON& aCall )
{
    const JSON& c = object( aCall );
    checkKeys( c, { "fn", "args" } );
    const std::string name = readString( c.at( "fn" ) );
    const JSON&       args = array( c.at( "args" ) );
    const size_t      n = args.size();

    auto arity = [&]( size_t aLow, size_t aHigh )
    {
        if( n < aLow || n > aHigh )
            refuse( "wrong argument count" );
    };

    if( name == "GetVersionInfoData" )
    {
        arity( 1, 3 );
        const wxString title = wx( args[0] );

        if( n == 1 )
        {
            INCLUDE_PURE_P001_GetVersionInfoData( title );
        }
        else if( n == 2 )
        {
            INCLUDE_PURE_P001_GetVersionInfoData( title, readBool( args[1] ) );
        }
        else
        {
            const bool html = readBool( args[1] );
            INCLUDE_PURE_P001_GetVersionInfoData( title, html, readBool( args[2] ) );
        }
    }
    else if( name == "AddPngToClipboardData" )
    {
        arity( 1, 2 );
        wxDataObjectComposite* data = pointer<wxDataObjectComposite>( args[0] );
        wxMemoryBuffer         png;

        if( n == 1 )
            INCLUDE_PURE_P001_AddPngToClipboardData( data, png );
        else
            INCLUDE_PURE_P001_AddPngToClipboardData( data, png, pointer<const wxImage>( args[1] ) );
    }
    else if( name == "EnsureFileDirectoryExists" )
    {
        arity( 2, 3 );
        wxFileName*    file = pointer<wxFileName>( args[0] );
        const wxString base = wx( args[1] );

        if( n == 2 )
            INCLUDE_PURE_P001_EnsureFileDirectoryExists( file, base );
        else
            INCLUDE_PURE_P001_EnsureFileDirectoryExists( file, base, pointer<REPORTER>( args[2] ) );
    }
    else if( name == "ExpandEnvVarSubstitutions" )
    {
        arity( 2, 3 );
        const wxString s = wx( args[0] );
        const PROJECT* project = pointer<const PROJECT>( args[1] );

        if( n == 2 )
            INCLUDE_PURE_P001_ExpandEnvVarSubstitutions( s, project );
        else
            INCLUDE_PURE_P001_ExpandEnvVarSubstitutions( s, project, readBool( args[2] ) );
    }
    else if( name == "ExpandTextVars" )
    {
        arity( 3, 4 );
        const wxString source = wx( args[0] );
        RESOLVER*      resolver = pointer<RESOLVER>( args[1] );
        const int      context = readInt( args[2] );

        // RESOLUTION_CONTEXT is unscoped without a fixed type: values 0..7.
        if( context < 0 || context > 7 )
            refuse( UNDEFINED );

        const auto value = static_cast<RESOLUTION_CONTEXT>( context );

        if( n == 3 )
            INCLUDE_PURE_P001_ExpandTextVars( source, resolver, value );
        else
            INCLUDE_PURE_P001_ExpandTextVars( source, resolver, value, readInt( args[3] ) );
    }
    else if( name == "ExpandPathVariables" || name == "ResolveProjectPath" )
    {
        arity( 2, 3 );
        const wxString path = wx( args[0] );
        const PROJECT* project = pointer<const PROJECT>( args[1] );
        const bool     paths = name == "ExpandPathVariables";

        if( n == 2 )
        {
            if( paths )
                INCLUDE_PURE_P001_ExpandPathVariables( path, project );
            else
                INCLUDE_PURE_P001_ResolveProjectPath( path, project );
        }
        else
        {
            RESOLVER* resolver = pointer<RESOLVER>( args[2] );

            if( paths )
                INCLUDE_PURE_P001_ExpandPathVariables( path, project, resolver );
            else
                INCLUDE_PURE_P001_ResolveProjectPath( path, project, resolver );
        }
    }
    else
    {
        refuse( "unknown function" );
    }
}
} // namespace


namespace oracle
{
JSON IncludePureP001Defaults( const JSON& aInput )
{
    checkKeys( aInput, { "op", "calls" } );
    JSON events = JSON::array();
    g_events = &events;

    try
    {
        for( const JSON& c : readList( aInput.at( "calls" ) ) )
            call( c );
    }
    catch( ... )
    {
        g_events = nullptr;
        throw;
    }

    g_events = nullptr;
    return events;
}
} // namespace oracle
