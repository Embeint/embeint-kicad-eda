# Prefix probing can loop on a malformed BOM-selected file

Reference: KiCad pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
`common/io/io_utils.cpp`, `IO_UTILS::fileStartsWithPrefix`, and the linked
wxTextInputStream/wxConvAuto implementation.

Create an ordinary file containing hex `efbbbfffffffffffffff`. Call
`fileStartsWithPrefix(path, wxString(), true)`. The BOM selects UTF8, the
ten-byte conversion buffer fills without producing a character, and subsequent
ReadLine calls repeatedly return empty with READ_ERROR and EOF false. The
skip-empty-lines loop never exits. A readable suffix after these ten bytes is
not consumed. The same input with ignore=false returns normally; a nine-byte
malformed neighbour also returns, as does a line with an earlier decoded `a`.

Confirmation state: independently reproduced on diagnostic wx3.2.9/glibc2.43
with the genuine pinned function, and in the faithful Rust host. Standalone
three-read traces plus bounded 0.25-second owned-process kill/reap records are
retained under `%TEMP%/common-io-liveness-correction`. Exact wx3.2.4/glibc2.39
target-runtime confirmation remains pending behind an explicit gate.

This is a local reference-defect record, not a blanket comparison exemption or
an upstream report. The port preserves the production loop. The precise
harness controls and remaining qualification are documented in
`port/findings/common-io-bom-prefix-liveness.md`.
