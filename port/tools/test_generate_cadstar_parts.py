#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
import unittest
import generate_cadstar_parts_cases as cases
import generate_cadstar_parts_grammar as grammar
import generate_cadstar_parts_codec as codec

class Corpus(unittest.TestCase):
 def test_deterministic_identity_and_complete_rule_selection(self):
  public,controls=cases.programs();self.assertEqual((public,controls),cases.programs())
  self.assertEqual((len(public),len(controls)),(2116,3))
  ids=[r['case'] for r in public+controls];self.assertEqual(len(ids),len(set(ids)))
  _,_,action_count,named=grammar.tables()
  self.assertEqual(set(named),set(cases.samples()));self.assertEqual(action_count,60)
  self.assertEqual({op['op'] for r in public for op in r['input']['ops']},{'reset','rules','rule','parse','header','long','pin','symbol','file'})
 def test_rule_inheritance_is_not_a_base_action_call(self):
  text,_,_,_=grammar.tables()
  self.assertNotIn('Op::Alias',text)
  for name in ['CURRENT_FORMAT_NUMBER','EQUIVALENT_PIN','HIERARCHY_NODE_ENTRY','STR_SEGMENT_EXCLUDING','PART_ENTRY']:self.assertIn('action: "'+name+'"',text)
 def test_codec_observes_the_complete_state(self):
  self.assertEqual(len(codec.SCHEMA),8)
  self.assertEqual(len(next(fields for name,_,fields in codec.SCHEMA if name=='State')),15)
  for text in codec.outputs().values():self.assertIn('equivalent_pins',text);self.assertIn('hidden_pins',text)
if __name__=='__main__':unittest.main()
