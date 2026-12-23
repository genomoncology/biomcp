"""Exercise quick checks through the gate entry points with a recording make."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

from scripts.test_gate_stages import ROOT, clean_make_env
from release.smoke import environment


class QuickChecks(unittest.TestCase):
    def test_quick_failures_are_collected_before_long_checks(self):
        with tempfile.TemporaryDirectory() as temporary:
            tools = Path(temporary)
            make = tools / 'make'
            make.write_text('#!/bin/sh\nfor goal; do :; done\n'
                            'case "$goal" in fmt|ratchets|lint-workspace|first-read-check|'
                            'reference-check|schema-check) exit 7;; esac\n')
            make.chmod(0o755)
            env = clean_make_env(PATH=str(tools) + os.pathsep + os.environ['PATH'],
                                 CHECK_PATHS_BASE='refs/heads/no-such-base', BIOMCP_JOB_WORKERS='1')
            for mode in ([], ['--handoff']):
                with self.subTest(mode=mode):
                    result = subprocess.run([sys.executable, 'scripts/landing_gate.py', *mode],
                                            cwd=ROOT, env=env, capture_output=True, text=True)
                    self.assertEqual(result.returncode, 7, result.stdout + result.stderr)
                    stages = re.findall(r'gate stage=(\S+)', result.stdout)
                    for stage in ('docs-text-check', 'fmt', 'ratchets', 'lint-workspace', 'first-read-check'):
                        self.assertIn(stage, stages)
                    for stage in ('schema-generate', 'docs-generate'):
                        self.assertEqual(stage in stages, bool(mode))
                    if not mode:
                        self.assertIn('reference-check', stages)
                        self.assertIn('schema-check', stages)
                        self.assertIn('secrets', stages)
                    self.assertFalse(set(stages) & {'cases', 'script-tests', 'pre-job', 'release-tests'})
                    self.assertRegex(result.stderr, r'gate failed stages=.*ratchets.*lint-workspace.*first-read-check')

    def test_handoff_names_the_commit_and_stops_at_failed_workspace_lint_or_cases(self):
        with tempfile.TemporaryDirectory() as temporary:
            tools = Path(temporary)
            make = tools / 'make'
            make.write_text('#!/bin/sh\nfor goal; do :; done\n[ "$goal" != "$FAIL_GOAL" ] || exit 7\n')
            make.chmod(0o755)
            env = {**environment(tools), 'PATH': str(tools) + os.pathsep + os.environ['PATH'],
                   'CHECK_PATHS_BASE': 'refs/heads/no-such-base'}
            root = tools / 'repo'
            root.mkdir()
            shutil.copy2(ROOT / 'Makefile', root)
            shutil.copytree(ROOT / 'scripts', root / 'scripts')
            subprocess.run(['git', 'init', '-q'], cwd=root, check=True)
            subprocess.run(['git', 'add', 'Makefile'], cwd=root, check=True)
            subprocess.run(['git', '-c', 'user.name=test', '-c', 'user.email=test@example.org',
                            'commit', '-qm', 'base'], cwd=root, check=True)
            commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
            for failing in ('lint-workspace', 'cases'):
                with self.subTest(failing=failing):
                    result = subprocess.run([shutil.which('make'), '--no-print-directory', 'handoff-check'],
                                            cwd=root, env={**env, 'FAIL_GOAL': failing},
                                            capture_output=True, text=True)
                    output = result.stdout + result.stderr
                    self.assertNotEqual(result.returncode, 0, output)
                    self.assertIn(f'handoff commit={commit}', output)
                    self.assertRegex(output, rf'gate stage={failing} elapsed_seconds=\d+\.\d+ exit=7')
                    if failing == 'lint-workspace':
                        self.assertNotIn('gate stage=cases', output)

    def test_synced_copy_lists_regenerated_files_and_skips_only_history_dependent_work(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'scripts').mkdir()
            shutil.copy2(ROOT / 'scripts/timed_stage.py', root / 'scripts')
            (root / 'docs/reference').mkdir(parents=True)
            (root / 'crates/biomcp-types/schemas').mkdir(parents=True)
            page = Path('docs/reference/commands.md')
            schema = Path('crates/biomcp-types/schemas/new.json')
            (root / page).write_text('stale')
            make = root / 'make'
            make.write_text('#!/bin/sh\nfor goal; do :; done\n'
                            f'case "$goal" in docs-generate) echo fresh >{page};; '
                            f'schema-generate) echo fresh >{schema};; esac\n')
            make.chmod(0o755)
            env = clean_make_env(PATH=str(root) + os.pathsep + os.environ['PATH'])
            for empty_commit in (False, True):
                if empty_commit:
                    subprocess.run(['git', 'init', '-q'], cwd=root, check=True)
                    subprocess.run(['git', '-c', 'user.name=test', '-c', 'user.email=test@example.org',
                                    'commit', '--allow-empty', '-qm', 'placeholder'], cwd=root, check=True)
                result = subprocess.run([sys.executable, str(ROOT / 'scripts/landing_gate.py'), '--handoff'],
                                        cwd=root, env=env, capture_output=True, text=True)
                self.assertIn('no Git history', result.stdout)
                stages = re.findall(r'gate stage=(\S+)', result.stdout)
                self.assertEqual(stages, ['schema-generate', 'docs-generate', 'docs-text-check', 'fmt',
                                          'ratchets', 'lint-workspace', 'reference-check', 'schema-check',
                                          'compatibility-check', 'first-read-check'])
                if empty_commit:
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertNotIn('Generated files changed', result.stdout)
                else:
                    self.assertNotEqual(result.returncode, 0)
                    for path in (root.resolve(), page, schema):
                        self.assertIn(str(path), result.stdout)
