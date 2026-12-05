# Preserve property source corpus LF bytes on Windows

The accepted property source corpus has canonical LF Git bytes, but lacked an
explicit checkout rule. With core.autocrlf=true, a clean Windows checkout
projects all 10,291 lines to CRLF, so generate_source_cases.py --check fails
its required byte-exact comparison. Removing only checkout CR bytes recovers
the exact generated and committed corpus. This is inherited from accepted
rust26e1d046, not a numerical or corpus-content mismatch.

Add the exact cases/common.properties.application.ui.p002.jsonl text eol=lf
rule beside the existing per-corpus policies. Keep the generator comparison,
all canonical corpus/control bytes, production source and native inputs
unchanged. The controls already inherit oracle/.gitattributes LF policy.
The parent applies the same narrow checkout correction to all three remaining
batch topics; no open implementation topic is imported.

Validation checks real Git checkout with core.autocrlf=true and core.eol=crlf,
the exact generator check, canonical raw-blob equality, and isolated checkout
mutation with this rule removed. The latter must reproduce CRLF drift.
This policy correction does not qualify a new native runtime or change partial
status; complete final-head hosted validation remains required.
