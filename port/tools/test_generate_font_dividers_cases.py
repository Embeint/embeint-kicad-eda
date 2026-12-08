#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Guard exhaustive data ownership and case conservation, independent of the Rust implementation."""
import importlib.util
import json
import unittest
from generate_font_dividers_cases import ROOT,outputs


class Corpus(unittest.TestCase):
    def test_unique_owned_complete_glyphs(self):
        rows=[json.loads(line) for path,data in outputs().items() if '/cases/' in path.as_posix() for line in data.splitlines()]
        ids=[(r['unit'],r['case']) for r in rows];self.assertEqual(len(ids),len(set(ids)))
        indices=[]
        for r in rows:
            v=r['input']
            if v['op']=='font':indices.extend(range(v['start'],v['start']+v['count']))
        manifest=json.loads((ROOT/'rust/kicad-include-pure-p005/newstroke-manifest.json').read_text(encoding='utf-8'))
        self.assertEqual(indices,list(range(manifest['glyphs'])))
        for unit,own in manifest['ownership'].items():
            actual=[i for r in rows if r['unit']==unit and r['input']['op']=='font' for i in range(r['input']['start'],r['input']['start']+r['input']['count'])]
            self.assertEqual(actual,list(range(own['first'],own['last']+1)))

    def test_generated_bytes(self):
        for path,data in outputs().items():self.assertEqual(path.read_bytes(),data,str(path))

    def test_font_generator_checks_all_tokens(self):
        path=ROOT/'rust/kicad-include-pure-p005/generate_newstroke.py'
        spec=importlib.util.spec_from_file_location('font',path);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
        raw,notice,rows=m.glyphs();self.assertEqual(len(rows),65487)
        for name in ['SIL OPEN FONT LICENSE','Reserved Font','Adobe','Lingdong Huang','vladimir uryvaev']:self.assertIn(name,notice)
        for path,data in m.outputs().items():self.assertEqual(path.read_bytes(),data.encode('utf-8'))


if __name__=='__main__':unittest.main()
