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
corpus included, whose C++ replies this unit must leave unchanged. Only the requests the base
checkout's corpus has are replayed (the unix unit's five continuation cases added with this
unit are compared by its own job), and a unit the base revision lacks is skipped: the base
oracle has no adapter code for them, and the gate and that unit's own job compare them. Later
pull requests that change any corpus or adapter run this replay too. Run from a checkout:
python3 port/oracle/test_kiplatform_os_common_ui_p001_isolation.py BASE_ORACLE NEW_ORACLE BASE_CHECKOUT
"""
import hashlib
from pathlib import Path
import subprocess
import sys

UNIT = "libs.kiplatform.os.common.application.ui.p001"
SKIPPED = {UNIT}
CASES = Path(__file__).resolve().parent.parent / "cases"


def run(binary, payload):
    process = subprocess.run([binary], input=payload, capture_output=True, timeout=1800)
    return process.returncode, process.stdout


def main():
    if len(sys.argv) != 4:
        raise SystemExit("usage: test_kiplatform_os_common_ui_p001_isolation.py BASE_ORACLE NEW_ORACLE BASE_CHECKOUT")
    base, new, checkout = sys.argv[1:]
    base_cases = Path(checkout) / "port" / "cases"
    corpora = sorted(p for p in CASES.glob("*.jsonl") if p.stem not in SKIPPED)
    if not corpora:
        raise SystemExit(f"no corpora under {CASES}")
    differing, lines, added, new_units = [], 0, 0, []
    for corpus in corpora:
        before = base_cases / corpus.name
        if not before.is_file():
            # The base oracle has no adapter for a unit this revision adds; the gate and
            # that unit's own job compare its corpus.
            print(f"new {corpus.stem}: not in the base revision")
            new_units.append(corpus.stem)
            continue
        # Only the requests the base revision has: one this revision adds may need adapter
        # code the base oracle lacks, and is compared by the gate and its unit's own job.
        known = set(before.read_bytes().splitlines(keepends=True))
        requests = corpus.read_bytes().splitlines(keepends=True)
        kept = [line for line in requests if line in known]
        payload, count = b"".join(kept), len(kept)
        added += len(requests) - count
        base_code, base_out = run(base, payload)
        new_code, new_out = run(new, payload)
        lines += count
        same = base_code == new_code and base_out == new_out
        digest = hashlib.sha256(new_out).hexdigest()[:16]
        print(f"{'same' if same else 'DIFFERENT'} {corpus.stem}: {count} base requests "
              f"({len(requests) - count} added, not replayed), exit {new_code}, "
              f"replies sha256 {digest}")
        if not same:
            differing.append(corpus.stem)
    replayed = len(corpora) - len(new_units)
    print(f"{replayed} other units, {lines} base requests ({added} added, {len(new_units)} new "
          f"units not replayed): {replayed - len(differing)} identical, {len(differing)} different")
    if differing:
        raise SystemExit("replies differ with the os/common io adapter and fakes linked: "
                         + ", ".join(differing))


if __name__ == "__main__":
    main()
