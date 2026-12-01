# include.gal.application.pure.p001 audit

Unit `include.gal.application.pure.p001`: the pinned (KiCad 4cf939778df0) `include/gal`
headers `bitmap_texture.h`, `compositor.h`, `cursors.h`, `definitions.h`, `gal.h`,
`gal_display_options.h` and `gal_print.h`, ported into `kicad-gal` (`kicad_gal::headers` and
one module per header). The oracle adapter is `port/oracle/shims/gal_pure_p001.cpp`, this crate
mirrors it, and `generate_cases.py` writes the corpus and controls.

## Scope

- Ported and compared: every inline body, enumeration, constant and default argument of the
  seven headers. Abstract classes (`COMPOSITOR`, `GAL_DISPLAY_OPTIONS_OBSERVER`,
  `PRINT_CONTEXT`, `GAL_PRINT`) are traits; their implementations are toolkit (OpenGL, Cairo,
  wx printing) hosts, represented in both adapters by recording subclasses whose calls,
  replies and destructor order are compared.
- `gal.h` only defines `GAL_API` (the shared-library export attribute); nothing to port.
- Typed deferral (tagged `// UNPORTED(<unit>)`), defined outside these headers:
  `common.gal.cairo.application.ui.p003` (`common/gal/cairo/cairo_print.cpp`):
  `KIGFX::GAL_PRINT::Create`. No header body calls it, so no case defers.
- Defined in `common.gal.application.ui.p001` (`common/gal/bitmap_texture.cpp`, `cursors.cpp`,
  `gal_display_options.cpp`) and ported there (`kicad_gal::bitmap_texture_source`,
  `cursors_source`, `gal_display_options_source`): `KIGFX::FitImageToTexture`, `KIGFX::RgbToRgba`,
  `KIGFX::ImageToRgba`, `CURSOR_STORE::GetCursor`, `CURSOR_STORE::GetStockCursor` (the production
  `cursors_source::CursorStore`, with the private constructor, `storeGetCursor` and cursor maps),
  `KIGFX::GAL_DISPLAY_OPTIONS::GAL_DISPLAY_OPTIONS` and `KIGFX::GAL_DISPLAY_OPTIONS::NotifyChanged`;
  formerly typed deferrals here (see `port/findings/gal-pure-header-port-wired-addendum.md`).
- Minimum co-port recorded for this unit by `include.view.application.ui.p001` (open PR #132):
  a `RenderTarget` in `kicad_view::view`. This unit's `kicad_gal::definitions::RenderTarget`
  has the same values, domain (`0..=7`), constants and methods; when #132 is accepted the view
  type is to become this one.

## Evidence

| Upstream | Rust | Successful operation and observable result compared | Gap |
| --- | --- | --- | --- |
| `BITMAP_CACHE_MAX_BYTES`, `MAX_LAYERS_FOR_VIEW` | `bitmap_texture::BITMAP_CACHE_MAX_BYTES`, `definitions::MAX_LAYERS_FOR_VIEW` | values (`constants`) | none |
| `RENDER_TARGET` | `definitions::RenderTarget` | every enumerator; `static_cast` of 0..7 read back with the matching enumerator (`enum-RENDER_TARGET-*`) | values outside 0..7 are undefined: refusal controls |
| `KICURSOR`, `GRID_STYLE`, `GAL_ANTIALIASING_MODE`, `GRID_SNAPPING`, `CROSS_HAIR_MODE` | `cursors::KiCursor`, `gal_display_options::{GridStyle, GalAntialiasingMode, GridSnapping, CrossHairMode}` | every enumerator; any `int` (limits, neighbours, random) cast and read back (`enum-*`) | none |
| `COMPOSITOR()` | `CompositorBase::new` | `m_width`, `m_height` after construction (`initial` of every `compositor` case) | none |
| `~COMPOSITOR()` (empty, virtual) | drop of `Box<dyn Compositor>` | deletion through the base dispatches to the implementation's destructor, recorded last | none |
| `COMPOSITOR` pure virtuals | `Compositor` trait | each called through the base with edge and random arguments and scripted replies; protected members read and written through the subclass (`compositor-*`) | host behaviour itself belongs to the GAL units |
| `GAL_DISPLAY_OPTIONS::SetCursorMode`, `GetCursorMode` | `GalDisplayOptions::set_cursor_mode`, `get_cursor_mode` | any `int` mode set and read; full member snapshots (`display-options-*`) | none |
| `~GAL_DISPLAY_OPTIONS()` (empty, virtual) | `GalDisplayOptions::destroy` (empty body, then the accepted `~OBSERVABLE`) | executed (a genuine deletion at the end of every `display_options` case), but not observed: no recording subclass, so the replies would not change if the deletion were omitted; this empty body is evidenced by execution only, unlike the recorded `COMPOSITOR` and `GAL_PRINT` destructor orders | observers are the libs.core unit's |
| `GAL_DISPLAY_OPTIONS` members | `GalDisplayOptions` fields, `from_members` | every member assigned (any `int` enum, IEEE bit patterns incl. NaN payloads) and read back | none: the oracle assigns every member after the genuine constructor, so the reply does not depend on it; the constructor itself is compared by `common.gal.application.ui.p001` |
| `~GAL_DISPLAY_OPTIONS_OBSERVER()` (empty, protected virtual) | `GalDisplayOptionsObserver` trait | a derived observer destroyed (`observer`) | none |
| `~PRINT_CONTEXT()`, `~GAL_PRINT()` (empty, virtual) and their pure virtuals | `PrintContext`, `GalPrint` traits | calls through the base pointers with scripted replies; deletion order `~TEST_GAL_PRINT` then its owned context (`print-*`) | calling a `PRINT_CONTEXT` member through the null `GetPrintCtx()` is undefined: refusal controls |
| `CURSOR_STORE::GetCursor`'s default `aHiDPI = false` | `CursorStoreApi::get_cursor_default`, `DEFAULT_GET_CURSOR_HIDPI` | the argument a call without `aHiDPI` passes, observed by the renamed probe class (`cursor-default-*`) | the body belongs to `common.gal.application.ui.p001` |
| `CURSOR_STORE::CURSOR_DEF` | `cursors::CursorDef` | aggregate type only (no default member initializers, no body) | none |

## Corpus

705 public cases (fixed seed 20261130): `constants` 1, `enum` 168, `cursor_default` 60,
`observer` 1, `compositor` 169, `display_options` 158, `print` 148; programs reach the
4096-step bound. 48 controls: 6 out-of-domain `RENDER_TARGET` values, 4 null-context print
calls, 38 malformed requests. Doubles travel only by copy, so every IEEE pattern (signed zeros,
subnormals, infinities, quiet and signalling NaNs with payloads) must arrive bit for bit.

## Local evidence

Owned WSL work root `~/kicad-port-galpure`, extracted Ubuntu g++-13 13.3.0 with the hosted
`GLIBC_TUNABLES`, the glibc 2.39 libm preload, local glibc and distribution wx 3.2.9 (not the
hosted wx 3.2.4 build); libpoppler-glib-dev extracted into the work root only. Oracle sha256
5b19fc330462911166a1f632f72c9f7895cdba2b9da268ce0e6af2c2061ff027; all 26 oracle ctests passed.
`kicad-difftest compare` and `check`: 705 cases, 705 compared exactly, 0 deferred, 0 failures,
golden matched; `compare_controls.py`: 48 controls refused identically by both programs.
