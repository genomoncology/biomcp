"""Outside-in checks for source binding and owned smoke-process cleanup."""
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from release.test_wait import machine_wait
from scripts.installed_smoke_section import bind_fixtures, cleanup, observe


class InstalledSmokeTooling(unittest.TestCase):
    def test_modified_runtime_fixture_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'tests').mkdir()
            fixture = root / 'tests/case.yaml'
            fixture.write_text('original')
            subprocess.run(['git', 'init', '--quiet', str(root)], check=True)
            subprocess.run(['git', '-C', str(root), 'add', 'tests'], check=True)
            subprocess.run(['git', '-C', str(root), '-c', 'user.name=Fixture', '-c',
                            'user.email=fixture@example.invalid', 'commit', '--quiet', '-m', 'Fixture'], check=True)
            fixture.write_text('modified')
            previous = Path.cwd()
            try:
                os.chdir(root)
                with self.assertRaisesRegex(ValueError, 'runtime fixture differs from candidate'):
                    bind_fixtures('HEAD', root / 'proof', root)
            finally:
                os.chdir(previous)

    def cleanup_if_running(self, child):
        if child.poll() is None:
            cleanup(child.pid)
            child.wait(timeout=machine_wait(5))

    def test_cleanup_skips_already_reaped_child(self):
        reaped = Mock(pid=12345)
        reaped.poll.return_value = -signal.SIGKILL
        with patch('os.killpg', side_effect=PermissionError('recycled pid')) as killpg:
            self.cleanup_if_running(reaped)
        killpg.assert_not_called()
        reaped.wait.assert_not_called()

        running = Mock(pid=67890)
        running.poll.return_value = None
        with patch.object(sys.modules[__name__], 'cleanup') as mock_cleanup:
            self.cleanup_if_running(running)
        mock_cleanup.assert_called_once_with(67890)
        running.wait.assert_called_once_with(timeout=machine_wait(5))

    def test_observer_error_is_recorded_and_stops_owned_child(self):
        with tempfile.TemporaryDirectory() as directory:
            child = subprocess.Popen([sys.executable, '-c', 'import threading; threading.Event().wait()'], start_new_session=True)
            errors = []
            try:
                with patch('scripts.installed_smoke_section.identities', side_effect=PermissionError):
                    observe(child, threading.Event(), errors, Path(directory) / 'processes.jsonl')
                self.assertNotEqual(child.wait(timeout=machine_wait(5)), 0)
                self.assertEqual(errors, ['PermissionError'])
            finally:
                self.cleanup_if_running(child)

    @staticmethod
    def proc_start_time(pid):
        try:
            text = (Path('/proc') / str(pid) / 'stat').read_text()
        except (FileNotFoundError, ProcessLookupError):
            return None
        return text.rsplit(')', 1)[1].split()[19]

    def assert_descendant_terminated(
        self,
        pid,
        expected_pgid=None,
        expected_start=None,
        timeout=None,
        poll_interval=0.02,
        monotonic=time.monotonic,
        sleep=time.sleep,
    ):
        status = Path('/proc') / str(pid) / 'status'
        deadline = monotonic() + (machine_wait(2) if timeout is None else timeout)
        state_code = None
        while True:
            if expected_pgid is not None:
                try:
                    if os.getpgid(pid) != expected_pgid:
                        return
                except (ProcessLookupError, PermissionError):
                    return
            if expected_start is not None and self.proc_start_time(pid) != expected_start:
                return
            try:
                state = next(line for line in status.read_text().splitlines() if line.startswith('State:'))
            except (FileNotFoundError, ProcessLookupError):
                if expected_pgid is not None and expected_start is None and not Path('/proc').is_dir():
                    state_code = 'alive'
                else:
                    return
            else:
                state_code = state.split()[1]
                if state_code in {'X', 'Z'}:
                    return
            remaining = deadline - monotonic()
            if remaining <= 0:
                break
            sleep(min(poll_interval, remaining))
        self.assertIn(state_code, {'X', 'Z'})

    def test_descendant_status_check_handles_procfs_race(self):
        def fake_clock():
            now = [0.0]
            return (lambda: now[0]), (lambda dt: now.__setitem__(0, now[0] + dt))

        def stat_text(start):
            return f'12345 (python (3)) R {"0 " * 18}{start}\n'

        def proc_reader(stat_items, status_items):
            stat_iter = iter(stat_items)
            status_iter = iter(status_items)

            def read_text(path):
                item = next(stat_iter if path.name == 'stat' else status_iter)
                if isinstance(item, type) and issubclass(item, BaseException):
                    raise item()
                return item

            return read_text

        for gone in (FileNotFoundError, ProcessLookupError):
            with self.subTest(error=gone.__name__):
                with patch.object(Path, 'read_text', autospec=True, side_effect=gone) as read_text:
                    self.assert_descendant_terminated(12345, timeout=0)
                read_text.assert_called_once_with(Path('/proc/12345/status'))

        for name, stat_seq, status_seq in [
            ('already_zombie', [stat_text('42')], ['Name:\tpython3\nState:\tZ (zombie)\n']),
            ('do_exit_r_to_z', [stat_text('42'), stat_text('42')],
             ['Name:\tpython3\nState:\tR (running)\n', 'Name:\tpython3\nState:\tZ (zombie)\n']),
            ('do_exit_r_to_gone', [stat_text('42'), stat_text('42')],
             ['Name:\tpython3\nState:\tR (running)\n', FileNotFoundError]),
            ('do_exit_r_to_stat_gone', [stat_text('42'), FileNotFoundError],
             ['Name:\tpython3\nState:\tR (running)\n']),
            ('recycled_start_time', [stat_text('99')], ['Name:\tpython3\nState:\tR (running)\n']),
            ('do_exit_r_to_recycled_start', [stat_text('42'), stat_text('99')],
             ['Name:\tpython3\nState:\tR (running)\n', 'Name:\tpython3\nState:\tR (running)\n']),
        ]:
            with self.subTest(case=name):
                monotonic, sleep = fake_clock()
                with patch('os.getpgid', return_value=100), \
                     patch.object(Path, 'read_text', autospec=True, side_effect=proc_reader(stat_seq, status_seq)):
                    self.assert_descendant_terminated(
                        12345, expected_pgid=100, expected_start='42',
                        timeout=0.05, poll_interval=0.02, monotonic=monotonic, sleep=sleep,
                    )

        for name, pgid_effect in [
            ('recycled_pgid', [200]),
            ('pgid_gone', [ProcessLookupError]),
            ('pgid_eperm', [PermissionError]),
        ]:
            with self.subTest(case=name):
                with patch('os.getpgid', side_effect=pgid_effect), \
                     patch.object(Path, 'read_text', autospec=True,
                                  return_value='Name:\tpython3\nState:\tR (running)\n') as read_text:
                    self.assert_descendant_terminated(12345, expected_pgid=100, expected_start='42', timeout=0.05)
                read_text.assert_not_called()

        for state in ('S (sleeping)', 'R (running)'):
            with self.subTest(alive_state=state):
                monotonic, sleep = fake_clock()
                with patch('os.getpgid', return_value=100), \
                     patch.object(Path, 'read_text', autospec=True,
                                  side_effect=lambda p, s=state: stat_text('42') if p.name == 'stat' else f'Name:\tpython3\nState:\t{s}\n'):
                    with self.assertRaises(AssertionError):
                        self.assert_descendant_terminated(
                            12345, expected_pgid=100, expected_start='42',
                            timeout=0.05, poll_interval=0.02, monotonic=monotonic, sleep=sleep,
                        )
                self.assertGreaterEqual(monotonic(), 0.05)

        for name, pgid_effect, should_fail in [
            ('no_procfs_alive_then_gone', [100, ProcessLookupError], False),
            ('no_procfs_still_alive', lambda _pid: 100, True),
        ]:
            with self.subTest(case=name):
                monotonic, sleep = fake_clock()
                with patch('os.getpgid', side_effect=pgid_effect), \
                     patch.object(Path, 'is_dir', return_value=False), \
                     patch.object(Path, 'read_text', autospec=True, side_effect=FileNotFoundError):
                    if should_fail:
                        with self.assertRaises(AssertionError):
                            self.assert_descendant_terminated(
                                12345, expected_pgid=100, expected_start=None,
                                timeout=0.05, poll_interval=0.02, monotonic=monotonic, sleep=sleep,
                            )
                    else:
                        self.assert_descendant_terminated(
                            12345, expected_pgid=100, expected_start=None,
                            timeout=0.05, poll_interval=0.02, monotonic=monotonic, sleep=sleep,
                        )

    def test_cleanup_kills_term_resistant_owned_descendant(self):
        script = """
import os, signal, subprocess, sys
signal.signal(signal.SIGTERM, signal.SIG_IGN)
child = subprocess.Popen([sys.executable, '-c', 'import threading; threading.Event().wait()'])
print(child.pid, flush=True)
child.wait()
"""
        child = subprocess.Popen([sys.executable, '-c', script], stdout=subprocess.PIPE,
                                 text=True, start_new_session=True)
        try:
            descendant = int(child.stdout.readline())
            expected_start = self.proc_start_time(descendant)
            cleanup(child.pid)
            child.stdout.read()  # EOF waits for every inherited stdout owner to exit.
            self.assertEqual(child.wait(timeout=machine_wait(5)), -signal.SIGKILL)
            self.assert_descendant_terminated(descendant, expected_pgid=child.pid, expected_start=expected_start)
        finally:
            self.cleanup_if_running(child)
            child.stdout.close()


if __name__ == '__main__':
    unittest.main(defaultTest=InstalledSmokeTooling.__name__)
