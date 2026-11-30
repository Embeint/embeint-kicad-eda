// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.properties.application.ui.p001: the inline bodies of the
// pinned include/properties/property.h, color4d_variant.h and eda_angle_variant.h.
//
// - "type_name": typeid( T ).name() and hash_code() (TYPE_NAME / TYPE_HASH) of a fixed list.
// - "choices": a program of wxPGChoices calls (wx 3.2.4, the model the property bodies use).
// - "any_convert": wxAny::GetAs<T> of one value (wx's ConvertValue, and DECLARE_ENUM_TO_WXANY's
//   for the two harness enums).
// - "enum_map": a program on ENUM_MAP<T>::Instance() of a harness enum or int.
// - "property": constructs one PROPERTY, PROPERTY_ENUM or DUMMY_PROPERTY over a field of
//   PROPS_P001_ITEM and runs a program of PROPERTY_BASE calls (the protected set<T> / get<T>
//   and the private getter / setter through explicit-instantiation member pointers), with
//   every wxOnAssert call recorded.
// - "variant_data": constructs one COLOR4D_VARIANT_DATA or EDA_ANGLE_VARIANT_DATA with the
//   genuine pinned constructor and runs its inline members ("fixture" only tells the Rust shim
//   it may stand in for the constructor; the reply reports the constructed state).
// - "type_cast": TYPE_CAST<Base, PROPS_P001_ITEM> on null or on the Base subobject of an item.
//
// The out-of-line members come from the unchanged pinned common/properties/
// color4d_variant.cpp, eda_angle_variant.cpp and std_optional_variants.cpp (properties-reference
// archive) and common/gal/color4d.cpp (font-reference). ENUM_MAP<T>::Instance() is a
// function-local static: every request first restores the three harness maps to the state
// their first construction left, so requests do not see each other.
//
// A request whose evaluation is undefined is refused with "undefined property operation"
// before it runs (the classifier below): wxPGChoices::GetLabel / GetValue past the end, a
// double converted to an integer type outside static_cast's domain (wxAny's ConvertValue,
// wxVariant::Convert( long* )), a call through a null getter, get<T> of an enum T on an int
// (RawAs reads the buffer as the enum), a static_cast of wxVariant data to another class in
// set<wxVariant>, and PositiveRatioValidator on a value that is not a double. Every request is
// read completely before anything runs. rust/kicad-properties-p001-shim mirrors this file's
// validation order and messages.
#include "registry.h"
#include <inspectable.h>
#include <properties/property.h>
#include <properties/property_validators.h>
#include <properties/std_optional_variants.h>
#include <properties/color4d_variant.h>
#include <properties/eda_angle_variant.h>
#include <gal/color4d.h>
#include <geometry/eda_angle.h>
#include <wx/any.h>
#include <wx/debug.h>
#include <wx/propgrid/property.h>
#include <wx/string.h>
#include <wx/variant.h>
#include <climits>
#include <cstdint>
#include <cstring>
#include <functional>
#include <initializer_list>
#include <memory>
#include <optional>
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

// ---------------------------------------------------------------------------------------------
// The harness classes, at namespace scope so that their type-info names are the plain ones.

enum PROPS_P001_ENUM_A : int
{
    PROPS_P001_A_ZERO = 0
};

enum class PROPS_P001_ENUM_B : uint8_t
{
    ZERO = 0
};

ENUM_TO_WXANY( PROPS_P001_ENUM_A )
ENUM_TO_WXANY( PROPS_P001_ENUM_B )

class PROPS_P001_BASE_A
{
public:
    virtual ~PROPS_P001_BASE_A() = default;

    int  GetAInt() const { return m_aInt; }
    void SetAInt( int aValue ) { m_aInt = aValue; }

    int m_aInt = 0;
};

class PROPS_P001_BASE_B
{
public:
    virtual ~PROPS_P001_BASE_B() = default;

    wxString GetBString() const { return m_bString; }
    void     SetBString( const wxString& aValue ) { m_bString = aValue; }

    wxString m_bString;
};

class PROPS_P001_ITEM : public PROPS_P001_BASE_A, public PROPS_P001_BASE_B
{
public:
    int  GetInt() const { return m_int; }
    void SetInt( int aValue ) { m_int = aValue; }

    unsigned GetUint() const { return m_uint; }
    void     SetUint( unsigned aValue ) { m_uint = aValue; }

    long long GetLongLong() const { return m_longLong; }
    void      SetLongLong( long long aValue ) { m_longLong = aValue; }

    double GetDouble() const { return m_double; }
    void   SetDouble( double aValue ) { m_double = aValue; }

    bool GetBool() const { return m_bool; }
    void SetBool( bool aValue ) { m_bool = aValue; }

    const wxString& GetString() const { return m_string; }
    void            SetString( const wxString& aValue ) { m_string = aValue; }

    EDA_ANGLE GetAngle() const { return m_angle; }
    void      SetAngle( const EDA_ANGLE& aValue ) { m_angle = aValue; }

    KIGFX::COLOR4D GetColor() const { return m_color; }
    void           SetColor( const KIGFX::COLOR4D& aValue ) { m_color = aValue; }

    std::optional<int> GetOptInt() const { return m_optInt; }
    void               SetOptInt( std::optional<int> aValue ) { m_optInt = aValue; }

    std::optional<double> GetOptDouble() const { return m_optDouble; }
    void                  SetOptDouble( std::optional<double> aValue ) { m_optDouble = aValue; }

    PROPS_P001_ENUM_A GetEnumA() const { return m_enumA; }
    void              SetEnumA( PROPS_P001_ENUM_A aValue ) { m_enumA = aValue; }

    PROPS_P001_ENUM_B GetEnumB() const { return m_enumB; }
    void              SetEnumB( PROPS_P001_ENUM_B aValue ) { m_enumB = aValue; }

    int                   m_int = 0;
    unsigned              m_uint = 0;
    long long             m_longLong = 0;
    double                m_double = 0.0;
    bool                  m_bool = false;
    wxString              m_string;
    EDA_ANGLE             m_angle;
    KIGFX::COLOR4D        m_color;
    std::optional<int>    m_optInt;
    std::optional<double> m_optDouble;
    PROPS_P001_ENUM_A     m_enumA = PROPS_P001_A_ZERO;
    PROPS_P001_ENUM_B     m_enumB = PROPS_P001_ENUM_B::ZERO;
};

namespace
{
using oracle::JSON;
using ITEM = PROPS_P001_ITEM;
using ENUM_A = PROPS_P001_ENUM_A;
using ENUM_B = PROPS_P001_ENUM_B;
constexpr const char* PROPERTIES_UNIT = "include.properties.application.ui.p001";
constexpr const char* UNDEFINED = "undefined property operation";
constexpr size_t      LIMIT = 64;
constexpr size_t      MAX_UNITS = 256;
constexpr size_t      MAX_CHOICES = 16;
constexpr uint64_t    HANDLES = 4;
constexpr double      TWO_63 = 9223372036854775808.0;
constexpr double      TWO_64 = 18446744073709551616.0;

/// Distinct addresses standing for INSPECTABLE* and EDA_ITEM* handles; never dereferenced.
char g_handles[HANDLES];

[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}

// ---------------------------------------------------------------------------------------------
// Protected and private members, through explicit instantiation (which does not check access).

#define P001_ACCESS( TAG, MEMBER )                                                                \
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

P001_ACCESS( PB_GETTER, &PROPERTY_BASE::getter )
P001_ACCESS( PB_SETTER, &PROPERTY_BASE::setter )
P001_ACCESS( PB_SET_INT, &PROPERTY_BASE::set<int> )
P001_ACCESS( PB_SET_DOUBLE, &PROPERTY_BASE::set<double> )
P001_ACCESS( PB_SET_BOOL, &PROPERTY_BASE::set<bool> )
P001_ACCESS( PB_SET_STRING, &PROPERTY_BASE::set<wxString> )
P001_ACCESS( PB_SET_VARIANT, &PROPERTY_BASE::set<wxVariant> )
P001_ACCESS( PB_GET_INT, &PROPERTY_BASE::get<int> )
P001_ACCESS( PB_GET_UNSIGNED, &PROPERTY_BASE::get<unsigned> )
P001_ACCESS( PB_GET_LONG_LONG, &PROPERTY_BASE::get<long long> )
P001_ACCESS( PB_GET_DOUBLE, &PROPERTY_BASE::get<double> )
P001_ACCESS( PB_GET_BOOL, &PROPERTY_BASE::get<bool> )
P001_ACCESS( PB_GET_STRING, &PROPERTY_BASE::get<wxString> )
P001_ACCESS( PB_GET_ANGLE, &PROPERTY_BASE::get<EDA_ANGLE> )
P001_ACCESS( PB_GET_COLOR, &PROPERTY_BASE::get<KIGFX::COLOR4D> )
P001_ACCESS( PB_GET_OPT_INT, &PROPERTY_BASE::get<std::optional<int>> )
P001_ACCESS( PB_GET_OPT_DOUBLE, &PROPERTY_BASE::get<std::optional<double>> )
P001_ACCESS( PB_GET_ENUM_A, &PROPERTY_BASE::get<PROPS_P001_ENUM_A> )
P001_ACCESS( PB_GET_ENUM_B, &PROPERTY_BASE::get<PROPS_P001_ENUM_B> )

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


uint64_t Hex64( const JSON& aValue )
{
    if( !aValue.is_string() )
        Fail( "invalid hex" );

    const std::string text = aValue.get<std::string>();

    if( text.size() != 16 )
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


double Bits( const JSON& aValue )
{
    const uint64_t bits = Hex64( aValue );
    double         value = 0.0;
    std::memcpy( &value, &bits, sizeof( value ) );
    return value;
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


std::string Do( const JSON& aStep )
{
    Object( aStep );
    return Text( aStep, "do" );
}


std::optional<wxString> OptUnits( const JSON& aValue )
{
    if( aValue.is_null() )
        return std::nullopt;

    return Units( aValue );
}


/// A COLOR4D built member by member (the component constructor asserts its range).
KIGFX::COLOR4D Color( const JSON& aValue )
{
    Object( aValue );
    Keys( aValue, { "r", "g", "b", "a", "text" } );
    KIGFX::COLOR4D color;
    color.r = Bits( Get( aValue, "r" ) );
    color.g = Bits( Get( aValue, "g" ) );
    color.b = Bits( Get( aValue, "b" ) );
    color.a = Bits( Get( aValue, "a" ) );

    if( std::optional<wxString> text = OptUnits( Get( aValue, "text" ) ) )
        color.m_text = std::make_shared<wxString>( *text );

    return color;
}


/// One wxAny request, built from a value of the named C++ type.
wxAny Any( const JSON& aValue )
{
    const JSON&       value = Object( aValue );
    const std::string type = Text( value, "type" );

    auto scalar = [&]() -> const JSON&
    {
        Keys( value, { "type", "value" } );
        return Get( value, "value" );
    };

    auto bits = [&]() -> const JSON&
    {
        Keys( value, { "type", "bits" } );
        return Get( value, "bits" );
    };

    if( type == "null" )
    {
        Keys( value, { "type" } );
        return wxAny();
    }

    if( type == "int" )
        return wxAny( Int32( scalar() ) );

    if( type == "long_long" )
        return wxAny( static_cast<long long>( Signed( scalar(), INT64_MIN, INT64_MAX ) ) );

    if( type == "unsigned" )
        return wxAny( static_cast<unsigned>( Unsigned( scalar(), UINT_MAX ) ) );

    if( type == "unsigned_long_long" )
        return wxAny( static_cast<unsigned long long>( Unsigned( scalar(), UINT64_MAX ) ) );

    if( type == "bool" )
        return wxAny( Bool( scalar() ) );

    if( type == "double" )
        return wxAny( Bits( bits() ) );

    if( type == "string" )
    {
        Keys( value, { "type", "units" } );
        return wxAny( Units( Get( value, "units" ) ) );
    }

    if( type == "optional_int" )
    {
        const JSON& v = scalar();
        return wxAny( v.is_null() ? std::optional<int>() : std::optional<int>( Int32( v ) ) );
    }

    if( type == "optional_double" )
    {
        const JSON& v = bits();
        return wxAny( v.is_null() ? std::optional<double>() : std::optional<double>( Bits( v ) ) );
    }

    if( type == "angle" )
        return wxAny( EDA_ANGLE( Bits( bits() ), DEGREES_T ) );

    if( type == "color" )
    {
        Keys( value, { "type", "color" } );
        return wxAny( Color( Get( value, "color" ) ) );
    }

    if( type == "enum_a" )
        return wxAny( static_cast<ENUM_A>( Int32( scalar() ) ) );

    if( type == "enum_b" )
        return wxAny( static_cast<ENUM_B>( static_cast<uint8_t>( Signed( scalar(), 0, 255 ) ) ) );

    Fail( "unknown type" );
}


struct CHOICE
{
    wxString label;
    int      value;
};


std::vector<CHOICE> ChoiceList( const JSON& aValue )
{
    const JSON& list = Array( aValue );

    if( list.size() > MAX_CHOICES )
        Fail( "too many choices" );

    std::vector<CHOICE> result;

    for( const JSON& entry : list )
    {
        const JSON& pair = Array( entry );

        if( pair.size() != 2 )
            Fail( "expected label and value" );

        wxString label = Units( pair.at( 0 ) );
        result.push_back( { label, Int32( pair.at( 1 ) ) } );
    }

    return result;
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


JSON ColorJSON( const KIGFX::COLOR4D& aColor )
{
    return JSON{ { "r", DoubleBits( aColor.r ) },
                 { "g", DoubleBits( aColor.g ) },
                 { "b", DoubleBits( aColor.b ) },
                 { "a", DoubleBits( aColor.a ) },
                 { "text", aColor.m_text ? UnitsJSON( *aColor.m_text ) : JSON( nullptr ) } };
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

    if( aAny.CheckType<EDA_ANGLE>() )
        return JSON{ { "type", "angle" }, { "bits", DoubleBits( aAny.As<EDA_ANGLE>().AsDegrees() ) } };

    if( aAny.CheckType<KIGFX::COLOR4D>() )
        return JSON{ { "type", "color" }, { "color", ColorJSON( aAny.As<KIGFX::COLOR4D>() ) } };

    if( aAny.CheckType<ENUM_A>() )
        return JSON{ { "type", "enum_a" }, { "value", static_cast<int>( aAny.As<ENUM_A>() ) } };

    if( aAny.CheckType<ENUM_B>() )
        return JSON{ { "type", "enum_b" }, { "value", static_cast<int>( aAny.As<ENUM_B>() ) } };

    throw std::runtime_error( "unmodelled wxAny value type" );
}


JSON ChoicesJSON( const wxPGChoices& aChoices )
{
    JSON list = JSON::array();

    for( unsigned i = 0; i < aChoices.GetCount(); ++i )
        list.push_back( JSON::array( { UnitsJSON( aChoices.GetLabel( i ) ), aChoices.GetValue( i ) } ) );

    return list;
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

/// The sources whose assertions this adapter models, by path suffix.
const char* const ASSERTION_FILES[] = { "include/properties/property.h",
                                        "include/properties/property_validators.h",
                                        "src/common/variant.cpp" };


void RecordAssertion( const wxString& aFile, int aLine, const wxString& aFunc, const wxString& aCond,
                      const wxString& aMsg )
{
    if( g_assertions )
    {
        const char* file = nullptr;

        for( const char* suffix : ASSERTION_FILES )
        {
            if( aFile.EndsWith( wxString::FromUTF8( suffix ) ) )
                file = suffix;
        }

        if( !file )
            g_foreignAssertion = true;

        g_assertions->push_back( JSON{ { "file", file ? file : "" },
                                       { "line", aLine },
                                       { "function", aFunc.utf8_string() },
                                       { "condition", aCond.utf8_string() },
                                       { "message", aMsg.utf8_string() } } );
    }

    if( g_wrappedHandler )
        g_wrappedHandler( aFile, aLine, aFunc, aCond, aMsg );
}


/// Installs RecordAssertion around the process's handler for one request, and only if a
/// handler is installed (the assertion macros call wxOnAssert only then).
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

    /// Moves the recorded calls out.
    static JSON Take()
    {
        if( g_foreignAssertion )
            throw std::runtime_error( "unexpected wx assertion site" );

        JSON calls = std::move( *g_assertions );
        *g_assertions = JSON::array();
        return calls;
    }

    ASSERTION_SCOPE( const ASSERTION_SCOPE& ) = delete;
    ASSERTION_SCOPE& operator=( const ASSERTION_SCOPE& ) = delete;
};

// ---------------------------------------------------------------------------------------------
// ENUM_MAP statics.

/// Restores ENUM_MAP<T>::Instance() to the state its construction left (the first call
/// captures it; the implicit copy assignment is public).
template <typename T>
void ResetEnumMap()
{
    static const ENUM_MAP<T> pristine = ENUM_MAP<T>::Instance();
    ENUM_MAP<T>::Instance() = pristine;
}


void ResetEnumMaps()
{
    ResetEnumMap<ENUM_A>();
    ResetEnumMap<ENUM_B>();
    ResetEnumMap<int>();
}

// ---------------------------------------------------------------------------------------------
// Value types and conversions.

enum class CLASS
{
    NUL, INT, UINT, DOUBLE, BOOL, STRING, OPT_INT, OPT_DOUBLE, ANGLE, COLOR, ENUM_A, ENUM_B
};

enum class TARGET
{
    INT, UNSIGNED, LONG_LONG, UNSIGNED_LONG_LONG, DOUBLE, BOOL, STRING, ANGLE, COLOR, OPT_INT,
    OPT_DOUBLE, ENUM_A, ENUM_B
};


TARGET Target( const std::string& aName )
{
    if( aName == "int" )                return TARGET::INT;
    if( aName == "unsigned" )           return TARGET::UNSIGNED;
    if( aName == "long_long" )          return TARGET::LONG_LONG;
    if( aName == "unsigned_long_long" ) return TARGET::UNSIGNED_LONG_LONG;
    if( aName == "double" )             return TARGET::DOUBLE;
    if( aName == "bool" )               return TARGET::BOOL;
    if( aName == "string" )             return TARGET::STRING;
    if( aName == "angle" )              return TARGET::ANGLE;
    if( aName == "color" )              return TARGET::COLOR;
    if( aName == "optional_int" )       return TARGET::OPT_INT;
    if( aName == "optional_double" )    return TARGET::OPT_DOUBLE;
    if( aName == "enum_a" )             return TARGET::ENUM_A;
    if( aName == "enum_b" )             return TARGET::ENUM_B;

    Fail( "unknown type" );
}


CLASS TargetClass( TARGET aTarget )
{
    switch( aTarget )
    {
    case TARGET::INT:
    case TARGET::LONG_LONG:          return CLASS::INT;
    case TARGET::UNSIGNED:
    case TARGET::UNSIGNED_LONG_LONG: return CLASS::UINT;
    case TARGET::DOUBLE:             return CLASS::DOUBLE;
    case TARGET::BOOL:               return CLASS::BOOL;
    case TARGET::STRING:             return CLASS::STRING;
    case TARGET::ANGLE:              return CLASS::ANGLE;
    case TARGET::COLOR:              return CLASS::COLOR;
    case TARGET::OPT_INT:            return CLASS::OPT_INT;
    case TARGET::OPT_DOUBLE:         return CLASS::OPT_DOUBLE;
    case TARGET::ENUM_A:             return CLASS::ENUM_A;
    case TARGET::ENUM_B:             return CLASS::ENUM_B;
    }

    throw std::runtime_error( "unknown target" );
}


CLASS ClassOf( const wxAny& aAny )
{
    if( aAny.IsNull() )                             return CLASS::NUL;
    if( aAny.CheckType<long long>() )               return CLASS::INT;
    if( aAny.CheckType<unsigned long long>() )      return CLASS::UINT;
    if( aAny.CheckType<double>() )                  return CLASS::DOUBLE;
    if( aAny.CheckType<bool>() )                    return CLASS::BOOL;
    if( aAny.CheckType<wxString>() )                return CLASS::STRING;
    if( aAny.CheckType<std::optional<int>>() )      return CLASS::OPT_INT;
    if( aAny.CheckType<std::optional<double>>() )   return CLASS::OPT_DOUBLE;
    if( aAny.CheckType<EDA_ANGLE>() )               return CLASS::ANGLE;
    if( aAny.CheckType<KIGFX::COLOR4D>() )          return CLASS::COLOR;
    if( aAny.CheckType<ENUM_A>() )                  return CLASS::ENUM_A;
    if( aAny.CheckType<ENUM_B>() )                  return CLASS::ENUM_B;

    throw std::runtime_error( "unmodelled wxAny value type" );
}


/// Whether GetAs of a double into an integer value type reaches static_cast<unsigned long long>
/// outside its domain (wxAnyValueTypeImplDouble::ConvertValue after its range tests).
bool ConversionUndefined( const wxAny& aValue, CLASS aDst )
{
    if( !aValue.CheckType<double>() )
        return false;

    const double v = aValue.As<double>();
    const bool   inCastDomain = v > -1.0 && v < TWO_64;

    if( aDst == CLASS::INT )
    {
        const bool rejected = v < -TWO_63 || v > TWO_63;
        return !rejected && !inCastDomain;
    }

    if( aDst == CLASS::UINT )
    {
        const bool rejected = v < 0.0 || v > TWO_64;
        return !rejected && !inCastDomain;
    }

    return false;
}


/// GetAs<T> of a value, described with T.
JSON ConvertJSON( const wxAny& aAny, TARGET aTarget )
{
    auto result = [&]( bool aOk, JSON aValue )
    {
        return JSON{ { "ok", aOk }, { "value", aOk ? std::move( aValue ) : JSON( nullptr ) } };
    };

    switch( aTarget )
    {
    case TARGET::INT:
    {
        int v = 0;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "int" }, { "value", v } } );
    }
    case TARGET::UNSIGNED:
    {
        unsigned v = 0;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "unsigned" }, { "value", v } } );
    }
    case TARGET::LONG_LONG:
    {
        long long v = 0;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "long_long" }, { "value", v } } );
    }
    case TARGET::UNSIGNED_LONG_LONG:
    {
        unsigned long long v = 0;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "unsigned_long_long" }, { "value", v } } );
    }
    case TARGET::DOUBLE:
    {
        double v = 0.0;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "double" }, { "bits", DoubleBits( v ) } } );
    }
    case TARGET::BOOL:
    {
        bool v = false;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "bool" }, { "value", v } } );
    }
    case TARGET::STRING:
    {
        wxString v;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "string" }, { "units", UnitsJSON( v ) } } );
    }
    case TARGET::ANGLE:
    {
        EDA_ANGLE v;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "angle" }, { "bits", DoubleBits( v.AsDegrees() ) } } );
    }
    case TARGET::COLOR:
    {
        KIGFX::COLOR4D v;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "color" }, { "color", ColorJSON( v ) } } );
    }
    case TARGET::OPT_INT:
    {
        std::optional<int> v;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "optional_int" }, { "value", OptionalInt( v ) } } );
    }
    case TARGET::OPT_DOUBLE:
    {
        std::optional<double> v;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "optional_double" }, { "bits", OptionalBits( v ) } } );
    }
    case TARGET::ENUM_A:
    {
        ENUM_A v = PROPS_P001_A_ZERO;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "enum_a" }, { "value", static_cast<int>( v ) } } );
    }
    case TARGET::ENUM_B:
    {
        ENUM_B v = ENUM_B::ZERO;
        bool ok = aAny.GetAs( &v );
        return result( ok, JSON{ { "type", "enum_b" }, { "value", static_cast<int>( v ) } } );
    }
    }

    throw std::runtime_error( "unknown target" );
}

// ---------------------------------------------------------------------------------------------
// type_name.

JSON RunTypeName( const JSON& aInput )
{
    Keys( aInput, { "op", "type" } );
    const std::string key = Text( aInput, "type" );

    auto of = []( const std::type_info& aInfo )
    {
        return JSON{ { "name", aInfo.name() }, { "hash", Hex16( aInfo.hash_code() ) } };
    };

    if( key == "PROPS_P001_ITEM" )                  return of( typeid( PROPS_P001_ITEM ) );
    if( key == "PROPS_P001_BASE_A" )                return of( typeid( PROPS_P001_BASE_A ) );
    if( key == "PROPS_P001_BASE_B" )                return of( typeid( PROPS_P001_BASE_B ) );
    if( key == "PROPS_P001_ENUM_A" )                return of( typeid( PROPS_P001_ENUM_A ) );
    if( key == "PROPS_P001_ENUM_B" )                return of( typeid( PROPS_P001_ENUM_B ) );
    if( key == "PROPERTY_BASE" )                    return of( typeid( PROPERTY_BASE ) );
    if( key == "TYPE_CAST_BASE" )                   return of( typeid( TYPE_CAST_BASE ) );
    if( key == "PROPERTY_DISPLAY" )                 return of( typeid( PROPERTY_DISPLAY ) );
    if( key == "ORIGIN_TRANSFORMS::COORD_TYPES_T" ) return of( typeid( ORIGIN_TRANSFORMS::COORD_TYPES_T ) );
    if( key == "COLOR4D_VARIANT_DATA" )             return of( typeid( COLOR4D_VARIANT_DATA ) );
    if( key == "EDA_ANGLE_VARIANT_DATA" )           return of( typeid( EDA_ANGLE_VARIANT_DATA ) );
    if( key == "INSPECTABLE" )                      return of( typeid( INSPECTABLE ) );
    if( key == "int" )                              return of( typeid( int ) );
    if( key == "unsigned" )                         return of( typeid( unsigned ) );
    if( key == "long long" )                        return of( typeid( long long ) );
    if( key == "double" )                           return of( typeid( double ) );
    if( key == "bool" )                             return of( typeid( bool ) );
    if( key == "wxString" )                         return of( typeid( wxString ) );
    if( key == "EDA_ANGLE" )                        return of( typeid( EDA_ANGLE ) );
    if( key == "KIGFX::COLOR4D" )                   return of( typeid( KIGFX::COLOR4D ) );
    if( key == "std::optional<int>" )               return of( typeid( std::optional<int> ) );
    if( key == "std::optional<double>" )            return of( typeid( std::optional<double> ) );

    Fail( "unknown type" );
}

// ---------------------------------------------------------------------------------------------
// choices.

JSON RunChoices( const JSON& aInput )
{
    Keys( aInput, { "op", "steps" } );

    struct STEP
    {
        std::string op;
        wxString    label;
        int         value = 0;
        unsigned    index = 0;
    };

    std::vector<STEP> program;

    for( const JSON& step : Steps( Get( aInput, "steps" ) ) )
    {
        STEP s;
        s.op = Do( step );

        if( s.op == "add" )
        {
            Keys( step, { "do", "label", "value" } );
            s.label = Units( Get( step, "label" ) );
            s.value = Int32( Get( step, "value" ) );
        }
        else if( s.op == "add_default" )
        {
            Keys( step, { "do", "label" } );
            s.label = Units( Get( step, "label" ) );
        }
        else if( s.op == "clear" || s.op == "count" )
        {
            Keys( step, { "do" } );
        }
        else if( s.op == "index" )
        {
            Keys( step, { "do", "value" } );
            s.value = Int32( Get( step, "value" ) );
        }
        else if( s.op == "label" || s.op == "value" )
        {
            Keys( step, { "do", "index" } );
            s.index = static_cast<unsigned>( Unsigned( Get( step, "index" ), UINT_MAX ) );
        }
        else
        {
            Fail( "unknown step" );
        }

        program.push_back( s );
    }

    // GetLabel and GetValue past the end assert and then read past the vector.
    uint64_t count = 0;

    for( const STEP& s : program )
    {
        if( s.op == "add" || s.op == "add_default" )
            count++;
        else if( s.op == "clear" )
            count = 0;
        else if( ( s.op == "label" || s.op == "value" ) && s.index >= count )
            Fail( UNDEFINED );
    }

    wxPGChoices choices;
    JSON        results = JSON::array();

    for( const STEP& s : program )
    {
        if( s.op == "add" )
        {
            choices.Add( s.label, s.value );
            results.push_back( nullptr );
        }
        else if( s.op == "add_default" )
        {
            choices.Add( s.label );
            results.push_back( nullptr );
        }
        else if( s.op == "clear" )
        {
            choices.Clear();
            results.push_back( nullptr );
        }
        else if( s.op == "count" )
        {
            results.push_back( choices.GetCount() );
        }
        else if( s.op == "index" )
        {
            results.push_back( choices.Index( s.value ) );
        }
        else if( s.op == "label" )
        {
            results.push_back( UnitsJSON( choices.GetLabel( s.index ) ) );
        }
        else
        {
            results.push_back( choices.GetValue( s.index ) );
        }
    }

    return JSON{ { "results", results }, { "choices", ChoicesJSON( choices ) } };
}

// ---------------------------------------------------------------------------------------------
// any_convert.

JSON RunAnyConvert( const JSON& aInput )
{
    Keys( aInput, { "op", "value", "to" } );
    const wxAny  value = Any( Get( aInput, "value" ) );
    const TARGET to = Target( Text( aInput, "to" ) );

    if( ConversionUndefined( value, TargetClass( to ) ) )
        Fail( UNDEFINED );

    return ConvertJSON( value, to );
}

// ---------------------------------------------------------------------------------------------
// enum_map.

enum class WHICH
{
    A, B, INT
};


WHICH Which( const std::string& aName )
{
    if( aName == "enum_a" ) return WHICH::A;
    if( aName == "enum_b" ) return WHICH::B;
    if( aName == "int" )    return WHICH::INT;

    Fail( "unknown enum" );
}


int64_t EnumValue( WHICH aWhich, const JSON& aValue )
{
    if( aWhich == WHICH::B )
        return Signed( aValue, 0, 255 );

    return Signed( aValue, INT_MIN, INT_MAX );
}


struct ENUM_STEP
{
    std::string op;
    int64_t     value = 0;
    wxString    name;
    TARGET      to = TARGET::INT;
};


std::vector<ENUM_STEP> EnumSteps( WHICH aWhich, const JSON& aList )
{
    std::vector<ENUM_STEP> program;

    for( const JSON& step : Steps( aList ) )
    {
        ENUM_STEP s;
        s.op = Do( step );

        if( s.op == "map" )
        {
            Keys( step, { "do", "value", "name" } );
            s.value = EnumValue( aWhich, Get( step, "value" ) );
            s.name = Units( Get( step, "name" ) );
        }
        else if( s.op == "undefined" || s.op == "to_string" || s.op == "is_value_defined" )
        {
            Keys( step, { "do", "value" } );
            s.value = EnumValue( aWhich, Get( step, "value" ) );
        }
        else if( s.op == "get_undefined" || s.op == "choices" )
        {
            Keys( step, { "do" } );
        }
        else if( s.op == "to_enum" )
        {
            Keys( step, { "do", "name" } );
            s.name = Units( Get( step, "name" ) );
        }
        else if( s.op == "convert" )
        {
            Keys( step, { "do", "value", "to" } );

            if( aWhich == WHICH::INT )
                Fail( "unknown step" );

            s.value = EnumValue( aWhich, Get( step, "value" ) );
            s.to = Target( Text( step, "to" ) );
        }
        else
        {
            Fail( "unknown step" );
        }

        program.push_back( s );
    }

    return program;
}


template <typename T>
T FromValue( int64_t aValue )
{
    if constexpr( std::is_same_v<T, ENUM_B> )
        return static_cast<ENUM_B>( static_cast<uint8_t>( aValue ) );
    else
        return static_cast<T>( static_cast<int>( aValue ) );
}


template <typename T>
int64_t ToValue( T aValue )
{
    if constexpr( std::is_same_v<T, ENUM_B> )
        return static_cast<uint8_t>( aValue );
    else
        return static_cast<int>( aValue );
}


template <typename T>
JSON RunEnumSteps( const std::vector<ENUM_STEP>& aProgram )
{
    ENUM_MAP<T>& map = ENUM_MAP<T>::Instance();
    JSON         results = JSON::array();

    for( const ENUM_STEP& s : aProgram )
    {
        if( s.op == "map" )
        {
            map.Map( FromValue<T>( s.value ), s.name );
            results.push_back( nullptr );
        }
        else if( s.op == "undefined" )
        {
            map.Undefined( FromValue<T>( s.value ) );
            results.push_back( nullptr );
        }
        else if( s.op == "get_undefined" )
        {
            results.push_back( ToValue( map.GetUndefined() ) );
        }
        else if( s.op == "to_string" )
        {
            results.push_back( UnitsJSON( map.ToString( FromValue<T>( s.value ) ) ) );
        }
        else if( s.op == "is_value_defined" )
        {
            results.push_back( map.IsValueDefined( FromValue<T>( s.value ) ) );
        }
        else if( s.op == "to_enum" )
        {
            results.push_back( ToValue( map.ToEnum( s.name ) ) );
        }
        else if( s.op == "choices" )
        {
            results.push_back( ChoicesJSON( map.Choices() ) );
        }
        else
        {
            if constexpr( std::is_enum_v<T> )
                results.push_back( ConvertJSON( wxAny( FromValue<T>( s.value ) ), s.to ) );
            else
                throw std::runtime_error( "conversion of a non-enum map" );
        }
    }

    return results;
}


JSON RunEnumMap( const JSON& aInput )
{
    Keys( aInput, { "op", "enum", "steps" } );
    const WHICH                  which = Which( Text( aInput, "enum" ) );
    const std::vector<ENUM_STEP> program = EnumSteps( which, Get( aInput, "steps" ) );
    JSON                         results;

    switch( which )
    {
    case WHICH::A:   results = RunEnumSteps<ENUM_A>( program ); break;
    case WHICH::B:   results = RunEnumSteps<ENUM_B>( program ); break;
    case WHICH::INT: results = RunEnumSteps<int>( program ); break;
    }

    return JSON{ { "results", results } };
}

// ---------------------------------------------------------------------------------------------
// property.

enum class FIELD
{
    INT, UINT, LONG_LONG, DOUBLE, BOOL, STRING, ANGLE, COLOR, OPT_INT, OPT_DOUBLE, ENUM_A, ENUM_B,
    A_INT, B_STRING
};


FIELD Field( const std::string& aName )
{
    if( aName == "int" )        return FIELD::INT;
    if( aName == "uint" )       return FIELD::UINT;
    if( aName == "long_long" )  return FIELD::LONG_LONG;
    if( aName == "double" )     return FIELD::DOUBLE;
    if( aName == "bool" )       return FIELD::BOOL;
    if( aName == "string" )     return FIELD::STRING;
    if( aName == "angle" )      return FIELD::ANGLE;
    if( aName == "color" )      return FIELD::COLOR;
    if( aName == "opt_int" )    return FIELD::OPT_INT;
    if( aName == "opt_double" ) return FIELD::OPT_DOUBLE;
    if( aName == "enum_a" )     return FIELD::ENUM_A;
    if( aName == "enum_b" )     return FIELD::ENUM_B;
    if( aName == "a_int" )      return FIELD::A_INT;
    if( aName == "b_string" )   return FIELD::B_STRING;

    Fail( "unknown field" );
}


CLASS FieldClass( FIELD aField )
{
    switch( aField )
    {
    case FIELD::INT:
    case FIELD::LONG_LONG:
    case FIELD::A_INT:      return CLASS::INT;
    case FIELD::UINT:       return CLASS::UINT;
    case FIELD::DOUBLE:     return CLASS::DOUBLE;
    case FIELD::BOOL:       return CLASS::BOOL;
    case FIELD::STRING:
    case FIELD::B_STRING:   return CLASS::STRING;
    case FIELD::ANGLE:      return CLASS::ANGLE;
    case FIELD::COLOR:      return CLASS::COLOR;
    case FIELD::OPT_INT:    return CLASS::OPT_INT;
    case FIELD::OPT_DOUBLE: return CLASS::OPT_DOUBLE;
    case FIELD::ENUM_A:     return CLASS::ENUM_A;
    case FIELD::ENUM_B:     return CLASS::ENUM_B;
    }

    throw std::runtime_error( "unknown field" );
}


void SetField( ITEM& aItem, FIELD aField, const JSON& aValue )
{
    switch( aField )
    {
    case FIELD::INT:        aItem.m_int = Int32( aValue ); break;
    case FIELD::UINT:       aItem.m_uint = static_cast<unsigned>( Unsigned( aValue, UINT_MAX ) ); break;
    case FIELD::LONG_LONG:  aItem.m_longLong = Signed( aValue, INT64_MIN, INT64_MAX ); break;
    case FIELD::DOUBLE:     aItem.m_double = Bits( aValue ); break;
    case FIELD::BOOL:       aItem.m_bool = Bool( aValue ); break;
    case FIELD::STRING:     aItem.m_string = Units( aValue ); break;
    case FIELD::ANGLE:      aItem.m_angle = EDA_ANGLE( Bits( aValue ), DEGREES_T ); break;
    case FIELD::COLOR:      aItem.m_color = Color( aValue ); break;
    case FIELD::OPT_INT:
        aItem.m_optInt = aValue.is_null() ? std::optional<int>() : std::optional<int>( Int32( aValue ) );
        break;
    case FIELD::OPT_DOUBLE:
        aItem.m_optDouble = aValue.is_null() ? std::optional<double>()
                                             : std::optional<double>( Bits( aValue ) );
        break;
    case FIELD::ENUM_A:     aItem.m_enumA = static_cast<ENUM_A>( Int32( aValue ) ); break;
    case FIELD::ENUM_B:
        aItem.m_enumB = static_cast<ENUM_B>( static_cast<uint8_t>( Unsigned( aValue, 255 ) ) );
        break;
    case FIELD::A_INT:      aItem.m_aInt = Int32( aValue ); break;
    case FIELD::B_STRING:   aItem.m_bString = Units( aValue ); break;
    }
}


JSON ObjectJSON( const ITEM& aItem )
{
    return JSON{ { "int", aItem.m_int },
                 { "uint", aItem.m_uint },
                 { "long_long", aItem.m_longLong },
                 { "double", DoubleBits( aItem.m_double ) },
                 { "bool", aItem.m_bool },
                 { "string", UnitsJSON( aItem.m_string ) },
                 { "angle", DoubleBits( aItem.m_angle.AsDegrees() ) },
                 { "color", ColorJSON( aItem.m_color ) },
                 { "opt_int", OptionalInt( aItem.m_optInt ) },
                 { "opt_double", OptionalBits( aItem.m_optDouble ) },
                 { "enum_a", static_cast<int>( aItem.m_enumA ) },
                 { "enum_b", static_cast<int>( aItem.m_enumB ) },
                 { "a_int", aItem.m_aInt },
                 { "b_string", UnitsJSON( aItem.m_bString ) } };
}


/// PROPERTY, PROPERTY_ENUM (its constructor taking a const getter: the one taking a non-const
/// getter omits the coordinate argument of PROPERTY's protected constructor, so it does not
/// compile when instantiated) or DUMMY_PROPERTY.
enum class KIND
{
    PROPERTY, ENUM, DUMMY
};

enum class PREDICATE
{
    TRUE_, FALSE_, IS_NULL, EVEN, EMPTY
};


PREDICATE Predicate( const std::string& aName )
{
    if( aName == "true" )    return PREDICATE::TRUE_;
    if( aName == "false" )   return PREDICATE::FALSE_;
    if( aName == "is_null" ) return PREDICATE::IS_NULL;
    if( aName == "even" )    return PREDICATE::EVEN;
    if( aName == "empty" )   return PREDICATE::EMPTY;

    Fail( "unknown function" );
}


std::function<bool( INSPECTABLE* )> PredicateFunc( PREDICATE aPredicate )
{
    switch( aPredicate )
    {
    case PREDICATE::TRUE_:   return []( INSPECTABLE* ) { return true; };
    case PREDICATE::FALSE_:  return []( INSPECTABLE* ) { return false; };
    case PREDICATE::IS_NULL: return []( INSPECTABLE* aObject ) { return aObject == nullptr; };
    case PREDICATE::EVEN:
        return []( INSPECTABLE* aObject )
        {
            return aObject && ( reinterpret_cast<char*>( aObject ) - g_handles ) % 2 == 0;
        };
    case PREDICATE::EMPTY:   return std::function<bool( INSPECTABLE* )>();
    }

    throw std::runtime_error( "unknown predicate" );
}


std::function<wxPGChoices( INSPECTABLE* )> ChoicesFunc( const std::string& aName )
{
    if( aName == "empty" )
        return std::function<wxPGChoices( INSPECTABLE* )>();

    if( aName == "fixed" )
    {
        return []( INSPECTABLE* )
        {
            wxPGChoices choices;
            choices.Add( wxS( "A" ), 1 );
            choices.Add( wxS( "B" ), 2 );
            return choices;
        };
    }

    if( aName == "by_object" )
    {
        return []( INSPECTABLE* aObject )
        {
            wxPGChoices choices;
            const long  count = aObject ? reinterpret_cast<char*>( aObject ) - g_handles + 1 : 0;

            for( long i = 0; i < count; ++i )
            {
                wchar_t label[2] = { L'C', static_cast<wchar_t>( L'0' + i ) };
                choices.Add( wxString( label, 2 ) );
            }

            return choices;
        };
    }

    Fail( "unknown function" );
}


enum class VALIDATOR
{
    NUL, EMPTY, POSITIVE_INT, POSITIVE_RATIO, RANGE_INT
};


PROPERTY_VALIDATOR_FN ValidatorFunc( VALIDATOR aValidator )
{
    switch( aValidator )
    {
    case VALIDATOR::NUL:            return PROPERTY_BASE::NullValidator;
    case VALIDATOR::EMPTY:          return PROPERTY_VALIDATOR_FN();
    case VALIDATOR::POSITIVE_INT:   return PROPERTY_VALIDATORS::PositiveIntValidator;
    case VALIDATOR::POSITIVE_RATIO: return PROPERTY_VALIDATORS::PositiveRatioValidator;
    case VALIDATOR::RANGE_INT:      return PROPERTY_VALIDATORS::RangeIntValidator<0, 100000000>;
    }

    throw std::runtime_error( "unknown validator" );
}


/// A wxVariant request.
struct VARIANT_REQ
{
    std::string             type;
    long                    longValue = 0;
    double                  doubleValue = 0.0;
    bool                    boolValue = false;
    wxString                text;
    std::optional<int>      optInt;
    std::optional<double>   optDouble;
    KIGFX::COLOR4D          color;
};


VARIANT_REQ VariantReq( const JSON& aValue )
{
    Object( aValue );
    VARIANT_REQ req;
    req.type = Text( aValue, "type" );

    auto scalar = [&]() -> const JSON&
    {
        Keys( aValue, { "type", "value" } );
        return Get( aValue, "value" );
    };

    auto bits = [&]() -> const JSON&
    {
        Keys( aValue, { "type", "bits" } );
        return Get( aValue, "bits" );
    };

    if( req.type == "null" )
    {
        Keys( aValue, { "type" } );
    }
    else if( req.type == "long" )
    {
        req.longValue = Signed( scalar(), INT64_MIN, INT64_MAX );
    }
    else if( req.type == "double" || req.type == "angle" )
    {
        req.doubleValue = Bits( bits() );
    }
    else if( req.type == "bool" )
    {
        req.boolValue = Bool( scalar() );
    }
    else if( req.type == "string" )
    {
        Keys( aValue, { "type", "units" } );
        req.text = Units( Get( aValue, "units" ) );
    }
    else if( req.type == "optional_int" )
    {
        const JSON& v = scalar();

        if( !v.is_null() )
            req.optInt = Int32( v );
    }
    else if( req.type == "optional_double" )
    {
        const JSON& v = bits();

        if( !v.is_null() )
            req.optDouble = Bits( v );
    }
    else if( req.type == "color" )
    {
        Keys( aValue, { "type", "color" } );
        req.color = Color( Get( aValue, "color" ) );
    }
    else
    {
        Fail( "unknown type" );
    }

    return req;
}


wxVariant MakeVariant( const VARIANT_REQ& aReq )
{
    if( aReq.type == "null" )            return wxVariant();
    if( aReq.type == "long" )            return wxVariant( aReq.longValue );
    if( aReq.type == "double" )          return wxVariant( aReq.doubleValue );
    if( aReq.type == "bool" )            return wxVariant( aReq.boolValue );
    if( aReq.type == "string" )          return wxVariant( aReq.text );
    if( aReq.type == "optional_int" )    return wxVariant( new STD_OPTIONAL_INT_VARIANT_DATA( aReq.optInt ) );
    if( aReq.type == "optional_double" ) return wxVariant( new STD_OPTIONAL_DOUBLE_VARIANT_DATA( aReq.optDouble ) );
    if( aReq.type == "angle" )
        return wxVariant( new EDA_ANGLE_VARIANT_DATA( EDA_ANGLE( aReq.doubleValue, DEGREES_T ) ) );

    return wxVariant( new COLOR4D_VARIANT_DATA( aReq.color ) );
}


struct SET_REQ
{
    std::string type;
    int         intValue = 0;
    double      doubleValue = 0.0;
    bool        boolValue = false;
    wxString    text;
    VARIANT_REQ variant;
};


SET_REQ SetReq( const JSON& aValue )
{
    Object( aValue );
    SET_REQ req;
    req.type = Text( aValue, "type" );

    if( req.type == "int" )
    {
        Keys( aValue, { "type", "value" } );
        req.intValue = Int32( Get( aValue, "value" ) );
    }
    else if( req.type == "double" )
    {
        Keys( aValue, { "type", "bits" } );
        req.doubleValue = Bits( Get( aValue, "bits" ) );
    }
    else if( req.type == "bool" )
    {
        Keys( aValue, { "type", "value" } );
        req.boolValue = Bool( Get( aValue, "value" ) );
    }
    else if( req.type == "string" )
    {
        Keys( aValue, { "type", "units" } );
        req.text = Units( Get( aValue, "units" ) );
    }
    else if( req.type == "variant" )
    {
        Keys( aValue, { "type", "variant" } );
        req.variant = VariantReq( Get( aValue, "variant" ) );
    }
    else
    {
        Fail( "unknown type" );
    }

    return req;
}


struct STEP
{
    std::string         op;
    wxString            text;
    char*               handle = nullptr;
    PREDICATE           predicate = PREDICATE::TRUE_;
    std::vector<CHOICE> choices;
    std::string         name;
    unsigned            number = 0;
    bool                hasFlagValue = false;
    bool                flagValue = false;
    VALIDATOR           validator = VALIDATOR::NUL;
    wxAny               any;
    SET_REQ             set;
    TARGET              target = TARGET::INT;
};


STEP PropertyStep( const JSON& aStep )
{
    STEP s;
    s.op = Do( aStep );
    const std::string& op = s.op;

    auto only = [&]() { Keys( aStep, { "do" } ); };
    auto with = [&]( const char* aName ) -> const JSON&
    {
        Keys( aStep, { "do", aName } );
        return Get( aStep, aName );
    };
    auto string = [&]( const char* aName )
    {
        const JSON& v = with( aName );

        if( !v.is_string() )
            Fail( "expected string" );

        return v.get<std::string>();
    };

    if( op == "name" || op == "help" || op == "choices" || op == "has_choices"
        || op == "translate_choices" || op == "ignore_value" || op == "hashes" || op == "display"
        || op == "coord" || op == "flags" || op == "group" || op == "getter" || op == "object" )
    {
        only();
    }
    else if( op == "set_help" || op == "set_group" )
    {
        s.text = Units( with( "text" ) );
    }
    else if( op == "available" || op == "writeable" || op == "indeterminate" || op == "get_choices" )
    {
        s.handle = Handle( with( "object" ) );
    }
    else if( op == "set_available" || op == "set_writeable" || op == "set_indeterminate" )
    {
        s.predicate = Predicate( string( "func" ) );
    }
    else if( op == "set_choices" )
    {
        s.choices = ChoiceList( with( "choices" ) );
    }
    else if( op == "set_choices_func" )
    {
        s.name = string( "func" );

        if( s.name != "empty" && s.name != "fixed" && s.name != "by_object" )
            Fail( "unknown function" );
    }
    else if( op == "set_display" )
    {
        s.number = static_cast<unsigned>( Unsigned( with( "value" ), 15 ) );
    }
    else if( op == "set_coord" )
    {
        s.number = static_cast<unsigned>( Unsigned( with( "value" ), 7 ) );
    }
    else if( op == "set_flag" )
    {
        Keys( aStep, { "do", "flag", "value" } );
        s.name = Text( aStep, "flag" );

        if( s.name != "properties_manager" && s.name != "rules_editor" && s.name != "library_editors"
            && s.name != "design_editors" && s.name != "copyable" )
        {
            Fail( "unknown flag" );
        }

        const JSON& v = Get( aStep, "value" );

        if( !v.is_null() )
        {
            s.hasFlagValue = true;
            s.flagValue = Bool( v );
        }
    }
    else if( op == "set_validator" )
    {
        const std::string name = string( "validator" );

        if( name == "null" )                s.validator = VALIDATOR::NUL;
        else if( name == "empty" )          s.validator = VALIDATOR::EMPTY;
        else if( name == "positive_int" )   s.validator = VALIDATOR::POSITIVE_INT;
        else if( name == "positive_ratio" ) s.validator = VALIDATOR::POSITIVE_RATIO;
        else if( name == "range_int" )      s.validator = VALIDATOR::RANGE_INT;
        else                                Fail( "unknown validator" );
    }
    else if( op == "validate" )
    {
        Keys( aStep, { "do", "value", "item" } );
        s.any = Any( Get( aStep, "value" ) );
        s.handle = Handle( Get( aStep, "item" ) );
    }
    else if( op == "set" )
    {
        s.set = SetReq( with( "value" ) );
    }
    else if( op == "get" )
    {
        s.target = Target( string( "type" ) );

        // get<unsigned long long> is not instantiated.
        if( s.target == TARGET::UNSIGNED_LONG_LONG )
            Fail( "unknown type" );
    }
    else if( op == "setter" )
    {
        s.any = Any( with( "value" ) );
    }
    else
    {
        Fail( "unknown step" );
    }

    return s;
}


struct ENUM_INIT
{
    WHICH                                   which;
    std::vector<std::pair<int64_t, wxString>> map;
    std::optional<int64_t>                  undefined;
};


struct PROPERTY_REQ
{
    KIND                   kind = KIND::PROPERTY;
    FIELD                  field = FIELD::INT;
    bool                   setter = true;
    bool                   getter = true;
    int                    display = 0;
    int                    coord = 0;
    wxString               name;
    std::vector<std::pair<FIELD, JSON>> object;
    std::vector<ENUM_INIT> enums;
    std::vector<STEP>      steps;
};


PROPERTY_REQ PropertyReq( const JSON& aInput )
{
    Keys( aInput, { "op", "kind", "field", "setter", "getter", "display", "coord", "name", "object",
                    "enums", "steps" } );
    PROPERTY_REQ req;
    req.field = Field( Text( aInput, "field" ) );
    const std::string kind = Text( aInput, "kind" );

    if( kind == "property" )   req.kind = KIND::PROPERTY;
    else if( kind == "enum" )  req.kind = KIND::ENUM;
    else if( kind == "dummy" ) req.kind = KIND::DUMMY;
    else                       Fail( "unknown kind" );

    if( req.kind == KIND::ENUM && req.field != FIELD::ENUM_A && req.field != FIELD::ENUM_B
        && req.field != FIELD::INT )
    {
        Fail( "no such property" );
    }

    req.display = static_cast<int>( Unsigned( Get( aInput, "display" ), 15 ) );
    req.coord = static_cast<int>( Unsigned( Get( aInput, "coord" ), 7 ) );

    // DUMMY_PROPERTY's constructor takes only the name.
    if( req.kind == KIND::DUMMY && ( req.coord != 0 || req.display != 0 ) )
        Fail( "no such constructor" );

    for( const auto& [name, value] : Object( Get( aInput, "object" ) ).items() )
        req.object.emplace_back( Field( name ), value );

    for( const auto& [name, spec] : Object( Get( aInput, "enums" ) ).items() )
    {
        ENUM_INIT init;
        init.which = Which( name );
        Object( spec );
        Keys( spec, { "map", "undefined" } );
        const JSON& list = Array( Get( spec, "map" ) );

        if( list.size() > MAX_CHOICES )
            Fail( "too many choices" );

        for( const JSON& entry : list )
        {
            const JSON& pair = Array( entry );

            if( pair.size() != 2 )
                Fail( "expected value and name" );

            const int64_t value = EnumValue( init.which, pair.at( 0 ) );
            init.map.emplace_back( value, Units( pair.at( 1 ) ) );
        }

        const JSON& undefined = Get( spec, "undefined" );

        if( !undefined.is_null() )
            init.undefined = EnumValue( init.which, undefined );

        req.enums.push_back( init );
    }

    for( const JSON& step : Steps( Get( aInput, "steps" ) ) )
        req.steps.push_back( PropertyStep( step ) );

    req.setter = Bool( Get( aInput, "setter" ) );
    req.getter = Bool( Get( aInput, "getter" ) );
    req.name = Units( Get( aInput, "name" ) );
    return req;
}


CLASS GetterClass( const PROPERTY_REQ& aReq )
{
    return aReq.kind == KIND::DUMMY ? CLASS::NUL : FieldClass( aReq.field );
}


/// Whether the program reaches an undefined evaluation (every step runs: exceptions are caught
/// per step and assertions return).
bool PropertyUndefined( const PROPERTY_REQ& aReq )
{
    const bool callsNullGetter = aReq.kind != KIND::DUMMY && !aReq.getter;

    auto setterUndefined = [&]( const wxAny& aValue )
    {
        return aReq.kind == KIND::PROPERTY && aReq.setter
               && ConversionUndefined( aValue, FieldClass( aReq.field ) );
    };

    VALIDATOR validator = VALIDATOR::NUL;

    for( const STEP& s : aReq.steps )
    {
        if( s.op == "getter" && callsNullGetter )
            return true;

        if( s.op == "get" )
        {
            if( callsNullGetter )
                return true;

            CLASS cls = GetterClass( aReq );

            if( cls == CLASS::BOOL && s.target != TARGET::BOOL )
                cls = CLASS::INT;

            if( ( s.target == TARGET::ENUM_A || s.target == TARGET::ENUM_B ) && cls == CLASS::INT )
                return true;
        }

        if( s.op == "setter" && setterUndefined( s.any ) )
            return true;

        if( s.op == "set" )
        {
            wxAny a;

            if( s.set.type == "int" )
            {
                a = s.set.intValue;
            }
            else if( s.set.type == "double" )
            {
                a = s.set.doubleValue;
            }
            else if( s.set.type == "bool" )
            {
                a = s.set.boolValue;
            }
            else if( s.set.type == "variant" )
            {
                if( aReq.kind == KIND::DUMMY )
                    continue;

                if( callsNullGetter )
                    return true;

                const CLASS        cls = GetterClass( aReq );
                const std::string& vt = s.set.variant.type;

                if( cls == CLASS::UINT )
                {
                    const double d = s.set.variant.doubleValue;

                    if( vt == "double" && !( d >= -TWO_63 && d < TWO_63 ) )
                        return true;

                    continue;
                }

                if( ( cls == CLASS::OPT_INT || cls == CLASS::OPT_DOUBLE ) && vt == "null" )
                    continue;

                if( ( cls == CLASS::OPT_INT && vt == "optional_int" )
                    || ( cls == CLASS::OPT_DOUBLE && vt == "optional_double" )
                    || ( cls == CLASS::ANGLE && vt == "angle" )
                    || ( cls == CLASS::COLOR && vt == "color" ) )
                {
                    continue;
                }

                if( cls == CLASS::OPT_INT || cls == CLASS::OPT_DOUBLE || cls == CLASS::ANGLE
                    || cls == CLASS::COLOR )
                {
                    return true;
                }

                if( vt != "double" )
                    continue;

                a = s.set.variant.doubleValue;
            }

            if( setterUndefined( a ) )
                return true;
        }

        if( s.op == "set_validator" )
            validator = s.validator;

        if( s.op == "validate" && validator == VALIDATOR::POSITIVE_RATIO
            && ClassOf( s.any ) != CLASS::DOUBLE )
        {
            return true;
        }
    }

    return false;
}


/// The property over one field; PROPERTY_ENUM is instantiated only for the enum and int fields
/// (ENUMS), whose static_cast<T>( int ) compiles.
template <typename T, typename BASE, bool ENUMS, typename GETC, typename SET>
PROPERTY_BASE* MakeProperty( const PROPERTY_REQ& aReq, GETC aGetter, SET aSetter )
{
    const auto display = static_cast<PROPERTY_DISPLAY>( aReq.display );
    const auto coord = static_cast<ORIGIN_TRANSFORMS::COORD_TYPES_T>( aReq.coord );
    const SET  setter = aReq.setter ? aSetter : static_cast<SET>( nullptr );
    const GETC getter = aReq.getter ? aGetter : static_cast<GETC>( nullptr );

    switch( aReq.kind )
    {
    case KIND::PROPERTY:
        return new PROPERTY<ITEM, T, BASE>( aReq.name, setter, getter, display, coord );
    case KIND::ENUM:
        if constexpr( ENUMS )
            return new PROPERTY_ENUM<ITEM, T, BASE>( aReq.name, setter, getter, display, coord );
        else
            throw std::runtime_error( "no such property" );
    case KIND::DUMMY:
        return new DUMMY_PROPERTY<ITEM, T, BASE>( aReq.name );
    }

    throw std::runtime_error( "unknown kind" );
}


template <typename T, typename BASE, typename GETC, typename SET>
PROPERTY_BASE* MakePlain( const PROPERTY_REQ& aReq, GETC aGetter, SET aSetter )
{
    return MakeProperty<T, BASE, false>( aReq, aGetter, aSetter );
}


PROPERTY_BASE* Build( const PROPERTY_REQ& aReq )
{
    switch( aReq.field )
    {
    case FIELD::INT:
        return MakeProperty<int, ITEM, true>( aReq, &ITEM::GetInt, &ITEM::SetInt );
    case FIELD::ENUM_A:
        return MakeProperty<ENUM_A, ITEM, true>( aReq, &ITEM::GetEnumA, &ITEM::SetEnumA );
    case FIELD::ENUM_B:
        return MakeProperty<ENUM_B, ITEM, true>( aReq, &ITEM::GetEnumB, &ITEM::SetEnumB );
    case FIELD::UINT:       return MakePlain<unsigned, ITEM>( aReq, &ITEM::GetUint, &ITEM::SetUint );
    case FIELD::LONG_LONG:  return MakePlain<long long, ITEM>( aReq, &ITEM::GetLongLong, &ITEM::SetLongLong );
    case FIELD::DOUBLE:     return MakePlain<double, ITEM>( aReq, &ITEM::GetDouble, &ITEM::SetDouble );
    case FIELD::BOOL:       return MakePlain<bool, ITEM>( aReq, &ITEM::GetBool, &ITEM::SetBool );
    case FIELD::STRING:     return MakePlain<wxString, ITEM>( aReq, &ITEM::GetString, &ITEM::SetString );
    case FIELD::ANGLE:      return MakePlain<EDA_ANGLE, ITEM>( aReq, &ITEM::GetAngle, &ITEM::SetAngle );
    case FIELD::COLOR:      return MakePlain<KIGFX::COLOR4D, ITEM>( aReq, &ITEM::GetColor, &ITEM::SetColor );
    case FIELD::OPT_INT:
        return MakePlain<std::optional<int>, ITEM>( aReq, &ITEM::GetOptInt, &ITEM::SetOptInt );
    case FIELD::OPT_DOUBLE:
        return MakePlain<std::optional<double>, ITEM>( aReq, &ITEM::GetOptDouble, &ITEM::SetOptDouble );
    case FIELD::A_INT:
        return MakePlain<int, PROPS_P001_BASE_A>( aReq, &PROPS_P001_BASE_A::GetAInt,
                                                  &PROPS_P001_BASE_A::SetAInt );
    case FIELD::B_STRING:
        return MakePlain<wxString, PROPS_P001_BASE_B>( aReq, &PROPS_P001_BASE_B::GetBString,
                                                       &PROPS_P001_BASE_B::SetBString );
    }

    throw std::runtime_error( "unknown field" );
}


void Prepopulate( const PROPERTY_REQ& aReq )
{
    for( const ENUM_INIT& init : aReq.enums )
    {
        for( const auto& [value, name] : init.map )
        {
            switch( init.which )
            {
            case WHICH::A:   ENUM_MAP<ENUM_A>::Instance().Map( FromValue<ENUM_A>( value ), name ); break;
            case WHICH::B:   ENUM_MAP<ENUM_B>::Instance().Map( FromValue<ENUM_B>( value ), name ); break;
            case WHICH::INT: ENUM_MAP<int>::Instance().Map( static_cast<int>( value ), name ); break;
            }
        }

        if( init.undefined )
        {
            switch( init.which )
            {
            case WHICH::A:   ENUM_MAP<ENUM_A>::Instance().Undefined( FromValue<ENUM_A>( *init.undefined ) ); break;
            case WHICH::B:   ENUM_MAP<ENUM_B>::Instance().Undefined( FromValue<ENUM_B>( *init.undefined ) ); break;
            case WHICH::INT: ENUM_MAP<int>::Instance().Undefined( static_cast<int>( *init.undefined ) ); break;
            }
        }
    }
}


JSON GetJSON( PROPERTY_BASE* aProperty, const void* aObject, TARGET aTarget )
{
    switch( aTarget )
    {
    case TARGET::INT:
        return JSON{ { "type", "int" }, { "value", ( aProperty->*Member( PB_GET_INT{} ) )( aObject ) } };
    case TARGET::UNSIGNED:
        return JSON{ { "type", "unsigned" },
                     { "value", ( aProperty->*Member( PB_GET_UNSIGNED{} ) )( aObject ) } };
    case TARGET::LONG_LONG:
        return JSON{ { "type", "long_long" },
                     { "value", ( aProperty->*Member( PB_GET_LONG_LONG{} ) )( aObject ) } };
    case TARGET::DOUBLE:
        return JSON{ { "type", "double" },
                     { "bits", DoubleBits( ( aProperty->*Member( PB_GET_DOUBLE{} ) )( aObject ) ) } };
    case TARGET::BOOL:
        return JSON{ { "type", "bool" }, { "value", ( aProperty->*Member( PB_GET_BOOL{} ) )( aObject ) } };
    case TARGET::STRING:
        return JSON{ { "type", "string" },
                     { "units", UnitsJSON( ( aProperty->*Member( PB_GET_STRING{} ) )( aObject ) ) } };
    case TARGET::ANGLE:
        return JSON{ { "type", "angle" },
                     { "bits", DoubleBits( ( aProperty->*Member( PB_GET_ANGLE{} ) )( aObject ).AsDegrees() ) } };
    case TARGET::COLOR:
        return JSON{ { "type", "color" },
                     { "color", ColorJSON( ( aProperty->*Member( PB_GET_COLOR{} ) )( aObject ) ) } };
    case TARGET::OPT_INT:
        return JSON{ { "type", "optional_int" },
                     { "value", OptionalInt( ( aProperty->*Member( PB_GET_OPT_INT{} ) )( aObject ) ) } };
    case TARGET::OPT_DOUBLE:
        return JSON{ { "type", "optional_double" },
                     { "bits", OptionalBits( ( aProperty->*Member( PB_GET_OPT_DOUBLE{} ) )( aObject ) ) } };
    case TARGET::ENUM_A:
        return JSON{ { "type", "enum_a" },
                     { "value", static_cast<int>( ( aProperty->*Member( PB_GET_ENUM_A{} ) )( aObject ) ) } };
    case TARGET::ENUM_B:
        return JSON{ { "type", "enum_b" },
                     { "value", static_cast<int>( ( aProperty->*Member( PB_GET_ENUM_B{} ) )( aObject ) ) } };
    case TARGET::UNSIGNED_LONG_LONG:
        break;
    }

    throw std::runtime_error( "get<T> of an unrequested type" );
}


JSON RunStep( PROPERTY_BASE* aProperty, ITEM& aItem, const STEP& s )
{
    // The object as the property bodies receive it: the address of the Owner.
    void*        object = &aItem;
    INSPECTABLE* inspectable = reinterpret_cast<INSPECTABLE*>( s.handle );
    const std::string& op = s.op;

    if( op == "name" )              return UnitsJSON( aProperty->Name() );
    if( op == "help" )              return UnitsJSON( aProperty->HelpString() );
    if( op == "set_help" )          { aProperty->SetHelpString( s.text ); return nullptr; }
    if( op == "available" )         return aProperty->Available( inspectable );
    if( op == "set_available" )     { aProperty->SetAvailableFunc( PredicateFunc( s.predicate ) ); return nullptr; }
    if( op == "writeable" )         return aProperty->Writeable( inspectable );
    if( op == "set_writeable" )     { aProperty->SetWriteableFunc( PredicateFunc( s.predicate ) ); return nullptr; }
    if( op == "indeterminate" )     return aProperty->IsIndeterminate( inspectable );
    if( op == "set_indeterminate" ) { aProperty->SetIndeterminateFunc( PredicateFunc( s.predicate ) ); return nullptr; }
    if( op == "choices" )           return ChoicesJSON( aProperty->Choices() );
    if( op == "has_choices" )       return aProperty->HasChoices();

    if( op == "set_choices" )
    {
        wxPGChoices choices;

        for( const CHOICE& c : s.choices )
            choices.Add( c.label, c.value );

        aProperty->SetChoices( choices );
        return nullptr;
    }

    if( op == "translate_choices" ) { aProperty->TranslateChoices(); return nullptr; }
    if( op == "get_choices" )       return ChoicesJSON( aProperty->GetChoices( inspectable ) );
    if( op == "set_choices_func" )  { aProperty->SetChoicesFunc( ChoicesFunc( s.name ) ); return nullptr; }
    if( op == "ignore_value" )      return aProperty->IgnoreValue();

    if( op == "hashes" )
    {
        return JSON{ { "owner", Hex16( aProperty->OwnerHash() ) },
                     { "base", Hex16( aProperty->BaseHash() ) },
                     { "type", Hex16( aProperty->TypeHash() ) } };
    }

    if( op == "display" )     return static_cast<int>( aProperty->Display() );
    if( op == "set_display" ) { aProperty->SetDisplay( static_cast<PROPERTY_DISPLAY>( s.number ) ); return nullptr; }
    if( op == "coord" )       return static_cast<int>( aProperty->CoordType() );

    if( op == "set_coord" )
    {
        aProperty->SetCoordType( static_cast<ORIGIN_TRANSFORMS::COORD_TYPES_T>( s.number ) );
        return nullptr;
    }

    if( op == "flags" )
    {
        return JSON{ { "properties_manager", aProperty->IsHiddenFromPropertiesManager() },
                     { "rules_editor", aProperty->IsHiddenFromRulesEditor() },
                     { "library_editors", aProperty->IsHiddenFromLibraryEditors() },
                     { "design_editors", aProperty->IsHiddenFromDesignEditors() },
                     { "copyable", aProperty->IsCopyable() } };
    }

    if( op == "set_flag" )
    {
        // Without a value, the default argument (true).
        if( s.name == "properties_manager" )
            s.hasFlagValue ? aProperty->SetIsHiddenFromPropertiesManager( s.flagValue )
                           : aProperty->SetIsHiddenFromPropertiesManager();
        else if( s.name == "rules_editor" )
            s.hasFlagValue ? aProperty->SetIsHiddenFromRulesEditor( s.flagValue )
                           : aProperty->SetIsHiddenFromRulesEditor();
        else if( s.name == "library_editors" )
            s.hasFlagValue ? aProperty->SetIsHiddenFromLibraryEditors( s.flagValue )
                           : aProperty->SetIsHiddenFromLibraryEditors();
        else if( s.name == "design_editors" )
            s.hasFlagValue ? aProperty->SetIsHiddenFromDesignEditors( s.flagValue )
                           : aProperty->SetIsHiddenFromDesignEditors();
        else
            s.hasFlagValue ? aProperty->SetIsCopyable( s.flagValue ) : aProperty->SetIsCopyable();

        return nullptr;
    }

    if( op == "group" )         return UnitsJSON( aProperty->Group() );
    if( op == "set_group" )     { aProperty->SetGroup( s.text ); return nullptr; }
    if( op == "set_validator" ) { aProperty->SetValidator( ValidatorFunc( s.validator ) ); return nullptr; }

    if( op == "validate" )
    {
        VALIDATOR_RESULT result = aProperty->Validate( wxAny( s.any ), reinterpret_cast<EDA_ITEM*>( s.handle ) );
        return result ? DescribeError( result->get() ) : JSON( nullptr );
    }

    if( op == "set" )
    {
        const SET_REQ& v = s.set;

        if( v.type == "int" )
            ( aProperty->*Member( PB_SET_INT{} ) )( object, v.intValue );
        else if( v.type == "double" )
            ( aProperty->*Member( PB_SET_DOUBLE{} ) )( object, v.doubleValue );
        else if( v.type == "bool" )
            ( aProperty->*Member( PB_SET_BOOL{} ) )( object, v.boolValue );
        else if( v.type == "string" )
            ( aProperty->*Member( PB_SET_STRING{} ) )( object, v.text );
        else
            ( aProperty->*Member( PB_SET_VARIANT{} ) )( object, MakeVariant( v.variant ) );

        return nullptr;
    }

    if( op == "get" )    return GetJSON( aProperty, object, s.target );
    if( op == "getter" ) return DescribeAny( ( aProperty->*Member( PB_GETTER{} ) )( object ) );

    if( op == "setter" )
    {
        wxAny value = s.any;
        ( aProperty->*Member( PB_SETTER{} ) )( object, value );
        return nullptr;
    }

    return ObjectJSON( aItem );
}


JSON RunProperty( const JSON& aInput )
{
    const PROPERTY_REQ req = PropertyReq( aInput );

    if( PropertyUndefined( req ) )
        Fail( UNDEFINED );

    ITEM item;

    for( const auto& [field, value] : req.object )
        SetField( item, field, value );

    Prepopulate( req );

    JSON            calls = JSON::array();
    ASSERTION_SCOPE scope( calls );

    std::unique_ptr<PROPERTY_BASE> property( Build( req ) );
    JSON                           construct = ASSERTION_SCOPE::Take();
    JSON                           results = JSON::array();

    for( const STEP& step : req.steps )
    {
        JSON result;

        try
        {
            result = JSON{ { "ok", RunStep( property.get(), item, step ) } };
        }
        catch( const std::invalid_argument& e )
        {
            result = JSON{ { "throw", "invalid_argument" }, { "what", e.what() } };
        }
        catch( const std::bad_function_call& )
        {
            result = JSON{ { "throw", "bad_function_call" } };
        }

        results.push_back( JSON{ { "result", result }, { "assertions", ASSERTION_SCOPE::Take() } } );
    }

    return JSON{ { "construct", construct }, { "results", results }, { "object", ObjectJSON( item ) } };
}

// ---------------------------------------------------------------------------------------------
// variant_data.

/// The variant data's reference: wxVariantData is reference counted.
struct DATA_REF
{
    wxVariantData* data;

    ~DATA_REF()
    {
        if( data )
            data->DecRef();
    }
};


JSON RunVariantData( const JSON& aInput )
{
    Keys( aInput, { "op", "class", "ctor", "fixture", "steps" } );
    const std::string cls = Text( aInput, "class" );
    const bool        fixture = Bool( Get( aInput, "fixture" ) );
    const JSON&       ctor = Object( Get( aInput, "ctor" ) );
    const std::string kind = Text( ctor, "kind" );

    struct VSTEP
    {
        std::string    op;
        KIGFX::COLOR4D color;
        double         degrees = 0.0;
    };

    std::vector<VSTEP> program;
    KIGFX::COLOR4D     ctorColor;
    wxString           ctorText;
    double             ctorDegrees = 0.0;

    if( cls == "color4d" )
    {
        if( kind == "default" )
            Keys( ctor, { "kind" } );
        else if( kind == "color" )
        {
            Keys( ctor, { "kind", "color" } );
            ctorColor = Color( Get( ctor, "color" ) );
        }
        else if( kind == "string" )
        {
            Keys( ctor, { "kind", "units" } );
            ctorText = Units( Get( ctor, "units" ) );
        }
        else
            Fail( "unknown constructor" );
    }
    else if( cls == "eda_angle" )
    {
        if( kind == "default" )
            Keys( ctor, { "kind" } );
        else if( kind == "angle" || kind == "degrees" )
        {
            Keys( ctor, { "kind", "bits" } );
            ctorDegrees = Bits( Get( ctor, "bits" ) );
        }
        else
            Fail( "unknown constructor" );
    }
    else
    {
        Fail( "unknown class" );
    }

    for( const JSON& step : Steps( Get( aInput, "steps" ) ) )
    {
        VSTEP s;
        s.op = Do( step );

        if( s.op == "get_type" || s.op == "value" )
        {
            Keys( step, { "do" } );
        }
        else if( s.op == "set" )
        {
            Keys( step, { "do", "value" } );

            if( cls == "color4d" )
                s.color = Color( Get( step, "value" ) );
            else
                s.degrees = Bits( Get( step, "value" ) );
        }
        else
        {
            Fail( "unknown step" );
        }

        program.push_back( s );
    }

    if( fixture && ( kind == "string" || kind == "degrees" ) )
        Fail( "no fixture for this constructor" );

    JSON results = JSON::array();

    if( cls == "color4d" )
    {
        COLOR4D_VARIANT_DATA* data = kind == "default" ? new COLOR4D_VARIANT_DATA()
                                     : kind == "color" ? new COLOR4D_VARIANT_DATA( ctorColor )
                                                       : new COLOR4D_VARIANT_DATA( ctorText );
        DATA_REF ref{ data };
        JSON     state = ColorJSON( data->Color() );

        for( const VSTEP& s : program )
        {
            if( s.op == "get_type" )
                results.push_back( UnitsJSON( data->GetType() ) );
            else if( s.op == "value" )
                results.push_back( ColorJSON( data->Color() ) );
            else
            {
                data->SetColor( s.color );
                results.push_back( nullptr );
            }
        }

        return JSON{ { "state", state }, { "results", results } };
    }

    EDA_ANGLE_VARIANT_DATA* data =
            kind == "default" ? new EDA_ANGLE_VARIANT_DATA()
            : kind == "angle" ? new EDA_ANGLE_VARIANT_DATA( EDA_ANGLE( ctorDegrees, DEGREES_T ) )
                              : new EDA_ANGLE_VARIANT_DATA( ctorDegrees );
    DATA_REF ref{ data };
    JSON     state = DoubleBits( data->Angle().AsDegrees() );

    for( const VSTEP& s : program )
    {
        if( s.op == "get_type" )
            results.push_back( UnitsJSON( data->GetType() ) );
        else if( s.op == "value" )
            results.push_back( DoubleBits( data->Angle().AsDegrees() ) );
        else
        {
            data->SetAngle( EDA_ANGLE( s.degrees, DEGREES_T ) );
            results.push_back( nullptr );
        }
    }

    return JSON{ { "state", state }, { "results", results } };
}

// ---------------------------------------------------------------------------------------------
// type_cast.

template <typename BASE>
JSON CastJSON( bool aConst, bool aNull )
{
    ITEM                    item;
    TYPE_CAST<BASE, ITEM>   cast;
    BASE*                   base = &item;
    const TYPE_CAST_BASE&   erased = cast;
    const char*             in = aNull ? nullptr : reinterpret_cast<const char*>( base );
    const char*             out = nullptr;

    if( aConst )
        out = static_cast<const char*>( erased( static_cast<const void*>( in ) ) );
    else
        out = static_cast<const char*>( erased( static_cast<void*>( const_cast<char*>( in ) ) ) );

    return JSON{ { "null", out == nullptr },
                 { "delta", in && out ? JSON( static_cast<int64_t>( out - in ) ) : JSON( nullptr ) },
                 { "base_hash", Hex16( erased.BaseHash() ) },
                 { "derived_hash", Hex16( erased.DerivedHash() ) } };
}


JSON RunTypeCast( const JSON& aInput )
{
    Keys( aInput, { "op", "base", "const", "null" } );
    const bool        constant = Bool( Get( aInput, "const" ) );
    const bool        null = Bool( Get( aInput, "null" ) );
    const std::string base = Text( aInput, "base" );

    if( base == "item" )   return CastJSON<ITEM>( constant, null );
    if( base == "base_a" ) return CastJSON<PROPS_P001_BASE_A>( constant, null );
    if( base == "base_b" ) return CastJSON<PROPS_P001_BASE_B>( constant, null );

    Fail( "unknown class" );
}


JSON run( const JSON& aInput )
{
    const JSON& input = Object( aInput );

    if( !input.contains( "op" ) || !input.at( "op" ).is_string() )
        Fail( "expected op string" );

    const std::string op = input.at( "op" ).get<std::string>();

    // Each request starts from the ENUM_MAP statics' constructed state.
    ResetEnumMaps();

    if( op == "type_name" )    return RunTypeName( input );
    if( op == "choices" )      return RunChoices( input );
    if( op == "any_convert" )  return RunAnyConvert( input );
    if( op == "enum_map" )     return RunEnumMap( input );
    if( op == "property" )     return RunProperty( input );
    if( op == "variant_data" ) return RunVariantData( input );
    if( op == "type_cast" )    return RunTypeCast( input );

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterPropertiesP001( REGISTRY& aRegistry )
{
    aRegistry.Add( PROPERTIES_UNIT, "include/properties/property.h", run );
}
} // namespace oracle
