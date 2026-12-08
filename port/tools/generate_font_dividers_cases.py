#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exhaustive font reads plus deterministic solver branches and separate refusal controls."""
import argparse
import importlib.util
import json
import math
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = "common.application.pure.p034"


def bits(value):
    return struct.pack(">d", value).hex()


def solve(ratio=1.0, z=2000.0, mode=0, target=0, resistors=(100., 1000., 10000.)):
    return dict(op="solve", ratio=bits(ratio), impedance=bits(z), mode=mode, target=target,
                resistors=[bits(v) for v in resistors])


def outputs():
    spec = importlib.util.spec_from_file_location("newstroke", ROOT / "rust/kicad-include-pure-p005/generate_newstroke.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    _, _, glyphs = module.glyphs()
    groups = {f"common.application.pure.p{n:03d}": [] for n in range(2, 35)}
    for index, (line, _) in enumerate(glyphs):
        groups[f"common.application.pure.p{2+(line-1)//2000:03d}"].append(index)
    cases = {u: [] for u in groups}
    def add(unit, name, value):
        cases[unit].append(dict(unit=unit, case=name, input=value))
    for unit, indices in groups.items():
        for start in range(indices[0], indices[-1]+1, 512):
            add(unit, f"glyphs-{start}", dict(op="font", start=start, count=min(512, indices[-1]+1-start)))
        add(unit, "empty-at-end", dict(op="font", start=len(glyphs), count=0))
    series = [[], [1000.], [1000., 1000.], [0., 100., 1000., 10000.],
              [-1000., -1., 0., 1., 100., 1000., 10000.], [10., 19., 20., 190., 200., 380., 1000.],
              [1000.] * 40, [float('-inf'), 1., 100., 1000., float('inf')],
              [1e-300, 1e-200, 1e-100, 1., 1e100, 1e200, 1e300],
              [10. * v for v in (10,12,15,18,22,27,33,39,47,56,68,82)],
              [100., 220., 330., 470., 680., 1000., 2200., 4700., 10000.]]
    ratios = [0., -1., math.nan, math.inf, 1e-6, math.nextafter(1e-6,0.), 1e6,
              math.nextafter(1e6, math.inf), 1., .1, 10., .3333333333333333]
    for i, values in enumerate(series):
        for j, ratio in enumerate(ratios):
            for mode in [0, 1, -1]:
                for target in [0, 1, 2]:
                    add(UNIT, f"domain-{i}-{j}-{mode}-{target}", solve(ratio, 2000., mode,target,values))
    for i, z in enumerate([-0., -1., math.inf, -math.inf, math.nan, 1e-300, 1e-100, 1., 2000., 1e100, 1e300]):
        for mode in [0,1]:
            add(UNIT,f"impedance-{i}-{mode}",solve(1.,z,mode,0,series[8]))
    rng = random.Random(0xF017D1)
    for i in range(1200):
        # Binary scaling preserves the intended input bits on every Python host.
        values = sorted(math.ldexp(float(rng.randrange(1, 2000)),rng.randrange(-8,9)) for _ in range(rng.randrange(1,65)))
        a,b = rng.choice(values),rng.choice(values)
        mode=rng.randrange(2)
        ratio=a/b
        z=a*b/(a+b) if mode else a+b
        add(UNIT,f"seeded-{i}",solve(ratio,z,mode,rng.randrange(2),values))
    for i in range(40):
        values=sorted([100.,200.,500.,1000.,2000.,5000.] * (1+i%10))
        add(UNIT,f"tie-order-{i}",solve([1.,2.,.5,3.][i%4],2000.,i%2,i%2,values))
    # Reach the pair-selection continuation deliberately: the earlier seeded
    # requests choose exact singles, so they cannot establish useful pair search.
    values=[100.,120.,150.,180.,220.,270.,330.,390.,470.,560.,680.,820.,1000.,2200.,4700.,10000.]
    for i in range(600):
        a,b=rng.choice(values[:12]),rng.choice(values[:12])
        paired=a*b/(a+b) if i%2 else a+b
        single=rng.choice(values[3:])
        top,bottom=(paired,single) if i%4<2 else (single,paired)
        mode=(i//4)%2
        z=top*bottom/(top+bottom) if mode else top+bottom
        add(UNIT,f"pair-search-{i}",solve(top/bottom,z,mode,(i//8)%2,values))
    for name,values in [('singleton-nan',[math.nan]),('nan-prefix',[math.nan,1000.]),
                        ('partitioned-unsorted',[1000.,999.,2000.]),
                        ('partitioned-unsorted-duplicates',[1000.,100.,1000.])]:
        add(UNIT,name,solve(resistors=values))
    controls = []
    def control(name, value):
        controls.append(dict(unit=UNIT,case=name,input=value))
    control("unsorted",solve(resistors=[1.,1000.,100.,10000.]))
    control("nan-reached",solve(resistors=[math.nan,1.,10000.]))
    control("unsorted-unreached",solve(ratio=0.,resistors=[10.,1.]))
    control("nan-unreached",solve(ratio=0.,resistors=[math.nan]))
    control("too-many",solve(resistors=[1000.]*129))
    control("bad-hex",{**solve(),"ratio":"nothex"})
    control("bad-array",{**solve(),"resistors":False})
    control("missing",{"op":"solve"})
    control("extra",{**solve(),"extra":0})
    control("unknown",{"op":"other"})
    for field in ["mode","target"]:
        for i,value in enumerate([1.0,True,None,2**31,-2**31-1,"0"]):
            control(f"bad-{field}-{i}",{**solve(),field:value})
    for field in ["start","count"]:
        for i,value in enumerate([-1,2**64-1,1.0,False,None]):
            control(f"bad-{field}-{i}",{**dict(op="font",start=0,count=1),field:value})
    control("past-end",dict(op="font",start=len(glyphs),count=1))
    control("too-many-glyphs",dict(op="font",start=0,count=513))
    control("start-past-end",dict(op="font",start=len(glyphs)+1,count=0))
    # A successful request follows every control, so a rejected request cannot
    # masquerade as a crashed/restarted process or hide loss of liveness.
    paired=[]
    for row in controls:
        paired.extend([row,dict(unit=UNIT,case=row['case']+'-followup',input=solve())])
    out={ROOT/f"port/cases/{unit}.jsonl":rows for unit,rows in cases.items()}
    out[ROOT/"port/controls/font-dividers.jsonl"]=paired
    return {p:''.join(json.dumps(row,separators=(',',':'),allow_nan=False)+'\n' for row in rows).encode() for p,rows in out.items()}


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,data in outputs().items():
        if a.check:
            if path.read_bytes()!=data:raise SystemExit(f'generated drift: {path}')
        else:
            path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)


if __name__=='__main__':main()
