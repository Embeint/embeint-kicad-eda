# S-expression parser source bucket

Owns all six recorded definitions in `libs.sexpr/sexpr_parser.cpp:1:219`,
unit `libs.sexpr.application.ui.p001`, at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Canonical `kicad-sexpr` nodes,
constructors, ownership, destructor and exceptions are reused. Filename decoding
calls the accepted `kicad-string-utils` From_UTF8 body; the MinGW source's inline
duplicate has the same three-step UTF8/current/8-bit fallback. No external
library is added.

| Definition | Implemented branches and checked observations | Remaining qualification |
| --- | --- | --- |
| PARSER::PARSER | line number starts at one; genuine public native constructor | None in body |
| PARSER::~PARSER | Empty body; canonical owned trees retain iterative Rust destruction | No native address/allocation identity claim |
| PARSER::Parse | Fresh iterator for each input, persistent line state, first expression only, ignored trailing bytes | 65,536 input bytes and 128 recursive child levels |
| PARSER::parseString | Every whitespace byte, unclosed/empty lists, unmatched close, raw escaped quoted bytes, missing quote exception, ignored quoted newlines, numeric predicate, octal/overflow strtoll, ignored ToCDouble status, symbol path, missing-delimiter format exception, EOF null | Explicit numeric host; no successful result is claimed for an uninitialized double read |
| PARSER::ParseFromFile | Calls complete GetFileContents then parseString with the same parser state; source file exceptions retain line state for following calls | Production file service |
| PARSER::GetFileContents | Complete UTF/current/8-bit filename fallback, rb mode, length <=0 exception, size_t conversion of failed length, resize/zero-filled buffer, ignored read count, RAII file close | Native fixture files cover full reads, empty/missing names, UTF8/8-bit fallback and NUL filenames. A recording short-read host checks the ignored count and zero tail; asynchronous real-file truncation is not claimed |

The portable API takes explicit file and wx conversion hosts; it performs no
filesystem operations itself. Request-owned native temporary files run inside
RunIsolated and are opened by the genuine pinned `wxFFile` path. No private
PARSER state is fabricated or read. Successive public parses observe line-number
continuations. The native result always comes from unchanged pinned parser
bodies; the adapter shares the accepted public tree encoder.

The new parser source and adapter each compile once in their own static library.
Both drivers retain the original canonical sexpr.cpp and complete string_utils.cpp
owners. Closure checks verify raw source/header SHA256s, actual compiler include
dependencies, both drivers, both new archives and all accepted dependency archives;
18 mutations remove/duplicate/change those inputs and must fail.

## Numerical defined domain

The source ignores ToCDouble's false status. Some failures still assign a valid
prefix (`1..2` gives 1); others leave fnumb untouched (`.`), making the subsequent
SEXPR_DOUBLE constructor read undefined state. Two independent initialized outputs
in the native guard distinguish those cases before the actual source call. A guard
never supplies the returned tree or a successful parsed number.

The diagnostic numeric host implements only the parser's validated ASCII decimal
alphabet in the initial C locale and round-to-nearest mode. Overflow and no-write
underflow precisely refuse the undefined source read. Exact subnormal decimals
remain valid. At the smallest normal value glibc's normal-precision tininess test
uses the exact rational cutoff MIN_NORMAL - 2^-1076 before its subnormal shift;
coefficient/exponent decimal comparisons retain exact values and introduce no
tolerance. Exact tiny values, both signs and all three sides of that cutoff are
in the corpus. This host is not a port of arbitrary strtod inputs or all rounding
modes. Reference facts were checked against glibc 2.39 stdlib/strtod_l.c;
no glibc source was copied into the implementation.

## Request conservation and evidence

The corpus contains 2,889 fixed-seed public parser programs. Ten complete program
IDs remain separately in `port/controls/sexpr-parser.jsonl`: byte-046, undefined-0
through undefined-6, tiny-cutoff-0-False and tiny-cutoff-0-True. Nine reach an
uninitialized native double read; one reaches the explicit recursion bound.
These are exact refusals and never successful comparisons. Raw malformed inputs
have immediate valid source followups. Source PARSE_EXCEPTION/length_error replies
are real results, separately counted by the full validator.

`validate_sexpr_parser.py` conserves the parser corpus, refusal fixtures, raw
controls, both accepted sexpr corpora and their original controls. It binds each
executable hash before/after execution and compares every envelope and order.
The complete stream is also executed in import-free wasm. Existing header/source
case files and original controls are unchanged. No golden or expected reply is
created. Initial diagnostic replay of 2,897 parser programs gives 2,887 exact
results and ten exact refusals, with zero failures or deferrals.

External local artifacts live under `D:/agent-port-scratch/sexpr-parser-20261209/`.
GCC15/glibc2.43/wx3.2.9 diagnostics are not hosted qualification. The unit remains
partial pending production host integration; final-head independent review,
GCC13.3/glibc2.39/wx3.2.4 combined hosted replay, all CTests, raw artifact/Git
bindings and current-target merge-tree equality remain the merge gate.

## Independent fixture-boundary correction

Frozen-head independent review reproduced native/Rust disagreement on method
names such as `./a` and on a reviewer-owned absolute file path. Only installed
fixture names had been constrained; a later read could leave the request cwd
or alias a fixture through a spelling the Rust map did not recognize. Both
fixture hosts now refuse decoded `.`, `..`, slash and backslash names before
any file open. Empty and missing basenames still execute genuine source errors;
NUL suffixes retain actual From_UTF8 truncation. The portable parser's Host
interface remains unrestricted for a real application host. Raw controls cover
both read entry points and immediate recovery. No existing program is removed.

Fixture installation also bounds the decoded UTF8 basename to 255 bytes, matching
the native fixture filesystem component limit. The portable file Host has no
such imposed limit. Exact 255-byte ASCII/Unicode file programs succeed; 256-byte
fixture names are explicit harness refusals on both sides. Names after an
embedded NUL are measured after the source's filename conversion.

The first GCC15 full caller replay retained eight known max_size mismatches in
its strict report, matching `sexpr-string-max-size-toolchain.md`. The separate
GCC13 build uses the reference's C++20 header behavior instead of changing the
accepted guard, the Rust constant or the caller controls. Its glibc2.43/wx3.2.9
runtime is still diagnostic and does not replace the hosted target gate.
