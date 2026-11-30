// SPDX-License-Identifier: GPL-3.0-or-later
// Oracle adapter for unit include.application.ui.p010: the inline bodies of the pinned
// include/page_info.h, include/printout.h and include/logging.h.
//
// PAGE_INFO: each page is a genuine PAGE_INFO() (the unchanged pinned common/page_info.cpp of the
// include-ui-p010-reference archive) whose private members are then assigned the request's values
// through explicit-instantiation member access. That is a fixture standing for an object made by
// page_info.cpp, not a constructor comparison; the deferred page_info.cpp members (constructors,
// SetType, GetTypeAsString, IsCustom, SetPortrait, SetWidthMils, SetHeightMils and the custom size
// statics) run genuinely here as continuation cases for the unit that will port them. The statics
// s_user_width and s_user_height are saved before every page case and restored after it.
//
// PRINTOUT_SETTINGS: constructed genuinely on such a page. Its vtable is emitted with its key
// function Save in common/printout.cpp, which includes pcbnew headers and is not compiled; the
// archive's reference/printout_unreachable.cpp defines Save and Load as fail-closed aborts, and no
// request reaches them.
//
// WX_LOG_TRACE_ONLY: constructed genuinely. Its calls into the wxWidgets base class are --wrap
// recorders (INCLUDE_UI_P010_WRAPS in CMakeLists.txt): the base constructor
// wxLogInterposerTemp::wxLogInterposerTemp is recorded and forwarded, and
// wxLogChain::DoLogRecord (what the header's wxLogInterposerTemp::DoLogRecord call resolves to) is
// recorded while a case is armed and forwarded otherwise. Each case first installs this adapter's
// own log target, so the chain constructor never auto-creates one, and restores the previous
// target after deleting the object (whose destructor reinstates the null target
// DetachOldLog left).
//
// Undefined evaluations (a double to int conversion out of range, a wxPaperSize outside the
// enumeration's range) are refused before the reference runs. rust/kicad-include-ui-shim mirrors
// this file's validation order and messages.
#include "registry.h"

#include <logging.h>
#include <page_info.h>
#include <printout.h>

#include <wx/log.h>
#include <wx/string.h>

#include <array>
#include <cstdint>
#include <cstring>
#include <initializer_list>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

#if !wxUSE_UNICODE_WCHAR
#error "descriptions and messages are modelled on the wchar_t wxString build"
#endif

static_assert( sizeof( wchar_t ) == 4 && WCHAR_MIN < 0, "texts are signed 32-bit wchar_t units" );
static_assert( sizeof( wxLogLevel ) == 8, "wxLogLevel is a 64-bit unsigned long" );

namespace
{
using oracle::JSON;
constexpr const char* P010_UNIT = "include.application.ui.p010";
// Request bounds, identical in the Rust shim.
constexpr size_t  MAX_UNITS = 4096;
constexpr size_t  MAX_RECORDS = 16;
constexpr int64_t HANDLES = 4;
constexpr const char* UNDEFINED_CONVERSION = "undefined: double to int conversion out of range";


[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


void Keys( const JSON& aValue, std::initializer_list<const char*> aFields )
{
    if( !aValue.is_object() )
        Fail( "expected object" );

    if( aValue.size() != aFields.size() )
        Fail( "unexpected or missing field" );

    for( const char* field : aFields )
    {
        if( !aValue.contains( field ) )
            Fail( "unexpected or missing field" );
    }
}


const JSON& Get( const JSON& aValue, const char* aField )
{
    return aValue.at( aField );
}


std::string Text( const JSON& aValue, const char* aField )
{
    if( !aValue.is_string() )
        Fail( std::string( "expected string: " ) + aField );

    return aValue.get<std::string>();
}


bool Bool( const JSON& aValue, const char* aField )
{
    if( !aValue.is_boolean() )
        Fail( std::string( "expected bool: " ) + aField );

    return aValue.get<bool>();
}


int64_t Integer( const JSON& aValue, int64_t aMin, int64_t aMax, const char* aField )
{
    const std::string message = std::string( "expected integer: " ) + aField;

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


uint64_t Unsigned( const JSON& aValue, const char* aField )
{
    if( !aValue.is_number_unsigned() )
    {
        if( aValue.is_number_integer() && aValue.get<int64_t>() >= 0 )
            return static_cast<uint64_t>( aValue.get<int64_t>() );

        Fail( std::string( "expected unsigned: " ) + aField );
    }

    return aValue.get<uint64_t>();
}


// A double as its 16 lower-case hexadecimal IEEE bits.
double Bits( const JSON& aValue, const char* aField )
{
    const std::string message = std::string( "expected bits: " ) + aField;

    if( !aValue.is_string() )
        Fail( message );

    const std::string text = aValue.get<std::string>();

    if( text.size() != 16 )
        Fail( message );

    uint64_t bits = 0;

    for( char c : text )
    {
        int digit;

        if( c >= '0' && c <= '9' )
            digit = c - '0';
        else if( c >= 'a' && c <= 'f' )
            digit = c - 'a' + 10;
        else
            Fail( message );

        bits = bits * 16 + static_cast<uint64_t>( digit );
    }

    double value;
    std::memcpy( &value, &bits, sizeof value );
    return value;
}


JSON BitsOf( double aValue )
{
    uint64_t bits;
    std::memcpy( &bits, &aValue, sizeof bits );
    static const char digits[] = "0123456789abcdef";
    std::string text( 16, '0' );

    for( int i = 15; i >= 0; --i )
    {
        text[i] = digits[bits & 15];
        bits >>= 4;
    }

    return text;
}


wxString Units( const JSON& aValue, const char* aField )
{
    if( !aValue.is_array() || aValue.size() > MAX_UNITS )
        Fail( std::string( "expected units: " ) + aField );

    std::wstring units;

    for( const JSON& unit : aValue )
    {
        units.push_back( static_cast<wchar_t>(
                Integer( unit, INT32_MIN, INT32_MAX, aField ) ) );
    }

    return wxString( units.data(), units.size() );
}


JSON UnitsOf( const wxString& aText )
{
    JSON out = JSON::array();

    for( wxString::const_iterator it = aText.begin(); it != aText.end(); ++it )
        out.push_back( static_cast<int32_t>( static_cast<wchar_t>( *it ) ) );

    return out;
}


// ---- PAGE_INFO private members and statics, read and written through explicit instantiation
// (access checking does not apply to the names there).
template <typename TAG, typename TAG::TYPE MEMBER>
struct MEMBER_ACCESS
{
    friend typename TAG::TYPE Member( TAG ) { return MEMBER; }
};

struct PAGE_TYPE
{
    using TYPE = PAGE_SIZE_TYPE PAGE_INFO::*;
    friend TYPE Member( PAGE_TYPE );
};

struct PAGE_SIZE
{
    using TYPE = VECTOR2D PAGE_INFO::*;
    friend TYPE Member( PAGE_SIZE );
};

struct PAGE_PORTRAIT
{
    using TYPE = bool PAGE_INFO::*;
    friend TYPE Member( PAGE_PORTRAIT );
};

struct PAGE_PAPER
{
    using TYPE = wxPaperSize PAGE_INFO::*;
    friend TYPE Member( PAGE_PAPER );
};

struct PAGE_DESCRIPTION
{
    using TYPE = wxString PAGE_INFO::*;
    friend TYPE Member( PAGE_DESCRIPTION );
};

struct USER_WIDTH
{
    using TYPE = double*;
    friend TYPE Member( USER_WIDTH );
};

struct USER_HEIGHT
{
    using TYPE = double*;
    friend TYPE Member( USER_HEIGHT );
};

template struct MEMBER_ACCESS<PAGE_TYPE, &PAGE_INFO::m_type>;
template struct MEMBER_ACCESS<PAGE_SIZE, &PAGE_INFO::m_size>;
template struct MEMBER_ACCESS<PAGE_PORTRAIT, &PAGE_INFO::m_portrait>;
template struct MEMBER_ACCESS<PAGE_PAPER, &PAGE_INFO::m_paper_id>;
template struct MEMBER_ACCESS<PAGE_DESCRIPTION, &PAGE_INFO::m_description>;
template struct MEMBER_ACCESS<USER_WIDTH, &PAGE_INFO::s_user_width>;
template struct MEMBER_ACCESS<USER_HEIGHT, &PAGE_INFO::s_user_height>;


// The protected constructor, reached from a subclass.
struct PAGE_PROBE : PAGE_INFO
{
    PAGE_PROBE( const VECTOR2D& aSize, const PAGE_SIZE_TYPE& aType, wxPaperSize aPaperId,
                const wxString& aDescription ) :
            PAGE_INFO( aSize, aType, aPaperId, aDescription )
    {}
};


// Restores the custom page size statics when a case ends.
class STATICS_GUARD
{
public:
    STATICS_GUARD() :
            m_width( *Member( USER_WIDTH() ) ), m_height( *Member( USER_HEIGHT() ) )
    {}

    ~STATICS_GUARD()
    {
        *Member( USER_WIDTH() ) = m_width;
        *Member( USER_HEIGHT() ) = m_height;
    }

    STATICS_GUARD( const STATICS_GUARD& ) = delete;
    STATICS_GUARD& operator=( const STATICS_GUARD& ) = delete;

private:
    double m_width;
    double m_height;
};


wxPaperSize PaperId( const JSON& aValue )
{
    // wxPaperSize has no fixed underlying type and 119 enumerators with the values 0 to 118: its
    // values are 0 to 127. Any other value cannot be stored in the member.
    if( !aValue.is_number_integer() )
        Fail( "expected integer: paper_id" );

    const int64_t value = Integer( aValue, INT64_MIN, INT64_MAX, "paper_id" );

    if( value < 0 || value > 127 )
        Fail( "undefined: wxPaperSize value outside the enumeration's range" );

    return static_cast<wxPaperSize>( value );
}


// A genuine PAGE_INFO() whose private members are then assigned.
void ReadPage( const JSON& aValue, PAGE_INFO& aPage )
{
    Keys( aValue, { "type", "width", "height", "portrait", "paper_id", "description" } );
    const auto type = static_cast<PAGE_SIZE_TYPE>(
            Integer( Get( aValue, "type" ), INT32_MIN, INT32_MAX, "type" ) );
    const double   width = Bits( Get( aValue, "width" ), "width" );
    const double   height = Bits( Get( aValue, "height" ), "height" );
    const bool     portrait = Bool( Get( aValue, "portrait" ), "portrait" );
    const auto     paper = PaperId( Get( aValue, "paper_id" ) );
    const wxString description = Units( Get( aValue, "description" ), "description" );

    aPage.*Member( PAGE_TYPE() ) = type;
    aPage.*Member( PAGE_SIZE() ) = VECTOR2D( width, height );
    aPage.*Member( PAGE_PORTRAIT() ) = portrait;
    aPage.*Member( PAGE_PAPER() ) = paper;
    aPage.*Member( PAGE_DESCRIPTION() ) = description;
}


JSON PageOf( const PAGE_INFO& aPage )
{
    const VECTOR2D& size = aPage.*Member( PAGE_SIZE() );
    return { { "type", static_cast<int>( aPage.*Member( PAGE_TYPE() ) ) },
             { "width", BitsOf( size.x ) },
             { "height", BitsOf( size.y ) },
             { "portrait", aPage.*Member( PAGE_PORTRAIT() ) },
             { "paper_id", static_cast<int>( aPage.*Member( PAGE_PAPER() ) ) },
             { "description", UnitsOf( aPage.*Member( PAGE_DESCRIPTION() ) ) } };
}


// The domain of an implicit double to int conversion of aValue.
void CheckConversion( double aValue )
{
    if( !( aValue > -2147483649.0 && aValue < 2147483648.0 ) )
        Fail( UNDEFINED_CONVERSION );
}


JSON SizeOf( const VECTOR2D& aSize )
{
    return JSON::array( { BitsOf( aSize.x ), BitsOf( aSize.y ) } );
}


JSON RunPage( const JSON& aInput )
{
    Keys( aInput, { "op", "page", "call", "arg" } );
    STATICS_GUARD guard;
    PAGE_INFO     page;
    ReadPage( Get( aInput, "page" ), page );
    const std::string call = Text( Get( aInput, "call" ), "call" );
    const JSON&       arg = Get( aInput, "arg" );
    JSON              value = nullptr;

    auto noArg = [&]()
    {
        if( !arg.is_null() )
            Fail( "expected null: arg" );
    };

    if( call == "get_type" )
    {
        noArg();
        value = static_cast<int>( page.GetType() );
    }
    else if( call == "get_page_format_description" )
    {
        noArg();
        value = UnitsOf( page.GetPageFormatDescription() );
    }
    else if( call == "is_default" )
    {
        noArg();
        value = page.IsDefault();
    }
    else if( call == "is_portrait" )
    {
        noArg();
        value = page.IsPortrait();
    }
    else if( call == "get_wx_orientation" )
    {
        noArg();
        value = static_cast<int>( page.GetWxOrientation() );
    }
    else if( call == "get_paper_id" )
    {
        noArg();
        value = static_cast<int>( page.GetPaperId() );
    }
    else if( call == "get_width_mils" )
    {
        noArg();
        value = BitsOf( page.GetWidthMils() );
    }
    else if( call == "get_width_mm" )
    {
        noArg();
        value = BitsOf( page.GetWidthMM() );
    }
    else if( call == "get_height_mils" )
    {
        noArg();
        value = BitsOf( page.GetHeightMils() );
    }
    else if( call == "get_height_mm" )
    {
        noArg();
        value = BitsOf( page.GetHeightMM() );
    }
    else if( call == "get_size_mils" )
    {
        noArg();
        value = SizeOf( page.GetSizeMils() );
    }
    else if( call == "get_width_iu" || call == "get_height_iu" || call == "get_size_iu" )
    {
        const double scale = Bits( arg, "arg" );

        if( call != "get_height_iu" )
            CheckConversion( scale * page.GetWidthMils() );

        if( call != "get_width_iu" )
            CheckConversion( scale * page.GetHeightMils() );

        if( call == "get_width_iu" )
            value = page.GetWidthIU( scale );
        else if( call == "get_height_iu" )
            value = page.GetHeightIU( scale );
        else
            value = SizeOf( page.GetSizeIU( scale ) );
    }
    else if( call == "set_width_mm" )
    {
        page.SetWidthMM( Bits( arg, "arg" ) );
    }
    else if( call == "set_height_mm" )
    {
        page.SetHeightMM( Bits( arg, "arg" ) );
    }
    else if( call == "set_width_mils" )
    {
        page.SetWidthMils( Bits( arg, "arg" ) );
    }
    else if( call == "set_height_mils" )
    {
        page.SetHeightMils( Bits( arg, "arg" ) );
    }
    else if( call == "set_type" )
    {
        Keys( arg, { "type", "portrait" } );
        const auto type = static_cast<PAGE_SIZE_TYPE>(
                Integer( Get( arg, "type" ), INT32_MIN, INT32_MAX, "type" ) );
        value = page.SetType( type, Bool( Get( arg, "portrait" ), "portrait" ) );
    }
    else if( call == "set_type_str" )
    {
        Keys( arg, { "name", "portrait" } );
        const wxString name = Units( Get( arg, "name" ), "name" );
        value = page.SetType( name, Bool( Get( arg, "portrait" ), "portrait" ) );
    }
    else if( call == "get_type_as_string" )
    {
        noArg();
        value = UnitsOf( page.GetTypeAsString() );
    }
    else if( call == "is_custom" )
    {
        noArg();
        value = page.IsCustom();
    }
    else if( call == "set_portrait" )
    {
        page.SetPortrait( Bool( arg, "arg" ) );
    }
    else
    {
        Fail( "unknown call" );
    }

    return { { "value", value }, { "page", PageOf( page ) } };
}


JSON RunPageNew( const JSON& aInput )
{
    STATICS_GUARD guard;
    const std::string op = Get( aInput, "op" ).get<std::string>();

    if( op == "page_new_default" )
    {
        Keys( aInput, { "op" } );
        PAGE_INFO page;
        return { { "page", PageOf( page ) } };
    }

    if( op == "page_new" )
    {
        Keys( aInput, { "op", "type", "portrait" } );
        const auto type = static_cast<PAGE_SIZE_TYPE>(
                Integer( Get( aInput, "type" ), INT32_MIN, INT32_MAX, "type" ) );
        PAGE_INFO page( type, Bool( Get( aInput, "portrait" ), "portrait" ) );
        return { { "page", PageOf( page ) } };
    }

    Keys( aInput, { "op", "width", "height", "type", "paper_id", "description" } );
    const double width = Bits( Get( aInput, "width" ), "width" );
    const double height = Bits( Get( aInput, "height" ), "height" );
    const auto   type = static_cast<PAGE_SIZE_TYPE>(
            Integer( Get( aInput, "type" ), INT32_MIN, INT32_MAX, "type" ) );
    const auto     paper = PaperId( Get( aInput, "paper_id" ) );
    const wxString description = Units( Get( aInput, "description" ), "description" );
    PAGE_PROBE     page( VECTOR2D( width, height ), type, paper, description );
    return { { "page", PageOf( page ) } };
}


JSON RunPageStatics( const JSON& aInput )
{
    Keys( aInput, { "op", "statics", "call", "arg" } );
    STATICS_GUARD     guard;
    const JSON&       statics = Get( aInput, "statics" );
    const std::string call = Text( Get( aInput, "call" ), "call" );
    const JSON&       arg = Get( aInput, "arg" );

    // null: the statics as this process holds them (their page_info.cpp initial values, since
    // every case restores them).
    if( !statics.is_null() )
    {
        Keys( statics, { "user_width", "user_height" } );
        const double width = Bits( Get( statics, "user_width" ), "user_width" );
        const double height = Bits( Get( statics, "user_height" ), "user_height" );
        *Member( USER_WIDTH() ) = width;
        *Member( USER_HEIGHT() ) = height;
    }

    JSON value = nullptr;

    if( call == "get_custom_width_mils" || call == "get_custom_height_mils" )
    {
        if( !arg.is_null() )
            Fail( "expected null: arg" );

        value = BitsOf( call == "get_custom_width_mils" ? PAGE_INFO::GetCustomWidthMils()
                                                        : PAGE_INFO::GetCustomHeightMils() );
    }
    else if( call == "set_custom_width_mils" )
    {
        PAGE_INFO::SetCustomWidthMils( Bits( arg, "arg" ) );
    }
    else if( call == "set_custom_height_mils" )
    {
        PAGE_INFO::SetCustomHeightMils( Bits( arg, "arg" ) );
    }
    else
    {
        Fail( "unknown call" );
    }

    return { { "value", value },
             { "statics",
               { { "user_width", BitsOf( *Member( USER_WIDTH() ) ) },
                 { "user_height", BitsOf( *Member( USER_HEIGHT() ) ) } } } };
}


JSON RunPageConstants( const JSON& aInput )
{
    Keys( aInput, { "op" } );
    JSON types = JSON::array();
    const std::pair<const char*, PAGE_SIZE_TYPE> enumerators[] = {
        { "A5", PAGE_SIZE_TYPE::A5 },
        { "A4", PAGE_SIZE_TYPE::A4 },
        { "A3", PAGE_SIZE_TYPE::A3 },
        { "A2", PAGE_SIZE_TYPE::A2 },
        { "A1", PAGE_SIZE_TYPE::A1 },
        { "A0", PAGE_SIZE_TYPE::A0 },
        { "A", PAGE_SIZE_TYPE::A },
        { "B", PAGE_SIZE_TYPE::B },
        { "C", PAGE_SIZE_TYPE::C },
        { "D", PAGE_SIZE_TYPE::D },
        { "E", PAGE_SIZE_TYPE::E },
        { "GERBER", PAGE_SIZE_TYPE::GERBER },
        { "USLetter", PAGE_SIZE_TYPE::USLetter },
        { "USLegal", PAGE_SIZE_TYPE::USLegal },
        { "USLedger", PAGE_SIZE_TYPE::USLedger },
        { "User", PAGE_SIZE_TYPE::User },
    };

    for( const auto& [name, value] : enumerators )
        types.push_back( JSON::array( { name, static_cast<int>( value ) } ) );

    return { { "mils", JSON::array( { MIN_PAGE_SIZE_MILS, MAX_PAGE_SIZE_PCBNEW_MILS,
                                      MAX_PAGE_SIZE_EESCHEMA_MILS } ) },
             { "mm", JSON::array( { BitsOf( ( MIN_PAGE_SIZE_MM ) ),
                                    BitsOf( ( MAX_PAGE_SIZE_PCBNEW_MM ) ),
                                    BitsOf( ( MAX_PAGE_SIZE_EESCHEMA_MM ) ) } ) },
             { "page_size_types", types },
             { "orientations", JSON::array( { static_cast<int>( wxPORTRAIT ),
                                              static_cast<int>( wxLANDSCAPE ) } ) } };
}


// ---- PRINTOUT_SETTINGS -------------------------------------------------------------------

// Distinct addresses standing for COLOR_SETTINGS objects; only stored and compared.
std::array<unsigned char, HANDLES> g_colorSettings;


COLOR_SETTINGS* ColorSettings( const JSON& aValue )
{
    if( aValue.is_null() )
        return nullptr;

    const int64_t handle = Integer( aValue, 0, HANDLES - 1, "color_settings" );
    return reinterpret_cast<COLOR_SETTINGS*>( &g_colorSettings[handle] );
}


JSON ColorSettingsOf( const COLOR_SETTINGS* aSettings )
{
    if( !aSettings )
        return nullptr;

    for( int64_t handle = 0; handle < HANDLES; ++handle )
    {
        if( aSettings == reinterpret_cast<const COLOR_SETTINGS*>( &g_colorSettings[handle] ) )
            return handle;
    }

    return "unknown";
}


JSON SettingsOf( const PRINTOUT_SETTINGS& aSettings, const PAGE_INFO& aPage )
{
    return { { "scale", BitsOf( aSettings.m_scale ) },
             { "title_block", aSettings.m_titleBlock },
             { "black_white", aSettings.m_blackWhite },
             { "page_count", aSettings.m_pageCount },
             { "background", aSettings.m_background },
             { "page_info_is_argument", &aSettings.m_pageInfo == &aPage },
             { "page", PageOf( aSettings.m_pageInfo ) },
             { "color_settings", ColorSettingsOf( aSettings.m_colorSettings ) } };
}


// Public member writes after construction, in this fixed order.
void ApplyWrites( const JSON& aWrites, PRINTOUT_SETTINGS& aSettings )
{
    if( !aWrites.is_object() )
        Fail( "expected object: writes" );

    for( const auto& [key, value] : aWrites.items() )
    {
        if( key != "scale" && key != "title_block" && key != "black_white" && key != "page_count"
            && key != "background" && key != "color_settings" )
        {
            Fail( "unknown write: " + key );
        }
    }

    if( aWrites.contains( "scale" ) )
        aSettings.m_scale = Bits( aWrites.at( "scale" ), "scale" );

    if( aWrites.contains( "title_block" ) )
        aSettings.m_titleBlock = Bool( aWrites.at( "title_block" ), "title_block" );

    if( aWrites.contains( "black_white" ) )
        aSettings.m_blackWhite = Bool( aWrites.at( "black_white" ), "black_white" );

    if( aWrites.contains( "page_count" ) )
    {
        aSettings.m_pageCount = static_cast<int>(
                Integer( aWrites.at( "page_count" ), INT32_MIN, INT32_MAX, "page_count" ) );
    }

    if( aWrites.contains( "background" ) )
        aSettings.m_background = Bool( aWrites.at( "background" ), "background" );

    if( aWrites.contains( "color_settings" ) )
        aSettings.m_colorSettings = ColorSettings( aWrites.at( "color_settings" ) );
}


JSON RunPrintout( const JSON& aInput )
{
    Keys( aInput, { "op", "page", "writes", "call" } );
    STATICS_GUARD guard;
    PAGE_INFO     page;
    ReadPage( Get( aInput, "page" ), page );
    const JSON&       writes = Get( aInput, "writes" );
    const std::string call = Text( Get( aInput, "call" ), "call" );

    if( call == "destroy" )
    {
        auto settings = std::make_unique<PRINTOUT_SETTINGS>( page );
        ApplyWrites( writes, *settings );
        // Through the base class pointer, as an owner would: the virtual destructor is empty.
        std::unique_ptr<PRINTOUT_SETTINGS> owner = std::move( settings );
        owner.reset();
        return { { "value", nullptr }, { "settings", nullptr } };
    }

    PRINTOUT_SETTINGS settings( page );
    ApplyWrites( writes, settings );
    JSON value = nullptr;

    if( call == "print_border_and_title_block" )
        value = settings.PrintBorderAndTitleBlock();
    else if( call != "construct" )
        Fail( "unknown call" );

    return { { "value", value }, { "settings", SettingsOf( settings, page ) } };
}


// ---- WX_LOG_TRACE_ONLY -------------------------------------------------------------------

struct LOG_STATE
{
    bool                      armed = false;
    const void*               self = nullptr;
    const wxLogRecordInfo*    infos = nullptr;
    JSON                      calls = JSON::array();
};

LOG_STATE g_log;


// This adapter's own log target, installed for each case so the chain constructor has a target
// and never auto-creates one. It records nothing: WX_LOG_TRACE_ONLY's DetachOldLog drops it.
class QUIET_LOG : public wxLog
{
protected:
    void DoLogRecord( wxLogLevel, const wxString&, const wxLogRecordInfo& ) override {}
};


// Calls the protected override on a genuine object.
struct TRACE_ONLY_PROBE : WX_LOG_TRACE_ONLY
{
    void Call( wxLogLevel aLevel, const wxString& aMsg, const wxLogRecordInfo& aInfo )
    {
        WX_LOG_TRACE_ONLY::DoLogRecord( aLevel, aMsg, aInfo );
    }
};


JSON RunLogTraceOnly( const JSON& aInput )
{
    Keys( aInput, { "op", "records" } );
    const JSON& list = Get( aInput, "records" );

    if( !list.is_array() || list.size() > MAX_RECORDS )
        Fail( "expected 0 to 16 records" );

    struct RECORD
    {
        wxLogLevel level;
        wxString   msg;
        int64_t    info;
    };

    std::vector<RECORD> records;

    for( const JSON& entry : list )
    {
        Keys( entry, { "level", "msg", "info" } );
        RECORD record;
        record.level = Unsigned( Get( entry, "level" ), "level" );
        record.msg = Units( Get( entry, "msg" ), "msg" );
        record.info = Integer( Get( entry, "info" ), 0, HANDLES - 1, "info" );
        records.push_back( std::move( record ) );
    }

    std::array<wxLogRecordInfo, HANDLES> infos;
    QUIET_LOG                            quiet;
    wxLog* const                         previous = wxLog::SetActiveTarget( &quiet );
    g_log.calls = JSON::array();
    g_log.infos = infos.data();
    g_log.self = nullptr;
    g_log.armed = true;
    JSON out;

    try
    {
        auto probe = std::make_unique<TRACE_ONLY_PROBE>();
        g_log.self = static_cast<const wxLog*>( probe.get() );

        for( const RECORD& record : records )
            probe->Call( record.level, record.msg, infos[record.info] );

        g_log.armed = false;
        out = { { "calls", g_log.calls } };
        probe.reset();
    }
    catch( ... )
    {
        g_log.armed = false;
        wxLog::SetActiveTarget( previous );
        throw;
    }

    wxLog::SetActiveTarget( previous );
    return out;
}


JSON run( const JSON& aInput )
{
    if( !aInput.is_object() || !aInput.contains( "op" ) || !aInput.at( "op" ).is_string() )
        Fail( "expected string: op" );

    const std::string op = aInput.at( "op" ).get<std::string>();

    if( op == "page" )
        return RunPage( aInput );

    if( op == "page_new" || op == "page_new_default" || op == "page_with_size" )
        return RunPageNew( aInput );

    if( op == "page_statics" )
        return RunPageStatics( aInput );

    if( op == "page_constants" )
        return RunPageConstants( aInput );

    if( op == "printout" )
        return RunPrintout( aInput );

    if( op == "log_trace_only" )
        return RunLogTraceOnly( aInput );

    Fail( "unknown operation" );
}
} // namespace


// ---- wrapped wxWidgets functions (INCLUDE_UI_P010_WRAPS) ------------------------------------

extern "C"
{
void __real__ZN19wxLogInterposerTempC2Ev( wxLogInterposerTemp* aThis );
void __real__ZN10wxLogChain11DoLogRecordEmRK8wxStringRK15wxLogRecordInfo(
        wxLogChain* aThis, wxLogLevel aLevel, const wxString& aMsg, const wxLogRecordInfo& aInfo );

// wxLogInterposerTemp::wxLogInterposerTemp(): recorded while armed, always forwarded (the object
// must be constructed).
void __wrap__ZN19wxLogInterposerTempC2Ev( wxLogInterposerTemp* aThis )
{
    if( g_log.armed )
        g_log.calls.push_back( { { "fn", "wxLogInterposerTemp::wxLogInterposerTemp" } } );

    __real__ZN19wxLogInterposerTempC2Ev( aThis );
}


// wxLogChain::DoLogRecord: the recorded host call while armed, the real function otherwise.
void __wrap__ZN10wxLogChain11DoLogRecordEmRK8wxStringRK15wxLogRecordInfo(
        wxLogChain* aThis, wxLogLevel aLevel, const wxString& aMsg, const wxLogRecordInfo& aInfo )
{
    if( !g_log.armed )
    {
        __real__ZN10wxLogChain11DoLogRecordEmRK8wxStringRK15wxLogRecordInfo( aThis, aLevel, aMsg,
                                                                              aInfo );
        return;
    }

    JSON info = "unknown";

    for( int64_t handle = 0; handle < HANDLES; ++handle )
    {
        if( &aInfo == &g_log.infos[handle] )
            info = handle;
    }

    g_log.calls.push_back( { { "fn", "wxLogInterposerTemp::DoLogRecord" },
                             { "this", static_cast<const wxLog*>( aThis ) == g_log.self
                                               ? JSON( "self" )
                                               : JSON( "other" ) },
                             { "level", aLevel },
                             { "msg", UnitsOf( aMsg ) },
                             { "info", info } } );
}
}


namespace oracle
{
void RegisterIncludeUiP010( REGISTRY& aRegistry )
{
    aRegistry.Add( P010_UNIT, "include/page_info.h, include/printout.h, include/logging.h", run );
}
} // namespace oracle
