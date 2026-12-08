# Calculator materials and board stackup palettes

Owns the 10 recorded definitions of
`pcb_calculator.application.thin.replacement.p001` and the 16 of
`pcbnew.board_stackup_manager.application.ui.p003`. Both records remain partial.
The bucket starts from accepted `rust` commit
`221d1d34072ac375fd5142fdb193b3cd4d25cfcc`.

| Operation and source | Implementation and observation | Remaining qualification |
| --- | --- | --- |
| Five `Standard*List` functions, `common_data.cpp` | `kicad_calculator::materials`; literal spelling, tabs, ordering and all values compared against complete unchanged C++ source | No list-body gap |
| `findMatch`, `pcb_calculator_utils.cpp` | Both passes, empty sentinel, whole-string comma normalization, locale-dependent numeric tokens, ignored conversion status and exact double equality; borrowed index preserves source mutation order | Supplied production locale/ToDouble host; diagnostic C host explicitly defers hexadecimal conversion and tiny errno boundaries. Undefined reached output reads are refused, not compared as invented numbers |
| `PCB_CALCULATOR_DATAFILE_PARSER::GetReader` | Reuses accepted `kicad_resistors::reader::DatafileParserReader`; original three native/Rust reader identity cases and caller constructors remain unchanged | Actual parser constructors/Parse remain owned by calculator UI p001 |
| `TRANSLINE_IDENT::AddPrm/GetPrm/GetPrmsCount` | Source bodies implemented on private nullable borrowed parameter list; native inline bodies compile checked | Source constructor remains Unported at calculator UI p001. No successful list operation through a fabricated native or Rust constructor is claimed |
| Nine stackup free functions and five `FAB_LAYER_COLOR` members | `kicad_pcb::stackup` reuses accepted WxString, wxColour value and Color4D. Exact finish/color tables, normalized name case preservation, numeric Gerber names, mask alpha 0.83 vs other alpha 1.0, unnamed enum values 6/7, user-index -1 for empty lists, and precise indexed-read guards; palette and name reference identity is retained in request-owned immutable storage | Real translation catalogs and non-C comparison services remain supplied host qualification |
| `BOARD_STACKUP_ROW_UI_ITEM` constructor | Genuine C++ null-item row and portable nullable borrowed identity; exact subitem/row including signed extremes, false enabled, 13 null controls, default Color4D | Nonnull item identity has a Rust API probe only; no native item construction or control instance is fabricated |
| `PANEL_SETUP_BOARD_STACKUP::GetStackup` | Implements borrowed private-field continuation; genuine inline body compile checked | Actual panel construction remains Unported at stackup UI p002; no private state/GUI success is claimed |

The standard palette state is private. Its colors come only from the actual
wxColour constructor or default constructor, so Color4D alpha/component assertions
are unreachable on its defined domain. Array indexing is guarded at the actual
indexed read. `IsCustomColorIdx` still accepts negative indices (including -1 for
an empty palette), without broadening that guard to non-indexed operations.

The diagnostic host implements the initial C locale, preserving full wxString
length for comparisons, including embedded NULs. It does not translate literals
marked by `_HKI`; only `GetStandardCopperFinishes(true)` calls translation.
Portable recording-host tests verify translation call order and a comma locale's
numeric token conversion independently of the production host.

Public successful-reference corpus: 832 calculator + 1,328 stackup = 2,160
programs. Twenty-nine undefined-input fixtures and 60 raw controls/recoveries
remain separate. Six constructor probes explicitly return unavailable owners in
both runners; they are harness limits, **not** successful reference comparisons.
All 2,255 requests enter fresh native/Linux Rust/Windows Rust/import-free wasm
replay: expected accounting is 2,190 exact results, 58 exact refusals, one actual
native-result/Rust-host deferral, and six unavailable constructor probes.
No goldens, tolerances or removed identities are introduced.

Native closure compiles all three unchanged owned source files and original
headers, with explicit library ownership and both final links. The export extends
the previous closure without dropping any of its 1,464 pinned blobs. Remaining
exact target GCC13.3/glibc2.39/wx3.2.4 evidence and final independent review belong
to PR198's merge gate; local GCC15.2/glibc2.43/wx3.2.9 runs are diagnostic.
