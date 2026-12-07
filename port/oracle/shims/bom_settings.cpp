// SPDX-License-Identifier: GPL-3.0-or-later
#include "registry.h"
#include "isolation.h"
#include <settings/bom_settings.h>
#include <wx/debug.h>
#include <cstring>
#include <iomanip>
#include <sstream>
#include <type_traits>
namespace oracle
{
static void Fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto n : names ) if( !v.contains( n ) ) throw std::invalid_argument( "unexpected fields" );
}
static int64_t Signed( const JSON& v, int64_t min, int64_t max, const char* message )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > uint64_t( max ) ) )
        throw std::invalid_argument( message );
    const auto n = v.get<int64_t>();
    if( n < min || n > max ) throw std::invalid_argument( message );
    return n;
}
static uint64_t Unsigned( const JSON& v, uint64_t max, const char* message )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) )
        throw std::invalid_argument( message );
    const auto n = v.get<uint64_t>();
    if( n > max ) throw std::invalid_argument( message );
    return n;
}
static bool Flag( const JSON& v )
{
    if( !v.is_boolean() ) throw std::invalid_argument( "expected boolean" );
    return v.get<bool>();
}
static wxString Text( const JSON& v )
{
    if( !v.is_array() || v.size() > 128 ) throw std::invalid_argument( "expected at most 128 wide units" );
    std::wstring units;
    for( const auto& n : v ) units.push_back( static_cast<wchar_t>( Signed( n, INT32_MIN, INT32_MAX, "wide unit outside int32" ) ) );
    return wxString( units.data(), units.size() );
}
static JSON TextState( const wxString& text )
{
    JSON result = JSON::array();
    for( wchar_t unit : text.ToStdWstring() ) result.push_back( static_cast<int32_t>( unit ) );
    return result;
}
struct BUDGET { size_t nodes = 4096, bytes = 32768; };
static std::string Bytes( const JSON& v, size_t max, BUDGET& budget )
{
    if( !v.is_array() || v.size() > max ) throw std::invalid_argument( "invalid JSON wire bytes" );
    if( v.size() > budget.bytes ) throw std::invalid_argument( "JSON wire budget" );
    budget.bytes -= v.size();
    std::string result;
    for( const auto& n : v ) result.push_back( static_cast<char>( Unsigned( n, 255, "invalid JSON wire bytes" ) ) );
    return result;
}
static JSON ByteState( const std::string& bytes )
{
    JSON out = JSON::array(); for( unsigned char b : bytes ) out.push_back( b ); return out;
}
static JSON ReadJson( const JSON& v, BUDGET& budget, size_t depth = 0 )
{
    if( depth > 8 || !budget.nodes ) throw std::invalid_argument( "JSON wire budget" );
    --budget.nodes;
    if( !v.is_array() || v.empty() || !v.at( 0 ).is_string() ) throw std::invalid_argument( "invalid JSON wire" );
    const auto tag = v.at( 0 ).get<std::string>();
    if( v.size() != ( tag == "null" ? 1 : 2 ) ) throw std::invalid_argument( "invalid JSON wire" );
    if( tag == "null" ) return nullptr;
    const auto& value = v.at( 1 );
    if( tag == "bool" )
    { if( !value.is_boolean() ) throw std::invalid_argument( "invalid JSON wire" ); return value.get<bool>(); }
    if( tag == "i64" ) return Signed( value, INT64_MIN, INT64_MAX, "invalid JSON wire" );
    if( tag == "u64" ) return Unsigned( value, UINT64_MAX, "invalid JSON wire" );
    if( tag == "f64" )
    {
        if( !value.is_string() ) throw std::invalid_argument( "invalid JSON wire" );
        const auto s = value.get<std::string>();
        if( s.size() != 16 || s.find_first_not_of( "0123456789abcdefABCDEF" ) != std::string::npos ) throw std::invalid_argument( "invalid JSON wire" );
        uint64_t bits = std::stoull( s, nullptr, 16 ); double number; std::memcpy( &number, &bits, 8 ); return JSON( number );
    }
    if( tag == "str" ) return JSON( Bytes( value, 1024, budget ) );
    if( tag == "array" )
    {
        if( !value.is_array() || value.size() > 64 ) throw std::invalid_argument( "invalid JSON wire" );
        JSON out = JSON::array(); for( const auto& item : value ) out.push_back( ReadJson( item, budget, depth + 1 ) ); return out;
    }
    if( tag == "object" )
    {
        if( !value.is_array() || value.size() > 64 ) throw std::invalid_argument( "invalid JSON wire" );
        JSON out = JSON::object();
        for( const auto& pair : value )
        {
            if( !pair.is_array() || pair.size() != 2 ) throw std::invalid_argument( "invalid JSON wire" );
            const auto key = Bytes( pair.at( 0 ), 128, budget );
            out[key] = ReadJson( pair.at( 1 ), budget, depth + 1 );
        }
        return out;
    }
    throw std::invalid_argument( "invalid JSON wire" );
}
static JSON JsonState( const JSON& value )
{
    if( value.is_null() ) return JSON::array( { "null" } );
    if( value.is_boolean() ) return JSON::array( { "bool", value.get<bool>() } );
    if( value.is_number_unsigned() ) return JSON::array( { "u64", value.get<uint64_t>() } );
    if( value.is_number_integer() ) return JSON::array( { "i64", value.get<int64_t>() } );
    if( value.is_number_float() )
    {
        const auto n = value.get<double>(); uint64_t bits; std::memcpy( &bits, &n, 8 );
        std::ostringstream s; s << std::hex << std::setfill( '0' ) << std::setw( 16 ) << bits;
        return JSON::array( { "f64", s.str() } );
    }
    if( value.is_string() ) return JSON::array( { "str", ByteState( value.get<std::string>() ) } );
    JSON children = JSON::array();
    if( value.is_array() ) { for( const auto& v : value ) children.push_back( JsonState( v ) ); return JSON::array( { "array", children } ); }
    for( auto it = value.begin(); it != value.end(); ++it ) children.push_back( JSON::array( { ByteState( it.key() ), JsonState( it.value() ) } ) );
    return JSON::array( { "object", children } );
}
static BOM_FIELD ReadField( const JSON& v )
{
    Fields( v, { "name", "label", "show", "group_by" } );
    return BOM_FIELD{ Text( v.at( "name" ) ), Text( v.at( "label" ) ), Flag( v.at( "show" ) ), Flag( v.at( "group_by" ) ) };
}
static BOM_PRESET ReadView( const JSON& v )
{
    Fields( v, { "name", "read_only", "fields_ordered", "sort_field", "sort_asc", "filter_string", "filter_scope", "group_symbols", "exclude_dnp", "include_excluded_from_bom" } );
    const auto& fields = v.at( "fields_ordered" );
    if( !fields.is_array() || fields.size() > 32 ) throw std::invalid_argument( "expected at most 32 fields" );
    BOM_PRESET out;
    out.name = Text( v.at( "name" ) ); out.readOnly = Flag( v.at( "read_only" ) );
    for( const auto& f : fields ) out.fieldsOrdered.push_back( ReadField( f ) );
    out.sortField = Text( v.at( "sort_field" ) ); out.sortAsc = Flag( v.at( "sort_asc" ) );
    out.filterString = Text( v.at( "filter_string" ) );
    out.filterScope = static_cast<BOM_FILTER_SCOPE>( Signed( v.at( "filter_scope" ), INT32_MIN, INT32_MAX, "scope outside int32" ) );
    out.groupSymbols = Flag( v.at( "group_symbols" ) ); out.excludeDNP = Flag( v.at( "exclude_dnp" ) );
    out.includeExcludedFromBOM = Flag( v.at( "include_excluded_from_bom" ) ); return out;
}
static BOM_FMT_PRESET ReadFormat( const JSON& v )
{
    Fields( v, { "name", "read_only", "field_delimiter", "string_delimiter", "ref_delimiter", "ref_range_delimiter", "keep_tabs", "keep_line_breaks", "include_byte_order_mark" } );
    return BOM_FMT_PRESET{ Text( v.at( "name" ) ), Flag( v.at( "read_only" ) ), Text( v.at( "field_delimiter" ) ), Text( v.at( "string_delimiter" ) ), Text( v.at( "ref_delimiter" ) ), Text( v.at( "ref_range_delimiter" ) ), Flag( v.at( "keep_tabs" ) ), Flag( v.at( "keep_line_breaks" ) ), Flag( v.at( "include_byte_order_mark" ) ) };
}
static JSON Snapshot( const BOM_FIELD& f )
{ return JSON{ { "name", TextState( f.name ) }, { "label", TextState( f.label ) }, { "show", f.show }, { "group_by", f.groupBy } }; }
static JSON Snapshot( const BOM_PRESET& p )
{
    JSON fields = JSON::array(); for( const auto& f : p.fieldsOrdered ) fields.push_back( Snapshot( f ) );
    return JSON{ { "name", TextState( p.name ) }, { "read_only", p.readOnly }, { "fields_ordered", fields }, { "sort_field", TextState( p.sortField ) }, { "sort_asc", p.sortAsc }, { "filter_string", TextState( p.filterString ) }, { "filter_scope", static_cast<int>( p.filterScope ) }, { "group_symbols", p.groupSymbols }, { "exclude_dnp", p.excludeDNP }, { "include_excluded_from_bom", p.includeExcludedFromBOM } };
}
static JSON Snapshot( const BOM_FMT_PRESET& p )
{ return JSON{ { "name", TextState( p.name ) }, { "read_only", p.readOnly }, { "field_delimiter", TextState( p.fieldDelimiter ) }, { "string_delimiter", TextState( p.stringDelimiter ) }, { "ref_delimiter", TextState( p.refDelimiter ) }, { "ref_range_delimiter", TextState( p.refRangeDelimiter ) }, { "keep_tabs", p.keepTabs }, { "keep_line_breaks", p.keepLineBreaks }, { "include_byte_order_mark", p.includeByteOrderMark } }; }
template<class T> static T Read( const JSON& v )
{ if constexpr( std::is_same_v<T, BOM_FIELD> ) return ReadField( v ); else if constexpr( std::is_same_v<T, BOM_PRESET> ) return ReadView( v ); else return ReadFormat( v ); }
template<class T> static bool BuiltinValid( const std::string& name )
{
    if constexpr( std::is_same_v<T, BOM_PRESET> ) return name == "default_editing" || name == "grouped_by_value" || name == "grouped_by_value_footprint" || name == "attributes";
    else if constexpr( std::is_same_v<T, BOM_FMT_PRESET> ) return name == "csv" || name == "tsv" || name == "semicolons";
    else return false;
}
template<class T> static T Builtin( const std::string& name )
{
    if constexpr( std::is_same_v<T, BOM_PRESET> )
    { if( name == "default_editing" ) return T::DefaultEditing(); if( name == "grouped_by_value" ) return T::GroupedByValue(); if( name == "grouped_by_value_footprint" ) return T::GroupedByValueFootprint(); return T::Attributes(); }
    else if constexpr( std::is_same_v<T, BOM_FMT_PRESET> )
    { if( name == "csv" ) return T::CSV(); if( name == "tsv" ) return T::TSV(); return T::Semicolons(); }
    else throw std::invalid_argument( "unknown builtin" );
}
template<class T> static JSON List()
{
    if constexpr( std::is_same_v<T, BOM_FIELD> ) throw std::invalid_argument( "no field builtin list" );
    else { JSON out = JSON::array(); for( const auto& p : T::BuiltInPresets() ) out.push_back( Snapshot( p ) ); return out; }
}
static thread_local unsigned* assertionCounter = nullptr;
static void OnAssert( const wxString&, int, const wxString&, const wxString&, const wxString& )
{ if( assertionCounter ) ++*assertionCounter; }
struct ASSERT_HOST
{
    wxAssertHandler_t previous; unsigned count = 0;
    ASSERT_HOST() : previous( wxSetAssertHandler( OnAssert ) ) { assertionCounter = &count; }
    ~ASSERT_HOST() { assertionCounter = nullptr; wxSetAssertHandler( previous ); }
};
template<class T> static JSON Run( const JSON& input )
{
    ASSERT_HOST host;
    T state = input.at( "initial" ).is_null() ? T{} : Read<T>( input.at( "initial" ) );
    Flag( input.at( "returning_assert" ) );
    const auto& steps = input.at( "steps" );
    if( !steps.is_array() || steps.size() > 16 ) throw std::invalid_argument( "expected at most 16 steps" );
    BUDGET budget;
    // Store wire-decoded JSON values so execution uses exactly the validated values.
    std::vector<JSON> decoded( steps.size() );
    for( size_t i = 0; i < steps.size(); ++i )
    {
        const auto& step = steps.at( i );
        if( !step.is_object() || !step.contains( "op" ) || !step.at( "op" ).is_string() ) throw std::invalid_argument( "expected operation" );
        const auto op = step.at( "op" ).get<std::string>();
        if( op == "set" || op == "compare" ) { Fields( step, { "op", "value" } ); Read<T>( step.at( "value" ) ); }
        else if( op == "from" || op == "to" ) { Fields( step, { "op", "value" } ); decoded[i] = ReadJson( step.at( "value" ), budget ); }
        else if( op == "builtin" )
        { Fields( step, { "op", "name" } ); if( !step.at( "name" ).is_string() || !BuiltinValid<T>( step.at( "name" ).get<std::string>() ) ) throw std::invalid_argument( "unknown builtin" ); }
        else if( op == "list" )
        { Fields( step, { "op" } ); if constexpr( std::is_same_v<T, BOM_FIELD> ) throw std::invalid_argument( "no field builtin list" ); }
        else throw std::invalid_argument( "unknown operation" );
    }
    JSON results = JSON::array();
    for( size_t i = 0; i < steps.size(); ++i )
    {
        const auto& step = steps.at( i ); const auto op = step.at( "op" ).get<std::string>(); JSON result;
        try
        {
            if( op == "set" ) { state = Read<T>( step.at( "value" ) ); result = JSON{ { "status", "ok" } }; }
            else if( op == "builtin" ) { state = Builtin<T>( step.at( "name" ).get<std::string>() ); result = JSON{ { "status", "ok" } }; }
            else if( op == "list" ) result = JSON{ { "status", "ok" }, { "presets", List<T>() } };
            else if( op == "compare" )
            { const T other = Read<T>( step.at( "value" ) ); result = JSON{ { "status", "ok" }, { "eq", state == other }, { "ne", state != other }, { "lt", state < other }, { "reverse_lt", other < state } }; }
            else if( op == "from" ) { ::from_json( decoded[i], state ); result = JSON{ { "status", "ok" } }; }
            else { JSON j = decoded[i]; host.count = 0; ::to_json( j, state ); result = JSON{ { "status", "ok" }, { "json", JsonState( j ) }, { "assertions", host.count } }; }
        }
        catch( const nlohmann::json::exception& e ) { result = JSON{ { "status", "json_exception" }, { "id", e.id }, { "message", e.what() } }; }
        results.push_back( JSON{ { "result", result }, { "state", Snapshot( state ) } } );
    }
    return JSON{ { "results", results }, { "state", Snapshot( state ) } };
}
void RegisterBomSettings( REGISTRY& registry )
{
    registry.Add( "common.settings.application.thin.replacement.p001", "common/settings/bom_settings.cpp", []( const JSON& input )
    {
        Fields( input, { "kind", "initial", "steps", "returning_assert" } );
        if( !input.at( "kind" ).is_string() ) throw std::invalid_argument( "unknown kind" );
        const auto kind = input.at( "kind" ).get<std::string>();
        if( kind != "field" && kind != "view" && kind != "format" ) throw std::invalid_argument( "unknown kind" );
        return RunIsolated( [&]() { if( kind == "field" ) return Run<BOM_FIELD>( input ); if( kind == "view" ) return Run<BOM_PRESET>( input ); return Run<BOM_FMT_PRESET>( input ); } );
    } );
}
} // namespace oracle
