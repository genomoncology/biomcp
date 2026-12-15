"""Stress selection and reporting through the load runner."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SOURCE = Path(__file__).with_name('cache_process_load.py')
spec = importlib.util.spec_from_file_location('cache_process_load', SOURCE)
load = importlib.util.module_from_spec(spec)
spec.loader.exec_module(load)


class FailedRun(unittest.TestCase):
    def test_first_open_stress_keeps_eight_contenders_on_a_small_booking(self):
        from release.smoke import cache_first_opens
        with tempfile.TemporaryDirectory() as directory, \
                mock.patch.dict(os.environ, BIOMCP_JOB_WORKERS='2'), \
                mock.patch('release.smoke.subprocess.run', return_value=subprocess.CompletedProcess([], 0)) as run:
            record = cache_first_opens('candidate', directory)
            self.assertEqual(run.call_count, 8)
            self.assertEqual(record['exits'], [0] * 8)

    def run_check(self, script, rounds=3):
        with tempfile.TemporaryDirectory(dir=load.ROOT / 'target' if (load.ROOT / 'target').exists() else load.ROOT) as folder, \
                mock.patch.object(load, 'OUTPUT', Path(folder)), \
                contextlib.redirect_stdout(io.StringIO()) as output:
            argv = [sys.executable, '-c', script]
            passed = load.run_check('python/case', argv, rounds, {}, None)
            logs = len(list(Path(folder).rglob('*.log')))
        return passed, logs, output.getvalue()

    def test_first_failure_is_not_retried_and_names_its_step(self):
        # The product writes these keys in this order (j34178).
        record = json.dumps({'extended_code': 5, 'operation': 'fetch::cache.rs:125', 'primary_code': 5})
        script = f'import os,sys; open(os.environ["BIOMCP_SQLITE_DIAGNOSTICS"],"a").write({record!r}); sys.exit(1)'
        passed, logs, output = self.run_check(script)
        self.assertFalse(passed)
        self.assertEqual(logs, 1)
        self.assertIn('sqlite operation=fetch::cache.rs:125 code=5 extended=5', output)

    def test_cache_process_fails_when_libtest_runs_no_tests(self):
        with tempfile.TemporaryDirectory(dir=load.ROOT) as folder, contextlib.redirect_stdout(io.StringIO()):
            for text, failed in (('running 0 tests', True), ('running 1 test', False)):
                argv = [sys.executable, '-c', f'print({text!r})']
                self.assertEqual(bool(load.run_once('cache-process', argv, Path(folder) / 'x.log')), failed)

    def test_rounds_below_one_are_refused(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            load.main(['--rounds', '0'])

    def test_every_round_runs_when_all_pass(self):
        passed, logs, _ = self.run_check('pass')
        self.assertTrue(passed)
        self.assertEqual(logs, 3)

    def test_load_follows_booked_cores(self):
        with mock.patch.object(load.subprocess, 'Popen') as start, \
                mock.patch.object(load.os, 'cpu_count', return_value=12), \
                mock.patch.object(load.os, 'sched_setaffinity', create=True) as pin, \
                mock.patch.object(load.os, 'sched_getaffinity', create=True, return_value={0, 1, 2, 3, 4, 5}):
            burners, pinned = load.start_load(2.0)
        self.assertEqual(len(burners), 3)
        self.assertEqual(start.call_count, 3)
        self.assertEqual(pinned, [0, 1])
        pin.assert_called_once_with(0, [0, 1])

    def test_load_workers_cap_on_small_hosts_and_allow_override(self):
        # Hosts with < 8 CPUs cap default burners at 2 even when 4 cores are booked.
        self.assertEqual(load.load_worker_count(4.0, host_cpus=4, environ={}), 2)
        self.assertEqual(load.load_worker_count(1.0, host_cpus=4, environ={}), 2)
        # Hosts with >= 8 CPUs scale with booked RELAY_JOB_CORES.
        self.assertEqual(load.load_worker_count(4.0, host_cpus=8, environ={}), 6)
        self.assertEqual(load.load_worker_count(4.0, host_cpus=18, environ={}), 6)
        # Explicit LOAD_WORKERS overrides the default cap on any host.
        self.assertEqual(load.load_worker_count(4.0, host_cpus=4, environ={'LOAD_WORKERS': '0'}), 0)
        self.assertEqual(load.load_worker_count(4.0, host_cpus=4, environ={'LOAD_WORKERS': '5'}), 5)
        with self.assertRaises(ValueError):
            load.load_worker_count(4.0, host_cpus=4, environ={'LOAD_WORKERS': '-1'})
        with self.assertRaises(ValueError):
            load.load_worker_count(4.0, host_cpus=4, environ={'LOAD_WORKERS': 'bad'})
        with mock.patch.object(load.subprocess, 'Popen') as start, \
                mock.patch.object(load.os, 'cpu_count', return_value=4), \
                mock.patch.object(load.os, 'sched_setaffinity', create=True), \
                mock.patch.object(load.os, 'sched_getaffinity', create=True, return_value={0, 1, 2, 3}):
            burners, _ = load.start_load(4.0)
        self.assertEqual(len(burners), 2)
        self.assertEqual(start.call_count, 2)

    def test_module_check_runs_only_its_own_module(self):
        listing = 'bundle::set_record::writes: test\nrecord::reads: test\nrecord::slow: test\nrecord_bench: benchmark\n'
        with mock.patch.object(load.subprocess, 'run',
                               return_value=subprocess.CompletedProcess([], 0, stdout=listing)):
            argv = load.command('fetch/record', ('fetch', 'record'), {'fetch': 'fetch-program'}, None)
            empty = load.command('fetch/post', ('fetch', 'post'), {'fetch': 'fetch-program'}, None)
        self.assertEqual(argv, ['fetch-program', '--exact', 'record::reads', 'record::slow', '--test-threads', '2'])
        self.assertEqual(empty, ['fetch-program', '--exact', 'post::', '--test-threads', '2'])

    def test_only_refuses_an_unknown_name(self):
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            load.main(['--only', 'no-such-check'])

    def test_stress_lists_only_concurrency_and_resource_rust_checks(self):
        listed = load.checks()
        self.assertFalse(hasattr(load, 'PYTHON_MODULES'))
        self.assertFalse(hasattr(load, 'PYTHON_SCRIPTS'))
        self.assertEqual([name for name in listed if name.startswith('python/')], [])
        self.assertEqual(load.ROUNDS, 5)
        self.assertIn('first-open', listed)
        self.assertIn('cache-process', listed)
        self.assertIn('cases/' + load.CASE_TRIALS[0], listed)
        self.assertIn('tools/' + load.TOOL_TRIALS[0], listed)

    def test_booked_cores_honors_relay_before_pm_and_bounds_threads(self):
        self.assertEqual(load.booked_cores({'RELAY_JOB_CORES': '4', 'PM_JOB_CORES': '2'}), 4.0)
        self.assertEqual(load.booked_cores({'RELAY_JOB_CORES': ' ', 'PM_JOB_CORES': '2.5'}), 2.5)
        with self.assertRaises(ValueError):
            load.booked_cores({'RELAY_JOB_CORES': '0'})
        with self.assertRaises(ValueError):
            load.booked_cores({'RELAY_JOB_CORES': 'nan'})
        self.assertEqual(load.bounded_threads(4.0, {}), 4)
        self.assertEqual(load.bounded_threads(4.0, {'RUST_TEST_THREADS': '2'}), 2)
        self.assertEqual(load.bounded_threads(2.0, {'RUST_TEST_THREADS': '8'}), 2)
        self.assertEqual(load.bounded_threads(0.5, {}), 1)
        unit_argv = load.command('fetch/cache-contention', ('biomcp_fetch', 'cache::contention'),
                                 {'biomcp_fetch': 'fetch-unit'}, None, threads=3)
        self.assertEqual(unit_argv, ['fetch-unit', 'cache::contention', '--test-threads', '3'])

    def test_rounds_env_overrides_default_and_cli_wins(self):
        self.assertEqual(load.configured_rounds(None, {}), (5, False))
        self.assertEqual(load.configured_rounds(None, {'ROUNDS': '1'}), (1, True))
        self.assertEqual(load.configured_rounds(3, {'ROUNDS': '1'}), (3, True))
        with self.assertRaises(ValueError):
            load.configured_rounds(None, {'ROUNDS': '0'})
        with self.assertRaises(ValueError):
            load.configured_rounds(None, {'ROUNDS': 'abc'})

    def test_multiple_case_trials_batch_into_one_cases_invocation(self):
        selected = {
            'first-open': None,
            'cases/a': ('cases', 'a'),
            'cases/b': ('cases', 'b'),
            'tools/t': ('tools', 't'),
        }
        plan = load.execution_plan(selected)
        self.assertEqual(plan, [
            ('first-open', None, 1, 1),
            ('cases/batch', ('cases-batch', ('a', 'b')), 2, 2),
            ('tools/t', ('tools', 't'), 1, 1),
        ])
        self.assertEqual(load.command('cases/batch', ('cases-batch', ('a', 'b')), {'cases': 'cases-bin'}, None, threads=4),
                         ['cases-bin', '--test-threads', '4'])
        single = load.execution_plan({'cases/a': ('cases', 'a')})
        self.assertEqual(single, [('cases/a', ('cases', 'a'), 1, 1)])


class PlatformSelection(unittest.TestCase):
    def run_cases(self, platform, selector, extra=(), everywhere=()):
        def exists(name):
            return name in ('fda-document-text/pdf-read-stopped-at-time-limit', *everywhere) or (
                platform == 'linux' and name == 'fda-document-text/pdf-read-stopped-at-memory-cap')

        def cases(argv, *, stdout=None, env=None, **kwargs):
            if argv[1:2] == ['--test-threads']:
                filters = (env or {}).get('BIOMCP_CASE_FILTERS', '').split()
                missing = [name for name in filters if not exists(name)]
                if missing:
                    stdout.write(f'cases: BIOMCP_CASE_FILTERS entry "{missing[0]}" selected no tests'.encode())
                    return subprocess.CompletedProcess(argv, 1)
                stdout.write(f'running {len(filters)} tests'.encode())
                return subprocess.CompletedProcess(argv, 0)
            _, name, exact, *listing = argv
            self.assertEqual(exact, '--exact')
            found = exists(name)
            if listing == ['--list']:
                return subprocess.CompletedProcess(argv, 0 if found else 1)
            text = 'running 1 test' if found else f'cases: filter "{name}" selected no tests'
            stdout.write(text.encode())
            return subprocess.CompletedProcess(argv, 0 if found else 1)

        with tempfile.TemporaryDirectory(dir=load.ROOT) as folder, \
                mock.patch.object(load, 'OUTPUT', Path(folder)), \
                mock.patch.object(load, 'CASE_TRIALS', load.CASE_TRIALS + extra), \
                mock.patch.object(load.sys, 'platform', platform), \
                mock.patch.object(load, 'executables', return_value={'cases': 'cases'}), \
                mock.patch.object(load, 'start_load', return_value=([], None)), \
                mock.patch.object(load.subprocess, 'run', side_effect=cases), \
                contextlib.redirect_stdout(io.StringIO()) as output:
            status = load.main(['--only', selector, '--rounds', '1'])
        return status, output.getvalue()

    def test_linux_only_case_is_skipped_on_macos_and_runs_on_linux(self):
        for platform, selector in (('darwin', 'fda-document-text'), ('linux', 'cases/fda-document-text')):
            with self.subTest(platform=platform):
                status, output = self.run_cases(platform, selector)
                self.assertEqual(status, 0, output)
                if platform == 'darwin':
                    self.assertIn('skipping cases/fda-document-text/pdf-read-stopped-at-memory-cap', output)
                    self.assertIn('stress: 1/1 checks passed', output)
                else:
                    self.assertIn('stress: 2/2 checks passed', output)

    def test_hosted_pdf_cases_are_both_skipped_on_macos(self):
        status, output = self.run_cases('darwin', 'cases/mcp-hosted/pdf-')
        self.assertEqual(status, 0, output)
        self.assertIn('skipping cases/mcp-hosted/pdf-read-cap (Linux only)', output)
        self.assertIn('skipping cases/mcp-hosted/pdf-waits-for-a-short-read (Linux only)', output)

    def test_linux_only_names_are_stress_checks(self):
        self.assertLessEqual(load.LINUX_ONLY_CHECKS, load.checks().keys())

    def test_listed_linux_only_case_that_exists_on_macos_fails(self):
        status, output = self.run_cases('darwin', 'cases/mcp-hosted/pdf-',
                                        everywhere=('mcp-hosted/pdf-read-cap',))
        self.assertEqual(status, 1, output)
        self.assertIn('cases/mcp-hosted/pdf-read-cap is listed as Linux only but exists on darwin', output)
        self.assertNotIn('skipping', output)

    def test_misspelled_hosted_case_fails_on_both_platforms(self):
        typo = 'mcp-hosted/pdf-read-cpa'
        for platform in ('darwin', 'linux'):
            with self.subTest(platform=platform):
                status, output = self.run_cases(platform, f'cases/{typo}', (typo,))
                self.assertEqual(status, 1, output)
                self.assertIn(f'filter "{typo}" selected no tests', output)


if __name__ == '__main__':
    unittest.main()
