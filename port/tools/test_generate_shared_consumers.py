# SPDX-License-Identifier: GPL-3.0-or-later
"""Conserve source job semantics across the bounded reusable/inline boundary."""
import copy
import json
from pathlib import Path
import unittest
import yaml
import generate_shared_consumers as g

ROOT=g.ROOT
def normalize(value):
 text=json.dumps(value)
 for key,field in [('oracle_artifact','artifact'),('oracle_attempt','attempt'),('oracle_checksum','checksum')]:
  text=text.replace('inputs.'+key,'needs.oracle.outputs.'+field)
 return json.loads(text)
def verify(jobs,catalog):
 assert set(jobs)=={'plan','oracle'}|set(catalog),'member conservation'
 references=[]
 for name,entry in catalog.items():
  job=jobs[name]
  assert job['needs']==['plan','oracle']
  assert job['if']==f"fromJSON(needs.plan.outputs.selected)['{name}']"
  if 'uses'in job:
   references.append(job['uses']);assert job['uses']=='./'+entry['workflow']
   assert job['with']=={f'oracle_{key}':f'${{{{ needs.oracle.outputs.{field} }}}}' for key,field in [('artifact','artifact'),('attempt','attempt'),('checksum','checksum')]}
  else:
   source=yaml.safe_load((ROOT/entry['workflow']).read_text());source_id,expected=next(iter(source['jobs'].items()));expected=copy.deepcopy(expected)
   expected['env']=source.get('env',{})|expected.get('env',{})
   if not expected['env']:del expected['env']
   fallback=[step for step in expected['steps'] if step.get('if')=="inputs.oracle_artifact == ''"]
   assert len(fallback)==1 and 'port/oracle/build.sh' in fallback[0]['run']
   expected['steps']=[step for step in expected['steps'] if step not in fallback]
   expected=normalize(expected)
   expected.update(name=name+' / '+source_id,needs=['plan','oracle'],**{'if':f"fromJSON(needs.plan.outputs.selected)['{name}']"})
   assert job==expected,('complete source job',name)
 assert len(references)<=40 and len(set(references))==len(references)
 assert len(jobs)<=256

class Consumers(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.catalog=json.loads((ROOT/g.CATALOG).read_text());cls.jobs=yaml.safe_load(g.render(ROOT))['jobs']
 def test_complete_specification_and_one_producer(self):
  verify(self.jobs,self.catalog)
  self.assertEqual(g.render(ROOT),(ROOT/g.WORKFLOW).read_text())
  self.assertEqual(g.render(ROOT).count('bash port/oracle/build.sh'),1)
 def test_every_source_spec_remains_a_live_input(self):
  import check_live_triggers as t
  text=(ROOT/g.WORKFLOW).read_text()
  paths,errors=t.derive(ROOT,g.WORKFLOW,text,*t.context(ROOT))
  self.assertFalse(errors)
  for entry in self.catalog.values():self.assertTrue(any(t.matches(p,entry['workflow']) for p in paths),entry['workflow'])
 def test_mutations_cannot_remove_qualification_or_rebind_evidence(self):
  key=next(k for k in self.catalog if 'steps'in self.jobs[k])
  for name in ['step','environment','admission','transport']:
   jobs=copy.deepcopy(self.jobs)
   if name=='step':jobs[key]['steps'].pop()
   elif name=='environment':jobs[key]['env']['GLIBC_TUNABLES']=''
   elif name=='admission':jobs[key]['if']='true'
   else:
    step=next(s for s in jobs[key]['steps'] if s.get('name')=='Verify and install shared oracle');step['env']['SHARED_CHECKSUM']='stale'
   with self.subTest(name=name),self.assertRaises(AssertionError):verify(jobs,self.catalog)
 def test_missing_member_and_fallback_are_detected(self):
  jobs=copy.deepcopy(self.jobs);jobs.pop(next(iter(self.catalog)))
  with self.assertRaises(AssertionError):verify(jobs,self.catalog)
  key=next(k for k in self.catalog if 'steps'in self.jobs[k]);jobs=copy.deepcopy(self.jobs)
  jobs[key]['steps'].append({'run':'bash port/oracle/build.sh'})
  with self.assertRaises(AssertionError):verify(jobs,self.catalog)

if __name__=='__main__':unittest.main()
