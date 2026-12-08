#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import unittest
import generate_string_utilities_cases as g
class Cases(unittest.TestCase):
    def test_deterministic_unique_and_current(self):
        rows=g.outputs();self.assertEqual(rows,g.outputs());ids=set()
        for path,entries in rows.items():
            for r in entries:
                identity=(r['unit'],r['case']);self.assertNotIn(identity,ids);ids.add(identity)
            self.assertEqual(path.read_bytes(),''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in entries).encode())
    def test_partition_retains_original_programs_and_actual_defined_work(self):
        rows=g.outputs();public=rows[g.ROOT/f'port/cases/{g.UNIT}.jsonl'];controls=rows[g.ROOT/'port/controls/string-utilities.jsonl'];blocked=rows[g.ROOT/'port/controls/string-utilities-blocked.jsonl']
        self.assertEqual(len(controls),6);self.assertEqual({r['case'] for r in blocked},{'clock-host','project-construction'})
        compare=next(r for r in controls if r['case']=='compare-edge-7-False')
        self.assertEqual(compare['input']['steps'][0]['second'],g.text('a999999999999'))
        self.assertIn('default-arguments',{r['case'] for r in public})
        self.assertEqual(len(public)+len(controls),8493)
    def test_unicode_and_embedded_nul_inputs_are_not_encoding_accidents(self):
        rows=g.outputs()[g.ROOT/f'port/cases/{g.UNIT}.jsonl']
        micro=next(r for r in rows if r['case']=='modifier-010-00');self.assertEqual(micro['input']['steps'][0]['text'],[181,70])
        nul=next(r for r in rows if r['case']=='html-remove_html-025');self.assertEqual(nul['input']['steps'][0]['text'],[97,0,104,116,116,112,58,47,47,98])
if __name__=='__main__':unittest.main()
