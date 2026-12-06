<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Diagnostic convex hull evidence

`summary.json` binds the clean compiled checkpoint, raw Git source verification, full
comparison/control/replay reports, CTest log, metadata and artifact hashes. Full local
artifacts and binaries are retained in `%TEMP%/convex-hull173-native` and the dedicated
Linux root `~/convex-hull173-native`. Earlier build logs remain separate.

These are measurements on GCC15.2/glibc2.43/wx3.2.9, not target qualification. Final-head
hosted CI rebuilds and compares the genuine source on GCC13.3/glibc2.39/wx3.2.4 with the
same-run verified shared transport. It also repeats every selected accepted consumer.
The unit stays partial because production wx logging remains unavailable. Independent
review is pending, and no golden is introduced.
