// SPDX-License-Identifier: GPL-3.0-or-later
// Source-unit oracle: every owned call uses the single genuine properties-reference archive.
// P002Root/Base/Item, descriptor pointer arenas and object dynamic lists are labelled fixtures;
// no application-class construction is qualified. All singleton effects run in RunIsolated.
#include "registry.h"
#include "isolation.h"
#include <properties/property.h>
#include <properties/property_mgr.h>
#include <properties/std_optional_variants.h>
#include <properties/wx_any_utils.h>
#include <inspectable.h>
#include <geometry/eda_angle.h>
#include <gal/color4d.h>
#include <math/box2.h>
#include <kiid.h>
#include <layer_ids.h>
#include <wx/debug.h>
#include <algorithm>
#include <array>
#include <bit>
#include <climits>
#include <cstdint>
#include <cstring>
#include <map>
#include <memory>
#include <new>
#include <optional>
#include <set>
#include <string>
#include <vector>

// Named global fixture types: their Itanium type names are part of the tested ABI.
static std::map<const INSPECTABLE*, std::vector<PROPERTY_BASE*>> fixtureDynamic;
struct P002Root : INSPECTABLE
{
    std::vector<PROPERTY_BASE*> GetDynamicProperties() const override { return fixtureDynamic.at( this ); }
};
struct P002Base : INSPECTABLE
{
    std::vector<PROPERTY_BASE*> GetDynamicProperties() const override { return fixtureDynamic.at( this ); }
};
struct P002Item : P002Root, P002Base
{
    std::vector<PROPERTY_BASE*> GetDynamicProperties() const override
    {
        return fixtureDynamic.at( static_cast<const P002Root*>( this ) );
    }
};
namespace
{
using oracle::JSON;
[[noreturn]] void Fail( const std::string& message )
{
    throw std::invalid_argument( message );
}
void Keys( const JSON& v, std::initializer_list<const char*> fields )
{
    if( !v.is_object() || v.size() != fields.size() )
        Fail( "unexpected or missing field" );
    for( auto field : fields )
        if( !v.contains( field ) )
            Fail( "unexpected or missing field" );
}
const JSON& Get( const JSON& v, const char* key )
{
    if( !v.contains( key ) )
        Fail( "unexpected or missing field" );
    return v.at( key );
}
std::string Text( const JSON& v, const char* key )
{
    const auto& x = Get( v, key );
    if( !x.is_string() )
        Fail( "expected string" );
    return x.get<std::string>();
}
const JSON& Array( const JSON& v )
{
    if( !v.is_array() )
        Fail( "expected array" );
    if( v.size() > 64 )
        Fail( "too many steps" );
    return v;
}
bool Bool( const JSON& v )
{
    if( !v.is_boolean() )
        Fail( "expected bool" );
    return v.get<bool>();
}
int64_t Signed( const JSON& v, int64_t min = INT64_MIN, int64_t max = INT64_MAX )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > uint64_t( INT64_MAX ) ) )
        Fail( "integer out of range" );
    auto n = v.get<int64_t>();
    if( n < min || n > max )
        Fail( "integer out of range" );
    return n;
}
uint64_t Unsigned( const JSON& v, uint64_t max = UINT64_MAX )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        Fail( "integer out of range" );
    auto n = v.get<uint64_t>();
    if( n > max )
        Fail( "integer out of range" );
    return n;
}
size_t Index( const JSON& v, size_t count )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) || v.get<uint64_t>() >= count )
        Fail( "index out of range" );
    return v.get<size_t>();
}
uint64_t Hex( const JSON& v, size_t length = 16 )
{
    if( !v.is_string() )
        Fail( "invalid hex" );
    const auto s = v.get<std::string>();
    if( s.size() != length || s.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        Fail( "invalid hex" );
    return std::stoull( s, nullptr, 16 );
}
std::string Hex16( uint64_t n )
{
    char s[17];
    std::snprintf( s, sizeof( s ), "%016llx", static_cast<unsigned long long>( n ) );
    return s;
}
wxString Units( const JSON& v )
{
    if( !v.is_array() )
        Fail( "expected array" );
    if( v.size() > 256 )
        Fail( "too many units" );
    std::wstring out;
    for( const auto& x : v )
        out.push_back( static_cast<wchar_t>( Signed( x, INT32_MIN, INT32_MAX ) ) );
    return wxString( out.data(), out.size() );
}
JSON UnitsJson( const wxString& v )
{
    JSON out = JSON::array();
    for( size_t i = 0; i < v.size(); ++i )
        out.push_back( static_cast<int32_t>( v.wc_str()[i] ) );
    return out;
}
TYPE_ID Type( const JSON& v )
{
    if( !v.is_string() )
        Fail( "unknown class" );
    const auto s = v.get<std::string>();
    if( s == "root" )
        return TYPE_HASH( P002Root );
    if( s == "base" )
        return TYPE_HASH( P002Base );
    if( s == "item" )
        return TYPE_HASH( P002Item );
    return Hex( v );
}
wxAny Any( const JSON& v )
{
    if( !v.is_object() )
        Fail( "expected object" );
    const auto type = Text( v, "type" );
    if( type == "null" || type == "unsupported" )
    {
        Keys( v, { "type" } );
        return type == "null" ? wxAny() : wxAny( std::array<int, 2>{ 1, 2 } );
    }
    if( type == "double" || type == "float" || type == "angle" )
    {
        Keys( v, { "type", "bits" } );
        if( type == "float" )
            return wxAny( std::bit_cast<float>( static_cast<uint32_t>( Hex( Get( v, "bits" ), 8 ) ) ) );
        const auto d = std::bit_cast<double>( Hex( Get( v, "bits" ) ) );
        if( type == "angle" )
            return wxAny( EDA_ANGLE( d, DEGREES_T ) );
        return wxAny( d );
    }
    if( type == "string" )
    {
        Keys( v, { "type", "units" } );
        return wxAny( Units( Get( v, "units" ) ) );
    }
    if( type == "optional_double" )
    {
        Keys( v, { "type", "bits" } );
        const auto& b = Get( v, "bits" );
        return wxAny( b.is_null() ? std::optional<double>{}
                                  : std::optional<double>{ std::bit_cast<double>( Hex( b ) ) } );
    }
    if( type == "vector" )
    {
        Keys( v, { "type", "x", "y" } );
        return wxAny( VECTOR2I( Signed( Get( v, "x" ), INT32_MIN, INT32_MAX ),
                                Signed( Get( v, "y" ), INT32_MIN, INT32_MAX ) ) );
    }
    if( type == "box" )
    {
        Keys( v, { "type", "x", "y", "w", "h" } );
        BOX2I b;
        b.SetOrigin( VECTOR2I( Signed( Get( v, "x" ), INT32_MIN, INT32_MAX ),
                               Signed( Get( v, "y" ), INT32_MIN, INT32_MAX ) ) );
        b.SetSize( VECTOR2L( Signed( Get( v, "w" ), INT32_MIN, INT32_MAX ),
                             Signed( Get( v, "h" ), INT32_MIN, INT32_MAX ) ) );
        return wxAny( b );
    }
    if( type == "std_string" || type == "kiid" )
    {
        Keys( v, { "type", "bytes" } );
        std::string b;
        for( const auto& x : Array( Get( v, "bytes" ) ) )
            b.push_back( static_cast<char>( Unsigned( x, 255 ) ) );
        if( type == "std_string" )
            return wxAny( b );
        if( b.size() != 16 )
            Fail( "expected 16 bytes" );
        // UUID bytes are explicit fixture state, parsed through the genuine KIID string constructor.
        static constexpr char digits[] = "0123456789abcdef";
        std::string           uuid;
        for( size_t i = 0; i < 16; ++i )
        {
            if( i == 4 || i == 6 || i == 8 || i == 10 )
                uuid += '-';
            auto c = static_cast<unsigned char>( b[i] );
            uuid += digits[c >> 4];
            uuid += digits[c & 15];
        }
        return wxAny( KIID( uuid ) );
    }
    if( type == "color" )
    {
        Keys( v, { "type", "bits" } );
        const auto& bits = Array( Get( v, "bits" ) );
        if( bits.size() != 4 )
            Fail( "expected 4 channels" );
        KIGFX::COLOR4D c;
        c.r = std::bit_cast<double>( Hex( bits[0] ) );
        c.g = std::bit_cast<double>( Hex( bits[1] ) );
        c.b = std::bit_cast<double>( Hex( bits[2] ) );
        c.a = std::bit_cast<double>( Hex( bits[3] ) );
        return wxAny( c );
    }
    Keys( v, { "type", "value" } );
    const auto& value = Get( v, "value" );
    if( type == "optional_int" )
        return wxAny( value.is_null()
                              ? std::optional<int>{}
                              : std::optional<int>{ static_cast<int>( Signed( value, INT32_MIN, INT32_MAX ) ) } );
    if( type == "bool" )
        return wxAny( Bool( value ) );
    if( type == "signed_char" )
        return wxAny( static_cast<signed char>( Signed( value, INT8_MIN, INT8_MAX ) ) );
    if( type == "short" )
        return wxAny( static_cast<short>( Signed( value, INT16_MIN, INT16_MAX ) ) );
    if( type == "int" )
        return wxAny( static_cast<int>( Signed( value, INT32_MIN, INT32_MAX ) ) );
    if( type == "long" )
        return wxAny( static_cast<long>( Signed( value ) ) );
    if( type == "long_long" )
        return wxAny( static_cast<long long>( Signed( value ) ) );
    if( type == "unsigned_char" )
        return wxAny( static_cast<unsigned char>( Unsigned( value, UINT8_MAX ) ) );
    if( type == "unsigned_short" )
        return wxAny( static_cast<unsigned short>( Unsigned( value, UINT16_MAX ) ) );
    if( type == "unsigned_int" )
        return wxAny( static_cast<unsigned>( Unsigned( value, UINT32_MAX ) ) );
    if( type == "unsigned_long" )
        return wxAny( static_cast<unsigned long>( Unsigned( value ) ) );
    if( type == "unsigned_long_long" )
        return wxAny( static_cast<unsigned long long>( Unsigned( value ) ) );
    if( type == "layer" )
        return wxAny( static_cast<PCB_LAYER_ID>( Signed( value, 0, 127 ) ) );
    Fail( "unknown type" );
}
JSON* assertions = nullptr;
void  Record( const wxString&, int line, const wxString& function, const wxString& condition, const wxString& message )
{
    if( assertions )
        assertions->push_back( JSON{ { "line", line },
                                     { "function", function.ToStdString() },
                                     { "condition", condition.ToStdString() },
                                     { "message", message.ToStdString() } } );
}
struct Assertions
{
    wxAssertHandler_t old;
    explicit Assertions( JSON& out ) :
            old( wxSetAssertHandler( Record ) )
    {
        assertions = &out;
    }
    ~Assertions()
    {
        wxSetAssertHandler( old );
        assertions = nullptr;
    }
};
template <class O, class B>
PROPERTY_BASE* Make( void* memory, const wxString& name )
{
    return new( memory ) DUMMY_PROPERTY<O, int, B>( name );
}
template <class O>
PROPERTY_BASE* MakeBase( void* memory, const JSON& v, const wxString& name )
{
    const auto base = Text( v, "base" );
    if( base == "root" )
        return Make<O, P002Root>( memory, name );
    if( base == "base" )
        return Make<O, P002Base>( memory, name );
    if( base == "item" )
        return Make<O, P002Item>( memory, name );
    Fail( "unknown class" );
}
JSON Registry( const JSON& v )
{
    Keys( v, { "op", "properties", "objects", "steps" } );
    const auto& descriptions = Array( Get( v, "properties" ) );
    auto&       manager = PROPERTY_MANAGER::Instance();
    JSON        assertionList = JSON::array();
    Assertions  scope( assertionList );
    // Fixture allocator supplies ascending genuine pointer ranks before construction, so the
    // same explicit host arena can be replayed portably without assuming malloc address order.
    std::vector<void*> memory;
    for( size_t i = 0; i < descriptions.size(); ++i )
        memory.push_back( ::operator new( sizeof( DUMMY_PROPERTY<P002Root, int> ) ) );
    std::sort( memory.begin(), memory.end(), std::less<void*>{} );
    std::vector<PROPERTY_BASE*> properties;
    for( size_t i = 0; i < descriptions.size(); ++i )
    {
        const auto& d = descriptions[i];
        Keys( d, { "owner", "base", "name", "available", "writeable" } );
        const auto     name = Units( Get( d, "name" ) );
        const auto     owner = Text( d, "owner" );
        PROPERTY_BASE* p = nullptr;
        if( owner == "root" )
            p = MakeBase<P002Root>( memory[i], d, name );
        else if( owner == "base" )
            p = MakeBase<P002Base>( memory[i], d, name );
        else if( owner == "item" )
            p = MakeBase<P002Item>( memory[i], d, name );
        else
            Fail( "unknown class" );
        const bool available = Bool( Get( d, "available" ) ), writeable = Bool( Get( d, "writeable" ) );
        p->SetAvailableFunc(
                [available]( INSPECTABLE* )
                {
                    return available;
                } );
        p->SetWriteableFunc(
                [writeable]( INSPECTABLE* )
                {
                    return writeable;
                } );
        properties.push_back( p );
    }
    std::vector<std::unique_ptr<P002Root>> roots;
    std::vector<std::unique_ptr<P002Base>> bases;
    std::vector<std::unique_ptr<P002Item>> items;
    std::vector<INSPECTABLE*>              objects;
    for( const auto& o : Array( Get( v, "objects" ) ) )
    {
        Keys( o, { "type", "dynamic" } );
        const auto   t = Type( Get( o, "type" ) );
        INSPECTABLE* object = nullptr;
        if( t == TYPE_HASH( P002Root ) )
        {
            roots.push_back( std::make_unique<P002Root>() );
            object = roots.back().get();
        }
        else if( t == TYPE_HASH( P002Base ) )
        {
            bases.push_back( std::make_unique<P002Base>() );
            object = bases.back().get();
        }
        else if( t == TYPE_HASH( P002Item ) )
        {
            items.push_back( std::make_unique<P002Item>() );
            object = static_cast<P002Root*>( items.back().get() );
        }
        else
            Fail( "unknown class" );
        std::vector<PROPERTY_BASE*> dynamic;
        for( const auto& p : Array( Get( o, "dynamic" ) ) )
            dynamic.push_back( properties[Index( p, properties.size() )] );
        fixtureDynamic.emplace( object, std::move( dynamic ) );
        objects.push_back( object );
    }
    auto id = [&]( PROPERTY_BASE* p ) -> JSON
    {
        if( !p )
            return nullptr;
        const auto it = std::find( properties.begin(), properties.end(), p );
        if( it == properties.end() )
            throw std::runtime_error( "foreign property pointer" );
        return static_cast<size_t>( it - properties.begin() );
    };
    auto ids = [&]( const auto& list )
    {
        JSON result = JSON::array();
        for( auto p : list )
            result.push_back( id( p ) );
        return result;
    };
    std::vector<bool> deleted( properties.size(), false ), registered( properties.size(), false );
    auto              prop = [&]( const JSON& s )
    {
        auto i = Index( Get( s, "property" ), properties.size() );
        if( deleted[i] )
            Fail( "undefined registry operation" );
        return properties[i];
    };
    std::vector<TYPE_ID> named;
    auto                 nameClass = [&]( TYPE_ID t )
    {
        if( std::find( named.begin(), named.end(), t ) == named.end() )
            named.push_back( t );
    };
    JSON                                                  events = JSON::array(), out = JSON::array();
    std::vector<PROPERTY_LISTENER_SUBSCRIPTION>           subscriptions;
    std::vector<std::unique_ptr<PROPERTY_COMMIT_HANDLER>> commits;
    P002Item                                              castObject;
    const auto        pointerBase = reinterpret_cast<uintptr_t>( static_cast<P002Root*>( &castObject ) );
    std::set<TYPE_ID> casts;
    std::map<TYPE_ID, std::vector<TYPE_ID>> edges;
    auto checkPath = [&]( auto& self, TYPE_ID derived, std::optional<TYPE_ID> target, std::set<TYPE_ID>& path ) -> bool
    {
        if( target && derived == *target )
            return true;
        if( path.contains( derived ) )
            Fail( "undefined registry operation" );
        path.insert( derived );
        for( auto base : edges[derived] )
            if( self( self, base, target, path ) )
            {
                path.erase( derived );
                return true;
            }
        path.erase( derived );
        return false;
    };
    auto checkRebuild = [&]()
    {
        for( const auto& [derived, unused] : edges )
        {
            std::set<TYPE_ID> path;
            checkPath( checkPath, derived, std::nullopt, path );
        }
    };

    for( const auto& s : Array( Get( v, "steps" ) ) )
    {
        if( !s.is_object() )
            Fail( "expected object" );
        const auto op = Text( s, "op" );
        JSON       result = nullptr;
        try
        {
            if( op == "register" )
            {
                Keys( s, { "op", "class", "name" } );
                auto t = Type( Get( s, "class" ) );
                nameClass( t );
                manager.RegisterType( t, Units( Get( s, "name" ) ) );
            }
            else if( op == "add" || op == "replace" )
            {
                if( op == "add" )
                    Keys( s, { "op", "property", "group" } );
                else
                    Keys( s, { "op", "property", "group", "base", "name" } );
                auto p = prop( s );
                auto pi = Index( Get( s, "property" ), properties.size() );
                if( registered[pi] )
                    Fail( "undefined registry operation" );
                nameClass( p->OwnerHash() );
                auto added = op == "add"
                                     ? &manager.AddProperty( p, Units( Get( s, "group" ) ) )
                                     : &manager.ReplaceProperty( Type( Get( s, "base" ) ), Units( Get( s, "name" ) ), p,
                                                                 Units( Get( s, "group" ) ) );
                result = id( added );
                registered[pi] = true;
                if( added != p )
                    deleted[Index( Get( s, "property" ), properties.size() )] = true;
            }
            else if( op == "inherit" )
            {
                Keys( s, { "op", "class", "base" } );
                auto t = Type( Get( s, "class" ) ), base = Type( Get( s, "base" ) );
                nameClass( t );
                nameClass( base );
                manager.InheritsAfter( t, base );
                edges[t].push_back( base );
            }
            else if( op == "mask" )
            {
                Keys( s, { "op", "class", "base", "name" } );
                auto t = Type( Get( s, "class" ) );
                nameClass( t );
                manager.Mask( t, Type( Get( s, "base" ) ), Units( Get( s, "name" ) ) );
            }
            else if( op == "override" )
            {
                Keys( s, { "op", "class", "base", "name", "writeable", "value" } );
                const auto&                         value = Get( s, "value" );
                std::function<bool( INSPECTABLE* )> func;
                if( !value.is_null() )
                {
                    bool b = Bool( value );
                    func = [b]( INSPECTABLE* )
                    {
                        return b;
                    };
                }
                auto t = Type( Get( s, "class" ) );
                nameClass( t );
                if( Bool( Get( s, "writeable" ) ) )
                    manager.OverrideWriteability( t, Type( Get( s, "base" ) ), Units( Get( s, "name" ) ),
                                                  std::move( func ) );
                else
                    manager.OverrideAvailability( t, Type( Get( s, "base" ) ), Units( Get( s, "name" ) ),
                                                  std::move( func ) );
            }
            else if( op == "available" || op == "writeable" )
            {
                Keys( s, { "op", "class", "property", "object" } );
                auto object =
                        Get( s, "object" ).is_null() ? nullptr : objects[Index( Get( s, "object" ), objects.size() )];
                auto p = prop( s );
                auto t = Type( Get( s, "class" ) );
                result = op == "available" ? manager.IsAvailableFor( t, p, object )
                                           : manager.IsWriteableFor( t, p, object );
            }
            else if( op == "snapshot" )
            {
                Keys( s, { "op", "class" } );
                auto t = Type( Get( s, "class" ) );
                checkRebuild();
                JSON       display = JSON::array(), groups = JSON::array();
                const auto propertiesOut = ids( manager.GetProperties( t ) );
                for( auto [p, d] : manager.GetDisplayOrder( t ) )
                    display.push_back( JSON::array( { id( p ), d } ) );
                for( const auto& group : manager.GetGroupDisplayOrder( t ) )
                    groups.push_back( UnitsJson( group ) );
                result = JSON{ { "properties", propertiesOut }, { "display", display }, { "groups", groups } };
            }
            else if( op == "lookup" )
            {
                Keys( s, { "op", "class", "name" } );
                checkRebuild();
                result = id( manager.GetProperty( Type( Get( s, "class" ) ), Units( Get( s, "name" ) ) ) );
            }
            else if( op == "is_a" )
            {
                Keys( s, { "op", "class", "base" } );
                std::set<TYPE_ID> path;
                checkPath( checkPath, Type( Get( s, "class" ) ), Type( Get( s, "base" ) ), path );
                result = manager.IsOfType( Type( Get( s, "class" ) ), Type( Get( s, "base" ) ) );
            }
            else if( op == "all" )
            {
                Keys( s, { "op" } );
                result = JSON::array();
                for( const auto& info : manager.GetAllClasses() )
                    if( std::find( named.begin(), named.end(), info.type ) != named.end() )
                        result.push_back( JSON{ { "type", Hex16( info.type ) },
                                                { "name", UnitsJson( info.name ) },
                                                { "properties", ids( info.properties ) } } );
            }
            else if( op == "rebuild" )
            {
                Keys( s, { "op" } );
                checkRebuild();
                manager.Rebuild();
            }
            else if( op == "object_properties" )
            {
                Keys( s, { "op", "object" } );
                checkRebuild();
                result = ids( manager.GetProperties( objects[Index( Get( s, "object" ), objects.size() )] ) );
            }
            else if( op == "object_lookup" )
            {
                Keys( s, { "op", "object", "name" } );
                checkRebuild();
                result = id( manager.GetProperty( objects[Index( Get( s, "object" ), objects.size() )],
                                                  Units( Get( s, "name" ) ) ) );
            }
            else if( op == "common" )
            {
                Keys( s, { "op", "objects" } );
                std::vector<const INSPECTABLE*> os;
                for( const auto& o : Array( Get( s, "objects" ) ) )
                {
                    if( o.is_null() )
                        os.push_back( nullptr );
                    else
                        os.push_back( objects[Index( o, objects.size() )] );
                }
                if( !os.empty() && os.front() == nullptr )
                    Fail( "undefined registry operation" );
                auto common = os.empty() ? std::vector<PROPERTY_BASE*>{} : fixtureDynamic.at( os.front() );
                for( size_t i = 1; i < os.size() && !common.empty(); ++i )
                {
                    if( !os[i] )
                        Fail( "undefined registry operation" );
                    auto next = fixtureDynamic.at( os[i] );
                    std::erase_if( common,
                                   [&]( auto p )
                                   {
                                       return std::none_of( next.begin(), next.end(),
                                                            [&]( auto q )
                                                            {
                                                                return p->Name() == q->Name();
                                                            } );
                                   } );
                }
                result = ids( manager.GetCommonDynamicProperties( os ) );
            }
            else if( op == "listen_empty" )
            {
                Keys( s, { "op", "class" } );
                subscriptions.push_back( manager.RegisterListener( Type( Get( s, "class" ) ), {} ) );
                result = subscriptions.size() - 1;
            }
            else if( op == "listen" )
            {
                Keys( s, { "op", "class", "tag" } );
                auto tag = Signed( Get( s, "tag" ), INT32_MIN, INT32_MAX );
                subscriptions.push_back( manager.RegisterListener(
                        Type( Get( s, "class" ) ),
                        [&, tag]( INSPECTABLE* o, PROPERTY_BASE* p, COMMIT* c )
                        {
                            JSON object = nullptr;
                            if( o )
                            {
                                auto it = std::find( objects.begin(), objects.end(), o );
                                if( it == objects.end() )
                                    throw std::runtime_error( "foreign object" );
                                object = it - objects.begin();
                            }
                            events.push_back( JSON::array(
                                    { tag, object, id( p ),
                                      c ? JSON( reinterpret_cast<uintptr_t>( c ) - 1 ) : JSON( nullptr ) } ) );
                        } ) );
                result = subscriptions.size() - 1;
            }
            else if( op == "reset" )
            {
                Keys( s, { "op", "subscription" } );
                subscriptions[Index( Get( s, "subscription" ), subscriptions.size() )].reset();
            }
            else if( op == "change" )
            {
                Keys( s, { "op", "object", "property" } );
                manager.PropertyChanged( objects[Index( Get( s, "object" ), objects.size() )],
                                         Get( s, "property" ).is_null() ? nullptr : prop( s ) );
            }
            else if( op == "begin" )
            {
                Keys( s, { "op", "commit" } );
                const auto& c = Get( s, "commit" );
                commits.push_back( std::make_unique<PROPERTY_COMMIT_HANDLER>(
                        c.is_null() ? nullptr : reinterpret_cast<COMMIT*>( Unsigned( c, 3 ) + 1 ) ) );
            }
            else if( op == "end" )
            {
                Keys( s, { "op" } );
                if( commits.empty() )
                    Fail( "no managed handler" );
                commits.pop_back();
            }
            else if( op == "cast_add" )
            {
                Keys( s, { "op", "base" } );
                const auto base = Text( s, "base" );
                if( base == "root" )
                {
                    manager.AddTypeCast( new TYPE_CAST<P002Root, P002Item>() );
                    casts.insert( TYPE_HASH( P002Root ) );
                }
                else if( base == "base" )
                {
                    manager.AddTypeCast( new TYPE_CAST<P002Base, P002Item>() );
                    casts.insert( TYPE_HASH( P002Base ) );
                }
                else
                    Fail( "unknown class" );
            }
            else if( op == "cast" )
            {
                Keys( s, { "op", "class", "target", "source" } );
                auto        base = Type( Get( s, "class" ) ), target = Type( Get( s, "target" ) );
                const auto& src = Get( s, "source" );
                const void* pointer =
                        src.is_null() ? nullptr : reinterpret_cast<const void*>( pointerBase + Unsigned( src, 64 ) );
                if( pointer && base != target && target == TYPE_HASH( P002Item ) && casts.contains( base ) )
                {
                    const auto offset =
                            base == TYPE_HASH( P002Base )
                                    ? reinterpret_cast<uintptr_t>( static_cast<P002Base*>( &castObject ) ) - pointerBase
                                    : 0;
                    if( Unsigned( src, 64 ) != offset )
                        Fail( "undefined registry operation" );
                }
                auto cast = manager.TypeCast( pointer, base, target );
                result = cast ? JSON( reinterpret_cast<uintptr_t>( cast ) - pointerBase ) : JSON( nullptr );
            }
            else
                Fail( "unknown step" );
            out.push_back( JSON{ { "ok", result } } );
        }
        catch( const std::bad_function_call& )
        {
            out.push_back( JSON{ { "throw", "bad_function_call" } } );
        }
        catch( const std::invalid_argument& )
        {
            throw;
        }
        catch( const std::runtime_error& e )
        {
            out.push_back( JSON{ { "throw", "runtime_error" }, { "what", e.what() } } );
        }
    }
    while( !commits.empty() )
        commits.pop_back();
    subscriptions.clear();
    return JSON{ { "steps", out }, { "events", events }, { "assertions", assertionList } };
}
JSON ListenerReentry()
{
    auto&                                       manager = PROPERTY_MANAGER::Instance();
    P002Item                                    item;
    JSON                                        events = JSON::array();
    std::unique_ptr<PROPERTY_COMMIT_HANDLER>    handler;
    std::vector<PROPERTY_LISTENER_SUBSCRIPTION> retained;
    retained.push_back( manager.RegisterListener(
            TYPE_HASH( P002Item ),
            [&]( INSPECTABLE*, PROPERTY_BASE*, COMMIT* commit )
            {
                events.push_back( JSON::array( { 1, commit ? JSON( 1 ) : JSON( nullptr ) } ) );
                manager.InheritsAfter( TYPE_HASH( P002Item ), TYPE_HASH( P002Root ) );
                handler = std::make_unique<PROPERTY_COMMIT_HANDLER>( reinterpret_cast<COMMIT*>( 2 ) );
                retained.push_back( manager.RegisterListener(
                        TYPE_HASH( P002Root ),
                        [&]( INSPECTABLE*, PROPERTY_BASE*, COMMIT* commit )
                        {
                            events.push_back( JSON::array( { 3, commit ? JSON( 1 ) : JSON( nullptr ) } ) );
                        } ) );
            } ) );
    retained.push_back( manager.RegisterListener( TYPE_HASH( P002Item ),
                                                  [&]( INSPECTABLE*, PROPERTY_BASE*, COMMIT* commit )
                                                  {
                                                      events.push_back( JSON::array(
                                                              { 2, commit ? JSON( 1 ) : JSON( nullptr ) } ) );
                                                  } ) );
    manager.PropertyChanged( static_cast<P002Root*>( &item ), nullptr );
    handler.reset();
    retained.clear();
    return events;
}
JSON Run( const JSON& v )
{
    if( !v.is_object() )
        Fail( "expected object" );
    const auto op = Text( v, "op" );
    if( op == "listener_reentry" )
    {
        Keys( v, { "op" } );
        return oracle::RunIsolated(
                [&]
                {
                    return ListenerReentry();
                } );
    }
    if( op == "registry" )
        return oracle::RunIsolated(
                [&]
                {
                    return Registry( v );
                } );
    if( op == "equals" )
    {
        Keys( v, { "op", "a", "b", "choices" } );
        auto       a = Any( Get( v, "a" ) ), b = Any( Get( v, "b" ) );
        const bool choices = Bool( Get( v, "choices" ) );
        if( choices && a.CheckType<double>() && std::isnan( a.As<double>() ) )
            Fail( "undefined registry operation" );
        if( choices && b.CheckType<double>() && std::isnan( b.As<double>() ) )
        {
            int scratch = 0;
            if( a.GetAs<int>( &scratch ) )
                Fail( "undefined registry operation" );
        }
        // Genuine DUMMY_PROPERTY supplies PROPERTY_BASE::HasChoices through its choices callback.
        DUMMY_PROPERTY<P002Root, int> property( wxT( "fixture" ) );
        if( choices )
            property.SetChoicesFunc(
                    []( INSPECTABLE* )
                    {
                        return wxPGChoices();
                    } );
        return KiWxAnyEquals( a, b, choices ? &property : nullptr );
    }
    if( op == "optional_eq" )
    {
        Keys( v, { "op", "a", "b" } );
        const auto                                                   a = Any( Get( v, "a" ) ), b = Any( Get( v, "b" ) );
        std::unique_ptr<wxVariantData, void ( * )( wxVariantData* )> lhs( nullptr,
                                                                          []( wxVariantData* p )
                                                                          {
                                                                              if( p )
                                                                                  p->DecRef();
                                                                          } ),
                rhs( nullptr,
                     []( wxVariantData* p )
                     {
                         if( p )
                             p->DecRef();
                     } );
        if( a.CheckType<std::optional<int>>() )
            lhs.reset( new STD_OPTIONAL_INT_VARIANT_DATA( a.As<std::optional<int>>() ) );
        else if( a.CheckType<std::optional<double>>() )
            lhs.reset( new STD_OPTIONAL_DOUBLE_VARIANT_DATA( a.As<std::optional<double>>() ) );
        else
            Fail( "expected optional lhs" );
        if( b.CheckType<std::optional<int>>() )
            rhs.reset( new STD_OPTIONAL_INT_VARIANT_DATA( b.As<std::optional<int>>() ) );
        else if( b.CheckType<std::optional<double>>() )
            rhs.reset( new STD_OPTIONAL_DOUBLE_VARIANT_DATA( b.As<std::optional<double>>() ) );
        if( rhs )
            return lhs->Eq( *rhs );
        wxVariant other( false );
        return lhs->Eq( *other.GetData() );
    }
    Fail( "unknown operation" );
}
} // namespace
namespace oracle
{
void RegisterPropertiesSourceP002( REGISTRY& registry )
{
    PROPERTY_MANAGER::Instance();
    registry.Add( "common.properties.application.ui.p002", "common/properties/property_mgr.cpp", Run );
}
} // namespace oracle
