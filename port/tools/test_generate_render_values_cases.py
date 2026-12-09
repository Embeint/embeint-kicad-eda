#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
import unittest
import generate_render_values_cases as g
class Cases(unittest.TestCase):
 def test_determinism_and_identity(self):
  a,b=g.corpora();self.assertEqual((a,b),g.corpora());self.assertEqual((len(a),len(b)),(2248,13));self.assertEqual(len({r['case']for r in a+b}),len(a)+len(b))
 def test_alpha_and_scope_lifetimes(self):
  a,_=g.corpora();self.assertTrue(any(r['input'].get('kind')=='bytes3'and r['input']['alpha']is None for r in a));self.assertTrue(any(r['input']['action']=='orphan'and r['input']['ops']==[g.op('open',slot=0),g.op('open',slot=1),g.op('close',slot=0),g.op('close',slot=1)]for r in a))
 def test_alias_and_renormalization_boundaries(self):
  a,_=g.corpora();programs=[r['input']['ops']for r in a if r['input']['action']=='math'];self.assertTrue(any(len(p)==200 and p[0]['op']=='add_quats'for p in programs));self.assertTrue(any(p[0].get('op')=='copy'and p[0]['a']==0 and p[0]['d']==1 for p in programs))
 def test_undefined_partition_is_precise(self):
  _,b=g.corpora();self.assertEqual(sum(r['input']['action']=='color'for r in b),12);self.assertEqual(b[-1]['input']['ops'],[g.op('matrix',a=0)])
if __name__=='__main__':unittest.main()
