# common.application.pure.p001 port

Unit `common.application.pure.p001` (`common/dpi_scaling.cpp`, `common/executable_names.cpp`,
`common/locale_io.cpp`, `common/lseq.cpp`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## A new crate for common/

No accepted crate holds `common/` bodies or the `PCB_LAYER_ID`/`LSEQ` types, so the unit opens the
portable crate `kicad-common`. The minimum co-ports it needs (`PcbLayerId`, `Lseq`'s
constructors) are recorded for the header units `include.application.ui.p009` and
`include.application.pure.p004` to adopt. Later `common/` units can extend the crate.

## Both configurations are compared

`executable_names.cpp` chooses its literals with `#ifdef __WINDOWS__` and `locale_io.cpp` its
mechanism with `USE_WXLOCALE` (1 exactly when `_WIN32` is defined). The oracle is a Linux build,
but both files only depend on these macros in their own bodies. Every header they include is
included first, then the macros are defined and the unchanged files included inside a namespace
(`port/oracle/reference/common_p001_windows.cpp`). That way the Windows bodies are compiled by
the reference compiler and compared, rather than ported but left unchecked. `wxLocale` there is a
recording replacement. Its effect on the process belongs to the host, and the source only creates
and deletes it. The Windows build's 16-bit `wchar_t` does not change any of these ASCII units.

## LOCALE_IO state and host

The file-statics become a host-owned `LocaleIoGlobals` passed by exclusive reference, which
serialises access as the source's mutex does. The oracle includes the unchanged `locale_io.cpp` in
an overlay translation unit, so each request can inject and read those statics. Requests can
therefore start from histories that would otherwise take 2^32 steps to reach (a count of
`UINT_MAX`, a live object at count 0). The `live` objects of such a history are real
`LOCALE_IO` objects, created silently before the statics are set, so every destructor the corpus
runs belongs to a live object.

## Undefined domain

Only one operation is undefined: assigning a null `setlocale( LC_NUMERIC, nullptr )` result to
the `std::string`. The oracle's wrapper never hands that null to the genuine body, and both
programs refuse the request. Every unsigned count wrap is defined, as is `delete` of a null
`wxLocale*` (no call) and the leak of a replaced one (no call). These are all public cases. No
reference defect is recorded.
