// SPDX-License-Identifier: GPL-3.0-or-later
// A narrow driver over the same compiled adapter and complete genuine TLS source.
// It permits checking the pinned math library without loading unrelated GUI DSOs.
#include "protocol.h"
#include "oracle_provenance.h"
#include <cmath>
#include <dlfcn.h>
#include <gnu/libc-version.h>
#include <iostream>
#include <string>
namespace oracle { void RegisterTextEvalFoundation( REGISTRY& ); }
int main( int argc, char** argv )
{
    try
    {
        oracle::REGISTRY registry;
        oracle::RegisterTextEvalFoundation( registry );
        if( argc == 2 && std::string( argv[1] ) == "--provenance" )
        {
            const auto shared = oracle::JSON::parse( ORACLE_PROVENANCE );
            oracle::JSON out;
            for( const char* key : { "kicad_pin", "overlay_revision", "overlay_dirty_at_export",
                                    "source_manifest_sha256", "overlay_files_sha256",
                                    "compilers", "compiler_targets", "floating_point" } )
                out[key] = shared.at( key );
            out["driver"] = "text-eval-probe; same original adapter, TLS TU and protocol";
            out["system_libc_version"] = std::string( "glibc " ) + gnu_get_libc_version();
            out["wx_runtime"] = "not linked; genuine headers only";
            Dl_info info{};
            auto function = static_cast<double (*)( double, double )>( &std::fmod );
            if( !dladdr( reinterpret_cast<void*>( function ), &info ) || !info.dli_fname )
                throw std::runtime_error( "cannot identify actual math library" );
            out["math_library_path"] = info.dli_fname;
            std::cout << out.dump() << '\n';
            return 0;
        }
        if( argc != 1 )
            return 2;
        std::string line;
        while( std::getline( std::cin, line ) )
            std::cout << oracle::Dispatch( line, registry ).dump() << std::endl;
    }
    catch( const std::exception& error )
    {
        std::cerr << error.what() << '\n';
        return 1;
    }
    return 0;
}
