# richio.h, stroke_params.h, stroke_params_parser.h, template_fieldnames.h (include.application.thin.replacement.p004)

Unit: `include/richio.h`, `include/stroke_params.h`, `include/stroke_params_parser.h` and
`include/template_fieldnames.h` at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7. Status
`partial`. Confirmation state: local evidence against the GCC 13.3 oracle in WSL; the hosted
`rust-include-thin-p004-live` check is the reference.

## The header bodies are thin; their classes' constructors are not

Of the four headers' members, only accessors, `FILE_LINE_READER::Rewind`, the formatter
constructors, `STROKE_PARAMS` and the two template constructors are inline. Every
`LINE_READER` constructor is in `common/richio.cpp` (unit `common.application.ui.p033`), so the
reader getters are compared on fixtures: the oracle constructs each fixture through its class's
genuine constructor (`richio.cpp` is already linked by `calculator-reader-reference`) and
overwrites every protected member from the request; Rust builds the same members directly. The
reply is the fixture's state after the calls, not a constructor comparison. The genuine
constructors and `ReadLine` are public cases (`construct-*`) that Rust defers to p033; their
oracle replies are retained.

`STRING_FORMATTER` and its `OUTPUTFORMATTER` base have inline constructors, so they are
constructed genuinely on both sides and compared, including the default arguments and the
`std::length_error` a negative `aReserve` throws (`m_buffer( aReserve, '\0' )` converts the `int`
to `size_t`).

## STROKE_PARAMS_PARSER needs the generated lexer

The parser's constructor is inline but its base, `STROKE_PARAMS_LEXER`, is the generated
`stroke_params_lexer.h` (unit `build.common.generated.ui.p001`). The oracle generates it with the
pinned `TokenList2DsnLexer.cmake` and `make_lexer_export`'s arguments (pin.py now stages
`common/stroke_params.keywords`), includes the generated keyword tables in the adapter (no other
archive compiles them) and `audit.py` regenerates both files and compares every byte. Rust defers
at the base constructor, so `parser-*` cases are deferred with the genuine reply retained.

## Undefined evaluations found on the defined-looking paths

Each is a control, refused identically by both programs before the call:

- `FILE_LINE_READER::Rewind` with `m_fp == nullptr` calls `rewind( nullptr )`.
- `OUTPUTFORMATTER::vprint` passes `&m_buffer[0]` of the vector to `vsnprintf`; with
  `aReserve == 0` the vector is empty and `operator[]( 0 )` is undefined. `Print` always reaches
  it, `Indent` only with a positive nesting level.
- `STRING_FORMATTER::StripUseless` calls `isspace( *i )` on a plain `char`: a byte in
  0x80..0xFE is a negative value other than `EOF`, undefined for `isspace`.
- `LINE_READER( UINT_MAX )`: `aMaxLineLength + 1` wraps to 0, so `m_capacity` becomes 0 and the
  buffer holds 5 bytes; `FILE_LINE_READER::ReadLine`'s `expandCapacity( m_capacity * 2 )` never
  grows it, so a line of 5 or more bytes is written past the buffer. This looks like an upstream
  defect (a `LINE_READER` with no line limit cannot read a 5-byte line from a file); it is
  recorded here for review, not filed.

## Co-ports and rewiring

- `LINE_STYLE` was co-ported by `include.plotters.application.ui.p001` as
  `kicad_plotters::plotter::LineStyle`. This unit owns it now; `kicad_plotters` re-exports
  `kicad_include_thin::stroke_params::LineStyle` with the same values. No accepted unit carried an
  `UNPORTED(include.application.thin.replacement.p004)` deferral, so the plotter corpus is the
  one revalidated caller.
- `BITMAPS` and `KICAD_FORMAT::FORMAT_MODE` are minimum co-ports here (recorded in
  `include.bitmaps.application.pure.p001` and `include.io.kicad.application.pure.p001`).
- `kicad_kiplatform::printing::Msgid` gains `Msgid::new` so the style labels reuse the accepted
  `_()` translation boundary instead of a second one.

## Limits

- A fixture `FILE` never has its error indicator set, so `Rewind`'s clearing of it is observed
  only as `false` before and after.
- `OUTPUTFORMATTER` buffers above 65536 bytes are refused as a harness limit.
- `stroke_params.cpp` and `template_fieldnames.cpp` are not linked by the oracle; their deferrals
  are covered by Rust unit tests only.
