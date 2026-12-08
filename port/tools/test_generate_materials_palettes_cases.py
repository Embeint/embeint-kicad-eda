#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Keep public reference successes distinct from undefined inputs and unavailable constructors."""
import unittest
import generate_materials_palettes_cases as generator
class Cases(unittest.TestCase):
    def test_stable_identity_and_fixture_partition(self):
        first=generator.outputs();second=generator.outputs();self.assertEqual(first,second)
        seen=set()
        for path,rows in first.items():
            for row in rows:
                identity=(row['unit'],row['case']);self.assertNotIn(identity,seen);seen.add(identity)
                if '/cases/' in path.as_posix():self.assertNotIn(row['input']['kind'],['transline','panel'])
                if path.name=='materials-palettes-constructors.jsonl':self.assertIn(row['input']['kind'],['transline','panel'])
    def test_every_defined_enum_value_and_exact_channels(self):
        rows=[r for records in generator.outputs().values() for r in records]
        self.assertEqual({r['input']['type'] for r in rows if r['input']['kind']=='palette'},set(range(8)))
        names={tuple(r['input']['name']) for r in rows if r['input']['kind']=='normalized'}
        self.assertIn(tuple(generator.text('Green\0suffix')),names)
        self.assertIn(tuple(generator.text('Purple')),names)
if __name__=='__main__':unittest.main()
