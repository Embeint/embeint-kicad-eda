# include/preview_items header port (include.preview_items.application.ui.p001)

Location: the thirteen `include/preview_items/*.h` headers of the unit record at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`; Rust `rust/kicad-preview-items`, adapters
`rust/kicad-preview-items-shim` and `port/oracle/shims/preview_items_p001.cpp`.

## No EDA_ITEM can be constructed in the shared oracle

Every class of these headers except `MULTISTEP_GEOM_MANAGER` derives from `EDA_ITEM`
(`SNAP_INDICATOR` through `ORIGIN_VIEWITEM`). All three `EDA_ITEM` constructors are out of line in
`common/eda_item.cpp` (unit `common.application.ui.p013`, todo), and every derived constructor
except `MIRROR_AXIS_ITEM`'s is out of line in `common/preview_items/*.cpp`
(`common.preview_items.application.ui.p001` and `p002`, todo). `MIRROR_AXIS_ITEM`'s inline
constructor calls `SIMPLE_OVERLAY_ITEM()`, which is out of line. So no object of these classes can
exist in the oracle without compiling `eda_item.cpp`.

Compiling the pinned `eda_item.cpp` into the shared oracle is not possible without changing another
unit's results: its static `EDA_ITEM_DESC _EDA_ITEM_DESC` registers `EDA_ITEM`'s type, type casts
and properties with `PROPERTY_MANAGER::Instance()` (and fills `ENUM_MAP<KICAD_T>`) at program start,
and `include.properties.application.ui.p002`'s "instance" cases record that instance's class,
class-name and listener counts as the state its private constructor left. Linking the object (it is
pulled in by any reference to an `EDA_ITEM` constructor) would change those replies for every run.
Fabricating the out-of-line constructors in the oracle would not be the reference.

Consequence for this unit: the inline bodies of the `EDA_ITEM`-derived classes are ported (one
`from_members` fixture per item stands in for its deferred constructor, documented as such) and
checked by Rust unit tests, but none is compared with the oracle. That is an oracle block, not a
deferral: the Rust bodies run. The unit is partial for that reason even though its corpus has no
deferred case.

Next step (either):

1. When `common.application.ui.p013` ports `eda_item.cpp`, link it into the oracle and regenerate
   the properties "instance" cases with the registered `EDA_ITEM` state (a justified golden change
   of that unit, if it then has one), then compile the `common/preview_items` sources the
   constructors need and add item cases here; or
2. build a second oracle executable for `EDA_ITEM`-based units, so their static registrations never
   reach the shared one (a harness decision for the parent).

## Compared

- `MULTISTEP_GEOM_MANAGER`: every member, on `TEST_MANAGER`, a subclass (the role of
  `ARC_GEOM_MANAGER` and the editors' other managers) with scripted `acceptPoint` replies, a
  constant `getMaxStep`, and either the header's `rejectRegresses` or a constant override. Each
  override records its call with the `getStep()` and `GetLastPoint()` it observes, which shows the
  order of `m_lastPoint = aPt` before `acceptPoint`, the `m_step` update before `getMaxStep()` in
  `performStep`, and the short circuit that skips `rejectRegresses` for an accepted point. `Reset`
  is called through the base pointer, so the virtual dispatch reaches the header body; the manager
  is deleted through `MULTISTEP_GEOM_MANAGER*` (the virtual destructor reaches `~TEST_MANAGER`).
- `GEOM_SHAPE` (scoped, so every `int`), `SELECTION_AREA::SelectionLayer`, and the co-ported
  constants the item bodies name: `LAYER_SELECT_OVERLAY` 287, `LAYER_GP_OVERLAY` 286,
  `POINT_TYPE::PT_NONE` 0.

## Input domain

`performStep` evaluates `std::clamp( m_step, 0, getMaxStep() )`, undefined when `getMaxStep()` is
negative. A request is refused only when one of its steps reaches `performStep` with a negative
maximum (`RemoveLastPoint`, or `AddPoint` locked in and accepted, or rejected by a manager whose
rejected points regress); a negative maximum is otherwise defined (`IsComplete` only compares it).
The C++ adapter refuses before the step runs; Rust refuses after the `getMaxStep()` call. Both
refuse the whole request, so the recorded calls of the refused step are not observable.
`m_step += 1` overflows only from `INT_MAX`; the clamp keeps `m_step` in `0..=getMaxStep()`, so with
at most 4096 steps it is unreachable, and Rust refuses it rather than wrapping.

`SELECTION_AREA::SetPoly( GetPoly() )` (self-assignment through the reference `GetPoly` returns) is
defined in C++ and cannot be expressed through the Rust borrow rules: a harness limit, not an
undefined input. It is not reachable from any corpus case.

## Results

Local diagnostic comparison (GCC 13.3 extracted from the Ubuntu packages, hosted
`GLIBC_TUNABLES`): 176 public cases, 176 compared exactly, 0 deferred, 0 failures; 61 controls
refused identically by both programs (31 undefined clamps, 30 malformed); import-free wasm32
replay exact. No golden: the unit is partial (see above).

See `rust/kicad-preview-items-shim/AUDIT.md` for the evidence table.
