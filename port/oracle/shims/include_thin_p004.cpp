// SPDX-License-Identifier: GPL-3.0-or-later
// Pinned include/richio.h, stroke_params.h, stroke_params_parser.h and template_fieldnames.h
// (unit include.application.thin.replacement.p004), compiled unchanged.
//
// The headers' inline bodies are the subject: the LINE_READER getters, FILE_LINE_READER::Rewind,
// the OUTPUTFORMATTER and STRING_FORMATTER constructors (genuinely constructed), Finish, Clear,
// GetString and MutableString, every STROKE_PARAMS member the header defines, the
// TEMPLATE_FIELDNAME and TEMPLATES constructors, the enumerations, lists and label macros.
//
// Out-of-line bodies are the genuine pinned sources other archives already compile: richio.cpp,
// dsnlexer.cpp and exceptions.cpp of calculator-reader-reference, color4d.cpp of font-reference.
// The STROKE_PARAMS_PARSER constructor's generated base is the pinned generator's
// stroke_params_lexer.h, and its keyword tables the generated stroke_params_keywords.cpp,
// included at the end of this file (audit.py regenerates both and compares every byte). The Rust
// port defers each of these bodies to its owning unit; the requests that reach one are public
// cases whose genuine reply is retained.
//
// LINE_READER, FILE_LINE_READER, STRING_LINE_READER and INPUTSTREAM_LINE_READER have out-of-line
// constructors only. A "line_reader" request builds a fixture of the class (constructed through
// its genuine constructor, then every protected member overwritten from the request, m_line a
// fresh new[] buffer of m_capacity + 5 bytes) and calls the inline bodies on it; the reply is the
// fixture's state, never a constructor comparison. A "line_reader_construct" request constructs
// the genuine class and reads lines (deferred in Rust). FILE* is a tmpfile() holding the
// request's bytes, wxInputStream a wxMemoryInputStream.
//
// Strings are exchanged as wchar_t units, byte strings as lower-case hex, doubles as IEEE bits.
// Undefined evaluations are refused before the call with "undefined: <operation>"; requests the
// harness bounds with "harness limit: <operation>".
#include "registry.h"
#include <gal/color4d.h>
#include <ki_exception.h>
#include <richio.h>
#include <stroke_params.h>
#include <stroke_params_parser.h>
#include <template_fieldnames.h>
#include <wx/mstream.h>
#include <wx/string.h>
#include <bit>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <iomanip>
#include <limits>
#include <locale>
#include <memory>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

namespace
{
using oracle::JSON;
using KIGFX::COLOR4D;
constexpr const char* THIN_P004_UNIT = "include.application.thin.replacement.p004";
constexpr size_t      MAX_UNITS = 4096;
constexpr size_t      MAX_BYTES = 4096;
constexpr int64_t     MAX_CAPACITY = 4096;
constexpr int64_t     MAX_RESERVE = 65536;
constexpr size_t      MAX_CALLS = 32;
constexpr int64_t     MAX_READS = 8;
constexpr int64_t     MAX_NEST = 64;


// Standard C++ explicit-instantiation access ([temp.explicit] exempts its arguments from access
// checking): the private and protected members the replies report. The pinned headers stay
// unmodified.
template <typename Tag, typename Tag::Type Member>
struct THIN_ACCESS
{
    friend typename Tag::Type Get( Tag ) { return Member; }
};

#define THIN_MEMBER( Name, TypeName, Member )                                                      \
    struct Name                                                                                    \
    {                                                                                              \
        using Type = TypeName;                                                                     \
        friend Type Get( Name );                                                                   \
    };                                                                                             \
    template struct THIN_ACCESS<Name, &Member>;

THIN_MEMBER( BufferTag, std::vector<char> OUTPUTFORMATTER::*, OUTPUTFORMATTER::m_buffer )
THIN_MEMBER( QuoteTag, char ( OUTPUTFORMATTER::* )[2], OUTPUTFORMATTER::quoteChar )
THIN_MEMBER( IuPerMmTag, int STROKE_PARAMS_PARSER::*, STROKE_PARAMS_PARSER::m_iuPerMM )
THIN_MEMBER( LexerReaderTag, LINE_READER* DSNLEXER::*, DSNLEXER::reader )
THIN_MEMBER( GlobalsTag, std::vector<TEMPLATE_FIELDNAME> TEMPLATES::*, TEMPLATES::m_globals )
THIN_MEMBER( ProjectTag, std::vector<TEMPLATE_FIELDNAME> TEMPLATES::*, TEMPLATES::m_project )
THIN_MEMBER( ResolvedTag, std::vector<TEMPLATE_FIELDNAME> TEMPLATES::*, TEMPLATES::m_resolved )
THIN_MEMBER( DirtyTag, bool TEMPLATES::*, TEMPLATES::m_resolvedDirty )
#undef THIN_MEMBER


[[noreturn]] void Fail( const std::string& aMessage )
{
    throw std::invalid_argument( aMessage );
}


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


const JSON& Field( const JSON& aInput, const char* aName )
{
    if( !aInput.is_object() || !aInput.contains( aName ) )
        Fail( "unexpected or missing field" );
    return aInput.at( aName );
}


std::string ReadText( const JSON& aInput, const char* aName )
{
    const JSON& value = Field( aInput, aName );
    if( !value.is_string() )
        Fail( std::string( "expected string: " ) + aName );
    return value.get<std::string>();
}


bool ReadBool( const JSON& aInput, const char* aName )
{
    const JSON& value = Field( aInput, aName );
    if( !value.is_boolean() )
        Fail( std::string( "expected boolean: " ) + aName );
    return value.get<bool>();
}


/// A JSON integer within [aMin, aMax] (refused before any narrowing).
int64_t ReadInteger( const JSON& aValue, int64_t aMin, int64_t aMax, const char* aName )
{
    const std::string message = std::string( "integer out of range: " ) + aName;

    if( !aValue.is_number_integer() )
        Fail( message );

    if( aValue.is_number_unsigned() )
    {
        const uint64_t number = aValue.get<uint64_t>();
        if( aMax < 0 || number > static_cast<uint64_t>( aMax ) )
            Fail( message );
        if( aMin > 0 && number < static_cast<uint64_t>( aMin ) )
            Fail( message );
        return static_cast<int64_t>( number );
    }

    const int64_t number = aValue.get<int64_t>();
    if( number < aMin || number > aMax )
        Fail( message );
    return number;
}


int ReadInt( const JSON& aValue, const char* aName )
{
    return static_cast<int>( ReadInteger( aValue, INT32_MIN, INT32_MAX, aName ) );
}


unsigned ReadUnsigned( const JSON& aValue, const char* aName )
{
    return static_cast<unsigned>( ReadInteger( aValue, 0, UINT32_MAX, aName ) );
}


double DecodeBits( const JSON& aValue )
{
    if( !aValue.is_string() )
        Fail( "expected hex" );
    const std::string text = aValue.get<std::string>();
    if( text.size() != 16 || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
        Fail( "invalid hex" );
    return std::bit_cast<double>( std::stoull( text, nullptr, 16 ) );
}


JSON Bits( double aValue )
{
    std::ostringstream s;
    s.imbue( std::locale::classic() );
    s << std::hex << std::setw( 16 ) << std::setfill( '0' ) << std::bit_cast<uint64_t>( aValue );
    return s.str();
}


std::string HexBytes( const char* aBytes, size_t aCount )
{
    static const char digits[] = "0123456789abcdef";
    std::string       out;

    for( size_t i = 0; i < aCount; ++i )
    {
        const unsigned char c = static_cast<unsigned char>( aBytes[i] );
        out.push_back( digits[c >> 4] );
        out.push_back( digits[c & 15] );
    }

    return out;
}


std::string HexBytes( const std::string& aBytes )
{
    return HexBytes( aBytes.data(), aBytes.size() );
}


/// Lower-case hex of at most aMax bytes.
std::string ReadBytes( const JSON& aValue, const char* aName, size_t aMax = MAX_BYTES )
{
    if( !aValue.is_string() )
        Fail( std::string( "expected hex: " ) + aName );
    const std::string text = aValue.get<std::string>();
    if( text.size() % 2 != 0 || text.size() / 2 > aMax
        || text.find_first_not_of( "0123456789abcdef" ) != std::string::npos )
    {
        Fail( std::string( "invalid hex: " ) + aName );
    }
    std::string out;
    for( size_t i = 0; i < text.size(); i += 2 )
        out.push_back( static_cast<char>( std::stoi( text.substr( i, 2 ), nullptr, 16 ) ) );
    return out;
}


/// A wxString of the request's wchar_t units (at most MAX_UNITS, each a 32-bit value).
wxString ReadUnits( const JSON& aValue, const char* aName )
{
    if( !aValue.is_array() || aValue.size() > MAX_UNITS )
        Fail( std::string( "expected units: " ) + aName );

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


/// The bytes before the first nul of a buffer of aSize bytes, or all of them.
std::string CString( const char* aBuffer, size_t aSize )
{
    size_t length = 0;

    while( length < aSize && aBuffer[length] != '\0' )
        ++length;

    return HexBytes( aBuffer, length );
}


// A colour: the bits of r, g, b and a assigned to a default-constructed COLOR4D, and m_text.
COLOR4D ReadColor( const JSON& aValue )
{
    Keys( aValue, { "r", "g", "b", "a", "text" } );
    COLOR4D color;
    color.r = DecodeBits( aValue.at( "r" ) );
    color.g = DecodeBits( aValue.at( "g" ) );
    color.b = DecodeBits( aValue.at( "b" ) );
    color.a = DecodeBits( aValue.at( "a" ) );

    if( !aValue.at( "text" ).is_null() )
        color.m_text = std::make_shared<wxString>( ReadUnits( aValue.at( "text" ), "text" ) );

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


const JSON& ReadCalls( const JSON& aInput )
{
    const JSON& calls = Field( aInput, "calls" );
    if( !calls.is_array() || calls.size() > MAX_CALLS )
        Fail( "expected calls" );
    return calls;
}


// ---------------------------------------------------------------------------------------------
// Constants

JSON Named( std::initializer_list<std::pair<const char*, int>> aValues )
{
    JSON out = JSON::array();
    for( const auto& [name, value] : aValues )
        out.push_back( JSON::array( { name, value } ) );
    return out;
}


JSON FieldList( std::initializer_list<FIELD_T> aFields )
{
    JSON out = JSON::array();
    for( FIELD_T field : aFields )
        out.push_back( static_cast<int>( field ) );
    return out;
}


JSON Constants()
{
    using LS = LINE_STYLE;
    using WS = WIRE_STYLE;
    using F = FIELD_T;
    using S = TEMPLATES::SCOPE;
    return JSON{
        { "line_reader_line_default_max", LINE_READER_LINE_DEFAULT_MAX },
        { "line_reader_line_initial_size", LINE_READER_LINE_INITIAL_SIZE },
        { "outputfmtbufz", OUTPUTFMTBUFZ },
        { "line_style", Named( { { "DEFAULT", (int) LS::DEFAULT }, { "SOLID", (int) LS::SOLID },
                                 { "FIRST_TYPE", (int) LS::FIRST_TYPE },
                                 { "DASH", (int) LS::DASH }, { "DOT", (int) LS::DOT },
                                 { "DASHDOT", (int) LS::DASHDOT },
                                 { "DASHDOTDOT", (int) LS::DASHDOTDOT },
                                 { "LAST_TYPE", (int) LS::LAST_TYPE } } ) },
        { "wire_style", Named( { { "DEFAULT", (int) WS::DEFAULT }, { "SOLID", (int) WS::SOLID },
                                 { "DASH", (int) WS::DASH }, { "DOT", (int) WS::DOT },
                                 { "DASHDOT", (int) WS::DASHDOT },
                                 { "DASHDOTDOT", (int) WS::DASHDOTDOT } } ) },
        { "field_t", Named( { { "USER", (int) F::USER }, { "REFERENCE", (int) F::REFERENCE },
                              { "VALUE", (int) F::VALUE }, { "FOOTPRINT", (int) F::FOOTPRINT },
                              { "DATASHEET", (int) F::DATASHEET },
                              { "DESCRIPTION", (int) F::DESCRIPTION },
                              { "INTERSHEET_REFS", (int) F::INTERSHEET_REFS },
                              { "SHEET_NAME", (int) F::SHEET_NAME },
                              { "SHEET_FILENAME", (int) F::SHEET_FILENAME },
                              { "SHEET_USER", (int) F::SHEET_USER },
                              { "SHEET_REF_SUFFIX", (int) F::SHEET_REF_SUFFIX } } ) },
        { "mandatory_fields", FieldList( MANDATORY_FIELDS ) },
        { "globallabel_mandatory_fields", FieldList( GLOBALLABEL_MANDATORY_FIELDS ) },
        { "sheet_mandatory_fields", FieldList( SHEET_MANDATORY_FIELDS ) },
        { "translation", Named( { { "UNTRANSLATED", UNTRANSLATED },
                                  { "TRANSLATED", TRANSLATED } } ) },
        { "templates_scope", Named( { { "PROJECT", (int) S::PROJECT },
                                      { "GLOBAL", (int) S::GLOBAL } } ) },
        { "labels", JSON{ { "default_line_style_label", UnitsOf( DEFAULT_LINE_STYLE_LABEL ) },
                          { "default_wire_style_label", UnitsOf( DEFAULT_WIRE_STYLE_LABEL ) },
                          { "indeterminate_style", UnitsOf( INDETERMINATE_STYLE ) } } }
    };
}


// ---------------------------------------------------------------------------------------------
// Line readers

// The abstract LINE_READER made concrete for a fixture; its ReadLine is never called.
class BASE_READER : public LINE_READER
{
public:
    BASE_READER() : LINE_READER() {}
    explicit BASE_READER( unsigned aMax ) : LINE_READER( aMax ) {}

    char* ReadLine() override { throw std::logic_error( "the fixture ReadLine is never called" ); }
};


// A reader class with access to its protected members. It adds no members; constructing one
// runs the genuine constructor of BASE.
template <typename BASE>
class READER : public BASE
{
public:
    using BASE::BASE;

    // Overwrite the LINE_READER members (m_line: a new[] buffer of aBufferSize bytes holding
    // aLine, the rest zero; ~LINE_READER releases it with delete[]).
    void Install( const JSON& aState, bool aNull, const std::string& aLine, size_t aBufferSize )
    {
        delete[] this->m_line;
        this->m_line = nullptr;

        if( !aNull )
        {
            this->m_line = new char[aBufferSize]();
            std::memcpy( this->m_line, aLine.data(), aLine.size() );
        }

        this->m_length = ReadUnsigned( aState.at( "length" ), "length" );
        this->m_lineNum = ReadUnsigned( aState.at( "line_num" ), "line_num" );
        this->m_capacity = ReadUnsigned( aState.at( "capacity" ), "capacity" );
        this->m_maxLineLength = ReadUnsigned( aState.at( "max_line_length" ), "max_line_length" );
        this->m_source = ReadUnits( aState.at( "source" ), "source" );
    }

    // The LINE_READER members, m_line as its full fixture buffer.
    JSON FixtureState( size_t aBufferSize ) const
    {
        return JSON{ { "length", this->m_length },
                     { "line_num", this->m_lineNum },
                     { "line", this->m_line ? JSON( HexBytes( this->m_line, aBufferSize ) ) : JSON() },
                     { "capacity", this->m_capacity },
                     { "max_line_length", this->m_maxLineLength },
                     { "source", UnitsOf( this->m_source ) } };
    }

    // The LINE_READER members of a genuinely constructed reader: the m_length bytes of m_line
    // (each written; new[] leaves the rest indeterminate, and a ReadLine that throws leaves the
    // line without its nul).
    JSON GenuineState() const
    {
        return JSON{ { "length", this->m_length },
                     { "line_num", this->m_lineNum },
                     { "line", this->m_line ? JSON( HexBytes( this->m_line, this->m_length ) )
                                            : JSON() },
                     { "capacity", this->m_capacity },
                     { "max_line_length", this->m_maxLineLength },
                     { "source", UnitsOf( this->m_source ) } };
    }

    char* LineBuffer() const { return this->m_line; }
};


// STRING_LINE_READER's copy constructor, which a using-declaration does not inherit.
class STRING_COPY : public STRING_LINE_READER
{
public:
    explicit STRING_COPY( const STRING_LINE_READER& aStartingPoint ) :
            STRING_LINE_READER( aStartingPoint )
    {
    }
};


class FILE_READER : public READER<FILE_LINE_READER>
{
public:
    using READER<FILE_LINE_READER>::READER;

    void SetFile( FILE* aFile, bool aOwn )
    {
        m_fp = aFile;
        m_iOwn = aOwn;
    }

    bool Own() const { return m_iOwn; }
};


class STRING_READER : public READER<STRING_LINE_READER>
{
public:
    using READER<STRING_LINE_READER>::READER;

    void SetLines( const std::string& aLines, size_t aNdx )
    {
        m_lines = aLines;
        m_ndx = aNdx;
    }

    JSON Extras() const { return JSON{ { "lines", HexBytes( m_lines ) }, { "ndx", m_ndx } }; }
};


class STREAM_READER : public READER<INPUTSTREAM_LINE_READER>
{
public:
    using READER<INPUTSTREAM_LINE_READER>::READER;

    void SetStream( wxInputStream* aStream ) { m_stream = aStream; }
    bool HasStream() const { return m_stream != nullptr; }
};


// A tmpfile() holding aContent, positioned at aPosition; aEof reads past the end to set the
// end-of-file indicator. The caller closes it unless a reader owns it.
FILE* MakeFile( const std::string& aContent, long aPosition, bool aEof )
{
    FILE* file = std::tmpfile();

    if( !file )
        throw std::runtime_error( "tmpfile failed" );

    if( std::fwrite( aContent.data(), 1, aContent.size(), file ) != aContent.size()
        || std::fflush( file ) != 0 || std::fseek( file, aPosition, SEEK_SET ) != 0 )
    {
        std::fclose( file );
        throw std::runtime_error( "tmpfile setup failed" );
    }

    if( aEof && std::fgetc( file ) != EOF )
    {
        std::fclose( file );
        throw std::runtime_error( "tmpfile end-of-file setup failed" );
    }

    return file;
}


JSON FileState( FILE* aFile )
{
    if( !aFile )
        return JSON();

    return JSON{ { "position", std::ftell( aFile ) },
                 { "eof", std::feof( aFile ) != 0 },
                 { "error", std::ferror( aFile ) != 0 } };
}


JSON LinePointer( const char* aPointer, const char* aLine, size_t aBufferSize )
{
    if( !aPointer )
        return JSON();

    return JSON{ { "offset", aPointer - aLine },
                 { "c_string", CString( aPointer, aBufferSize - ( aPointer - aLine ) ) } };
}


JSON LineReaderFixture( const JSON& aInput )
{
    Keys( aInput, { "op", "fixture", "calls" } );
    const JSON&       f = aInput.at( "fixture" );
    const std::string kind = ReadText( f, "kind" );

    if( kind == "base" )
        Keys( f, { "kind", "length", "line_num", "line", "capacity", "max_line_length", "source" } );
    else if( kind == "file" )
        Keys( f, { "kind", "length", "line_num", "line", "capacity", "max_line_length", "source",
                   "own", "file" } );
    else if( kind == "string" )
        Keys( f, { "kind", "length", "line_num", "line", "capacity", "max_line_length", "source",
                   "lines", "ndx" } );
    else if( kind == "inputstream" )
        Keys( f, { "kind", "length", "line_num", "line", "capacity", "max_line_length", "source",
                   "stream" } );
    else
        Fail( "unknown reader kind" );

    // Validate the whole request before any effect.
    const unsigned capacity = ReadUnsigned( f.at( "capacity" ), "capacity" );
    ReadUnsigned( f.at( "length" ), "length" );
    ReadUnsigned( f.at( "line_num" ), "line_num" );
    ReadUnsigned( f.at( "max_line_length" ), "max_line_length" );
    ReadUnits( f.at( "source" ), "source" );

    if( capacity > MAX_CAPACITY )
        Fail( "integer out of range: capacity" );

    const size_t bufferSize = capacity + 5;
    const bool   nullLine = f.at( "line" ).is_null();
    std::string  line;

    if( !nullLine )
    {
        line = ReadBytes( f.at( "line" ), "line", MAX_BYTES + 5 );

        if( line.size() > bufferSize )
            Fail( "line exceeds capacity + 5" );
    }

    std::string fileContent, lines, streamContent;
    long        filePosition = 0;
    bool        fileEof = false, nullFile = true, own = false, nullStream = true;
    size_t      ndx = 0;

    if( kind == "file" )
    {
        own = ReadBool( f, "own" );
        const JSON& file = f.at( "file" );
        nullFile = file.is_null();

        if( !nullFile )
        {
            Keys( file, { "content", "position", "eof" } );
            fileContent = ReadBytes( file.at( "content" ), "content" );
            filePosition = static_cast<long>( ReadInteger( file.at( "position" ), 0,
                                                           (int64_t) fileContent.size(), "position" ) );
            fileEof = ReadBool( file, "eof" );

            if( fileEof && filePosition != (long) fileContent.size() )
                Fail( "eof requires the end position" );
        }
    }
    else if( kind == "string" )
    {
        lines = ReadBytes( f.at( "lines" ), "lines" );
        ndx = static_cast<size_t>( ReadInteger( f.at( "ndx" ), 0, (int64_t) lines.size(), "ndx" ) );
    }
    else if( kind == "inputstream" )
    {
        nullStream = f.at( "stream" ).is_null();

        if( !nullStream )
            streamContent = ReadBytes( f.at( "stream" ), "stream" );
    }

    const JSON& calls = ReadCalls( aInput );

    for( const JSON& call : calls )
    {
        if( !call.is_string() )
            Fail( "expected call name" );

        const std::string name = call.get<std::string>();

        if( name == "rewind" )
        {
            if( kind != "file" )
                Fail( "rewind is no member of this reader" );
            if( nullFile )
                Fail( "undefined: rewind( nullptr ) in FILE_LINE_READER::Rewind" );
        }
        else if( name != "get_source" && name != "line" && name != "char_ptr"
                 && name != "line_number" && name != "length" )
        {
            Fail( "unknown call" );
        }
    }

    // Build the fixture.
    std::unique_ptr<LINE_READER>          reader;
    READER<BASE_READER>*                  base = nullptr;
    FILE_READER*                          fileReader = nullptr;
    STRING_READER*                        stringReader = nullptr;
    STREAM_READER*                        streamReader = nullptr;
    FILE*                                 file = nullptr;
    std::unique_ptr<wxMemoryInputStream>  stream;

    // Each fixture is reached through its own class for Install and the extras.
    auto install = [&]( auto* aReader )
    {
        aReader->Install( f, nullLine, line, bufferSize );
    };

    if( kind == "base" )
    {
        auto owned = std::make_unique<READER<BASE_READER>>( 0u );
        base = owned.get();
        install( base );
        reader = std::move( owned );
    }
    else if( kind == "file" )
    {
        if( !nullFile )
            file = MakeFile( fileContent, filePosition, fileEof );

        auto owned = std::make_unique<FILE_READER>( file, wxString(), false );
        fileReader = owned.get();
        install( fileReader );
        fileReader->SetFile( file, own );
        reader = std::move( owned );
    }
    else if( kind == "string" )
    {
        auto owned = std::make_unique<STRING_READER>( std::string(), wxString() );
        stringReader = owned.get();
        install( stringReader );
        stringReader->SetLines( lines, ndx );
        reader = std::move( owned );
    }
    else
    {
        if( !nullStream )
            stream = std::make_unique<wxMemoryInputStream>( streamContent.data(), streamContent.size() );

        auto owned = std::make_unique<STREAM_READER>( stream.get(), wxString() );
        streamReader = owned.get();
        install( streamReader );
        reader = std::move( owned );
    }

    auto lineBuffer = [&]() -> const char*
    {
        if( base )
            return base->LineBuffer();
        if( fileReader )
            return fileReader->LineBuffer();
        if( stringReader )
            return stringReader->LineBuffer();
        return streamReader->LineBuffer();
    };

    LINE_READER& r = *reader;
    JSON         results = JSON::array();

    for( const JSON& call : calls )
    {
        const std::string name = call.get<std::string>();

        if( name == "get_source" )
            results.push_back( UnitsOf( r.GetSource() ) );
        else if( name == "line" )
            results.push_back( LinePointer( r.Line(), lineBuffer(), bufferSize ) );
        else if( name == "char_ptr" )
            results.push_back( LinePointer( static_cast<char*>( r ), lineBuffer(), bufferSize ) );
        else if( name == "line_number" )
            results.push_back( r.LineNumber() );
        else if( name == "length" )
            results.push_back( r.Length() );
        else
        {
            static_cast<FILE_LINE_READER*>( fileReader )->Rewind();
            results.push_back( JSON() );
        }
    }

    JSON state;

    if( base )
        state = base->FixtureState( bufferSize );
    else if( fileReader )
    {
        state = fileReader->FixtureState( bufferSize );
        state["own"] = fileReader->Own();
        state["file"] = FileState( file );
    }
    else if( stringReader )
    {
        state = stringReader->FixtureState( bufferSize );
        // A named object: before C++23 a range-for does not extend a temporary's lifetime
        // through items().
        const JSON extras = stringReader->Extras();

        for( const auto& [key, value] : extras.items() )
            state[key] = value;
    }
    else
    {
        state = streamReader->FixtureState( bufferSize );
        state["stream"] = streamReader->HasStream();
    }

    reader.reset();

    if( file && !own )
        std::fclose( file );

    return JSON{ { "calls", std::move( results ) }, { "state", std::move( state ) } };
}


// Reads aReads lines from a genuinely constructed reader, each reply its pointer and state.
template <typename R>
JSON ReadLines( R& aReader, int64_t aReads )
{
    JSON reads = JSON::array();

    for( int64_t i = 0; i < aReads; ++i )
    {
        try
        {
            const char* line = aReader.ReadLine();
            JSON        returned;

            if( line )
            {
                returned = JSON{ { "offset", line - aReader.LineBuffer() },
                                 { "c_string", CString( line, std::numeric_limits<size_t>::max() ) } };
            }

            reads.push_back( JSON{ { "returned", returned }, { "state", aReader.GenuineState() } } );
        }
        catch( const IO_ERROR& error )
        {
            reads.push_back( JSON{ { "io_error", UnitsOf( error.Problem() ) },
                                   { "state", aReader.GenuineState() } } );
            break;
        }
    }

    return reads;
}


// The lines FILE_LINE_READER::ReadLine would read from aContent, each with its newline.
std::vector<size_t> LineLengths( const std::string& aContent, int64_t aReads )
{
    std::vector<size_t> lengths;
    size_t              start = 0;

    for( int64_t i = 0; i < aReads && start < aContent.size(); ++i )
    {
        const size_t newline = aContent.find( '\n', start );
        const size_t end = newline == std::string::npos ? aContent.size() : newline + 1;
        lengths.push_back( end - start );
        start = end;
    }

    return lengths;
}


JSON LineReaderConstruct( const JSON& aInput )
{
    const std::string kind = ReadText( aInput, "kind" );

    if( kind == "base" )
    {
        Keys( aInput, { "op", "kind", "max" } );
        const JSON& maxValue = aInput.at( "max" );
        std::unique_ptr<READER<BASE_READER>> reader;

        if( maxValue.is_null() )
            reader = std::make_unique<READER<BASE_READER>>();
        else
            reader = std::make_unique<READER<BASE_READER>>( ReadUnsigned( maxValue, "max" ) );

        return JSON{ { "state", reader->GenuineState() } };
    }

    if( kind == "string" || kind == "string_copy" )
    {
        if( kind == "string" )
            Keys( aInput, { "op", "kind", "text", "source", "reads" } );
        else
            Keys( aInput, { "op", "kind", "text", "source", "reads", "copy_reads" } );

        const std::string text = ReadBytes( aInput.at( "text" ), "text" );
        const wxString    source = ReadUnits( aInput.at( "source" ), "source" );
        const int64_t     reads = ReadInteger( aInput.at( "reads" ), 0, MAX_READS, "reads" );
        int64_t           copyReads = 0;

        if( kind == "string_copy" )
            copyReads = ReadInteger( aInput.at( "copy_reads" ), 0, MAX_READS, "copy_reads" );

        READER<STRING_LINE_READER> reader( text, source );
        JSON result{ { "state", reader.GenuineState() }, { "reads", ReadLines( reader, reads ) } };

        if( kind == "string_copy" )
        {
            READER<STRING_COPY> copy( static_cast<const STRING_LINE_READER&>( reader ) );
            result["copy_state"] = copy.GenuineState();
            result["copy_reads"] = ReadLines( copy, copyReads );
        }

        return result;
    }

    if( kind == "file" )
    {
        Keys( aInput, { "op", "kind", "content", "name", "own", "start", "max", "reads" } );
        const std::string content = ReadBytes( aInput.at( "content" ), "content" );
        const wxString    name = ReadUnits( aInput.at( "name" ), "name" );
        const JSON&       ownValue = aInput.at( "own" );
        const JSON&       startValue = aInput.at( "start" );
        const JSON&       maxValue = aInput.at( "max" );
        const int64_t     reads = ReadInteger( aInput.at( "reads" ), 0, MAX_READS, "reads" );

        // Each default argument is used exactly when it and every later one are absent.
        if( ( ownValue.is_null() && !startValue.is_null() )
            || ( startValue.is_null() && !maxValue.is_null() ) )
        {
            Fail( "default arguments must be trailing" );
        }

        const bool     own = ownValue.is_null() ? true : ownValue.is_boolean() && ownValue.get<bool>();
        if( !ownValue.is_null() && !ownValue.is_boolean() )
            Fail( "expected boolean: own" );
        const unsigned start = startValue.is_null() ? 0u : ReadUnsigned( startValue, "start" );
        const unsigned max = maxValue.is_null() ? (unsigned) LINE_READER_LINE_DEFAULT_MAX
                                                : ReadUnsigned( maxValue, "max" );

        // With aMaxLineLength == UINT_MAX, m_capacity becomes 0 (aMaxLineLength + 1 wraps), the
        // buffer holds 5 bytes, and expandCapacity never grows it: ReadLine writes past it on a
        // line of 5 or more bytes.
        if( max == UINT32_MAX )
        {
            for( size_t length : LineLengths( content, reads ) )
            {
                if( length >= 5 )
                    Fail( "undefined: FILE_LINE_READER::ReadLine writes past m_line when "
                          "aMaxLineLength is UINT_MAX" );
            }
        }

        FILE* file = MakeFile( content, 0, false );
        JSON  result;

        {
            std::unique_ptr<READER<FILE_LINE_READER>> reader;

            if( ownValue.is_null() )
                reader = std::make_unique<READER<FILE_LINE_READER>>( file, name );
            else if( startValue.is_null() )
                reader = std::make_unique<READER<FILE_LINE_READER>>( file, name, own );
            else if( maxValue.is_null() )
                reader = std::make_unique<READER<FILE_LINE_READER>>( file, name, own, start );
            else
                reader = std::make_unique<READER<FILE_LINE_READER>>( file, name, own, start, max );

            result = JSON{ { "state", reader->GenuineState() },
                           { "reads", ReadLines( *reader, reads ) },
                           { "file", FileState( file ) } };
        }

        if( !own )
            std::fclose( file );

        return result;
    }

    if( kind == "inputstream" )
    {
        Keys( aInput, { "op", "kind", "content", "source", "reads" } );
        const std::string   content = ReadBytes( aInput.at( "content" ), "content" );
        const wxString      source = ReadUnits( aInput.at( "source" ), "source" );
        const int64_t       reads = ReadInteger( aInput.at( "reads" ), 0, MAX_READS, "reads" );
        wxMemoryInputStream stream( content.data(), content.size() );
        READER<INPUTSTREAM_LINE_READER> reader( &stream, source );
        return JSON{ { "state", reader.GenuineState() }, { "reads", ReadLines( reader, reads ) } };
    }

    Fail( "unknown reader kind" );
}


// ---------------------------------------------------------------------------------------------
// STRING_FORMATTER

bool DeferredCall( const std::string& aName )
{
    return aName == "print" || aName == "indent" || aName == "quotes" || aName == "quotew"
           || aName == "get_quote_char" || aName == "strip_useless";
}


JSON StringFormatter( const JSON& aInput )
{
    Keys( aInput, { "op", "args", "calls" } );
    const JSON& args = aInput.at( "args" );

    if( !args.is_array() || args.size() > 2 )
        Fail( "expected args" );

    const int  reserve = args.size() >= 1 ? ReadInt( args.at( 0 ), "reserve" ) : OUTPUTFMTBUFZ;
    const char quote = args.size() == 2
                               ? static_cast<char>( ReadInteger( args.at( 1 ), -128, 127, "quote" ) )
                               : '"';

    if( reserve > MAX_RESERVE )
        Fail( "harness limit: an OUTPUTFORMATTER buffer above 65536 bytes" );

    const JSON& calls = ReadCalls( aInput );

    for( size_t i = 0; i < calls.size(); ++i )
    {
        const JSON&       call = calls.at( i );
        const std::string name = ReadText( call, "call" );

        if( name == "get_string" || name == "clear" || name == "finish" || name == "strip_useless" )
            Keys( call, { "call" } );
        else if( name == "append" || name == "assign" || name == "quotes"
                 || name == "get_quote_char" )
        {
            Keys( call, { "call", "bytes" } );
            ReadBytes( call.at( "bytes" ), "bytes" );
        }
        else if( name == "quotew" )
        {
            Keys( call, { "call", "units" } );
            ReadUnits( call.at( "units" ), "units" );
        }
        else if( name == "indent" )
        {
            Keys( call, { "call", "nest" } );
            ReadInteger( call.at( "nest" ), -MAX_NEST, MAX_NEST, "nest" );
        }
        else if( name == "print" )
        {
            Keys( call, { "call", "nest", "text" } );
            if( !call.at( "nest" ).is_null() )
                ReadInteger( call.at( "nest" ), -MAX_NEST, MAX_NEST, "nest" );
            ReadBytes( call.at( "text" ), "text" );
        }
        else
            Fail( "unknown call" );

        if( DeferredCall( name ) && i + 1 != calls.size() )
            Fail( "a call reaching an out-of-line body must be the last" );
    }

    std::unique_ptr<STRING_FORMATTER> formatter;

    try
    {
        if( args.empty() )
            formatter = std::make_unique<STRING_FORMATTER>();
        else if( args.size() == 1 )
            formatter = std::make_unique<STRING_FORMATTER>( reserve );
        else
            formatter = std::make_unique<STRING_FORMATTER>( reserve, quote );
    }
    catch( const std::length_error& error )
    {
        return JSON{ { "threw", JSON{ { "type", "std::length_error" }, { "what", error.what() } } } };
    }

    OUTPUTFORMATTER& base = *formatter;
    JSON             results = JSON::array();

    for( const JSON& call : calls )
    {
        const std::string name = call.at( "call" ).get<std::string>();
        const bool        empty = ( base.*Get( BufferTag() ) ).empty();

        if( name == "get_string" )
            results.push_back( HexBytes( formatter->GetString() ) );
        else if( name == "append" )
        {
            formatter->MutableString().append( ReadBytes( call.at( "bytes" ), "bytes" ) );
            results.push_back( JSON() );
        }
        else if( name == "assign" )
        {
            formatter->MutableString() = ReadBytes( call.at( "bytes" ), "bytes" );
            results.push_back( JSON() );
        }
        else if( name == "clear" )
        {
            formatter->Clear();
            results.push_back( JSON() );
        }
        else if( name == "finish" )
            results.push_back( base.Finish() );
        else if( name == "strip_useless" )
        {
            // isspace( *i ) of a plain char: a negative value other than EOF is undefined.
            for( char c : formatter->GetString() )
            {
                if( c < 0 && c != EOF )
                    Fail( "undefined: isspace() of a negative char in STRING_FORMATTER::StripUseless" );
            }

            formatter->StripUseless();
            results.push_back( JSON() );
        }
        else if( name == "quotes" )
            results.push_back( HexBytes( base.Quotes( ReadBytes( call.at( "bytes" ), "bytes" ) ) ) );
        else if( name == "quotew" )
            results.push_back( HexBytes( base.Quotew( ReadUnits( call.at( "units" ), "units" ) ) ) );
        else if( name == "get_quote_char" )
        {
            const std::string wrapee = ReadBytes( call.at( "bytes" ), "bytes" );
            const char*       quoteChar = base.GetQuoteChar( wrapee.c_str() );
            results.push_back( JSON{ { "is_quote_char", quoteChar == ( base.*Get( QuoteTag() ) ) },
                                     { "c_string", CString( quoteChar, 2 ) } } );
        }
        else if( name == "indent" )
        {
            const int nest = static_cast<int>( call.at( "nest" ).get<int64_t>() );

            // Indent's sprint passes &m_buffer[0] of the empty vector to vsnprintf.
            if( nest > 0 && empty )
                Fail( "undefined: &m_buffer[0] of an empty OUTPUTFORMATTER buffer" );

            results.push_back( base.Indent( nest ) );
        }
        else
        {
            const std::string text = ReadBytes( call.at( "text" ), "text" );

            if( empty )
                Fail( "undefined: &m_buffer[0] of an empty OUTPUTFORMATTER buffer" );

            if( call.at( "nest" ).is_null() )
                results.push_back( base.Print( "%s", text.c_str() ) );
            else
                results.push_back( base.Print( static_cast<int>( call.at( "nest" ).get<int64_t>() ),
                                               "%s", text.c_str() ) );
        }
    }

    const std::vector<char>& buffer = base.*Get( BufferTag() );
    const char( &quoteChar )[2] = base.*Get( QuoteTag() );
    bool zero = true;

    for( char c : buffer )
        zero = zero && c == '\0';

    JSON state{ { "buffer_size", buffer.size() },
                { "buffer_zero", zero },
                { "quote_char", JSON::array( { (int) quoteChar[0], (int) quoteChar[1] } ) },
                { "string", HexBytes( formatter->GetString() ) } };

    // Destroyed through the base pointer: ~OUTPUTFORMATTER is virtual.
    std::unique_ptr<OUTPUTFORMATTER> owner( formatter.release() );
    owner.reset();
    return JSON{ { "calls", std::move( results ) }, { "state", std::move( state ) } };
}


// ---------------------------------------------------------------------------------------------
// STROKE_PARAMS

// Each argument is read in order (a constructor call's argument order is unspecified).
STROKE_PARAMS MakeStroke( const JSON& aArgs )
{
    if( !aArgs.is_array() || aArgs.size() > 3 )
        Fail( "expected args" );

    if( aArgs.empty() )
        return STROKE_PARAMS();

    const int width = ReadInt( aArgs.at( 0 ), "width" );

    if( aArgs.size() == 1 )
        return STROKE_PARAMS( width );

    const LINE_STYLE style = static_cast<LINE_STYLE>( ReadInt( aArgs.at( 1 ), "line_style" ) );

    if( aArgs.size() == 2 )
        return STROKE_PARAMS( width, style );

    const COLOR4D color = ReadColor( aArgs.at( 2 ) );
    return STROKE_PARAMS( width, style, color );
}


JSON StrokeState( const STROKE_PARAMS& aStroke )
{
    return JSON{ { "width", aStroke.GetWidth() },
                 { "line_style", static_cast<int>( aStroke.GetLineStyle() ) },
                 { "color", ColorJSON( aStroke.GetColor() ) } };
}


JSON Stroke( const JSON& aInput )
{
    Keys( aInput, { "op", "args", "calls" } );
    STROKE_PARAMS stroke = MakeStroke( aInput.at( "args" ) );
    const JSON&   calls = ReadCalls( aInput );

    // Validate every call before the first effect.
    for( const JSON& call : calls )
    {
        const std::string name = ReadText( call, "call" );

        if( name == "get_width" || name == "get_line_style" || name == "get_color"
            || name == "eq_self" )
            Keys( call, { "call" } );
        else if( name == "set_width" || name == "set_line_style" )
        {
            Keys( call, { "call", "value" } );
            ReadInt( call.at( "value" ), "value" );
        }
        else if( name == "set_color" )
        {
            Keys( call, { "call", "color" } );
            ReadColor( call.at( "color" ) );
        }
        else if( name == "eq" || name == "ne" )
        {
            Keys( call, { "call", "other" } );
            MakeStroke( call.at( "other" ) );
        }
        else
            Fail( "unknown call" );
    }

    JSON results = JSON::array();

    for( const JSON& call : calls )
    {
        const std::string name = call.at( "call" ).get<std::string>();

        if( name == "get_width" )
            results.push_back( stroke.GetWidth() );
        else if( name == "set_width" )
        {
            stroke.SetWidth( ReadInt( call.at( "value" ), "value" ) );
            results.push_back( JSON() );
        }
        else if( name == "get_line_style" )
            results.push_back( static_cast<int>( stroke.GetLineStyle() ) );
        else if( name == "set_line_style" )
        {
            stroke.SetLineStyle( static_cast<LINE_STYLE>( ReadInt( call.at( "value" ), "value" ) ) );
            results.push_back( JSON() );
        }
        else if( name == "get_color" )
        {
            const COLOR4D first = stroke.GetColor();
            const COLOR4D second = stroke.GetColor();
            JSON          color = ColorJSON( first );
            // Two copies share the member's text (std::shared_ptr copies).
            color["text_shared"] = first.m_text && first.m_text == second.m_text;
            results.push_back( std::move( color ) );
        }
        else if( name == "set_color" )
        {
            stroke.SetColor( ReadColor( call.at( "color" ) ) );
            results.push_back( JSON() );
        }
        else if( name == "eq_self" )
            results.push_back( stroke == stroke );
        else if( name == "eq" )
            results.push_back( stroke == MakeStroke( call.at( "other" ) ) );
        else
            results.push_back( stroke != MakeStroke( call.at( "other" ) ) );
    }

    return JSON{ { "calls", std::move( results ) }, { "state", StrokeState( stroke ) } };
}


// ---------------------------------------------------------------------------------------------
// TEMPLATE_FIELDNAME, TEMPLATES, STROKE_PARAMS_PARSER

JSON FieldnameState( const TEMPLATE_FIELDNAME& aField )
{
    return JSON{ { "name", UnitsOf( aField.m_Name ) },
                 { "visible", aField.m_Visible },
                 { "url", aField.m_URL } };
}


JSON TemplateFieldname( const JSON& aInput )
{
    const std::string ctor = ReadText( aInput, "ctor" );

    if( ctor == "default" )
    {
        Keys( aInput, { "op", "ctor" } );
        TEMPLATE_FIELDNAME field;
        return JSON{ { "field", FieldnameState( field ) } };
    }

    if( ctor == "name" )
    {
        Keys( aInput, { "op", "ctor", "name" } );
        TEMPLATE_FIELDNAME field( ReadUnits( aInput.at( "name" ), "name" ) );
        return JSON{ { "field", FieldnameState( field ) } };
    }

    if( ctor == "copy" )
    {
        Keys( aInput, { "op", "ctor", "source" } );
        const JSON& source = aInput.at( "source" );
        Keys( source, { "name", "visible", "url" } );
        TEMPLATE_FIELDNAME original( ReadUnits( source.at( "name" ), "name" ) );
        original.m_Visible = ReadBool( source, "visible" );
        original.m_URL = ReadBool( source, "url" );
        TEMPLATE_FIELDNAME copy( original );
        return JSON{ { "field", FieldnameState( copy ) }, { "source", FieldnameState( original ) } };
    }

    Fail( "unknown constructor" );
}


JSON Templates( const JSON& aInput )
{
    Keys( aInput, { "op" } );
    TEMPLATES templates;
    auto      list = [&]( const std::vector<TEMPLATE_FIELDNAME>& aList )
    {
        JSON out = JSON::array();
        for( const TEMPLATE_FIELDNAME& field : aList )
            out.push_back( FieldnameState( field ) );
        return out;
    };
    return JSON{ { "globals", list( templates.*Get( GlobalsTag() ) ) },
                 { "project", list( templates.*Get( ProjectTag() ) ) },
                 { "resolved", list( templates.*Get( ResolvedTag() ) ) },
                 { "resolved_dirty", templates.*Get( DirtyTag() ) } };
}


JSON Parser( const JSON& aInput )
{
    Keys( aInput, { "op", "reader", "iu_per_mm" } );
    const JSON& readerValue = aInput.at( "reader" );
    const int   iuPerMm = ReadInt( aInput.at( "iu_per_mm" ), "iu_per_mm" );
    std::unique_ptr<STRING_LINE_READER> reader;

    if( !readerValue.is_null() )
    {
        Keys( readerValue, { "text", "source" } );
        const std::string text = ReadBytes( readerValue.at( "text" ), "text" );
        reader = std::make_unique<STRING_LINE_READER>( text,
                                                       ReadUnits( readerValue.at( "source" ), "source" ) );
    }

    STROKE_PARAMS_PARSER parser( reader.get(), iuPerMm );
    return JSON{ { "iu_per_mm", parser.*Get( IuPerMmTag() ) },
                 { "reader_is_argument", parser.*Get( LexerReaderTag() ) == reader.get() } };
}


JSON Run( const JSON& aInput )
{
    const std::string op = ReadText( aInput, "op" );

    if( op == "constants" )
    {
        Keys( aInput, { "op" } );
        return Constants();
    }
    if( op == "line_reader" )
        return LineReaderFixture( aInput );
    if( op == "line_reader_construct" )
        return LineReaderConstruct( aInput );
    if( op == "string_formatter" )
        return StringFormatter( aInput );
    if( op == "stroke" )
        return Stroke( aInput );
    if( op == "template_fieldname" )
        return TemplateFieldname( aInput );
    if( op == "templates" )
        return Templates( aInput );
    if( op == "parser" )
        return Parser( aInput );

    Fail( "unknown operation" );
}
} // namespace


namespace oracle
{
void RegisterIncludeThinP004( REGISTRY& aRegistry )
{
    aRegistry.Add( THIN_P004_UNIT,
                   "include/richio.h include/stroke_params.h include/stroke_params_parser.h "
                   "include/template_fieldnames.h",
                   Run );
}
} // namespace oracle


// The pinned generator's keyword tables of STROKE_PARAMS_LEXER (audit.py regenerates and
// compares this file and stroke_params_lexer.h byte for byte).
#include <stroke_params_keywords.cpp>
