# include.application.ui.p010: page_info.h, printout.h and logging.h

Unit `include.application.ui.p010` lists eight headers. This finding records the first
partial port, which covers three of them whole (`include/page_info.h`, `include/printout.h`,
`include/logging.h`), and what remains.

## Decisions

- `PAGE_SIZE_TYPE` is a scoped enumeration, so its underlying type is fixed (`int`) and every
  `int` is a value of the type: the port holds it as `PageSizeType(i32)` and the corpus reaches
  every accessor with values outside the enumerators.
- `wxPaperSize` has no fixed underlying type; its 119 enumerators take the implicit values 0 to
  118, so the values of the type are 0 to 127. A member value outside that range cannot exist, and
  a request that would store one is refused as undefined.
- `GetWidthIU`/`GetHeightIU` return `int` from a `double` product: the conversion is defined only
  when the truncated product is representable. The generator classifies each request with exact
  rational arithmetic rounded to the nearest double, and the undefined ones are controls.
- `GetWidthMM`/`GetHeightMM` divide by a finite non-zero constant after multiplying by one, so a
  NaN result is always the operand with the quiet bit set (GCC 13.3 emits `mulsd` then `divsd`).
  The port builds that NaN from the operand's bits, so wasm, which does not fix NaN payloads,
  agrees with native.
- `PAGE_INFO`'s constructors are out-of-line (`common.application.ui.p029`). The oracle links the
  genuine pinned `common/page_info.cpp`, starts from a genuine `PAGE_INFO()` and assigns the private
  members; Rust's `PageInfo::from_members` builds the same state. These are fixture comparisons of
  the header accessors, not constructor comparisons. The deferred `page_info.cpp` members run
  genuinely in the oracle, so their cases become comparisons once that unit is ported.
- The custom size statics (`s_user_width`, `s_user_height`) are defined and initialised in
  `page_info.cpp`. Portable code has no global state, so they are the caller-held
  `PageInfoStatics`; their process-initial values defer.
- `PRINTOUT_SETTINGS`'s key function `Save` lives in `common/printout.cpp`, which includes pcbnew's
  `pcbplot.h`. The oracle defines `Save` and `Load` as fail-closed aborts
  (`port/oracle/reference/printout_unreachable.cpp`) to emit the vtable; no case calls them, and
  the Rust `save`/`load` defer to `common.application.ui.p030`.
- `WX_LOG_TRACE_ONLY` forwards to `wxLogInterposerTemp::DoLogRecord`, which resolves to the
  inherited `wxLogChain::DoLogRecord` in libwx. The oracle records that call and the base
  constructor with `--wrap` (unarmed calls forward), and the port makes both calls through the typed
  `LogHost`.

## Remaining headers

- `include/lockfile.h` (`LOCKFILE`): every body is inline. It needs the accepted `FILE_LOCK`
  (`kicad_kiplatform_unix::common_io`) and `IsRemovablePath`, a faithful model of the nlohmann
  parser's accept/reject decisions, `dump()` (sorted keys, escaping, strict UTF-8 that throws) and
  `value()`'s type errors (which `readOwner` catches after a partial assignment), `wxString` to and
  from `std::string` through `wxConvLibc`, and typed hosts for `wxGetUserId`, `wxGetHostName`,
  `wxFileName::IsDirWritable`, `std::random_device` (the evaluation order of the unsequenced
  `( rd() << 32 ) | rd()` must be read from the GCC 13.3 object) and the `KICAD_LOCKING` trace. Its
  oracle side would arm the shared kiplatform unix fake layer and needs that layer to record calls
  made by new wraps in the same call list.
- `include/lib_tree_model_adapter.h`, `include/origin_viewitem.h`, `include/panel_hotkeys_editor.h`,
  `include/pcb_base_frame.h`: GUI classes whose constructors are in other units
  (`common.application.ui.p026`, `common.application.ui.p029`, the hotkeys panel's and pcbnew's
  units) and whose objects need wx data-view, `EDA_ITEM`, panel or frame bases in the oracle.

## Callers

No accepted deferral named this unit before this port (`git grep include.application.ui.p010`
outside the generated extractor records found none), so no caller was rewired.
