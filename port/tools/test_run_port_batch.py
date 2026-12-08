#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Coverage and execution invariants for the combined port run."""
import json
import os
import re
import shlex
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import yaml

import run_port_batch as batch


class BatchTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.entries = batch.plan(batch.ROOT)

    def test_all_original_workflow_steps_are_accounted_for_exactly_once(self):
        expected = set()
        for path in batch.workflows(batch.ROOT):
            for name, job in yaml.safe_load((batch.ROOT / path).read_text())['jobs'].items():
                expected.update((path, name, i) for i in range(len(job['steps'])))
        actual = [(e['workflow'], e['job'], e['index']) for e in self.entries]
        self.assertEqual(len(actual), len(set(actual)))
        self.assertEqual(expected, set(actual))
        catalog = json.loads((batch.ROOT / 'port/tools/shared_oracle_jobs.json').read_text())
        self.assertTrue({v['workflow'] for v in catalog.values()} <= set(batch.workflows(batch.ROOT)))
        for entry in self.entries:
            self.assertNotEqual('run' in entry, 'covered_by' in entry)

    def test_every_comparison_control_wasm_and_runtime_step_is_retained(self):
        for entry in self.entries:
            if 'run' not in entry:
                self.assertIn(entry['covered_by'], {
                    'batch-checkout-dependencies-and-artifact',
                    'same-host-audited-oracle-without-transport',
                    'batch-toolchain-and-dependencies', 'excluded-manual-golden-migration',
                    'one-accepted-base-isolation-build'})
                continue
            doc = yaml.safe_load((batch.ROOT / entry['workflow']).read_text())
            original = doc['jobs'][entry['job']]['steps'][entry['index']]['run']
            transformed, replacements = batch.transform(original, entry['name'] in batch.INSTALL)
            self.assertEqual(transformed, entry['run'])
            self.assertEqual(replacements, entry['replacements'])
            for line in original.splitlines():
                if any(token in line for token in ('compare_controls.py', 'compare_refusals.py',
                       'wasm-test.mjs', 'check_deferrals.py', 'verify_liveness.py',
                       'check_resistor_reference.py', 'test_')):
                    self.assertIn(line, entry['run'])

    def test_default_feature_checks_are_covered_but_distinct_checks_remain(self):
        self.assertTrue(batch.default_cargo_check('cargo test --locked --manifest-path rust/Cargo.toml -p kicad-math -j2'))
        for line in ('cargo test --manifest-path rust/vendor/stack_dst/Cargo.toml -j2',
                     'cargo test --locked -p kicad-libraries --features fixture -j2',
                     'cargo test --locked --new-behavior -p kicad-math',
                     'cargo test --locked -p kicad-math && python check.py'):
            self.assertFalse(batch.default_cargo_check(line))

    @unittest.skipUnless(os.name == 'posix', 'The batch executes on Linux')
    def test_native_symbol_discovery_follows_only_the_attached_build_root(self):
        names=('rust-include-pure-p005-live.yml','rust-kiplatform-include-live.yml',
               'rust-kiplatform-os-common-ui-live.yml','rust-kiplatform-policy-header-live.yml',
               'rust-kiplatform-printing-live.yml','rust-kiplatform-unix-ui-live.yml')
        for name in names:
            text=(batch.ROOT/'.github/workflows'/name).read_text()
            command=re.search(r'(?:probe|archive)=\$\((find [^\n]+)\)',text)[1]
            filename=re.search(r"-name '([^']+)'",command)[1]
            with self.subTest(workflow=name), tempfile.TemporaryDirectory() as temp:
                root=Path(temp)
                native=root/'native'
                target=native/('CMakeFiles/kicad-oracle.dir/reference' if filename.endswith('.o') else '')/filename
                target.parent.mkdir(parents=True)
                target.write_bytes(b'probe')
                decoy=root/'outside/CMakeFiles/kicad-oracle.dir/reference'/filename
                decoy.parent.mkdir(parents=True)
                decoy.write_bytes(b'not part of the build')
                (native/'nested-link').symlink_to(root/'outside',target_is_directory=True)
                attached=root/'attached'
                attached.mkdir()
                (attached/'oracle-build').symlink_to(native,target_is_directory=True)
                env=dict(os.environ,out=str(attached))
                result=batch.subprocess.run(['bash','-e','-o','pipefail','-c',command],env=env,capture_output=True,text=True,check=True)
                self.assertEqual([Path(p).resolve() for p in result.stdout.splitlines()],[target])
                # The exact old command reproduces the empty discovery which
                # made nm refuse the step; nested symlinks must stay unvisited.
                old=batch.subprocess.run(['bash','-c',command.replace('find -H ','find ',1)],env=env,capture_output=True,text=True,check=True)
                self.assertEqual(old.stdout,'')

    @unittest.skipUnless(os.name == 'posix', 'The batch executes on Linux')
    def test_runtime_version_recording_drains_output_and_keeps_producer_failures(self):
        for name in ('rust-clipper2-include-p002-live.yml','rust-clipper2-p002-live.yml'):
            text=(batch.ROOT/'.github/workflows'/name).read_text()
            for tool in ('gcc','ldd'):
                line=next(l.strip() for l in text.splitlines() if l.strip().startswith(tool+' --version |'))
                pipeline=line.split('|',1)[1].strip()
                producer='python3 -c '+shlex.quote("import os,signal; signal.signal(signal.SIGPIPE,signal.SIG_DFL); os.write(1,b'version line\\n'); [os.write(1,b'x'*65536) for _ in range(128)]")
                run=lambda command:batch.subprocess.run(['bash','-e','-o','pipefail','-c',command],capture_output=True)
                with self.subTest(workflow=name,tool=tool):
                    good=run(producer+' | '+pipeline)
                    self.assertEqual(good.returncode,0)
                    self.assertEqual(good.stdout,b'version line\n')
                    # Force an early close rather than depend on head's
                    # buffering/timing on the host's coreutils version.
                    early=run(producer+" | sed -n '1p;1q'")
                    self.assertNotEqual(early.returncode,0)
                    self.assertEqual(run("{ printf 'version line\\n'; exit 7; } | "+pipeline).returncode,7)

    def test_native_reuse_preserves_commands_surrounding_the_build(self):
        command = 'python3 check_before.py\npython3 port/oracle/prepare.py --output-dir "$RUNNER_TEMP/stage"\nbash port/oracle/build.sh "$RUNNER_TEMP/stage" "$PWD/port/oracle" "$RUNNER_TEMP/work"\npython3 check_after.py\n'
        result, replacements = batch.transform(command)
        self.assertTrue(result.startswith('python3 check_before.py\n'))
        self.assertTrue(result.endswith('python3 check_after.py\n'))
        self.assertIn('--stage "$RUNNER_TEMP/stage" --work "$RUNNER_TEMP/work"', result)
        self.assertEqual(len(replacements), 2)

    def test_install_step_keeps_diagnostics_distinct_toolchains_and_new_checks(self):
        command = 'sudo apt-get -o Acquire::Retries=5 install -y g++ \\\n+  libwxgtk3.2-dev\nrustup toolchain install 1.85 --profile minimal\npython3 new_check.py\ndpkg-query -W libc6\n'
        result, replacements = batch.transform(command, installation=True)
        for line in ('rustup toolchain install 1.85', 'python3 new_check.py', 'dpkg-query -W libc6'):
            self.assertIn(line, result)
        self.assertEqual(len(replacements), 1)

    def test_one_baseline_build_both_isolation_replays_and_two_header_harnesses(self):
        baseline = [e for e in self.entries if e['name'] == batch.BASE_BUILD]
        self.assertEqual(sum('run' in e for e in baseline), 1)
        self.assertEqual(len(baseline), 2)
        replay = [e for e in self.entries if e['name'] == "Replay every other unit's corpus through both oracles"]
        self.assertEqual(len(replay), 2)
        self.assertTrue(all('run' in e for e in replay))
        headers = [e for e in self.entries if e['name'] == 'Compile the genuine pinned header with arithmetic sanitizers']
        self.assertEqual(len(headers), 2)
        self.assertTrue(all('native/build.sh' in e['run'] for e in headers))

    def test_batch_route_and_legacy_routes_are_mutually_exclusive(self):
        guard = "github.head_ref != '"+batch.BRANCH+"' && !startsWith(github.head_ref, '"+batch.BRANCH_PREFIX+"')"
        for path in (batch.ROOT / '.github/workflows').glob('rust-*-live.yml'):
            jobs = yaml.safe_load(path.read_text())['jobs']
            job = jobs['plan'] if path.name == 'rust-shared-oracle-live.yml' else next(iter(jobs.values()))
            self.assertEqual(job['if'], guard)
        doc = yaml.safe_load((batch.ROOT / '.github/workflows/rust-port.yml').read_text())
        self.assertIn(guard, doc['jobs']['rust-port']['if'])
        self.assertNotIn(guard, doc['jobs']['msrv']['if'])
        doc = yaml.safe_load((batch.ROOT / '.github/workflows/rust-port-batch.yml').read_text())
        job = doc['jobs']['combined-port']
        self.assertEqual("github.head_ref == '"+batch.BRANCH+"' || startsWith(github.head_ref, '"+batch.BRANCH_PREFIX+"') || github.event_name == 'workflow_dispatch'", job['if'])
        commands = '\n'.join(s.get('run', '') for s in job['steps'])
        for requirement in ('cargo fmt --all --check', 'cargo clippy --locked --workspace --all-targets',
                            'cargo test --locked --workspace', 'check_goldens_policy.py --wasm',
                            '--require-phase0', 'check_resistor_reference.py',
                            'shared_oracle.py create', 'run_port_batch.py run',
                            '-p test_shared_oracle.py', '-p test_plan_shared_oracle.py'):
            self.assertIn(requirement, commands)

    def test_unknown_environment_expressions_fail_closed(self):
        self.assertEqual(batch.expand('${{ env.PROFILE }}', {'PROFILE':'strict'}), 'strict')
        for value in ('${{ env.MISSING }}', '${{ github.event.pull_request.title }}'):
            with self.assertRaises(ValueError):
                batch.expand(value, {})

    def test_failed_unit_blocks_its_followups_but_other_units_still_run(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            entries = [{'workflow': 'rust-a.yml', 'job':'a', 'index':i, 'name':str(i),
                        'env':{}, 'cwd':'.', 'run':'exit 1\n'} for i in range(2)]
            entries.append({'workflow':'rust-b.yml', 'job':'b', 'index':0, 'name':'other',
                            'env':{}, 'cwd':'.', 'run':'true\n'})
            with mock.patch.object(batch.subprocess, 'run', side_effect=[
                    mock.Mock(returncode=1),mock.Mock(returncode=0)]) as run:
                self.assertEqual(batch.execute(root,root/'results',entries),1)
                self.assertEqual(run.call_count,2)
            results=json.loads((root/'results/results.json').read_text())
            self.assertEqual(results[1]['status'],'blocked-by-earlier-failure')
            self.assertEqual(results[2]['exit_code'],0)

    def test_each_jobs_artifact_is_snapshotted_before_a_shared_path_is_overwritten(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            entries = []
            for name in ('first', 'second'):
                entries.append({'workflow':name+'.yml','job':name,'index':0,'name':'compare',
                                'env':{},'cwd':'.','run':name})
                entries.append({'workflow':name+'.yml','job':name,'index':1,'name':'upload',
                                'artifact_paths':['${{ runner.temp }}/core-native/compare.json']})
            def run(*args, **kwargs):
                script=Path(args[0][-1]).read_text()
                shared=Path(kwargs['env']['RUNNER_TEMP'])/'core-native/compare.json'
                shared.parent.mkdir()
                shared.write_text('first' if script.endswith('first') else 'second')
                return mock.Mock(returncode=0)
            with mock.patch.dict(os.environ,{'RUNNER_TEMP':str(root)}), mock.patch.object(batch.subprocess,'run',side_effect=run):
                self.assertEqual(batch.execute(root,root/'results',entries),0)
            artifacts=root/'results/artifacts'
            selections=json.loads((artifacts/'selections.json').read_text())
            self.assertEqual(len(selections),2)
            values=[(artifacts/'blobs'/next(iter(s['files'].values()))).read_text() for s in selections]
            self.assertEqual(values,['first','second'])
            self.assertNotEqual(selections[0]['runner_temp'],selections[1]['runner_temp'])

    def test_failure_before_output_cannot_capture_an_earlier_jobs_report(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp)
            entries=[]
            for name in ('first','second'):
                entries.append({'workflow':name+'.yml','job':name,'index':0,'name':'compare',
                                'env':{},'cwd':'.','run':name})
                entries.append({'workflow':name+'.yml','job':name,'index':1,'name':'upload',
                                'artifact_paths':['${{ runner.temp }}/core-native/compare.json']})
            def run(*args,**kwargs):
                if Path(args[0][-1]).read_text().endswith('first'):
                    path=Path(kwargs['env']['RUNNER_TEMP'])/'core-native/compare.json'
                    path.parent.mkdir()
                    path.write_text('first report')
                    return mock.Mock(returncode=0)
                return mock.Mock(returncode=1)
            with mock.patch.dict(os.environ,{'RUNNER_TEMP':str(root)}),mock.patch.object(batch.subprocess,'run',side_effect=run):
                self.assertEqual(batch.execute(root,root/'results',entries),1)
            selections=json.loads((root/'results/artifacts/selections.json').read_text())
            self.assertEqual(len(selections[0]['files']),1)
            self.assertEqual(selections[1]['files'],{})
            self.assertEqual(len(selections[1]['missing']),1)


if __name__ == '__main__':
    unittest.main()
