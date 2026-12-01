// SPDX-License-Identifier: GPL-3.0-or-later
// The properties bootstrap executable (oracle-properties-bootstrap) for unit
// include.properties.application.ui.p002: PROPERTY_MANAGER's private constructor, observed
// absolutely.
//
// The shared oracle observes the property registry relative to KiCad's initialised state
// (shims/properties_p002.cpp): every EDA_ITEM-derived source registers its class with
// PROPERTY_MANAGER::Instance() during static initialisation, so the singleton's absolute contents
// there depend on what else is linked. The constructor's own initial state is still compared,
// here: this executable links only the properties foundation (the properties-reference archive
// and what it needs), registers only this adapter, and no object in it calls Instance() before a
// request. PROPERTY_MANAGER's constructor and destructor are private and the pinned class is not
// changed, so a fresh manager per request comes from process isolation, not from the class: each
// request runs in a forked child of a parent that has never called Instance() (checked through
// the function-local static's guard, instance_guard.cpp), so its first Instance() call runs the
// genuine constructor.
//
// - "bootstrap_instance": PROPERTY_MANAGER::Instance() called "calls" times in a process where it
//   had never been called, and the private members its private constructor initialised (read
//   through explicit-instantiation member pointers): the reply the shared oracle's "instance"
//   gave before the registry-baseline contract (port/findings/properties-baseline-harness.md).
//
// Any other operation is refused with "unknown operation". rust/kicad-properties-shim mirrors
// this file's validation order and messages for "bootstrap_instance".
#include "isolation.h"
#include "registry.h"
#include <properties/property_mgr.h>
#include <climits>
#include <cstdint>
#include <initializer_list>
#include <stdexcept>
#include <string>

namespace
{
using oracle::JSON;
constexpr const char* PROPERTIES_UNIT = "include.properties.application.ui.p002";

[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}

// Private members, through explicit instantiation (which does not check access).
#define BOOTSTRAP_ACCESS( TAG, MEMBER )                                                          \
    struct TAG                                                                                   \
    {                                                                                            \
        friend auto Member( TAG );                                                               \
    };                                                                                           \
    template <auto M>                                                                            \
    struct TAG##_ACCESS                                                                          \
    {                                                                                            \
        friend auto Member( TAG ) { return M; }                                                  \
    };                                                                                           \
    template struct TAG##_ACCESS<MEMBER>;

BOOTSTRAP_ACCESS( PM_CLASS_NAMES, &PROPERTY_MANAGER::m_classNames )
BOOTSTRAP_ACCESS( PM_CLASSES, &PROPERTY_MANAGER::m_classes )
BOOTSTRAP_ACCESS( PM_DIRTY, &PROPERTY_MANAGER::m_dirty )
BOOTSTRAP_ACCESS( PM_LISTENERS, &PROPERTY_MANAGER::m_listeners )
BOOTSTRAP_ACCESS( PM_NEXT_HANDLE, &PROPERTY_MANAGER::m_nextListenerHandle )
BOOTSTRAP_ACCESS( PM_MANAGED_COMMIT, &PROPERTY_MANAGER::m_managedCommit )

} // namespace

namespace oracle
{
/// Whether Instance() has constructed the manager in this process: the Itanium guard of its
/// function-local static (instance_guard.cpp, a separate file that never calls Instance()).
bool PropertyManagerConstructed();
} // namespace oracle

namespace
{
bool ConstructedBefore()
{
    return oracle::PropertyManagerConstructed();
}


std::string Hex16( uint64_t aValue )
{
    static const char digits[] = "0123456789abcdef";
    std::string       text( 16, '0' );

    for( int i = 15; i >= 0; --i )
    {
        text[i] = digits[aValue & 0xf];
        aValue >>= 4;
    }

    return text;
}


void Keys( const JSON& aValue, std::initializer_list<const char*> aFields )
{
    if( aValue.size() != aFields.size() )
        Fail( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aValue.contains( field ) )
            Fail( "unexpected or missing field" );
    }
}


/// A JSON integer in [aMin, aMax] (the shared adapter's Signed, for positive bounds).
int64_t Signed( const JSON& aValue, int64_t aMin, int64_t aMax )
{
    if( !aValue.is_number_integer() )
        Fail( "integer out of range" );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();

        if( number > static_cast<uint64_t>( aMax ) || number < static_cast<uint64_t>( aMin ) )
            Fail( "integer out of range" );

        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();

    if( number < aMin || number > aMax )
        Fail( "integer out of range" );

    return number;
}


JSON RunBootstrapInstance( const JSON& aInput )
{
    Keys( aInput, { "op", "calls" } );
    const int64_t calls = Signed( aInput.at( "calls" ), 1, 8 );

    // Fail closed: a manager constructed before the request would make this an observation of
    // whatever constructed it, not of the private constructor.
    if( ConstructedBefore() )
        throw std::runtime_error( "PROPERTY_MANAGER constructed before the bootstrap request" );

    PROPERTY_MANAGER* first = &PROPERTY_MANAGER::Instance();

    if( !ConstructedBefore() )
        throw std::runtime_error( "PROPERTY_MANAGER guard not set by Instance()" );

    bool same = true;

    for( int64_t i = 1; i < calls; ++i )
        same = same && &PROPERTY_MANAGER::Instance() == first;

    const PROPERTY_MANAGER& pm = PROPERTY_MANAGER::Instance();

    return JSON{ { "same", same },
                 { "dirty", pm.*Member( PM_DIRTY() ) },
                 { "managed_commit_null", pm.*Member( PM_MANAGED_COMMIT() ) == nullptr },
                 { "next_listener_handle", Hex16( pm.*Member( PM_NEXT_HANDLE() ) ) },
                 { "class_names", ( pm.*Member( PM_CLASS_NAMES() ) ).size() },
                 { "classes", ( pm.*Member( PM_CLASSES() ) ).size() },
                 { "listeners", ( pm.*Member( PM_LISTENERS() ) ).size() } };
}


JSON run( const JSON& aInput )
{
    if( !aInput.is_object() )
        Fail( "expected object" );

    if( !aInput.contains( "op" ) || !aInput.at( "op" ).is_string() )
        Fail( "expected op string" );

    if( aInput.at( "op" ).get<std::string>() != "bootstrap_instance" )
        Fail( "unknown operation" );

    // A forked child of a parent that has never constructed the manager.
    return oracle::RunIsolated( [&]() { return RunBootstrapInstance( aInput ); } );
}
} // namespace


namespace oracle
{
// registry.cpp, compiled with ORACLE_SUBSET_REGISTRY for this executable, registers only this.
void RegisterSubset( REGISTRY& aRegistry )
{
    // The parent never constructs the manager; check that nothing linked did so either.
    if( ConstructedBefore() )
        throw std::logic_error( "PROPERTY_MANAGER constructed during static initialisation" );

    aRegistry.Add( PROPERTIES_UNIT, "include/properties/property_mgr.h", run );
}
} // namespace oracle
