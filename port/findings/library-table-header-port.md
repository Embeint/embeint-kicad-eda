# library_table.h header port (include.libraries.application.thin.replacement.p001)

Location: `include/libraries/library_table.h` at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`;
Rust `rust/kicad-libraries` (`kicad_libraries::library_table`), adapters
`rust/kicad-libraries-shim` and `port/oracle/shims/library_table_p001.cpp`.

## Oracle construction

`LIBRARY_TABLE` declares two constructors and defines neither inline, and a user-declared
destructor with non-trivial members means no object of it can exist without one (it is not an
implicit-lifetime type). The oracle therefore compiles the pinned, unchanged
`common/libraries/library_table.cpp` and `library_table_parser.cpp`, with `common/trace_helpers.cpp`
for `traceLibraries`, as the `library-table-reference` archive, and builds every table with the
genuine buffer constructor `LIBRARY_TABLE( bool, const wxString&, LIBRARY_TABLE_SCOPE )`. No
symbol is stubbed: with function sections and `--gc-sections` the final link keeps only the
buffer constructor, `initFromIR`, `addRowFromIR`, `ParseBuffer`, the parser constructor and the
`TABLE_TYPE_NAME` initializer, so the file constructor, `Format`, `Save`, `HasRowWithURI` and
their callees (XNODE, the formatters, `LIBRARY_MANAGER::ExpandURI`, `KIPLATFORM::IO`) are never
linked. The adapter fails closed (harness error) if a `wxTranslations` object is installed, if
the `KICAD_LIBRARIES` trace mask is enabled, or if a wx assertion fires during construction.

`LIBRARY_TABLE_ROW` has a defaulted inline constructor, and every member has an inline getter,
so rows are compared completely on both sides.

## Results

Local diagnostic difftest (extracted Ubuntu GCC 13.3 oracle in WSL with the hosted
`GLIBC_TUNABLES` and the shared glibc 2.39 libm preload; ctest 26/26): 723 public cases, 393
compared exactly, 330 deferred, 0 failures; 156 controls refused as recorded (130 identically by
both programs, 26 undefined `std::deque` operations that Rust reaches only after its constructor
deferral and so checks against that deferral); import-free wasm32 replay exact. Every public case
is a genuine oracle result.

The genuine oracle values the deferred cases already record include: an empty, blank or
non-table buffer gives type 0 (`UNINITIALIZED`), no version, not ok and "An unexpected error
occurred while reading library table" (parse returns false without throwing); a syntax error
gives "Syntax error at line L, column C" from the PEGTL position (`table-open` line 1 column 2,
`table-second-line-error` line 3 column 5, `table-embedded-nul` line 1 column 15); a bare
`(sym_lib_table)` is ok with type 1 and no version; `boost::lexical_cast<int>` gives `+12` as 12,
`-3` as -3, `"8"` (quoted) as 8 and `seven` or `99999999999` as no version; rows parsed from the
buffer are ok and carry the table's scope. A non-ASCII buffer converts to the empty string through
`ToStdString()` in the oracle's C locale (`table-non-ascii`): the later constructor port must
model that conversion, and a locale change in the oracle would change these deferred values.

## Status

Partial, no golden: the `LIBRARY_TABLE` inline accessors (`Path`, `SetPath`, `Type`, `SetType`,
`Scope`, `SetScope`, `Version`, `SetVersion`, `IsOk`, `ErrorDescription`, `SetOk`, both `Rows`)
are ported and covered by Rust unit tests, but are compared only up to the Rust constructor
deferral owned by `common.libraries.application.ui.p003`. When that unit ports the buffer
constructor these 330 cases and the 26 deferred controls compare with no change to the corpus.
See `rust/kicad-libraries-shim/AUDIT.md` for the evidence table and every deferral.
