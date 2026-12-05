# SPDX-License-Identifier: GPL-3.0-or-later
"""Transport refusal tests. Synthetic bytes are never numerical oracle evidence."""
import hashlib
import io
import json
import os
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest import mock

import shared_oracle as s


class TransportTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.payload = self.root / 'producer'
        for name in s.PAYLOAD:
            path = self.payload / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(('synthetic transport ' + name).encode())
        self.identity = s.context('a' * 40, '1234', '2')
        self.archive = self.root / 'oracle.tar'
        self.checksum = s.pack(self.payload, self.archive, self.identity, {'lib': 'abc'})

    def unpack(self, **changes):
        return s.unpack(self.archive, self.checksum, self.root / 'received', {**self.identity, **changes})

    def rewrite(self, change):
        with tarfile.open(self.archive) as archive:
            entries = [(e, archive.extractfile(e).read()) for e in archive]
        entries = change(entries)
        with tarfile.open(self.archive, 'w') as archive:
            for entry, data in entries:
                entry.size = len(data)
                archive.addfile(entry, io.BytesIO(data))
        self.checksum = s.sha(self.archive)

    def test_roundtrip_preserves_all_bytes(self):
        self.unpack()
        for name in s.PAYLOAD:
            self.assertEqual((self.root / 'received' / name).read_bytes(), (self.payload / name).read_bytes())

    def test_stages_and_installs_all_consumer_executables(self):
        required = {'oracle-build/kicad-oracle', 'oracle-build/oracle-properties-bootstrap',
                    'oracle-build/oracle-properties-probe'}
        self.assertEqual(set(s.EXECUTABLES), required)
        self.assertTrue(required <= set(s.BUILD_PAYLOAD))
        staged = self.root / 'staged'
        s.stage_build_payload(self.payload, staged)
        for name in s.BUILD_PAYLOAD:
            self.assertEqual((staged / name).read_bytes(), (self.payload / name).read_bytes())
        work, stage = self.root / 'consumer', self.root / 'reference-stage'
        with mock.patch.object(s, 'validate_payload', return_value={'lib': 'abc'}):
            s.install(self.archive, self.checksum, work, stage, self.identity)
        for name in required:
            self.assertEqual((work / name).read_bytes(), (self.payload / name).read_bytes())
            if os.name != 'nt':
                self.assertTrue((work / name).stat().st_mode & 0o111)

    def test_refuses_each_missing_or_altered_helper_before_installation(self):
        original = self.archive.read_bytes()
        for name in s.EXECUTABLES[1:]:
            for mutation in ('missing', 'altered'):
                self.archive.write_bytes(original)
                if mutation == 'missing':
                    self.rewrite(lambda entries: [(e, data) for e, data in entries if e.name != name])
                else:
                    self.rewrite(lambda entries: [(e, b'altered helper' if e.name == name else data)
                                                   for e, data in entries])
                work, stage = self.root / 'refused-consumer', self.root / 'refused-stage'
                with self.subTest(name=name, mutation=mutation), self.assertRaises(ValueError):
                    s.install(self.archive, self.checksum, work, stage, self.identity)
                self.assertFalse((work / 'oracle-build').exists())
                self.assertFalse(stage.exists())

    def test_refuses_wrong_commit_run_attempt_and_profile(self):
        for key, value in [('head', 'b' * 40), ('run_id', '2345'), ('attempt', '3'), ('profile', 'other')]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.unpack(**{key: value})
        self.assertFalse((self.root / 'received').exists())

    def test_refuses_checksum_change(self):
        with self.archive.open('ab') as stream:
            stream.write(b'altered')
        with self.assertRaises(ValueError):
            self.unpack()

    def test_refuses_payload_change_even_with_new_transport_checksum(self):
        self.rewrite(lambda entries: [(e, b'changed' if e.name == s.PAYLOAD[0] else data) for e, data in entries])
        with self.assertRaisesRegex(ValueError, 'payload hash'):
            self.unpack()

    def test_refuses_missing_duplicate_link_and_traversal_entries(self):
        original = self.archive.read_bytes()
        for kind in ('missing', 'duplicate', 'link', 'traversal'):
            self.archive.write_bytes(original)
            def change(entries):
                if kind == 'missing':
                    return entries[:-1]
                if kind == 'duplicate':
                    return entries + [entries[-1]]
                if kind == 'link':
                    entries[-1][0].type = tarfile.SYMTYPE
                    entries[-1][0].linkname = '/outside'
                else:
                    entries[-1][0].name = '../outside'
                return entries
            self.rewrite(change)
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                self.unpack()
        self.assertFalse((self.root / 'received').exists())

    def test_refuses_oversize_before_extraction(self):
        with mock.patch.object(s, 'MAX_BYTES', 1), self.assertRaises(ValueError):
            self.unpack()

    def test_failed_source_or_runtime_check_never_publishes_oracle(self):
        for failure in ('source', 'library'):
            work, stage = self.root / failure, self.root / (failure + '-stage')
            with mock.patch.object(s, 'validate_payload', side_effect=ValueError('source') if failure == 'source' else None,
                                   return_value={'lib': 'different'}), self.assertRaises(ValueError):
                s.install(self.archive, self.checksum, work, stage, self.identity)
            self.assertFalse((work / 'oracle-build').exists())
            self.assertFalse(stage.exists())
            if failure == 'library':
                evidence = json.loads((work / 'shared-oracle-verification.json').read_text())
                self.assertFalse(evidence['runtime_verified'])
                self.assertEqual(evidence['library_differences'],
                                 {'lib': {'producer': 'abc', 'consumer': 'different'}})

    def test_runtime_difference_report_includes_missing_and_extra_libraries(self):
        work, stage = self.root / 'consumer', self.root / 'stage'
        with mock.patch.object(s, 'validate_payload', return_value={'extra-lib': 'def'}):
            with self.assertRaisesRegex(ValueError, 'extra-lib'):
                s.install(self.archive, self.checksum, work, stage, self.identity)
        report = json.loads((work / 'shared-oracle-verification.json').read_text())
        self.assertEqual(report['library_differences'], {
            'lib': {'producer': 'abc', 'consumer': None},
            'extra-lib': {'producer': None, 'consumer': 'def'}})
        self.assertFalse(report['runtime_verified'])
        self.assertFalse((work / 'oracle-build').exists())


class ProvenanceTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / 'oracle-build').mkdir()
        self.head = 'a' * 40
        self.raw = {'source.cpp': hashlib.sha256(b'raw source\n').hexdigest()}
        with tarfile.open(self.root / 'reference.tar', 'w') as archive:
            entry = tarfile.TarInfo('source.cpp')
            entry.size = 11
            archive.addfile(entry, io.BytesIO(b'raw source\n'))
        self.manifest = {'kicad_pin': s.KICAD_PIN, 'overlay_revision': self.head, 'overlay_dirty_at_export': False,
                         'files': self.raw, 'archive_sha256': s.sha(self.root / 'reference.tar')}
        self.write('source-manifest.json', self.manifest)
        self.write('compiled-bindings.json', self.raw)
        self.provenance = {**self.manifest, 'source_manifest_sha256': s.sha(self.root / 'source-manifest.json'),
                           'overlay_files_sha256': {'main.cpp': 'overlay'},
                           'floating_point': {'contract': 'off', 'fast_math': False},
                           'system_libc_version': 'glibc 2.39', 'wx_version': '3.2.4',
                           'compilers': {'gcc': 'gcc 13.3.0'}, 'compiler_targets': {'gcc': 'x86_64-linux-gnu'}}
        self.write('oracle-build/oracle-provenance.json', self.provenance)
        for name in s.EXECUTABLES:
            (self.root / name).write_bytes(('synthetic executable ' + name).encode())
        (self.root / 'oracle-build/binary.sha256').write_text(s.sha(self.root / 'oracle-build/kicad-oracle'))
        for patch in (mock.patch.dict(os.environ, {'GLIBC_TUNABLES': s.TUNABLES, 'LD_LIBRARY_PATH': '', 'LD_PRELOAD': ''}),
                      mock.patch.object(s, 'git', side_effect=lambda root, *args: b'source.cpp\n' if s.KICAD_PIN in args else b'port/oracle/main.cpp\n'),
                      mock.patch.object(s, 'raw_hashes', side_effect=lambda root, rev, paths: self.raw if rev == s.KICAD_PIN else {'port/oracle/main.cpp': 'overlay'}),
                      mock.patch.object(s.subprocess, 'check_output', side_effect=lambda *a, **k: json.dumps(self.provenance)),
                      mock.patch.object(s, 'runtime_libraries', return_value={'lib': 'sha'})):
            patch.start()
            self.addCleanup(patch.stop)

    def write(self, name, value):
        (self.root / name).write_text(json.dumps(value))

    def validate(self):
        return s.validate_payload(self.root, self.root, self.head)

    def test_valid_profile(self):
        self.assertEqual(self.validate(), {'lib': 'sha'})

    def test_checks_every_executable_provenance_and_runtime(self):
        with mock.patch.object(s, 'runtime_libraries', side_effect=[
                {'main-lib': 'main'}, {'foundation-lib': 'foundation'},
                {'main-lib': 'main', 'probe-lib': 'probe'}]) as libraries:
            self.assertEqual(self.validate(), {'main-lib': 'main',
                                               'foundation-lib': 'foundation', 'probe-lib': 'probe'})
        self.assertEqual([call.args[0].name for call in libraries.call_args_list],
                         [Path(name).name for name in s.EXECUTABLES])

    def test_refuses_each_helper_with_wrong_embedded_provenance(self):
        for name in s.EXECUTABLES[1:]:
            def embedded(args, **kwargs):
                return '{}' if Path(args[0]) == self.root / name else json.dumps(self.provenance)
            with self.subTest(name=name), mock.patch.object(s.subprocess, 'check_output', side_effect=embedded):
                with self.assertRaisesRegex(ValueError, 'embedded'):
                    self.validate()

    def test_refuses_library_change_between_executable_checks(self):
        with mock.patch.object(s, 'runtime_libraries', side_effect=[{'lib': 'before'}, {'lib': 'after'}]):
            with self.assertRaisesRegex(ValueError, 'changed between'):
                self.validate()

    def test_refuses_manifest_dirty_incomplete_wrong_pin_and_wrong_head(self):
        original = dict(self.manifest)
        for key, value in [('overlay_dirty_at_export', True), ('kicad_pin', 'wrong'), ('overlay_revision', 'b'*40), ('files', {})]:
            self.write('source-manifest.json', {**original, key: value})
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_refuses_changed_raw_bytes_and_compiled_bindings(self):
        self.write('compiled-bindings.json', {'source.cpp': 'CRLF projection'})
        with self.assertRaisesRegex(ValueError, 'compiled source'):
            self.validate()
        self.write('compiled-bindings.json', self.raw)
        with mock.patch.object(s, 'raw_hashes', return_value={'source.cpp': 'other'}), self.assertRaisesRegex(ValueError, 'raw-Git'):
            self.validate()

    def test_refuses_overlay_and_numerical_profile_changes(self):
        original = dict(self.provenance)
        for key, value in [('overlay_files_sha256', {}), ('floating_point', {'fast_math': True}),
                           ('system_libc_version', 'glibc 2.43'), ('wx_version', '3.2.9'),
                           ('compilers', {'gcc': 'gcc 15.2.0'}), ('compiler_targets', {'gcc': 'other'})]:
            self.write('oracle-build/oracle-provenance.json', {**original, key: value})
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.validate()

    def test_refuses_embedded_provenance_and_binary_changes(self):
        with mock.patch.object(s.subprocess, 'check_output', return_value='{}'), self.assertRaisesRegex(ValueError, 'embedded'):
            self.validate()
        (self.root / 'oracle-build/kicad-oracle').write_bytes(b'other binary')
        with self.assertRaisesRegex(ValueError, 'binary hash'):
            self.validate()

    def test_refuses_runtime_environment_changes(self):
        for key, value in [('LD_LIBRARY_PATH', '/custom'), ('LD_PRELOAD', 'override.so'), ('GLIBC_TUNABLES', '')]:
            with mock.patch.dict(os.environ, {key: value}), self.subTest(key=key), self.assertRaisesRegex(ValueError, 'environment'):
                self.validate()


if __name__ == '__main__':
    unittest.main()
