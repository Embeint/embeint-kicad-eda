// SPDX-License-Identifier: GPL-3.0-or-later
// Results come from unchanged numeric_evaluator.cpp and canonical mapped Lemon bytes.
#include "registry.h"
#include <libeval/numeric_evaluator.h>
#include <string_utils.h>
#include <algorithm>
#include <cassert>
#include <clocale>
#include <cmath>
#include <cstring>
#include <memory>
#include <optional>

namespace
{
struct LEX_GUARD
{
    std::string bytes; size_t pos = 0; bool active = false, infix = false; char separator = '.';
    static bool old( unsigned char c ) { return std::strchr( "pnumLRFkKMGT", c ) && c != 0; }
    static bool decimal( unsigned char c, char separator, bool infix ) { return c == separator || c == '.' || c == ',' || ( infix && old( c ) ); }
    static void ctype( unsigned char c ) { if( c >= 128 && c != 255 ) throw std::invalid_argument( "negative character passed to ctype" ); }
    unsigned char byte( size_t i ) const { if( i == bytes.size() ) return 0; if( i > bytes.size() ) throw std::invalid_argument( "tokenizer input bounds" ); return bytes[i]; }
    void next()
    {
        if( !active || pos >= bytes.size() ) return;
        while( byte( pos ) == ' ' ) ++pos;
        auto c = byte( pos ); if( !c ) return;
        if( ( c >= '0' && c <= '9' ) || decimal( c, separator, infix ) )
        {
            bool have = false;
            do
            {
                if( decimal( c, separator, infix ) ) { if( have ) return; have = true; }
                c = byte( ++pos );
            } while( ( c >= '0' && c <= '9' ) || decimal( c, separator, infix ) );
            return;
        }
        if( c == '"' ) { ++pos; return; }
        if( c == 0xc2 && byte( pos + 1 ) == 0xb0 ) { pos += 2; return; }
        for( auto name : { "um", "ps/in", "ps/cm", "ps/mm", "fs", "ps", "mm", "cm", "in", "mil", "thou" } )
        {
            size_t n = std::strlen( name );
            if( bytes.size() - pos >= n && bytes.compare( pos, n, name ) == 0 )
            {
                auto after = byte( pos + n ); ctype( after );
                if( !std::isalnum( static_cast<int>( static_cast<signed char>( after ) ) ) ) { pos += n; return; }
            }
        }
        if( infix && old( c ) ) { ++pos; return; }
        ctype( c );
        if( std::isalpha( static_cast<int>( static_cast<signed char>( c ) ) ) )
        {
            do { c = byte( ++pos ); ctype( c ); } while( std::isalnum( static_cast<int>( static_cast<signed char>( c ) ) ) );
        }
        else ++pos;
    }
};
class EXPOSED_EVALUATOR : public NUMERIC_EVALUATOR
{
    wxString held;
public:
    explicit EXPOSED_EVALUATOR( EDA_UNITS u ) : NUMERIC_EVALUATOR( u ) {}
    void Begin( const wxString& s ) { held = s; newString( held ); }
    auto Next() { return getToken(); }
};
// A checked copy is only a domain guard. It never supplies oracle output.
// The canonical generated machine determines exactly whether a missing generated
// semantic double is subsequently read ("1/0;" does not read that value).
struct CHECKED_DOUBLE
{
    bool initialized = false; double value = 0;
    CHECKED_DOUBLE() = default;
    CHECKED_DOUBLE( const CHECKED_DOUBLE& ) = default;
    CHECKED_DOUBLE& operator=( double v ) { value = v; initialized = true; return *this; }
    CHECKED_DOUBLE& operator=( const CHECKED_DOUBLE& v ) { return *this = static_cast<double>( v ); }
    operator double() const { if( !initialized ) throw std::invalid_argument( "indeterminate parser value" ); return value; }
    void representation( const CHECKED_DOUBLE& v ) { initialized = v.initialized; value = v.value; }
};
namespace checked_types
{
struct TokenType
{
    CHECKED_DOUBLE dValue; int iValue = 0; bool valid = false; char text[32]{};
    TokenType() = default;
    TokenType( const TokenType& ) = default;
    TokenType& operator=( const TokenType& v )
    {
        // Aggregate copying of an indeterminate representation is not a numeric
        // read. Explicit generated double assignments still invoke the guard.
        dValue.representation( v.dValue ); valid = v.valid; std::memcpy( text, v.text, 32 ); return *this;
    }
};
}
class GUARDED_EVALUATOR : public EXPOSED_EVALUATOR
{
    void* processParser = nullptr; void* rawParser = nullptr;
    LEX_GUARD lex; bool finished = false, buffer = false, available = true; size_t capacity = 0;
    void Target() const { if( !available ) throw std::invalid_argument( "null evaluator callback" ); }
public:
    explicit GUARDED_EVALUATOR( EDA_UNITS );
    ~GUARDED_EVALUATOR();
    void Begin( const wxString& s )
    {
        auto bytes = s.utf8_str(); if( !bytes.data() ) throw std::invalid_argument( "null UTF-8 input" );
        lex.bytes.assign( bytes.data(), std::strlen( bytes.data() ) ); lex.pos = 0; lex.active = true;
        EXPOSED_EVALUATOR::Begin( s ); buffer = true; capacity = std::max<size_t>( 64, lex.bytes.size() + 1 );
    }
    void Clear() { NUMERIC_EVALUATOR::Clear(); buffer = false; lex.active = false; }
    void Units( EDA_UNITS u ) { SetDefaultUnits( u ); lex.infix = u == EDA_UNITS::UNSCALED; }
    void Locale() { LocaleChanged(); lex.separator = *localeconv()->decimal_point; }
    void parseOk() { Target(); finished = true; NUMERIC_EVALUATOR::parseOk(); }
    void parseError( const char* s ) { Target(); NUMERIC_EVALUATOR::parseError( s ); }
    double GetVar( const wxString& s ) { Target(); return NUMERIC_EVALUATOR::GetVar( s ); }
    void SetVar( const wxString& s, double v ) { Target(); NUMERIC_EVALUATOR::SetVar( s, v ); }
    void parseSetResult( double v )
    {
        Target();
        if( !buffer && capacity ) throw std::invalid_argument( "null evaluator output buffer" );
        NUMERIC_EVALUATOR::parseSetResult( v );
    }
    auto CheckedToken() { lex.next(); return Next(); }
    void ProcessGuard( const wxString& s );
    void Feed( int major, const numEval::TokenType& v, bool target );
    void Init();
    void Finalize();
};
}
namespace checked_parser
{
// Only the preflight copy substitutes a tracked semantic value. The primary
// reference below and numeric_evaluator.cpp compile canonical bytes unchanged.
#define numEval checked_types
#define NUMERIC_EVALUATOR GUARDED_EVALUATOR
#include "reference/libeval/checked_grammar.c"
#undef NUMERIC_EVALUATOR
#undef numEval
}
namespace native_parser
{
#include "reference/libeval/grammar.c"
}
static_assert( sizeof( native_parser::yyParser ) == 5632, "fixed x86-64 parser allocation ABI" );
namespace
{
struct ALLOCATION_SCRIPT { bool success; void* allocated = nullptr; std::vector<size_t> sizes; size_t frees = 0; bool same = false; };
ALLOCATION_SCRIPT* allocationScript = nullptr;
struct ALLOCATION_SCOPE
{
    ALLOCATION_SCRIPT* previous;
    explicit ALLOCATION_SCOPE( ALLOCATION_SCRIPT& s ) : previous( allocationScript ) { allocationScript = &s; }
    ~ALLOCATION_SCOPE() { allocationScript = previous; }
};
void* scriptedMalloc( size_t n )
{
    if( !allocationScript ) return std::malloc( n );
    allocationScript->sizes.push_back( n );
    if( !allocationScript->success ) return nullptr;
    void* p = std::malloc( n ); if( !p ) throw std::bad_alloc(); allocationScript->allocated = p; return p;
}
void scriptedFree( void* p )
{
    if( allocationScript ) { ++allocationScript->frees; allocationScript->same = p == allocationScript->allocated; }
    std::free( p );
}
void* checkedAlloc() { return checked_parser::ParseAlloc( []( size_t ) -> void* { return new checked_parser::yyParser{}; } ); }
void checkedFree( void* p ) { checked_parser::ParseFree( p, []( void* v ) { delete static_cast<checked_parser::yyParser*>( v ); } ); }
checked_types::TokenType checked( const numEval::TokenType& v )
{
    checked_types::TokenType out; out.dValue = v.dValue; out.valid = v.valid; std::strncpy( out.text, v.text, 32 ); return out;
}
GUARDED_EVALUATOR::GUARDED_EVALUATOR( EDA_UNITS u ) : EXPOSED_EVALUATOR( u ) { processParser = checkedAlloc(); rawParser = checkedAlloc(); Units( u ); Locale(); }
GUARDED_EVALUATOR::~GUARDED_EVALUATOR() { checkedFree( processParser ); checkedFree( rawParser ); }
void GUARDED_EVALUATOR::ProcessGuard( const wxString& s )
{
    Begin( s ); finished = false; if( s.IsEmpty() ) return;
    for( ;; )
    {
        auto token = CheckedToken(); auto v = checked( token.value );
        checked_parser::Parse( processParser, token.token, v, this );
        if( finished || token.token == ENDS ) { checked_parser::Parse( processParser, 0, v, this ); break; }
        if( !token.token ) break;
    }
}
void GUARDED_EVALUATOR::Feed( int major, const numEval::TokenType& v, bool target )
{
    available = target;
    try { checked_parser::Parse( rawParser, major, checked( v ), this ); }
    catch( ... ) { available = true; throw; }
    available = true;
}
void GUARDED_EVALUATOR::Init() { checked_parser::ParseInit( rawParser ); }
void GUARDED_EVALUATOR::Finalize() { checked_parser::ParseFinalize( rawParser ); }
}
namespace oracle
{
namespace
{
void fields( const JSON& v, std::initializer_list<const char*> names )
{
    if( !v.is_object() || v.size() != names.size() ) throw std::invalid_argument( "unexpected fields" );
    for( auto name : names ) if( !v.contains( name ) ) throw std::invalid_argument( "unexpected fields" );
}
const JSON& at( const JSON& v, const char* name ) { static const JSON null; return v.is_object() && v.contains( name ) ? v.at( name ) : null; }
void array( const JSON& v, size_t max ) { if( !v.is_array() || v.size() > max ) throw std::invalid_argument( "expected bounded array" ); }
int integer( const JSON& v )
{
    if( !v.is_number_integer() || ( v.is_number_unsigned() && v.get<uint64_t>() > INT32_MAX ) ) throw std::invalid_argument( "expected int32" );
    auto n = v.get<int64_t>(); if( n < INT32_MIN || n > INT32_MAX ) throw std::invalid_argument( "expected int32" ); return n;
}
uint64_t uint( const JSON& v )
{
    if( !v.is_number_integer() || ( !v.is_number_unsigned() && v.get<int64_t>() < 0 ) ) throw std::invalid_argument( "expected uint64" ); return v.get<uint64_t>();
}
unsigned char byte( const JSON& v ) { auto n = uint( v ); if( n > 255 ) throw std::invalid_argument( "expected byte" ); return n; }
bool boolean( const JSON& v ) { if( !v.is_boolean() ) throw std::invalid_argument( "expected boolean" ); return v.get<bool>(); }
double number( const JSON& v ) { auto b = uint( v ); double out; std::memcpy( &out, &b, 8 ); return out; }
uint64_t bits( double v ) { uint64_t out; std::memcpy( &out, &v, 8 ); return out; }
wxString text( const JSON& v )
{
    array( v, 65536 ); std::wstring units; for( const auto& n : v ) units.push_back( static_cast<wchar_t>( integer( n ) ) ); return wxString( units.data(), units.size() );
}
JSON text( const wxString& v ) { JSON out = JSON::array(); for( auto c : v ) out.push_back( static_cast<int32_t>( static_cast<uint32_t>( c.GetValue() ) ) ); return out; }
JSON bytes( const char* p ) { JSON out = JSON::array(); if( p ) while( *p ) out.push_back( static_cast<unsigned char>( *p++ ) ); return out; }
JSON state( const EXPOSED_EVALUATOR& e, const JSON& value ) { return JSON{ { "valid", e.IsValid() }, { "original", text( e.OriginalText() ) }, { "result", text( e.Result() ) }, { "value", value } }; }
JSON run( const JSON& input )
{
    if( !at( input, "kind" ).is_string() ) throw std::invalid_argument( "unknown program kind" ); auto kind = input.at( "kind" ).get<std::string>();
    if( kind == "constants" )
    {
        fields( input, { "kind" } ); return JSON{ { "VAR", VAR }, { "ASSIGN", ASSIGN }, { "SEMCOL", SEMCOL }, { "PLUS", PLUS }, { "MINUS", MINUS }, { "UNIT", UNIT }, { "DIVIDE", DIVIDE }, { "MULT", MULT }, { "ENDS", ENDS }, { "VALUE", VALUE }, { "PARENL", PARENL }, { "PARENR", PARENR } };
    }
    if( kind == "format" ) { fields( input, { "kind", "bits" } ); auto s = UIDouble2Str( number( input.at( "bits" ) ) ); return JSON{ { "bytes", bytes( s.c_str() ) } }; }
    if( kind == "allocation" )
    {
        fields( input, { "kind", "success", "finalize" } ); bool success = boolean( input.at( "success" ) ); bool finalize = boolean( input.at( "finalize" ) );
        ALLOCATION_SCRIPT script{ success }; ALLOCATION_SCOPE scope( script );
        void* p = native_parser::ParseAlloc( scriptedMalloc ); bool allocated = p != nullptr;
        if( p && finalize ) native_parser::ParseFinalize( p );
        native_parser::ParseFree( p, scriptedFree );
        return JSON{ { "allocated", allocated }, { "malloc_sizes", script.sizes }, { "free_calls", script.frees }, { "free_same", script.frees ? JSON( script.same ) : JSON( nullptr ) } };
    }
    if( kind == "helpers" )
    {
        fields( input, { "kind", "byte", "wide", "scaler", "separator", "allow" } ); auto ch = byte( input.at( "byte" ) ); auto w = uint( input.at( "wide" ) );
        if( w > UINT32_MAX ) throw std::invalid_argument( "expected uint32" );
        double b = number( input.at( "scaler" ) ), wide = b; auto sep = byte( input.at( "separator" ) ); auto allow = boolean( input.at( "allow" ) );
        bool bm = NUMERIC_EVALUATOR::IsOldSchoolDecimalSeparator( static_cast<char>( ch ), &b ); bool wm = NUMERIC_EVALUATOR::IsOldSchoolDecimalSeparator( wxUniChar( static_cast<wxUint32>( w ) ), &wide );
        return JSON{ { "byte_match", bm }, { "byte_scaler", bits( b ) }, { "wide_match", wm }, { "wide_scaler", bits( wide ) }, { "decimal", NUMERIC_EVALUATOR::IsDecimalSeparator( static_cast<char>( ch ), static_cast<char>( sep ), allow ) }, { "digit", NUMERIC_EVALUATOR::IsDigit( static_cast<char>( ch ) ) } };
    }
    if( kind != "program" && kind != "parser" ) throw std::invalid_argument( "unknown program kind" );
    fields( input, { "kind", "units", "steps" } ); auto units = static_cast<EDA_UNITS>( integer( input.at( "units" ) ) ); const auto& steps = input.at( "steps" ); array( steps, 4096 );
    auto e = std::make_unique<EXPOSED_EVALUATOR>( units ); auto guard = std::make_unique<GUARDED_EVALUATOR>( units );
    using RAW = std::unique_ptr<void, void(*)(void*)>;
    RAW raw( kind == "parser" ? native_parser::ParseAlloc( std::malloc ) : nullptr, []( void* p ) { native_parser::ParseFree( p, std::free ); } );
    JSON trace = JSON::array();
    for( const auto& step : steps )
    {
        if( !at( step, "op" ).is_string() ) throw std::invalid_argument( "missing operation" ); auto op = step.at( "op" ).get<std::string>();
        if( !e ) throw std::invalid_argument( "destroyed evaluator" );
        if( op == "destroy" ) { fields( step, { "op" } ); raw.reset(); guard.reset(); e.reset(); trace.push_back( JSON{ { "alive", false } } ); continue; }
        JSON value = nullptr;
        if( op == "process" ) { fields( step, { "op", "text" } ); auto s = text( step.at( "text" ) ); guard->ProcessGuard( s ); value = e->Process( s ); }
        else if( op == "begin" ) { fields( step, { "op", "text" } ); auto s = text( step.at( "text" ) ); guard->Begin( s ); e->Begin( s ); }
        else if( op == "token" )
        {
            fields( step, { "op" } ); guard->CheckedToken(); auto t = e->Next(); value = JSON{ { "major", t.token }, { "bits", bits( t.value.dValue ) }, { "valid", t.value.valid }, { "text", bytes( t.value.text ) } };
        }
        else if( op == "set" ) { fields( step, { "op", "name", "bits" } ); auto n = text( step.at( "name" ) ); auto v = number( step.at( "bits" ) ); e->SetVar( n, v ); guard->SetVar( n, v ); }
        else if( op == "get" ) { fields( step, { "op", "name" } ); auto n = text( step.at( "name" ) ); value = bits( e->GetVar( n ) ); guard->GetVar( n ); }
        else if( op == "remove" ) { fields( step, { "op", "name" } ); auto n = text( step.at( "name" ) ); e->RemoveVar( n ); guard->RemoveVar( n ); }
        else if( op == "clear_vars" ) { fields( step, { "op" } ); e->ClearVar(); guard->ClearVar(); }
        else if( op == "clear" ) { fields( step, { "op" } ); e->Clear(); guard->Clear(); }
        else if( op == "units" ) { fields( step, { "op", "units" } ); auto u = static_cast<EDA_UNITS>( integer( step.at( "units" ) ) ); e->SetDefaultUnits( u ); guard->Units( u ); }
        else if( op == "locale" ) { fields( step, { "op" } ); e->LocaleChanged(); guard->Locale(); }
        else if( op == "error" ) { fields( step, { "op" } ); e->parseError( "scripted" ); guard->parseError( "scripted" ); }
        else if( op == "ok" ) { fields( step, { "op" } ); e->parseOk(); guard->parseOk(); }
        else if( op == "result" ) { fields( step, { "op", "bits" } ); auto v = number( step.at( "bits" ) ); guard->parseSetResult( v ); e->parseSetResult( v ); }
        else if( op == "feed" )
        {
            if( step.contains( "target" ) ) fields( step, { "op", "major", "bits", "valid", "text", "target" } );
            else fields( step, { "op", "major", "bits", "valid", "text" } );
            auto major = byte( step.at( "major" ) ); if( major > 12 ) throw std::invalid_argument( "nonterminal parser input" );
            numEval::TokenType v{}; v.dValue = number( step.at( "bits" ) ); v.valid = boolean( step.at( "valid" ) ); const auto& name = step.at( "text" ); array( name, 31 );
            for( size_t i = 0; i < name.size(); i++ ) v.text[i] = byte( name[i] );
            bool target = step.contains( "target" ) ? boolean( step.at( "target" ) ) : true;
            if( !raw ) throw std::invalid_argument( "raw parser not selected" ); guard->Feed( major, v, target ); native_parser::Parse( raw.get(), major, v, target ? e.get() : nullptr );
        }
        else if( op == "init" ) { fields( step, { "op" } ); if( !raw ) throw std::invalid_argument( "raw parser not selected" ); guard->Init(); native_parser::ParseInit( raw.get() ); }
        else if( op == "finalize" ) { fields( step, { "op" } ); if( !raw ) throw std::invalid_argument( "raw parser not selected" ); guard->Finalize(); native_parser::ParseFinalize( raw.get() ); }
        else if( op == "fallback" ) { fields( step, { "op", "token" } ); value = native_parser::ParseFallback( integer( step.at( "token" ) ) ); }
        else throw std::invalid_argument( "unknown evaluator operation" );
        JSON snapshot = state( *e, value );
        if( raw )
        {
            auto p = static_cast<native_parser::yyParser*>( raw.get() ); JSON stack = JSON::array();
            for( auto t = p->yystack; t <= p->yytos; ++t ) stack.push_back( JSON::array( { t->stateno, t->major } ) ); snapshot["stack"] = stack;
        }
        trace.push_back( snapshot );
    }
    return JSON{ { "steps", trace } };
}
}
void RegisterNumericEvaluator( REGISTRY& registry )
{
    registry.Add( "common.libeval.application.ui.p001", "common/libeval/numeric_evaluator.cpp", run );
    registry.Add( "include.libeval.application.thin.replacement.p001", "include/libeval/numeric_evaluator.h", run );
    registry.Add( "build.common.libeval.generated.thin.replacement.p001", "@build/common/libeval/grammar.c", run );
    registry.Add( "build.common.libeval.generated.pure.p001", "@build/common/libeval/grammar.h", run );
}
}
