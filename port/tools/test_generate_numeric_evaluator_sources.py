#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""The primary generated source stays byte exact; only the independent preflight is projected."""
import difflib
import unittest
from unittest import mock
import generate_numeric_evaluator_sources as g
class Sources(unittest.TestCase):
    def test_exact_canonical_bytes_and_guard_projection(self):
        data=g.outputs();base=g.ROOT/'port/oracle/reference/libeval'
        self.assertEqual(data[base/'grammar.c'],g.raw(g.SOURCE+'grammar.c'))
        self.assertEqual(data[base/'grammar.h'],g.raw(g.SOURCE+'grammar.h'))
        original=data[base/'grammar.c'].decode();guard=data[base/'checked_grammar.c'].decode()
        changes=[s for s in difflib.ndiff(original.splitlines(),guard.splitlines()) if s.startswith(('+ ','- '))]
        self.assertCountEqual(changes,['- typedef union {','+ typedef struct {','+   YYMINORTYPE yylhsminor{};','-         YYMINORTYPE yylhsminor;','+ '])
        self.assertIn(b'\r\n',data[base/'grammar.c'])
    def test_changed_canonical_input_is_rejected_before_projection(self):
        actual=g.raw
        def changed(path):return actual(path)+(b'\n' if path==g.SOURCE+'grammar.c' else b'')
        with mock.patch.object(g,'raw',changed):self.assertRaises(AssertionError,g.outputs)
    def test_all_generated_artifacts_are_current(self):
        for path,data in g.outputs().items():
            self.assertEqual(path.read_bytes(),data,path)
if __name__=='__main__':unittest.main()
