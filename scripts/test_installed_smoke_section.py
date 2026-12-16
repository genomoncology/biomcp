"""Outside-in checks for source binding and owned smoke-process cleanup."""
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import threading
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

    def assert_descendant_terminated(self, pid):
        status = Path('/proc') / str(pid) / 'status'
        try:
            state = next(line for line in status.read_text().splitlines() if line.startswith('State:'))
        except (FileNotFoundError, ProcessLookupError):
            return
        self.assertIn(state.split()[1], {'X', 'Z'})

    def test_descendant_status_check_handles_procfs_race(self):
        for gone in (FileNotFoundError, ProcessLookupError):
            with self.subTest(error=gone.__name__):
                with patch.object(Path, 'read_text', autospec=True, side_effect=gone) as read_text:
                    self.assert_descendant_terminated(12345)
                read_text.assert_called_once_with(Path('/proc/12345/status'))
        with patch.object(Path, 'read_text', autospec=True, return_value='Name:\tpython3\nState:\tZ (zombie)\n'):
            self.assert_descendant_terminated(12345)
        with patch.object(Path, 'read_text', autospec=True, return_value='Name:\tpython3\nState:\tS (sleeping)\n'):
            with self.assertRaises(AssertionError):
                self.assert_descendant_terminated(12345)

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
            cleanup(child.pid)
            child.stdout.read()  # EOF waits for every inherited stdout owner to exit.
            self.assertEqual(child.wait(timeout=machine_wait(5)), -signal.SIGKILL)
            self.assert_descendant_terminated(descendant)
        finally:
            self.cleanup_if_running(child)
            child.stdout.close()


if __name__ == '__main__':
    unittest.main(defaultTest=InstalledSmokeTooling.__name__)
