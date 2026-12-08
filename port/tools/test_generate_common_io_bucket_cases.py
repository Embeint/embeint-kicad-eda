# SPDX-License-Identifier: GPL-3.0-or-later
"""Keep published-review identities stable when appending correction probes."""
import hashlib
import json
import unittest
import generate_common_io_bucket_cases as generator

# Original frozen implementation checkpoint 3482c1138b, before numeric additions.
PREFIXES = {'common.application.thin.replacement.p001': (9602, '654b187fb2accda4e682e5233485f0a47c63a9d101448fc9b287fb132135e2c8'), 'common.io.easyeda.application.thin.replacement.p001': (1239, 'a2780b4ea312d387d6fd49f5bdf0f9938e3008cd246b76a01165f13dc472a813'), 'common.io.easyeda.application.pure.p001': (165, '3414120afc9450bb5eda5753504686803bbf437f81602299c25b075652026b78'), 'common.io.pads.application.thin.replacement.p001': (121, '78b9d7b2eba52ecb8f69dcebe75453111e977b944b369444ea938b67fc596883'), 'common.io.application.thin.replacement.p001': (339, 'c0e23d48c1808d987c5fb069c2615816b84dcefb50074fe45b028f6918e452cd'), 'include.git.application.pure.p001': (147, '207dc3b22289352b188ffc88ae41bb0778633d6c880f00ffd8e0d33b77ba2fa7')}

class CorpusIdentityTest(unittest.TestCase):
    def test_original_case_identities_remain_a_complete_ordered_prefix(self):
        cases=generator.cases()
        for unit,(count,digest) in PREFIXES.items():
            with self.subTest(unit=unit):
                ids=[r['case'] for r in cases[unit]]
                self.assertEqual(len(ids),len(set(ids)))
                self.assertEqual(hashlib.sha256('\n'.join(ids[:count]).encode()).hexdigest(),digest)
                self.assertEqual(len(ids)-count,26 if unit==generator.EASY else 0)

    def test_public_and_refusal_partitions_preserve_every_request(self):
        cases,refusals=generator.cases(with_refusals=True)
        self.assertEqual(len(refusals),76)
        for unit,rows in cases.items():
            public=[r for r in rows if (unit,r['case']) not in refusals]
            controls=[r for r in rows if (unit,r['case']) in refusals]
            actual=[json.loads(line) for line in (generator.ROOT/'port/cases'/f'{unit}.jsonl').read_text(encoding='utf8').splitlines()]
            self.assertEqual(actual,public)
            if controls:
                actual=[json.loads(line)['request'] for line in (generator.ROOT/'port/controls'/f'{unit}.jsonl').read_text(encoding='utf8').splitlines()]
                self.assertEqual(actual,controls)
            self.assertEqual(len(public)+len(controls),len(rows))

    def test_intended_unicode_samples_are_code_units_not_encoded_bytes(self):
        cases=generator.cases()[generator.COMMON]
        names=[s['value'] for r in cases if r['input']['op']=='axis' for s in r['input']['steps'] if s['do']=='name']
        self.assertIn([0xe9],names)
        requirements=[r['input']['requirement_id'] for r in cases if r['input']['op']=='policy']
        self.assertIn([0xc9],requirements)
        self.assertIn([0xe9],requirements)

if __name__=='__main__':unittest.main()
