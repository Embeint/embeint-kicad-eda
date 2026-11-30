# libs/core UI-class headers (libs.core.include.core.application.ui.p001)

Port of the five pinned headers `libs/core/include/core/{json_serializers,kicad_algo,multivector,raii,utf8}.h`
(KiCad 4cf939778df0). Status **partial**: every in-scope inline body is ported and compared, but
the corpus reaches callees whose bodies belong to other units (typed deferrals), so no golden is
blessed.

## Where the bodies live

| Header | Rust | Notes |
| --- | --- | --- |
| `kicad_algo.h` | `kicad_core::kicad_algo` | All eleven `alg` templates. |
| `multivector.h` | `kicad_core::multivector` | `MULTIVECTOR<T, FIRST, LAST>`, `ITERATOR_BASE` as `Iter`/`ConstIter`. |
| `raii.h` | `kicad_core::raii` | `NULLER`, `WINDOW_THAWER`, `WINDOW_DISABLER` over a `WxWindow` host trait. |
| `utf8.h` | `kicad_core::utf8` | `UTF8` inline members, `UTF8::uni_iter`, typed deferrals for `utf8.cpp`. |
| `json_serializers.h` | `kicad_core_json` (new crate) | `char_traits<wxUniChar>`, `adl_serializer<wxString>`, `adl_serializer<std::optional<T>>`. |

`kicad_algo.h` is used by `libs/kimath/src/geometry/shape_line_chain.cpp` (`run_on_pair`,
`pair_contains`), so it lives in `kicad-core`, which gains only a `kicad-map-helpers` dependency
(for the `wxString` of the deferred `UTF8` members) and stays outside the `kicad-math` closure.
`json_serializers.h` needs the accepted wx strict UTF-8 encoder (`kicad_font::wx_conv::utf8_str`,
which pulls `kicad-math`), so it is a separate crate rather than a `kicad-core` module.
`nlohmann::json` is the library's: the serializers are generic over a host `NlohmannJson`
(`is_null`, `get<std::string>`, assignment from `nullptr` and from a C string), and a value
type's serializer is an `AdlSerializer` implementation; the shim supplies the library model.

## Behaviour pinned down by the oracle

* `within_wrapped_range`'s `wxCHECK_MSG( __wrap > 0, ... )` reaches `wxOnAssert` with the
  condition `"\"__wrap > 0\""`: wx 3.2's `wxCHECK_MSG` stringifies `cond` and passes it through
  `wxFAIL_COND_MSG`, which stringifies it again.
* `alg::lexicographical_compare_three_way` takes the `__cpp_lib_three_way_comparison` branch
  (GCC 13, C++20): a NaN gives `unordered`, which KiCad maps to 1 (not the `#else` branch's -1/0).
* `UTF8::compare` returns libstdc++'s `traits_type::compare`, i.e. glibc's `memcmp`, whose nonzero
  value depends on the length compared. With the reference's `GLIBC_TUNABLES` (AVX2 unusable) the
  ifunc selects `__memcmp_sse2`. Its glibc 2.39 code (disassembled from the libc 2.39 binary)
  returns: for 1 byte and for more than 16 bytes the difference of the first differing bytes; for
  2 or 3 bytes `((a0 - b0) << 23) + ((a1 - b1) << 15) + (a[n-1] - b[n-1])`; for 4 to 16 bytes -1
  or 1 from big-endian word comparisons. The port reproduces exactly that
  (`kicad_core::utf8`, private `glibc_memcmp`); 52 cases cover every length from 1 to 40 and
  longer ones with the first difference in the head, the body and the overlapping tail. The local
  oracle runs glibc 2.43, whose results agree on every case.
* `adl_serializer<wxString>::to_json` is `j = s.ToUTF8()`: a C string, so the JSON string ends at
  the first NUL; a failed conversion (a code above U+10FFFF, after `wxFAIL_MSG` in
  `src/common/strconv.cpp:1165`) gives `""`, not a null pointer.
* `boost::ptr_vector::unique` deletes each item equal to the last kept one at once (the deletion
  and comparison events interleave), then compacts; `clear` and the destructor delete front to
  back; the container's buckets are destroyed last to first. Every `Type()`, `<`, `==` and
  deletion of the recording item is compared, so `ptr_vector::sort`'s `std::sort` comparison
  sequence (the accepted `kicad_core::stdalgo::sort`) is checked pair by pair.
* `nlohmann` 3.11.3's `type_error.302` texts (`type must be string, but is number`,
  `type must be boolean, but is ...`) are compared as part of the `from_json` replies.

## Deferrals (typed `Unported`)

* `libs.core.application.ui.p001` (`libs/core/utf8.cpp`, todo): `IsUTF8`,
  `UTF8::UTF8(const wxString&)`, `UTF8::UTF8(const wchar_t*)`, `UTF8::operator+=(unsigned int)`,
  `UTF8::operator=(const wxString&)`, `UTF8::wx_str`, `UTF8::operator wxString`,
  `UTF8::uni_forward` and `operator<<(std::ostream&, const UTF8&)`. `uni_iter`'s `operator++`,
  `operator++(int)`, `operator*` and `operator->` call `uni_forward` first and defer there.
* `wxOnAssert` (this unit; no unit ports the wx assertion handler): the production callee of
  `within_wrapped_range`'s `wxCHECK_MSG`, `MULTIVECTOR::operator[]`'s two `wxFAIL_MSG` (lines 266
  and 279) and `wxString::ToUTF8`'s `wxFAIL_MSG`. A returning host continues, as wx's default
  handler does, and is compared as a diagnostic.

## Evidence (local, owned WSL work root)

Extracted Ubuntu g++-13 13.3.0, hosted `GLIBC_TUNABLES`, the glibc 2.39 libm preload, distribution
wx 3.2.9 / boost 1.90 / glibc 2.43 (not the hosted wx 3.2.4 / boost 1.83 / glibc 2.39);
libpoppler-glib-dev extracted into the work root. 1111 fixed-seed public cases:

| Assertion host | Compared exactly | Deferred | Failures |
| --- | --- | --- | --- |
| production (deferring) | 984 | 127 (83 `wxOnAssert`, 44 `utf8.cpp`) | 0 |
| returning | 1067 | 44 (`utf8.cpp`) | 0 |

`check_deferrals.py` confirms the deferrals are exactly the cases reaching an assertion or a
`utf8.cpp` member. 101 controls (67 malformed requests, 29 undefined inputs, 5 harness limits) are
refused identically by the oracle and both Rust hosts; import-free wasm32 agrees with native Rust
on every case and control.

Adoption: `kicad_io::io_base::Utf8` was a stand-in `Vec<u8>` "until its unit ports the class"; it
is now `kicad_core::utf8::Utf8`. Unit `include.io.generated.ui.p001` re-checked against its golden:
755 cases, 755 compared, 0 deferred, golden matched (before: the accepted green golden of the
same 755 cases, blessed with the stand-in). No accepted `UNPORTED` deferral named this unit, so
no caller had a blocked continuation to rerun.

## Harness limits and refusals

* A `within_wrapped_range` loop of more than 2^28 iterations is a harness limit (both programs);
  the portable API refuses a floating loop past that bound (`IterationLimit`); integer loops are
  closed-form in Rust. A floating loop that makes no progress never terminates and is refused.
* Iterator invalidation follows the standard exactly: the harness models libstdc++'s vector
  capacity growth (`size + max( size, 1 )`), so a `push_back` without reallocation invalidates only
  the past-the-end iterator; `erase` invalidates its position onwards, `clear` the bucket, `unique`
  the compacted tail from the new size.
* `uni_iter` comparisons across different strings are refused (unspecified pointer order); a null
  and a non-null iterator order null first (GCC's address order).

## Follow-ups

* Port `libs/core/utf8.cpp` (unit `libs.core.application.ui.p001`) to resolve the `utf8.cpp`
  deferrals; its corpus can reuse this unit's UTF8 scripts' final steps as continuation cases.
* Hosted qualification of the `memcmp` model runs on glibc 2.39 in this unit's live workflow.
