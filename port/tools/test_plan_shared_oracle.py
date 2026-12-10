# SPDX-License-Identifier: GPL-3.0-or-later
"""Selection and migration regressions against accepted original workflows."""
import json
from pathlib import Path
import re
import subprocess
import unittest
from unittest import mock

import check_live_triggers as t
import plan_shared_oracle as p

ROOT = p.ROOT
MIGRATION_SOURCE = 'a33930e49ae6a36fef36dabbed8c604c6727b67b'
MIGRATION_REGISTRY = '1b978f35ff2ab348a979addeb03dfd33517fb099'


class SelectionTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.jobs = json.loads((ROOT / p.MANIFEST).read_text())
        # Freeze the accepted migration membership. Omitting a historical
        # member's original_workflow must not evade its migration regressions.
        cls.migrated_jobs = json.loads(subprocess.check_output(
            ['git', 'show', MIGRATION_REGISTRY + ':' + p.MANIFEST], cwd=ROOT))
        cls.context = t.context(ROOT)
        cls.derived = {}
        for name, entry in cls.jobs.items():
            text = (ROOT / entry['workflow']).read_text()
            paths, errors = t.derive(ROOT, entry['workflow'], text, *cls.context)
            if errors:
                raise ValueError(errors)
            cls.derived[entry['workflow']] = (paths, [])

    def select(self, paths, branch='rust', manual=False):
        # Cache the expensive graph derivation, while exercising real graph results.
        with mock.patch.object(t, 'context', return_value=self.context), mock.patch.object(t, 'derive',
                side_effect=lambda root, workflow, *args: (list(self.derived[workflow][0]), [])):
            return p.select(ROOT, paths, branch, manual)

    def test_unrelated_changes_and_other_base_branch_select_nothing(self):
        self.assertFalse(any(self.select(['README.md']).values()))
        self.assertFalse(any(self.select(['rust/Cargo.lock'], branch='main').values()))

    def test_gerber_profile_only_change_admits_the_native_closure_check(self):
        path = 'port/oracle/gerber_values_profile.json'
        central = (ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        patterns = [entry for entry, _ in t.filter_block(central.splitlines(keepends=True))[2]]
        self.assertTrue(any(t.matches(pattern, path) for pattern in patterns))
        self.assertTrue(self.select([path])['gerber-values'])
        self.assertFalse(self.select([path], branch='main')['gerber-values'])
        self.assertFalse(self.select([path + '.bak'])['gerber-values'])

    def test_numeric_generated_inputs_admit_workflow_and_select_consumer(self):
        central = (ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        patterns = [path for path, _ in t.filter_block(central.splitlines(keepends=True))[2]]
        for path in ('port/extractor/generated/sources/common/libeval/grammar.c',
                     'port/extractor/generated/sources/common/libeval/grammar.h',
                     'port/oracle/reference/libeval/grammar.h',
                     'rust/kicad-numeric-evaluator/src/tables.rs'):
            with self.subTest(path=path):
                self.assertTrue(any(t.matches(pattern, path) for pattern in patterns))
                self.assertTrue(self.select([path])['numeric-evaluator'])
                self.assertFalse(any(self.select([path], branch='main').values()))
                if path.startswith('port/'):
                    self.assertFalse(self.select([path + '.bak'])['numeric-evaluator'])

    def test_idf_source_closure_and_generated_inputs_select_consumer(self):
        central = (ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        patterns = [path for path, _ in t.filter_block(central.splitlines(keepends=True))[2]]
        for path in ('port/oracle/test_idf_common_closure.py',
                     'port/tools/generate_idf_common_support.py',
                     'port/cases/common.io.idf.application.thin.replacement.p001.jsonl',
                     'rust/kicad-io-idf/src/stream.rs'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['idf-common'])
                self.assertFalse(self.select([path], branch='main')['idf-common'])
                self.assertTrue(any(t.matches(pattern, path) for pattern in patterns))
        self.assertFalse(self.select(['port/oracle/test_idf_common_closure.py.bak'])['idf-common'])

    def test_pads_inputs_and_branch_admission(self):
        self.assertNotIn('original_workflow', self.jobs['pads'])
        for path in ('port/cases/common.io.pads.application.pure.p001.jsonl',
                     'port/oracle/test_pads_inputs.py', 'port/oracle/test_pads_closure.py',
                     'port/oracle/shims/pads.cpp', 'rust/kicad-io/src/pads.rs',
                     'rust/kicad-pads-shim/src/lib.rs', '.github/workflows/rust-pads-check.yml'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['pads'])
                self.assertFalse(self.select([path], branch='main')['pads'])
        self.assertFalse(self.select(['port/oracle/shims/pads.cpp.backup'])['pads'])

    def test_cadstar_source_closure_and_generated_inputs_select_consumer(self):
        for path in ('port/oracle/test_cadstar_parts_closure.py',
                     'port/tools/generate_cadstar_parts_grammar.py',
                     'port/tools/generate_cadstar_parts_codec.py',
                     'port/cases/common.io.cadstar.application.pure.p001.jsonl',
                     'rust/kicad-cadstar/src/engine.rs'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['cadstar-parts'])
                self.assertFalse(self.select([path], branch='main')['cadstar-parts'])
        self.assertFalse(self.select(['port/oracle/test_cadstar_parts_closure.py.bak'])['cadstar-parts'])

    def test_ray_box_source_inputs_and_shared_vector_closure_select_consumer(self):
        for path in ('port/oracle/test_ray_box3d_closure.py',
                     'port/tools/generate_ray_box3d.py',
                     'port/tools/generate_ray_box3d_cases.py',
                     'rust/kicad-math/src/vector.rs',
                     'port/cases/3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001.jsonl'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['ray-box3d'])
                self.assertFalse(self.select([path], branch='main')['ray-box3d'])
        self.assertFalse(self.select(['port/oracle/test_ray_box3d_closure.py.bak'])['ray-box3d'])

    def test_common_policy_changes_and_manual_select_every_member(self):
        for path in p.COMMON:
            with self.subTest(path=path):
                self.assertTrue(all(self.select([path]).values()))
        self.assertTrue(all(self.select([], manual=True).values()))

    def test_isolated_corpus_does_not_run_unrelated_units(self):
        path = 'port/cases/libs.kimath.src.geometry.circle.application.ui.p001.jsonl'
        selected = self.select([path])
        self.assertTrue(selected['circle'])
        self.assertFalse(selected['api-headers'])
        self.assertLess(sum(selected.values()), len(self.jobs))

    def test_common_io_probe_only_changes_run_strict_consumer(self):
        central = (ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        block = t.filter_block(central.splitlines(keepends=True))
        patterns = [entry for entry, _ in block[2]]
        for path in ('port/oracle/test_common_io_liveness.cpp',
                     'port/oracle/test_common_io_liveness.py'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['common-io'])
                self.assertFalse(self.select([path], branch='main')['common-io'])
                self.assertTrue(any(t.matches(pattern, path) for pattern in patterns))

    def test_vertex_source_and_header_caller_inputs_select_live_consumer(self):
        central=(ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        patterns=[path for path,_ in t.filter_block(central.splitlines(keepends=True))[2]]
        for path in ('port/oracle/shims/vertex_set_source.cpp',
                     'port/oracle/test_vertex_set_source_inputs.py',
                     'port/oracle/test_vertex_set_source_closure.py',
                     'port/cases/libs.kimath.src.geometry.vertex_set.application.pure.p001.jsonl',
                     'port/cases/libs.kimath.include.geometry.application.pure.p002.jsonl',
                     'rust/kicad-geometry-pure-p002-shim/src/lib.rs'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['vertex-set-source'])
                self.assertFalse(any(self.select([path],branch='main').values()))
                self.assertTrue(any(t.matches(pattern,path) for pattern in patterns))
        self.assertFalse(self.select(['port/oracle/shims/vertex_set_source.cpp.bak'])['vertex-set-source'])

    def test_tool_fixture_header_only_changes_run_live_consumer(self):
        central = (ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        patterns = [path for path, _ in t.filter_block(central.splitlines(keepends=True))[2]]
        headers = ('port/oracle/shims/tool_framework_include/tool/action_menu.h',
                   'port/oracle/shims/tool_framework_include/tool/conditional_menu.h')
        for path in headers:
            with self.subTest(path=path):
                self.assertEqual({name for name, yes in self.select([path]).items() if yes},
                                 {'tool-framework'})
                self.assertFalse(any(self.select([path], branch='main').values()))
                self.assertTrue(any(t.matches(pattern, path) for pattern in patterns))
                near_match = path + '.bak'
                self.assertFalse(any(self.select([near_match]).values()))
                self.assertFalse(any(t.matches(pattern, near_match) for pattern in patterns))

    def test_geometry_utils_generated_fragments_and_long_diagnostics_select_consumer(self):
        central = (ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        patterns = [path for path, _ in t.filter_block(central.splitlines(keepends=True))[2]]
        for path in ('port/oracle/geometry_utils_outcode.py',
                     'port/oracle/geometry_utils_collision_guard.py',
                     'port/oracle/fixtures/geometry-utils-long-clip-diagnostics.jsonl',
                     'port/oracle/test_geometry_utils_source.py'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['geometry-utils'])
                self.assertFalse(self.select([path], branch='main')['geometry-utils'])
                self.assertTrue(any(t.matches(pattern, path) for pattern in patterns))
                self.assertFalse(self.select([path + '.bak'])['geometry-utils'])

    def test_renamed_workflow_and_common_harness_select_required_checks(self):
        for name, entry in self.jobs.items():
            self.assertTrue(self.select([entry['workflow']])[name])
            if 'original_workflow' in entry:
                self.assertTrue(self.select([entry['original_workflow']])[name])
        self.assertTrue(all(self.select(['port/oracle/build.sh']).values()))

    def test_historical_members_cannot_discard_migration_identity(self):
        for name, historical in self.migrated_jobs.items():
            with self.subTest(unit=name):
                self.assertIn(name, self.jobs)
                self.assertEqual(self.jobs[name].get('original_workflow'), historical['original_workflow'])

    def test_new_member_without_migration_history_keeps_selection_and_admission(self):
        # Reuse an actual job/derived graph as a new manifest member: only the
        # registry fixture changes, not the dependency paths or selector logic.
        jobs = {**self.jobs, 'new-member': {
            key: value for key, value in self.jobs['circle'].items() if key != 'original_workflow'}}
        original_read = Path.read_text
        def read_text(path, *args, **kwargs):
            return json.dumps(jobs) if path == ROOT / p.MANIFEST else original_read(path, *args, **kwargs)
        corpus = 'port/cases/libs.kimath.src.geometry.circle.application.ui.p001.jsonl'
        with mock.patch.object(Path, 'read_text', autospec=True, side_effect=read_text):
            self.assertTrue(self.select([corpus])['new-member'])
            self.assertTrue(self.select([jobs['new-member']['workflow']])['new-member'])
            self.assertFalse(self.select(['README.md'])['new-member'])
            self.assertFalse(self.select([corpus], branch='main')['new-member'])
            self.assertTrue(self.select([], manual=True)['new-member'])
            self.assertTrue(self.select(['port/tools/shared_oracle.py'])['new-member'])

    def test_vector_utils_isolated_inputs_select_own_consumer(self):
        for path in ('port/cases/libs.kimath.src.geometry.vector_utils.application.pure.p001.jsonl',
                     'port/oracle/fixtures/vector-utils-controls.jsonl',
                     'port/oracle/test_vector_utils_inputs.py',
                     'port/oracle/test_vector_utils_closure.py'):
            with self.subTest(path=path):
                self.assertEqual({name for name,yes in self.select([path]).items() if yes}, {'vector-utils'})
                self.assertFalse(any(self.select([path],branch='main').values()))
                self.assertFalse(any(self.select([path+'.bak']).values()))

    def test_every_original_input_is_still_selected(self):
        # Fixed accepted base, never origin/rust: this is a migration regression.
        # Git's raw blobs avoid workstation EOL projections of those workflows.
        files = self.context[0]
        for name, historical in self.migrated_jobs.items():
            entry = self.jobs[name]
            original = subprocess.check_output(['git', 'show', MIGRATION_SOURCE + ':' + historical['original_workflow']], cwd=ROOT).decode()
            patterns = [path for path, _ in t.filter_block(original.splitlines(keepends=True))[2]]
            current = self.derived[entry['workflow']][0] + entry['extra_paths'] + [entry['original_workflow']]
            for path in files:
                if any(t.matches(pattern, path) for pattern in patterns):
                    with self.subTest(unit=name, path=path):
                        self.assertTrue(any(t.matches(pattern, path) for pattern in current))

    def test_existing_validation_commands_are_unchanged(self):
        for name, historical in self.migrated_jobs.items():
            entry = self.jobs[name]
            old = subprocess.check_output(['git', 'show', MIGRATION_SOURCE + ':' + historical['original_workflow']], cwd=ROOT).decode()
            new = (ROOT / entry['workflow']).read_text()
            # Compare every original run block, including Rust checks, build fallback,
            # comparisons, controls and optional wasm. The U3D reference adds one
            # explicit OCCT development prerequisite to the shared native build;
            # require that exact addition without ignoring any other command byte.
            for block in re.findall(r'^        run: \|\n((?:          .*\n|\n)+)', old, re.M):
                block = ''.join(line.replace('libwxgtk3.2-dev',
                    'libwxgtk3.2-dev libocct-data-exchange-dev')
                    if 'apt-get' in line and 'install' in line else line
                    for line in block.splitlines(keepends=True))
                with self.subTest(unit=name):
                    self.assertIn(block, new)

    def test_u3d_inputs_and_native_prerequisite_are_retained(self):
        for path in ('port/cases/pcbnew.exporters.u3d.application.pure.p001.jsonl',
                     'port/controls/u3d.jsonl', 'port/oracle/shims/u3d.cpp',
                     'port/oracle/test_u3d_closure.py', 'port/tools/validate_u3d.py'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['u3d'])
                self.assertFalse(any(self.select([path], branch='main').values()))
                self.assertFalse(self.select([path+'.bak'])['u3d'])
        for workflow in (ROOT / '.github/workflows').glob('rust-*.yml'):
            for line in workflow.read_text(encoding='utf-8').splitlines():
                if 'apt-get' in line and 'install' in line and 'libwxgtk3.2-dev' in line:
                    self.assertIn('libocct-data-exchange-dev', line, workflow.name)

    def test_all_members_wait_for_one_producer_and_receive_its_checksum(self):
        import generate_shared_consumers as generated
        import test_generate_shared_consumers as conservation
        import yaml
        text = (ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        self.assertEqual(text,generated.render(ROOT))
        self.assertEqual(text.count('bash port/oracle/build.sh'),1)
        conservation.verify(yaml.safe_load(text)['jobs'],self.jobs)

    def test_consumer_report_artifacts_preserve_each_run_attempt(self):
        for name, entry in self.jobs.items():
            text = (ROOT / entry['workflow']).read_text()
            artifacts = [value for value in re.findall(r'^          name: (.+)$', text, re.M)
                         if 'github.run_id' in value]
            with self.subTest(unit=name):
                self.assertEqual(len(artifacts), 1)
                self.assertIn('${{ github.run_attempt }}', artifacts[0])

    def test_producer_and_every_consumer_refresh_the_observed_drifting_runtime(self):
        import yaml
        workflows = [entry['workflow'] for entry in self.jobs.values()]
        for workflow in workflows:
            text = (ROOT / workflow).read_text()
            with self.subTest(workflow=workflow):
                self.assertEqual(text.count('bash port/tools/install_oracle_runtime.sh'),1)
                self.assertLess(text.index('bash port/tools/install_oracle_runtime.sh'),text.index('bash port/oracle/build.sh'))
        central=yaml.safe_load((ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text())
        producer='\n'.join(step.get('run','') for step in central['jobs']['oracle']['steps'])
        self.assertEqual(producer.count('bash port/tools/install_oracle_runtime.sh'),1)
        self.assertLess(producer.index('bash port/tools/install_oracle_runtime.sh'),producer.index('bash port/oracle/build.sh'))
        script = (ROOT / 'port/tools/install_oracle_runtime.sh').read_text()
        self.assertEqual(t.apt_errors(script), [])
        self.assertIn('libexpat1 libgssapi-krb5-2 libk5crypto3 libkrb5-3 libkrb5support0 libssh-4', script)

    def test_bezier_manager_isolated_inputs_select_own_consumer(self):
        for path in ('port/cases/common.preview_items.application.pure.p001.jsonl',
                     'port/oracle/fixtures/bezier-manager-controls.jsonl',
                     'port/oracle/test_bezier_manager_inputs.py',
                     'port/oracle/test_bezier_manager_closure.py'):
            with self.subTest(path=path):
                self.assertEqual({name for name,yes in self.select([path]).items() if yes}, {'bezier-manager'})
                self.assertFalse(any(self.select([path],branch='main').values()))
                self.assertFalse(any(self.select([path+'.bak']).values()))


    def test_report_severity_own_inputs_select_formatter_and_rust_only(self):
        central=(ROOT / '.github/workflows/rust-shared-oracle-live.yml').read_text()
        patterns=[path for path,_ in t.filter_block(central.splitlines(keepends=True))[2]]
        for path in ('port/oracle/shims/report_severity.cpp',
                     'port/oracle/test_report_severity_inputs.py',
                     'port/oracle/test_report_severity_closure.py',
                     'port/cases/common.widgets.application.thin.replacement.p001.jsonl',
                     'rust/kicad-io/src/report_severity.rs'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['report-severity'])
                self.assertFalse(any(self.select([path],branch='main').values()))
                self.assertTrue(any(t.matches(pattern,path) for pattern in patterns))
        self.assertFalse(self.select(['port/oracle/shims/report_severity.cpp.bak'])['report-severity'])


    def test_fab_model_inputs_and_branch_admission(self):
        self.assertNotIn('original_workflow', self.jobs['fab-model'])
        for path in ('port/cases/pcbnew.exporters.fab_model.application.pure.p001.jsonl',
                     'port/oracle/test_fab_model_inputs.py', 'port/oracle/test_fab_model_closure.py',
                     'port/oracle/shims/fab_model.cpp', 'rust/kicad-export/src/fab_model.rs',
                     'rust/kicad-fab-model-shim/src/lib.rs', '.github/workflows/rust-fab-model-check.yml'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['fab-model'])
                self.assertFalse(self.select([path], branch='main')['fab-model'])
        self.assertFalse(self.select(['port/oracle/shims/fab_model.cpp.backup'])['fab-model'])


    def test_identity_inputs_and_branch_admission(self):
        self.assertNotIn('original_workflow', self.jobs['identity'])
        for path in ('port/cases/common.diff_merge.application.thin.replacement.p001.jsonl',
                     'port/oracle/test_identity_inputs.py', 'port/oracle/test_identity_closure.py',
                     'port/oracle/shims/identity_reconciler.cpp', 'rust/kicad-core/src/kiid.rs',
                     'rust/kicad-diff/src/identity.rs', 'rust/kicad-identity-shim/src/lib.rs',
                     '.github/workflows/rust-identity-check.yml'):
            with self.subTest(path=path):
                self.assertTrue(self.select([path])['identity'])
                self.assertFalse(self.select([path], branch='main')['identity'])
        self.assertFalse(self.select(['port/oracle/shims/identity_reconciler.cpp.backup'])['identity'])



class ReusableTraversalTest(unittest.TestCase):
    def test_missing_unsafe_and_cyclic_local_calls_are_errors(self):
        root = ROOT
        for path in ('missing.yml', '../outside.yml'):
            with self.subTest(path=path), self.assertRaises(ValueError):
                t.reusable_jobs(root, '.github/workflows/a.yml', 'jobs:\n  call:\n    uses: ./.github/workflows/' + path + '\n')
        text = 'jobs:\n  call:\n    uses: ./.github/workflows/rust-shared-oracle-live.yml\n'
        with mock.patch.object(Path, 'read_text', return_value=text), self.assertRaisesRegex(ValueError, 'cyclic'):
            t.reusable_jobs(root, '.github/workflows/rust-shared-oracle-live.yml', text)










if __name__ == '__main__':
    unittest.main()
