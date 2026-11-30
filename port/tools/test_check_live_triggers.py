# SPDX-License-Identifier: GPL-3.0-or-later
"""Tests for check_live_triggers.py: path semantics and drift detection on real workflows."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_live_triggers as triggers

ROOT = triggers.ROOT
WORKFLOW = ROOT / triggers.WORKFLOWS / "rust-trigo-live.yml"

# Inputs a job compiles or runs that cargo metadata and the job text alone do not show
# (review of PR #129): each must be derived, so dropping it from the filter fails.
SOURCE_LEVEL_INPUTS = {
    # #[path] module of the vector and util-box shims the job names and tests.
    "rust-arc-construction-live.yml": ["rust/kicad-math-util-shim/src/kimath_log.rs"],
    # cargo test -p kicad-ellipse-shim: its #[path] module and embedded corpus.
    "rust-core-app-include-live.yml": [
        "rust/kicad-math-util-shim/src/kimath_log.rs",
        "port/cases/libs.kimath.src.geometry.ellipse.application.ui.p001.jsonl"],
    # clippy --all-targets -p kicad-hash builds examples/wasm_parity.rs, which includes both.
    "rust-bezier-curves-live.yml": [
        "rust/kicad-hash-shim/src/operations.rs",
        "port/cases/libs.kimath.include.application.pure.p001.jsonl"],
    "rust-transform-live.yml": [
        "rust/kicad-hash-shim/src/operations.rs",
        "port/cases/libs.kimath.include.application.pure.p001.jsonl"],
    # The include shim's tests/corpus.rs embeds its corpus.
    "rust-kiplatform-unix-ui-live.yml": [
        "port/cases/libs.kiplatform.include.kiplatform.application.pure.p001.jsonl"],
    # The job runs bootstrap_west.py and west update; the bootstrap reads the next two,
    # west update reads west.yml.
    "rust-header-hash-live.yml": [
        "port/tools/bootstrap_west.py", "port/tools/requirements-west.txt",
        "port/pins.toml", "west.yml"],
}
# Shared oracle build and harness inputs of every job that runs build.sh.
SHARED_ORACLE = ["port/oracle/CMakeLists.txt", "port/oracle/registry.cpp", "port/oracle/pin.py",
                 "port/oracle/audit.py", "port/oracle/build.sh", "port/oracle/main.cpp",
                 "port/oracle/protocol.cpp", "port/oracle/protocol.h", "port/oracle/registry.h",
                 # Unconditional ctest harness self-tests build.sh runs (review of PR #132).
                 "port/oracle/test_guards.py", "port/oracle/test_iec60664_guards.py",
                 "port/oracle/test_protocol.py"]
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


class ScriptTest(unittest.TestCase):
    def test_comments_and_docstrings_are_not_reads(self):
        code = triggers.script_code("a.py", '"""See port/findings/x.md."""\n'
                                            "# port/findings/y.md\n"
                                            "CASES = ROOT / 'port/cases/z.jsonl'\n")
        self.assertNotIn("port/findings", code)
        self.assertIn("port/cases/z.jsonl", code)
        shell = triggers.script_code("a.sh", "# port/findings/x.md\npython3 run.py\n")
        self.assertEqual(shell, "python3 run.py")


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

    def test_source_level_and_script_inputs_are_required(self):
        for name, paths in SOURCE_LEVEL_INPUTS.items():
            workflow = ROOT / triggers.WORKFLOWS / name
            text = workflow.read_text(encoding="utf-8")
            self.assertEqual(self.errors(text, workflow), [], name)
            for path in paths:
                with self.subTest(workflow=name, path=path):
                    self.assertIn(f"missing derived path: {path}",
                                  self.errors(without(text, path), workflow))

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

    def test_unresolved_rust_include_is_reported(self):
        files = set(self.files)
        files.discard("rust/kicad-math-util-shim/src/kimath_log.rs")
        directory = self.packages["kicad-ellipse-shim"][0]
        _, errors = triggers.rust_source_inputs(ROOT, files, {directory}, {directory})
        self.assertTrue(any("kimath_log.rs" in error and "#[path]" in error for error in errors), errors)

class HarnessTest(unittest.TestCase):
    def test_every_unconditional_shared_ctest_script_is_harness(self):
        # A python ctest registered at the top level of the oracle CMakeLists (not inside an
        # optional-dependency branch) runs in every job that runs build.sh. Unless some unit
        # owns it (it is among that unit's derived inputs, or it is a unit's *_inputs.py
        # request check), it is a shared harness self-test
        # and must be in HARNESS, so that every oracle job triggers on it (review of PR #132:
        # test_iec60664_guards.py was missing).
        import re
        cmake = (ROOT / "port/oracle/CMakeLists.txt").read_text(encoding="utf-8")
        scripts = re.findall(r'^add_test\( NAME \S+\s+COMMAND "\$\{Python3_EXECUTABLE\}" '
                             r'"\$\{ORACLE_OVERLAY\}/(test_[a-z0-9_]+\.py)"', cmake, re.M)
        files, packages, units = triggers.context(ROOT)
        owned = set()
        for workflow in triggers.live_workflows(ROOT):
            text = workflow.read_text(encoding="utf-8")
            derived = triggers.analyse(ROOT, workflow, files, packages, units, text)[1]
            owned |= set(derived) - set(triggers.HARNESS)
        # A unit's own request checks are named *_inputs.py (some units have no live job).
        shared = [s for s in scripts
                  if triggers.ORACLE + s not in owned and not s.endswith("_inputs.py")]
        self.assertIn("test_iec60664_guards.py", shared)
        for script in shared:
            with self.subTest(script=script):
                self.assertIn(triggers.ORACLE + script, triggers.HARNESS)


if __name__ == "__main__":
    unittest.main()
