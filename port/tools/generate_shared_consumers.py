#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Keep one producer while staying below GitHub's 50 reusable-workflow references.

The first 40 consumers retain reusable calls; later consumers expand the same
single-job specification in place. Standalone/manual and batch specs stay intact.
Only the guaranteed-absent standalone native-build fallback is removed.
"""
import argparse
import copy
import json
import re
from pathlib import Path
import yaml

ROOT=Path(__file__).resolve().parents[2]
WORKFLOW='.github/workflows/rust-shared-oracle-live.yml'
CATALOG='port/tools/shared_oracle_jobs.json'
BEGIN='  # BEGIN GENERATED CONSUMERS: port/tools/generate_shared_consumers.py\n'
END='  # END GENERATED CONSUMERS\n'
REFERENCE_BUDGET=40
FIELDS={'oracle_artifact':'artifact','oracle_attempt':'attempt','oracle_checksum':'checksum'}

class Dumper(yaml.SafeDumper):
 def increase_indent(self,flow=False,indentless=False):return super().increase_indent(flow,False)
def represent_string(dumper,value):
 return dumper.represent_scalar('tag:yaml.org,2002:str',value,style='|' if '\n'in value else None)
Dumper.add_representer(str,represent_string)

def substitute(value):
 if isinstance(value,str):
  for name,output in FIELDS.items():value=re.sub(r'\binputs\.'+name+r'\b','needs.oracle.outputs.'+output,value)
  if re.search(r'\binputs\.[a-zA-Z_]+(?=\s*(?:\}\}|[=!]))',value):raise ValueError('unexpected reusable input')
  return value
 if isinstance(value,list):return [substitute(v) for v in value]
 if isinstance(value,dict):return {k:substitute(v) for k,v in value.items()}
 return value

def inline(root,name,entry):
 source=yaml.safe_load((root/entry['workflow']).read_text())
 if set(source)-{'name','on',True,'permissions','env','jobs'}:raise ValueError('unsupported inherited workflow property')
 if len(source['jobs'])!=1:raise ValueError('inline consumer must contain exactly one job')
 source_name,job=next(iter(source['jobs'].items()));job=copy.deepcopy(job)
 if 'needs'in job or 'uses'in job or 'if'in job:raise ValueError('unsupported inline consumer graph/admission')
 env=source.get('env',{})|job.get('env',{})
 if env:job['env']=env
 steps=[];fallback=0
 for step in job['steps']:
  condition=step.get('if','')
  if condition=="inputs.oracle_artifact == ''":
   if 'run'not in step or 'port/oracle/build.sh'not in step['run']:raise ValueError('unexpected standalone fallback')
   fallback+=1;continue
  steps.append(step)
 if fallback!=1:raise ValueError('one standalone build fallback required')
 job['steps']=steps
 job=substitute(job)
 return {'name':name+' / '+source_name,'needs':['plan','oracle'],
         'if':f"fromJSON(needs.plan.outputs.selected)['{name}']",**job}

def render(root):
 path=root/WORKFLOW;text=path.read_text();catalog=json.loads((root/CATALOG).read_text())
 if len(catalog)>254:raise ValueError('shared entrypoint exceeds GitHub job budget')
 if BEGIN in text:
  if not text.endswith(END):raise ValueError('unexpected content after generated consumers')
  prefix=text.split(BEGIN)[0]
  if set(yaml.safe_load(prefix)['jobs'])!={'plan','oracle'}:raise ValueError('unexpected producer jobs')
 else:
  jobs=yaml.safe_load(text)['jobs'];assert set(jobs)=={'plan','oracle'}|set(catalog)
  start=min(text.index('  '+name+':\n') for name in catalog)
  prefix=text[:start]
 blocks=[]
 for index,(name,entry) in enumerate(catalog.items()):
  expanded=inline(root,name,entry)
  if index<REFERENCE_BUDGET:
   blocks.append(f"  {name}:\n    needs: [plan, oracle]\n    if: fromJSON(needs.plan.outputs.selected)['{name}']\n    uses: ./{entry['workflow']}\n    with:\n"+''.join('      '+key+': ${{ needs.oracle.outputs.'+output+' }}\n' for key,output in FIELDS.items()))
  else:
   block=yaml.dump({name:expanded},Dumper=Dumper,sort_keys=False,width=1000,allow_unicode=True)
   blocks.append('  # Source: '+entry['workflow']+'\n'+''.join('  '+line+'\n' for line in block.splitlines()))
 return prefix+BEGIN+''.join(blocks)+END

def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args();expected=render(ROOT)
 if a.check:
  if (ROOT/WORKFLOW).read_text()!=expected:raise SystemExit('shared consumers drift: run generate_shared_consumers.py')
 else:(ROOT/WORKFLOW).write_text(expected,encoding='utf-8',newline='\n')
 print('shared consumer generation verified; at most 40 reusable workflow references')
if __name__=='__main__':main()
