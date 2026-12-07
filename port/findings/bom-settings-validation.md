<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# BOM settings validation

All 24 source definitions and continuations in
common.settings.application.thin.replacement.p001 are implemented. Field/view/
format equality, inequality and name-only ordering; all built-ins/lists; JSON
conversion, omitted readOnly flags, defaults, mutation order and vector temporary
assignment retain the unchanged source behavior. Canonical strings and accepted
core serializers are reused. Header notes record only the minimum three types,
defaults, fixed-underlying enum and its two mapping bodies; other owner fields
and statuses remain untouched.

Clean compiled checkpoint `83309ce01f14081709f8e123b69285a3c8bf1118`, tree
`b7bf9b52251c93f18c734ea457b2ab402dde4ea2`, passes 42 CTests. Public programs:
944 exact, 67 precise production wxOnAssert deferrals, zero failures or unprocessed.
With 86 controls, C++ matches 1,030 rows and every deferred row has a genuine
defined C++ result. Windows/Linux Rust and import-free wasm match all 1,097 replies.
All 67 deferred programs additionally complete exactly with a returning host in
C++, Windows/Linux Rust and wasm; extended wasm has 1,164 rows. These replays do
not remove or bless the original production deferrals.

The actual source, BOM objects and JSON library execute natively, including the
explicit template instantiations. No source patch, fake constructor/header or
private reset is used. The real assertion hook and static state are isolated per
request. Byte-preserving JSON wire data keeps invalid UTF-8, NUL and numeric type
information visible; exception types/messages and partial state are compared.
Source/overlay blobs independently match raw Git. See AUDIT and its compact
bindings/continuation report for exact scope, counts, artifacts and limits.

Status remains partial without a golden. Local GCC15.2/glibc2.43/wx3.2.9 evidence
is diagnostic; exact-head target CI and independent review remain pending.
Production wxOnAssert availability, standard allocation/copy/static-table traces,
other settings classes and full lazy-module tracing remain unqualified. No
existing Rust UNPORTED caller names the new BOM types/functions; unrelated opaque
settings slots remain unchanged. No open topic is imported.
