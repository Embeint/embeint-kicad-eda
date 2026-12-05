#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Transport one audited oracle between compatible jobs of the same workflow run.

This is a same-commit artifact, never a cross-commit compiler cache. Consumers
verify the producer checksum, run identity, pinned raw sources, overlay, embedded
provenance, floating-point profile and actual dynamic-library bytes before use.
"""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'port/oracle'))
from pin import KICAD_PIN, SOURCE_PATHS

PROFILE = 'ubuntu2404-gcc13-wx324-sse2-v1'
TUNABLES = 'glibc.cpu.hwcaps=-AVX,-AVX2,-FMA,-FMA4,-AVX512F'
EXECUTABLES = ('oracle-build/kicad-oracle', 'oracle-build/oracle-properties-bootstrap',
               'oracle-build/oracle-properties-probe')
BUILD_PAYLOAD = EXECUTABLES + ('oracle-build/oracle-provenance.json',
                              'oracle-build/compile_commands.json', 'oracle-build/binary.sha256')
PAYLOAD = BUILD_PAYLOAD + ('source-manifest.json', 'reference.tar', 'ctest.log',
                          'compiled-bindings.json')
MAX_BYTES = 256 * 1024 * 1024


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def git(root, *args, **kwargs):
    return subprocess.check_output(['git', *args], cwd=root, **kwargs)


def require_context(root, head):
    if not re.fullmatch('[0-9a-f]{40}', head) or git(root, 'rev-parse', 'HEAD').decode().strip() != head:
        raise ValueError('oracle artifact belongs to a different checkout')
    subprocess.run(['git', 'diff', '--exit-code', 'HEAD', '--', 'port/oracle'], cwd=root, check=True)


def raw_hashes(root, revision, paths):
    paths = list(paths)
    for name in paths:
        if not name or name.startswith('/') or '..' in name.split('/') or any(c in name for c in '\r\n\\'):
            raise ValueError('invalid source path')
    stream = io.BytesIO(git(root, 'cat-file', '--batch',
        input=''.join(revision + ':' + name + '\n' for name in paths).encode()))
    result = {}
    for name in paths:
        header = stream.readline().split()
        if len(header) != 3 or header[1] != b'blob':
            raise ValueError('missing Git blob: ' + name)
        data = stream.read(int(header[2]))
        if len(data) != int(header[2]) or stream.read(1) != b'\n':
            raise ValueError('truncated Git blob: ' + name)
        result[name] = hashlib.sha256(data).hexdigest()
    if stream.read():
        raise ValueError('extra Git blob replies')
    return result


def runtime_libraries(binary):
    env = os.environ.copy()
    env['LD_LIBRARY_PATH'] = ''
    output = subprocess.check_output(['ldd', str(binary)], env=env, text=True)
    if 'not found' in output:
        raise ValueError('oracle runtime library is missing')
    paths = re.findall(r'^\s*(?:\S+\s+=>\s+)?(/\S+)\s+\(0x[0-9a-f]+\)', output, re.M)
    if not paths:
        raise ValueError('oracle dynamic-library identity is unavailable')
    return {str(Path(path).resolve()): sha(Path(path)) for path in sorted(set(paths))}


def validate_payload(folder, root, head):
    manifest_path = folder / 'source-manifest.json'
    manifest = json.loads(manifest_path.read_text())
    provenance = json.loads((folder / 'oracle-build/oracle-provenance.json').read_text())
    if manifest['kicad_pin'] != KICAD_PIN or manifest['overlay_revision'] != head or manifest['overlay_dirty_at_export']:
        raise ValueError('reference manifest does not bind this clean commit')
    expected_paths = git(root, 'ls-tree', '-r', '--name-only', KICAD_PIN, '--', *SOURCE_PATHS).decode().splitlines()
    if set(expected_paths) != set(manifest['files']):
        raise ValueError('reference manifest does not contain the complete pinned export')
    if manifest['files'] != raw_hashes(root, KICAD_PIN, manifest['files']):
        raise ValueError('reference manifest is not raw-Git-equal')
    if sha(folder / 'reference.tar') != manifest['archive_sha256']:
        raise ValueError('reference archive hash mismatch')
    # Verify every archived byte as well as its manifest; reject duplicate paths,
    # links and traversal before any extraction of reference sources is possible.
    with tarfile.open(folder / 'reference.tar') as archive:
        files = {}
        for entry in archive:
            if entry.isdir():
                continue
            if not entry.isfile() or entry.name in files or entry.name not in manifest['files']:
                raise ValueError('unexpected reference archive entry')
            with archive.extractfile(entry) as stream:
                files[entry.name] = hashlib.file_digest(stream, 'sha256').hexdigest()
        if files != manifest['files']:
            raise ValueError('reference archive bytes differ')
    bindings = json.loads((folder / 'compiled-bindings.json').read_text())
    if bindings != manifest['files']:
        raise ValueError('compiled source binding differs')
    if (provenance['kicad_pin'] != KICAD_PIN or provenance['overlay_revision'] != head
            or provenance['overlay_dirty_at_export']
            or provenance['source_manifest_sha256'] != sha(manifest_path)):
        raise ValueError('compiled provenance does not bind this manifest')
    overlay_paths = git(root, 'ls-tree', '-r', '--name-only', head, 'port/oracle').decode().splitlines()
    overlay = {path.removeprefix('port/oracle/'): digest for path, digest in raw_hashes(root, head, overlay_paths).items()}
    if overlay != provenance['overlay_files_sha256']:
        raise ValueError('compiled overlay differs from this commit')
    if (provenance['floating_point'] != {'contract': 'off', 'fast_math': False}
            or provenance['system_libc_version'] != 'glibc 2.39' or provenance['wx_version'] != '3.2.4'
            or not provenance['compilers'] or any('13.3.0' not in v for v in provenance['compilers'].values())
            or set(provenance['compiler_targets'].values()) != {'x86_64-linux-gnu'}):
        raise ValueError('incompatible oracle build profile')
    binary = folder / 'oracle-build/kicad-oracle'
    if sha(binary) != (folder / 'oracle-build/binary.sha256').read_text().split()[0]:
        raise ValueError('oracle binary hash mismatch')
    if (os.environ.get('GLIBC_TUNABLES') != TUNABLES or os.environ.get('LD_LIBRARY_PATH', '')
            or os.environ.get('LD_PRELOAD', '')):
        raise ValueError('incompatible oracle runtime environment')
    libraries = {}
    for name in EXECUTABLES:
        executable = folder / name
        if not executable.is_file():
            raise ValueError('oracle executable is missing: ' + name)
        embedded = json.loads(subprocess.check_output([str(executable), '--provenance'], text=True))
        if embedded != provenance:
            raise ValueError('embedded oracle provenance differs: ' + name)
        resolved = runtime_libraries(executable)
        if any(path in libraries and libraries[path] != digest for path, digest in resolved.items()):
            raise ValueError('oracle runtime library changed between executable checks')
        libraries.update(resolved)
    return libraries


def stage_build_payload(work, folder):
    for name in BUILD_PAYLOAD:
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(work / name, path)
    for name in EXECUTABLES:
        (folder / name).chmod(0o755)


def context(head, run_id, attempt):
    if not re.fullmatch('[0-9a-f]{40}', head) or not run_id.isdigit() or not attempt.isdigit():
        raise ValueError('invalid workflow artifact identity')
    return {'head': head, 'run_id': run_id, 'attempt': attempt, 'profile': PROFILE}


def pack(folder, destination, identity, libraries):
    metadata = {'schema': 1, **identity, 'libraries': libraries,
                'files': {name: sha(folder / name) for name in PAYLOAD}}
    encoded = (json.dumps(metadata, sort_keys=True, indent=2) + '\n').encode()
    with tarfile.open(destination, 'w') as archive:
        entry = tarfile.TarInfo('bundle.json')
        entry.size = len(encoded)
        archive.addfile(entry, io.BytesIO(encoded))
        for name in PAYLOAD:
            archive.add(folder / name, arcname=name, recursive=False)
    if destination.stat().st_size > MAX_BYTES:
        raise ValueError('oracle bundle exceeds transport size limit')
    return sha(destination)


def unpack(archive_path, expected_hash, destination, identity):
    if (not re.fullmatch('[0-9a-f]{64}', expected_hash)
            or archive_path.stat().st_size > MAX_BYTES or sha(archive_path) != expected_hash):
        raise ValueError('producer oracle artifact checksum mismatch')
    with tarfile.open(archive_path) as archive:
        entries = archive.getmembers()
        if (len(entries) != len(PAYLOAD) + 1 or {e.name for e in entries} != set(PAYLOAD) | {'bundle.json'}
                or any(not e.isfile() or e.size < 0 or e.size > MAX_BYTES for e in entries)
                or sum(e.size for e in entries) > MAX_BYTES):
            raise ValueError('unexpected oracle bundle entries')
        metadata = json.loads(archive.extractfile('bundle.json').read())
        if metadata.get('schema') != 1 or any(metadata.get(k) != v for k, v in identity.items()):
            raise ValueError('oracle bundle belongs to another commit/run/profile')
        if set(metadata['files']) != set(PAYLOAD):
            raise ValueError('oracle bundle manifest is incomplete')
        # Nothing is installed until the complete, fixed-member archive is checked.
        contents = {}
        for name in PAYLOAD:
            data = archive.extractfile(name).read()
            if hashlib.sha256(data).hexdigest() != metadata['files'][name]:
                raise ValueError('oracle bundle payload hash mismatch')
            contents[name] = data
    destination.mkdir(parents=True, exist_ok=False)
    for name, data in contents.items():
        path = destination / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    for name in EXECUTABLES:
        (destination / name).chmod(0o755)
    return metadata


def install(archive, checksum, work, stage, identity, root=ROOT):
    folder = work / 'shared-payload'
    metadata = unpack(archive, checksum, folder, identity)
    libraries = validate_payload(folder, root, identity['head'])
    expected = metadata['libraries']
    differences = {path: {'producer': expected.get(path), 'consumer': libraries.get(path)}
                   for path in sorted(set(expected) | set(libraries))
                   if expected.get(path) != libraries.get(path)}
    verification = {**metadata, 'runtime_verified': not differences,
                    'consumer_libraries': libraries, 'library_differences': differences}
    # Save refusal evidence at the path already uploaded by every unit. This
    # does not publish a usable oracle and the false verdict must stay explicit.
    (work / 'shared-oracle-verification.json').write_text(json.dumps(verification, indent=2) + '\n')
    if libraries != metadata['libraries']:
        raise ValueError('consumer runtime library bytes differ from producer: '
                         + json.dumps(differences, sort_keys=True))
    # Publish paths only after every transport/source/runtime check passed.
    shutil.copytree(folder / 'oracle-build', work / 'oracle-build')
    stage.mkdir(parents=True, exist_ok=False)
    for name in ('source-manifest.json', 'reference.tar'):
        shutil.copyfile(folder / name, stage / name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('create', 'install'))
    parser.add_argument('--head', required=True)
    parser.add_argument('--run-id', required=True)
    parser.add_argument('--attempt', required=True)
    parser.add_argument('--archive', type=Path, required=True)
    parser.add_argument('--work', type=Path, required=True)
    parser.add_argument('--stage', type=Path, required=True)
    parser.add_argument('--checksum')
    parser.add_argument('--github-output', type=Path)
    args = parser.parse_args()
    identity = context(args.head, args.run_id, args.attempt)
    require_context(ROOT, args.head)
    if args.action == 'create':
        folder = args.work / 'shared-payload'
        folder.mkdir()
        stage_build_payload(args.work, folder)
        for name in ('source-manifest.json', 'reference.tar'):
            shutil.copyfile(args.stage / name, folder / name)
        shutil.copyfile(args.work / 'oracle-build/Testing/Temporary/LastTest.log', folder / 'ctest.log')
        manifest = json.loads((folder / 'source-manifest.json').read_text())
        compiled = {name: sha(args.work / 'oracle-src/reference' / name) for name in manifest['files']}
        (folder / 'compiled-bindings.json').write_text(json.dumps(compiled, sort_keys=True) + '\n')
        libraries = validate_payload(folder, ROOT, args.head)
        checksum = pack(folder, args.archive, identity, libraries)
        if args.github_output:
            with args.github_output.open('a') as stream:
                stream.write('checksum=' + checksum + '\n')
                stream.write('attempt=' + args.attempt + '\n')
                stream.write('artifact=shared-oracle-' + args.run_id + '-' + args.attempt + '\n')
        print('Created same-run audited oracle artifact:', checksum)
    else:
        if not args.checksum:
            parser.error('install requires --checksum from the producer job')
        install(args.archive, args.checksum, args.work, args.stage, identity)
        print('Verified same-commit oracle, raw inputs, embedded provenance and runtime library bytes')


if __name__ == '__main__':
    main()
