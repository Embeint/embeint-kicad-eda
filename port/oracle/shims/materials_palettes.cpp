// SPDX-License-Identifier: GPL-3.0-or-later
// Genuine unchanged pinned catalogs and inline classes provide all native results.
#include "registry.h"
#include <common_data.h>
#include <pcb_calculator_utils.h>
#include <transline_ident.h>
#include <board_stackup_manager/stackup_predefined_prms.h>
#include <board_stackup_manager/panel_board_stackup.h>
#include <clocale>
#include <cstring>
#include <limits>
#include <optional>

namespace oracle
{
namespace
{
constexpr auto CALC = "pcb_calculator.application.thin.replacement.p001";
constexpr auto STACK = "pcbnew.board_stackup_manager.application.ui.p003";
void fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto name : names ) if( !v.contains( name ) ) throw std::invalid_argument( "unexpected fields" );
}
const JSON& at( const JSON& v, const char* name )
{
    static const JSON null;
    return v.is_object() && v.contains( name ) ? v.at( name ) : null;
}
void array( const JSON& v, size_t bound )
{
    if( !v.is_array() || v.size() > bound ) throw std::invalid_argument( "expected bounded array" );
}
int integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT32_MAX ) )
        throw std::invalid_argument( "expected int32" );
    auto n = v.get<int64_t>();
    if( n < INT32_MIN || n > INT32_MAX ) throw std::invalid_argument( "expected int32" );
    return static_cast<int>( n );
}
bool boolean( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected boolean" );
    return v.get<bool>();
}
wxString text( const JSON& v )
{
    array( v, 4096 ); std::wstring units;
    for( const auto& value : v ) units.push_back( static_cast<wchar_t>( integer( value ) ) );
    return wxString( units.data(), units.size() );
}
JSON text( const wxString& v )
{
    JSON units = JSON::array();
    for( auto c : v ) units.push_back( static_cast<int32_t>( static_cast<uint32_t>( c.GetValue() ) ) );
    return units;
}
JSON texts( const wxArrayString& v )
{
    JSON out = JSON::array(); for( const auto& value : v ) out.push_back( text( value ) ); return out;
}
BOARD_STACKUP_ITEM_TYPE kind( const JSON& v )
{
    auto n = integer( v );
    if( n < 0 || n > 7 ) throw std::invalid_argument( "undefined stackup enum conversion" );
    return static_cast<BOARD_STACKUP_ITEM_TYPE>( n );
}
uint64_t bits( double value ) { uint64_t out; std::memcpy( &out, &value, 8 ); return out; }
JSON color( const KIGFX::COLOR4D& v ) { return JSON::array( { bits( v.r ), bits( v.g ), bits( v.b ), bits( v.a ) } ); }
JSON fab( const FAB_LAYER_COLOR& v, BOARD_STACKUP_ITEM_TYPE type )
{
    return JSON{ { "name", text( v.GetName() ) }, { "color", color( v.GetColor( type ) ) }, { "gerber", text( v.GetColorAsString() ) } };
}
std::optional<double> converted( const wxString& v )
{
    // ToDouble can return false after assigning a prefix. Distinct sentinels
    // distinguish an untouched out-parameter even when the parsed value is NaN.
    double left = 123.25, right = -456.5;
    v.ToDouble( &left ); v.ToDouble( &right );
    if( left == 123.25 && right == -456.5 ) return {};
    return left;
}
void guardMatch( const wxArrayString& list, const wxString& value )
{
    wxString cvalue = value; cvalue.Replace( ',', '.' );
    for( const auto& row : list )
    {
        if( row.IsEmpty() ) break;
        wxString token = row.BeforeFirst( ' ' ); token.Replace( ',', '.' );
        if( token == cvalue ) return;
    }
    const auto separator = *localeconv()->decimal_point;
    if( separator == ',' ) cvalue.Replace( '.', ',' );
    auto current = converted( cvalue );
    for( const auto& row : list )
    {
        if( row.IsEmpty() ) break;
        wxString token = row.BeforeFirst( ' ' );
        if( separator == ',' ) token.Replace( '.', ',' );
        auto candidate = converted( token );
        if( !current ) throw std::invalid_argument( "indeterminate match value" );
        if( !candidate ) throw std::invalid_argument( "indeterminate list value" );
        if( *current == *candidate ) return;
    }
}
JSON calculator( const JSON& input )
{
    if( !at( input, "kind" ).is_string() ) throw std::invalid_argument( "unknown program kind" );
    auto op = input.at( "kind" ).get<std::string>();
    if( op == "catalogs" )
    {
        fields( input, { "kind" } );
        return JSON{ { "dielectric", texts( StandardRelativeDielectricConstantList() ) },
                     { "loss", texts( StandardLossTangentList() ) }, { "resistivity", texts( StandardResistivityList() ) },
                     { "conductor", texts( StandardCableConductorList() ) }, { "temperature", texts( StandardCableTempCoefList() ) } };
    }
    if( op == "match" )
    {
        fields( input, { "kind", "list", "value" } ); array( input.at( "list" ), 1024 );
        wxArrayString list; for( const auto& row : input.at( "list" ) ) list.Add( text( row ) );
        auto value = text( input.at( "value" ) ); guardMatch( list, value );
        int index = 0; auto found = findMatch( list, value, index );
        return JSON{ { "found", found }, { "index", index } };
    }
    if( op == "transline" )
    {
        fields( input, { "kind", "type" } ); auto n = integer( input.at( "type" ) );
        if( n < 0 || n > 15 ) throw std::invalid_argument( "undefined transline enum conversion" );
        // No transmission-line constructor or private list is fabricated by this
        // headless adapter. These three inline methods remain compile-checked.
        throw UNPORTED( "TRANSLINE_IDENT::TRANSLINE_IDENT", "pcb_calculator.application.ui.p001" );
    }
    throw std::invalid_argument( "unknown program kind" );
}
JSON stackup( const JSON& input )
{
    if( !at( input, "kind" ).is_string() ) throw std::invalid_argument( "unknown program kind" );
    auto op = input.at( "kind" ).get<std::string>();
    if( op == "palette_identity" )
    {
        fields( input, { "kind", "left", "right" } );
        auto left = kind( input.at( "left" ) ); auto right = kind( input.at( "right" ) );
        const auto& a = GetStandardColors( left ); const auto& b = GetStandardColors( right );
        JSON sameName = nullptr;
        if( !a.empty() && !b.empty() ) sameName = &GetStandardColorName( left, 0 ) == &GetStandardColorName( right, 0 );
        return JSON{ { "same_list", &a == &b }, { "same_name", sameName } };
    }
    if( op == "finishes" )
    {
        fields( input, { "kind", "translate" } );
        return JSON{ { "values", texts( GetStandardCopperFinishes( boolean( input.at( "translate" ) ) ) ) } };
    }
    if( op == "palette" )
    {
        fields( input, { "kind", "type" } ); auto type = kind( input.at( "type" ) ); JSON values = JSON::array();
        for( const auto& v : GetStandardColors( type ) ) values.push_back( fab( v, type ) );
        return JSON{ { "values", values }, { "user_index", GetColorUserDefinedListIdx( type ) }, { "not_specified", text( NotSpecifiedPrm() ) } };
    }
    if( op == "index" )
    {
        fields( input, { "kind", "type", "index", "op" } ); auto type = kind( input.at( "type" ) );
        auto index = integer( input.at( "index" ) ); const auto& name = input.at( "op" );
        if( name == "custom" ) return JSON{ { "value", IsCustomColorIdx( type, index ) } };
        if( name != "default" && name != "name" && name != "color" ) throw std::invalid_argument( "unknown index operation" );
        auto actual = name == "default" ? GetColorUserDefinedListIdx( type ) : index;
        if( actual < 0 || static_cast<size_t>( actual ) >= GetStandardColors( type ).size() ) throw std::invalid_argument( "stackup color index out of bounds" );
        if( name == "default" ) return JSON{ { "value", color( GetDefaultUserColor( type ) ) } };
        if( name == "color" ) return JSON{ { "value", color( GetStandardColor( type, index ) ) } };
        return JSON{ { "value", text( GetStandardColorName( type, index ) ) } };
    }
    if( op == "color" )
    {
        fields( input, { "kind", "type", "init" } ); auto type = kind( input.at( "type" ) ); const auto& init = input.at( "init" );
        if( init.is_null() ) return fab( FAB_LAYER_COLOR(), type );
        fields( init, { "name", "rgba" } ); auto name = text( init.at( "name" ) ); const auto& a = init.at( "rgba" ); array( a, 4 );
        if( a.size() != 4 ) throw std::invalid_argument( "expected four channels" );
        unsigned char channels[4];
        for( size_t i = 0; i < 4; i++ )
        {
            auto n = integer( a[i] ); if( n < 0 || n > 255 ) throw std::invalid_argument( "channel out of range" ); channels[i] = n;
        }
        return fab( FAB_LAYER_COLOR( name, wxColor( channels[0], channels[1], channels[2], channels[3] ) ), type );
    }
    if( op == "normalized" )
    {
        fields( input, { "kind", "name" } ); return JSON{ { "value", IsColorNameNormalized( text( input.at( "name" ) ) ) } };
    }
    if( op == "row" )
    {
        fields( input, { "kind", "sub_item", "row" } ); auto sub = integer( input.at( "sub_item" ) ); auto row = integer( input.at( "row" ) );
        BOARD_STACKUP_ROW_UI_ITEM value( nullptr, sub, row );
        return JSON{ { "item_null", value.m_Item == nullptr }, { "sub_item", value.m_SubItem }, { "row", value.m_Row }, { "enabled", value.m_isEnabled },
                     { "controls_null", JSON::array( { value.m_Icon == nullptr, value.m_LayerName == nullptr, value.m_LayerTypeCtrl == nullptr,
                         value.m_MaterialCtrl == nullptr, value.m_MaterialButt == nullptr, value.m_ThicknessCtrl == nullptr,
                         value.m_ThicknessLockCtrl == nullptr, value.m_ColorCtrl == nullptr, value.m_EpsilonCtrl == nullptr,
                         value.m_LossTgCtrl == nullptr, value.m_SpecFreqCtrl == nullptr, value.m_SpecFreqUnitsCtrl == nullptr,
                         value.m_DielectricModelCtrl == nullptr } ) }, { "color", color( value.m_UserColor ) } };
    }
    if( op == "panel" )
    {
        fields( input, { "kind" } ); throw UNPORTED( "PANEL_SETUP_BOARD_STACKUP::PANEL_SETUP_BOARD_STACKUP", "pcbnew.board_stackup_manager.application.ui.p002" );
    }
    throw std::invalid_argument( "unknown program kind" );
}
// Type-check owned inaccessible continuations without constructing fake private
// state, exposing a private member, changing pinned classes, or claiming parity.
[[maybe_unused]] void translineHeader( TRANSLINE_IDENT& v, TRANSLINE_PRM* p ) { v.AddPrm( p ); v.GetPrm( 0 ); v.GetPrmsCount(); }
[[maybe_unused]] const BOARD_STACKUP& panelHeader( const PANEL_SETUP_BOARD_STACKUP& panel ) { return panel.GetStackup(); }
}
void RegisterMaterialsPalettes( REGISTRY& registry )
{
    registry.Add( CALC, "pcb_calculator/common_data.cpp", calculator );
    registry.Add( STACK, "pcbnew/board_stackup_manager/stackup_predefined_prms.cpp", stackup );
}
}
