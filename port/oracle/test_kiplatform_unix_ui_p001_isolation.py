#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Shared-oracle isolation check for libs.kiplatform.os.unix.application.ui.p001.

This unit links its adapter and the kiplatform-unix-ui-reference archive into the shared
kicad-oracle and wraps more than a hundred C library, GLib/GIO, GTK, libsecret, poppler,
cairo and wx functions there. Every other adapter must behave as if nothing were wrapped.
Given an oracle built from the base revision (without this unit) and one built from this
revision, every other unit's committed corpus is replayed through both and the reply streams
must be byte-identical. Run from a checkout: python3 port/oracle/test_..._isolation.py BASE NEW
"""
import hashlib
from pathlib import Path
import subprocess
import sys

UNIT = "libs.kiplatform.os.unix.application.ui.p001"
# libs.kiplatform.os.common.application.ui.p001 arms this unit's fakes from its own adapter; a
# base revision older than that unit has no adapter for its corpus, which its own isolation
# check (test_kiplatform_os_common_ui_p001_isolation.py) replays instead.
SHARED = {UNIT, "libs.kiplatform.os.common.application.ui.p001"}
CASES = Path(__file__).resolve().parent.parent / "cases"


def run(binary, payload):
    process = subprocess.run([binary], input=payload, capture_output=True, timeout=1800)
    return process.returncode, process.stdout


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: test_kiplatform_unix_ui_p001_isolation.py BASE_ORACLE NEW_ORACLE")
    base, new = sys.argv[1:]
    corpora = sorted(p for p in CASES.glob("*.jsonl") if p.stem not in SHARED)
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
        raise SystemExit("replies differ with the unix application ui wraps linked: "
                         + ", ".join(differing))


if __name__ == "__main__":
    main()
