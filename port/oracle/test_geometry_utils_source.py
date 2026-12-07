#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Compiled source dispatch and generated-fragment drift checks for geometry utils."""
import argparse
import json
from pathlib import Path
import subprocess
from geometry_utils_outcode import extract as outcode
from geometry_utils_collision_guard import extract as collision_guard

UNIT = 'libs.kimath.src.geometry.geometry_utils.application.ui.p001'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('oracle',type=Path)
    p.add_argument('--source',type=Path,required=True)
    p.add_argument('--build',type=Path,required=True)
    a=p.parse_args()
    source=a.source/'libs/kimath/src/geometry'
    for fragment,filename,extract in [('geometry-utils-outcode.inc','geometry_utils.cpp',outcode),('geometry-utils-collision-guard.inc','shape_collisions.cpp',collision_guard)]:
        raw=(source/filename).read_bytes()
        assert (a.build/fragment).read_bytes()==extract(raw)
        # Removing a defining anchor/call must fail extraction; no accidental
        # uninstrumented source interval can silently pass as the new guard.
        bad=raw.replace(b'inline int clipOutCode(',b'inline int missing(',1) if filename=='geometry_utils.cpp' else raw.replace(b'a_segs[i].Collide( b_segs[j], aClearance )',b'false',1)
        try: extract(bad)
        except ValueError: pass
        else: raise AssertionError('missing guard mutation escaped')
    box=dict(origin=[0,0],size=[10,10])
    cases=[
        (dict(op='arc_count',radius=1,error=10,angle='4076800000000000'),dict(value=8)),
        (dict(op='delta_radius',radius=-1000,count=8),dict(value=82)),
        (dict(op='outcode',box=box,point=[-1,11]),dict(value=5)),
        (dict(op='clip',box=box,values=[-5,100,15,5],refs=[0,0,2,3]),dict(rejected=False,coordinates=[0,0,10,3],values=[0,100,10,3],box=box)),
        (dict(op='hit_shape',hitter=dict(points=[],closed=True),shape=dict(kind='compound',children=[]),contained=True),dict(value=True)),
        (dict(op='hit_shape',hitter=dict(points=[[0,0]],closed=True),shape=dict(kind='compound',children=[None]),contained=True),dict(value=False)),
    ]
    requests=[dict(unit=UNIT,case=f'source-{i}',input=data) for i,(data,_) in enumerate(cases)]
    run=subprocess.run([str(a.oracle.resolve())],input=''.join(json.dumps(r)+'\n' for r in requests),capture_output=True,text=True,check=True,timeout=30)
    replies=[json.loads(l) for l in run.stdout.splitlines()]
    assert len(replies)==len(cases),(len(replies),len(cases))
    for r,request,(_,result) in zip(replies,requests,cases):
        assert r==dict(unit=UNIT,case=request['case'],result=result),(request,r,result)
    # Flattening must refuse only reached null dereferences, with one clean
    # response and a successful immediate continuation in the same real process.
    requests=[];expected=[]
    for i,children in enumerate(([None], [dict(kind='null'),None],
                                  [dict(kind='compound',children=[None])])):
        case=f'flatten-null-{i}'
        requests.append(dict(unit=UNIT,case=case,input=dict(op='hit_shape',hitter=dict(points=[],closed=False),shape=dict(kind='compound',children=[dict(kind='compound',children=children)]),contained=False)))
        expected.append(dict(unit=UNIT,case=case,error=dict(kind='invalid_input',message='undefined geometry utils operation')))
        requests.append(dict(unit=UNIT,case=case+'-followup',input=cases[0][0]))
        expected.append(dict(unit=UNIT,case=case+'-followup',result=cases[0][1]))
    for i,children in enumerate(([None], [dict(kind='compound',children=[])],
                                  [dict(kind='compound',children=[dict(kind='null')])])):
        case=f'construction-defined-{i}'
        requests.append(dict(unit=UNIT,case=case,input=dict(op='hit_shape',hitter=dict(points=[],closed=False),shape=dict(kind='compound',children=children),contained=False)))
        expected.append(dict(unit=UNIT,case=case,result=dict(value=False)))
    run=subprocess.run([str(a.oracle.resolve())],input=''.join(json.dumps(r)+'\n' for r in requests),capture_output=True,text=True,check=True,timeout=30)
    replies=[json.loads(l) for l in run.stdout.splitlines()]
    assert replies==expected,(replies,expected)
    print(f'{UNIT}: six source probes, three flattening refusals/continuations, three defined constructions and two source-drift mutations pass')


if __name__=='__main__':
    main()
