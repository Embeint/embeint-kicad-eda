# IDF common/helper undefined source domains

Reference pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.
This is a local reference-defect record; nothing is submitted upstream.

* `common/io/idf/idf_common.cpp`, `IDF3::CalcAngleDeg`: converting a nonfinite
  `ang / M_PI * 1800000.0` to `int` is undefined. Equal infinite endpoints or a
  NaN endpoint reproduce it; segment center/offset calculation also reaches it.
* `IDF3::GetOutline` dereferences `aLines.begin()` without checking emptiness.
  An empty input list reproduces the end-iterator dereference.
* `IDF_OUTLINE::IsCircle` dereferences the front of an empty outline. `push(nullptr)`
  eventually dereferences its null item. Pointer-valued header fixtures may also
  introduce null/dangling ownership; the new source programs do not fabricate aliases.
* `idf_helpers.cpp` passes signed `char` values directly to `isspace` and
  `std::toupper`. Bytes 128..254 are neither unsigned-char values nor EOF when
  promoted on the target's signed-char ABI. For example an unquoted `0x80` token
  or an input `0xfe` to CompareToken reaches undefined behavior. Byte `0xff`
  promotes to EOF and remains defined. Bytes inside a quoted token do not reach
  the token-content ctype calls, so that entire byte range is not broadly refused.

Confirmation: C++ defined-domain rules and unchanged source inspection; generated
`port/controls/idf-common.jsonl` contains reduced controls. A guard-only renamed
projection detects the actual reached operations before executing the genuine
program. These are exact refusals, never successful parity results or exemptions.
The paired valid neighbors (quoted high bytes, EOF byte, invalid initial indices,
ordinary geometry, empty-outline IsCCW and successful constructor followups) remain
in the public/control streams.
