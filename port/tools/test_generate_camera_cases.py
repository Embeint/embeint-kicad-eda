#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Corpus conservation, raw exponent coverage and defined/assertion partition."""
import copy
import json
import unittest
import generate_camera_cases as generator
class Cases(unittest.TestCase):
 def test_identity_and_determinism(self):
  a,b=generator.corpora();c,d=generator.corpora();self.assertEqual((a,b),(c,d));ids=[r['case'] for r in a+b];self.assertEqual(len(ids),len(set(ids)));self.assertEqual(len(a),3831);self.assertEqual(len(b),5)
 def test_raw_primitive_exponents(self):
  a,_=generator.corpora();words={r['input']['x'] for r in a if r['input']['action']=='math'}
  self.assertEqual(len(words),1536)
  for sign in [0,0x80000000]:
   for exp in range(256):
    for fraction in [0,1,0x7fffff]:self.assertIn(f'{sign|(exp<<23)|fraction:08x}',words)
 def test_assertion_partition(self):
  _,rows=generator.corpora()
  self.assertTrue(all(r['input']['ops'][-1]['op']=='interpolate' for r in rows))
  self.assertEqual({r['input']['ops'][-1]['x'] for r in rows},{'ff7fffff','ff800000','7fc12345','ffc54321','7f812345'})
 def test_camera_alias_and_partial_state_controls_survive(self):
  rows,_=generator.corpora();ops=[o for r in rows for o in r['input'].get('ops',[])]
  self.assertTrue(any(o['op']=='ray' and o['origin']=='pos' for o in ops))
  self.assertTrue(any(o['op']=='ray_float' and o['origin']==o['direction'] for o in ops))
  self.assertTrue(any(o['op']=='window' and o['xy']==[-2147483648,-2147483648] for o in ops))
  self.assertTrue(any(o['op']=='view_command' and o['value']==3 for o in ops))
if __name__=='__main__':unittest.main()
