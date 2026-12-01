# Addendum: the include/gal pure header deferrals to common/gal are wired

Addendum to `gal-pure-header-port.md` (unit `include.gal.application.pure.p001`).

The seven typed `Unported` deferrals that `kicad_gal` returned for declarations of these headers
defined in `common/gal/bitmap_texture.cpp`, `cursors.cpp` and `gal_display_options.cpp` (unit
`common.gal.application.ui.p001`) are removed. The bodies are ported in that unit's
`kicad_gal::bitmap_texture_source`, `cursors_source` and `gal_display_options_source` and compared
by its corpus (`port/cases/common.gal.application.ui.p001.jsonl`); see
`common-gal-p001-remaining-sources-port.md` and `rust/kicad-gal-common-shim/AUDIT.md`.

Signatures changed with the bodies, because the bodies need typed hosts:

- `fit_image_to_texture`, `rgb_to_rgba` and `image_to_rgba` moved to `bitmap_texture_source`, over a
  `WxImageHost` (and the accepted `KimathLog` for `KiROUND`), returning `GalResult`; `rgb_to_rgba`
  takes its count as the reference's 64-bit `size_t` (`u64`). `GalError` gained `Length` for
  `std::length_error`.
- The production `cursors::CursorStore` unit struct is replaced by
  `cursors_source::CursorStore<H: CursorHost, P: PgmHost>`, which holds `GetCursor`'s static store
  (`CursorMaps`) and implements the unchanged `CursorStoreApi`; its `GetCursor` defers at `Pgm()`
  (unit `common.generated.ui.p002`).
- `GalDisplayOptions::new` returns the constructed object (it cannot fail), and
  `GalDisplayOptions::notify_changed` is an associated function over a `NotifyChangedHost`, which owns
  the options, the observers' arena and the observer calls, as the accepted `Notify` template needs.

`GAL_PRINT::Create` (unit `common.gal.cairo.application.ui.p003`) remains this unit's only deferral.

This unit's corpus never called the wired bodies, so its result is unchanged. Rerun against the
oracle that includes the extended adapter (local diagnostic, extracted g++-13 13.3.0): 705 cases,
705 exact, 0 deferred, 0 failures; 48 controls identical on both programs.
