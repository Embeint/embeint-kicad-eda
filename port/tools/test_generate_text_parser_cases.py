# SPDX-License-Identifier: GPL-3.0-or-later
"""Target correction appends regressions without replacing diagnostic inputs."""
import hashlib
import unittest
import generate_text_parser_cases as g

class Conservation(unittest.TestCase):
    def test_original_program_bytes_and_order_are_unchanged(self):
        data=g.generated();rows=data.splitlines(keepends=True)
        self.assertGreater(len(rows),1724)
        self.assertEqual(hashlib.sha256(b''.join(rows[:1724])).hexdigest(),
                         '001b0dc461584ebcbee13f2b317743d164d52ba7f0ad87f03109f9da930f0c31')
        self.assertEqual(g.CASE.read_bytes(),data)

if __name__=='__main__':unittest.main()
