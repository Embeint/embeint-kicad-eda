#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exact fixture bytes, identities and router boundary-family conservation."""
import json
import unittest
from generate_router_primitives_cases import outputs,PURE,TIMER
class Corpus(unittest.TestCase):
    def test_exact_bytes_and_unique_identities(self):
        seen=set()
        for path,rows in outputs().items():
            self.assertEqual(path.read_bytes(),''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in rows).encode())
            for row in rows:
                key=(row['unit'],row['case']);self.assertNotIn(key,seen);seen.add(key)
    def test_boundaries_and_control_partition(self):
        generated=outputs();public=[r for p,rows in generated.items() if '/cases/' in p.as_posix() for r in rows];ids={r['case'] for r in public}
        for bits in [32,64]:self.assertIn('upper-overflow-short-circuited-'+str(bits),ids)
        self.assertIn('mouse-real-construction',ids)
        for type in ['i32','i64','u32','u64','f32','f64']:self.assertIn('range-default-'+type,ids)
        self.assertTrue(any(r['unit']==PURE and r['input']['kind']=='timer' for r in public))
        self.assertTrue(any(r['unit']==TIMER and r['input']['kind']=='timer' for r in public))
        controls=next(rows for p,rows in generated.items() if '/controls/' in p.as_posix());self.assertEqual(len(controls),6)
        self.assertTrue(all(r['case'] not in ids for r in controls))
if __name__=='__main__':unittest.main()
