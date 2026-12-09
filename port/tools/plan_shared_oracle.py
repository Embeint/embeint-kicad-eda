#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Select affected reusable unit checks; never coordinate separate workflow runs."""
import argparse
import json
from pathlib import Path
import subprocess

import check_live_triggers as triggers

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = 'port/tools/shared_oracle_jobs.json'
COMMON = ('port/tools/generate_shared_consumers.py', 'port/tools/test_generate_shared_consumers.py', MANIFEST, 'port/tools/plan_shared_oracle.py', 'port/tools/shared_oracle.py',
          'port/tools/install_oracle_runtime.sh',
          'port/tools/test_shared_oracle.py', 'port/tools/test_plan_shared_oracle.py',
          'port/tools/check_live_triggers.py',
          '.github/workflows/rust-shared-oracle-live.yml')


def select(root, changed, branch, manual=False):
    jobs = json.loads((root / MANIFEST).read_text(encoding='utf-8'))
    files, packages, units = triggers.context(root)
    selected = {}
    for name, entry in jobs.items():
        path = root / entry['workflow']
        patterns, errors = triggers.derive(root, entry['workflow'], path.read_text(encoding='utf-8'),
                                            files, packages, units)
        if errors:
            raise ValueError(f'{name}: {errors}')
        patterns += entry['extra_paths'] + list(COMMON)
        # A newly ported unit has no pre-batch workflow. Migration identities
        # remain inputs for the members that actually have that history.
        if 'original_workflow' in entry:
            patterns.append(entry['original_workflow'])
        admitted = any(triggers.matches(pattern, branch) for pattern in entry['branches'])
        selected[name] = manual or (admitted and any(triggers.matches(pattern, path)
                                                   for pattern in patterns for path in changed))
    return selected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--event', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    event = json.loads(args.event.read_text(encoding='utf-8'))
    manual = 'pull_request' not in event
    branch, changed = '', []
    if not manual:
        pr = event['pull_request']
        branch = pr['base']['ref']
        # Local Git avoids the API's changed-file limit and pagination, including
        # deleted paths and both names of renames. Revision strings are argv only.
        changed = subprocess.check_output(['git', 'diff', '--no-renames', '--name-only', '-z',
            pr['base']['sha'] + '...' + pr['head']['sha']], cwd=ROOT).decode().split('\0')[:-1]
    selected = select(ROOT, changed, branch, manual)
    with args.output.open('a', encoding='utf-8') as stream:
        stream.write('selected=' + json.dumps(selected, separators=(',', ':')) + '\n')
        stream.write('any=' + str(any(selected.values())).lower() + '\n')
    print('Selected unit checks:', ', '.join(name for name, yes in selected.items() if yes) or 'none')


if __name__ == '__main__':
    main()
