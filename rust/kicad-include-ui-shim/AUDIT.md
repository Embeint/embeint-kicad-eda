# include.application.ui.p010 audit (partial: three of eight headers)

Pin 4cf939778df04d2b747bb2c4714fc5014a7565c7. The unit record lists eight headers. This pass ports
three of them whole, in the portable crate `kicad-include-ui`; the other five are remaining work.

| Header | State |
| --- | --- |
| `include/page_info.h` | ported (`kicad_include_ui::page_info`) |
| `include/printout.h` | ported (`kicad_include_ui::printout`) |
| `include/logging.h` | ported (`kicad_include_ui::logging`) |
| `include/lockfile.h` | remaining |
| `include/lib_tree_model_adapter.h` | remaining |
| `include/origin_viewitem.h` | remaining |
| `include/panel_hotkeys_editor.h` | remaining |
| `include/pcb_base_frame.h` | remaining |

## Owned bodies and their evidence

| Upstream | Rust | Checked result | Gap |
| --- | --- | --- | --- |
| `MIN_PAGE_SIZE_MILS`, `MAX_PAGE_SIZE_PCBNEW_MILS`, `MAX_PAGE_SIZE_EESCHEMA_MILS`, `MIN_PAGE_SIZE_MM`, `MAX_PAGE_SIZE_PCBNEW_MM`, `MAX_PAGE_SIZE_EESCHEMA_MM` | `page_info::*` constants | the values (`constants` case, mm as IEEE bits of the parenthesised macro) | the unparenthesised `*_MM` macro text re-associates inside a caller's expression; documented on the constants |
| `enum class PAGE_SIZE_TYPE` | `PageSizeType` (newtype over `int`, the fixed underlying type) | the 16 enumerator values; out-of-enumerator `int` values reach every accessor | none |
| `GetType`, `GetPageFormatDescription`, `IsDefault`, `IsPortrait`, `GetWxOrientation`, `GetPaperId`, `GetWidthMils`, `GetHeightMils`, `GetSizeMils` | `PageInfo` methods | value and member state on 48 fixtures, plus `IsDefault` on every type and orientation | none |
| `GetWidthMM`, `GetHeightMM` (`m_size.x * 25.4 / 1000`) | `get_width_mm`, `get_height_mm` | bits, including signalling and quiet NaNs with payloads, infinities, subnormals, random finite and random-bit sizes | NaN results are modelled from the operand (quiet bit set), as SSE2 `mulsd`/`divsd` by finite non-zero constants produce them; wasm does not fix NaN payloads |
| `GetWidthIU`, `GetHeightIU`, `GetSizeIU` | `get_width_iu`, `get_height_iu`, `get_size_iu` | the `int` results where the truncated double product is representable; every other product is a refusal control | none |
| `SetWidthMM`, `SetHeightMM` | `set_width_mm`, `set_height_mm` | argument evaluated, then the deferred `SetWidthMils`/`SetHeightMils` (deferred cases; the oracle runs the genuine continuation) | continuation in `common.application.ui.p029` |
| `GetCustomWidthMils`, `GetCustomHeightMils` | `PageInfoStatics` getters | value for 12 explicit statics fixtures | the process's initial statics (page_info.cpp) defer |
| `PRINTOUT_SETTINGS( const PAGE_INFO& )`, `~PRINTOUT_SETTINGS`, `PrintBorderAndTitleBlock` | `PrintoutSettings::new`, drop, `print_border_and_title_block` | every member after construction and after public member writes, the `m_pageInfo` identity, the page read through it | `Save`/`Load` (`common.application.ui.p030`) have no case: the oracle has only fail-closed stubs |
| `WX_LOG_TRACE_ONLY()`, `DoLogRecord` | `WxLogTraceOnly::new`, `do_log_record` | the recorded base constructor and the forwarded `wxLogInterposerTemp::DoLogRecord` calls (this, level, message, info) for levels 0 to 10000, 2^32 + 7, 2^63, 2^64 - 1 | none |

## Deferrals (`Unported`)

`common.application.ui.p029`: `PAGE_INFO::PAGE_INFO( PAGE_SIZE_TYPE, bool )`, the protected
`PAGE_INFO( const VECTOR2D&, const PAGE_SIZE_TYPE&, wxPaperSize, const wxString& )`, both
`SetType`, `GetTypeAsString`, `IsCustom`, `SetPortrait`, `SetWidthMils`, `SetHeightMils`,
`SetCustomWidthMils`, `SetCustomHeightMils`, `Format`, `GetPageFormatsList`, `updatePortrait`, and
the statics `s_user_width`/`s_user_height` (`PageInfoStatics::new`).

`common.application.ui.p030`: `PRINTOUT_SETTINGS::Save`, `PRINTOUT_SETTINGS::Load`.

## Fixtures, not constructors

A page is a genuine `PAGE_INFO()` (the oracle links the unchanged pinned `common/page_info.cpp`)
whose private members are then assigned through explicit-instantiation member access; Rust builds
the same member values with `PageInfo::from_members`. These are header-accessor comparisons on an
explicit fixture, not constructor comparisons. The statics are a caller-held `PageInfoStatics`
(no global state); the oracle assigns and restores the real statics around every case.

## Oracle

`port/oracle/shims/include_ui_p010.cpp` with the audited `page-info-reference` archive, shared
with the include/plotters header adapter
(`common/page_info.cpp`, unchanged, linking `properties-reference` for `common/eda_units.cpp`'s
`Mm2mils`, and `reference/printout_unreachable.cpp`, the fail-closed `Save`/`Load` that emit
`PRINTOUT_SETTINGS`'s vtable). `WX_LOG_TRACE_ONLY`'s base-class calls are `--wrap` recorders
(`INCLUDE_UI_P010_WRAPS`): `_ZN19wxLogInterposerTempC2Ev` (recorded and forwarded) and
`_ZN10wxLogChain11DoLogRecordEmRK8wxStringRK15wxLogRecordInfo` (recorded while armed, forwarded
otherwise).

## Controls

Refusals, identical in both programs: an int-returning IU accessor whose truncated double product
is not representable in `int` (NaN, infinities, values at or beyond 2^31, at or below
-2^31 - 1), a `wxPaperSize` member value outside 0..127, and malformed requests.
