# SPDX-License-Identifier: GPL-3.0-or-later
"""Tests for check_live_triggers.py: path semantics and drift detection on real workflows."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_live_triggers as triggers

ROOT = triggers.ROOT
WORKFLOW = ROOT / triggers.WORKFLOWS / "rust-trigo-live.yml"
# Shared oracle build and harness inputs of every job that runs build.sh.
SHARED_ORACLE = ["port/oracle/CMakeLists.txt", "port/oracle/registry.cpp", "port/oracle/pin.py",
                 "port/oracle/audit.py", "port/oracle/build.sh", "port/oracle/main.cpp",
                 "port/oracle/protocol.cpp", "port/oracle/protocol.h", "port/oracle/registry.h"]
SHARED_RUST = ["rust/Cargo.toml", "rust/Cargo.lock", ".gitattributes", "port/.gitattributes"]


def without(text, path):
    """The workflow text with one filter entry removed (asserting it was there)."""
    line = f"      - {path}\n"
    assert text.count(line) == 1, (path, text.count(line))
    return text.replace(line, "")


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

    def errors(self, text, workflow=WORKFLOW):
        return triggers.analyse(ROOT, workflow, self.files, self.packages, self.units, text)[0]

    def test_current_workflow_follows_the_rule(self):
        self.assertEqual(self.errors(self.text), [])

    def test_oracle_glob_is_refused(self):
        text = self.text.replace("      - port/oracle/build.sh\n",
                                 "      - port/oracle/build.sh\n      - port/oracle/**\n")
        self.assertNotEqual(text, self.text)
        self.assertTrue(any("glob over the oracle overlay" in error for error in self.errors(text)))

    def test_missing_crate_and_adapter_are_reported(self):
        text = without(self.text, "rust/kicad-trigo-shim/**")
        text = without(text, "port/oracle/shims/trigo_source_p001.cpp")
        errors = self.errors(text)
        self.assertIn("missing derived path: rust/kicad-trigo-shim/**", errors)
        self.assertIn("missing derived path: port/oracle/shims/trigo_source_p001.cpp", errors)

    def test_transitive_crate_is_required(self):
        # kicad-math reaches kicad-rtree through its normal dependencies; the job tests kicad-math.
        text = without(self.text, "rust/kicad-rtree/**")
        self.assertIn("missing derived path: rust/kicad-rtree/**", self.errors(text))

    def test_stale_extra_is_reported(self):
        text = self.text.replace("      - port/units/", "      - port/oracle/shims/gone.cpp\n      - port/units/", 1)
        self.assertIn("extra path matches no tracked file: port/oracle/shims/gone.cpp", self.errors(text))

    def test_apt_without_retries_is_reported(self):
        text = self.text.replace("apt-get -o Acquire::Retries=5 update", "apt-get update")
        self.assertIn("apt-get update without Acquire::Retries", self.errors(text))

    def test_shared_inputs_are_derived_for_every_job(self):
        oracle_jobs = 0
        for workflow in triggers.live_workflows(ROOT):
            text = workflow.read_text(encoding="utf-8")
            builds_oracle = "port/oracle/build.sh" in triggers.job_text(text)
            oracle_jobs += builds_oracle
            derived = triggers.analyse(ROOT, workflow, self.files, self.packages, self.units, text)[1]
            for path in SHARED_RUST + (SHARED_ORACLE if builds_oracle else []):
                with self.subTest(workflow=workflow.name, path=path):
                    self.assertIn(path, derived)
        self.assertGreater(oracle_jobs, 40)

    def test_removed_shared_input_is_reported(self):
        # Header hash binds the adapter object's SHA-256, so CMake flags are its input.
        workflow = ROOT / triggers.WORKFLOWS / "rust-header-hash-live.yml"
        text = workflow.read_text(encoding="utf-8")
        for path in SHARED_RUST + SHARED_ORACLE:
            with self.subTest(path=path):
                self.assertIn(f"missing derived path: {path}", self.errors(without(text, path), workflow))

    def test_native_harness_job_does_not_take_the_shared_oracle_build(self):
        # The R-tree job builds its own harness from the files its prepare.py copies.
        workflow = ROOT / triggers.WORKFLOWS / "rust-rtree-live.yml"
        derived = triggers.analyse(ROOT, workflow, self.files, self.packages, self.units)[1]
        self.assertIn("port/oracle/protocol.cpp", derived)
        self.assertNotIn("port/oracle/CMakeLists.txt", derived)
        self.assertNotIn("port/oracle/registry.cpp", derived)


if __name__ == "__main__":
    unittest.main()
