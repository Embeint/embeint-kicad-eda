#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
import json,unittest
import generate_sexpr_parser_cases as g
class Cases(unittest.TestCase):
 def test_deterministic_unique_and_current(self):
  output=g.outputs();self.assertEqual(output,g.outputs());seen=set()
  for path,rows in output.items():
   for row in rows:self.assertNotIn(row['case'],seen);seen.add(row['case'])
   self.assertEqual(path.read_bytes(),''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows).encode())
 def test_retains_undefined_and_tiny_boundaries(self):
  outputs=g.outputs();controls=outputs[g.ROOT/'port/controls/sexpr-parser.jsonl'];self.assertEqual(len(controls),10)
  self.assertIn('byte-046',{r['case'] for r in controls});self.assertIn('tiny-cutoff-0-False',{r['case'] for r in controls})
  public=outputs[g.ROOT/f'port/cases/{g.UNIT}.jsonl'];self.assertEqual(len(public),2887)
  self.assertEqual(next(r for r in public if r['case']=='byte-255')['input']['steps'][0]['bytes'],'ff20')
  self.assertEqual(len(next(r for r in public if r['case']=='capacity-10')['input']['steps'][0]['bytes']),131072)
if __name__=='__main__':unittest.main()
