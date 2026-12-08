# Evaluator passes signed UTF-8 bytes to ctype

Location: pinned `common/libeval/numeric_evaluator.cpp`, getToken's variable and
unit-suffix `isalpha`/`isalnum` calls, pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`.

On the qualified signed-char profile, reached UTF-8 bytes 128-254 are negative
and are neither unsigned-char values nor EOF. Calling ctype with them is outside
its defined domain. Examples are `abc\u00e9`, `1mm\u00e9`, `\u03bc` and
`1\u00b5m` when the byte tokenizer reaches the relevant character.

Confirmation: source/domain inspection and matched native/Rust preflight
refusals. The primary source is unchanged and does not execute the undefined
ctype call. The guard follows actual token order: the valid degree unit is
recognized before ctype, while `@\u00e9` and `1+@\u00e9` stop at the earlier
lexical error without examining the later character. They remain public cases.

Reproduce with `reached-undefined-*` fixtures and `reference-recovery-edge-0/1`
from the numeric evaluator generator and full-stream validator. Production
locale/character services remain host qualification, separate from this C++
input-domain defect. No upstream submission was made.
