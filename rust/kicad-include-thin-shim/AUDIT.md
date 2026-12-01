# Audit: include.application.thin.replacement.p004

Unit `include.application.thin.replacement.p004`: `include/richio.h`, `include/stroke_params.h`,
`include/stroke_params_parser.h` and `include/template_fieldnames.h` at KiCad pin
4cf939778df04d2b747bb2c4714fc5014a7565c7. Status `partial`: every inline body, constant,
enumeration and class layout of the four headers is implemented and every defined inline body is
compared; the `STROKE_PARAMS_PARSER` constructor (the header's one remaining inline body) cannot
complete, because its base is the generated `STROKE_PARAMS_LEXER` (unit
`build.common.generated.ui.p001`, which constructs `DSNLEXER` in `common/dsnlexer.cpp`).

## Shape (`rust/kicad-include-thin`)

| C++ | Rust |
| --- | --- |
| `LINE_READER_LINE_DEFAULT_MAX`, `LINE_READER_LINE_INITIAL_SIZE`, `OUTPUTFMTBUFZ` | `richio` constants |
| `LINE_READER` protected members | `richio::LineReaderState` (public fields, declaration order; `m_line` as `Option<Vec<u8>>`, its buffer) |
| `LINE_READER` virtual functions | `richio::LineReader` (object safe): `ReadLine` required, `GetSource` and `LineNumber` provided with the header bodies |
| `Line`, `operator char*`, `Length` | `richio::LineReaderExt`, blanket-implemented (static binding) |
| `FILE_LINE_READER`, `STRING_LINE_READER`, `INPUTSTREAM_LINE_READER` | `FileLineReader`, `StringLineReader`, `InputStreamLineReader`: `LineReaderState` + own members, `impl LineReader` |
| `FILE*`, `wxInputStream*`, `SIBLING_TEMP_FILE` | identity handles (`None` is null) |
| `rewind( m_fp )` | `richio::FileHost::rewind` |
| `OUTPUTFORMATTER` private members | `richio::OutputFormatterState` (private fields, read accessors) |
| `OUTPUTFORMATTER` virtual functions | `richio::OutputFormatter`: `write` required, `GetQuoteChar` and `Quotes` provided (`Unported`), `Finish` provided (`true`) |
| `Print` (both), `Indent`, `Quotew` | `richio::OutputFormatterExt`, blanket-implemented (`Unported`) |
| `STRING_FORMATTER`, `FILE_OUTPUTFORMATTER`, `PRETTIFIED_FILE_OUTPUTFORMATTER` | `StringFormatter`, `FileOutputFormatter`, `PrettifiedFileOutputFormatter` |
| `LINE_STYLE`, `WIRE_STYLE`, `FIELD_T`, `TEMPLATES::SCOPE` (fixed `int`) | newtypes over `i32` (every `int` is a value) |
| `TRANSLATION` (unscoped, values 0 and 1) | Rust `enum` |
| `LINE_STYLE_DESC`, `STROKE_PARAMS`, `TEMPLATE_FIELDNAME`, `TEMPLATES`, `STROKE_PARAMS_PARSER` | structs of the same members |
| `DEFAULT_LINE_STYLE_LABEL`, `DEFAULT_WIRE_STYLE_LABEL`, `INDETERMINATE_STYLE` (`_()`) | functions over the accepted `kicad_kiplatform::printing::Translate` boundary |
| `MANDATORY_FIELDS`, `GLOBALLABEL_MANDATORY_FIELDS`, `SHEET_MANDATORY_FIELDS` | `FieldT` arrays |
| `KIGFX::COLOR4D` | the accepted `kicad_gal::Color4D` (`operator==` is `Color4D::equals`) |
| `BITMAPS`, `KICAD_FORMAT::FORMAT_MODE` | minimum co-ports `deferred::Bitmaps`, `deferred::FormatMode` |
| types only in deferred signatures (`EDA_IU_SCALE`, `UNITS_PROVIDER`, `MSG_PANEL_ITEM`, `RENDER_SETTINGS`, `TEMPLATE_FIELDNAMES_LEXER`, `STROKE_PARAMS_LEXER`, printf arguments) | uninhabitable placeholders in `deferred` |

`LINE_STYLE` was co-ported by `include.plotters.application.ui.p001` as
`kicad_plotters::plotter::LineStyle`; this unit owns it now and `kicad_plotters` re-exports
`kicad_include_thin::stroke_params::LineStyle` (same values; it gains `PartialOrd`, `Ord` and `Hash`).

## Evidence

| Upstream body | Implemented | Successful result checked | Gap |
| --- | --- | --- | --- |
| the three limit macros, every `LINE_STYLE`, `WIRE_STYLE`, `FIELD_T`, `TRANSLATION`, `TEMPLATES::SCOPE` value, the three field lists, the three label macros | yes | `constants`, against the compiled C++ (labels untranslated: no `wxTranslations`) | none |
| `LINE_READER::GetSource`, `LineNumber` (virtual), `Line`, `operator char*`, `Length` | yes | `line-reader-*` on fixtures of all four classes: each result (the pointer as its offset from `m_line` and the C string there) and the full state after, including the null buffer, a buffer without a nul, embedded nuls, `UINT_MAX` members, 4096-unit sources | none |
| `FILE_LINE_READER::Rewind` | yes | `line-reader-file-*`: the line number reset and the `FILE` position, end-of-file and error indicators after `rewind` (a `tmpfile()` in the oracle) | the error indicator is never set by a fixture (always `false` before and after) |
| `OUTPUTFORMATTER( int, char )`, `STRING_FORMATTER( int, char )` with each default argument | yes | `string-formatter-*`: the buffer size and contents, both `quoteChar` bytes, the string; negative reserves throw `std::length_error` with libstdc++ 13's message | reserves above 65536 refused (harness limit) |
| `OUTPUTFORMATTER::Finish`, `~OUTPUTFORMATTER` | yes | `finish` through `OUTPUTFORMATTER&`; every formatter destroyed through the base | none |
| `STRING_FORMATTER::Clear`, `GetString`, `MutableString` | yes | append, assign, clear and read sequences | none |
| `STROKE_PARAMS( int, LINE_STYLE, const COLOR4D& )` with each default argument, `GetWidth`, `SetWidth`, `GetLineStyle`, `SetLineStyle`, `GetColor`, `SetColor`, `operator==`, `operator!=` | yes | `stroke-*`: every getter, the state after each setter, `==`/`!=` against other strokes and itself (NaN, `-0.0`, texts against components, empty text), the copied colour's shared text | none |
| `TEMPLATE_FIELDNAME()`, `( const wxString& )`, `( const TEMPLATE_FIELDNAME& )` | yes | `template-fieldname-*`: each member, the copy's source unchanged | none |
| `TEMPLATES()` | yes | `templates`: the three empty lists and `m_resolvedDirty` | none |
| `STROKE_PARAMS_PARSER( LINE_READER*, int )` | base deferred | `parser-*` deferred at `STROKE_PARAMS_LEXER( LINE_READER* )` (or the reader's constructor); the oracle's genuine reply (`m_iuPerMM`, the lexer's reader) is retained | the generated base (p001 generated lexers) |
| `richio.cpp` bodies: reader constructors, destructors and `ReadLine`, `expandCapacity`, `FileLength`, `CurPos`, `SafeReadFile`, `GetQuoteChar`, `Print`, `Indent`, `Quotes`, `Quotew`, `StripUseless`, `write`, the file formatters | typed `Unported` (`common.application.ui.p033`) | `construct-*` and the last call of `string-formatter-*` deferred: the oracle runs the genuine `richio.cpp` and its replies are retained | owned by p033 |
| `stroke_params.cpp` (`lineTypeNames`, `operator<`, `Format`, `GetMsgPanelInfo`, `GetLineStyleToken`, `Stroke`, `ParseStroke`, `parseInt`, `parseDouble`) and `template_fieldnames.cpp` (the free functions, `Format`, `Parse`, every other `TEMPLATES` member) | typed `Unported` (`common.application.ui.p036`) | Rust unit tests only: the oracle does not link those sources | owned by p036 |

## Oracle (`port/oracle/shims/include_thin_p004.cpp`)

The pinned headers compile unchanged. Out-of-line bodies are the genuine sources other archives
already compile (`richio.cpp`, `dsnlexer.cpp` and `exceptions.cpp` of
`calculator-reader-reference`, `color4d.cpp` of `font-reference`); no `.cpp` is compiled twice.
`stroke_params_lexer.h` and `stroke_params_keywords.cpp` come from the pinned
`TokenList2DsnLexer.cmake` with `make_lexer_export`'s arguments, written into the build
directory at configure time; the adapter includes the keyword tables, and `audit.py` regenerates
both files and compares every byte (`check_include_thin_p004`, recorded as
`stroke_params_generated` in the provenance). Private and protected members are read through
explicit-instantiation access.

The fixtures stand in for the out-of-line reader constructors: a fixture is constructed through
the genuine constructor of its class, then every protected member is overwritten from the
request; its reply is its state, not a constructor comparison.

## Controls

74 controls (`port/oracle/fixtures/include-thin-p004-controls.jsonl`), refused identically before
any call by both programs: 60 malformed requests, 12 undefined evaluations (`rewind( nullptr )`;
`&m_buffer[0]` of an empty buffer reached by `Print` or a positive `Indent`; `isspace()` of a
negative `char` in `StripUseless`; `FILE_LINE_READER::ReadLine` writing past the 5-byte buffer of
`aMaxLineLength == UINT_MAX`, whose `aMaxLineLength + 1` wraps), 2 harness limits (a buffer above
65536 bytes).
