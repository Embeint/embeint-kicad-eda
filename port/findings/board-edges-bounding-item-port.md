# Board-edge bounding preview item

Unit `pcbnew.zone_manager.application.thin.replacement.p001` ports all four definitions in pinned `pcbnew/zone_manager/board_edges_bounding_item.cpp` at `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

| Operation | Implementation and successful observation | Remaining qualification |
| --- | --- | --- |
| Constructor | Canonical `ViewItemBase` default plus complete `Box2I` value; changing the input box leaves the item unchanged | Registered-view attachment and lifetime are not exercised |
| `GetClass` | Exact wchar units of `BOARD_EDGES_BOUNDING_ITEM`, through `&dyn ViewItem` | Toolkit string allocation-failure traces remain host work |
| `ViewBBox` | Full box copy, including validity and negative/extreme signed 64-bit sizes; changing a returned copy leaves the item unchanged | This method does no normalization or endpoint arithmetic |
| `ViewGetLayers` | One-element vector containing canonical `PCB_LAYER_ID::Edge_Cuts` (25) | Standard container allocation traces are not qualified |

The constructor does not set either the schematic-item or board-item flag. The native adapter uses public setters to make defined `BOX2I` states, the genuine constructor, derived and base dispatch, and genuine inherited no-op drawing/zero LOD. It compiles unchanged pinned source and the genuine `VIEW_ITEM`/`VIEW` destructor closure; it fabricates no base implementation or reference success.

The header declaration and empty derived destructor are a minimum co-port recorded in `pcbnew.zone_manager.application.ui.p001`. Rust exposes explicit fallible `destroy`, delegating directly to accepted `ViewItemBase::destroy`. This retains the precise `common.view.application.ui.p002` / `KIGFX::VIEW_ITEM::~VIEW_ITEM` deferral. Ordinary Rust memory release does not claim the missing view lifetime effects. Three public requests reach this boundary; native returns a genuine result and executes its genuine cleanup. Other constructor fixtures inspect the live object's values and do not qualify registered-view cleanup. Unit remains partial, with no golden.

Native source/link closure, exact replay, current and MSRV Rust, malformed controls with immediate successful followups, and import-free wasm are required. Local GCC 15.2/glibc 2.43/wxWidgets 3.2.9 evidence is diagnostic; exact-head GCC 13.3/glibc 2.39/wxWidgets 3.2.4 CI and separate review remain the acceptance gates.
