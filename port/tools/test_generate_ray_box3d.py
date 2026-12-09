#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
import unittest
import generate_ray_box3d as source
import generate_ray_box3d_cases as cases

class Corpus(unittest.TestCase):
 def test_complete_branch_and_identity_conservation(self):
  _,labels,groups=source.branches();public,controls=cases.programs()
  self.assertEqual((len(labels),sum(len(g[0]) for g in groups.values())),(26,174))
  self.assertEqual((len(public),len(controls)),(19779,26));self.assertEqual((public,controls),cases.programs())
  ids=[v['case'] for v in public+controls];self.assertEqual(len(ids),len(set(ids)))
  self.assertEqual({v['input']['ray']['classification'] for v in public if v['case'].startswith('class-')},set(range(26)))
  self.assertEqual(sum(v['case'].startswith('guard-witness-') for v in public),174)
  self.assertEqual([v['case'].removeprefix('null-write-') for v in controls],labels)
  self.assertEqual(len(cases.ALIAS_FIELDS),27)
  self.assertEqual({v['input']['ops'][0]['out']['field'] for v in public if v['case'].startswith('alias-')},set(cases.ALIAS_FIELDS))
 def test_matching_body_guards_are_shared_but_output_order_is_explicit(self):
  _,labels,groups=source.branches()
  for label in labels:
   checks,distances=groups[label]
   self.assertGreater(len(checks),0);self.assertEqual(len(distances),3-label.count('O'))
  self.assertEqual(groups['PPP'][1],[('min','x'),('min','y'),('min','z')])
  self.assertEqual(groups['MOM'][1],[('max','x'),('max','z')])
 def test_actual_zero_and_nonfinite_bits_are_retained_as_inputs(self):
  public,_=cases.programs();bit_inputs={v['case'].rsplit('-',1)[-1] for v in public if v['case'].startswith('bits-')}
  self.assertEqual(bit_inputs,{cases.hx(v) for v in cases.WORDS})
  for v in public:
   ray=v['input']['ray'];self.assertEqual(set(ray),{'origin','direction','inverse','classification','ray_id','negative','slopes','offsets'})
if __name__=='__main__':unittest.main()
