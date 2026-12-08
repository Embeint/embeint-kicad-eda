#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Independent fixture conservation, scalar and compression boundary coverage."""
import json
import unittest
from generate_u3d_cases import outputs
class Corpus(unittest.TestCase):
    def test_exact_generated_bytes_and_identity(self):
        identities=set()
        for path,rows in outputs().items():
            self.assertEqual(path.read_bytes(),''.join(json.dumps(v,separators=(',',':'),allow_nan=False)+'\n' for v in rows).encode())
            for row in rows:
                key=(row['unit'],row['case']);self.assertNotIn(key,identities);identities.add(key)
    def test_boundary_families_and_refusal_partition(self):
        generated=outputs();public=next(rows for path,rows in generated.items() if '/cases/' in path.as_posix())
        ids={r['case'] for r in public}
        for n in [65535,65536,65537,131072]:self.assertIn('string-length-'+str(n),ids)
        self.assertIn('histogram-elephant-rescale',ids)
        self.assertIn('writer-source-constructor',ids)
        for n in [36828,36832,36836,36840]:self.assertIn('growth-'+str(n),ids)
        self.assertTrue(all('zero-static' not in r['case'] for r in public))
        controls=next(rows for path,rows in generated.items() if '/controls/' in path.as_posix())
        self.assertEqual({r['case'] for r in controls},{'zero-static','short-block','nan-key','oversize-block','histogram-budget','mesh-output-budget'})
if __name__=='__main__':unittest.main()
