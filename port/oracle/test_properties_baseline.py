#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Registry-baseline evidence for the include/properties adapters.

kicad-oracle keeps KiCad's genuine static initialisers, so the property registry it starts from
holds whatever the linked sources register (EDA_ITEM and, later, its subclasses). The adapters of
include.properties.application.ui.p002 and p001 must observe only request-local effects and the
classes a case names. oracle-properties-probe links the same adapter files with a probe class
registered at static initialisation (properties_baseline/properties_baseline_probe.cpp). Checks:

1. Invariance: every request gets byte-identical replies from kicad-oracle and the probe.
2. The probe's registrations are real: its lookups find the probe classes (and EDA_ITEM, with
   --expect-eda-item, when the shared oracle links the pinned common/eda_item.cpp).
3. Isolation: a registering request (mutate, isolated) before every request changes no reply.
4. Leak control: the same registration made in the oracle process itself (mutate, not isolated)
   does change the replies that name it (type_cast with base 0x5 reports base_registered: true),
   so the comparison would detect a request leaking a registration into the next.

Without --corpus, the requests are the adapters' control fixtures and the p002 registry requests
(instance, type_cast and subscription), which ctest can read from the overlay; the live workflow
passes the full corpora.
"""
import argparse
import json
from pathlib import Path
import subprocess

P002 = 'include.properties.application.ui.p002'
P001 = 'include.properties.application.ui.p001'
PROBE = 'harness.properties-baseline-probe'
FIXTURES = Path(__file__).resolve().parent / 'fixtures'
REGISTRY_OPS = ('instance', 'type_cast', 'subscription')


def hex16(value):
    return f'{value:016x}'


def registry_requests():
    """The p002 requests that reach PROPERTY_MANAGER, as the generator writes them."""
    out = [{'op': 'instance', 'calls': calls} for calls in range(1, 9)]
    for const in (True, False):
        for source in (None, 0, 1, 2, 3):
            for base, target in ((5, 5), (5, 6), (0, 2**64 - 1)):
                out.append({'op': 'type_cast', 'const': const, 'source': source,
                            'base': hex16(base), 'target': hex16(target)})
    out += [{'op': 'subscription', 'steps': []},
            {'op': 'subscription', 'steps': [{'make': 'value', 'type': hex16(5), 'handle': hex16(1)},
                                             {'make': 'move', 'from': 0}, {'reset': 0}, {'reset': 1}]},
            {'op': 'subscription', 'steps': [{'make': 'value', 'type': hex16(7), 'handle': hex16(9)},
                                             {'make': 'default'}, {'move_assign': [1, 0]}]}]
    return [{'unit': P002, 'case': f'registry-{n:03d}', 'input': inp} for n, inp in enumerate(out)]


def read_requests(path):
    rows = [json.loads(line) for line in Path(path).read_text(encoding='utf-8').splitlines()]
    return [row.get('request', row) for row in rows]


def run(binary, requests):
    text = ''.join(json.dumps(r) + '\n' for r in requests)
    result = subprocess.run([binary], input=text, text=True, capture_output=True, check=True,
                            timeout=600)
    replies = result.stdout.splitlines()
    assert len(replies) == len(requests), (binary, len(replies), len(requests), result.stderr[-2000:])
    return replies


def probe(case, inp):
    return {'unit': PROBE, 'case': case, 'input': inp}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--oracle', required=True)
    parser.add_argument('--probe', required=True)
    parser.add_argument('--corpus', action='append', default=[],
                        help='a corpus or control fixture to replay (default: the overlay fixtures)')
    parser.add_argument('--expect-eda-item', action='store_true',
                        help='require EDA_ITEM to be registered (the pinned eda_item.cpp is linked)')
    args = parser.parse_args()

    requests = []
    if args.corpus:
        for path in args.corpus:
            requests += read_requests(path)
    else:
        for name in ('properties-p002-controls.jsonl', 'properties-p001-controls.jsonl'):
            requests += read_requests(FIXTURES / name)
    requests += registry_requests()
    assert all(r['unit'] in (P002, P001) for r in requests)

    # 1. Invariance under the probe's static registrations.
    expected = run(args.oracle, requests)
    actual = run(args.probe, requests)
    differing = [(r['case'], e, a) for r, e, a in zip(requests, expected, actual) if e != a]
    assert not differing, differing[:5]

    # 2. The probe's static registrations happened (looked up in isolated children).
    lookups = [probe('lookup-item', {'op': 'lookup', 'class': '30PROPERTIES_BASELINE_PROBE_ITEM'}),
               probe('lookup-derived', {'op': 'lookup', 'class': '33PROPERTIES_BASELINE_PROBE_DERIVED'}),
               probe('lookup-eda-item', {'op': 'lookup', 'class': '8EDA_ITEM'}),
               probe('lookup-absent', {'op': 'lookup', 'class': '27PROPERTIES_BASELINE_ABSENT'})]
    found = [json.loads(line)['result'] for line in run(args.probe, lookups)]
    # REGISTER_TYPE names a class TYPE_NAME( x ), typeid( x ).name(): the type-info name.
    assert found[0] == {'registered': True, 'name': '30PROPERTIES_BASELINE_PROBE_ITEM',
                        'properties': ['Probe Value']}, found[0]
    assert found[1] == {'registered': True, 'name': '33PROPERTIES_BASELINE_PROBE_DERIVED',
                        'properties': ['Probe Value']}, found[1]
    eda_item = {'registered': True, 'name': '8EDA_ITEM', 'properties': ['Type']}
    absent = {'registered': False, 'name': None, 'properties': []}
    assert found[2] == (eda_item if args.expect_eda_item else absent), found[2]
    assert found[3] == absent, found[3]

    # 3. Isolation: an isolated registration before every request changes nothing.
    interleaved, positions = [], []
    for n, request in enumerate(requests):
        interleaved.append(probe(f'mutate-{n}', {'op': 'mutate', 'isolated': True}))
        positions.append(len(interleaved))
        interleaved.append(request)
    replies = run(args.probe, interleaved)
    isolated = [replies[i] for i in positions]
    assert all(json.loads(replies[i - 1])['result'] == {'mutated': True} for i in positions)
    differing = [(r['case'], e, a) for r, e, a in zip(requests, expected, isolated) if e != a]
    assert not differing, differing[:5]

    # 4. Leak control: the same registration made in the oracle process is seen by the next
    # requests that name it, so check 3 would have failed had isolation leaked.
    named = [r for r in registry_requests() if r['input']['op'] == 'type_cast'
             and r['input']['base'] == hex16(5)]
    leaked = run(args.probe, [probe('mutate-leak', {'op': 'mutate', 'isolated': False})] + named)
    assert json.loads(leaked[0])['result'] == {'mutated': True}
    clean = run(args.probe, named)
    for request, before, after in zip(named, clean, leaked[1:]):
        assert json.loads(before)['result']['base_registered'] is False, (request, before)
        assert json.loads(after)['result']['base_registered'] is True, (request, after)

    print(f'{len(requests)} requests: identical replies from kicad-oracle and the probe, with and '
          f'without isolated registrations; {len(named)} leak-control requests detected the leak')


if __name__ == '__main__':
    main()
