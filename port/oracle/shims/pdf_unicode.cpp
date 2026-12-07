// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include <plotters/pdf_unicode.h>
#include <cstdint>
#include <limits>

namespace oracle
{
static JSON RunPdfUnicode( const JSON& aInput )
{
    if( !aInput.is_object() || aInput.size() != 1 || !aInput.contains( "codepoint" ) )
        throw std::invalid_argument( "expected codepoint field" );

    const JSON& value = aInput.at( "codepoint" );

    if( !value.is_number_integer()
        || ( value.is_number_unsigned()
             ? value.get<uint64_t>() > std::numeric_limits<uint32_t>::max()
             : value.get<int64_t>() < 0
                   || value.get<int64_t>() > std::numeric_limits<uint32_t>::max() ) )
    {
        throw std::invalid_argument( "codepoint outside uint32" );
    }

    return JSON{ { "hex", FormatPdfUtf16Hex( value.get<uint32_t>() ) } };
}

void RegisterPdfUnicode( REGISTRY& aRegistry )
{
    aRegistry.Add( "common.plotters.application.pure.p001", "common/plotters/pdf_unicode.cpp",
                   RunPdfUnicode );
}
} // namespace oracle
