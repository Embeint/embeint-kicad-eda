#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run the existing live checks on one host and one audited shared oracle.

The original workflows remain the specifications of their unit checks. Only
checkout, installation, artifact transport and default workspace checks are
replaced. Every source step and replacement is recorded in the execution plan.
Feature-specific and vendored Cargo checks, the two small sanitized header
harnesses, and the accepted-base isolation build remain distinct checks.
"""
import argparse
import glob
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time

import yaml

ROOT = Path(__file__).resolve().parents[2]
BRANCH = 'port/combined-port-batch'
BRANCH_PREFIX = 'port/batch-'
TRANSPORT = {'Download same-run audited oracle', 'Verify and install shared oracle'}
INSTALL = {'Install toolchain and oracle dependencies',
           'Install the repository Rust toolchain and wasm target',
           'Install the native oracle prerequisites'}
MANUAL = 'Generate only the exact audited baseline after live agreement'
BASE_BUILD = "Build the base revision's oracle, without this unit"
ACTIONS = ('actions/checkout@', 'actions/setup-python@',
           'actions/upload-artifact@', 'actions/download-artifact@')


def workflows(root):
    catalog = json.loads((root / 'port/tools/shared_oracle_jobs.json').read_text())
    paths = {v['workflow'] for v in catalog.values()}
    paths.update(p.relative_to(root).as_posix()
                 for p in (root / '.github/workflows').glob('rust-*-live.yml')
                 if p.name != 'rust-shared-oracle-live.yml')
    return sorted(paths)


def expand(value, env):
    """Resolve only the expression used by the retained runtime environment."""
    def replacement(match):
        key = match[1]
        if key not in env:
            raise ValueError(f'Unknown environment expression: {key}')
        return env[key]
    value = re.sub(r'\$\{\{\s*env\.([A-Z_]+)\s*\}\}', replacement, str(value))
    if '${{' in value:
        raise ValueError(f'Unresolved expression: {value}')
    return value


def default_cargo_check(line):
    """Only the default feature set is covered by workspace-wide validation."""
    if not re.match(r'^cargo (?:fmt|clippy|test|check) ', line):
        return False
    if any(x in line for x in ('--features', '--no-default-features', '--all-features',
                               'vendor/', '\\', '&&', ';', '|', ' >', ' <')):
        return False
    # Reject future options rather than accidentally calling them equivalent.
    words = shlex.split(line)
    valued = {'--manifest-path', '-p', '--package', '--target', '--lib'}
    flags = {'--locked', '--all-targets', '--check', '--nocapture'}
    i = 2
    while i < len(words):
        word = words[i]
        if word in valued:
            if word == '--lib':
                i += 1
                continue
            i += 2
        elif word in flags or re.fullmatch(r'-j[1-8]', word) or word in ('--', '-D', 'warnings'):
            i += 1
        elif word in ('$crates', 'vector2wx'):
            i += 1
        else:
            return False
    return True


def transform(command, installation=False):
    lines = []
    replacements = []
    source = iter(command.splitlines(keepends=True))
    for line in source:
        plain = line.strip()
        if installation and (plain.startswith('sudo apt-get ') or
                plain.startswith('rustup default ') or
                plain.startswith('rustup toolchain install 1.99.1 ') or
                plain.startswith('rustup toolchain install "$RUST_TOOLCHAIN" ') or
                plain == 'bash port/tools/install_oracle_runtime.sh' or
                plain == 'for src in /etc/apt/sources.list.d/*; do if grep -qs packages.microsoft.com "$src"; then sudo rm -f "$src"; fi; done'):
            original = line
            while line.rstrip().endswith('\\'):
                line = next(source)
                original += line
            lines.append(': # covered by batch toolchain/dependency installation\n')
            replacements.append({'command': original.rstrip(), 'covered_by': 'batch-dependencies'})
        elif default_cargo_check(plain):
            lines.append(': # covered by batch workspace fmt/clippy/test/portable-wasm\n')
            replacements.append({'command': plain, 'covered_by': 'workspace'})
        elif re.match(r'^(?:python3|/usr/bin/python3) port/oracle/prepare.py --output-dir ', plain):
            stage = shlex.split(plain)[-1]
            lines.append('python3 port/tools/run_port_batch.py attach --stage "'+stage+'"\n')
            replacements.append({'command': plain, 'covered_by': 'shared-source-export'})
        elif plain.startswith('bash port/oracle/build.sh '):
            args = shlex.split(plain)
            if len(args) != 5 or args[3] != '$PWD/port/oracle':
                raise ValueError(f'Unexpected shared build invocation: {plain}')
            lines.append('python3 port/tools/run_port_batch.py attach --stage "'+args[2]+'" --work "'+args[4]+'"\n')
            replacements.append({'command': plain, 'covered_by': 'shared-native-build-and-ctest'})
        elif plain in ('python port/tools/bootstrap_west.py',
                       '.port-venv/linux/bin/west update',
                       'python port/tools/bootstrap_west.py --check'):
            lines.append(': # covered by batch west bootstrap\n')
            replacements.append({'command': plain, 'covered_by': 'west-bootstrap'})
        else:
            lines.append(line)
    return ''.join(lines), replacements


def plan(root):
    entries = []
    base_seen = False
    for path in workflows(root):
        raw = (root / path).read_bytes()
        doc = yaml.safe_load(raw)
        for job_name, job in doc['jobs'].items():
            inherited = {str(k): str(v) for k,v in doc.get('env', {}).items()}
            inherited.update({str(k): str(v) for k,v in job.get('env', {}).items()})
            for index, step in enumerate(job['steps']):
                name = step.get('name', step.get('uses', 'unnamed'))
                entry = {'workflow': path, 'sha256': hashlib.sha256(raw).hexdigest(),
                         'job': job_name, 'index': index, 'name': name,
                         'timeout_seconds': int(job.get('timeout-minutes', 360)) * 60}
                if 'uses' in step:
                    if not step['uses'].startswith(ACTIONS):
                        raise ValueError(f'Unsupported action in {path}: {step["uses"]}')
                    entry['covered_by'] = 'batch-checkout-dependencies-and-artifact'
                    if step['uses'].startswith('actions/upload-artifact@'):
                        entry['artifact_paths'] = step['with']['path'].splitlines()
                elif name in TRANSPORT:
                    entry['covered_by'] = 'same-host-audited-oracle-without-transport'
                elif name == MANUAL:
                    if step.get('if') != "github.event_name == 'workflow_dispatch' && inputs.generate_golden":
                        raise ValueError('Golden generation admission changed')
                    entry['covered_by'] = 'excluded-manual-golden-migration'
                elif name == BASE_BUILD and base_seen:
                    entry['covered_by'] = 'one-accepted-base-isolation-build'
                else:
                    if step.get('if') and step['if'] != "inputs.oracle_artifact == ''":
                        raise ValueError(f'Unsupported step condition in {path}: {step["if"]}')
                    env = dict(inherited)
                    env.update({str(k): str(v) for k,v in step.get('env', {}).items()})
                    # The baseline revision comes from a trusted workflow env,
                    # never from interpolating event text into a shell command.
                    if name == BASE_BUILD:
                        env['BASE'] = os.environ.get('BATCH_BASE', 'origin/rust')
                        base_seen = True
                    env = {k: expand(v, env) for k,v in env.items()}
                    entry['env'] = env
                    entry['cwd'] = step.get('working-directory', '.')
                    entry['run'], entry['replacements'] = transform(step['run'], name in INSTALL)
                entries.append(entry)
    return entries


def collect_artifacts(root, output, entries, runner_temp=None):
    """Preserve original upload selections once, deduplicating identical bytes."""
    destination = output / 'artifacts'
    blobs = destination / 'blobs'
    blobs.mkdir(parents=True, exist_ok=True)
    manifest = destination / 'selections.json'
    selections = json.loads(manifest.read_text()) if manifest.exists() else []
    for entry in entries:
        if 'artifact_paths' not in entry:
            continue
        selected = {}
        missing = []
        for pattern in entry['artifact_paths']:
            pattern = pattern.strip().replace('${{ runner.temp }}', str(runner_temp or os.environ['RUNNER_TEMP']))
            if '${{' in pattern or pattern.startswith('!'):
                raise ValueError(f'Unsupported artifact selection: {pattern}')
            path = Path(os.path.expanduser(pattern))
            if not path.is_absolute():
                path = root / path
            matches = glob.glob(str(path), recursive=True)
            if not matches:
                missing.append(pattern)
            files = []
            for name in matches:
                match = Path(name)
                if match.is_file():
                    files.append(match)
                elif match.is_dir():
                    for folder, _, names in os.walk(match, followlinks=False):
                        files.extend(Path(folder)/n for n in names if (Path(folder)/n).is_file())
            for file in files:
                with file.open('rb') as stream:
                    digest = hashlib.file_digest(stream, 'sha256').hexdigest()
                blob = blobs / digest
                if not blob.exists():
                    shutil.copyfile(file, blob)
                selected[str(file)] = digest
        selections.append({'workflow': entry['workflow'], 'runner_temp':str(runner_temp),
                           'files': selected, 'missing': missing})
    manifest.write_text(json.dumps(selections, indent=2)+'\n')


def attach(args):
    """Expose the same immutable native graph at a consumer's original path."""
    native = Path(os.environ['BATCH_NATIVE']).resolve(strict=True)
    stage = Path(os.environ['BATCH_STAGE']).resolve(strict=True)
    if args.stage:
        dest = Path(args.stage)
        if not dest.exists():
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.symlink_to(stage, target_is_directory=True)
        elif dest.resolve() != stage:
            for name in ('source-manifest.json', 'reference.tar'):
                if hashlib.sha256((dest/name).read_bytes()).digest() != hashlib.sha256((stage/name).read_bytes()).digest():
                    raise ValueError(f'Consumer uses a different source export: {dest/name}')
    if args.work:
        dest = Path(args.work)
        dest.mkdir(parents=True, exist_ok=True)
        for name in ('oracle-build', 'oracle-src'):
            path = dest / name
            if not path.exists():
                path.symlink_to(native / name, target_is_directory=True)
            if path.resolve() != native / name:
                raise ValueError(f'Consumer uses a different native build: {path}')


def execute(root, output, entries):
    output.mkdir(parents=True, exist_ok=True)
    (output / 'plan.json').write_text(json.dumps(entries, indent=2)+'\n')
    results = []
    failed_jobs = set()
    deadlines = {}
    temporary = Path(os.environ.get('RUNNER_TEMP', str(output / 'temp')))
    temporary.mkdir(parents=True, exist_ok=True)
    session = Path(tempfile.mkdtemp(prefix='port-batch-', dir=temporary))
    baseline = session / 'baseline'
    baseline.mkdir(parents=True, exist_ok=True)
    for entry in entries:
        identity = (entry['workflow'], entry['job'])
        job_temp = session / 'jobs' / (Path(identity[0]).stem+'-'+identity[1])
        job_temp.mkdir(parents=True, exist_ok=True)
        # Different historical jobs sometimes reuse the same temporary path.
        # Snapshot their upload selections while they still belong to this job,
        # before the next job can overwrite those bytes.
        if 'artifact_paths' in entry:
            collect_artifacts(root, output, [entry], job_temp)
        if 'run' not in entry:
            continue
        if identity in failed_jobs:
            results.append({'workflow': identity[0], 'step': entry['name'], 'status': 'blocked-by-earlier-failure'})
            continue
        stem = Path(identity[0]).stem+'-'+str(entry['index'])
        script = output / (stem+'.sh')
        # Only the accepted-base isolation fixture is shared between jobs. All
        # report paths retain their original spelling within a fresh job root,
        # including when a job fails before it can produce any output.
        command = entry['run'].replace('$RUNNER_TEMP/base-', '$BATCH_BASE_TEMP/base-')
        script.write_text('set -euo pipefail\n'+command, encoding='utf-8')
        env = dict(os.environ)
        env.update(entry['env'])
        env['RUNNER_TEMP'] = str(job_temp)
        env['BATCH_BASE_TEMP'] = str(baseline)
        if identity not in deadlines:
            deadlines[identity] = time.monotonic() + entry.get('timeout_seconds', 360*60)
        remaining = max(1, int(deadlines[identity] - time.monotonic()))
        print(f'::group::{stem}: {entry["name"]}', flush=True)
        with (output / (stem+'.log')).open('w') as log:
            process = subprocess.run(['timeout', '--signal=TERM', '--kill-after=10s',
                                      str(remaining)+'s', 'bash', str(script.resolve())], cwd=root / entry['cwd'],
                                     env=env, stdout=log, stderr=subprocess.STDOUT)
        # Keep individual logs even when a unit fails, and continue the other
        # units so a single combined run reports all newly exposed failures.
        result = {'workflow': identity[0], 'step': entry['name'], 'exit_code': process.returncode}
        results.append(result)
        (output / 'results.json').write_text(json.dumps(results, indent=2)+'\n')
        print((output / (stem+'.log')).read_text(errors='replace')[-12000:], flush=True)
        print('::endgroup::', flush=True)
        if process.returncode:
            failed_jobs.add(identity)
    (output / 'results.json').write_text(json.dumps(results, indent=2)+'\n')
    return int(bool(failed_jobs))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='operation', required=True)
    for operation in ('plan', 'run'):
        p = sub.add_parser(operation)
        p.add_argument('--output', required=True, type=Path)
    p = sub.add_parser('attach')
    p.add_argument('--stage')
    p.add_argument('--work')
    args = parser.parse_args()
    if args.operation == 'attach':
        attach(args)
        return 0
    entries = plan(ROOT)
    if args.operation == 'plan':
        args.output.write_text(json.dumps(entries, indent=2)+'\n')
        print(f'{len(workflows(ROOT))} workflows; {len(entries)} source steps accounted for')
        return 0
    return execute(ROOT, args.output, entries)


if __name__ == '__main__':
    sys.exit(main())
