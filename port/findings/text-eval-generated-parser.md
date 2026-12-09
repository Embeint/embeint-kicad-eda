# Generated text parser implementation

The unit `build.common.text_eval.generated.pure.p001` owns all 16 recorded
fixed-stack Lemon functions and all 33 grammar reductions. It consumes canonical
tokens and AST/document/diagnostic types from the accepted header foundation.

| Upstream operations | Implemented behavior | Observable check | Remaining gate |
| --- | --- | --- | --- |
| ParseAlloc, ParseInit, ParseFinalize, ParseFree | Allocation callback, null/free/failure, reset, reverse destruction | Callback event order, stack sentinel and error counter | Independent review and hosted qualification |
| yy_find_shift_action, yy_find_reduce_action, ParseFallback | Exact generated tables, defaults, early return, valid nonterminal lookup | Every state/terminal pair and every defined reduce slot | Same |
| yy_shift, yy_reduce | Fixed stack, pending reductions, all 33 productions | Full typed AST, intermediate stack and output slot | Same |
| yyStackOverflow, yy_pop_parser_stack, yy_destructor | Stack clearing, canonical ownership and reverse destruction | 94 through 120 nesting boundaries, reuse after reset/overflow | Same |
| yy_syntax_error, yy_parse_failed, yy_accept, Parse | Suppression counter, true EOF distinction, callbacks, document transfer | Three collector/output slots, malformed streams and continuation | Same |
| String NUMBER reduction | C-locale stod prefix and range behavior, caught error/zero continuation | Native decimal/hex/NaN/tiny probes and retained parser cases | Target glibc2.39 qualification |

No owned continuation is deferred. The adapter calls the entire unchanged pinned
wrapper translation unit's generated parser, not a second implementation. Its
generated C/H copies and Rust tables come from verified mapped raw source bytes.
The generator refuses unsupported full-source hashes, even when metadata is
changed to agree. The existing real TLS owner remains unique. Wrapper/tokenizer
and evaluator ownership does not change.

Generated source assertions define terminal and helper lookup preconditions;
protocol controls reject violations before entering native code. The declared
profile is NDEBUG, fixed stack100, no fallback/error-symbol/dynamic-stack/debug
branches. Null free is exercised; null feed/init/finalize and invalid callbacks
are outside the source's defined domain. Safe Rust stores typed semantics and
exposes logical allocation callbacks rather than claiming native ABI storage.

Development validation compares all 1,724 public token programs and 134 raw
controls/followups (1,858 requests) against genuine compiled source, with zero
deferrals. The corpus includes all reductions, precedence, random valid/error
streams, token truncation, non-UTF8 bytes and wrapped signed terminal codes.
81,009 additional bounded numeric strings match diagnostic GCC13/std::stod.
Local glibc2.43/wx3.2.9 results are diagnostic; exact-head hosted
GCC13.3/glibc2.39/wx3.2.4 qualification and independent review remain required.
Initial golden creation and final source revision/counts will be recorded in an
addendum after the frozen-source validation.
