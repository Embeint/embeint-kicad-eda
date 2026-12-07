<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Oval source implementation and remaining qualification

Unit `libs.kimath.src.geometry.oval.application.ui.p001` implements both owned
definitions and all continuations at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`.
See `rust/kicad-oval-shim/AUDIT.md` and its compiled-head validation summary.

At clean compiled `fad6596bae7dd56f03d62e39fd4eb15d06237052`, all 42 diagnostic
CTests pass. Of 5,013 public cases, 4,998 compare exactly and 15 defer at the
actual geometry-utils owner call in arc polygonization, with zero failures or
unprocessed rows. Full Windows/Linux/import-free wasm execution agrees on 5,089
replies including 76 controls/followups. Native C++ agrees on all non-deferred rows.

The two cap bodies, their append calls and SetClosed continuation are implemented;
the dependency deferral replaces only the unavailable callee. Once geometry-utils
is accepted, merge accepted `origin/rust`, wire its actual calls, retain every
request and rerun the arc/chain/oval callers. Do not import its open topic branch.

GCC15.2/glibc2.43/wx3.2.9 evidence is diagnostic. Exact final-head target CI and
independent review remain required; no target qualification or golden is claimed.
