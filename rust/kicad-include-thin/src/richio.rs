// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/richio.h`: line readers and output formatters (unit [`crate::UNIT`]).
//!
//! Ported from the header: the three limit macros, every inline body (`LINE_READER::GetSource`,
//! `Line`, `operator char*`, `LineNumber`, `Length`, `FILE_LINE_READER::Rewind`, the
//! `OUTPUTFORMATTER` constructor, destructor and `Finish`, the `STRING_FORMATTER` constructor,
//! `Clear`, `GetString` and `MutableString`) and each class's members.
//!
//! `LINE_READER` is the object-safe [`LineReader`] trait over [`LineReaderState`] (its protected
//! members): `ReadLine` is required (pure virtual), `GetSource` and `LineNumber` are provided
//! with their header bodies (virtual, overridable), and `Line`, `operator char*` and `Length` are
//! the blanket-implemented [`LineReaderExt`] (non-virtual). `OUTPUTFORMATTER` is
//! [`OutputFormatter`] over [`OutputFormatterState`] (its private members) with
//! [`OutputFormatterExt`] for `Print`, `Indent` and `Quotew`.
//!
//! Every body in `common/richio.cpp` returns [`ThinError::Unported`] naming
//! [`RICHIO_CPP_UNIT`]: the `LINE_READER` constructor and `expandCapacity`, every reader
//! constructor, destructor and `ReadLine` override, `FileLength`, `CurPos`, `SafeReadFile`,
//! `GetQuoteChar`, `Print`, `Indent`, `Quotes`, `Quotew`, `STRING_FORMATTER::StripUseless` and
//! `write`, and the two file formatters. The private `sprint` and `vprint` are reached only
//! through `Print` and `Indent`; their owner ports them with those bodies.

use alloc::vec::Vec;
use core::ffi::CStr;

use kicad_map_helpers::{WChar, WxString};

use crate::deferred::{FormatMode, PrintfArg};
use crate::{unported, ThinError, ThinResult, RICHIO_CPP_UNIT, VECTOR_LENGTH_ERROR};

/// `#define LINE_READER_LINE_DEFAULT_MAX 16000000`.
pub const LINE_READER_LINE_DEFAULT_MAX: u32 = 16_000_000;

/// `#define LINE_READER_LINE_INITIAL_SIZE 5000`.
pub const LINE_READER_LINE_INITIAL_SIZE: u32 = 5000;

/// `#define OUTPUTFMTBUFZ 500`: the default buffer size of any `OUTPUTFORMATTER`.
pub const OUTPUTFMTBUFZ: i32 = 500;

/// `'"'`, the default quote character of the formatter constructors (`char`, signed here).
pub const DEFAULT_QUOTE_CHAR: i8 = 0x22;

/// `wxT( "wt" )`, the default `aMode` of the file formatter constructors.
pub const DEFAULT_FILE_MODE: &[WChar] = &[0x77, 0x74];

/// `wxString SafeReadFile( const wxString& aFilePath, const wxString& aReadType )`.
pub fn safe_read_file(file_path: &WxString, read_type: &WxString) -> ThinResult<WxString> {
    let _ = (file_path, read_type);
    // UNPORTED(common.application.ui.p033): SafeReadFile
    unported("SafeReadFile", RICHIO_CPP_UNIT)
}

/// A `FILE*` the host opened. `None` where one is held is the null pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileHandle(pub u64);

/// A `wxInputStream*` the host owns (`INPUTSTREAM_LINE_READER` takes no ownership).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InputStreamHandle(pub u64);

/// A `SIBLING_TEMP_FILE` the file formatters own through `std::unique_ptr`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SiblingTempFileHandle(pub u64);

/// The C library calls of the inline bodies, implemented by the host that owns the `FILE`s.
pub trait FileHost {
    /// `void rewind( FILE* stream )`: position the stream at its start and clear its error and
    /// end-of-file indicators. The handle is never the null pointer here.
    fn rewind(&mut self, file: FileHandle);
}

// ---------------------------------------------------------------------------------------------
// LINE_READER

/// `LINE_READER`'s protected members.
#[derive(Debug)]
pub struct LineReaderState {
    /// `unsigned m_length`: no. bytes in line before trailing nul.
    pub length: u32,
    /// `unsigned m_lineNum`.
    pub line_num: u32,
    /// `char* m_line`: the buffer it points to (the read line of UTF8 text), `None` for the null
    /// pointer.
    pub line: Option<Vec<u8>>,
    /// `unsigned m_capacity`: no. bytes allocated for line.
    pub capacity: u32,
    /// `unsigned m_maxLineLength`: maximum allowed capacity using resizing.
    pub max_line_length: u32,
    /// `wxString m_source`: origin of text lines, e.g. filename or "clipboard".
    pub source: WxString,
}

impl LineReaderState {
    /// `LINE_READER( unsigned aMaxLineLength = LINE_READER_LINE_DEFAULT_MAX )`.
    pub fn new(max_line_length: u32) -> ThinResult<Self> {
        let _ = max_line_length;
        // UNPORTED(common.application.ui.p033): LINE_READER::LINE_READER
        unported("LINE_READER::LINE_READER", RICHIO_CPP_UNIT)
    }

    /// `void expandCapacity( unsigned aNewsize )` (protected).
    pub fn expand_capacity(&mut self, new_size: u32) -> ThinResult<()> {
        let _ = new_size;
        // UNPORTED(common.application.ui.p033): LINE_READER::expandCapacity
        unported("LINE_READER::expandCapacity", RICHIO_CPP_UNIT)
    }
}

/// `LINE_READER`'s virtual interface. `dyn LineReader` is the `LINE_READER*` callers hold.
pub trait LineReader {
    /// The protected members of the `LINE_READER` base.
    fn line_reader(&self) -> &LineReaderState;

    /// The protected members of the `LINE_READER` base, for writing.
    fn line_reader_mut(&mut self) -> &mut LineReaderState;

    /// `virtual char* ReadLine() = 0`: the beginning of the read line (`m_line`), or `None` for
    /// `NULL` at end of file.
    fn read_line(&mut self) -> ThinResult<Option<&[u8]>>;

    /// `virtual const wxString& GetSource() const { return m_source; }`.
    fn get_source(&self) -> &WxString {
        &self.line_reader().source
    }

    /// `virtual unsigned LineNumber() const { return m_lineNum; }`.
    fn line_number(&self) -> u32 {
        self.line_reader().line_num
    }
}

/// `LINE_READER`'s non-virtual inline members, for every reader.
pub trait LineReaderExt: LineReader {
    /// `char* Line() const { return m_line; }`: the buffer, `None` for the null pointer.
    fn line(&self) -> Option<&[u8]> {
        self.line_reader().line.as_deref()
    }

    /// `operator char* () const { return Line(); }`.
    fn as_char_ptr(&self) -> Option<&[u8]> {
        self.line()
    }

    /// `unsigned Length() const { return m_length; }`.
    fn length(&self) -> u32 {
        self.line_reader().length
    }
}

impl<T: LineReader + ?Sized> LineReaderExt for T {}

/// `FILE_LINE_READER`: a `LINE_READER` that reads from an open file.
#[derive(Debug)]
pub struct FileLineReader {
    /// The `LINE_READER` base.
    pub base: LineReaderState,
    /// `bool m_iOwn`: if I own the file, I'll promise to close it, else not.
    pub i_own: bool,
    /// `FILE* m_fp`: I may own this file, but might not.
    pub fp: Option<FileHandle>,
}

impl FileLineReader {
    /// The default `aStartingLineNumber` of both constructors.
    pub const DEFAULT_STARTING_LINE_NUMBER: u32 = 0;
    /// The default `doOwn` of the `FILE*` constructor.
    pub const DEFAULT_DO_OWN: bool = true;

    /// `FILE_LINE_READER( const wxString& aFileName, unsigned aStartingLineNumber = 0,
    /// unsigned aMaxLineLength = LINE_READER_LINE_DEFAULT_MAX )`.
    pub fn open(
        file_name: &WxString,
        starting_line_number: u32,
        max_line_length: u32,
    ) -> ThinResult<Self> {
        let _ = (file_name, starting_line_number, max_line_length);
        // UNPORTED(common.application.ui.p033): FILE_LINE_READER::FILE_LINE_READER
        unported(
            "FILE_LINE_READER::FILE_LINE_READER( const wxString&, unsigned, unsigned )",
            RICHIO_CPP_UNIT,
        )
    }

    /// `FILE_LINE_READER( FILE* aFile, const wxString& aFileName, bool doOwn = true,
    /// unsigned aStartingLineNumber = 0, unsigned aMaxLineLength = LINE_READER_LINE_DEFAULT_MAX )`.
    pub fn from_file(
        file: Option<FileHandle>,
        file_name: &WxString,
        do_own: bool,
        starting_line_number: u32,
        max_line_length: u32,
    ) -> ThinResult<Self> {
        let _ = (
            file,
            file_name,
            do_own,
            starting_line_number,
            max_line_length,
        );
        // UNPORTED(common.application.ui.p033): FILE_LINE_READER::FILE_LINE_READER
        unported(
            "FILE_LINE_READER::FILE_LINE_READER( FILE*, const wxString&, bool, unsigned, unsigned )",
            RICHIO_CPP_UNIT,
        )
    }

    /// `void Rewind() { rewind( m_fp ); m_lineNum = 0; }`: rewind the file and reset the line
    /// number back to zero. `rewind` on the null pointer is undefined, refused before any
    /// effect.
    pub fn rewind<H: FileHost + ?Sized>(&mut self, host: &mut H) -> ThinResult<()> {
        let file = self.fp.ok_or(ThinError::Undefined {
            upstream: "rewind( nullptr ) in FILE_LINE_READER::Rewind",
        })?;
        host.rewind(file);
        self.base.line_num = 0;
        Ok(())
    }

    /// `long int FileLength()`.
    pub fn file_length(&mut self) -> ThinResult<i64> {
        // UNPORTED(common.application.ui.p033): FILE_LINE_READER::FileLength
        unported("FILE_LINE_READER::FileLength", RICHIO_CPP_UNIT)
    }

    /// `long int CurPos()`.
    pub fn cur_pos(&mut self) -> ThinResult<i64> {
        // UNPORTED(common.application.ui.p033): FILE_LINE_READER::CurPos
        unported("FILE_LINE_READER::CurPos", RICHIO_CPP_UNIT)
    }

    /// `~FILE_LINE_READER()`, which may close the open file depending on `doOwn` (a host effect
    /// a Rust `Drop` cannot report).
    pub fn destruct(self) -> ThinResult<()> {
        // UNPORTED(common.application.ui.p033): FILE_LINE_READER::~FILE_LINE_READER
        unported("FILE_LINE_READER::~FILE_LINE_READER", RICHIO_CPP_UNIT)
    }
}

impl LineReader for FileLineReader {
    fn line_reader(&self) -> &LineReaderState {
        &self.base
    }

    fn line_reader_mut(&mut self) -> &mut LineReaderState {
        &mut self.base
    }

    /// `char* ReadLine() override`.
    fn read_line(&mut self) -> ThinResult<Option<&[u8]>> {
        // UNPORTED(common.application.ui.p033): FILE_LINE_READER::ReadLine
        unported("FILE_LINE_READER::ReadLine", RICHIO_CPP_UNIT)
    }
}

/// `STRING_LINE_READER`: a `LINE_READER` that reads from a multiline 8 bit wide `std::string`.
#[derive(Debug)]
pub struct StringLineReader {
    /// The `LINE_READER` base.
    pub base: LineReaderState,
    /// `std::string m_lines`.
    pub lines: Vec<u8>,
    /// `size_t m_ndx`.
    pub ndx: usize,
}

impl StringLineReader {
    /// `STRING_LINE_READER( const std::string& aString, const wxString& aSource )`.
    pub fn new(string: &[u8], source: &WxString) -> ThinResult<Self> {
        let _ = (string, source);
        // UNPORTED(common.application.ui.p033): STRING_LINE_READER::STRING_LINE_READER
        unported(
            "STRING_LINE_READER::STRING_LINE_READER( const std::string&, const wxString& )",
            RICHIO_CPP_UNIT,
        )
    }

    /// `STRING_LINE_READER( const STRING_LINE_READER& aStartingPoint )`.
    pub fn from_starting_point(starting_point: &StringLineReader) -> ThinResult<Self> {
        let _ = starting_point;
        // UNPORTED(common.application.ui.p033): STRING_LINE_READER::STRING_LINE_READER
        unported(
            "STRING_LINE_READER::STRING_LINE_READER( const STRING_LINE_READER& )",
            RICHIO_CPP_UNIT,
        )
    }
}

impl LineReader for StringLineReader {
    fn line_reader(&self) -> &LineReaderState {
        &self.base
    }

    fn line_reader_mut(&mut self) -> &mut LineReaderState {
        &mut self.base
    }

    /// `char* ReadLine() override`.
    fn read_line(&mut self) -> ThinResult<Option<&[u8]>> {
        // UNPORTED(common.application.ui.p033): STRING_LINE_READER::ReadLine
        unported("STRING_LINE_READER::ReadLine", RICHIO_CPP_UNIT)
    }
}

/// `INPUTSTREAM_LINE_READER`: a `LINE_READER` that reads from a `wxInputStream`.
#[derive(Debug)]
pub struct InputStreamLineReader {
    /// The `LINE_READER` base.
    pub base: LineReaderState,
    /// `wxInputStream* m_stream`: the input stream to read; no ownership of this pointer.
    pub stream: Option<InputStreamHandle>,
}

impl InputStreamLineReader {
    /// `INPUTSTREAM_LINE_READER( wxInputStream* aStream, const wxString& aSource )`.
    pub fn new(stream: Option<InputStreamHandle>, source: &WxString) -> ThinResult<Self> {
        let _ = (stream, source);
        // UNPORTED(common.application.ui.p033): INPUTSTREAM_LINE_READER::INPUTSTREAM_LINE_READER
        unported(
            "INPUTSTREAM_LINE_READER::INPUTSTREAM_LINE_READER",
            RICHIO_CPP_UNIT,
        )
    }
}

impl LineReader for InputStreamLineReader {
    fn line_reader(&self) -> &LineReaderState {
        &self.base
    }

    fn line_reader_mut(&mut self) -> &mut LineReaderState {
        &mut self.base
    }

    /// `char* ReadLine() override`.
    fn read_line(&mut self) -> ThinResult<Option<&[u8]>> {
        // UNPORTED(common.application.ui.p033): INPUTSTREAM_LINE_READER::ReadLine
        unported("INPUTSTREAM_LINE_READER::ReadLine", RICHIO_CPP_UNIT)
    }
}

// ---------------------------------------------------------------------------------------------
// OUTPUTFORMATTER

/// `OUTPUTFORMATTER`'s private members.
#[derive(Debug)]
pub struct OutputFormatterState {
    /// `std::vector<char> m_buffer`.
    buffer: Vec<u8>,
    /// `char quoteChar[2]`.
    quote_char: [i8; 2],
}

impl OutputFormatterState {
    /// `OUTPUTFORMATTER( int aReserve = OUTPUTFMTBUFZ, char aQuoteChar = '"' ) :
    /// m_buffer( aReserve, '\0' ) { quoteChar[0] = aQuoteChar; quoteChar[1] = '\0'; }`
    /// (protected).
    ///
    /// `m_buffer( aReserve, '\0' )` converts the `int` to `size_t`: a negative value becomes a
    /// size above `max_size()`, for which the vector throws `std::length_error` before
    /// allocating; otherwise it allocates `aReserve` zero bytes (`std::bad_alloc` if it cannot).
    pub fn new(reserve: i32, quote_char: i8) -> ThinResult<Self> {
        const UPSTREAM: &str = "OUTPUTFORMATTER::OUTPUTFORMATTER";
        let size = usize::try_from(reserve).map_err(|_| ThinError::LengthError {
            upstream: UPSTREAM,
            what: VECTOR_LENGTH_ERROR,
        })?;
        let mut buffer = Vec::new();
        buffer
            .try_reserve_exact(size)
            .map_err(|_| ThinError::Alloc { upstream: UPSTREAM })?;
        buffer.resize(size, 0);
        Ok(Self {
            buffer,
            quote_char: [quote_char, 0],
        })
    }

    /// `m_buffer`.
    pub fn buffer(&self) -> &[u8] {
        &self.buffer
    }

    /// `quoteChar`.
    pub fn quote_char(&self) -> &[i8; 2] {
        &self.quote_char
    }

    /// `static const char* GetQuoteChar( const char* wrapee, const char* quote_char )`
    /// (protected).
    pub fn get_quote_char_for<'a>(wrapee: &'a CStr, quote_char: &'a CStr) -> ThinResult<&'a CStr> {
        let _ = (wrapee, quote_char);
        // UNPORTED(common.application.ui.p033): OUTPUTFORMATTER::GetQuoteChar
        unported(
            "OUTPUTFORMATTER::GetQuoteChar( const char*, const char* )",
            RICHIO_CPP_UNIT,
        )
    }
}

/// `OUTPUTFORMATTER`'s virtual interface. `dyn OutputFormatter` is the `OUTPUTFORMATTER*`
/// callers hold; dropping a boxed one is `virtual ~OUTPUTFORMATTER() {}` (an empty body).
pub trait OutputFormatter {
    /// The private members of the `OUTPUTFORMATTER` base.
    fn output_formatter(&self) -> &OutputFormatterState;

    /// `virtual void write( const char* aOutBuf, int aCount ) = 0` (protected).
    fn write(&mut self, out_buf: &[u8], count: i32) -> ThinResult<()>;

    /// `virtual const char* GetQuoteChar( const char* wrapee ) const`.
    fn get_quote_char(&self, wrapee: &CStr) -> ThinResult<&CStr> {
        let _ = wrapee;
        // UNPORTED(common.application.ui.p033): OUTPUTFORMATTER::GetQuoteChar
        unported(
            "OUTPUTFORMATTER::GetQuoteChar( const char* ) const",
            RICHIO_CPP_UNIT,
        )
    }

    /// `virtual std::string Quotes( const std::string& aWrapee ) const`.
    fn quotes(&self, wrapee: &[u8]) -> ThinResult<Vec<u8>> {
        let _ = wrapee;
        // UNPORTED(common.application.ui.p033): OUTPUTFORMATTER::Quotes
        unported("OUTPUTFORMATTER::Quotes", RICHIO_CPP_UNIT)
    }

    /// `virtual bool Finish() { return true; }`: performs any cleanup needed at the end of a
    /// write.
    fn finish(&mut self) -> ThinResult<bool> {
        Ok(true)
    }
}

/// `OUTPUTFORMATTER`'s non-virtual members, for every formatter.
pub trait OutputFormatterExt: OutputFormatter {
    /// `int Print( int nestLevel, const char* fmt, ... )`.
    fn print_nested(&mut self, nest_level: i32, fmt: &CStr, args: &[PrintfArg]) -> ThinResult<i32> {
        let _ = (nest_level, fmt, args);
        // UNPORTED(common.application.ui.p033): OUTPUTFORMATTER::Print
        unported(
            "OUTPUTFORMATTER::Print( int, const char*, ... )",
            RICHIO_CPP_UNIT,
        )
    }

    /// `int Print( const char* fmt, ... )`.
    fn print(&mut self, fmt: &CStr, args: &[PrintfArg]) -> ThinResult<i32> {
        let _ = (fmt, args);
        // UNPORTED(common.application.ui.p033): OUTPUTFORMATTER::Print
        unported(
            "OUTPUTFORMATTER::Print( const char*, ... )",
            RICHIO_CPP_UNIT,
        )
    }

    /// `int Indent( int aNestLevel )`.
    fn indent(&mut self, nest_level: i32) -> ThinResult<i32> {
        let _ = nest_level;
        // UNPORTED(common.application.ui.p033): OUTPUTFORMATTER::Indent
        unported("OUTPUTFORMATTER::Indent", RICHIO_CPP_UNIT)
    }

    /// `std::string Quotew( const wxString& aWrapee ) const`.
    fn quotew(&self, wrapee: &WxString) -> ThinResult<Vec<u8>> {
        let _ = wrapee;
        // UNPORTED(common.application.ui.p033): OUTPUTFORMATTER::Quotew
        unported("OUTPUTFORMATTER::Quotew", RICHIO_CPP_UNIT)
    }
}

impl<T: OutputFormatter + ?Sized> OutputFormatterExt for T {}

/// `STRING_FORMATTER`: an `OUTPUTFORMATTER` to a memory buffer.
#[derive(Debug)]
pub struct StringFormatter {
    /// The `OUTPUTFORMATTER` base.
    base: OutputFormatterState,
    /// `std::string m_mystring`.
    mystring: Vec<u8>,
}

impl StringFormatter {
    /// `STRING_FORMATTER( int aReserve = OUTPUTFMTBUFZ, char aQuoteChar = '"' ) :
    /// OUTPUTFORMATTER( aReserve, aQuoteChar ) {}`: reserve space in the buffer; the string is
    /// default-constructed (empty) after the base.
    pub fn new(reserve: i32, quote_char: i8) -> ThinResult<Self> {
        let base = OutputFormatterState::new(reserve, quote_char)?;
        Ok(Self {
            base,
            mystring: Vec::new(),
        })
    }

    /// `void Clear() { m_mystring.clear(); }`.
    pub fn clear(&mut self) {
        self.mystring.clear();
    }

    /// `void StripUseless()`: removes whitespace, '(', and ')' from the string.
    pub fn strip_useless(&mut self) -> ThinResult<()> {
        // UNPORTED(common.application.ui.p033): STRING_FORMATTER::StripUseless
        unported("STRING_FORMATTER::StripUseless", RICHIO_CPP_UNIT)
    }

    /// `const std::string& GetString() { return m_mystring; }`.
    pub fn get_string(&mut self) -> &Vec<u8> {
        &self.mystring
    }

    /// `std::string& MutableString() { return m_mystring; }`.
    pub fn mutable_string(&mut self) -> &mut Vec<u8> {
        &mut self.mystring
    }
}

impl OutputFormatter for StringFormatter {
    fn output_formatter(&self) -> &OutputFormatterState {
        &self.base
    }

    /// `void write( const char* aOutBuf, int aCount ) override`.
    fn write(&mut self, out_buf: &[u8], count: i32) -> ThinResult<()> {
        let _ = (out_buf, count);
        // UNPORTED(common.application.ui.p033): STRING_FORMATTER::write
        unported("STRING_FORMATTER::write", RICHIO_CPP_UNIT)
    }
}

/// `FILE_OUTPUTFORMATTER`: text file output through a sibling temp file committed by `Finish`.
#[derive(Debug)]
pub struct FileOutputFormatter {
    /// The `OUTPUTFORMATTER` base.
    pub base: OutputFormatterState,
    /// `std::unique_ptr<SIBLING_TEMP_FILE> m_tempFile`.
    pub temp_file: Option<SiblingTempFileHandle>,
}

impl FileOutputFormatter {
    /// `FILE_OUTPUTFORMATTER( const wxString& aFileName, const wxChar* aMode = wxT( "wt" ),
    /// char aQuoteChar = '"' )`.
    pub fn new(file_name: &WxString, mode: &[WChar], quote_char: i8) -> ThinResult<Self> {
        let _ = (file_name, mode, quote_char);
        // UNPORTED(common.application.ui.p033): FILE_OUTPUTFORMATTER::FILE_OUTPUTFORMATTER
        unported(
            "FILE_OUTPUTFORMATTER::FILE_OUTPUTFORMATTER",
            RICHIO_CPP_UNIT,
        )
    }

    /// `~FILE_OUTPUTFORMATTER()`, which discards an uncommitted temp file (a host effect).
    pub fn destruct(self) -> ThinResult<()> {
        // UNPORTED(common.application.ui.p033): FILE_OUTPUTFORMATTER::~FILE_OUTPUTFORMATTER
        unported(
            "FILE_OUTPUTFORMATTER::~FILE_OUTPUTFORMATTER",
            RICHIO_CPP_UNIT,
        )
    }
}

impl OutputFormatter for FileOutputFormatter {
    fn output_formatter(&self) -> &OutputFormatterState {
        &self.base
    }

    /// `void write( const char* aOutBuf, int aCount ) override`.
    fn write(&mut self, out_buf: &[u8], count: i32) -> ThinResult<()> {
        let _ = (out_buf, count);
        // UNPORTED(common.application.ui.p033): FILE_OUTPUTFORMATTER::write
        unported("FILE_OUTPUTFORMATTER::write", RICHIO_CPP_UNIT)
    }

    /// `bool Finish() override`.
    fn finish(&mut self) -> ThinResult<bool> {
        // UNPORTED(common.application.ui.p033): FILE_OUTPUTFORMATTER::Finish
        unported("FILE_OUTPUTFORMATTER::Finish", RICHIO_CPP_UNIT)
    }
}

/// `PRETTIFIED_FILE_OUTPUTFORMATTER`: buffered output prettified and committed by `Finish`.
#[derive(Debug)]
pub struct PrettifiedFileOutputFormatter {
    /// The `OUTPUTFORMATTER` base.
    pub base: OutputFormatterState,
    /// `std::unique_ptr<SIBLING_TEMP_FILE> m_tempFile`.
    pub temp_file: Option<SiblingTempFileHandle>,
    /// `std::string m_buf`.
    pub buf: Vec<u8>,
    /// `KICAD_FORMAT::FORMAT_MODE m_mode`.
    pub mode: FormatMode,
}

impl PrettifiedFileOutputFormatter {
    /// The default `aFormatMode`, `KICAD_FORMAT::FORMAT_MODE::NORMAL`.
    pub const DEFAULT_FORMAT_MODE: FormatMode = FormatMode::NORMAL;

    /// `PRETTIFIED_FILE_OUTPUTFORMATTER( const wxString& aFileName,
    /// KICAD_FORMAT::FORMAT_MODE aFormatMode = KICAD_FORMAT::FORMAT_MODE::NORMAL,
    /// const wxChar* aMode = wxT( "wt" ), char aQuoteChar = '"' )`.
    pub fn new(
        file_name: &WxString,
        format_mode: FormatMode,
        mode: &[WChar],
        quote_char: i8,
    ) -> ThinResult<Self> {
        let _ = (file_name, format_mode, mode, quote_char);
        // UNPORTED(common.application.ui.p033): PRETTIFIED_FILE_OUTPUTFORMATTER::PRETTIFIED_FILE_OUTPUTFORMATTER
        unported(
            "PRETTIFIED_FILE_OUTPUTFORMATTER::PRETTIFIED_FILE_OUTPUTFORMATTER",
            RICHIO_CPP_UNIT,
        )
    }

    /// `~PRETTIFIED_FILE_OUTPUTFORMATTER()`, which discards an uncommitted temp file.
    pub fn destruct(self) -> ThinResult<()> {
        // UNPORTED(common.application.ui.p033): PRETTIFIED_FILE_OUTPUTFORMATTER::~PRETTIFIED_FILE_OUTPUTFORMATTER
        unported(
            "PRETTIFIED_FILE_OUTPUTFORMATTER::~PRETTIFIED_FILE_OUTPUTFORMATTER",
            RICHIO_CPP_UNIT,
        )
    }
}

impl OutputFormatter for PrettifiedFileOutputFormatter {
    fn output_formatter(&self) -> &OutputFormatterState {
        &self.base
    }

    /// `void write( const char* aOutBuf, int aCount ) override`.
    fn write(&mut self, out_buf: &[u8], count: i32) -> ThinResult<()> {
        let _ = (out_buf, count);
        // UNPORTED(common.application.ui.p033): PRETTIFIED_FILE_OUTPUTFORMATTER::write
        unported("PRETTIFIED_FILE_OUTPUTFORMATTER::write", RICHIO_CPP_UNIT)
    }

    /// `bool Finish() override`.
    fn finish(&mut self) -> ThinResult<bool> {
        // UNPORTED(common.application.ui.p033): PRETTIFIED_FILE_OUTPUTFORMATTER::Finish
        unported("PRETTIFIED_FILE_OUTPUTFORMATTER::Finish", RICHIO_CPP_UNIT)
    }
}
