# Audit: include.plotters.application.ui.p001

Unit `include.plotters.application.ui.p001`: `include/plotters/plotter.h`, `plotter_dxf.h`,
`plotter_gerber.h` and `plotter_png.h` at KiCad pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
Status `partial`: every in-scope inline body is implemented and compared, but the `DXF_PLOTTER()`
body cannot complete (it constructs the `PLOTTER` base out-of-line first) and `GetDXFPlotMode`'s
`wxFAIL` reaches the unported wx assertion handler in production.

## Shape (`rust/kicad-plotters`)

| C++ | Rust |
| --- | --- |
| `PLOTTER` protected members | `plotter::PlotterState` (public fields, declaration order) |
| `PLOTTER` virtual functions | `plotter::Plotter` (object safe): pure virtuals required, defaults provided |
| `PLOTTER` non-virtual members | `plotter::PlotterExt`, blanket-implemented (cannot be overridden) |
| `PLOTTER( const PROJECT* )` | `PlotterState::new`: `Unported` (`plotter.cpp`, p008) |
| `DXF_PLOTTER`, `GERBER_PLOTTER`, `PNG_PLOTTER` | `dxf::DxfPlotter`, `gerber::GerberPlotter`, `png::PngPlotter`: `PlotterState` + own members, `impl Plotter` |
| `PLOT_PARAMS` | `plotter::PlotParams` trait, `DefaultPlotParams` |
| `void* aData` | `PlotData<'_> = Option<&mut dyn Any>` |
| `FILE*`, `cairo_*`, `RENDER_SETTINGS*`, `PROJECT*`, `FOOTPRINT*` | identity handles (`None` is null) |
| enum classes with `int` underlying type | newtypes over `i32` (every `int` is a value) |
| `DXF_OUTLINE_MODE` (unscoped, values 0 and 1) | Rust `enum` |
| `wxFAIL` | `OnAssert` callee; production `deferred_assert` (this unit) |
| `PAGE_INFO` | minimum co-port `page_info::PageInfo` (members, protected constructor, inline getters) |
| `SHAPE_POLY_SET` | the accepted `kicad_math::shape_poly_set::ShapePolySet` |
| types only in deferred signatures (`EDA_SHAPE`, `wxImage`, `TEXT_ATTRIBUTES`, `METRICS`, `TITLE_BLOCK`, `GBR_*`, `APERTURE`) | uninhabitable placeholders in `deferred` |

## Evidence

| Upstream body | Implemented | Successful result checked | Gap |
| --- | --- | --- | --- |
| enumerations, `DXF_COLOR_T` (250 values), `PLOTTER::DO_NOT_SET_LINE_WIDTH`, `USE_DEFAULT_LINE_WIDTH`, `MARKER_COUNT`, PNG DPI constants, co-ported `LINE_STYLE`, `FILL_T`, `PAGE_SIZE_TYPE` values | yes | `constants`: every value against the compiled C++ | none |
| `GetDefaultFileExtension` (DXF, Gerber, PNG) | yes | `constants`: the units | none |
| `PLOT_PARAMS::GetTextMode` | yes | `plot-params-*` | none |
| `PLOT_PARAMS::GetDXFPlotMode` (`wxFAIL; return FILLED;`) | yes | returning host: the recorded `wxOnAssert` arguments and the result | production defers (wx handler) |
| `SetNegative`, `SetColorMode`, `GetColorMode`, `SetRenderSettings`, `RenderSettings`, `SetPageSettings`, `PageSettings`, `SetPlotMirrored`, `GetPlotMirrored`, `GetCurrentLineWidth`, `SetCreator`, `SetTitle`, `SetAuthor`, `SetSubject`, `AddLineToHeader`, `ClearHeaderLinesList`, `SetLayersToExport`, `GetLayer`, `SetLayer`, `MarkFootprintPlotted`, `WasFootprintPlotted`, `ClearPlottedFootprints`, `GetIUsPerDecimil`, `GetPlotOffsetUserUnits`, `GetPlotScale` | yes | `*-single-*`, `*-program-*`, `base-footprints-*`: value and the full observable state after each call, on all four fixture kinds | none |
| `GetPlotterArcLowDef`, `GetPlotterArcHighDef` | yes | `*-arc-*` over 34 special `m_IUsPerDecimil` values, plus random programs | out-of-range truncation refused as undefined (controls) |
| `MoveTo`, `LineTo`, `FinishTo`, `PenFinish` | yes | `base-pen-*` and programs: the `PenTo` calls the base fixture records, in order | on format plotters `PenTo` is out-of-line: deferred cases (`control-unavailable-dxf-move_to`, `-dxf-pen_finish`, `-png-line_to`), the oracle recording the `PenTo` arguments at the boundary |
| `HyperlinkBox`, `HyperlinkMenu`, `Bookmark` (both arities), `SetLayerPolarity`, `SetTextMode`, `SetGerberCoordinatesFormat` (both arities), `SetSvgCoordinatesFormat`, `SetPlotBBox`, `StartBlock`, `EndBlock` (base no-ops) | yes | state unchanged, through `PLOTTER&` | Gerber overrides of polarity, coordinate format and blocks are out-of-line: deferred cases (`control-unavailable-gerber-start_block`, `-set_layer_polarity`, `control-late-unavailable`) |
| `DXF_PLOTTER::GetPlotterType`, `SetTextMode`, `SetCurrentLineWidth` (both arities), `GetUnits`, `GetUnitScaling`, `GetMeasurementDirective`, `GetInsUnits` | yes | `dxf-*`, `dxf-text-mode-*` (every named and some unnamed modes from both initial states) | none |
| `DXF_PLOTTER()` body | yes (continuation after the base) | no | deferred at `PLOTTER::PLOTTER` (p008); then `COLOR4D::BLACK` (common.gal p001) and `SetUnits` (p001) |
| `GERBER_PLOTTER::GetPlotterType`, `SetDash`, `SetColor`, `UseX2format`, `UseX2NetAttributes`, `DisableApertMacros` | yes | `gerber-*` | none |
| `PNG_PLOTTER::GetPlotterType`, `SetResolution`, `GetResolution`, `SetPixelSize`, `GetPixelWidth`, `GetPixelHeight`, `SetBackgroundColor`, `GetBackgroundColor`, `SetAntialias`, `GetAntialias`, `SetYAxisReversed`, `GetYAxisReversed` | yes | `png-*`: every private member, through the accessors and (current colour, Cairo handle identities) through addresses the oracle's stand-in constructor records | PNG `SetDash`, `SetColor`, `SetCurrentLineWidth` are out-of-line: deferred cases |
| co-ported `PAGE_INFO` protected constructor and `updatePortrait`, getters | yes | every page built from raw members (NaN, infinite, signed-zero, equal sizes) against the genuine pinned `page_info.cpp` | the rest of `PAGE_INFO` stays with p010/p029 |

## Deferrals (typed `Unported`, tags in the source)

- `common.plotters.application.ui.p008` (`plotter.cpp`): `PLOTTER::PLOTTER`, `~PLOTTER` (the
  struct's drop holds no host file), `OpenFile`, both `Arc`, `BezierCurve`, `PlotPoly(
  SHAPE_LINE_CHAIN )`, `PlotImage`, `ThickSegment`, both `ThickArc`, `ThickRect`, `ThickCircle`,
  `FilledCircle`, `ThickOval`, `ThickPoly`, `Text`, `PlotText`, `Marker`, `polyArc`, the seven
  marker helpers, `userToDeviceCoordinates`, both `userToDeviceSize`, `GetDotMarkLenIU`,
  `GetDashMarkLenIU`, `GetDashGapLenIU`.
- `common.plotters.application.ui.p001` / `p002` (`DXF_plotter.cpp`): every DXF override and
  member defined there (`SetUnits`, `FindNearestLegacyColor`, `GetCurrentLayerName`, `nextHandle`,
  `emitEntityHandle`, `writeObjectsSection`, `emitSymbolTableHeader`; `PlotText` and
  `plotOneLineOfText` are p002).
- `common.plotters.application.ui.p003` (`GERBER_plotter.cpp`): the constructor and every
  override and member defined there.
- `common.plotters.application.ui.p005` (`PNG_plotter.cpp`): the constructor and every override
  and member defined there.
- `common.plotters.application.ui.p007` (`common_plot_functions.cpp`): `PlotDrawingSheet`,
  `GetDefaultPlotExtension`.
- `common.gal.application.ui.p001`: `COLOR4D::BLACK`, through the accepted `kicad_gal` deferral.
- this unit: `wxOnAssert` (production assertion host).

## Oracle

`port/oracle/shims/include_plotters_p001.cpp` compiles the four pinned headers with the class
names `PLOTTER`, `DXF_PLOTTER`, `GERBER_PLOTTER` and `PNG_PLOTTER` renamed, so no definition there
is a genuine plotter symbol, and defines their out-of-line members as stand-ins: the constructors
(and `SetUnits`) leave the members to the request's fixture; the thirteen out-of-line overrides a
scripted call can reach are deferral boundaries (the stand-in records the member and its
arguments and the program ends with a `deferred` record; Rust returns the member's `Unported`,
and `check_deferrals.py` checks both name the same member); every other stand-in fails closed
("unreachable") and no request reaches one. Linking the owning `common/plotters/*.cpp` is not
feasible (see `port/findings/plotters-header-p001-port.md`).
The fixtures therefore stand in for the deferred constructors: cases compare the header bodies on
the fixture and the fixture's full state, never a constructor. `PAGE_INFO` is genuine (new
`page-info-reference` archive: the unchanged pinned `common/page_info.cpp`, `--gc-sections`; its
`Mm2mils` is the pinned `common/eda_units.cpp` of the accepted `properties-reference`).
`dxf_construct` runs the header constructor over the stand-ins and reports the members its body
sets and the callees it reaches; Rust defers it.

Undefined evaluations refused by both programs: a member call through a null pointer, and
`GetPlotterArcLowDef`/`HighDef` when `m_IUsPerDecimil * 8` (or `* 2`) truncated is no `int`.
`generate_cases.py` derives the latter from the inputs with exact binary64 arithmetic. Other
controls are malformed (among them "call not a member" of the fixture's static type) or a harness
limit described as such ("call not available": a pure virtual function of the `base` fixture,
which has no KiCad body). Corpus: 810 cases (797 compared, 9 deferred at an out-of-line override,
1 at `PLOTTER::PLOTTER`, 3 at `wxOnAssert`); 395 controls (182 null-pointer calls, 139 undefined
arc conversions, 72 malformed, 2 harness limits).
