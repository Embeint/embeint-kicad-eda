#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Case identity, Unicode inputs and undefined-domain partition controls."""
import unittest
import generate_numeric_evaluator_cases as g
class Cases(unittest.TestCase):
    def test_deterministic_unique_and_complete(self):
        rows=g.outputs();self.assertEqual(rows,g.outputs());seen=set()
        for entries in rows.values():
            for r in entries:
                identity=(r['unit'],r['case']);self.assertNotIn(identity,seen);seen.add(identity)
        for u in [g.SOURCE,g.HEADER,g.PARSER,g.CONSTANTS]:self.assertTrue(rows[g.ROOT/f'port/cases/{u}.jsonl'])
    def test_degree_and_refusals_are_intended_unicode(self):
        rows=g.outputs();source=rows[g.ROOT/f'port/cases/{g.SOURCE}.jsonl']
        degree=next(r for r in source if r['case']=='expression-1-050')
        self.assertEqual(degree['input']['steps'][0]['text'],[57,48,176])
        controls=rows[g.ROOT/'port/controls/numeric-evaluator.jsonl']
        micro=next(r for r in controls if r['case']=='reached-undefined-05')
        self.assertEqual(micro['input']['steps'][0]['text'],[49,181,109])
    def test_relocated_cases_remain_and_earlier_matches_stay_public(self):
        rows=g.outputs();controls=rows[g.ROOT/'port/controls/numeric-evaluator.jsonl']
        self.assertIn('expression-2-055',{r['case'] for r in controls})
        self.assertEqual(sum(r['case'].startswith('raw-parser-') for r in controls),8)
        source=rows[g.ROOT/f'port/cases/{g.SOURCE}.jsonl']
        self.assertEqual(sum(r['case'].startswith('unread-indeterminate-') for r in source),5)
    def test_allocator_and_nullable_targets_remain_in_full_stream(self):
        rows=g.outputs();parser=rows[g.ROOT/f'port/cases/{g.PARSER}.jsonl']
        self.assertEqual(sum(r['input']['kind']=='allocation' for r in parser),4)
        self.assertEqual(sum(r['case'].startswith('null-target-') for r in parser),6)
if __name__=='__main__':unittest.main()
