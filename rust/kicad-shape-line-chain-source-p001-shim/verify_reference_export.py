#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Independently bind every exported/compiled reference file to native Git blob bytes.

This unit-local guard does not change the shared exporter. --prepare scopes both Git newline
settings to that exporter subprocess. Run before compilation and again with --compiled-root.
"""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'port/oracle'))
from pin import KICAD_PIN


def verify(stage, compiled_root=None):
    manifest_bytes = (stage / 'source-manifest.json').read_bytes()
    manifest = json.loads(manifest_bytes)
    if manifest['kicad_pin'] != KICAD_PIN:
        raise ValueError('unexpected reference pin')
    paths = list(manifest['files'])
    for name in paths:
        path = PurePosixPath(name)
        if path.is_absolute() or '..' in path.parts or '\n' in name or '\r' in name:
            raise ValueError('unexpected reference path')
    requests = ''.join(KICAD_PIN + ':' + path + '\n' for path in paths).encode()
    result = subprocess.run(['git', 'cat-file', '--batch'], cwd=ROOT, input=requests,
                            capture_output=True, check=True)
    blobs = io.BytesIO(result.stdout)
    bindings = {}
    with tarfile.open(stage / 'reference.tar') as archive:
        entries = list(archive)
        if any(not e.isfile() and not e.isdir() for e in entries):
            raise ValueError('unexpected non-file reference member')
        regular = [e.name for e in entries if e.isfile()]
        members = set(regular)
        if len(members) != len(regular) or members != set(paths):
            raise ValueError('manifest/archive path set differs')
        for name in paths:
            header = blobs.readline().split()
            if len(header) != 3 or header[1] != b'blob':
                raise ValueError('native Git blob unavailable: ' + name)
            raw = blobs.read(int(header[2]))
            if len(raw) != int(header[2]) or blobs.read(1) != b'\n':
                raise ValueError('truncated native Git blob: ' + name)
            exported = archive.extractfile(name).read()
            raw_hash = hashlib.sha256(raw).hexdigest()
            if exported != raw or manifest['files'][name] != raw_hash:
                raise ValueError('export differs from raw native Git blob: ' + name)
            row = {'git_blob': header[0].decode(), 'raw_sha256': raw_hash,
                   'export_sha256': hashlib.sha256(exported).hexdigest()}
            if compiled_root is not None:
                compiled = (compiled_root / name).read_bytes()
                if compiled != raw:
                    raise ValueError('compiled source differs from raw native Git blob: ' + name)
                row['compiled_sha256'] = hashlib.sha256(compiled).hexdigest()
            bindings[name] = row
    if blobs.read():
        raise ValueError('extra native Git blob replies')
    return {'pin': KICAD_PIN, 'overlay_revision': manifest['overlay_revision'],
            'source_manifest_sha256': hashlib.sha256(manifest_bytes).hexdigest(),
            'file_count': len(bindings), 'all_raw_equal': True, 'files': bindings}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--stage', type=Path, required=True)
    parser.add_argument('--prepare', action='store_true')
    parser.add_argument('--compiled-root', type=Path)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    if args.prepare:
        env = os.environ.copy()
        env.update({'GIT_CONFIG_COUNT': '2', 'GIT_CONFIG_KEY_0': 'core.autocrlf',
                    'GIT_CONFIG_VALUE_0': 'false', 'GIT_CONFIG_KEY_1': 'core.eol',
                    'GIT_CONFIG_VALUE_1': 'lf'})
        subprocess.run([sys.executable, str(ROOT / 'port/oracle/prepare.py'),
                        '--output-dir', str(args.stage)], cwd=ROOT, env=env, check=True)
    report = verify(args.stage, args.compiled_root)
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_bytes((json.dumps(report, indent=2, sort_keys=True) + '\n').encode())
    print(f"Every {report['file_count']} reference file equals its raw native Git blob"
          + (' (export and compiled tree)' if args.compiled_root else ' (export)'))


if __name__ == '__main__':
    main()
