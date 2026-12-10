#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Conserve IDs, integer domains, nonfinite payloads and lifetime schedules."""
import unittest
import generate_camera_header_cases as g

class Cases(unittest.TestCase):
    def test_stable_programs_and_identities(self):
        a,b=g.corpora();self.assertEqual((a,b),g.corpora())
        self.assertEqual((len(a),len(b)),(833,4))
        ids=[v['case'] for v in a+b];self.assertEqual(len(ids),len(set(ids)))
    def test_enum_and_reference_boundaries(self):
        a,_=g.corpora();ops=[o for v in a for o in v['input'].get('ops',[])]
        for name in ['projection','mode']:
            self.assertTrue({-2147483648,2147483647,-1,0,1,2,3}<={o['value'] for o in ops if o['op']==name})
        self.assertEqual({o['field'] for o in ops if o['op']=='seed'},{'right','up','dir','pos','camera_init','camera_pos','lookat','lookat_t1'})
        self.assertTrue(any(o.get('xyz') and '7f812345'in o['xyz'] for o in ops))
    def test_lifetime_and_uninitialized_focal_partition(self):
        a,b=g.corpora();rows=[v['input'] for v in a if v['input']['action']=='lifetime']
        self.assertTrue(any(v['count']==32 for v in rows))
        self.assertTrue(any(len(v['order'])!=len(set(v['order'])) for v in rows))
        self.assertTrue(all(v['input']['ops'][-1]['op']=='focal' for v in b))
if __name__=='__main__':unittest.main()
