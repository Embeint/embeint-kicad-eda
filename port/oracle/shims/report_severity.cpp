// SPDX-License-Identifier: GPL-3.0-or-later
// Only the unchanged pinned wxString formatter supplies values.
#include "registry.h"
#include <widgets/report_severity.h>
#include <limits>
namespace oracle
{
static JSON RunReportSeverity( const JSON& input )
{
    if( !input.is_object() || input.size() != 1 || !input.contains( "mask" ) )
        throw std::invalid_argument( "expected mask field" );
    const auto& value = input.at( "mask" );
    if( !value.is_number_integer()
        || ( value.is_number_unsigned() ? value.get<uint64_t>() > INT32_MAX
                                        : value.get<int64_t>() < INT32_MIN || value.get<int64_t>() > INT32_MAX ) )
        throw std::invalid_argument( "mask outside int32" );
    const wxString text = formatSeverities( value.get<int>() );
    const auto     utf8 = text.ToUTF8();
    return JSON{ { "text", std::string( utf8.data(), utf8.length() ) } };
}
void RegisterReportSeverity( REGISTRY& registry )
{
    registry.Add( "common.widgets.application.thin.replacement.p001", "common/widgets/report_severity.cpp",
                  RunReportSeverity );
}
} // namespace oracle
