# SPDX-License-Identifier: GPL-3.0-or-later
"""Tests for check_live_triggers.py: path semantics and drift detection on real workflows."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_live_triggers as triggers

ROOT = triggers.ROOT
WORKFLOW = ROOT / triggers.WORKFLOWS / "rust-trigo-live.yml"


class GlobTest(unittest.TestCase):
    def test_github_path_semantics(self):
        self.assertTrue(triggers.matches("port/oracle/**", "port/oracle/shims/a.cpp"))
        self.assertTrue(triggers.matches("port/oracle/**", "port/oracle/CMakeLists.txt"))
        self.assertFalse(triggers.matches("port/oracle/*", "port/oracle/shims/a.cpp"))
        self.assertTrue(triggers.matches("port/goldens/evidence/u.p001*", "port/goldens/evidence/u.p001-x.json"))
        self.assertFalse(triggers.matches("port/cases/u.p001.jsonl", "port/cases/u.p001.jsonlx"))
        self.assertTrue(triggers.matches("rust/**/x.rs", "rust/x.rs"))


class DriftTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files, cls.packages, cls.units = triggers.context(ROOT)
        cls.text = WORKFLOW.read_text(encoding="utf-8")

    def errors(self, text):
        return triggers.analyse(ROOT, WORKFLOW, self.files, self.packages, self.units, text)[0]

    def test_current_workflow_follows_the_rule(self):
        self.assertEqual(self.errors(self.text), [])

    def test_whole_oracle_path_is_refused(self):
        text = self.text.replace("      - port/oracle/build.sh\n",
                                 "      - port/oracle/build.sh\n      - port/oracle/**\n")
        self.assertNotEqual(text, self.text)
        self.assertTrue(any("shared registration" in error for error in self.errors(text)))

    def test_missing_crate_and_adapter_are_reported(self):
        text = self.text.replace("      - rust/kicad-trigo-shim/**\n", "")
        text = text.replace("      - port/oracle/shims/trigo_source_p001.cpp\n", "")
        errors = self.errors(text)
        self.assertIn("missing derived path: rust/kicad-trigo-shim/**", errors)
        self.assertIn("missing derived path: port/oracle/shims/trigo_source_p001.cpp", errors)

    def test_transitive_crate_is_required(self):
        # kicad-math's own dev-dependencies reach kicad-rtree; the job tests kicad-math.
        text = self.text.replace("      - rust/kicad-rtree/**\n", "")
        self.assertIn("missing derived path: rust/kicad-rtree/**", self.errors(text))

    def test_stale_extra_is_reported(self):
        text = self.text.replace("      - port/units/", "      - port/oracle/shims/gone.cpp\n      - port/units/", 1)
        self.assertIn("extra path matches no tracked file: port/oracle/shims/gone.cpp", self.errors(text))

    def test_apt_without_retries_is_reported(self):
        text = self.text.replace("apt-get -o Acquire::Retries=5 update", "apt-get update")
        self.assertIn("apt-get update without Acquire::Retries", self.errors(text))


if __name__ == "__main__":
    unittest.main()
