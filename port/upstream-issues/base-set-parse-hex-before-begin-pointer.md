<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# BASE_SET::ParseHex forms a pointer before the start of its buffer on every call

Reference: KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`, `include/base_set.h:372-420`
(`int ParseHex( const char* aStart, int aCount )`, also reached from
`ParseHex( const std::string& )`).

Trigger: the parser walks the buffer backwards between two pointers,

```cpp
const char* rstart = aStart + aCount - 1;
const char* rend   = aStart - 1;
...
while( rstart > rend )
    int cc = *rstart--;
```

`aStart - 1` points before the first element of the array `aStart` points into, which
[expr.add]/4 leaves undefined: pointer arithmetic is defined only within the array and one
past its end. It is formed on every call, whatever the input. When the loop consumes every
byte, `rstart--` also produces the same before-the-start value. With `aCount == 0`,
`aStart + aCount - 1` is that value too, and `byte_count` is computed from it.

Reproduction (source analysis): any call, for example `BASE_SET s( 8 ); s.ParseHex( "1" );`.

The construct is undefined only when `aStart` is the start of its array. The `std::string`
overload always passes `c_str()`, so every call of it is undefined; a caller of the
pointer/count overload whose `aStart` has an accessible element before it (an interior pointer)
is defined, as long as `aStart + aCount - 1` stays inside the array and the bytes read are in it.

Handling in unit `include.application.pure.p001`: a confirmed reference defect is not a
comparison exemption (`port/AGENTS.md`), and GCC 13.3's deterministic output does not make the
evaluation defined, so both programs refuse every call with `aStart` at the start of its buffer
before making it, with `undefined: BASE_SET::ParseHex forms aStart - 1 before the buffer` (the
`parse_hex` and `parse_hex_n` requests; a negative count or one beyond the buffer keeps its
earlier `undefined include operation` refusal, checked first). The 187 public programs that
called these requests are now controls under their ids (188 such controls with
`base-set-parse-at-no-prefix`). The `parse_hex_at` request passes `buffer + prefix.size()` into
a `prefix + bytes` array, so the pinned pointer/count body is compared on a defined domain;
each of the 187 programs has a public `-prefixed` twin using it, and the prefix bytes are never
read. The Rust port (`BaseSet::parse_hex_at`) models the pointers as offsets from the array's
start and refuses `aStart` at offset 0, pointers formed outside the array and reads outside it.

A conforming rewrite would iterate an index (`for( int i = aCount - 1; i >= 0; --i )`) and
compute `byte_count` as `aCount - 1 - i`; its results are those the oracle produces.

Confirmation state: confirmed by source analysis and review ([expr.add]); recorded, not
reported upstream.
