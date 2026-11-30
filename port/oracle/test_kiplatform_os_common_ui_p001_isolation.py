#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Shared-oracle isolation check for libs.kiplatform.os.common.application.ui.p001.

This unit adds sixteen --wrap fakes to the unix application ui adapter's layer (fdopen,
unlink, rename, getpid, strerror, fwrite, flock, lseek/lseek64, read, write,
ftruncate/ftruncate64, __realpath_chk, wxFileName::FileExists, wxRemoveFile), changes how
open's mode, realpath's caller buffer, errno and warning-level log records are handled there,
and links its own adapter last. Given an oracle built from the base revision (without this
unit) and one built from this revision, every other unit's committed corpus is replayed
through both and the reply streams must be byte-identical: the unix application ui unit's own
corpus included, whose C++ replies this unit must leave unchanged. Run from a checkout:
python3 port/oracle/test_kiplatform_os_common_ui_p001_isolation.py BASE NEW
"""
import hashlib
from pathlib import Path
import subprocess
import sys

UNIT = "libs.kiplatform.os.common.application.ui.p001"
CASES = Path(__file__).resolve().parent.parent / "cases"


def run(binary, payload):
    process = subprocess.run([binary], input=payload, capture_output=True, timeout=1800)
    return process.returncode, process.stdout


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: test_kiplatform_os_common_ui_p001_isolation.py BASE_ORACLE NEW_ORACLE")
    base, new = sys.argv[1:]
    corpora = sorted(p for p in CASES.glob("*.jsonl") if p.stem != UNIT)
    if not corpora:
        raise SystemExit(f"no corpora under {CASES}")
    differing, lines = [], 0
    for corpus in corpora:
        payload = corpus.read_bytes()
        base_code, base_out = run(base, payload)
        new_code, new_out = run(new, payload)
        count = payload.count(b"\n")
        lines += count
        same = base_code == new_code and base_out == new_out
        digest = hashlib.sha256(new_out).hexdigest()[:16]
        print(f"{'same' if same else 'DIFFERENT'} {corpus.stem}: {count} requests, "
              f"exit {new_code}, replies sha256 {digest}")
        if not same:
            differing.append(corpus.stem)
    print(f"{len(corpora)} other units, {lines} requests: "
          f"{len(corpora) - len(differing)} identical, {len(differing)} different")
    if differing:
        raise SystemExit("replies differ with the os/common io adapter and fakes linked: "
                         + ", ".join(differing))


if __name__ == "__main__":
    main()
