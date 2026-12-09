#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
import collections
import unittest
import generate_idf_common_cases as g
import generate_idf_common_support as support

class Corpus(unittest.TestCase):
 def test_deterministic_identity_conservation(self):
  public,controls=g.programs();self.assertEqual((public,controls),g.programs())
  self.assertEqual((len(public),len(controls)),(3515,17))
  ids=[r['case'] for r in public+controls];self.assertEqual(len(ids),len(set(ids)))
  self.assertEqual({r['unit'] for r in public+controls},{g.UNIT})
  moved=[r['case'] for r in controls if r['case'].startswith('token-')]
  self.assertEqual(moved,['token-0094','token-0095'])
 def test_owned_operation_selection(self):
  public,_=g.programs();operations=collections.Counter(s['op'] for r in public for s in r['input']['steps'])
  self.assertEqual(set(operations),{'note_new','note_set','drill_new','error','point','angle','segment','segment_eval','outline_extract','outline_eval','outline_clear','outline_push','token','compare','owner','layer','labels','note_read','note_write','drill_read','drill_get','drill_write','write_layer','fetch'})
  self.assertGreater(operations['note_read'],90);self.assertGreater(operations['drill_read'],260)
 def test_guard_generation_is_limited_to_reached_operations(self):
  files=support.outputs();common=files['port/oracle/reference/idf_checked_common.inc'];helpers=files['port/oracle/reference/idf_checked_helpers.inc']
  self.assertEqual(common.count('::idf_guard::integer('),1)
  self.assertEqual(helpers.count('::idf_guard::space('),4)
  self.assertEqual(helpers.count('::idf_guard::upper('),1)
  self.assertIn('("common",683)',files['rust/kicad-io-idf/src/source_sites.rs'])

if __name__=='__main__':unittest.main()
