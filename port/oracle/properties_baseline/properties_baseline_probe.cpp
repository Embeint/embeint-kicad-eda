// SPDX-License-Identifier: GPL-3.0-or-later
// The registry-baseline probe executable (oracle-properties-probe): evidence that the property
// adapters' replies do not depend on what other sources register at static initialisation, and
// that their isolated requests do not leak into each other.
//
// It links the adapters of include.properties.application.ui.p002 and
// include.properties.application.ui.p001 (unchanged, the same files kicad-oracle compiles) with
// this file, which registers a probe class with the genuine pinned PROPERTY_MANAGER during static
// initialisation, as every EDA_ITEM-derived KiCad source does for its own class: two types, a
// property, an inheritance edge and a listener (so the manager is dirty, has classes, class names,
// listeners and an advanced listener handle before any request). It also links the pinned
// common/eda_item.cpp when the shared oracle does (eda-item-reference), so EDA_ITEM registers too.
// port/oracle/test_properties_baseline.py replays the same requests through kicad-oracle and this
// executable and requires byte-identical replies.
//
// It also registers a harness-only unit, never a port unit and never in kicad-oracle:
//
// - "lookup": the named class lookups a registry case makes, in an isolated child: whether the
//   class with the type-info name "class" has a class description, its registered name, and its
//   property names (GetProperties, which rebuilds the dirty manager in the child only). The hash
//   is std::_Hash_bytes of the Itanium type-info name, which is what typeid( T ).hash_code() is
//   on GCC's libstdc++ (the TYPE_HASH the classes registered under), so a class can be looked up
//   whether or not its type is visible here.
// - "mutate": registers type 0x5 (with InheritsAfter( 0x5, 0x6 )) and a listener on it, the
//   state a case naming base 0x5 would see. With "isolated": true it runs in a forked child, like
//   the adapters' registry requests, and changes nothing the next request sees; with false it
//   runs in the oracle process itself, the negative control proving that the replay detects a
//   leaked registration (type_cast cases with base 0x5 then report base_registered: true).
#include "isolation.h"
#include "registry.h"
#include <inspectable.h>
#include <properties/property.h>
#include <properties/property_mgr.h>
#include <bits/hash_bytes.h>
#include <wx/string.h>
#include <algorithm>
#include <cstring>
#include <stdexcept>
#include <string>
#include <vector>

/// A class registered at static initialisation, as an EDA_ITEM subclass registers itself. Global
/// (external linkage), so its type-info names are "30PROPERTIES_BASELINE_PROBE_ITEM" and
/// "33PROPERTIES_BASELINE_PROBE_DERIVED", which the lookup requests name.
class PROPERTIES_BASELINE_PROBE_ITEM : public INSPECTABLE
{
public:
    int  GetValue() const { return m_value; }
    void SetValue( int aValue ) { m_value = aValue; }

private:
    int m_value = 0;
};


class PROPERTIES_BASELINE_PROBE_DERIVED : public PROPERTIES_BASELINE_PROBE_ITEM
{
};


namespace
{
using oracle::JSON;
constexpr const char* PROBE_UNIT = "harness.properties-baseline-probe";


struct PROPERTIES_BASELINE_PROBE_DESC
{
    PROPERTIES_BASELINE_PROBE_DESC()
    {
        PROPERTY_MANAGER& propMgr = PROPERTY_MANAGER::Instance();
        REGISTER_TYPE( PROPERTIES_BASELINE_PROBE_ITEM );
        REGISTER_TYPE( PROPERTIES_BASELINE_PROBE_DERIVED );
        propMgr.AddProperty( new PROPERTY<PROPERTIES_BASELINE_PROBE_ITEM, int>(
                wxS( "Probe Value" ), &PROPERTIES_BASELINE_PROBE_ITEM::SetValue,
                &PROPERTIES_BASELINE_PROBE_ITEM::GetValue ) );
        propMgr.InheritsAfter( TYPE_HASH( PROPERTIES_BASELINE_PROBE_DERIVED ),
                               TYPE_HASH( PROPERTIES_BASELINE_PROBE_ITEM ) );
    }
} g_probeDesc;


// Constructed after the manager (whose static it constructs first), so destroyed before it.
PROPERTY_LISTENER_SUBSCRIPTION g_probeListener = PROPERTY_MANAGER::Instance().RegisterListener(
        TYPE_HASH( PROPERTIES_BASELINE_PROBE_ITEM ), []( INSPECTABLE*, PROPERTY_BASE*, COMMIT* ) {} );


/// typeid( T ).hash_code() of a type with this Itanium type-info name, on GCC's libstdc++.
size_t HashOfName( const std::string& aName )
{
    return std::_Hash_bytes( aName.data(), aName.size(), 0xc70f6907UL );
}


// Private members, through explicit instantiation (which does not check access).
#define PROBE_ACCESS( TAG, MEMBER )                                                              \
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

PROBE_ACCESS( PROBE_CLASS_NAMES, &PROPERTY_MANAGER::m_classNames )
PROBE_ACCESS( PROBE_CLASSES, &PROPERTY_MANAGER::m_classes )


void Keys( const JSON& aValue, std::initializer_list<const char*> aFields )
{
    if( aValue.size() != aFields.size() )
        throw std::invalid_argument( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aValue.contains( field ) )
            throw std::invalid_argument( "unexpected or missing field" );
    }
}


JSON Lookup( const std::string& aName )
{
    PROPERTY_MANAGER& pm = PROPERTY_MANAGER::Instance();
    const size_t      hash = HashOfName( aName );
    const auto&       names = pm.*Member( PROBE_CLASS_NAMES() );
    const auto        name = names.find( hash );
    std::vector<std::string> properties;

    for( PROPERTY_BASE* property : pm.GetProperties( hash ) )
        properties.push_back( property->Name().utf8_string() );

    std::sort( properties.begin(), properties.end() );

    return JSON{ { "registered", ( pm.*Member( PROBE_CLASSES() ) ).count( hash ) != 0 },
                 { "name", name == names.end() ? JSON( nullptr ) : JSON( name->second.utf8_string() ) },
                 { "properties", properties } };
}


JSON Mutate()
{
    PROPERTY_MANAGER& pm = PROPERTY_MANAGER::Instance();
    pm.RegisterType( 0x5, wxS( "PROPERTIES_BASELINE_PROBE_LEAK" ) );
    pm.InheritsAfter( 0x5, 0x6 );
    // Deliberately never unregistered: a leaked listener, as a leaked subscription would be.
    new PROPERTY_LISTENER_SUBSCRIPTION(
            pm.RegisterListener( 0x5, []( INSPECTABLE*, PROPERTY_BASE*, COMMIT* ) {} ) );
    return JSON{ { "mutated", true } };
}


JSON run( const JSON& aInput )
{
    if( !aInput.is_object() || !aInput.contains( "op" ) || !aInput.at( "op" ).is_string() )
        throw std::invalid_argument( "expected op string" );

    const std::string op = aInput.at( "op" ).get<std::string>();

    if( op == "lookup" )
    {
        Keys( aInput, { "op", "class" } );

        if( !aInput.at( "class" ).is_string() )
            throw std::invalid_argument( "expected string" );

        const std::string name = aInput.at( "class" ).get<std::string>();
        return oracle::RunIsolated( [&]() { return Lookup( name ); } );
    }

    if( op == "mutate" )
    {
        Keys( aInput, { "op", "isolated" } );

        if( !aInput.at( "isolated" ).is_boolean() )
            throw std::invalid_argument( "expected bool" );

        if( aInput.at( "isolated" ).get<bool>() )
            return oracle::RunIsolated( Mutate );

        return Mutate();
    }

    throw std::invalid_argument( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterPropertiesP002( REGISTRY& aRegistry );
void RegisterPropertiesP001( REGISTRY& aRegistry );

// registry.cpp, compiled with ORACLE_SUBSET_REGISTRY for this executable, registers these only.
void RegisterSubset( REGISTRY& aRegistry )
{
    RegisterPropertiesP002( aRegistry );
    RegisterPropertiesP001( aRegistry );
    aRegistry.Add( PROBE_UNIT, "port/oracle/properties_baseline/properties_baseline_probe.cpp", run );
}
} // namespace oracle
