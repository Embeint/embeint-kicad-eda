#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Validate the IDF comparison with the same per-case policy as the shared CI gate."""
import argparse
import json
from pathlib import Path
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'port/tools'))
import check_goldens_policy as policy


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('report', type=Path)
    args = parser.parse_args()
    uid = 'common.io.idf.application.pure.p001'
    units = {p.stem: tomllib.loads(p.read_text(encoding='utf-8'))
             for p in (ROOT / 'port/units').glob('*.toml')}
    cases = policy.case_ids(ROOT / 'port/cases' / f'{uid}.jsonl', uid)
    print(json.dumps(policy.verify_report(args.report, uid, 'partial', 'compare', cases, units),
                     sort_keys=True))


if __name__ == '__main__':
    main()
