# S-expression parser reads an uninitialized double after some conversion failures

Pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.
Location: `libs/sexpr/sexpr_parser.cpp:175:192` (numeric atom branch).

Trigger: Parse(". "), Parse("(-.)"), an overflowing all-decimal floating token,
or an inexact underflow whose wxString::ToCDouble conversion leaves its output
untouched. The source declares `double fnumb`, ignores ToCDouble's status and
passes fnumb to SEXPR_DOUBLE. A false conversion can also write a valid prefix,
so rejecting every false return would remove defined behavior (`1..2` gives 1).

Confirmation: source inspection plus a standalone genuine wx conversion probe
initialized the output to 17 and -29. The `.`, `-.` and `..` conversions preserved
the respective values, while `1..2` assigned 1 in both trials. The native guard
uses the same distinction and refuses only a reached untouched-output read.
No execution of the undefined parser read is counted as a reference result.

Reduced public controls retain the original bytes/IDs and immediate valid
followups check process recovery. Rust returns a typed undefined-domain error.
This is a local reference-defect record; nothing was sent upstream.
