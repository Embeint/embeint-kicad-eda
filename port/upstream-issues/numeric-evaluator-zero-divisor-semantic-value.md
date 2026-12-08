# Evaluator zero-divisor reduction leaves an indeterminate double

Location: mapped `@build/common/libeval/grammar.c`, rule 11, lines 941-952;
generated from pinned `common/libeval/grammar.lemon` at
`4cf939778df04d2b747bb2c4714fc5014a7565c7`.

For a zero denominator the reduction calls `parseError` and sets `valid`, but
does not assign the temporary's dValue. A later numeric read is undefined.
Reduced examples: `1/0`, `(1/0);`, `x=1/0;`, `1/0+1;`. Feed each through
`common.libeval.application.ui.p001`, kind `program`, units 1, with one process
step whose text is the expression's wide integer units.

Confirmation: source inspection plus the separately generated checked preflight
detect the exact reached read. The port stores an absent semantic double and
refuses that same read; it does not bless an observed arbitrary native number.
No undefined original execution is claimed as numerical evidence. Public
`1/0;` and `1/(x=0)` do not read the missing value and preserve their defined
error/NaN/mutation behavior. Their native/Rust replies match.

Reproduce through generated `port/controls/numeric-evaluator.jsonl` and
`port/tools/validate_numeric_evaluator.py`. Further exact-target runtime evidence
belongs to the PR gate. This report is local to the Embeint fork; nothing has
been submitted upstream.
