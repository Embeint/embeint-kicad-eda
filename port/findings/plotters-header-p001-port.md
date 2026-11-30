# Plotter engine headers (include.plotters.application.ui.p001)

Unit: `include/plotters/plotter.h`, `plotter_dxf.h`, `plotter_gerber.h`, `plotter_png.h` at pin
4cf939778df04d2b747bb2c4714fc5014a7565c7. Status `partial`. Confirmation state: local evidence;
the hosted `rust-plotters-headers-live` check is the reference.

## The oracle cannot construct a genuine plotter

Every plotter constructor (`PLOTTER::PLOTTER`, `GERBER_PLOTTER`, `PNG_PLOTTER`) and every vtable
key function lives in `common/plotters/*.cpp`, whose closure reaches fonts, `EDA_SHAPE`,
`SHAPE_POLY_SET` drawing, `CALLBACK_GAL` and Cairo. Linking it would need most of `common/`. The
adapter therefore compiles the unchanged pinned headers with the four class names renamed
(`ORACLE_P001_*`, so no symbol it defines is a genuine plotter symbol and later units can link the
real sources beside it) and defines the out-of-line members as stand-ins:

- the constructors (and `DXF_PLOTTER::SetUnits`, which the inline `DXF_PLOTTER()` calls) leave the
  members to the request's fixture, which sets every protected member (and, for `PNG_PLOTTER`,
  whose members are private, the stand-in constructor sets them from the request and records the
  addresses of `m_currentColor` and the Cairo handles, which no accessor reads, so the snapshot
  holds every member);
- the thirteen out-of-line overrides a scripted call can reach (each format plotter's `PenTo`,
  through the inline `MoveTo`/`LineTo`/`FinishTo`/`PenFinish`, and DXF/PNG `SetDash`/`SetColor`,
  Gerber/PNG `SetCurrentLineWidth`, Gerber `SetLayerPolarity`, `SetGerberCoordinatesFormat`,
  `StartBlock`, `EndBlock`) are deferral boundaries: the stand-in records the member and the
  arguments the genuine header body passed it, and the program ends there;
- every other stand-in fails closed; no request reaches one.

So the cases compare the header bodies on fixtures and each fixture's observable state after
every call; no case is a constructor comparison. The `DXF_PLOTTER()` body is deferred in Rust (its
base constructor is out-of-line); the oracle's retained reply records the members the body sets
and the callees it reaches, in order.

## Defined calls into out-of-line overrides are deferred cases, not controls

A call such as DXF `MoveTo` is defined: its header body calls `DXF_PLOTTER::PenTo`, whose body
(`DXF_plotter.cpp`, p001) Rust defers with a typed `Unported`. Linking the genuine owning sources
(`DXF_plotter.cpp`, `GERBER_plotter.cpp`, `PNG_plotter.cpp`) is not feasible here: each needs
`plotter.cpp` (the base constructor and key functions) and through it the font, shape and GAL
closure above, and PNG needs Cairo drawing; they would also define the genuine class names that
the renamed adapter exists to keep free. Such requests are therefore public cases on the pattern
`dxf_construct` already uses: the oracle runs the genuine header body to the out-of-line member
and returns a result holding the completed calls and a `deferred` record (call, member,
arguments, state), and Rust returns that member's `Unported` deferral. `check_deferrals.py`
derives from the inputs which cases defer at which member and owner and checks the oracle
recorded the same boundary. No out-of-line result is claimed on either side, and the strict
evaluator still fails any oracle error.

The refusals left are classified from the call: a call that is no member of the fixture's static
type is malformed ("call not a member"); a pure virtual function of the `base` fixture (an
abstract `PLOTTER` the harness completes; no KiCad body exists) is a harness limit ("call not
available"); a member call through a null pointer is undefined whether its body is inline or
out-of-line. A call outside the request vocabulary (`open_file`) is malformed ("unknown call").

`PAGE_INFO` values are genuine: the protected constructor and `updatePortrait` (and the default
constructor of `PLOTTER::m_pageInfo`) come from the unchanged pinned `common/page_info.cpp` (new
`page-info-reference` archive). `EDA_UNIT_UTILS::Mm2mils`, which the standard page table's static
initialiser calls, is the pinned `common/eda_units.cpp` that the accepted `properties-reference`
archive already compiles; `page-info-reference` links it rather than compiling a second copy.

## Undefined evaluations

- A member call through a null `PLOTTER*`.
- `GetPlotterArcLowDef()` (`return m_IUsPerDecimil * 8;`) and `GetPlotterArcHighDef()` (`* 2`):
  the `double` product converted to `int` is undefined unless the truncated value is an `int`
  ([conv.fpint]); a NaN or infinite `m_IUsPerDecimil` is undefined too. The product by a power of
  two is exact (or an infinity), so `-2147483649 < product < 2147483648` decides exactly.

Every other body stores, copies, compares or returns its arguments. The enumerations with a fixed
underlying type (`PLOT_FORMAT`, `DXF_UNITS`, `PLOT_TEXT_MODE`, `DXF_LAYER_OUTPUT_MODE`,
`DXF_COLOR_T`, `LINE_STYLE`, `PAGE_SIZE_TYPE`, `PCB_LAYER_ID`) hold every `int`, so
`DXF_PLOTTER::SetTextMode` is compared for unnamed modes too. `wxPaperSize` has no fixed type: its
values are 0 to 127 (the adapter asserts `wxPAPER_A1` is between 64 and 127).

## Not reachable through these bodies

No body here reads `ADVANCED_CFG`, calls libm or rounds (`KiROUND` appears only in `Mm2mils`, in
the genuine page table initialiser, on in-range constants). No `double` result is produced by
arithmetic except the arc definitions' exact products, which are only converted to `int`, so no
operand order or NaN payload is observable.
