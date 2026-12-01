// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.settings.application.ui.p001: the enums, constants, macros,
// struct layouts, default member initializers, default arguments and inline bodies of the pinned
// include/settings/app_settings.h, color_settings.h, common_settings.h, cvpcb_settings.h,
// environment.h, json_settings.h, json_settings_internals.h, kicad_settings.h and
// nested_settings.h.
//
// The settings classes keep their constructors, destructors, vtable key functions, file I/O and
// parameter registration in common/settings/*.cpp, whose closures (SETTINGS_MANAGER, wxConfig,
// paths, the whole parameter system) the oracle does not link. This translation unit therefore
// compiles the unchanged pinned headers with the classes that have out-of-line members renamed
// (ORACLE_SETTINGS_P001_*: JSON_SETTINGS, JSON_SETTINGS_INTERNALS, NESTED_SETTINGS,
// APP_SETTINGS_BASE, COLOR_SETTINGS, COLOR_MAP_PARAM, COMMON_SETTINGS, CVPCB_SETTINGS,
// KICAD_SETTINGS, and the classes of other headers in their hierarchy, PARAM_BASE,
// PCB_VIEWERS_SETTINGS_BASE and PCB_DISPLAY_OPTIONS), so no definition here is a genuine KiCad
// symbol, and defines the renamed classes' out-of-line members as stand-ins:
//
// - the constructors leave the members to the fixture (they stand in for the deferred
//   constructors; the six-argument JSON_SETTINGS constructor records its arguments, which the
//   "json_settings_construct" operation reports as the deferral its delegating constructor
//   reaches);
// - the destructors record that they ran (a "destroy" call reports the first one reached as its
//   deferral: the genuine inline destructor bodies of the derived classes ran up to it);
// - pcbnew/pcbnew_settings.h and include/pcb_display_options.h, which cvpcb_settings.h includes
//   but whose closures need glm and common/io/idf, are stand-ins (the base class
//   PCB_VIEWERS_SETTINGS_BASE, whose destructor records as the others do, and an empty
//   PCB_DISPLAY_OPTIONS member type);
// - JSON_SETTINGS_INTERNALS::PointerFromString and the JSON_SETTINGS::Get<COLOR4D> and
//   Set<COLOR4D> instantiations are deferral boundaries: the header body that called one ran,
//   and the stand-in reports the member and its arguments and the program ends there
//   ("deferred" in the reply; Rust returns its typed Unported deferral for the same member);
// - every other stand-in (the vtable entries no request calls) fails closed with
//   "unreachable: <member>".
//
// Each request's fixture is a subclass whose members are set from the request (private members
// through explicit-instantiation member pointers, which ignore access); a fixture compares
// state, not a constructor. Every header inline body called is the pinned text. ENV_VAR_ITEM and
// the plain structs have no out-of-line members and are genuine. PARAM_BASE's inline constructor
// (include/settings/parameters.h) is the minimum co-port COLOR_MAP_PARAM's constructor needs.
//
// nlohmann::json is the vendored library: JSON_SETTINGS_INTERNALS::operator[]( json_pointer )
// and CloneFrom run genuinely on request documents of null, booleans, integers, strings, arrays
// and objects (no floating-point numbers; depth 8, 64 values, strings of 64 bytes). A pointer
// token of three or more decimal digits is refused before running ("limit: array index token"):
// the library would grow an array to that index. Undefined requests are refused with
// "undefined: <reason>" before running: CsInternals() with a null m_csInternals, and
// COLOR_MAP_PARAM::SetDefault or Store dereferencing a null m_map or calling Set through a null
// JSON_SETTINGS*. rust/kicad-include-settings-shim mirrors this file's validation order and
// messages.

#define JSON_SETTINGS ORACLE_SETTINGS_P001_JSON_SETTINGS
#define JSON_SETTINGS_INTERNALS ORACLE_SETTINGS_P001_JSON_SETTINGS_INTERNALS
#define NESTED_SETTINGS ORACLE_SETTINGS_P001_NESTED_SETTINGS
#define APP_SETTINGS_BASE ORACLE_SETTINGS_P001_APP_SETTINGS_BASE
#define COLOR_SETTINGS ORACLE_SETTINGS_P001_COLOR_SETTINGS
#define COLOR_MAP_PARAM ORACLE_SETTINGS_P001_COLOR_MAP_PARAM
#define COMMON_SETTINGS ORACLE_SETTINGS_P001_COMMON_SETTINGS
#define CVPCB_SETTINGS ORACLE_SETTINGS_P001_CVPCB_SETTINGS
#define KICAD_SETTINGS ORACLE_SETTINGS_P001_KICAD_SETTINGS
#define PARAM_BASE ORACLE_SETTINGS_P001_PARAM_BASE
#define PCB_VIEWERS_SETTINGS_BASE ORACLE_SETTINGS_P001_PCB_VIEWERS_SETTINGS_BASE
#define PCB_DISPLAY_OPTIONS ORACLE_SETTINGS_P001_PCB_DISPLAY_OPTIONS

#include "registry.h"

#include <settings/app_settings.h>
#include <settings/color_settings.h>
#include <settings/common_settings.h>
#include <settings/common_settings_internals.h>

// cvpcb_settings.h includes pcb_display_options.h (unit include.application.pure.p005), whose
// project/board_project_settings.h needs glm and common/io/idf, which the oracle build does not
// provide. CVPCB_SETTINGS only holds a PCB_DISPLAY_OPTIONS member that no body of this unit
// reads, so the header's guard is defined and the (renamed) class is an empty stand-in. Its
// other foreign include, pcbnew_settings.h, is the stand-in of shims/include_settings_p001_include.
#define PCB_DISPLAY_OPTIONS_H_
class PCB_DISPLAY_OPTIONS
{
};

#include <settings/cvpcb_settings.h>
#include <settings/environment.h>
#include <settings/json_settings.h>
#include <settings/json_settings_internals.h>
#include <settings/kicad_settings.h>
#include <settings/nested_settings.h>

#include <algorithm>
#include <bit>
#include <climits>
#include <cstdint>
#include <initializer_list>
#include <memory>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#if !wxUSE_UNICODE_WCHAR
#error "texts are modelled on the wchar_t wxString build"
#endif

static_assert( sizeof( wchar_t ) == 4 && WCHAR_MIN < 0, "texts are signed 32-bit wchar_t units" );
static_assert( sizeof( unsigned int ) == 4 && sizeof( unsigned long long ) == 8 );

using oracle::JSON;

namespace
{
const char* const SETTINGS_UNIT = "include.settings.application.ui.p001";

constexpr size_t MAX_UNITS = 4096;
constexpr size_t MAX_CALLS = 16;
constexpr size_t MAX_BYTES = 256;
constexpr size_t MAX_ENTRIES = 16;
constexpr int    HANDLES = 4;
constexpr int    MAX_JSON_DEPTH = 8;
constexpr size_t MAX_JSON_VALUES = 64;
constexpr size_t MAX_JSON_TEXT = 64;
constexpr size_t MAX_POINTER_TOKENS = 16;

[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}

[[noreturn]] void Unreachable( const char* aMember )
{
    throw std::logic_error( std::string( "unreachable: " ) + aMember );
}

/// A deferral boundary was reached: the header body that called the member is genuine, the
/// member's own body is not linked.
struct DEFERRED
{
    std::string callee;
    JSON        args;
};

[[noreturn]] void Deferred( const char* aCallee, JSON aArgs )
{
    throw DEFERRED{ aCallee, std::move( aArgs ) };
}

/// The stand-in destructors reached during the current request, in order.
std::vector<std::string> g_destroyed;

/// The stand-in constructors' arguments, recorded during the current request.
std::vector<JSON> g_constructed;

/// Distinct addresses standing for SETTINGS_MANAGER, PROJECT and JSON_SETTINGS objects; only
/// stored and compared.
unsigned char g_handles[HANDLES];

void Keys( const JSON& aInput, std::initializer_list<const char*> aFields )
{
    if( !aInput.is_object() )
        Fail( "expected object" );
    if( aInput.size() != aFields.size() )
        Fail( "unexpected or missing field" );
    for( const char* field : aFields )
        if( !aInput.contains( field ) )
            Fail( "unexpected or missing field" );
}

int64_t ReadInteger( const JSON& aValue, int64_t aMin, int64_t aMax, const std::string& aName )
{
    const std::string message = "expected integer: " + aName;

    if( !aValue.is_number_integer() )
        Fail( message );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();
        if( aMax < 0 || number > static_cast<uint64_t>( aMax ) )
            Fail( message );
        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();
    if( number < aMin || number > aMax )
        Fail( message );
    return number;
}

int ReadInt( const JSON& aValue, const std::string& aName )
{
    return static_cast<int>( ReadInteger( aValue, INT32_MIN, INT32_MAX, aName ) );
}

bool ReadBool( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_boolean() )
        Fail( "expected bool: " + aName );
    return aValue.get<bool>();
}

std::string ReadString( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_string() || aValue.get_ref<const std::string&>().size() > MAX_BYTES )
        Fail( "expected string: " + aName );
    return aValue.get<std::string>();
}

wxString ReadUnits( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_array() || aValue.size() > MAX_UNITS )
        Fail( "expected units: " + aName );

    std::wstring units;

    for( const JSON& unit : aValue )
        units.push_back( static_cast<wchar_t>( ReadInteger( unit, INT32_MIN, INT32_MAX, aName ) ) );

    return wxString( units.data(), units.size() );
}

JSON UnitsOf( const wxString& aText )
{
    JSON           out = JSON::array();
    const wchar_t* data = aText.wc_str();

    for( size_t i = 0; i < aText.length(); ++i )
        out.push_back( static_cast<int32_t>( data[i] ) );

    return out;
}

JSON Bits( double aValue )
{
    static const char digits[] = "0123456789abcdef";
    uint64_t          bits = std::bit_cast<uint64_t>( aValue );
    std::string       out( 16, '0' );

    for( int i = 15; i >= 0; --i, bits >>= 4 )
        out[i] = digits[bits & 15];

    return out;
}

double ReadBits( const JSON& aValue, const std::string& aName )
{
    const std::string message = "expected bits: " + aName;

    if( !aValue.is_string() )
        Fail( message );

    const std::string& text = aValue.get_ref<const std::string&>();
    uint64_t           bits = 0;

    if( text.size() != 16 )
        Fail( message );

    for( char c : text )
    {
        if( c >= '0' && c <= '9' )
            bits = bits * 16 + static_cast<uint64_t>( c - '0' );
        else if( c >= 'a' && c <= 'f' )
            bits = bits * 16 + static_cast<uint64_t>( c - 'a' + 10 );
        else
            Fail( message );
    }

    return std::bit_cast<double>( bits );
}

/// A colour: the bits of r, g, b and a assigned to a default-constructed COLOR4D, and m_text.
COLOR4D ReadColor( const JSON& aValue, const std::string& aName )
{
    if( !aValue.is_object() )
        Fail( "expected color: " + aName );

    Keys( aValue, { "r", "g", "b", "a", "text" } );
    COLOR4D color;
    color.r = ReadBits( aValue.at( "r" ), aName );
    color.g = ReadBits( aValue.at( "g" ), aName );
    color.b = ReadBits( aValue.at( "b" ), aName );
    color.a = ReadBits( aValue.at( "a" ), aName );

    if( !aValue.at( "text" ).is_null() )
        color.m_text = std::make_shared<wxString>( ReadUnits( aValue.at( "text" ), aName ) );

    return color;
}

JSON ColorJSON( const COLOR4D& aColor )
{
    return JSON{ { "r", Bits( aColor.r ) },
                 { "g", Bits( aColor.g ) },
                 { "b", Bits( aColor.b ) },
                 { "a", Bits( aColor.a ) },
                 { "text", aColor.m_text ? UnitsOf( *aColor.m_text ) : JSON() } };
}

template <typename T>
T* ReadHandle( const JSON& aValue, const std::string& aName )
{
    if( aValue.is_null() )
        return nullptr;

    const int64_t handle = ReadInteger( aValue, 0, HANDLES - 1, aName );
    return reinterpret_cast<T*>( &g_handles[handle] );
}

JSON HandleJSON( const void* aPointer )
{
    if( !aPointer )
        return JSON();

    for( int handle = 0; handle < HANDLES; ++handle )
        if( aPointer == &g_handles[handle] )
            return handle;

    Unreachable( "a pointer outside the handle pool" );
}

/// The arguments of a call: an array of at most aMax (and at least aMin) values.
const JSON& ReadArgs( const JSON& aCall, size_t aMin, size_t aMax )
{
    const JSON& args = aCall.at( "args" );

    if( !args.is_array() || args.size() < aMin || args.size() > aMax )
        Fail( "expected args: " + aCall.at( "call" ).get<std::string>() );

    return args;
}

/// The calls of a request, each {"call": name, "args": [...]}; "destroy" may only be last.
std::vector<JSON> ReadCalls( const JSON& aValue )
{
    if( !aValue.is_array() || aValue.size() > MAX_CALLS )
        Fail( "expected 0 to 16 calls" );

    std::vector<JSON> calls;

    for( const JSON& call : aValue )
    {
        Keys( call, { "call", "args" } );
        if( !call.at( "call" ).is_string() )
            Fail( "expected string: call" );
        if( !call.at( "args" ).is_array() )
            Fail( "expected args: " + call.at( "call" ).get<std::string>() );
        if( !calls.empty() && calls.back().at( "call" ) == "destroy" )
            Fail( "destroy must be the last call" );
        calls.push_back( call );
    }

    return calls;
}

/// A bounded request document: no floating-point numbers, depth, value count and text bounds.
void CheckJson( const JSON& aValue, int aDepth, size_t& aCount )
{
    const char* message = "expected json";

    if( aDepth > MAX_JSON_DEPTH || ++aCount > MAX_JSON_VALUES )
        Fail( message );

    if( aValue.is_number_float() || aValue.is_binary() || aValue.is_discarded() )
        Fail( message );

    if( aValue.is_string() && aValue.get_ref<const std::string&>().size() > MAX_JSON_TEXT )
        Fail( message );

    if( aValue.is_array() )
    {
        for( const JSON& item : aValue )
            CheckJson( item, aDepth + 1, aCount );
    }
    else if( aValue.is_object() )
    {
        for( auto it = aValue.begin(); it != aValue.end(); ++it )
        {
            if( it.key().size() > MAX_JSON_TEXT )
                Fail( message );
            CheckJson( it.value(), aDepth + 1, aCount );
        }
    }
}

JSON ReadJson( const JSON& aValue )
{
    size_t count = 0;
    CheckJson( aValue, 0, count );
    return aValue;
}

/// A JSON pointer string the library accepts (empty, or starting with '/' with every '~'
/// followed by '0' or '1'), with at most 16 tokens and no token of three or more digits.
nlohmann::json::json_pointer ReadPointer( const JSON& aValue )
{
    const std::string text = ReadString( aValue, "pointer" );

    if( !text.empty() && text[0] != '/' )
        Fail( "expected pointer: pointer" );

    for( size_t i = 0; i < text.size(); ++i )
        if( text[i] == '~' && ( i + 1 == text.size() || ( text[i + 1] != '0' && text[i + 1] != '1' ) ) )
            Fail( "expected pointer: pointer" );

    size_t tokens = 0;
    size_t start = 1;

    while( !text.empty() && start <= text.size() )
    {
        size_t       slash = text.find( '/', start );
        size_t       end = slash == std::string::npos ? text.size() : slash;
        const size_t length = end - start;
        bool         digits = length >= 3;

        for( size_t i = start; i < end && digits; ++i )
            digits = text[i] >= '0' && text[i] <= '9';

        if( ++tokens > MAX_POINTER_TOKENS )
            Fail( "expected pointer: pointer" );

        if( digits )
            Fail( "limit: array index token" );

        if( slash == std::string::npos )
            break;

        start = slash + 1;
    }

    return nlohmann::json::json_pointer( text );
}

JSON ExceptionJSON( const nlohmann::json::exception& aError )
{
    return JSON{ { "id", aError.id }, { "what", aError.what() } };
}

// ---------------------------------------------------------------------------------------------
// Private member access through explicit instantiation (which ignores access checking).

template <typename TAG, typename TAG::TYPE MEMBER>
struct ACCESS
{
    friend typename TAG::TYPE Member( TAG ) { return MEMBER; }
};

using COLOR_MAP = std::unordered_map<int, COLOR4D>;

#define ORACLE_SETTINGS_P001_ACCESS( TAG, CLASS, MEMBER_TYPE, NAME )                                   struct TAG                                                                                         {                                                                                                      using TYPE = MEMBER_TYPE CLASS::*;                                                                 friend TYPE Member( TAG );                                                                     };                                                                                                 template struct ACCESS<TAG, &CLASS::NAME>

ORACLE_SETTINGS_P001_ACCESS( ENV_KEY, ENV_VAR_ITEM, wxString, m_key );
ORACLE_SETTINGS_P001_ACCESS( ENV_VALUE, ENV_VAR_ITEM, wxString, m_value );
ORACLE_SETTINGS_P001_ACCESS( ENV_DEFAULT, ENV_VAR_ITEM, wxString, m_defaultValue );
ORACLE_SETTINGS_P001_ACCESS( ENV_SETTINGS, ENV_VAR_ITEM, wxString, m_settingsValue );
ORACLE_SETTINGS_P001_ACCESS( ENV_BUILTIN, ENV_VAR_ITEM, bool, m_isBuiltin );
ORACLE_SETTINGS_P001_ACCESS( ENV_EXTERNAL, ENV_VAR_ITEM, bool, m_isDefinedExternally );
ORACLE_SETTINGS_P001_ACCESS( ENV_IN_SETTINGS, ENV_VAR_ITEM, bool, m_isDefinedInSettings );
ORACLE_SETTINGS_P001_ACCESS( INTERNALS_ORIGINAL, JSON_SETTINGS_INTERNALS, nlohmann::json,
                             m_original );
ORACLE_SETTINGS_P001_ACCESS( COLOR_NAME, COLOR_SETTINGS, wxString, m_displayName );
ORACLE_SETTINGS_P001_ACCESS( COLOR_OVERRIDE, COLOR_SETTINGS, bool, m_overrideSchItemColors );
ORACLE_SETTINGS_P001_ACCESS( PARAM_KEY, COLOR_MAP_PARAM, int, m_key );
ORACLE_SETTINGS_P001_ACCESS( PARAM_DEFAULT, COLOR_MAP_PARAM, COLOR4D, m_default );
ORACLE_SETTINGS_P001_ACCESS( PARAM_MAP, COLOR_MAP_PARAM, COLOR_MAP*, m_map );
} // namespace

// ---------------------------------------------------------------------------------------------
// Stand-ins for the renamed classes' out-of-line members.

JSON_SETTINGS::JSON_SETTINGS( const wxString& aFilename, SETTINGS_LOC aLocation, int aSchemaVersion,
                              bool aCreateIfMissing, bool aCreateIfDefault, bool aWriteFile )
{
    g_constructed.push_back( JSON{
            { "callee", "JSON_SETTINGS::JSON_SETTINGS(const wxString&, SETTINGS_LOC, int, bool, "
                        "bool, bool)" },
            { "args", JSON::array( { UnitsOf( aFilename ), static_cast<int>( aLocation ),
                                     aSchemaVersion, aCreateIfMissing, aCreateIfDefault,
                                     aWriteFile } ) } } );
}

JSON_SETTINGS::~JSON_SETTINGS()
{
    g_destroyed.push_back( "JSON_SETTINGS::~JSON_SETTINGS" );
}

void JSON_SETTINGS::Load()
{
    Unreachable( "JSON_SETTINGS::Load" );
}

bool JSON_SETTINGS::Store()
{
    Unreachable( "JSON_SETTINGS::Store" );
}

bool JSON_SETTINGS::LoadFromFile( const wxString& )
{
    Unreachable( "JSON_SETTINGS::LoadFromFile" );
}

bool JSON_SETTINGS::SaveToFile( const wxString&, bool )
{
    Unreachable( "JSON_SETTINGS::SaveToFile" );
}

std::map<std::string, nlohmann::json> JSON_SETTINGS::GetFileHistories()
{
    Unreachable( "JSON_SETTINGS::GetFileHistories" );
}

bool JSON_SETTINGS::MigrateFromLegacy( wxConfigBase* )
{
    Unreachable( "JSON_SETTINGS::MigrateFromLegacy" );
}

template <typename ValueType>
std::optional<ValueType> JSON_SETTINGS::Get( const std::string& aPath ) const
{
    Deferred( "JSON_SETTINGS::Get", JSON::array( { aPath } ) );
}

template std::optional<KIGFX::COLOR4D> JSON_SETTINGS::Get<KIGFX::COLOR4D>( const std::string& ) const;

template <typename ValueType>
void JSON_SETTINGS::Set( const std::string& aPath, ValueType aVal )
{
    Deferred( "JSON_SETTINGS::Set", JSON::array( { aPath, ColorJSON( aVal ) } ) );
}

nlohmann::json::json_pointer JSON_SETTINGS_INTERNALS::PointerFromString( std::string aPath )
{
    Deferred( "JSON_SETTINGS_INTERNALS::PointerFromString", JSON::array( { aPath } ) );
}

NESTED_SETTINGS::NESTED_SETTINGS( const std::string&, int aSchemaVersion, JSON_SETTINGS* aParent,
                                  const std::string& aPath, bool ) :
        JSON_SETTINGS( wxString(), SETTINGS_LOC::NESTED, aSchemaVersion, false, false, false ),
        m_parent( aParent ),
        m_path( aPath )
{
}

NESTED_SETTINGS::~NESTED_SETTINGS()
{
    g_destroyed.push_back( "NESTED_SETTINGS::~NESTED_SETTINGS" );
}

bool NESTED_SETTINGS::LoadFromFile( const wxString& )
{
    Unreachable( "NESTED_SETTINGS::LoadFromFile" );
}

bool NESTED_SETTINGS::SaveToFile( const wxString&, bool )
{
    Unreachable( "NESTED_SETTINGS::SaveToFile" );
}

APP_SETTINGS_BASE::APP_SETTINGS_BASE( const std::string&, int aSchemaVersion ) :
        JSON_SETTINGS( wxString(), SETTINGS_LOC::USER, aSchemaVersion, false, false, false )
{
}

bool APP_SETTINGS_BASE::MigrateFromLegacy( wxConfigBase* )
{
    Unreachable( "APP_SETTINGS_BASE::MigrateFromLegacy" );
}

COLOR_SETTINGS::COLOR_SETTINGS( const wxString& aFilename, bool ) :
        JSON_SETTINGS( aFilename, SETTINGS_LOC::COLORS, 0, false, false, false )
{
}

bool COLOR_SETTINGS::MigrateFromLegacy( wxConfigBase* )
{
    Unreachable( "COLOR_SETTINGS::MigrateFromLegacy" );
}

COMMON_SETTINGS::COMMON_SETTINGS() :
        JSON_SETTINGS( wxString(), SETTINGS_LOC::USER, 0, false, false, false )
{
}

COMMON_SETTINGS::~COMMON_SETTINGS()
{
    g_destroyed.push_back( "COMMON_SETTINGS::~COMMON_SETTINGS" );
}

bool COMMON_SETTINGS::MigrateFromLegacy( wxConfigBase* )
{
    Unreachable( "COMMON_SETTINGS::MigrateFromLegacy" );
}

CVPCB_SETTINGS::CVPCB_SETTINGS() :
        PCB_VIEWERS_SETTINGS_BASE( "cvpcb", 0 )
{
}

bool CVPCB_SETTINGS::MigrateFromLegacy( wxConfigBase* )
{
    Unreachable( "CVPCB_SETTINGS::MigrateFromLegacy" );
}

KICAD_SETTINGS::KICAD_SETTINGS() :
        APP_SETTINGS_BASE( "kicad", 0 )
{
}

bool KICAD_SETTINGS::MigrateFromLegacy( wxConfigBase* )
{
    Unreachable( "KICAD_SETTINGS::MigrateFromLegacy" );
}

void OracleSettingsP001Destroyed( const char* aDestructor )
{
    g_destroyed.push_back( aDestructor );
}

namespace
{
// ---------------------------------------------------------------------------------------------
// Fixtures.

/// A JSON_SETTINGS whose members are the request's.
struct FIXTURE_JSON : JSON_SETTINGS
{
    FIXTURE_JSON() :
            JSON_SETTINGS( wxString(), SETTINGS_LOC::NONE, 0, false, false, false )
    {
    }

    using JSON_SETTINGS::getFileExt;
    using JSON_SETTINGS::getLegacyFileExt;

    void Apply( const JSON& aSettings )
    {
        Keys( aSettings, { "filename", "legacy_filename", "location", "create_if_missing",
                           "create_if_default", "write_file", "modified", "file_synced",
                           "last_save_failed", "delete_legacy_after_migration",
                           "write_implicitly", "reset_params_if_missing", "schema_version",
                           "is_future_format", "manager" } );
        m_filename = ReadUnits( aSettings.at( "filename" ), "filename" );
        m_legacy_filename = ReadUnits( aSettings.at( "legacy_filename" ), "legacy_filename" );
        m_location = static_cast<SETTINGS_LOC>( ReadInt( aSettings.at( "location" ), "location" ) );
        m_createIfMissing = ReadBool( aSettings.at( "create_if_missing" ), "create_if_missing" );
        m_createIfDefault = ReadBool( aSettings.at( "create_if_default" ), "create_if_default" );
        m_writeFile = ReadBool( aSettings.at( "write_file" ), "write_file" );
        m_modified = ReadBool( aSettings.at( "modified" ), "modified" );
        m_fileSynced = ReadBool( aSettings.at( "file_synced" ), "file_synced" );
        m_lastSaveFailed = ReadBool( aSettings.at( "last_save_failed" ), "last_save_failed" );
        m_deleteLegacyAfterMigration = ReadBool( aSettings.at( "delete_legacy_after_migration" ),
                                                 "delete_legacy_after_migration" );
        m_writeImplicitly = ReadBool( aSettings.at( "write_implicitly" ), "write_implicitly" );
        m_resetParamsIfMissing = ReadBool( aSettings.at( "reset_params_if_missing" ),
                                           "reset_params_if_missing" );
        m_schemaVersion = ReadInt( aSettings.at( "schema_version" ), "schema_version" );
        m_isFutureFormat = ReadBool( aSettings.at( "is_future_format" ), "is_future_format" );
        m_manager = ReadHandle<SETTINGS_MANAGER>( aSettings.at( "manager" ), "manager" );
    }

    JSON State() const
    {
        return JSON{ { "filename", UnitsOf( m_filename ) },
                     { "legacy_filename", UnitsOf( m_legacy_filename ) },
                     { "location", static_cast<int>( m_location ) },
                     { "create_if_missing", m_createIfMissing },
                     { "create_if_default", m_createIfDefault },
                     { "write_file", m_writeFile },
                     { "modified", m_modified },
                     { "file_synced", m_fileSynced },
                     { "last_save_failed", m_lastSaveFailed },
                     { "delete_legacy_after_migration", m_deleteLegacyAfterMigration },
                     { "write_implicitly", m_writeImplicitly },
                     { "reset_params_if_missing", m_resetParamsIfMissing },
                     { "schema_version", m_schemaVersion },
                     { "is_future_format", m_isFutureFormat },
                     { "manager", HandleJSON( m_manager ) } };
    }
};

struct FIXTURE_APP : APP_SETTINGS_BASE
{
    FIXTURE_APP() :
            APP_SETTINGS_BASE( "app", 0 )
    {
    }

    using APP_SETTINGS_BASE::getLegacyFrameName;
};

struct FIXTURE_CVPCB : CVPCB_SETTINGS
{
    using CVPCB_SETTINGS::getLegacyFrameName;
};

struct FIXTURE_KICAD : KICAD_SETTINGS
{
    using KICAD_SETTINGS::getLegacyFrameName;
};

/// Calls the protected virtual getLegacyFrameName through an APP_SETTINGS_BASE reference (the
/// member pointer is formed in a derived class, so the call dispatches to the override).
struct APP_ACCESS : APP_SETTINGS_BASE
{
    static std::string Frame( const APP_SETTINGS_BASE& aSettings )
    {
        return ( aSettings.*( &APP_ACCESS::getLegacyFrameName ) )();
    }
};

struct FIXTURE_COLOR : COLOR_SETTINGS
{
    FIXTURE_COLOR() :
            COLOR_SETTINGS()
    {
    }
};

struct FIXTURE_NESTED : NESTED_SETTINGS
{
    FIXTURE_NESTED() :
            NESTED_SETTINGS( "nested", 0, nullptr, "" )
    {
    }

    void           SetParentPointer( JSON_SETTINGS* aParent ) { m_parent = aParent; }
    JSON_SETTINGS* ParentPointer() const { return m_parent; }
};

/// Reads the protected PARAM_BASE members of a COLOR_MAP_PARAM.
struct PARAM_PROBE : COLOR_MAP_PARAM
{
    using COLOR_MAP_PARAM::COLOR_MAP_PARAM;

    const std::string& Path() const { return m_path; }
    bool               ReadOnly() const { return m_readOnly; }
    bool               ClearKeys() const { return m_clearUnknownKeys; }
};

// ---------------------------------------------------------------------------------------------
// The scripted calls.

/// Runs aCalls in order: the state before, each call's value and the state after it. A call
/// reaching a deferral boundary ends the program there; "destroy" reports the first stand-in
/// destructor it reached.
template <typename INVOKE, typename STATE, typename DESTROY>
JSON RunCalls( const std::vector<JSON>& aCalls, INVOKE aInvoke, STATE aState, DESTROY aDestroy )
{
    const JSON initial = aState();
    JSON       replies = JSON::array();

    for( const JSON& call : aCalls )
    {
        const std::string name = call.at( "call" ).get<std::string>();

        if( name == "destroy" )
        {
            ReadArgs( call, 0, 0 );
            g_destroyed.clear();
            aDestroy();

            if( g_destroyed.empty() )
            {
                replies.push_back( JSON{ { "call", name }, { "value", JSON() }, { "state", JSON() } } );
                return JSON{ { "initial", initial }, { "calls", replies } };
            }

            return JSON{ { "initial", initial },
                         { "calls", replies },
                         { "deferred", JSON{ { "call", name },
                                             { "callee", g_destroyed.front() },
                                             { "args", JSON::array() } } } };
        }

        JSON value;

        try
        {
            value = aInvoke( call, name );
        }
        catch( const DEFERRED& aDeferred )
        {
            return JSON{ { "initial", initial },
                         { "calls", replies },
                         { "deferred", JSON{ { "call", name },
                                             { "callee", aDeferred.callee },
                                             { "args", aDeferred.args },
                                             { "state", aState() } } } };
        }

        replies.push_back( JSON{ { "call", name }, { "value", std::move( value ) }, { "state", aState() } } );
    }

    return JSON{ { "initial", initial }, { "calls", replies } };
}

// ---------------------------------------------------------------------------------------------
// ENV_VAR_ITEM.

JSON EnvState( const ENV_VAR_ITEM& aItem )
{
    return JSON{ { "key", UnitsOf( aItem.*Member( ENV_KEY() ) ) },
                 { "value", UnitsOf( aItem.*Member( ENV_VALUE() ) ) },
                 { "default", UnitsOf( aItem.*Member( ENV_DEFAULT() ) ) },
                 { "settings_value", UnitsOf( aItem.*Member( ENV_SETTINGS() ) ) },
                 { "builtin", aItem.*Member( ENV_BUILTIN() ) },
                 { "external", aItem.*Member( ENV_EXTERNAL() ) },
                 { "in_settings", aItem.*Member( ENV_IN_SETTINGS() ) } };
}

JSON RunEnv( const JSON& aInput )
{
    Keys( aInput, { "op", "ctor", "calls" } );
    const JSON& ctor = aInput.at( "ctor" );
    Keys( ctor, { "kind", "args" } );

    if( !ctor.at( "kind" ).is_string() )
        Fail( "expected string: kind" );

    const std::string             kind = ctor.at( "kind" ).get<std::string>();
    const JSON&                   args = ctor.at( "args" );
    std::unique_ptr<ENV_VAR_ITEM> item;

    if( kind == "value" )
    {
        if( !args.is_array() || args.size() > 2 )
            Fail( "expected args: ctor" );

        if( args.empty() )
        {
            item = std::make_unique<ENV_VAR_ITEM>();
        }
        else
        {
            const wxString value = ReadUnits( args[0], "value" );

            if( args.size() == 1 )
            {
                item = std::make_unique<ENV_VAR_ITEM>( value );
            }
            else
            {
                const bool external = ReadBool( args[1], "external" );
                item = std::make_unique<ENV_VAR_ITEM>( value, external );
            }
        }
    }
    else if( kind == "key" )
    {
        if( !args.is_array() || args.size() < 2 || args.size() > 3 )
            Fail( "expected args: ctor" );

        const wxString key = ReadUnits( args[0], "key" );
        const wxString value = ReadUnits( args[1], "value" );

        if( args.size() == 2 )
        {
            item = std::make_unique<ENV_VAR_ITEM>( key, value );
        }
        else
        {
            const wxString def = ReadUnits( args[2], "default" );
            item = std::make_unique<ENV_VAR_ITEM>( key, value, def );
        }
    }
    else
    {
        Fail( "unknown ctor" );
    }

    const std::vector<JSON> calls = ReadCalls( aInput.at( "calls" ) );

    auto invoke = [&]( const JSON& aCall, const std::string& aName ) -> JSON
    {
        ENV_VAR_ITEM& e = *item;

        if( aName == "get_defined_externally" )
        {
            ReadArgs( aCall, 0, 0 );
            return e.GetDefinedExternally();
        }
        if( aName == "set_defined_externally" )
        {
            const JSON& a = ReadArgs( aCall, 0, 1 );
            if( a.empty() )
                e.SetDefinedExternally();
            else
                e.SetDefinedExternally( ReadBool( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "get_defined_in_settings" )
        {
            ReadArgs( aCall, 0, 0 );
            return e.GetDefinedInSettings();
        }
        if( aName == "set_defined_in_settings" )
        {
            const JSON& a = ReadArgs( aCall, 0, 1 );
            if( a.empty() )
                e.SetDefinedInSettings();
            else
                e.SetDefinedInSettings( ReadBool( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "get_key" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( e.GetKey() );
        }
        if( aName == "get_value" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( e.GetValue() );
        }
        if( aName == "set_value" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            e.SetValue( ReadUnits( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "get_default" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( e.GetDefault() );
        }
        if( aName == "get_settings_value" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( e.GetSettingsValue() );
        }
        if( aName == "set_settings_value" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            e.SetSettingsValue( ReadUnits( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "get_builtin" )
        {
            ReadArgs( aCall, 0, 0 );
            return e.GetBuiltin();
        }
        if( aName == "is_default" )
        {
            ReadArgs( aCall, 0, 0 );
            return e.IsDefault();
        }
        if( aName == "copy" )
        {
            ReadArgs( aCall, 0, 0 );
            const ENV_VAR_ITEM copy( e );
            return EnvState( copy );
        }
        Fail( "unknown call" );
    };

    return RunCalls(
            calls, invoke, [&]() { return item ? EnvState( *item ) : JSON(); },
            [&]() { item.reset(); } );
}

// ---------------------------------------------------------------------------------------------
// JSON_SETTINGS.

JSON RunJsonSettings( const JSON& aInput )
{
    Keys( aInput, { "op", "settings", "calls" } );
    auto fixture = std::make_unique<FIXTURE_JSON>();
    fixture->Apply( aInput.at( "settings" ) );
    const std::vector<JSON> calls = ReadCalls( aInput.at( "calls" ) );

    auto invoke = [&]( const JSON& aCall, const std::string& aName ) -> JSON
    {
        FIXTURE_JSON& f = *fixture;

        if( aName == "get_filename" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( f.GetFilename() );
        }
        if( aName == "set_filename" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            f.SetFilename( ReadUnits( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "set_location" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            f.SetLocation( static_cast<SETTINGS_LOC>( ReadInt( a[0], "arg" ) ) );
            return JSON();
        }
        if( aName == "get_location" )
        {
            ReadArgs( aCall, 0, 0 );
            return static_cast<int>( f.GetLocation() );
        }
        if( aName == "get_owning_project" )
        {
            ReadArgs( aCall, 0, 0 );
            return HandleJSON( f.GetOwningProject() );
        }
        if( aName == "set_legacy_filename" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            f.SetLegacyFilename( ReadUnits( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "is_read_only" )
        {
            ReadArgs( aCall, 0, 0 );
            return f.IsReadOnly();
        }
        if( aName == "set_read_only" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            f.SetReadOnly( ReadBool( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "resets_params_if_missing" )
        {
            ReadArgs( aCall, 0, 0 );
            return f.ResetsParamsIfMissing();
        }
        if( aName == "is_file_synced" )
        {
            ReadArgs( aCall, 0, 0 );
            return f.IsFileSynced();
        }
        if( aName == "last_save_failed" )
        {
            ReadArgs( aCall, 0, 0 );
            return f.LastSaveFailed();
        }
        if( aName == "is_future_format" )
        {
            ReadArgs( aCall, 0, 0 );
            return f.IsFutureFormat();
        }
        if( aName == "set_manager" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            f.SetManager( ReadHandle<SETTINGS_MANAGER>( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "get_file_ext" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( f.getFileExt() );
        }
        if( aName == "get_legacy_file_ext" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( f.getLegacyFileExt() );
        }
        Fail( "unknown call" );
    };

    return RunCalls(
            calls, invoke, [&]() { return fixture ? fixture->State() : JSON(); },
            [&]() { fixture.reset(); } );
}

JSON RunJsonSettingsConstruct( const JSON& aInput )
{
    Keys( aInput, { "op", "filename", "location", "schema_version" } );
    const wxString filename = ReadUnits( aInput.at( "filename" ), "filename" );
    const int      location = ReadInt( aInput.at( "location" ), "location" );
    const int      version = ReadInt( aInput.at( "schema_version" ), "schema_version" );

    g_constructed.clear();

    {
        // The genuine delegating constructor; its target is the recording stand-in.
        JSON_SETTINGS settings( filename, static_cast<SETTINGS_LOC>( location ), version );
    }

    if( g_constructed.size() != 1 )
        Unreachable( "JSON_SETTINGS three-argument constructor" );

    return JSON{ { "deferred", g_constructed.front() } };
}

// ---------------------------------------------------------------------------------------------
// JSON_SETTINGS_INTERNALS.

void SetDocument( JSON_SETTINGS_INTERNALS& aInternals, const JSON& aInput )
{
    const JSON document = ReadJson( aInput.at( "json" ) );
    const JSON original = ReadJson( aInput.at( "original" ) );
    static_cast<nlohmann::json&>( aInternals ) = document;
    aInternals.*Member( INTERNALS_ORIGINAL() ) = original;
}

JSON InternalsState( const JSON_SETTINGS_INTERNALS& aInternals )
{
    return JSON{ { "json", static_cast<const nlohmann::json&>( aInternals ) },
                 { "original", aInternals.*Member( INTERNALS_ORIGINAL() ) } };
}

JSON RunInternals( const JSON& aInput )
{
    if( !aInput.contains( "call" ) || !aInput.at( "call" ).is_string() )
        Fail( "expected string: call" );

    const std::string call = aInput.at( "call" ).get<std::string>();

    if( call == "construct" )
    {
        Keys( aInput, { "op", "call" } );
        JSON_SETTINGS_INTERNALS internals;
        return InternalsState( internals );
    }

    if( call == "clone_from" )
    {
        Keys( aInput, { "op", "call", "json", "original", "other" } );
        JSON_SETTINGS_INTERNALS internals;
        SetDocument( internals, aInput );
        const JSON& other = aInput.at( "other" );

        if( other == "self" )
        {
            internals.CloneFrom( internals );
            return JSON{ { "this", InternalsState( internals ) }, { "other", JSON() } };
        }

        Keys( other, { "json", "original" } );
        JSON_SETTINGS_INTERNALS source;
        SetDocument( source, other );
        internals.CloneFrom( source );
        return JSON{ { "this", InternalsState( internals ) }, { "other", InternalsState( source ) } };
    }

    if( call == "index_pointer" )
    {
        Keys( aInput, { "op", "call", "json", "original", "pointer", "assign" } );
        JSON_SETTINGS_INTERNALS internals;
        SetDocument( internals, aInput );
        const nlohmann::json::json_pointer pointer = ReadPointer( aInput.at( "pointer" ) );
        const JSON&                        assign = aInput.at( "assign" );
        std::optional<JSON>                value;

        if( !assign.is_null() )
        {
            Keys( assign, { "value" } );
            value = ReadJson( assign.at( "value" ) );
        }

        try
        {
            nlohmann::json& target = internals[pointer];
            JSON            found = target;

            if( value )
                target = *value;

            JSON out = InternalsState( internals );
            out["value"] = std::move( found );
            return out;
        }
        catch( const nlohmann::json::exception& aError )
        {
            JSON out = InternalsState( internals );
            out["exception"] = ExceptionJSON( aError );
            return out;
        }
    }

    const bool setter = call == "set_int" || call == "set_bool" || call == "set_string";
    const bool getter = call == "get_int" || call == "get_bool" || call == "get_string";

    if( !setter && !getter && call != "at" && call != "index_string" )
        Fail( "unknown call" );

    if( setter )
        Keys( aInput, { "op", "call", "json", "original", "path", "value" } );
    else
        Keys( aInput, { "op", "call", "json", "original", "path" } );

    JSON_SETTINGS_INTERNALS internals;
    SetDocument( internals, aInput );
    const std::string              path = ReadString( aInput.at( "path" ), "path" );
    const JSON_SETTINGS_INTERNALS& constant = internals;

    try
    {
        if( call == "at" )
        {
            internals.At( path );
        }
        else if( call == "index_string" )
        {
            internals[path];
        }
        else if( call == "get_int" )
        {
            (void) constant.Get<int>( path );
        }
        else if( call == "get_bool" )
        {
            (void) constant.Get<bool>( path );
        }
        else if( call == "get_string" )
        {
            (void) constant.Get<std::string>( path );
        }
        else if( call == "set_int" )
        {
            const int value = ReadInt( aInput.at( "value" ), "value" );
            internals.SetFromString<int>( path, value );
        }
        else if( call == "set_bool" )
        {
            const bool value = ReadBool( aInput.at( "value" ), "value" );
            internals.SetFromString<bool>( path, value );
        }
        else
        {
            const std::string value = ReadString( aInput.at( "value" ), "value" );
            internals.SetFromString<std::string>( path, value );
        }
    }
    catch( const DEFERRED& aDeferred )
    {
        JSON out = InternalsState( internals );
        out["deferred"] = JSON{ { "callee", aDeferred.callee }, { "args", aDeferred.args } };
        return out;
    }

    Unreachable( "JSON_SETTINGS_INTERNALS path members" );
}

// ---------------------------------------------------------------------------------------------
// COLOR_MAP_PARAM.

JSON MapJSON( const COLOR_MAP* aMap )
{
    if( !aMap )
        return JSON();

    std::vector<std::pair<int, COLOR4D>> entries( aMap->begin(), aMap->end() );
    std::sort( entries.begin(), entries.end(),
               []( const auto& a, const auto& b ) { return a.first < b.first; } );
    JSON out = JSON::array();

    for( const auto& [key, color] : entries )
        out.push_back( JSON::array( { key, ColorJSON( color ) } ) );

    return out;
}

JSON ParamState( const PARAM_PROBE& aParam )
{
    return JSON{ { "path", aParam.Path() },
                 { "read_only", aParam.ReadOnly() },
                 { "clear_unknown_keys", aParam.ClearKeys() },
                 { "key", aParam.*Member( PARAM_KEY() ) },
                 { "default", ColorJSON( aParam.*Member( PARAM_DEFAULT() ) ) },
                 { "map", MapJSON( aParam.*Member( PARAM_MAP() ) ) } };
}

JSON RunColorMapParam( const JSON& aInput )
{
    Keys( aInput, { "op", "ctor", "settings", "calls" } );
    const JSON& ctor = aInput.at( "ctor" );

    if( !ctor.is_object() )
        Fail( "expected object" );

    const bool hasReadOnly = ctor.contains( "read_only" );

    if( hasReadOnly )
        Keys( ctor, { "path", "key", "default", "map", "read_only" } );
    else
        Keys( ctor, { "path", "key", "default", "map" } );

    const std::string path = ReadString( ctor.at( "path" ), "path" );
    const int         key = ReadInt( ctor.at( "key" ), "key" );
    const COLOR4D     def = ReadColor( ctor.at( "default" ), "default" );
    const JSON&       mapValue = ctor.at( "map" );
    COLOR_MAP         map;
    COLOR_MAP*        mapPointer = nullptr;

    if( !mapValue.is_null() )
    {
        if( !mapValue.is_array() || mapValue.size() > MAX_ENTRIES )
            Fail( "expected map" );

        for( const JSON& entry : mapValue )
        {
            if( !entry.is_array() || entry.size() != 2 )
                Fail( "expected map" );

            const int     entryKey = ReadInt( entry[0], "map" );
            const COLOR4D color = ReadColor( entry[1], "map" );
            map[entryKey] = color;
        }

        mapPointer = &map;
    }

    std::optional<bool> readOnly;

    if( hasReadOnly )
        readOnly = ReadBool( ctor.at( "read_only" ), "read_only" );

    std::unique_ptr<FIXTURE_JSON> settings;

    if( !aInput.at( "settings" ).is_null() )
    {
        settings = std::make_unique<FIXTURE_JSON>();
        settings->Apply( aInput.at( "settings" ) );
    }

    const std::vector<JSON> calls = ReadCalls( aInput.at( "calls" ) );

    std::unique_ptr<PARAM_PROBE> param =
            readOnly ? std::make_unique<PARAM_PROBE>( path, key, def, mapPointer, *readOnly )
                     : std::make_unique<PARAM_PROBE>( path, key, def, mapPointer );

    auto invoke = [&]( const JSON& aCall, const std::string& aName ) -> JSON
    {
        PARAM_PROBE& p = *param;

        if( aName == "get_key" )
        {
            ReadArgs( aCall, 0, 0 );
            return p.GetKey();
        }
        if( aName == "get_default" )
        {
            ReadArgs( aCall, 0, 0 );
            return ColorJSON( p.GetDefault() );
        }
        if( aName == "set_default" )
        {
            ReadArgs( aCall, 0, 0 );
            if( !mapPointer )
                Fail( "undefined: dereference of a null m_map" );
            p.SetDefault();
            return JSON();
        }
        if( aName == "load" )
        {
            const JSON& a = ReadArgs( aCall, 0, 1 );
            std::optional<bool> reset;
            if( !a.empty() )
                reset = ReadBool( a[0], "arg" );
            if( !settings )
                Fail( "expected settings: load" );
            if( reset )
                p.Load( *settings, *reset );
            else
                p.Load( *settings );
            return JSON();
        }
        if( aName == "store" )
        {
            ReadArgs( aCall, 0, 0 );
            if( !settings )
                Fail( "undefined: member call through a null JSON_SETTINGS*" );
            if( !mapPointer )
                Fail( "undefined: dereference of a null m_map" );
            p.Store( settings.get() );
            return JSON();
        }
        if( aName == "matches_file" )
        {
            ReadArgs( aCall, 0, 0 );
            if( !settings )
                Fail( "expected settings: matches_file" );
            return p.MatchesFile( *settings );
        }
        Fail( "unknown call" );
    };

    return RunCalls(
            calls, invoke, [&]() { return param ? ParamState( *param ) : JSON(); },
            [&]() { param.reset(); } );
}

// ---------------------------------------------------------------------------------------------
// APP_SETTINGS_BASE, CVPCB_SETTINGS and KICAD_SETTINGS.

template <typename F>
JSON RunApp( std::unique_ptr<F>& aFixture, const std::vector<JSON>& aCalls, bool aKicad )
{
    auto invoke = [&]( const JSON& aCall, const std::string& aName ) -> JSON
    {
        if( aName == "get_legacy_frame_name" )
        {
            ReadArgs( aCall, 0, 0 );
            return aFixture->getLegacyFrameName();
        }
        if( aName == "get_legacy_frame_name_virtual" )
        {
            ReadArgs( aCall, 0, 0 );
            return APP_ACCESS::Frame( *aFixture );
        }
        Fail( "unknown call" );
    };

    auto state = [&]() -> JSON
    {
        if( !aFixture )
            return JSON();

        JSON out = JSON::object();

        if constexpr( std::is_base_of_v<KICAD_SETTINGS, F> )
        {
            if( aKicad )
                out["template_filter_choice"] = aFixture->m_TemplateFilterChoice;
        }

        return out;
    };

    return RunCalls( aCalls, invoke, state, [&]() { aFixture.reset(); } );
}

JSON RunAppSettings( const JSON& aInput )
{
    Keys( aInput, { "op", "kind", "calls" } );

    if( !aInput.at( "kind" ).is_string() )
        Fail( "expected string: kind" );

    const std::string kind = aInput.at( "kind" ).get<std::string>();

    if( kind != "app_base" && kind != "cvpcb" && kind != "kicad" )
        Fail( "unknown kind" );

    const std::vector<JSON> calls = ReadCalls( aInput.at( "calls" ) );

    if( kind == "app_base" )
    {
        auto fixture = std::make_unique<FIXTURE_APP>();
        return RunApp( fixture, calls, false );
    }

    if( kind == "cvpcb" )
    {
        auto fixture = std::make_unique<FIXTURE_CVPCB>();
        return RunApp( fixture, calls, false );
    }

    auto fixture = std::make_unique<FIXTURE_KICAD>();
    return RunApp( fixture, calls, true );
}

// ---------------------------------------------------------------------------------------------
// COLOR_SETTINGS.

JSON RunColorSettings( const JSON& aInput )
{
    Keys( aInput, { "op", "name", "override", "calls" } );
    const wxString name = ReadUnits( aInput.at( "name" ), "name" );
    const bool     override = ReadBool( aInput.at( "override" ), "override" );
    const std::vector<JSON> calls = ReadCalls( aInput.at( "calls" ) );
    auto fixture = std::make_unique<FIXTURE_COLOR>();
    *fixture.*Member( COLOR_NAME() ) = name;
    *fixture.*Member( COLOR_OVERRIDE() ) = override;

    auto invoke = [&]( const JSON& aCall, const std::string& aName ) -> JSON
    {
        COLOR_SETTINGS& c = *fixture;

        if( aName == "get_name" )
        {
            ReadArgs( aCall, 0, 0 );
            return UnitsOf( c.GetName() );
        }
        if( aName == "set_name" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            c.SetName( ReadUnits( a[0], "arg" ) );
            return JSON();
        }
        if( aName == "get_override_sch_item_colors" )
        {
            ReadArgs( aCall, 0, 0 );
            return c.GetOverrideSchItemColors();
        }
        if( aName == "set_override_sch_item_colors" )
        {
            const JSON& a = ReadArgs( aCall, 1, 1 );
            c.SetOverrideSchItemColors( ReadBool( a[0], "arg" ) );
            return JSON();
        }
        Fail( "unknown call" );
    };

    auto state = [&]() -> JSON
    {
        if( !fixture )
            return JSON();

        return JSON{ { "name", UnitsOf( *fixture.*Member( COLOR_NAME() ) ) },
                     { "override", *fixture.*Member( COLOR_OVERRIDE() ) } };
    };

    return RunCalls( calls, invoke, state, [&]() { fixture.reset(); } );
}

// ---------------------------------------------------------------------------------------------
// COMMON_SETTINGS.

JSON RunCommonSettings( const JSON& aInput )
{
    Keys( aInput, { "op", "enabled", "format", "cs_internals", "calls" } );
    const bool enabled = ReadBool( aInput.at( "enabled" ), "enabled" );
    const int  format = ReadInt( aInput.at( "format" ), "format" );
    const bool internals = ReadBool( aInput.at( "cs_internals" ), "cs_internals" );
    const std::vector<JSON> calls = ReadCalls( aInput.at( "calls" ) );
    auto fixture = std::make_unique<COMMON_SETTINGS>();
    fixture->m_Backup.enabled = enabled;
    fixture->m_Backup.format = static_cast<BACKUP_FORMAT>( format );

    if( internals )
        fixture->m_csInternals = std::make_unique<COMMON_SETTINGS_INTERNALS>();
    else
        fixture->m_csInternals.reset();

    auto invoke = [&]( const JSON& aCall, const std::string& aName ) -> JSON
    {
        COMMON_SETTINGS& s = *fixture;

        if( aName == "autosave_uses_local_history" )
        {
            ReadArgs( aCall, 0, 0 );
            return s.AutosaveUsesLocalHistory();
        }
        if( aName == "cs_internals" )
        {
            ReadArgs( aCall, 0, 0 );
            if( !s.m_csInternals )
                Fail( "undefined: dereference of a null m_csInternals" );
            return &s.CsInternals() == s.m_csInternals.get();
        }
        if( aName == "cs_internals_const" )
        {
            ReadArgs( aCall, 0, 0 );
            if( !s.m_csInternals )
                Fail( "undefined: dereference of a null m_csInternals" );
            const COMMON_SETTINGS& constant = s;
            return &constant.CsInternals() == s.m_csInternals.get();
        }
        Fail( "unknown call" );
    };

    auto state = [&]() -> JSON
    {
        if( !fixture )
            return JSON();

        return JSON{ { "enabled", fixture->m_Backup.enabled },
                     { "format", static_cast<int>( fixture->m_Backup.format ) },
                     { "cs_internals", static_cast<bool>( fixture->m_csInternals ) } };
    };

    return RunCalls( calls, invoke, state, [&]() { fixture.reset(); } );
}

// ---------------------------------------------------------------------------------------------
// NESTED_SETTINGS.

JSON RunNestedSettings( const JSON& aInput )
{
    Keys( aInput, { "op", "parent", "calls" } );
    JSON_SETTINGS* parent = ReadHandle<JSON_SETTINGS>( aInput.at( "parent" ), "parent" );
    const std::vector<JSON> calls = ReadCalls( aInput.at( "calls" ) );
    auto fixture = std::make_unique<FIXTURE_NESTED>();
    fixture->SetParentPointer( parent );

    auto invoke = [&]( const JSON& aCall, const std::string& aName ) -> JSON
    {
        if( aName == "get_parent" )
        {
            ReadArgs( aCall, 0, 0 );
            return HandleJSON( fixture->GetParent() );
        }
        Fail( "unknown call" );
    };

    auto state = [&]() -> JSON
    {
        if( !fixture )
            return JSON();

        return JSON{ { "parent", HandleJSON( fixture->ParentPointer() ) } };
    };

    return RunCalls( calls, invoke, state, [&]() { fixture.reset(); } );
}

// ---------------------------------------------------------------------------------------------
// Constants and value initialisation.

template <typename E>
JSON Enumerators( std::initializer_list<std::pair<const char*, E>> aValues )
{
    JSON out = JSON::array();

    for( const auto& [name, value] : aValues )
        out.push_back( JSON::array( { name, static_cast<int>( value ) } ) );

    return out;
}

JSON TextsJSON( const std::vector<wxString>& aTexts )
{
    JSON out = JSON::array();

    for( const wxString& text : aTexts )
        out.push_back( UnitsOf( text ) );

    return out;
}

JSON WindowStateJSON( const WINDOW_STATE& aState )
{
    return JSON{ { "maximized", aState.maximized }, { "size_x", aState.size_x },
                 { "size_y", aState.size_y },       { "pos_x", aState.pos_x },
                 { "pos_y", aState.pos_y },         { "display", aState.display } };
}

JSON LibOverrideJSON( const LIB_OVERRIDE& aOverride )
{
    return JSON{ { "disabled", aOverride.disabled }, { "hidden", aOverride.hidden } };
}

JSON CursorJSON( const CURSOR_SETTINGS& aCursor )
{
    return JSON{ { "always_show_cursor", aCursor.always_show_cursor },
                 { "cross_hair_mode", static_cast<int>( aCursor.cross_hair_mode ) } };
}

JSON LibTreeJSON( const APP_SETTINGS_BASE::LIB_TREE& aTree )
{
    JSON widths = JSON::array();

    for( const auto& [name, width] : aTree.column_widths )
        widths.push_back( JSON::array( { UnitsOf( name ), width } ) );

    return JSON{ { "columns", TextsJSON( aTree.columns ) },
                 { "column_widths", widths },
                 { "open_libs", TextsJSON( aTree.open_libs ) } };
}

JSON GitRepositoryJSON( const COMMON_SETTINGS::GIT_REPOSITORY& aRepo )
{
    return JSON{ { "name", UnitsOf( aRepo.name ) },         { "path", UnitsOf( aRepo.path ) },
                 { "authType", UnitsOf( aRepo.authType ) }, { "username", UnitsOf( aRepo.username ) },
                 { "ssh_path", UnitsOf( aRepo.ssh_path ) }, { "active", aRepo.active },
                 { "checkValid", aRepo.checkValid } };
}

JSON RunConstants( const JSON& aInput )
{
    Keys( aInput, { "op" } );
    const WINDOW_STATE state;
    const LIB_OVERRIDE libOverride;

    return JSON{
        { "settings_loc", Enumerators<SETTINGS_LOC>( { { "USER", SETTINGS_LOC::USER },
                                                       { "PROJECT", SETTINGS_LOC::PROJECT },
                                                       { "COLORS", SETTINGS_LOC::COLORS },
                                                       { "TOOLBARS", SETTINGS_LOC::TOOLBARS },
                                                       { "NESTED", SETTINGS_LOC::NESTED },
                                                       { "NONE", SETTINGS_LOC::NONE } } ) },
        { "arc_edit_mode",
          Enumerators<ARC_EDIT_MODE>(
                  { { "KEEP_CENTER_ADJUST_ANGLE_RADIUS",
                      ARC_EDIT_MODE::KEEP_CENTER_ADJUST_ANGLE_RADIUS },
                    { "KEEP_ENDPOINTS_OR_START_DIRECTION",
                      ARC_EDIT_MODE::KEEP_ENDPOINTS_OR_START_DIRECTION },
                    { "KEEP_CENTER_ENDS_ADJUST_ANGLE",
                      ARC_EDIT_MODE::KEEP_CENTER_ENDS_ADJUST_ANGLE } } ) },
        { "selection_zoom",
          Enumerators<APP_SETTINGS_BASE::SEARCH_PANE::SELECTION_ZOOM>(
                  { { "NONE", APP_SETTINGS_BASE::SEARCH_PANE::SELECTION_ZOOM::NONE },
                    { "PAN", APP_SETTINGS_BASE::SEARCH_PANE::SELECTION_ZOOM::PAN },
                    { "ZOOM", APP_SETTINGS_BASE::SEARCH_PANE::SELECTION_ZOOM::ZOOM } } ) },
        { "icon_theme", Enumerators<ICON_THEME>( { { "LIGHT", ICON_THEME::LIGHT },
                                                   { "DARK", ICON_THEME::DARK },
                                                   { "AUTO", ICON_THEME::AUTO } } ) },
        { "app_theme", Enumerators<APP_THEME>( { { "LIGHT", APP_THEME::LIGHT },
                                                 { "DARK", APP_THEME::DARK },
                                                 { "AUTO", APP_THEME::AUTO } } ) },
        { "backup_format", Enumerators<BACKUP_FORMAT>( { { "INCREMENTAL", BACKUP_FORMAT::INCREMENTAL },
                                                         { "ZIP", BACKUP_FORMAT::ZIP } } ) },
        { "backup_location",
          Enumerators<BACKUP_LOCATION>( { { "PROJECT_DIR", BACKUP_LOCATION::PROJECT_DIR },
                                          { "USER_DIR", BACKUP_LOCATION::USER_DIR } } ) },
        { "touchpad_mode",
          Enumerators<TOUCHPAD_MODE>( { { "NATIVE_GESTURES", TOUCHPAD_MODE::NATIVE_GESTURES },
                                        { "SCROLL_GESTURES", TOUCHPAD_MODE::SCROLL_GESTURES } } ) },
        { "trace_settings", UnitsOf( traceSettings ) },
        { "pcm_default_repository_url", PCM_DEFAULT_REPOSITORY_URL },
        { "unlimited_size", COMMON_SETTINGS::AUTO_BACKUP::UNLIMITED_SIZE },
        { "window_state", WindowStateJSON( state ) },
        { "lib_override", LibOverrideJSON( libOverride ) }
    };
}

JSON RunValueInit( const JSON& aInput )
{
    Keys( aInput, { "op", "type" } );

    if( !aInput.at( "type" ).is_string() )
        Fail( "expected string: type" );

    const std::string type = aInput.at( "type" ).get<std::string>();

    if( type == "CROSS_PROBING_SETTINGS" )
    {
        const CROSS_PROBING_SETTINGS v{};
        return JSON{ { "on_selection", v.on_selection },     { "center_on_items", v.center_on_items },
                     { "zoom_to_fit", v.zoom_to_fit },       { "auto_highlight", v.auto_highlight },
                     { "flash_selection", v.flash_selection } };
    }
    if( type == "CURSOR_SETTINGS" )
    {
        const CURSOR_SETTINGS v{};
        return CursorJSON( v );
    }
    if( type == "WINDOW_STATE" )
    {
        const WINDOW_STATE v{};
        return WindowStateJSON( v );
    }
    if( type == "WINDOW_SETTINGS" )
    {
        const WINDOW_SETTINGS v{};
        JSON                  zoom = JSON::array();

        for( double factor : v.zoom_factors )
            zoom.push_back( Bits( factor ) );

        return JSON{ { "state", WindowStateJSON( v.state ) },
                     { "mru_path", UnitsOf( v.mru_path ) },
                     { "perspective", UnitsOf( v.perspective ) },
                     { "aui_state", v.aui_state },
                     { "zoom_factors", zoom },
                     { "cursor", CursorJSON( v.cursor ) },
                     { "grid", JSON{ { "axes_enabled", v.grid.axes_enabled },
                                     { "grids", v.grid.grids.size() },
                                     { "last_size_idx", v.grid.last_size_idx },
                                     { "line_width", Bits( v.grid.line_width ) },
                                     { "show", v.grid.show } } } };
    }
    if( type == "FIELDS_TABLE_SETTINGS" )
    {
        const FIELDS_TABLE_SETTINGS v{};
        JSON                        widths = JSON::array();

        for( const auto& [name, width] : v.field_widths )
            widths.push_back( JSON::array( { name, width } ) );

        return JSON{ { "field_widths", widths },
                     { "selection_mode", v.selection_mode },
                     { "sash_pos", v.sash_pos },
                     { "sidebar_collapsed", v.sidebar_collapsed },
                     { "variant_sash_pos", v.variant_sash_pos } };
    }
    if( type == "FIND_REPLACE" )
    {
        const APP_SETTINGS_BASE::FIND_REPLACE v{};
        return JSON{ { "find_string", UnitsOf( v.find_string ) },
                     { "find_history", TextsJSON( v.find_history ) },
                     { "replace_string", UnitsOf( v.replace_string ) },
                     { "replace_history", TextsJSON( v.replace_history ) },
                     { "search_and_replace", v.search_and_replace },
                     { "match_case", v.match_case },
                     { "match_mode", v.match_mode } };
    }
    if( type == "SEARCH_PANE" )
    {
        const APP_SETTINGS_BASE::SEARCH_PANE v{};
        return JSON{ { "selection_zoom", static_cast<int>( v.selection_zoom ) },
                     { "search_hidden_fields", v.search_hidden_fields },
                     { "search_metadata", v.search_metadata } };
    }
    if( type == "APP_GRAPHICS" )
    {
        const APP_SETTINGS_BASE::GRAPHICS v{};
        return JSON{ { "highlight_factor", Bits( v.highlight_factor ) },
                     { "select_factor", Bits( v.select_factor ) } };
    }
    if( type == "COLOR_PICKER" )
    {
        const APP_SETTINGS_BASE::COLOR_PICKER v{};
        return JSON{ { "default_tab", v.default_tab } };
    }
    if( type == "LIB_TREE" )
    {
        const APP_SETTINGS_BASE::LIB_TREE v{};
        return LibTreeJSON( v );
    }
    if( type == "PANEL_DESIGN_BLOCK_CHOOSER" )
    {
        const APP_SETTINGS_BASE::PANEL_DESIGN_BLOCK_CHOOSER v{};
        return JSON{ { "sash_pos_h", v.sash_pos_h },
                     { "sash_pos_v", v.sash_pos_v },
                     { "width", v.width },
                     { "height", v.height },
                     { "sort_mode", v.sort_mode },
                     { "repeated_placement", v.repeated_placement },
                     { "place_as_sheet", v.place_as_sheet },
                     { "place_as_group", v.place_as_group },
                     { "keep_annotations", v.keep_annotations },
                     { "tree", LibTreeJSON( v.tree ) } };
    }
    if( type == "PRINTING" )
    {
        const APP_SETTINGS_BASE::PRINTING v{};
        return JSON{ { "background", v.background },
                     { "monochrome", v.monochrome },
                     { "scale", Bits( v.scale ) },
                     { "use_theme", v.use_theme },
                     { "color_theme", UnitsOf( v.color_theme ) },
                     { "title_block", v.title_block },
                     { "layers", v.layers },
                     { "mirror", v.mirror },
                     { "drill_marks", v.drill_marks },
                     { "pagination", v.pagination },
                     { "edge_cuts_on_all_pages", v.edge_cuts_on_all_pages },
                     { "as_item_checkboxes", v.as_item_checkboxes } };
    }
    if( type == "APP_SYSTEM" )
    {
        const APP_SETTINGS_BASE::SYSTEM v{};
        return JSON{ { "first_run_shown", v.first_run_shown },
                     { "max_undo_items", v.max_undo_items },
                     { "file_history", TextsJSON( v.file_history ) },
                     { "units", v.units },
                     { "last_metric_units", v.last_metric_units },
                     { "last_imperial_units", v.last_imperial_units },
                     { "show_import_issues", v.show_import_issues } };
    }
    if( type == "PLUGINS" )
    {
        const APP_SETTINGS_BASE::PLUGINS v{};
        JSON                             actions = JSON::array();

        for( const auto& [name, shown] : v.actions )
            actions.push_back( JSON::array( { UnitsOf( name ), shown } ) );

        return JSON{ { "actions", actions } };
    }
    if( type == "APPEARANCE" )
    {
        const COMMON_SETTINGS::APPEARANCE v{};
        return JSON{ { "show_scrollbars", v.show_scrollbars },
                     { "canvas_scale", Bits( v.canvas_scale ) },
                     { "icon_theme", static_cast<int>( v.icon_theme ) },
                     { "app_theme", static_cast<int>( v.app_theme ) },
                     { "use_icons_in_menus", v.use_icons_in_menus },
                     { "apply_icon_scale_to_fonts", v.apply_icon_scale_to_fonts },
                     { "hicontrast_dimming_factor", Bits( v.hicontrast_dimming_factor ) },
                     { "text_editor_zoom", v.text_editor_zoom },
                     { "toolbar_icon_size", v.toolbar_icon_size },
                     { "grid_striping", v.grid_striping },
                     { "use_custom_cursors", v.use_custom_cursors },
                     { "zoom_correction_factor", Bits( v.zoom_correction_factor ) } };
    }
    if( type == "AUTO_BACKUP" )
    {
        const COMMON_SETTINGS::AUTO_BACKUP v{};
        return JSON{ { "enabled", v.enabled },
                     { "format", static_cast<int>( v.format ) },
                     { "location", static_cast<int>( v.location ) },
                     { "backup_on_autosave", v.backup_on_autosave },
                     { "limit_total_files", v.limit_total_files },
                     { "limit_daily_files", v.limit_daily_files },
                     { "min_interval", v.min_interval },
                     { "limit_total_size", v.limit_total_size } };
    }
    if( type == "ENVIRONMENT" )
    {
        const COMMON_SETTINGS::ENVIRONMENT v{};
        JSON                               vars = JSON::array();

        for( const auto& [name, item] : v.vars )
            vars.push_back( JSON::array( { UnitsOf( name ), EnvState( item ) } ) );

        return JSON{ { "vars", vars } };
    }
    if( type == "INPUT" )
    {
        const COMMON_SETTINGS::INPUT v{};
        return JSON{ { "focus_follow_sch_pcb", v.focus_follow_sch_pcb },
                     { "auto_pan", v.auto_pan },
                     { "auto_pan_acceleration", v.auto_pan_acceleration },
                     { "center_on_zoom", v.center_on_zoom },
                     { "immediate_actions", v.immediate_actions },
                     { "warp_mouse_on_move", v.warp_mouse_on_move },
                     { "horizontal_pan", v.horizontal_pan },
                     { "hotkey_feedback", v.hotkey_feedback },
                     { "zoom_acceleration", v.zoom_acceleration },
                     { "zoom_speed", v.zoom_speed },
                     { "zoom_speed_auto", v.zoom_speed_auto },
                     { "touchpad_mode", static_cast<int>( v.touchpad_mode ) },
                     { "scroll_modifier_zoom", v.scroll_modifier_zoom },
                     { "scroll_modifier_pan_h", v.scroll_modifier_pan_h },
                     { "scroll_modifier_pan_v", v.scroll_modifier_pan_v },
                     { "motion_pan_modifier", v.motion_pan_modifier },
                     { "drag_left", static_cast<int>( v.drag_left ) },
                     { "drag_middle", static_cast<int>( v.drag_middle ) },
                     { "drag_right", static_cast<int>( v.drag_right ) },
                     { "reverse_scroll_zoom", v.reverse_scroll_zoom },
                     { "reverse_scroll_pan_h", v.reverse_scroll_pan_h } };
    }
    if( type == "SPACEMOUSE" )
    {
        const COMMON_SETTINGS::SPACEMOUSE v{};
        return JSON{ { "rotate_speed", v.rotate_speed },     { "pan_speed", v.pan_speed },
                     { "reverse_rotate", v.reverse_rotate }, { "reverse_pan_x", v.reverse_pan_x },
                     { "reverse_pan_y", v.reverse_pan_y },   { "reverse_zoom", v.reverse_zoom } };
    }
    if( type == "COMMON_GRAPHICS" )
    {
        const COMMON_SETTINGS::GRAPHICS v{};
        return JSON{ { "canvas_type", v.canvas_type }, { "aa_mode", v.aa_mode } };
    }
    if( type == "SESSION" )
    {
        const COMMON_SETTINGS::SESSION v{};
        return JSON{ { "remember_open_files", v.remember_open_files },
                     { "pinned_symbol_libs", TextsJSON( v.pinned_symbol_libs ) },
                     { "pinned_fp_libs", TextsJSON( v.pinned_fp_libs ) },
                     { "pinned_design_block_libs", TextsJSON( v.pinned_design_block_libs ) } };
    }
    if( type == "COMMON_SYSTEM" )
    {
        const COMMON_SETTINGS::SYSTEM v{};
        return JSON{ { "local_history_debounce", v.local_history_debounce },
                     { "text_editor", UnitsOf( v.text_editor ) },
                     { "file_explorer", UnitsOf( v.file_explorer ) },
                     { "file_history_size", v.file_history_size },
                     { "language", UnitsOf( v.language ) },
                     { "pdf_viewer_name", UnitsOf( v.pdf_viewer_name ) },
                     { "use_system_pdf_viewer", v.use_system_pdf_viewer },
                     { "working_dir", UnitsOf( v.working_dir ) },
                     { "clear_3d_cache_interval", v.clear_3d_cache_interval } };
    }
    if( type == "DO_NOT_SHOW_AGAIN" )
    {
        const COMMON_SETTINGS::DO_NOT_SHOW_AGAIN v{};
        return JSON{ { "zone_fill_warning", v.zone_fill_warning },
                     { "env_var_overwrite_warning", v.env_var_overwrite_warning },
                     { "scaled_3d_models_warning", v.scaled_3d_models_warning },
                     { "data_collection_prompt", v.data_collection_prompt },
                     { "update_check_prompt", v.update_check_prompt },
                     { "migrate_wrl_prompt", v.migrate_wrl_prompt } };
    }
    if( type == "EMBED_FILE_DEFAULTS" )
    {
        const COMMON_SETTINGS::EMBED_FILE_DEFAULTS v{};
        return JSON{ { "datasheet", v.datasheet },
                     { "drawing_sheet", v.drawing_sheet },
                     { "model_3d", v.model_3d },
                     { "sim_model", v.sim_model } };
    }
    if( type == "RELATIVE_PATH_DEFAULTS" )
    {
        const COMMON_SETTINGS::RELATIVE_PATH_DEFAULTS v{};
        return JSON{ { "drawing_sheet", v.drawing_sheet },
                     { "jobset_destination", v.jobset_destination } };
    }
    if( type == "PACKAGE_MANAGER" )
    {
        const COMMON_SETTINGS::PACKAGE_MANAGER v{};
        return JSON{ { "sash_pos", v.sash_pos } };
    }
    if( type == "GIT_REPOSITORY" )
    {
        const COMMON_SETTINGS::GIT_REPOSITORY v{};
        return GitRepositoryJSON( v );
    }
    if( type == "GIT" )
    {
        const COMMON_SETTINGS::GIT v{};
        JSON                       repositories = JSON::array();

        for( const COMMON_SETTINGS::GIT_REPOSITORY& repo : v.repositories )
            repositories.push_back( GitRepositoryJSON( repo ) );

        return JSON{ { "repositories", repositories },
                     { "enableGit", v.enableGit },
                     { "updatInterval", v.updatInterval },
                     { "useDefaultAuthor", v.useDefaultAuthor },
                     { "authorName", UnitsOf( v.authorName ) },
                     { "authorEmail", UnitsOf( v.authorEmail ) },
                     { "showContributorAvatars", v.showContributorAvatars } };
    }
    if( type == "API" )
    {
        const COMMON_SETTINGS::API v{};
        return JSON{ { "python_interpreter", UnitsOf( v.python_interpreter ) },
                     { "enable_server", v.enable_server } };
    }
    if( type == "LIB_OVERRIDE" )
    {
        const LIB_OVERRIDE v{};
        return LibOverrideJSON( v );
    }
    Fail( "unknown type" );
}

JSON Run( const JSON& aInput )
{
    if( !aInput.contains( "op" ) || !aInput.at( "op" ).is_string() )
        Fail( "expected string: op" );

    const std::string op = aInput.at( "op" ).get<std::string>();
    g_destroyed.clear();
    g_constructed.clear();

    if( op == "env_var_item" )
        return RunEnv( aInput );
    if( op == "json_settings" )
        return RunJsonSettings( aInput );
    if( op == "json_settings_construct" )
        return RunJsonSettingsConstruct( aInput );
    if( op == "internals" )
        return RunInternals( aInput );
    if( op == "color_map_param" )
        return RunColorMapParam( aInput );
    if( op == "app_settings" )
        return RunAppSettings( aInput );
    if( op == "color_settings" )
        return RunColorSettings( aInput );
    if( op == "common_settings" )
        return RunCommonSettings( aInput );
    if( op == "nested_settings" )
        return RunNestedSettings( aInput );
    if( op == "constants" )
        return RunConstants( aInput );
    if( op == "value_init" )
        return RunValueInit( aInput );
    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterIncludeSettingsP001( REGISTRY& aRegistry )
{
    aRegistry.Add( SETTINGS_UNIT,
                   "include/settings/app_settings.h, color_settings.h, common_settings.h, "
                   "cvpcb_settings.h, environment.h, json_settings.h, json_settings_internals.h, "
                   "kicad_settings.h, nested_settings.h",
                   Run );
}
} // namespace oracle
