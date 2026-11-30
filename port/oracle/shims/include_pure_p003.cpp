// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.application.pure.p003: the pinned include/ headers
// frame_type.h, gal_display_options_common.h, gr_basic.h, hash_eda.h, hashtables.h,
// hotkeys_basic.h, i18n_utility.h, id.h, import_export.h, increment.h, item_realignment.h,
// json_common.h, json_conversions.h, json_schema_validator.h and ki_any.h, included unchanged.
//
// - "constants": every enumerator, constant and macro of the headers (the visibility and _HKI
//   macros stringised as the preprocessor expands them; the COMPILING_DLL branch comes from
//   reference/include_pure_p003_char_traits.cpp), bad_any_cast::what(), typeid( void ),
//   any::is_valid_any_cast and is_in_place_type_v over a fixed list of types.
// - "enum": static_cast of an int to FRAME_T, main_id, HASH_FLAGS, GRLineStypeType or
//   HOTKEY_ACTION_TYPE (unscoped, no fixed underlying type: a value outside the enumeration's
//   values is undefined and refused before the cast), read back with the enumerators it equals.
// - "drawmode": GR_DRAWMODE's inline operator~, operator| and operator& (and the cast) on
//   arbitrary unsigned values (the underlying type is unsigned int, so every value is defined).
// - "hashtables": KiHashCombine, fnv_1a, iequal_to and a KEYWORD_MAP (C strings from hex
//   bytes; an embedded NUL ends the C string).
// - "increment": a default-constructed STRING_INCREMENTER, its inline setters and copies; the
//   private members are read through member pointers formed by explicit instantiation (which
//   ignores access checking), so no header is altered.
// - "realign": ITEM_REALIGNER_BASE::TRANSFORM default- and value-initialised, assigned and
//   copied, and GetTransform called through ITEM_REALIGNER_BASE& on a recording subclass.
// - "defaults": the default arguments of gr_basic.h and hotkeys_basic.h, observed by
//   reference/include_pure_p003_defaults.cpp.
// - "char_traits": json_common.h's libc++ std::char_traits<wxUniChar>, driven by
//   reference/include_pure_p003_char_traits.cpp.
// - "any": a program over slots of std::optional<ki::any> holding int, double,
//   std::vector<int> and three recording types whose constructors, copies, moves and
//   destructors log events (SMALL fits ki::any's buffer with a noexcept move; BIG is too large;
//   THROWING_MOVE's move constructor is not noexcept). A poisoned recording object throws from
//   its copy constructor (THROWING_MOVE also from its move constructor). "module" makes an int,
//   double or std::vector<int> any in reference/include_pure_p003_any_module.cpp, whose
//   Manager<T>::m_manage_fn instantiations are distinct from this file's (a harness construct
//   standing for a shared library), so any_cast<T> here accepts it only by its type's
//   hash_code; "same_manager" compares two slots' private m_manager (read from the object
//   representation, as ki::any has no accessor). The module's "probe" object is its own
//   anonymous-namespace Probe, a distinct type with the same mangled name (so the same
//   hash_code) as this file's Probe; the "probe" pointer cast reports only whether
//   any_cast<Probe> returns nullptr, never reading through the pointer (which would read the
//   module's object through another type: undefined).
// - "schema_validator": the genuine pinned JSON_SCHEMA_VALIDATOR( const nlohmann::json& ) and
//   Validate (common/json_schema_validator.cpp, json-schema-validator-reference) with the
//   header's default aInitialUri and a recording error handler, then the defaulted destructor.
//   The Rust port defers the constructor to common.application.ui.p024.
//
// Doubles and 64-bit size_t values are 16 lower-case hex digits; byte strings are hex.
#include "registry.h"
#include "reference/include_pure_p003_input.h"
#include "reference/include_pure_p003_probe.h"
#include "reference/include_pure_p003_any_module.h"
#include <frame_type.h>
#include <gal_display_options_common.h>
#include <gr_basic.h>
#include <hash_eda.h>
#include <hashtables.h>
#include <hotkeys_basic.h>
#include <i18n_utility.h>
#include <id.h>
#include <import_export.h>
#include <increment.h>
#include <item_realignment.h>
#include <json_common.h>
#include <json_conversions.h>
#include <json_schema_validator.h>
#include <ki_any.h>
#include <cstring>
#include <deque>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#define INCLUDE_PURE_P003_STR( x ) #x
#define INCLUDE_PURE_P003_XSTR( x ) INCLUDE_PURE_P003_STR( x )

// STRING_INCREMENTER's private members, through member pointers named in explicit
// instantiations ([temp.spec]: the usual access checking rules do not apply to names used to
// specify explicit instantiations).
template <typename TAG, typename TAG::TYPE MEMBER>
struct INCLUDE_PURE_P003_ROB
{
    friend typename TAG::TYPE get( TAG ) { return MEMBER; }
};

struct INCLUDE_PURE_P003_SKIP
{
    using TYPE = bool STRING_INCREMENTER::*;
    friend TYPE get( INCLUDE_PURE_P003_SKIP );
};

struct INCLUDE_PURE_P003_MAX
{
    using TYPE = int STRING_INCREMENTER::*;
    friend TYPE get( INCLUDE_PURE_P003_MAX );
};

template struct INCLUDE_PURE_P003_ROB<INCLUDE_PURE_P003_SKIP, &STRING_INCREMENTER::m_SkipIOSQXZ>;
template struct INCLUDE_PURE_P003_ROB<INCLUDE_PURE_P003_MAX, &STRING_INCREMENTER::m_AlphabeticMaxIndex>;


// The ki::any recording types. Named namespace so typeid names carry no '*'.
namespace include_pure_p003
{
using nlohmann::json;

/// The running case's event log (the adapter runs one case at a time).
json* g_events = nullptr;


void event( const char* aType, const char* aWhat, const json& aState )
{
    if( g_events )
        g_events->push_back( json::array( { aType, aWhat, aState } ) );
}


struct POISONED : std::runtime_error
{
    using std::runtime_error::runtime_error;
};


#define INCLUDE_PURE_P003_COUNTERS                                                                 \
    int           value;                                                                           \
    unsigned char copies;                                                                          \
    unsigned char moves;                                                                           \
    unsigned char flags; /* 1: moved from, 2: poisoned */                                          \
    unsigned char pad

/// Fits ki::any's buffer (8 bytes, alignment 4) with a noexcept move: internal storage.
struct SMALL
{
    INCLUDE_PURE_P003_COUNTERS;

    SMALL( int aValue, bool aPoison ) :
            value( aValue ), copies( 0 ), moves( 0 ), flags( aPoison ? 2 : 0 ), pad( 0 )
    {
        event( "SMALL", "construct", state() );
    }

    SMALL( const SMALL& aOther ) :
            value( aOther.value ), copies( static_cast<unsigned char>( aOther.copies + 1 ) ),
            moves( aOther.moves ), flags( aOther.flags & 2 ), pad( 0 )
    {
        if( aOther.flags & 2 )
        {
            event( "SMALL", "copy_throw", aOther.state() );
            throw POISONED( "poisoned SMALL copy" );
        }

        event( "SMALL", "copy", state() );
    }

    SMALL( SMALL&& aOther ) noexcept :
            value( aOther.value ), copies( aOther.copies ),
            moves( static_cast<unsigned char>( aOther.moves + 1 ) ), flags( aOther.flags & 2 ),
            pad( 0 )
    {
        aOther.flags |= 1;
        event( "SMALL", "move", state() );
    }

    SMALL& operator=( const SMALL& ) = delete;
    SMALL& operator=( SMALL&& ) = delete;

    ~SMALL() { event( "SMALL", "destroy", state() ); }

    json state() const { return json::array( { value, copies, moves, flags } ); }
};

static_assert( sizeof( SMALL ) == 8 && alignof( SMALL ) == 4 );


/// 16 bytes: external (heap) storage.
struct BIG
{
    INCLUDE_PURE_P003_COUNTERS;
    int extra[2];

    BIG( int aValue, bool aPoison ) :
            value( aValue ), copies( 0 ), moves( 0 ), flags( aPoison ? 2 : 0 ), pad( 0 ),
            extra{ 0, 0 }
    {
        event( "BIG", "construct", state() );
    }

    BIG( std::initializer_list<int> aList, int aValue, bool aPoison ) :
            value( aValue ), copies( 0 ), moves( 0 ), flags( aPoison ? 2 : 0 ), pad( 0 ),
            extra{ static_cast<int>( aList.size() ), aList.size() ? *aList.begin() : 0 }
    {
        event( "BIG", "construct_il", state() );
    }

    BIG( const BIG& aOther ) :
            value( aOther.value ), copies( static_cast<unsigned char>( aOther.copies + 1 ) ),
            moves( aOther.moves ), flags( aOther.flags & 2 ), pad( 0 ),
            extra{ aOther.extra[0], aOther.extra[1] }
    {
        if( aOther.flags & 2 )
        {
            event( "BIG", "copy_throw", aOther.state() );
            throw POISONED( "poisoned BIG copy" );
        }

        event( "BIG", "copy", state() );
    }

    BIG( BIG&& aOther ) noexcept :
            value( aOther.value ), copies( aOther.copies ),
            moves( static_cast<unsigned char>( aOther.moves + 1 ) ), flags( aOther.flags & 2 ),
            pad( 0 ), extra{ aOther.extra[0], aOther.extra[1] }
    {
        aOther.flags |= 1;
        event( "BIG", "move", state() );
    }

    BIG& operator=( const BIG& ) = delete;
    BIG& operator=( BIG&& ) = delete;

    ~BIG() { event( "BIG", "destroy", state() ); }

    json state() const
    {
        return json::array( { value, copies, moves, flags, extra[0], extra[1] } );
    }
};

static_assert( sizeof( BIG ) == 16 );


/// Fits the buffer, but its move constructor may throw: external storage.
struct THROWING_MOVE
{
    INCLUDE_PURE_P003_COUNTERS;

    THROWING_MOVE( int aValue, bool aPoison ) :
            value( aValue ), copies( 0 ), moves( 0 ), flags( aPoison ? 2 : 0 ), pad( 0 )
    {
        event( "THROWING_MOVE", "construct", state() );
    }

    THROWING_MOVE( const THROWING_MOVE& aOther ) :
            value( aOther.value ), copies( static_cast<unsigned char>( aOther.copies + 1 ) ),
            moves( aOther.moves ), flags( aOther.flags & 2 ), pad( 0 )
    {
        if( aOther.flags & 2 )
        {
            event( "THROWING_MOVE", "copy_throw", aOther.state() );
            throw POISONED( "poisoned THROWING_MOVE copy" );
        }

        event( "THROWING_MOVE", "copy", state() );
    }

    THROWING_MOVE( THROWING_MOVE&& aOther ) noexcept( false ) :
            value( aOther.value ), copies( aOther.copies ),
            moves( static_cast<unsigned char>( aOther.moves + 1 ) ), flags( aOther.flags & 2 ),
            pad( 0 )
    {
        if( aOther.flags & 2 )
        {
            event( "THROWING_MOVE", "move_throw", aOther.state() );
            throw POISONED( "poisoned THROWING_MOVE move" );
        }

        aOther.flags |= 1;
        event( "THROWING_MOVE", "move", state() );
    }

    THROWING_MOVE& operator=( const THROWING_MOVE& ) = delete;
    THROWING_MOVE& operator=( THROWING_MOVE&& ) = delete;

    ~THROWING_MOVE() { event( "THROWING_MOVE", "destroy", state() ); }

    json state() const { return json::array( { value, copies, moves, flags } ); }
};

static_assert( sizeof( THROWING_MOVE ) == 8 );
static_assert( !std::is_nothrow_move_constructible_v<THROWING_MOVE> );
} // namespace include_pure_p003


namespace
{
using oracle::JSON;
using namespace include_pure_p003_input;
using include_pure_p003::BIG;
using include_pure_p003::SMALL;
using include_pure_p003::THROWING_MOVE;

constexpr const char* INCLUDE_PURE_UNIT = "include.application.pure.p003";

/// This translation unit's Probe: a distinct type from the second module's own
/// anonymous-namespace Probe, with the same mangled name and so the same hash_code. Only ever a
/// pointer any_cast target.
struct Probe
{
    int value;
};

/// The type a std::in_place_type_t tag names.
template <typename>
struct TAG_TYPE;

template <typename T>
struct TAG_TYPE<std::in_place_type_t<T>>
{
    using type = T;
};

#define TAG_T( tag ) typename TAG_TYPE<std::decay_t<decltype( tag )>>::type

// ---------------------------------------------------------------------------------------------
// Enumerations and constants.

struct NAMED
{
    const char* name;
    long long   value;
};


#define N( e ) { #e, static_cast<long long>( e ) }

const std::vector<NAMED> FRAME_T_NAMED = {
    N( FRAME_SCH ), N( FRAME_SCH_SYMBOL_EDITOR ), N( FRAME_SCH_VIEWER ), N( FRAME_SYMBOL_CHOOSER ),
    N( FRAME_SIMULATOR ), N( FRAME_SCH_DIFF ), N( FRAME_SYM_DIFF ), N( FRAME_PCB_EDITOR ),
    N( FRAME_FOOTPRINT_EDITOR ), N( FRAME_FOOTPRINT_CHOOSER ), N( FRAME_FOOTPRINT_VIEWER ),
    N( FRAME_FOOTPRINT_WIZARD ), N( FRAME_PCB_DISPLAY3D ), N( FRAME_FOOTPRINT_PREVIEW ),
    N( FRAME_PCB_DIFF ), N( FRAME_FOOTPRINT_DIFF ), N( FRAME_CVPCB ), N( FRAME_CVPCB_DISPLAY ),
    N( FRAME_PYTHON ), N( FRAME_GERBER ), N( FRAME_PL_EDITOR ), N( FRAME_CALC ),
    N( FRAME_MERGETOOL ), N( KIWAY_PLAYER_COUNT ), N( KICAD_MAIN_FRAME_T ), N( FRAME_T_COUNT ),
    N( PANEL_SYM_DISP_OPTIONS ), N( PANEL_SYM_EDIT_GRIDS ), N( PANEL_SYM_SNAPPING ),
    N( PANEL_SYM_EDIT_OPTIONS ), N( PANEL_SYM_COLORS ), N( PANEL_SYM_TOOLBARS ),
    N( PANEL_SCH_DISP_OPTIONS ), N( PANEL_SCH_GRIDS ), N( PANEL_SCH_SNAPPING ),
    N( PANEL_SCH_EDIT_OPTIONS ), N( PANEL_SCH_COLORS ), N( PANEL_SCH_TOOLBARS ),
    N( PANEL_SCH_FIELD_NAME_TEMPLATES ), N( PANEL_SCH_SIMULATOR ), N( PANEL_SCH_DATA_SOURCES ),
    N( PANEL_FP_DISPLAY_OPTIONS ), N( PANEL_FP_GRIDS ), N( PANEL_FP_SNAPPING ),
    N( PANEL_FP_EDIT_OPTIONS ), N( PANEL_FP_COLORS ), N( PANEL_FP_TOOLBARS ),
    N( PANEL_FP_DEFAULT_FIELDS ), N( PANEL_FP_DEFAULT_GRAPHICS_VALUES ),
    N( PANEL_FP_USER_LAYER_NAMES ), N( PANEL_FP_ORIGINS_AXES ), N( PANEL_PCB_DISPLAY_OPTS ),
    N( PANEL_PCB_GRIDS ), N( PANEL_PCB_SNAPPING ), N( PANEL_PCB_EDIT_OPTIONS ),
    N( PANEL_PCB_COLORS ), N( PANEL_PCB_TOOLBARS ), N( PANEL_PCB_ACTION_PLUGINS ),
    N( PANEL_PCB_ORIGINS_AXES ), N( PANEL_PCB_PROJECT_DEFAULTS ), N( PANEL_3DV_DISPLAY_OPTIONS ),
    N( PANEL_3DV_OPENGL ), N( PANEL_3DV_RAYTRACING ), N( PANEL_3DV_TOOLBARS ),
    N( PANEL_GBR_DISPLAY_OPTIONS ), N( PANEL_GBR_EDIT_OPTIONS ), N( PANEL_GBR_EXCELLON_OPTIONS ),
    N( PANEL_GBR_GRIDS ), N( PANEL_GBR_SNAPPING ), N( PANEL_GBR_COLORS ), N( PANEL_GBR_TOOLBARS ),
    N( PANEL_DS_DISPLAY_OPTIONS ), N( PANEL_DS_GRIDS ), N( PANEL_DS_SNAPPING ),
    N( PANEL_DS_COLORS ), N( PANEL_DS_TOOLBARS ), N( DIALOG_CONFIGUREPATHS ),
    N( DIALOG_DESIGN_BLOCK_LIBRARY_TABLE ), N( DIALOG_SCH_LIBRARY_TABLE ),
    N( DIALOG_PCB_LIBRARY_TABLE ) };

const std::vector<NAMED> MAIN_ID_NAMED = {
    N( ID_AUTO_SAVE_TIMER ), N( ID_FILE ), N( ID_FILE1 ), N( ID_FILEMAX ), N( ID_FILE_LIST_EMPTY ),
    N( ID_FILE_LIST_CLEAR ), N( ID_PREFERENCES_RESET_PANEL ), N( ID_LANGUAGE_CHOICE ),
    N( ID_LANGUAGE_DANISH ), N( ID_LANGUAGE_DEFAULT ), N( ID_LANGUAGE_ENGLISH ),
    N( ID_LANGUAGE_FRENCH ), N( ID_LANGUAGE_FINNISH ), N( ID_LANGUAGE_HEBREW ),
    N( ID_LANGUAGE_SPANISH ), N( ID_LANGUAGE_SPANISH_MEXICAN ), N( ID_LANGUAGE_GERMAN ),
    N( ID_LANGUAGE_GREEK ), N( ID_LANGUAGE_NORWEGIAN ), N( ID_LANGUAGE_RUSSIAN ),
    N( ID_LANGUAGE_PORTUGUESE ), N( ID_LANGUAGE_PORTUGUESE_BRAZILIAN ), N( ID_LANGUAGE_TURKISH ),
    N( ID_LANGUAGE_INDONESIAN ), N( ID_LANGUAGE_ITALIAN ), N( ID_LANGUAGE_SLOVENIAN ),
    N( ID_LANGUAGE_SLOVAK ), N( ID_LANGUAGE_HUNGARIAN ), N( ID_LANGUAGE_POLISH ),
    N( ID_LANGUAGE_CZECH ), N( ID_LANGUAGE_KOREAN ), N( ID_LANGUAGE_CATALAN ),
    N( ID_LANGUAGE_CHINESE_SIMPLIFIED ), N( ID_LANGUAGE_CHINESE_TRADITIONAL ),
    N( ID_LANGUAGE_DUTCH ), N( ID_LANGUAGE_JAPANESE ), N( ID_LANGUAGE_BULGARIAN ),
    N( ID_LANGUAGE_LATVIAN ), N( ID_LANGUAGE_LITHUANIAN ), N( ID_LANGUAGE_VIETNAMESE ),
    N( ID_LANGUAGE_SERBIAN ), N( ID_LANGUAGE_THAI ), N( ID_LANGUAGE_SWEDISH ),
    N( ID_LANGUAGE_UKRAINIAN ), N( ID_LANGUAGE_ARABIC ), N( ID_LANGUAGE_ESTONIAN ),
    N( ID_LANGUAGE_FARSI ), N( ID_LANGUAGE_CROATIAN ), N( ID_LANGUAGE_ROMANIAN ),
    N( ID_LANGUAGE_NORWEGIAN_BOKMAL ), N( ID_LANGUAGE_TAMIL ), N( ID_LANGUAGE_TELUGU ),
    N( ID_LANGUAGE_HINDI ), N( ID_LANGUAGE_GEORGIAN ), N( ID_LANGUAGE_LAOTHIAN ),
    N( ID_LANGUAGE_CHOICE_END ), N( ID_ON_ZOOM_SELECT ), N( ID_ON_GRID_SELECT ),
    N( ID_ON_OVERRIDE_LOCKS ), N( ID_ON_LAYER_SELECT ), N( ID_POPUP_ZOOM_LEVEL_START ),
    N( ID_POPUP_ZOOM_LEVEL_END ), N( ID_POPUP_GRID_START ), N( ID_POPUP_GRID_END ),
    N( ID_EDA_SOCKET_EVENT_SERV ), N( ID_EDA_SOCKET_EVENT ), N( ID_KICAD_MANAGER_START ),
    N( ID_KICAD_MANAGER_END ), N( ID_KICAD_3D_VIEWER_START ), N( ID_KICAD_3D_VIEWER_END ),
    N( ID_KICAD_PANEL_PREV_MODEL_START ), N( ID_KICAD_PANEL_PREV_MODEL_END ),
    N( ID_POPUP_MENU_START ), N( ID_POPUP_MENU_END ), N( ID_END_LIST ) };

const std::vector<NAMED> HASH_FLAGS_NAMED = {
    N( HASH_POS ), N( RELATIVE_TO_PARENT_COORDS ), N( RELATIVE_TO_SHAPE_POS ), N( HASH_ROT ),
    N( HASH_LAYER ), N( HASH_NET ), N( HASH_REF ), N( HASH_VALUE ), N( HASH_ALL ) };

const std::vector<NAMED> GR_LINE_STYLE_NAMED = {
    N( GR_SOLID_LINE ), N( GR_DOTTED_LINE ), N( GR_DASHED_LINE ) };

const std::vector<NAMED> HOTKEY_ACTION_TYPE_NAMED = { N( IS_HOTKEY ), N( IS_COMMENT ) };

const std::vector<NAMED> GR_DRAWMODE_NAMED = {
    N( GR_OR ), N( GR_XOR ), N( GR_AND ), N( GR_NXOR ), N( GR_INVERT ), N( GR_ALLOW_HIGHCONTRAST ),
    N( GR_COPY ), N( GR_HIGHLIGHT ) };

#undef N


JSON namedObject( const std::vector<NAMED>& aNamed )
{
    JSON out = JSON::object();

    for( const NAMED& n : aNamed )
        out[n.name] = n.value;

    return out;
}


JSON wideUnits( const wxString& aText )
{
    JSON out = JSON::array();

    for( wchar_t c : aText.ToStdWstring() )
        out.push_back( static_cast<long long>( c ) );

    return out;
}


JSON constants()
{
    JSON macros = {
        { "APIEXPORT", INCLUDE_PURE_P003_XSTR( APIEXPORT ) },
        { "APIIMPORT", INCLUDE_PURE_P003_XSTR( APIIMPORT ) },
        { "APILOCAL", INCLUDE_PURE_P003_XSTR( APILOCAL ) },
        { "APIVISIBLE", INCLUDE_PURE_P003_XSTR( APIVISIBLE ) },
        { "KIFACE_API", INCLUDE_PURE_P003_XSTR( KIFACE_API ) },
        { "KIFACE_LOCAL", INCLUDE_PURE_P003_XSTR( KIFACE_LOCAL ) },
        { "_HKI(\"Eeschema\")", INCLUDE_PURE_P003_XSTR( _HKI( "Eeschema" ) ) },
        { "EESCHEMA_HOTKEY_NAME", INCLUDE_PURE_P003_XSTR( EESCHEMA_HOTKEY_NAME ) },
        { "PCBNEW_HOTKEY_NAME", INCLUDE_PURE_P003_XSTR( PCBNEW_HOTKEY_NAME ) } };

    JSON validCast = {
        { "int", ki::any::is_valid_any_cast<int>() },
        { "int&", ki::any::is_valid_any_cast<int&>() },
        { "const int&", ki::any::is_valid_any_cast<const int&>() },
        { "int&&", ki::any::is_valid_any_cast<int&&>() },
        { "SMALL", ki::any::is_valid_any_cast<SMALL>() },
        { "std::unique_ptr<int>", ki::any::is_valid_any_cast<std::unique_ptr<int>>() },
        { "std::unique_ptr<int>&", ki::any::is_valid_any_cast<std::unique_ptr<int>&>() },
        { "const std::unique_ptr<int>&",
          ki::any::is_valid_any_cast<const std::unique_ptr<int>&>() } };

    JSON inPlace = {
        { "int", ki::is_in_place_type_v<int> },
        { "std::in_place_type_t<int>", ki::is_in_place_type_v<std::in_place_type_t<int>> },
        { "const std::in_place_type_t<int>",
          ki::is_in_place_type_v<const std::in_place_type_t<int>> },
        { "std::in_place_type_t<SMALL>", ki::is_in_place_type_v<std::in_place_type_t<SMALL>> },
        { "std::in_place_t", ki::is_in_place_type_v<std::in_place_t> } };

#if defined( _LIBCPP_VERSION )
    const bool libcpp = true;
#else
    const bool libcpp = false;
#endif

    return JSON{
        { "frame_t", namedObject( FRAME_T_NAMED ) },
        { "main_id", namedObject( MAIN_ID_NAMED ) },
        { "id_macros",
          { { "ROOM_FOR_KICADMANAGER", ROOM_FOR_KICADMANAGER },
            { "ROOM_FOR_3D_VIEWER", ROOM_FOR_3D_VIEWER },
            { "ROOM_FOR_PANEL_PREV_MODEL", ROOM_FOR_PANEL_PREV_MODEL },
            { "DEFAULT_FILE_HISTORY_SIZE", DEFAULT_FILE_HISTORY_SIZE },
            { "MAX_FILE_HISTORY_SIZE", MAX_FILE_HISTORY_SIZE },
            { "wxID_HIGHEST", wxID_HIGHEST } } },
        { "hash_flags", namedObject( HASH_FLAGS_NAMED ) },
        { "gr_drawmode", namedObject( GR_DRAWMODE_NAMED ) },
        { "gr_line_style", namedObject( GR_LINE_STYLE_NAMED ) },
        { "hotkey_action_type", namedObject( HOTKEY_ACTION_TYPE_NAMED ) },
        { "hotkeys",
          { { "EESCHEMA_HOTKEY_NAME", wideUnits( EESCHEMA_HOTKEY_NAME ) },
            { "PCBNEW_HOTKEY_NAME", wideUnits( PCBNEW_HOTKEY_NAME ) },
            { "PSEUDO_WXK_CLICK", PSEUDO_WXK_CLICK },
            { "PSEUDO_WXK_DBLCLICK", PSEUDO_WXK_DBLCLICK },
            { "PSEUDO_WXK_WHEEL", PSEUDO_WXK_WHEEL },
            { "_HKI(\"Eeschema\")", wideUnits( _HKI( "Eeschema" ) ) },
            { "wxPENSTYLE_SOLID", static_cast<int>( wxPENSTYLE_SOLID ) } } },
        { "macros", macros },
        { "dll_macros", IncludePureP003DllMacros() },
        { "json",
          { { "ALLOW_EXCEPTIONS", ALLOW_EXCEPTIONS },
            { "IGNORE_COMMENTS", IGNORE_COMMENTS },
            { "libcpp_char_traits", libcpp },
            { "export_stub", JSON_COMMON_EXPORT_STUB().dump() } } },
        { "ki_any",
          { { "bad_any_cast", ki::bad_any_cast().what() },
            { "void_name", typeid( void ).name() },
            { "void_hash", hex64( typeid( void ).hash_code() ) },
            { "is_valid_any_cast", validCast },
            { "is_in_place_type", inPlace } } } };
}


/// The values of an unscoped enumeration without a fixed underlying type, [aMin, aMax].
template <typename ENUM>
JSON castEnum( int aValue, int aMin, int aMax, const std::vector<NAMED>& aNamed )
{
    if( aValue < aMin || aValue > aMax )
        refuse( UNDEFINED );

    const ENUM e = static_cast<ENUM>( aValue );
    JSON       names = JSON::array();

    for( const NAMED& n : aNamed )
        if( static_cast<long long>( e ) == n.value )
            names.push_back( n.name );

    return JSON{ { "value", static_cast<int>( e ) }, { "names", names } };
}


JSON runEnum( const JSON& aInput )
{
    checkKeys( aInput, { "op", "enum", "value" } );
    const std::string name = readString( aInput.at( "enum" ) );
    const int         value = readInt( aInput.at( "value" ) );

    // Enumerators 0..77: values 0..127.
    if( name == "FRAME_T" )
        return castEnum<FRAME_T>( value, 0, 127, FRAME_T_NAMED );

    // Enumerators 5999..10558: values 0..16383.
    if( name == "main_id" )
        return castEnum<main_id>( value, 0, 16383, MAIN_ID_NAMED );

    // Enumerators 1..255: values 0..255.
    if( name == "HASH_FLAGS" )
        return castEnum<HASH_FLAGS>( value, 0, 255, HASH_FLAGS_NAMED );

    // Enumerators 0..3: values 0..3.
    if( name == "GRLineStypeType" )
        return castEnum<GRLineStypeType>( value, 0, 3, GR_LINE_STYLE_NAMED );

    // Enumerators 0..1: values 0..1.
    if( name == "HOTKEY_ACTION_TYPE" )
        return castEnum<HOTKEY_ACTION_TYPE>( value, 0, 1, HOTKEY_ACTION_TYPE_NAMED );

    refuse( "unknown enumeration" );
}


// ---------------------------------------------------------------------------------------------
// GR_DRAWMODE.

JSON runDrawMode( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    JSON results = JSON::array();

    for( const JSON& raw : readList( aInput.at( "steps" ) ) )
    {
        const JSON&       step = object( raw );
        const std::string op = readOp( step );

        if( op == "cast" )
        {
            checkKeys( step, { "op", "a" } );
            const GR_DRAWMODE a = static_cast<GR_DRAWMODE>( readUnsigned( step.at( "a" ) ) );
            results.push_back( static_cast<unsigned int>( a ) );
        }
        else if( op == "not" )
        {
            checkKeys( step, { "op", "a" } );
            const GR_DRAWMODE a = static_cast<GR_DRAWMODE>( readUnsigned( step.at( "a" ) ) );
            results.push_back( static_cast<unsigned int>( ~a ) );
        }
        else if( op == "or" || op == "and" )
        {
            checkKeys( step, { "op", "a", "b" } );
            const GR_DRAWMODE a = static_cast<GR_DRAWMODE>( readUnsigned( step.at( "a" ) ) );
            const GR_DRAWMODE b = static_cast<GR_DRAWMODE>( readUnsigned( step.at( "b" ) ) );
            results.push_back( static_cast<unsigned int>( op == "or" ? ( a | b ) : ( a & b ) ) );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return results;
}


// ---------------------------------------------------------------------------------------------
// hashtables.h.

JSON runHashtables( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    // The map stores pointers into these strings, which outlive it.
    std::deque<std::string> keys;
    KEYWORD_MAP             map;
    JSON                    results = JSON::array();

    auto key = [&]( const JSON& aStep ) -> const char*
    {
        keys.push_back( readBytes( field( aStep, "key" ) ) );
        return keys.back().c_str();
    };

    for( const JSON& raw : readList( aInput.at( "steps" ) ) )
    {
        const JSON&       step = object( raw );
        const std::string op = readOp( step );

        if( op == "combine" )
        {
            checkKeys( step, { "op", "seed", "value" } );
            const uint64_t seed = readHex64( step.at( "seed" ) );
            const uint64_t value = readHex64( step.at( "value" ) );
            results.push_back( hex64( KiHashCombine( seed, value ) ) );
        }
        else if( op == "fnv" )
        {
            checkKeys( step, { "op", "s" } );
            const std::string s = readBytes( step.at( "s" ) );
            results.push_back( hex64( fnv_1a()( s.c_str() ) ) );
        }
        else if( op == "equal" )
        {
            checkKeys( step, { "op", "x", "y" } );
            const std::string x = readBytes( step.at( "x" ) );
            const std::string y = readBytes( step.at( "y" ) );
            results.push_back( iequal_to()( x.c_str(), y.c_str() ) );
        }
        else if( op == "emplace" )
        {
            checkKeys( step, { "op", "key", "value" } );
            const char* k = key( step );
            const int   value = readInt( step.at( "value" ) );
            auto [it, inserted] = map.emplace( k, value );
            results.push_back( JSON::array( { inserted, it->second } ) );
        }
        else if( op == "find" )
        {
            checkKeys( step, { "op", "key" } );
            auto it = map.find( key( step ) );
            results.push_back( it == map.end() ? JSON() : JSON( it->second ) );
        }
        else if( op == "count" )
        {
            checkKeys( step, { "op", "key" } );
            results.push_back( map.count( key( step ) ) );
        }
        else if( op == "erase" )
        {
            checkKeys( step, { "op", "key" } );
            results.push_back( map.erase( key( step ) ) );
        }
        else if( op == "size" )
        {
            checkKeys( step, { "op" } );
            results.push_back( map.size() );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return results;
}


// ---------------------------------------------------------------------------------------------
// increment.h.

JSON incrementer( const STRING_INCREMENTER& aInc )
{
    return JSON::array( { aInc.*get( INCLUDE_PURE_P003_SKIP() ),
                          aInc.*get( INCLUDE_PURE_P003_MAX() ) } );
}


JSON runIncrement( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    STRING_INCREMENTER inc;
    const STRING_INCREMENTER valueInit{};
    JSON                     results = JSON::array();

    for( const JSON& raw : readList( aInput.at( "steps" ) ) )
    {
        const JSON&       step = object( raw );
        const std::string op = readOp( step );

        if( op == "set_skip" )
        {
            checkKeys( step, { "op", "value" } );
            inc.SetSkipIOSQXZ( readBool( step.at( "value" ) ) );
            results.push_back( nullptr );
        }
        else if( op == "set_max" )
        {
            checkKeys( step, { "op", "value" } );
            inc.SetAlphabeticMaxIndex( readInt( step.at( "value" ) ) );
            results.push_back( nullptr );
        }
        else if( op == "read" )
        {
            checkKeys( step, { "op" } );
            results.push_back( incrementer( inc ) );
        }
        else if( op == "copy" )
        {
            checkKeys( step, { "op" } );
            const STRING_INCREMENTER copy = inc;
            results.push_back( incrementer( copy ) );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "initial", incrementer( STRING_INCREMENTER() ) },
                 { "value_init", incrementer( valueInit ) },
                 { "steps", results } };
}


// ---------------------------------------------------------------------------------------------
// item_realignment.h.

using TRANSFORM = ITEM_REALIGNER_BASE::TRANSFORM;


JSON transform( const TRANSFORM& aT )
{
    return JSON::array( { bits( aT.m_Rotation.AsDegrees() ), aT.m_Translation.x,
                          aT.m_Translation.y } );
}


std::vector<VECTOR2I> readPoints( const JSON& aValue )
{
    std::vector<VECTOR2I> out;

    for( const JSON& p : readList( aValue ) )
    {
        const JSON& xy = array( p );

        if( xy.size() != 2 )
            refuse( "expected two components" );

        const int x = readInt( xy[0] );
        const int y = readInt( xy[1] );
        out.emplace_back( x, y );
    }

    return out;
}


TRANSFORM readTransform( const JSON& aValue )
{
    const JSON& t = array( aValue );

    if( t.size() != 3 )
        refuse( "expected three components" );

    const double degrees = decodeBits( t[0] );
    const int    x = readInt( t[1] );
    const int    y = readInt( t[2] );
    return TRANSFORM{ EDA_ANGLE( degrees, DEGREES_T ), VECTOR2I( x, y ) };
}


/// An ITEM_REALIGNER_BASE whose GetTransform records its arguments and returns the scripted
/// reply.
class TEST_REALIGNER : public ITEM_REALIGNER_BASE
{
public:
    std::optional<TRANSFORM> GetTransform( const std::vector<VECTOR2I>& aPtsA,
                                           const std::vector<VECTOR2I>& aPtsB ) const override
    {
        JSON a = JSON::array();
        JSON b = JSON::array();

        for( const VECTOR2I& p : aPtsA )
            a.push_back( JSON::array( { p.x, p.y } ) );

        for( const VECTOR2I& p : aPtsB )
            b.push_back( JSON::array( { p.x, p.y } ) );

        m_calls.push_back( JSON::array( { "GetTransform", a, b } ) );
        return m_reply;
    }

    mutable JSON             m_calls = JSON::array();
    std::optional<TRANSFORM> m_reply;
};


JSON runRealign( const JSON& aInput )
{
    checkKeys( aInput, { "op", "steps" } );
    const TRANSFORM defaulted;
    const TRANSFORM valueInit{};
    TRANSFORM       t;
    TEST_REALIGNER  realigner;
    JSON            results = JSON::array();

    for( const JSON& raw : readList( aInput.at( "steps" ) ) )
    {
        const JSON&       step = object( raw );
        const std::string op = readOp( step );

        if( op == "assign" )
        {
            checkKeys( step, { "op", "transform" } );
            t = readTransform( step.at( "transform" ) );
            results.push_back( nullptr );
        }
        else if( op == "read" )
        {
            checkKeys( step, { "op" } );
            results.push_back( transform( t ) );
        }
        else if( op == "get_transform" )
        {
            checkKeys( step, { "op", "a", "b", "reply" } );
            const std::vector<VECTOR2I> a = readPoints( step.at( "a" ) );
            const std::vector<VECTOR2I> b = readPoints( step.at( "b" ) );
            const JSON&                 reply = step.at( "reply" );

            if( reply.is_null() )
                realigner.m_reply.reset();
            else
                realigner.m_reply = readTransform( reply );

            const ITEM_REALIGNER_BASE&     base = realigner;
            const std::optional<TRANSFORM> result = base.GetTransform( a, b );

            if( result )
                t = *result;

            results.push_back( result ? transform( *result ) : JSON() );
        }
        else
        {
            refuse( "unknown operation" );
        }
    }

    return JSON{ { "default", transform( defaulted ) },
                 { "value_init", transform( valueInit ) },
                 { "steps", results },
                 { "calls", realigner.m_calls } };
}


// ---------------------------------------------------------------------------------------------
// ki_any.h.

constexpr int    MAX_SLOTS = 8;
constexpr size_t MAX_VECTOR = 64;
using SLOTS = std::vector<std::optional<ki::any>>;

const char* const DISENGAGED = "disengaged";


std::vector<int> readVector( const JSON& aValue )
{
    std::vector<int> v = readInts( aValue );

    if( v.size() > MAX_VECTOR )
        refuse( "list too long" );

    return v;
}


JSON intsJson( const std::vector<int>& aValues )
{
    JSON out = JSON::array();

    for( int v : aValues )
        out.push_back( v );

    return out;
}


JSON thrown( const char* aKind, const char* aWhat )
{
    return JSON{ { "thrown", aKind }, { "what", aWhat } };
}


/// Run aBody, turning the exceptions a ki::any operation can throw into results.
template <typename BODY>
JSON guarded( BODY&& aBody )
{
    try
    {
        return aBody();
    }
    catch( const ki::bad_any_cast& e )
    {
        return thrown( "bad_any_cast", e.what() );
    }
    catch( const include_pure_p003::POISONED& e )
    {
        return thrown( "poisoned", e.what() );
    }
}


JSON stateOf( const int& v )
{
    return v;
}


JSON stateOf( const double& v )
{
    return bits( v );
}


JSON stateOf( const std::vector<int>& v )
{
    return intsJson( v );
}


JSON stateOf( const SMALL& v )
{
    return v.state();
}


JSON stateOf( const BIG& v )
{
    return v.state();
}


JSON stateOf( const THROWING_MOVE& v )
{
    return v.state();
}


bool recordType( const std::string& aType )
{
    return aType == "SMALL" || aType == "BIG" || aType == "THROWING_MOVE";
}


/// Construct a local object of aType from aArgs (the "value" form) and pass it to aUse as an
/// lvalue (aRvalue false) or an xvalue; the local is destroyed when aUse returns.
template <typename USE>
JSON withLocal( const std::string& aType, const JSON& aArgs, bool aRvalue, USE&& aUse )
{
    const JSON& args = object( aArgs );

    auto pass = [&]( auto& aLocal ) -> JSON
    {
        if( aRvalue )
            return aUse( std::move( aLocal ) );

        return aUse( aLocal );
    };

    if( aType == "int" )
    {
        checkKeys( args, { "value" } );
        int local = readInt( args.at( "value" ) );
        return pass( local );
    }

    if( aType == "double" )
    {
        checkKeys( args, { "bits" } );
        double local = decodeBits( args.at( "bits" ) );
        return pass( local );
    }

    if( aType == "vector" )
    {
        checkKeys( args, { "list" } );
        std::vector<int> local = readVector( args.at( "list" ) );
        return pass( local );
    }

    if( recordType( aType ) )
    {
        checkKeys( args, { "value", "poison" } );
        const int  value = readInt( args.at( "value" ) );
        const bool poison = readBool( args.at( "poison" ) );

        if( aType == "SMALL" )
        {
            SMALL local( value, poison );
            return pass( local );
        }

        if( aType == "BIG" )
        {
            BIG local( value, poison );
            return pass( local );
        }

        THROWING_MOVE local( value, poison );
        return pass( local );
    }

    refuse( "unknown type" );
}


/// The in-place constructor arguments of aType: aMake( std::in_place_type<T>, args... ) is
/// called with the decoded arguments.
template <typename MAKE>
JSON withArgs( const std::string& aType, const JSON& aArgs, MAKE&& aMake )
{
    const JSON& args = object( aArgs );

    if( aType == "int" )
    {
        checkKeys( args, { "value" } );
        const int value = readInt( args.at( "value" ) );
        return aMake( std::in_place_type<int>, value );
    }

    if( aType == "double" )
    {
        checkKeys( args, { "bits" } );
        const double value = decodeBits( args.at( "bits" ) );
        return aMake( std::in_place_type<double>, value );
    }

    if( aType == "vector" )
    {
        checkKeys( args, { "count", "value" } );
        const int count = readBounded( args.at( "count" ), 0, int( MAX_VECTOR ) );
        const int value = readInt( args.at( "value" ) );
        return aMake( std::in_place_type<std::vector<int>>, static_cast<size_t>( count ), value );
    }

    if( recordType( aType ) )
    {
        checkKeys( args, { "value", "poison" } );
        const int  value = readInt( args.at( "value" ) );
        const bool poison = readBool( args.at( "poison" ) );

        if( aType == "SMALL" )
            return aMake( std::in_place_type<SMALL>, value, poison );

        if( aType == "BIG" )
            return aMake( std::in_place_type<BIG>, value, poison );

        return aMake( std::in_place_type<THROWING_MOVE>, value, poison );
    }

    refuse( "unknown type" );
}


/// The std::initializer_list forms: BIG( il, value, poison ) and std::vector<int>( il ), with
/// a list of 0 to 4 elements. aMake( std::in_place_type<T>, il, args... ).
template <typename MAKE>
JSON withList( const std::string& aType, const JSON& aArgs, MAKE&& aMake )
{
    const JSON& args = object( aArgs );

    if( aType != "BIG" && aType != "vector" )
        refuse( "type has no initializer_list constructor" );

    if( aType == "BIG" )
        checkKeys( args, { "list", "value", "poison" } );
    else
        checkKeys( args, { "list" } );

    const std::vector<int> l = readInts( args.at( "list" ) );

    if( l.size() > 4 )
        refuse( "list too long" );

    auto call = [&]( std::initializer_list<int> aList ) -> JSON
    {
        if( aType == "vector" )
            return aMake( std::in_place_type<std::vector<int>>, aList );

        const int  value = readInt( args.at( "value" ) );
        const bool poison = readBool( args.at( "poison" ) );
        return aMake( std::in_place_type<BIG>, aList, value, poison );
    };

    switch( l.size() )
    {
    case 0: return call( {} );
    case 1: return call( { l[0] } );
    case 2: return call( { l[0], l[1] } );
    case 3: return call( { l[0], l[1], l[2] } );
    default: return call( { l[0], l[1], l[2], l[3] } );
    }
}


/// aUse( static type tag ) for a cast's value type.
template <typename USE>
JSON withType( const std::string& aType, USE&& aUse )
{
    if( aType == "int" )
        return aUse( std::in_place_type<int> );

    if( aType == "double" )
        return aUse( std::in_place_type<double> );

    if( aType == "vector" )
        return aUse( std::in_place_type<std::vector<int>> );

    if( aType == "SMALL" )
        return aUse( std::in_place_type<SMALL> );

    if( aType == "BIG" )
        return aUse( std::in_place_type<BIG> );

    if( aType == "THROWING_MOVE" )
        return aUse( std::in_place_type<THROWING_MOVE> );

    refuse( "unknown type" );
}


template <typename T>
JSON pointee( const T* aPtr )
{
    return aPtr ? stateOf( *aPtr ) : JSON();
}


/// Pointer any_cast<TARGET>( aAny ) through const any* (aConst) or any*.
JSON castPtr( const std::string& aTarget, ki::any* aAny, bool aConst )
{
    const ki::any* constAny = aAny;

    if( aTarget == "const int" )
    {
        if( aConst )
            return pointee( ki::any_cast<const int>( constAny ) );

        return pointee( ki::any_cast<const int>( aAny ) );
    }

    if( aTarget == "const SMALL" )
    {
        if( aConst )
            return pointee( ki::any_cast<const SMALL>( constAny ) );

        return pointee( ki::any_cast<const SMALL>( aAny ) );
    }

    if( aTarget == "int[2]" )
    {
        const bool null = aConst ? ki::any_cast<int[2]>( constAny ) == nullptr
                                 : ki::any_cast<int[2]>( aAny ) == nullptr;
        return null ? JSON() : JSON( "non-null" );
    }

    if( aTarget == "function" )
    {
        const bool null = aConst ? ki::any_cast<int()>( constAny ) == nullptr
                                 : ki::any_cast<int()>( aAny ) == nullptr;
        return null ? JSON() : JSON( "non-null" );
    }

    if( aTarget == "probe" )
    {
        // Accepted by the hash for the module's Probe; only the pointer is observed.
        const bool null = aConst ? ki::any_cast<Probe>( constAny ) == nullptr
                                 : ki::any_cast<Probe>( aAny ) == nullptr;
        return null ? JSON() : JSON( "non-null" );
    }

    if( aTarget == "unique_ptr" )
    {
        const bool null = aConst ? ki::any_cast<std::unique_ptr<int>>( constAny ) == nullptr
                                 : ki::any_cast<std::unique_ptr<int>>( aAny ) == nullptr;
        return null ? JSON() : JSON( "non-null" );
    }

    return withType( aTarget, [&]( auto aTag ) -> JSON
                     {
                         using T = TAG_T( aTag );

                         if( aConst )
                             return pointee( ki::any_cast<T>( constAny ) );

                         return pointee( ki::any_cast<T>( aAny ) );
                     } );
}


/// A contained or cast value type: int, double, vector, SMALL, BIG or THROWING_MOVE.
std::string readType( const JSON& aValue )
{
    const std::string type = readString( aValue );

    if( type != "int" && type != "double" && type != "vector" && !recordType( type ) )
        refuse( "unknown type" );

    return type;
}


/// A pointer any_cast target: a value type, const int, const SMALL, int[2], function,
/// unique_ptr or probe.
std::string readTarget( const JSON& aValue )
{
    const std::string target = readString( aValue );

    if( target == "const int" || target == "const SMALL" || target == "int[2]"
        || target == "function" || target == "unique_ptr" || target == "probe" )
    {
        return target;
    }

    return readType( aValue );
}


int readSlot( const JSON& aValue, int aSlots )
{
    return readBounded( aValue, 0, aSlots - 1 );
}


/// Whether aA and aB hold the same m_manager: ki::any's first member, read from the object
/// representation (no accessor exists; a harness observation).
bool sameManager( const ki::any& aA, const ki::any& aB )
{
    static_assert( sizeof( ki::any ) == 2 * sizeof( void* ) );
    return std::memcmp( &aA, &aB, sizeof( void ( * )() ) ) == 0;
}


JSON runAny( const JSON& aInput )
{
    checkKeys( aInput, { "op", "slots", "steps" } );
    const int nslots = readBounded( aInput.at( "slots" ), 1, MAX_SLOTS );
    SLOTS     slots( static_cast<size_t>( nslots ) );
    JSON      results = JSON::array();
    JSON      events = JSON::array();

    include_pure_p003::g_events = &events;

    struct DETACH
    {
        ~DETACH() { include_pure_p003::g_events = nullptr; }
    } detach;

    for( const JSON& raw : readList( aInput.at( "steps" ) ) )
    {
        const JSON&       step = object( raw );
        const std::string op = readOp( step );
        events = JSON::array();
        JSON result;

        // Constructions into a slot: std::optional::emplace destroys the old any first; if the
        // new one's construction throws, the slot stays disengaged.
        auto construct = [&]( int aSlot, auto&& aBuild ) -> JSON
        {
            return guarded( [&]() -> JSON
                            {
                                aBuild( slots[aSlot] );
                                return nullptr;
                            } );
        };

        if( op == "default" )
        {
            checkKeys( step, { "op", "slot" } );
            const int s = readSlot( step.at( "slot" ), nslots );
            result = construct( s, []( std::optional<ki::any>& aSlot ) { aSlot.emplace(); } );
        }
        else if( op == "copy_construct" || op == "move_construct" )
        {
            checkKeys( step, { "op", "slot", "from" } );
            const int s = readSlot( step.at( "slot" ), nslots );
            const int from = readSlot( step.at( "from" ), nslots );

            if( s == from )
                refuse( "slot aliases its source" );

            if( !slots[from] )
            {
                result = DISENGAGED;
            }
            else if( op == "copy_construct" )
            {
                result = construct( s, [&]( std::optional<ki::any>& aSlot )
                                    { aSlot.emplace( *slots[from] ); } );
            }
            else
            {
                result = construct( s, [&]( std::optional<ki::any>& aSlot )
                                    { aSlot.emplace( std::move( *slots[from] ) ); } );
            }
        }
        else if( op == "value" )
        {
            checkKeys( step, { "op", "slot", "type", "args", "rvalue" } );
            const int         s = readSlot( step.at( "slot" ), nslots );
            const std::string type = readType( step.at( "type" ) );
            const bool        rvalue = readBool( step.at( "rvalue" ) );
            result = guarded( [&]() -> JSON
                              {
                                  return withLocal( type, step.at( "args" ), rvalue,
                                                    [&]( auto&& aLocal ) -> JSON
                                                    {
                                                        slots[s].emplace(
                                                                std::forward<decltype( aLocal )>(
                                                                        aLocal ) );
                                                        return nullptr;
                                                    } );
                              } );
        }
        else if( op == "in_place" || op == "make_any" )
        {
            checkKeys( step, { "op", "slot", "type", "args" } );
            const int         s = readSlot( step.at( "slot" ), nslots );
            const std::string type = readType( step.at( "type" ) );
            const bool        make = op == "make_any";
            result = guarded( [&]() -> JSON
                              {
                                  return withArgs( type, step.at( "args" ),
                                                   [&]( auto aTag, auto&&... aArgs ) -> JSON
                                                   {
                                                       using T = TAG_T( aTag );

                                                       if( make )
                                                           slots[s].emplace( ki::make_any<T>( aArgs... ) );
                                                       else
                                                           slots[s].emplace( aTag, aArgs... );

                                                       return nullptr;
                                                   } );
                              } );
        }
        else if( op == "in_place_il" || op == "make_any_il" )
        {
            checkKeys( step, { "op", "slot", "type", "args" } );
            const int         s = readSlot( step.at( "slot" ), nslots );
            const std::string type = readType( step.at( "type" ) );
            const bool        make = op == "make_any_il";
            result = guarded( [&]() -> JSON
                              {
                                  return withList( type, step.at( "args" ),
                                                   [&]( auto aTag, std::initializer_list<int> aList,
                                                        auto&&... aArgs ) -> JSON
                                                   {
                                                       using T = TAG_T( aTag );

                                                       if( make )
                                                           slots[s].emplace( ki::make_any<T>( aList, aArgs... ) );
                                                       else
                                                           slots[s].emplace( aTag, aList, aArgs... );

                                                       return nullptr;
                                                   } );
                              } );
        }
        else if( op == "module" )
        {
            // The any is made by the second module, then moved into the slot.
            checkKeys( step, { "op", "slot", "type", "args" } );
            const int         s = readSlot( step.at( "slot" ), nslots );
            const std::string type = readString( step.at( "type" ) ) == "probe"
                                             ? std::string( "probe" )
                                             : readType( step.at( "type" ) );

            if( recordType( type ) )
                refuse( "type has no module constructor" );

            const JSON& args = object( step.at( "args" ) );
            ki::any     tmp;

            if( type == "probe" )
            {
                checkKeys( args, { "value" } );
                IncludePureP003ModuleProbe( &tmp, readInt( args.at( "value" ) ) );
            }
            else if( type == "int" )
            {
                checkKeys( args, { "value" } );
                IncludePureP003ModuleInt( &tmp, readInt( args.at( "value" ) ) );
            }
            else if( type == "double" )
            {
                checkKeys( args, { "bits" } );
                IncludePureP003ModuleDouble( &tmp, decodeBits( args.at( "bits" ) ) );
            }
            else
            {
                checkKeys( args, { "count", "value" } );
                const int count = readBounded( args.at( "count" ), 0, int( MAX_VECTOR ) );
                const int value = readInt( args.at( "value" ) );
                IncludePureP003ModuleVector( &tmp, static_cast<unsigned long>( count ), value );
            }

            result = construct( s, [&]( std::optional<ki::any>& aSlot )
                                { aSlot.emplace( std::move( tmp ) ); } );
        }
        else if( op == "destroy" )
        {
            checkKeys( step, { "op", "slot" } );
            const int s = readSlot( step.at( "slot" ), nslots );
            slots[s].reset();
            result = nullptr;
        }
        else
        {
            // Every other step operates on engaged slots.
            auto engaged = [&]( const char* aKey ) -> std::optional<int>
            {
                const int s = readSlot( field( step, aKey ), nslots );
                return slots[s] ? std::optional<int>( s ) : std::nullopt;
            };

            if( op == "copy_assign" || op == "move_assign" || op == "swap" || op == "swap_free" )
            {
                checkKeys( step, { "op", "a", "b" } );
                const std::optional<int> a = engaged( "a" );
                const std::optional<int> b = engaged( "b" );

                if( !a || !b )
                {
                    result = DISENGAGED;
                }
                else
                {
                    ki::any& x = *slots[*a];
                    ki::any& y = *slots[*b];
                    result = guarded( [&]() -> JSON
                                      {
                                          if( op == "copy_assign" )
                                              x = y;
                                          else if( op == "move_assign" )
                                              x = std::move( y );
                                          else if( op == "swap" )
                                              x.swap( y );
                                          else
                                              ki::swap( x, y );

                                          return nullptr;
                                      } );
                }
            }
            else if( op == "same_manager" )
            {
                checkKeys( step, { "op", "a", "b" } );
                const std::optional<int> a = engaged( "a" );
                const std::optional<int> b = engaged( "b" );
                result = a && b ? JSON( sameManager( *slots[*a], *slots[*b] ) )
                                : JSON( DISENGAGED );
            }
            else if( op == "assign_value" )
            {
                checkKeys( step, { "op", "slot", "type", "args", "rvalue" } );
                const std::optional<int> s = engaged( "slot" );
                const std::string        type = readType( step.at( "type" ) );
                const bool               rvalue = readBool( step.at( "rvalue" ) );

                if( !s )
                {
                    object( step.at( "args" ) );
                    result = DISENGAGED;
                }
                else
                {
                    ki::any& x = *slots[*s];
                    result = guarded( [&]() -> JSON
                                      {
                                          return withLocal( type, step.at( "args" ), rvalue,
                                                            [&]( auto&& aLocal ) -> JSON
                                                            {
                                                                x = std::forward<decltype( aLocal )>( aLocal );
                                                                return nullptr;
                                                            } );
                                      } );
                }
            }
            else if( op == "emplace" || op == "emplace_il" )
            {
                checkKeys( step, { "op", "slot", "type", "args" } );
                const std::optional<int> s = engaged( "slot" );
                const std::string        type = readType( step.at( "type" ) );

                if( !s )
                {
                    object( step.at( "args" ) );
                    result = DISENGAGED;
                }
                else if( op == "emplace" )
                {
                    ki::any& x = *slots[*s];
                    result = guarded( [&]() -> JSON
                                      {
                                          return withArgs( type, step.at( "args" ),
                                                           [&]( auto aTag, auto&&... aArgs ) -> JSON
                                                           {
                                                               using T = TAG_T( aTag );
                                                               return stateOf( x.emplace<T>( aArgs... ) );
                                                           } );
                                      } );
                }
                else
                {
                    ki::any& x = *slots[*s];
                    result = guarded( [&]() -> JSON
                                      {
                                          return withList( type, step.at( "args" ),
                                                           [&]( auto aTag, std::initializer_list<int> aList,
                                                                auto&&... aArgs ) -> JSON
                                                           {
                                                               using T = TAG_T( aTag );
                                                               return stateOf( x.emplace<T>( aList, aArgs... ) );
                                                           } );
                                      } );
                }
            }
            else if( op == "reset" || op == "has_value" || op == "type" )
            {
                checkKeys( step, { "op", "slot" } );
                const std::optional<int> s = engaged( "slot" );

                if( !s )
                {
                    result = DISENGAGED;
                }
                else if( op == "reset" )
                {
                    slots[*s]->reset();
                    result = nullptr;
                }
                else if( op == "has_value" )
                {
                    result = slots[*s]->has_value();
                }
                else
                {
                    const std::type_info& info = slots[*s]->type();
                    result = JSON{ { "name", info.name() }, { "hash", hex64( info.hash_code() ) } };
                }
            }
            else if( op == "cast_ptr" )
            {
                checkKeys( step, { "op", "slot", "target", "const" } );
                const std::string target = readTarget( step.at( "target" ) );
                const bool        isConst = readBool( step.at( "const" ) );

                if( step.at( "slot" ).is_null() )
                {
                    result = castPtr( target, nullptr, isConst );
                }
                else
                {
                    const std::optional<int> s = engaged( "slot" );
                    result = s ? castPtr( target, &*slots[*s], isConst ) : JSON( DISENGAGED );
                }
            }
            else if( op == "cast_ref" || op == "cast_copy" )
            {
                checkKeys( step, { "op", "slot", "type", "const" } );
                const std::optional<int> s = engaged( "slot" );
                const std::string        type = readType( step.at( "type" ) );
                const bool               isConst = readBool( step.at( "const" ) );

                if( !s )
                {
                    result = DISENGAGED;
                }
                else
                {
                    ki::any& x = *slots[*s];
                    const bool copy = op == "cast_copy";
                    result = withType( type, [&]( auto aTag ) -> JSON
                                       {
                                           using T = TAG_T( aTag );
                                           return guarded( [&]() -> JSON
                                                           {
                                                               if( copy && isConst )
                                                               {
                                                                   T r = ki::any_cast<T>( std::as_const( x ) );
                                                                   return stateOf( r );
                                                               }

                                                               if( copy )
                                                               {
                                                                   T r = ki::any_cast<T>( x );
                                                                   return stateOf( r );
                                                               }

                                                               if( isConst )
                                                                   return stateOf( ki::any_cast<const T&>( std::as_const( x ) ) );

                                                               return stateOf( ki::any_cast<T&>( x ) );
                                                           } );
                                       } );
                }
            }
            else if( op == "cast_move" || op == "cast_rref" )
            {
                checkKeys( step, { "op", "slot", "type" } );
                const std::optional<int> s = engaged( "slot" );
                const std::string        type = readType( step.at( "type" ) );

                if( !s )
                {
                    result = DISENGAGED;
                }
                else
                {
                    ki::any& x = *slots[*s];
                    const bool move = op == "cast_move";
                    result = withType( type, [&]( auto aTag ) -> JSON
                                       {
                                           using T = TAG_T( aTag );
                                           return guarded( [&]() -> JSON
                                                           {
                                                               if( move )
                                                               {
                                                                   T r = ki::any_cast<T>( std::move( x ) );
                                                                   return stateOf( r );
                                                               }

                                                               T&& r = ki::any_cast<T&&>( std::move( x ) );
                                                               return stateOf( r );
                                                           } );
                                       } );
                }
            }
            else
            {
                refuse( "unknown operation" );
            }
        }

        results.push_back( JSON{ { "r", result }, { "e", events } } );
    }

    // Destroy the slots in index order.
    events = JSON::array();

    for( std::optional<ki::any>& slot : slots )
        slot.reset();

    return JSON{ { "steps", results }, { "final", events } };
}


// ---------------------------------------------------------------------------------------------
// json_schema_validator.h (deferred in the Rust port).

class RECORDING_HANDLER : public nlohmann::json_schema::error_handler
{
public:
    void error( const nlohmann::json::json_pointer& aPtr, const nlohmann::json& aInstance,
                const std::string& aMessage ) override
    {
        m_errors.push_back( JSON::array( { aPtr.to_string(), aInstance, aMessage } ) );
    }

    JSON m_errors = JSON::array();
};


JSON runSchemaValidator( const JSON& aInput )
{
    checkKeys( aInput, { "op", "schema", "instance" } );
    const JSON& schema = object( aInput.at( "schema" ) );
    const JSON& instance = aInput.at( "instance" );

    auto              validator = std::make_unique<JSON_SCHEMA_VALIDATOR>( schema );
    RECORDING_HANDLER handler;
    const JSON        patch = validator->Validate( instance, handler );
    validator.reset();
    return JSON{ { "errors", handler.m_errors }, { "patch", patch } };
}


JSON run( const JSON& aInput )
{
    const JSON&       input = object( aInput );
    const std::string op = readOp( input );

    if( op == "constants" )
    {
        checkKeys( input, { "op" } );
        return constants();
    }

    if( op == "enum" )
        return runEnum( input );

    if( op == "drawmode" )
        return runDrawMode( input );

    if( op == "hashtables" )
        return runHashtables( input );

    if( op == "increment" )
        return runIncrement( input );

    if( op == "realign" )
        return runRealign( input );

    if( op == "defaults" )
        return IncludePureP003Defaults( input );

    if( op == "char_traits" )
        return IncludePureP003CharTraits( input );

    if( op == "any" )
        return runAny( input );

    if( op == "schema_validator" )
        return runSchemaValidator( input );

    refuse( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterIncludePureP003( REGISTRY& aRegistry )
{
    aRegistry.Add( INCLUDE_PURE_UNIT, "ki_any.h", run );
}
} // namespace oracle
