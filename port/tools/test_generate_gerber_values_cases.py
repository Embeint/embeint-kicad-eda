#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
import unittest
import generate_gerber_values_cases as g
class Cases(unittest.TestCase):
    def test_identities_and_determinism(self):
        rows,bad=g.corpora();self.assertEqual((rows,bad),g.corpora())
        self.assertEqual((len(rows),len(bad)),(13273,12))
        ids=[r['case'] for r in rows+bad];self.assertEqual(len(ids),len(set(ids)))
    def test_every_binary64_exponent_and_cpp_enum_value(self):
        rows,_=g.corpora();values={r['input']['value'] for r in rows if r['input']['action']=='eval_value'}
        self.assertEqual(len(values),12288)
        self.assertEqual({r['input']['type'] for r in rows if r['input']['action']=='eval_type'},set(range(16)))
        self.assertEqual({r['input']['id'] for r in rows if r['input']['action']=='primitive'},set(range(-32,32))|{None})
    def test_default_arguments_unsigned_indices_and_reset(self):
        rows,_=g.corpora();inputs=[r['input'] for r in rows]
        self.assertTrue(any(v['action']=='param' and -2147483648 in v['indices'] for v in inputs))
        self.assertEqual(len([v for v in inputs if v['action']=='primitive' and v['id'] is None]),2)
        self.assertEqual(len([v for v in inputs if v['action']=='defaults']),500)
if __name__=='__main__':unittest.main()
