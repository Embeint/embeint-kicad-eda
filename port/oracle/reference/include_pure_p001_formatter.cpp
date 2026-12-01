// SPDX-License-Identifier: GPL-3.0-or-later
// Probe of unit include.application.pure.p001 for the pinned include/column_formatter.h.
//
// COLUMN_FORMATTER binds a REPORTER&, so the request needs a genuine REPORTER object. REPORTER's
// key function, Report( const KI_ERROR& ), is defined in common/reporter.cpp (another unit, not
// compiled here), so a REPORTER's vtable is emitted only there. This translation unit therefore
// includes the unchanged pinned column_formatter.h (and through it reporter.h and
// units_provider.h) with REPORTER and COLUMN_FORMATTER renamed, and defines only the renamed
// class's Report( const KI_ERROR& ) (unreachable: it throws), never a genuine REPORTER symbol.
// The constructor and destructor compared are the header's unchanged bodies. UNITS_PROVIDER is
// genuine: its virtual members are inline, and the ORIGIN_TRANSFORMS and EDA_UNIT_UTILS symbols
// they reach are the pinned common/origin_transforms.cpp and eda_units.cpp of
// properties-reference.
#define REPORTER INCLUDE_PURE_P001_REPORTER
#define COLUMN_FORMATTER INCLUDE_PURE_P001_COLUMN_FORMATTER
#include <column_formatter.h>
#undef COLUMN_FORMATTER
#undef REPORTER

#include "reference/include_pure_p001_input.h"
#include "registry.h"
#include <array>
#include <memory>

using namespace include_pure_p001_input;


INCLUDE_PURE_P001_REPORTER& INCLUDE_PURE_P001_REPORTER::Report( const KI_ERROR& )
{
    throw std::logic_error( "include.application.pure.p001: REPORTER::Report( KI_ERROR ) is not reached" );
}


namespace
{
constexpr size_t HOST_OBJECTS = 4;


/// A REPORTER subclass; only its identity is observed.
struct HOST_REPORTER : INCLUDE_PURE_P001_REPORTER
{
};


/// Reads the protected members.
struct FORMATTER : INCLUDE_PURE_P001_COLUMN_FORMATTER
{
    using INCLUDE_PURE_P001_COLUMN_FORMATTER::INCLUDE_PURE_P001_COLUMN_FORMATTER;

    template <typename T, size_t N>
    static JSON index( const std::array<std::unique_ptr<T>, N>& aAll, const void* aOne )
    {
        for( size_t i = 0; i < N; ++i )
        {
            if( aAll[i].get() == aOne )
                return i;
        }

        return nullptr;
    }

    JSON state( const std::array<std::unique_ptr<UNITS_PROVIDER>, HOST_OBJECTS>& aProviders,
                const std::array<std::unique_ptr<HOST_REPORTER>, HOST_OBJECTS>& aReporters ) const
    {
        return JSON{ { "units_provider", index( aProviders, &m_unitsProvider ) },
                     { "include_units", m_includeUnits },
                     { "bool_format", static_cast<int>( m_boolFormat ) },
                     { "reporter", index( aReporters, static_cast<const void*>( &m_reporter ) ) } };
    }
};


size_t readIndex( const JSON& aValue )
{
    const int n = readInt( aValue );

    if( n < 0 || size_t( n ) >= HOST_OBJECTS )
        refuse( "integer out of range" );

    return size_t( n );
}
} // namespace


namespace oracle
{
JSON IncludePureP001ColumnFormatter( const JSON& aInput )
{
    checkKeys( aInput, { "op", "units_provider", "include_units", "bool_format", "reporter" } );

    std::array<std::unique_ptr<UNITS_PROVIDER>, HOST_OBJECTS> providers;
    std::array<std::unique_ptr<HOST_REPORTER>, HOST_OBJECTS>  reporters;

    for( size_t i = 0; i < HOST_OBJECTS; ++i )
    {
        providers[i] = std::make_unique<UNITS_PROVIDER>( pcbIUScale, EDA_UNITS::MM );
        reporters[i] = std::make_unique<HOST_REPORTER>();
    }

    UNITS_PROVIDER& provider = *providers[readIndex( aInput.at( "units_provider" ) )];
    const bool      includeUnits = readBool( aInput.at( "include_units" ) );
    // BOOL_FORMAT is an enum class (underlying type int): every int is a value.
    const auto      boolFormat = static_cast<INCLUDE_PURE_P001_COLUMN_FORMATTER::BOOL_FORMAT>(
            readInt( aInput.at( "bool_format" ) ) );
    HOST_REPORTER&  reporter = *reporters[readIndex( aInput.at( "reporter" ) )];

    auto       formatter = std::make_unique<FORMATTER>( provider, includeUnits, boolFormat, reporter );
    const JSON result = formatter->state( providers, reporters );
    formatter.reset();
    return result;
}
} // namespace oracle
