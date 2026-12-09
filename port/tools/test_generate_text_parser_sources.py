# SPDX-License-Identifier: GPL-3.0-or-later
"""Reject unsupported prologues/reductions even with self-consistent metadata."""
import hashlib
import json
import unittest
from unittest.mock import patch
import generate_text_parser_sources as g

class Sources(unittest.TestCase):
    def test_exact_canonical_outputs(self):
        for path,data in g.outputs().items():
            self.assertEqual(path.read_bytes(),data,path)

    def test_changed_source_fails_even_with_rebound_manifest(self):
        original=g.raw
        for name in g.SUPPORTED:
            path='common/text_eval/'+name
            data=original('port/extractor/generated/sources/'+path)+b'\n/* unsupported source */\n'
            manifest=json.loads(original('port/extractor/generated/generated-sources.json'))
            digest=hashlib.sha256(data).hexdigest()
            for e in manifest['files']:
                if e['path']=='@build/'+path:e['bytes_sha256']=digest;e['sha256']=digest
            for e in manifest['build_files']:
                if e['path']==path:e['sha256']=digest
            def raw(p):
                if p.endswith('generated-sources.json'):return json.dumps(manifest).encode()
                if p.endswith('sources/'+path):return data
                return original(p)
            with self.subTest(name=name),patch.object(g,'raw',raw):
                self.assertRaises(ValueError,g.outputs)

if __name__=='__main__':unittest.main()
