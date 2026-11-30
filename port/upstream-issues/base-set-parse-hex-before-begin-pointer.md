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

Observed behaviour of the reference build: GCC 13.3 at `-O3` compiles the comparison
`rstart > rend` as the intended `rstart >= aStart` and the subtraction `aStart + aCount - 1 -
rstart` as the byte offset; the oracle's results are deterministic, and the corpus of unit
`include.application.pure.p001` compares them exactly. The port does not refuse ordinary calls:
refusing every call would make the member unusable, and no input avoids the construct. It models
the two pointers as signed offsets from `aStart` (`rstart = aCount - 1`, `rend = -1`), which is
the value GCC computes. It refuses only the inputs whose pointer arithmetic goes further outside
the buffer than this common construct, or reads outside it: a negative `aCount` and an `aCount`
larger than the caller's buffer (both programs refuse them, see
`port/oracle/fixtures/include-pure-p001-controls.jsonl`, cases `base-set-parse-n-*`).

A conforming rewrite would iterate an index (`for( int i = aCount - 1; i >= 0; --i )`) and
compute `byte_count` as `aCount - 1 - i`; its results are those the oracle produces.

Confirmation state: suspected reference defect, recorded for review; not reported upstream.
