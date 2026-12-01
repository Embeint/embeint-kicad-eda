// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.properties.application.ui.p002: the inline bodies of the pinned
// include/properties/property_mgr.h, property_validators.h and std_optional_variants.h.
//
// - "type_name": typeid( T ).name() and typeid( T ).hash_code() (TYPE_HASH) of a fixed list of
//   types, LOCAL_TYPE (internal linkage, so libstdc++ marks its name with '*') included.
// - "hash_bytes": std::_Hash_bytes( bytes, size, seed ), the hash behind hash_code().
// - "instance": PROPERTY_MANAGER::Instance() called "calls" times: whether every call returned
//   the same manager, and what the calls changed in it (the request-local deltas of the private
//   members, read through explicit-instantiation member pointers), relative to the state the
//   request started from.
// - "subscription": a program of PROPERTY_LISTENER_SUBSCRIPTION default, value and move
//   constructions, move assignments and reset() calls, then every subscription's m_type and
//   m_handle. The subscriptions live in a std::deque, so moving one never relocates another.
// - "type_cast": PROPERTY_MANAGER::TypeCast (const, or the inline non-const forwarder) on
//   Instance(), and whether the base it looks up is a registered class (the named lookup the
//   case depends on); a source is null or one of four distinct addresses, never dereferenced.
// - "validator": PROPERTY_VALIDATORS::RangeIntValidator<Min, Max> (the instantiations below),
//   PositiveIntValidator or PositiveRatioValidator on a wxAny, with the wxOnAssert calls made;
//   the EDA_ITEM* is null or one of four distinct addresses, never dereferenced.
// - "error": constructs one VALIDATION_ERROR_TOO_LARGE<int|double>, VALIDATION_ERROR_TOO_SMALL
//   <int|double> (with or without its EDA_DATA_TYPE argument) or VALIDATION_ERROR_MSG and
//   optionally calls Format with a null UNITS_PROVIDER* or a genuine UNITS_PROVIDER.
// - "optional_variant": constructs one STD_OPTIONAL_INT_VARIANT_DATA or
//   STD_OPTIONAL_DOUBLE_VARIANT_DATA and runs GetType, OptValue and GetAsAny.
// - "variant_factory": VariantDataFactory of either class on a wxAny.
//
// The out-of-line members come from the unchanged pinned common/properties/property_mgr.cpp and
// std_optional_variants.cpp, and UNITS_PROVIDER::StringFromValue's callee and ORIGIN_TRANSFORMS
// (which UNITS_PROVIDER's vtable reaches) from common/eda_units.cpp and origin_transforms.cpp
// (properties-reference archive).
//
// Registry baseline. The shared oracle keeps KiCad's genuine static initialisers, and every
// EDA_ITEM-derived source registers its class and properties with PROPERTY_MANAGER::Instance()
// during static initialisation, so the singleton's absolute contents depend on what else is
// linked. Registration fixes the baseline: it calls Instance() once, after static
// initialisation, so the manager exists with whatever the linked initialisers registered. The
// requests that reach the manager (instance, subscription, type_cast) then run isolated
// (isolation.h): each in a forked child of that initialised process, so nothing one request
// changes reaches another, and each observes only its own effects and the classes it names, never
// unrelated registry totals. The absolute state of a freshly constructed manager is observed by
// the separate properties bootstrap executable (bootstrap/properties_p002_bootstrap.cpp), linked
// only to the properties foundation. No case here registers a class, property or listener: the
// type_cast bases are unregistered (TypeCast returns its source, as the reply's base_registered
// states), and a subscription's destructor reaches UnregisterListener, which finds no listener
// with its handle.
//
// A request whose evaluation is undefined is refused with "undefined property operation" before
// it runs: Format of a limit error through a null UNITS_PROVIDER*, PositiveRatioValidator on a
// value that is not a float or double, and VariantDataFactory on a value of another type (each
// calls wxAny::As<T>, which reads the buffer as the wrong type). Every request is read
// completely before anything runs. rust/kicad-properties-shim mirrors this file's validation
// order and messages.
#include "isolation.h"
#include "registry.h"
#include <properties/property.h>
#include <properties/property_mgr.h>
#include <properties/property_validators.h>
#include <properties/std_optional_variants.h>
#include <base_units.h>
#include <units_provider.h>
#include <wx/any.h>
#include <wx/debug.h>
#include <wx/string.h>
#include <bits/hash_bytes.h>
#include <climits>
#include <cstdint>
#include <cstring>
#include <deque>
#include <initializer_list>
#include <memory>
#include <optional>
#include <type_traits>
#include <stdexcept>
#include <string>
#include <typeinfo>
#include <utility>
#include <vector>

#if !wxUSE_UNICODE_WCHAR
#error "strings are modelled on the wchar_t wxString build"
#endif

static_assert( sizeof( wchar_t ) == 4 && WCHAR_MIN < 0, "texts are signed 32-bit wchar_t units" );
static_assert( sizeof( long ) == 8 && sizeof( size_t ) == 8, "the LP64 reference" );

namespace
{
using oracle::JSON;
constexpr const char* PROPERTIES_UNIT = "include.properties.application.ui.p002";
constexpr const char* UNDEFINED = "undefined property operation";
constexpr size_t      LIMIT = 64;
constexpr size_t      MAX_UNITS = 256;
constexpr uint64_t    HANDLES = 4;

/// A type with internal linkage, whose type-info name libstdc++ marks with '*'.
struct LOCAL_TYPE
{
};

/// Distinct addresses standing for EDA_ITEM* and void* handles; never dereferenced.
char g_handles[HANDLES];

[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}

// ---------------------------------------------------------------------------------------------
// Private members, through explicit instantiation (which does not check access).

#define PROPERTIES_ACCESS( TAG, MEMBER )                                                         \
    struct TAG                                                                                   \
    {                                                                                            \
        friend auto Member( TAG );                                                                  \
    };                                                                                           \
    template <auto M>                                                                            \
    struct TAG##_ACCESS                                                                          \
    {                                                                                            \
        friend auto Member( TAG ) { return M; }                                                     \
    };                                                                                           \
    template struct TAG##_ACCESS<MEMBER>;

PROPERTIES_ACCESS( PM_CLASS_NAMES, &PROPERTY_MANAGER::m_classNames )
PROPERTIES_ACCESS( PM_CLASSES, &PROPERTY_MANAGER::m_classes )
PROPERTIES_ACCESS( PM_DIRTY, &PROPERTY_MANAGER::m_dirty )
PROPERTIES_ACCESS( PM_LISTENERS, &PROPERTY_MANAGER::m_listeners )
PROPERTIES_ACCESS( PM_NEXT_HANDLE, &PROPERTY_MANAGER::m_nextListenerHandle )
PROPERTIES_ACCESS( PM_MANAGED_COMMIT, &PROPERTY_MANAGER::m_managedCommit )
PROPERTIES_ACCESS( SUB_TYPE, &PROPERTY_LISTENER_SUBSCRIPTION::m_type )
PROPERTIES_ACCESS( SUB_HANDLE, &PROPERTY_LISTENER_SUBSCRIPTION::m_handle )

// ---------------------------------------------------------------------------------------------
// Reading.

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


const JSON& Object( const JSON& aValue )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    return aValue;
}


const JSON& Get( const JSON& aValue, const char* aField )
{
    if( !aValue.contains( aField ) )
        Fail( "unexpected or missing field" );

    return aValue.at( aField );
}


std::string Text( const JSON& aValue, const char* aField )
{
    const JSON& value = Get( aValue, aField );

    if( !value.is_string() )
        Fail( "expected string" );

    return value.get<std::string>();
}


int64_t Signed( const JSON& aValue, int64_t aMin, int64_t aMax )
{
    if( !aValue.is_number_integer() )
        Fail( "integer out of range" );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();

        if( aMax < 0 || number > static_cast<uint64_t>( aMax )
            || ( aMin > 0 && number < static_cast<uint64_t>( aMin ) ) )
        {
            Fail( "integer out of range" );
        }

        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();

    if( number < aMin || number > aMax )
        Fail( "integer out of range" );

    return number;
}


uint64_t Unsigned( const JSON& aValue, uint64_t aMax )
{
    if( !aValue.is_number_unsigned() )
        Fail( "integer out of range" );

    const uint64_t number = aValue.get<uint64_t>();

    if( number > aMax )
        Fail( "integer out of range" );

    return number;
}


int Int32( const JSON& aValue )
{
    return static_cast<int>( Signed( aValue, INT_MIN, INT_MAX ) );
}


bool Bool( const JSON& aValue )
{
    if( !aValue.is_boolean() )
        Fail( "expected bool" );

    return aValue.get<bool>();
}


const JSON& Array( const JSON& aValue )
{
    if( !aValue.is_array() )
        Fail( "expected array" );

    return aValue;
}


uint64_t Hex( const JSON& aValue, size_t aDigits )
{
    if( !aValue.is_string() )
        Fail( "invalid hex" );

    const std::string text = aValue.get<std::string>();

    if( text.size() != aDigits )
        Fail( "invalid hex" );

    uint64_t value = 0;

    for( char c : text )
    {
        uint64_t digit = 0;

        if( c >= '0' && c <= '9' )
            digit = static_cast<uint64_t>( c - '0' );
        else if( c >= 'a' && c <= 'f' )
            digit = static_cast<uint64_t>( c - 'a' + 10 );
        else
            Fail( "invalid hex" );

        value = ( value << 4 ) | digit;
    }

    return value;
}


uint64_t Hex64( const JSON& aValue )
{
    return Hex( aValue, 16 );
}


double Bits( const JSON& aValue )
{
    const uint64_t bits = Hex64( aValue );
    double         value = 0.0;
    std::memcpy( &value, &bits, sizeof( value ) );
    return value;
}


size_t Index( const JSON& aValue, size_t aCount )
{
    if( !aValue.is_number_unsigned() || aValue.get<uint64_t>() >= aCount )
        Fail( "index out of range" );

    return static_cast<size_t>( aValue.get<uint64_t>() );
}


/// Null, or one of the HANDLES distinct addresses.
char* Handle( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;

    if( !aValue.is_number_unsigned() || aValue.get<uint64_t>() >= HANDLES )
        Fail( "index out of range" );

    return &g_handles[aValue.get<uint64_t>()];
}


wxString Units( const JSON& aValue )
{
    const JSON& units = Array( aValue );

    if( units.size() > MAX_UNITS )
        Fail( "too many units" );

    std::vector<wchar_t> data;

    for( const JSON& unit : units )
        data.push_back( static_cast<wchar_t>( Int32( unit ) ) );

    return wxString( data.data(), data.size() );
}


const JSON& Steps( const JSON& aValue )
{
    const JSON& steps = Array( aValue );

    if( steps.size() > LIMIT )
        Fail( "too many steps" );

    return steps;
}


/// One wxAny request, built with the constructor of the named C++ type.
wxAny Any( const JSON& aValue )
{
    const JSON&       value = Object( aValue );
    const std::string type = Text( value, "type" );

    auto scalar = [&]() -> const JSON&
    {
        Keys( value, { "type", "value" } );
        return Get( value, "value" );
    };

    if( type == "null" )
    {
        Keys( value, { "type" } );
        return wxAny();
    }

    if( type == "signed_char" )
        return wxAny( static_cast<signed char>( Signed( scalar(), SCHAR_MIN, SCHAR_MAX ) ) );

    if( type == "short" )
        return wxAny( static_cast<short>( Signed( scalar(), SHRT_MIN, SHRT_MAX ) ) );

    if( type == "int" )
        return wxAny( static_cast<int>( Signed( scalar(), INT_MIN, INT_MAX ) ) );

    if( type == "long" )
        return wxAny( static_cast<long>( Signed( scalar(), LONG_MIN, LONG_MAX ) ) );

    if( type == "long_long" )
        return wxAny( static_cast<long long>( Signed( scalar(), LLONG_MIN, LLONG_MAX ) ) );

    if( type == "unsigned_char" )
        return wxAny( static_cast<unsigned char>( Unsigned( scalar(), UCHAR_MAX ) ) );

    if( type == "unsigned_short" )
        return wxAny( static_cast<unsigned short>( Unsigned( scalar(), USHRT_MAX ) ) );

    if( type == "unsigned_int" )
        return wxAny( static_cast<unsigned int>( Unsigned( scalar(), UINT_MAX ) ) );

    if( type == "unsigned_long" )
        return wxAny( static_cast<unsigned long>( Unsigned( scalar(), ULONG_MAX ) ) );

    if( type == "unsigned_long_long" )
        return wxAny( static_cast<unsigned long long>( Unsigned( scalar(), ULLONG_MAX ) ) );

    if( type == "bool" )
        return wxAny( Bool( scalar() ) );

    if( type == "double" )
    {
        Keys( value, { "type", "bits" } );
        return wxAny( Bits( Get( value, "bits" ) ) );
    }

    if( type == "float" )
    {
        Keys( value, { "type", "bits" } );
        const uint32_t bits = static_cast<uint32_t>( Hex( Get( value, "bits" ), 8 ) );
        float          number = 0.0f;
        std::memcpy( &number, &bits, sizeof( number ) );
        return wxAny( number );
    }

    if( type == "string" )
    {
        Keys( value, { "type", "units" } );
        return wxAny( Units( Get( value, "units" ) ) );
    }

    if( type == "optional_int" )
    {
        const JSON&        held = scalar();
        std::optional<int> number;

        if( !held.is_null() )
            number = Int32( held );

        return wxAny( number );
    }

    if( type == "optional_double" )
    {
        Keys( value, { "type", "bits" } );
        const JSON&           held = Get( value, "bits" );
        std::optional<double> number;

        if( !held.is_null() )
            number = Bits( held );

        return wxAny( number );
    }

    Fail( "unknown type" );
}

// ---------------------------------------------------------------------------------------------
// Writing.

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


std::string DoubleBits( double aValue )
{
    uint64_t bits = 0;
    std::memcpy( &bits, &aValue, sizeof( bits ) );
    return Hex16( bits );
}


JSON UnitsJSON( const wxString& aText )
{
    JSON           units = JSON::array();
    const wchar_t* data = aText.wx_str();

    for( size_t i = 0; i < aText.length(); ++i )
        units.push_back( static_cast<int>( data[i] ) );

    return units;
}


JSON OptionalInt( const std::optional<int>& aValue )
{
    return aValue ? JSON( *aValue ) : JSON( nullptr );
}


JSON OptionalBits( const std::optional<double>& aValue )
{
    return aValue ? JSON( DoubleBits( *aValue ) ) : JSON( nullptr );
}


JSON DescribeAny( const wxAny& aAny )
{
    if( aAny.IsNull() )
        return JSON{ { "type", "null" } };

    if( aAny.CheckType<long long>() )
        return JSON{ { "type", "signed" }, { "value", aAny.As<long long>() } };

    if( aAny.CheckType<unsigned long long>() )
        return JSON{ { "type", "unsigned" }, { "value", aAny.As<unsigned long long>() } };

    if( aAny.CheckType<double>() )
        return JSON{ { "type", "double" }, { "bits", DoubleBits( aAny.As<double>() ) } };

    if( aAny.CheckType<bool>() )
        return JSON{ { "type", "bool" }, { "value", aAny.As<bool>() } };

    if( aAny.CheckType<wxString>() )
        return JSON{ { "type", "string" }, { "units", UnitsJSON( aAny.As<wxString>() ) } };

    if( aAny.CheckType<std::optional<int>>() )
        return JSON{ { "type", "optional_int" }, { "value", OptionalInt( aAny.As<std::optional<int>>() ) } };

    if( aAny.CheckType<std::optional<double>>() )
    {
        return JSON{ { "type", "optional_double" },
                     { "bits", OptionalBits( aAny.As<std::optional<double>>() ) } };
    }

    throw std::runtime_error( "unmodelled wxAny value type" );
}


const char* DataTypeName( EDA_DATA_TYPE aType )
{
    switch( aType )
    {
    case EDA_DATA_TYPE::DISTANCE:     return "DISTANCE";
    case EDA_DATA_TYPE::AREA:         return "AREA";
    case EDA_DATA_TYPE::VOLUME:       return "VOLUME";
    case EDA_DATA_TYPE::UNITLESS:     return "UNITLESS";
    case EDA_DATA_TYPE::TIME:         return "TIME";
    case EDA_DATA_TYPE::LENGTH_DELAY: return "LENGTH_DELAY";
    case EDA_DATA_TYPE::ANGLE:        return "ANGLE";
    }

    throw std::runtime_error( "unnamed EDA_DATA_TYPE" );
}


JSON DescribeError( const VALIDATION_ERROR* aError )
{
    if( auto e = dynamic_cast<const VALIDATION_ERROR_TOO_LARGE<int>*>( aError ) )
    {
        return JSON{ { "kind", "too_large" }, { "type", "int" }, { "actual", e->Actual },
                     { "limit", e->Maximum }, { "data_type", DataTypeName( e->DataType ) } };
    }

    if( auto e = dynamic_cast<const VALIDATION_ERROR_TOO_LARGE<double>*>( aError ) )
    {
        return JSON{ { "kind", "too_large" }, { "type", "double" }, { "actual", DoubleBits( e->Actual ) },
                     { "limit", DoubleBits( e->Maximum ) }, { "data_type", DataTypeName( e->DataType ) } };
    }

    if( auto e = dynamic_cast<const VALIDATION_ERROR_TOO_SMALL<int>*>( aError ) )
    {
        return JSON{ { "kind", "too_small" }, { "type", "int" }, { "actual", e->Actual },
                     { "limit", e->Minimum }, { "data_type", DataTypeName( e->DataType ) } };
    }

    if( auto e = dynamic_cast<const VALIDATION_ERROR_TOO_SMALL<double>*>( aError ) )
    {
        return JSON{ { "kind", "too_small" }, { "type", "double" }, { "actual", DoubleBits( e->Actual ) },
                     { "limit", DoubleBits( e->Minimum ) }, { "data_type", DataTypeName( e->DataType ) } };
    }

    if( auto e = dynamic_cast<const VALIDATION_ERROR_MSG*>( aError ) )
        return JSON{ { "kind", "msg" }, { "message", UnitsJSON( e->Message ) } };

    throw std::runtime_error( "unexpected validation error class" );
}

// ---------------------------------------------------------------------------------------------
// wxOnAssert recording.

JSON*             g_assertions = nullptr;
bool              g_foreignAssertion = false;
wxAssertHandler_t g_wrappedHandler = nullptr;


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc, const wxString& aCond,
                      const wxString& aMsg )
{
    if( g_assertions )
    {
        if( !aFile.EndsWith( wxS( "include/properties/property_validators.h" ) ) )
            g_foreignAssertion = true;

        g_assertions->push_back( JSON{ { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one operation, and only if a
/// handler is installed (wxASSERT_MSG calls wxOnAssert only then).
class ASSERTION_SCOPE
{
public:
    explicit ASSERTION_SCOPE( JSON& aCalls )
    {
        g_assertions = &aCalls;
        g_foreignAssertion = false;
        g_wrappedHandler = wxTheAssertHandler;

        if( g_wrappedHandler )
            wxSetAssertHandler( RecordAssertion );
    }

    ~ASSERTION_SCOPE()
    {
        if( g_wrappedHandler )
            wxSetAssertHandler( g_wrappedHandler );

        g_assertions = nullptr;
        g_wrappedHandler = nullptr;
    }

    /// An assertion from another source would be outside what this adapter models.
    static void Check()
    {
        if( g_foreignAssertion )
            throw std::runtime_error( "unexpected wx assertion site" );
    }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};

// ---------------------------------------------------------------------------------------------
// Operations.

template <typename T>
JSON TypeOf()
{
    const std::type_info& info = typeid( T );
    return JSON{ { "name", info.name() }, { "hash", Hex16( info.hash_code() ) } };
}


JSON RunTypeName( const JSON& aInput )
{
    Keys( aInput, { "op", "type" } );
    const std::string type = Text( aInput, "type" );

    if( type == "PROPERTY_MANAGER" )                   return TypeOf<PROPERTY_MANAGER>();
    if( type == "PROPERTY_MANAGER::CLASS_INFO" )       return TypeOf<PROPERTY_MANAGER::CLASS_INFO>();
    if( type == "PROPERTY_LISTENER_SUBSCRIPTION" )     return TypeOf<PROPERTY_LISTENER_SUBSCRIPTION>();
    if( type == "PROPERTY_COMMIT_HANDLER" )            return TypeOf<PROPERTY_COMMIT_HANDLER>();
    if( type == "PROPERTY_VALIDATORS" )                return TypeOf<PROPERTY_VALIDATORS>();
    if( type == "VALIDATION_ERROR" )                   return TypeOf<VALIDATION_ERROR>();
    if( type == "VALIDATION_ERROR_MSG" )               return TypeOf<VALIDATION_ERROR_MSG>();
    if( type == "VALIDATION_ERROR_TOO_LARGE<int>" )    return TypeOf<VALIDATION_ERROR_TOO_LARGE<int>>();
    if( type == "VALIDATION_ERROR_TOO_LARGE<double>" ) return TypeOf<VALIDATION_ERROR_TOO_LARGE<double>>();
    if( type == "VALIDATION_ERROR_TOO_SMALL<int>" )    return TypeOf<VALIDATION_ERROR_TOO_SMALL<int>>();
    if( type == "VALIDATION_ERROR_TOO_SMALL<double>" ) return TypeOf<VALIDATION_ERROR_TOO_SMALL<double>>();
    if( type == "STD_OPTIONAL_INT_VARIANT_DATA" )      return TypeOf<STD_OPTIONAL_INT_VARIANT_DATA>();
    if( type == "STD_OPTIONAL_DOUBLE_VARIANT_DATA" )   return TypeOf<STD_OPTIONAL_DOUBLE_VARIANT_DATA>();
    if( type == "EDA_DATA_TYPE" )                      return TypeOf<EDA_DATA_TYPE>();
    if( type == "PROPERTY_BASE*" )                     return TypeOf<PROPERTY_BASE*>();
    if( type == "TYPE_CAST_BASE*" )                    return TypeOf<TYPE_CAST_BASE*>();
    if( type == "INSPECTABLE*" )                       return TypeOf<INSPECTABLE*>();
    if( type == "COMMIT*" )                            return TypeOf<COMMIT*>();
    if( type == "EDA_ITEM*" )                          return TypeOf<EDA_ITEM*>();
    if( type == "UNITS_PROVIDER*" )                    return TypeOf<UNITS_PROVIDER*>();
    if( type == "ORIGIN_TRANSFORMS*" )                 return TypeOf<ORIGIN_TRANSFORMS*>();
    if( type == "int" )                                return TypeOf<int>();
    if( type == "double" )                             return TypeOf<double>();
    if( type == "bool" )                               return TypeOf<bool>();
    if( type == "size_t" )                             return TypeOf<size_t>();
    if( type == "std::optional<int>" )                 return TypeOf<std::optional<int>>();
    if( type == "std::optional<double>" )              return TypeOf<std::optional<double>>();
    if( type == "wxString" )                           return TypeOf<wxString>();
    if( type == "wxAny" )                              return TypeOf<wxAny>();
    if( type == "wxVariantData" )                      return TypeOf<wxVariantData>();
    if( type == "anonymous" )                          return TypeOf<LOCAL_TYPE>();

    Fail( "unknown type" );
}


JSON RunHashBytes( const JSON& aInput )
{
    Keys( aInput, { "op", "bytes", "seed" } );
    const JSON& bytes = Array( Get( aInput, "bytes" ) );

    if( bytes.size() > MAX_UNITS )
        Fail( "too many bytes" );

    std::vector<unsigned char> data;

    for( const JSON& byte : bytes )
        data.push_back( static_cast<unsigned char>( Signed( byte, 0, 255 ) ) );

    const uint64_t seed = Hex64( Get( aInput, "seed" ) );
    return JSON{ { "hash", Hex16( std::_Hash_bytes( data.data(), data.size(), seed ) ) } };
}


/// The manager's private members an Instance() call could change.
struct SNAPSHOT
{
    size_t                   classNames;
    size_t                   classes;
    size_t                   listeners;
    PROPERTY_LISTENER_HANDLE nextHandle;
    bool                     dirty;
    const COMMIT*            managedCommit;
};


SNAPSHOT Snapshot( const PROPERTY_MANAGER& aManager )
{
    return SNAPSHOT{ ( aManager.*Member( PM_CLASS_NAMES() ) ).size(),
                     ( aManager.*Member( PM_CLASSES() ) ).size(),
                     ( aManager.*Member( PM_LISTENERS() ) ).size(),
                     aManager.*Member( PM_NEXT_HANDLE() ),
                     aManager.*Member( PM_DIRTY() ),
                     aManager.*Member( PM_MANAGED_COMMIT() ) };
}


/// A count's change; every count is far below INT64_MAX.
int64_t Change( size_t aBefore, size_t aAfter )
{
    return static_cast<int64_t>( aAfter ) - static_cast<int64_t>( aBefore );
}


JSON RunInstance( const JSON& aInput )
{
    Keys( aInput, { "op", "calls" } );
    const int64_t     calls = Signed( Get( aInput, "calls" ), 1, 8 );
    PROPERTY_MANAGER* first = &PROPERTY_MANAGER::Instance();
    const SNAPSHOT    before = Snapshot( *first );
    bool              same = true;

    for( int64_t i = 1; i < calls; ++i )
        same = same && &PROPERTY_MANAGER::Instance() == first;

    const SNAPSHOT after = Snapshot( PROPERTY_MANAGER::Instance() );

    // Relative to the state the request started from (the registry baseline): the absolute
    // contents depend on which classes the linked static initialisers registered.
    return JSON{ { "same", same },
                 { "delta", JSON{ { "class_names", Change( before.classNames, after.classNames ) },
                                  { "classes", Change( before.classes, after.classes ) },
                                  { "listeners", Change( before.listeners, after.listeners ) },
                                  { "next_listener_handle", Hex16( after.nextHandle - before.nextHandle ) },
                                  { "dirty_changed", after.dirty != before.dirty },
                                  { "managed_commit_changed", after.managedCommit != before.managedCommit } } } };
}


struct SUB_STEP
{
    enum KIND
    {
        DEFAULT,
        VALUE,
        MOVE,
        MOVE_ASSIGN,
        RESET
    } kind;

    uint64_t type = 0;
    uint64_t handle = 0;
    size_t   first = 0;
    size_t   second = 0;
};


JSON RunSubscription( const JSON& aInput )
{
    Keys( aInput, { "op", "steps" } );
    std::vector<SUB_STEP> program;
    size_t                count = 0;

    for( const JSON& step : Steps( Get( aInput, "steps" ) ) )
    {
        if( !step.is_object() )
            Fail( "invalid step" );

        SUB_STEP parsed{};

        if( step.contains( "make" ) )
        {
            const JSON& make = step.at( "make" );
            const std::string kind = make.is_string() ? make.get<std::string>() : std::string();

            if( kind == "default" )
            {
                Keys( step, { "make" } );
                parsed.kind = SUB_STEP::DEFAULT;
            }
            else if( kind == "value" )
            {
                Keys( step, { "make", "type", "handle" } );
                parsed.kind = SUB_STEP::VALUE;
                parsed.type = Hex64( Get( step, "type" ) );
                parsed.handle = Hex64( Get( step, "handle" ) );
            }
            else if( kind == "move" )
            {
                Keys( step, { "make", "from" } );
                parsed.kind = SUB_STEP::MOVE;
                parsed.first = Index( Get( step, "from" ), count );
            }
            else
            {
                Fail( "invalid step" );
            }

            ++count;
        }
        else if( step.contains( "move_assign" ) )
        {
            Keys( step, { "move_assign" } );
            const JSON& pair = Array( step.at( "move_assign" ) );

            if( pair.size() != 2 )
                Fail( "invalid step" );

            parsed.kind = SUB_STEP::MOVE_ASSIGN;
            parsed.first = Index( pair.at( 0 ), count );
            parsed.second = Index( pair.at( 1 ), count );
        }
        else if( step.contains( "reset" ) )
        {
            Keys( step, { "reset" } );
            parsed.kind = SUB_STEP::RESET;
            parsed.first = Index( step.at( "reset" ), count );
        }
        else
        {
            Fail( "invalid step" );
        }

        program.push_back( parsed );
    }

    std::deque<PROPERTY_LISTENER_SUBSCRIPTION> subs;

    for( const SUB_STEP& step : program )
    {
        switch( step.kind )
        {
        case SUB_STEP::DEFAULT:     subs.emplace_back(); break;
        case SUB_STEP::VALUE:       subs.emplace_back( step.type, step.handle ); break;
        case SUB_STEP::MOVE:        subs.emplace_back( std::move( subs.at( step.first ) ) ); break;
        case SUB_STEP::MOVE_ASSIGN: subs.at( step.first ) = std::move( subs.at( step.second ) ); break;
        case SUB_STEP::RESET:       subs.at( step.first ).reset(); break;
        }
    }

    JSON out = JSON::array();

    for( const PROPERTY_LISTENER_SUBSCRIPTION& sub : subs )
    {
        out.push_back( JSON{ { "type", Hex16( sub.*Member( SUB_TYPE() ) ) },
                             { "handle", Hex16( sub.*Member( SUB_HANDLE() ) ) } } );
    }

    // The deque's destruction runs the genuine destructors: reset() of a nonzero handle calls
    // UnregisterListener, which finds no listener registered and changes nothing.
    return JSON{ { "subscriptions", out } };
}


JSON RunTypeCast( const JSON& aInput )
{
    Keys( aInput, { "op", "const", "source", "base", "target" } );
    const bool     isConst = Bool( Get( aInput, "const" ) );
    char*          source = Handle( Get( aInput, "source" ) );
    const uint64_t base = Hex64( Get( aInput, "base" ) );
    const uint64_t target = Hex64( Get( aInput, "target" ) );

    PROPERTY_MANAGER& pm = PROPERTY_MANAGER::Instance();
    // The named lookup TypeCast makes first: a base without a class description returns the
    // source unchanged, so the result depends on it, not on the registry's other contents.
    const bool  baseRegistered = ( pm.*Member( PM_CLASSES() ) ).count( base ) != 0;
    const void* result = nullptr;

    if( isConst )
        result = static_cast<const PROPERTY_MANAGER&>( pm ).TypeCast( (const void*) source, base, target );
    else
        result = pm.TypeCast( (void*) source, base, target );

    if( !result )
        return JSON{ { "base_registered", baseRegistered }, { "result", nullptr } };

    for( uint64_t i = 0; i < HANDLES; ++i )
    {
        if( result == &g_handles[i] )
            return JSON{ { "base_registered", baseRegistered }, { "result", i } };
    }

    throw std::runtime_error( "TypeCast returned a foreign address" );
}


template <int Min, int Max>
VALIDATOR_RESULT Range( wxAny& aValue, EDA_ITEM* aItem )
{
    return PROPERTY_VALIDATORS::RangeIntValidator<Min, Max>( std::move( aValue ), aItem );
}


using RANGE_FN = VALIDATOR_RESULT ( * )( wxAny&, EDA_ITEM* );

struct RANGE
{
    int      min;
    int      max;
    RANGE_FN run;
};

// The instantiations: KiCad's own (zone.cpp <0, maxClearance> and <minMinWidth, INT_MAX>,
// pad.cpp <minZoneWidth, INT_MAX>: pcbIUScale.mmToIU of 100 mm and 0.025 mm) and boundaries.
const RANGE RANGES[] = {
    { 0, 100000000, Range<0, 100000000> },
    { 25000, INT_MAX, Range<25000, INT_MAX> },
    { INT_MIN, INT_MAX, Range<INT_MIN, INT_MAX> },
    { 0, 0, Range<0, 0> },
    { -5, 5, Range<-5, 5> },
    { 10, -10, Range<10, -10> },
    { INT_MIN, INT_MIN, Range<INT_MIN, INT_MIN> },
    { INT_MAX, INT_MAX, Range<INT_MAX, INT_MAX> },
    { 1, 1, Range<1, 1> },
    { -1, 1, Range<-1, 1> },
};


JSON RunValidator( const JSON& aInput )
{
    const std::string which = Text( aInput, "validator" );
    RANGE_FN          range = nullptr;

    if( which == "range_int" )
    {
        Keys( aInput, { "op", "validator", "range", "value", "item" } );
        const JSON& pair = Array( Get( aInput, "range" ) );

        if( pair.size() != 2 )
            Fail( "range not instantiated" );

        const int min = Int32( pair.at( 0 ) );
        const int max = Int32( pair.at( 1 ) );

        for( const RANGE& candidate : RANGES )
        {
            if( candidate.min == min && candidate.max == max )
                range = candidate.run;
        }

        if( !range )
            Fail( "range not instantiated" );
    }
    else if( which == "positive_int" || which == "positive_ratio" )
    {
        Keys( aInput, { "op", "validator", "value", "item" } );
    }
    else
    {
        Fail( "unknown validator" );
    }

    wxAny     value = Any( Get( aInput, "value" ) );
    EDA_ITEM* item = reinterpret_cast<EDA_ITEM*>( Handle( Get( aInput, "item" ) ) );

    // As<double>() of a value that is not a float or double reads the buffer as a double.
    if( which == "positive_ratio" && !value.CheckType<double>() )
        Fail( UNDEFINED );

    JSON             calls = JSON::array();
    VALIDATOR_RESULT result;

    {
        ASSERTION_SCOPE scope( calls );

        if( range )
            result = range( value, item );
        else if( which == "positive_int" )
            result = PROPERTY_VALIDATORS::PositiveIntValidator( std::move( value ), item );
        else
            result = PROPERTY_VALIDATORS::PositiveRatioValidator( std::move( value ), item );
    }

    ASSERTION_SCOPE::Check();

    return JSON{ { "assertions", calls },
                 { "result", result.has_value() ? DescribeError( result->get() ) : JSON( nullptr ) } };
}


EDA_DATA_TYPE DataType( const JSON& aValue )
{
    static const std::pair<const char*, EDA_DATA_TYPE> types[] = {
        { "DISTANCE", EDA_DATA_TYPE::DISTANCE }, { "AREA", EDA_DATA_TYPE::AREA },
        { "VOLUME", EDA_DATA_TYPE::VOLUME },     { "UNITLESS", EDA_DATA_TYPE::UNITLESS },
        { "TIME", EDA_DATA_TYPE::TIME },         { "LENGTH_DELAY", EDA_DATA_TYPE::LENGTH_DELAY },
        { "ANGLE", EDA_DATA_TYPE::ANGLE },
    };

    if( aValue.is_string() )
    {
        for( const auto& [name, type] : types )
        {
            if( aValue.get<std::string>() == name )
                return type;
        }
    }

    Fail( "unknown data type" );
}


template <template <typename> class ERROR, typename T>
std::unique_ptr<VALIDATION_ERROR> MakeLimit( T aActual, T aLimit, const std::optional<EDA_DATA_TYPE>& aType )
{
    if( aType )
        return std::make_unique<ERROR<T>>( aActual, aLimit, *aType );

    return std::make_unique<ERROR<T>>( aActual, aLimit );
}


/// The UNITS_PROVIDER of a "format" request, or none for a null pointer.
struct FORMAT
{
    bool             call = false;
    const EDA_IU_SCALE* scale = nullptr;
    EDA_UNITS        units = EDA_UNITS::MM;
};


FORMAT Format( const JSON& aValue )
{
    FORMAT format;

    if( aValue.is_null() )
        return format;

    format.call = true;
    const JSON& value = Object( aValue );
    Keys( value, { "units" } );
    const JSON& units = Get( value, "units" );

    if( units.is_null() )
        return format;

    Object( units );
    Keys( units, { "scale", "user_units" } );

    static const std::pair<const char*, const EDA_IU_SCALE*> scales[] = {
        { "pcb", &pcbIUScale }, { "sch", &schIUScale }, { "drawing_sheet", &drawSheetIUScale },
        { "gerb", &gerbIUScale }, { "unity", &unityScale },
    };
    static const std::pair<const char*, EDA_UNITS> userUnits[] = {
        { "INCH", EDA_UNITS::INCH },
        { "MM", EDA_UNITS::MM },
        { "UNSCALED", EDA_UNITS::UNSCALED },
        { "DEGREES", EDA_UNITS::DEGREES },
        { "PERCENT", EDA_UNITS::PERCENT },
        { "MILS", EDA_UNITS::MILS },
        { "UM", EDA_UNITS::UM },
        { "CM", EDA_UNITS::CM },
        { "FS", EDA_UNITS::FS },
        { "PS", EDA_UNITS::PS },
        { "PS_PER_INCH", EDA_UNITS::PS_PER_INCH },
        { "PS_PER_CM", EDA_UNITS::PS_PER_CM },
        { "PS_PER_MM", EDA_UNITS::PS_PER_MM },
    };

    const std::string scale = Text( units, "scale" );

    for( const auto& [name, candidate] : scales )
    {
        if( scale == name )
            format.scale = candidate;
    }

    if( !format.scale )
        Fail( "unknown scale" );

    const std::string user = Text( units, "user_units" );
    bool              found = false;

    for( const auto& [name, candidate] : userUnits )
    {
        if( user == name )
        {
            format.units = candidate;
            found = true;
        }
    }

    if( !found )
        Fail( "unknown units" );

    return format;
}


JSON RunError( const JSON& aInput )
{
    const std::string                 kind = Text( aInput, "kind" );
    std::unique_ptr<VALIDATION_ERROR> error;

    if( kind == "msg" )
    {
        Keys( aInput, { "op", "kind", "message", "format" } );
        error = std::make_unique<VALIDATION_ERROR_MSG>( Units( Get( aInput, "message" ) ) );
    }
    else if( kind == "too_large" || kind == "too_small" )
    {
        if( aInput.contains( "data_type" ) )
            Keys( aInput, { "op", "kind", "type", "actual", "limit", "data_type", "format" } );
        else
            Keys( aInput, { "op", "kind", "type", "actual", "limit", "format" } );

        std::optional<EDA_DATA_TYPE> type;

        if( aInput.contains( "data_type" ) )
            type = DataType( aInput.at( "data_type" ) );

        const bool        large = kind == "too_large";
        const std::string valueType = Text( aInput, "type" );

        if( valueType == "int" )
        {
            const int actual = Int32( Get( aInput, "actual" ) );
            const int limit = Int32( Get( aInput, "limit" ) );
            error = large ? MakeLimit<VALIDATION_ERROR_TOO_LARGE>( actual, limit, type )
                          : MakeLimit<VALIDATION_ERROR_TOO_SMALL>( actual, limit, type );
        }
        else if( valueType == "double" )
        {
            const double actual = Bits( Get( aInput, "actual" ) );
            const double limit = Bits( Get( aInput, "limit" ) );
            error = large ? MakeLimit<VALIDATION_ERROR_TOO_LARGE>( actual, limit, type )
                          : MakeLimit<VALIDATION_ERROR_TOO_SMALL>( actual, limit, type );
        }
        else
        {
            Fail( "unknown type" );
        }
    }
    else
    {
        Fail( "unknown kind" );
    }

    const FORMAT format = Format( Get( aInput, "format" ) );
    JSON         formatted = nullptr;

    if( format.call )
    {
        JSON            calls = JSON::array();
        ASSERTION_SCOPE scope( calls );

        if( !format.scale )
        {
            // The limit errors read their limit through aUnits.
            if( kind != "msg" )
                Fail( UNDEFINED );

            formatted = UnitsJSON( error->Format( nullptr ) );
        }
        else
        {
            UNITS_PROVIDER provider( *format.scale, format.units );
            formatted = UnitsJSON( error->Format( &provider ) );
        }

        if( !calls.empty() )
            throw std::runtime_error( "unexpected wx assertion in Format" );
    }

    return JSON{ { "error", DescribeError( error.get() ) }, { "formatted", formatted } };
}


/// Releases a reference-counted wxVariantData.
struct VARIANT_REF
{
    wxVariantData* data;

    ~VARIANT_REF()
    {
        if( data )
            data->DecRef();
    }
};


struct VARIANT_STEP
{
    enum KIND
    {
        GET_TYPE,
        OPT_VALUE,
        GET_AS_ANY
    } kind;

    wxAny any;
};


std::vector<VARIANT_STEP> VariantSteps( const JSON& aValue )
{
    std::vector<VARIANT_STEP> out;

    for( const JSON& step : Steps( aValue ) )
    {
        if( step.is_string() && step.get<std::string>() == "get_type" )
        {
            out.push_back( { VARIANT_STEP::GET_TYPE, wxAny() } );
        }
        else if( step.is_string() && step.get<std::string>() == "opt_value" )
        {
            out.push_back( { VARIANT_STEP::OPT_VALUE, wxAny() } );
        }
        else if( step.is_object() && step.contains( "get_as_any" ) )
        {
            Keys( step, { "get_as_any" } );
            out.push_back( { VARIANT_STEP::GET_AS_ANY, Any( step.at( "get_as_any" ) ) } );
        }
        else
        {
            Fail( "invalid step" );
        }
    }

    return out;
}


template <typename DATA>
JSON RunVariantSteps( const DATA& aData, std::vector<VARIANT_STEP>& aProgram )
{
    JSON out = JSON::array();

    for( VARIANT_STEP& step : aProgram )
    {
        switch( step.kind )
        {
        case VARIANT_STEP::GET_TYPE:
            out.push_back( JSON{ { "type", UnitsJSON( aData.GetType() ) } } );
            break;

        case VARIANT_STEP::OPT_VALUE:
            if constexpr( std::is_same_v<DATA, STD_OPTIONAL_INT_VARIANT_DATA> )
                out.push_back( JSON{ { "value", OptionalInt( aData.OptValue() ) } } );
            else
                out.push_back( JSON{ { "bits", OptionalBits( aData.OptValue() ) } } );

            break;

        case VARIANT_STEP::GET_AS_ANY:
        {
            const bool returned = aData.GetAsAny( &step.any );
            out.push_back( JSON{ { "returned", returned }, { "any", DescribeAny( step.any ) } } );
            break;
        }
        }
    }

    return JSON{ { "steps", out } };
}


JSON RunOptionalVariant( const JSON& aInput )
{
    Keys( aInput, { "op", "type", "construct", "steps" } );
    const std::string type = Text( aInput, "type" );

    if( type != "int" && type != "double" )
        Fail( "unknown type" );

    const bool  isInt = type == "int";
    const JSON& construct = Get( aInput, "construct" );
    bool        byDefault = false;
    std::optional<int>    intValue;
    std::optional<double> doubleValue;

    if( construct.is_string() && construct.get<std::string>() == "default" )
    {
        byDefault = true;
    }
    else if( construct.is_object() && isInt )
    {
        Keys( construct, { "value" } );
        const JSON& held = Get( construct, "value" );

        if( !held.is_null() )
            intValue = Int32( held );
    }
    else if( construct.is_object() )
    {
        Keys( construct, { "bits" } );
        const JSON& held = Get( construct, "bits" );

        if( !held.is_null() )
            doubleValue = Bits( held );
    }
    else
    {
        Fail( "invalid construct" );
    }

    std::vector<VARIANT_STEP> program = VariantSteps( Get( aInput, "steps" ) );

    if( isInt )
    {
        auto*       data = byDefault ? new STD_OPTIONAL_INT_VARIANT_DATA()
                                     : new STD_OPTIONAL_INT_VARIANT_DATA( intValue );
        VARIANT_REF ref{ data };
        return RunVariantSteps( *data, program );
    }

    auto*       data = byDefault ? new STD_OPTIONAL_DOUBLE_VARIANT_DATA()
                                 : new STD_OPTIONAL_DOUBLE_VARIANT_DATA( doubleValue );
    VARIANT_REF ref{ data };
    return RunVariantSteps( *data, program );
}


JSON RunVariantFactory( const JSON& aInput )
{
    Keys( aInput, { "op", "type", "any" } );
    const std::string type = Text( aInput, "type" );

    if( type != "int" && type != "double" )
        Fail( "unknown type" );

    const wxAny any = Any( Get( aInput, "any" ) );

    if( type == "int" )
    {
        if( !any.CheckType<std::optional<int>>() )
            Fail( UNDEFINED );

        VARIANT_REF ref{ STD_OPTIONAL_INT_VARIANT_DATA::VariantDataFactory( any ) };
        const auto& data = static_cast<const STD_OPTIONAL_INT_VARIANT_DATA&>( *ref.data );
        return JSON{ { "type", UnitsJSON( data.GetType() ) }, { "value", OptionalInt( data.OptValue() ) } };
    }

    if( !any.CheckType<std::optional<double>>() )
        Fail( UNDEFINED );

    VARIANT_REF ref{ STD_OPTIONAL_DOUBLE_VARIANT_DATA::VariantDataFactory( any ) };
    const auto& data = static_cast<const STD_OPTIONAL_DOUBLE_VARIANT_DATA&>( *ref.data );
    return JSON{ { "type", UnitsJSON( data.GetType() ) }, { "bits", OptionalBits( data.OptValue() ) } };
}


JSON run( const JSON& aInput )
{
    const JSON& input = Object( aInput );

    if( !input.contains( "op" ) || !input.at( "op" ).is_string() )
        Fail( "expected op string" );

    const std::string op = input.at( "op" ).get<std::string>();

    if( op == "type_name" )        return RunTypeName( input );
    if( op == "hash_bytes" )       return RunHashBytes( input );
    // The requests that reach PROPERTY_MANAGER run in a forked child of the initialised process.
    if( op == "instance" )         return oracle::RunIsolated( [&]() { return RunInstance( input ); } );
    if( op == "subscription" )     return oracle::RunIsolated( [&]() { return RunSubscription( input ); } );
    if( op == "type_cast" )        return oracle::RunIsolated( [&]() { return RunTypeCast( input ); } );
    if( op == "validator" )        return RunValidator( input );
    if( op == "error" )            return RunError( input );
    if( op == "optional_variant" ) return RunOptionalVariant( input );
    if( op == "variant_factory" )  return RunVariantFactory( input );

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterPropertiesP002( REGISTRY& aRegistry )
{
    // The registry baseline: the manager after static initialisation, constructed here if no
    // linked initialiser has constructed it, so every isolated request starts from the same state.
    PROPERTY_MANAGER::Instance();
    aRegistry.Add( PROPERTIES_UNIT, "include/properties/property_mgr.h", run );
}
} // namespace oracle
