# Generated text parser

This crate implements the 16 fixed-stack Lemon functions and 33 reductions in
`@build/common/text_eval/text_eval.c` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The checked generator projects tables
from the mapped raw C and rejects any unsupported source hash, including changes
outside those tables. Native reference copies retain every original byte.

The parser consumes canonical `kicad-text-eval::Token` values and produces its
canonical `Document`/`Node` types. Tokenization, wrapper evaluation and tracing
retain their existing owners. All 33 reductions execute their full continuation,
including invalid string numbers producing the original diagnostic and zero node.

`Parser::feed` receives the current output slot and optional error collector on
every call, matching the generated extra argument and native callback lookup.
The low byte of the signed token code must name a terminal (0 through 23).
Wrapped token integers retain the original signed comparison with zero for EOF.
Lookup helpers preserve the generated asserted preconditions; a shift state above
38 returns directly without inspecting the token. Invalid helper preconditions
return a typed error instead of indexing outside an array.

Storage has a fixed 100-entry capacity. Overflow destroys the semantic stack and
retains the source's error counter behavior. `init` abandons owned semantic values
as the original does; `finalize` destroys them in reverse stack order without
resetting the error counter or output. Native inline tokens have no semantic
allocation, so their Rust byte backing is released on reset. Output replacement
uses owned documents; acceptance leaves the stack sentinel. Sentinel semantic
storage is never read.

The allocation host observes the x86-64 native parser's 104832-byte request and
allocation failure/free callbacks. Rust separately owns safe typed storage; this
interface is not an ABI-compatible memory allocator. The shim bounds each program
to 512 operations and token input to 16384 bytes before the source's 1023-byte
truncation. Native request isolation bounds the original reset leaks.

Number conversion implements bounded target glibc2.39 C-locale `std::stod`, including consumed
prefixes, hexadecimal rounding, NaN integer payloads and exact/inexact tiny errno
handling. This includes the target's retained NaN-payload overflow errno and
its lost initial rounding bit during tiny shifts. The decimal reader's precision
budget differs from the hexadecimal reader; newer glibc versions fixed these
behaviors. Rust's decimal parser provides rounding; exact boundary arithmetic uses
`num-bigint` 0.4.6, `num-integer` 0.1.47 and `num-traits` 0.2.19, all dual
MIT/Apache-2.0 and GPLv3 compatible. The code forbids unsafe operations and builds
on Rust 1.85 and `wasm32-unknown-unknown`.

The native adapter includes the entire unchanged wrapper source once, which in
turn includes the raw generated C. The accepted full parser source remains the
unique owner of the genuine TLS callback. Source hashes, compilation inputs,
archive ownership and both final executable links are checked with fault controls.
