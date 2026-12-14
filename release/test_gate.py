"""The install gate runs literal CLI checks against installed candidate bytes."""
import hashlib
import json
import os
import shutil
from pathlib import Path
import subprocess
import sys
import tempfile
import tarfile
import unittest
import zipfile

from release.test_licenses import write_payloads

from release.artifacts import binary_archive, platform_tag, wheel

from release.test_wait import machine_wait


CANDIDATE = r'''import json, os, pathlib, sys
args = sys.argv[1:]
help_reply = {'result': {'commands': ['get']}}
with open(LOG, 'a') as stream:
    stream.write(json.dumps({'binary': sys.argv[0], 'args': args}) + '\n')
if args[0] in ('version', 'health'):
    assert 'ONCOKB_API_KEY' not in os.environ
    config = pathlib.Path(os.environ['APPDATA']) / 'biomcp/config.json'
    if pathlib.Path(sys.argv[0]).parent.name.startswith('.biomcp-install.'):
        assert args == ['version']
        assert not config.exists()
    else:
        disabled = json.loads(config.read_text())['disable_sources']
        assert disabled[:3] == ['open', 'noncommercial', 'licensed']
    assert pathlib.Path.cwd() != pathlib.Path(LOG).parent
    if args[0] == FAIL:
        sys.exit(7)
    if args == ['version']:
        print('biomcp 1.0.0')
    elif args == ['version', '--verbose']:
        print('biomcp 1.0.0\nCommit: ' + ('b' if FAIL == 'commit' else 'a') * 40 + '\nTarget: fixture')
    elif args == ['health', '--offline']:
        cache = pathlib.Path(os.environ['XDG_CACHE_HOME'])
        cache.mkdir(parents=True, exist_ok=True)
        (cache / 'reply.sqlite').touch()
        print(json.dumps({'status': 'complete', 'result': {'sources': [
            {'source': 'synthetic', 'disabled': 'synthetic' in disabled, 'state': 'skipped',
             'reason': 'disabled' if 'synthetic' in disabled else 'offline'}]}}))
    else:
        sys.exit('unexpected CLI arguments')
elif args[0] == 'schema':
    print(json.dumps({'$id': args[1]}))
elif args[0] == 'help':
    print(json.dumps(help_reply))
elif args == ['serve']:
    cache = pathlib.Path(os.environ['XDG_CACHE_HOME'])
    cache.mkdir(parents=True, exist_ok=True)
    (cache / 'reply.sqlite').touch()
    for frame in sys.stdin:
        value = json.loads(frame)
        if 'id' not in value:
            continue
        replies = {
            'initialize': {'serverInfo': {'version': '1.0.0'}},
            'tools/list': {'tools': [{'name': 'biomcp'}]},
            'tools/call': {'isError': False, 'structuredContent': help_reply,
                           'content': [{'type': 'text', 'text': json.dumps(help_reply)}]},
        }
        result = replies[value['method']]
        print(json.dumps({'jsonrpc': '2.0', 'id': value['id'], 'result': result}))
else:
    sys.exit('provider path is forbidden in this fixture')
'''


class TimeoutConfiguration(unittest.TestCase):
    def test_configured_guards_require_positive_finite_seconds(self):
        for module, variable, constant in [
            ('release.smoke', 'BIOMCP_SUITE_TIMEOUT_FLOOR_SECONDS', 'SUITE_TIMEOUT_FLOOR_SECONDS'),
            ('release.smoke', 'BIOMCP_SUITE_TIMEOUT_MULTIPLE', 'SUITE_TIMEOUT_MULTIPLE'),
            ('release.smoke', 'BIOMCP_SUITE_TIMEOUT_CEILING_SECONDS', 'SUITE_TIMEOUT_CEILING_SECONDS'),
            ('release.test_smoke', 'BIOMCP_INSTALLED_SMOKE_HANG_GUARD_SECONDS', 'INSTALLED_SMOKE_HANG_GUARD_SECONDS'),
        ]:
            script = f'from {module} import {constant}; assert {constant} == 0.1'
            for value in ('0', '-1', 'nan', 'inf', '-inf', 'invalid', '0.1'):
                with self.subTest(variable=variable, value=value):
                    env = dict(os.environ, **{variable: value})
                    result = subprocess.run([sys.executable, '-c', script], env=env,
                                            capture_output=True, text=True, timeout=machine_wait(15))
                    if value == '0.1':
                        self.assertEqual(result.returncode, 0, result.stderr)
                    else:
                        self.assertNotEqual(result.returncode, 0)
                        self.assertIn(f'{variable} must be a positive finite number', result.stderr)


@unittest.skipIf(os.name == 'nt', 'synthetic executables use POSIX shebangs')
class InstalledCli(unittest.TestCase):
    def test_suite_limit_allows_runner_slowdown(self):
        from unittest.mock import patch
        from release.smoke import case_suite, later_suite_timeout
        summary = 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch('release.smoke.SUITE_TIMEOUT_FLOOR_SECONDS', 60), patch(
                    'release.smoke.SUITE_TIMEOUT_MULTIPLE', 3), patch(
                    'release.smoke.SUITE_TIMEOUT_CEILING_SECONDS', 2400):
                self.assertEqual(later_suite_timeout(0), 60)
                self.assertEqual(later_suite_timeout(400), 1200)
                self.assertEqual(later_suite_timeout(2000), 2400)
                for elapsed, limit, workers in [(400, None, '4'), (640, 1200, '1')]:
                    def complete(command, *, timeout, **kwargs):
                        if timeout is not None and elapsed > timeout:
                            raise subprocess.TimeoutExpired(command, timeout)
                        return subprocess.CompletedProcess(command, 0, summary, '')
                    with patch('release.smoke.subprocess.run', side_effect=complete) as run, patch(
                            'release.smoke.time.monotonic', side_effect=[0, elapsed]), patch.dict(
                            'os.environ', BIOMCP_JOB_WORKERS=workers):
                        completed = case_suite(['runner'], None, root, root, limit)
                    self.assertEqual(completed['elapsed_seconds'], elapsed)
                    run.assert_called_once_with(['runner', '--test-threads', '1' if workers == '1' else '2'], env=None,
                                                cwd=root, capture_output=True, text=True, timeout=limit)

    def test_suite_limit_stops_real_hung_child(self):
        script = """
from pathlib import Path
import sys
from release.smoke import case_suite
root = Path(sys.argv[1])
try:
    case_suite([sys.executable, '-c', 'import threading; threading.Event().wait()'],
               None, root, root, 0.1)
except ValueError as error:
    assert 'did not finish within the' in str(error), error
else:
    raise AssertionError('hung suite passed')
"""
        with tempfile.TemporaryDirectory() as directory:
            result = subprocess.run([sys.executable, '-c', script, directory],
                                    capture_output=True, text=True, timeout=machine_wait(60))
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_archive_bootstrap_preserves_tooling_and_product_identity(self):
        source_root = Path(__file__).resolve().parents[1]
        tooling = subprocess.check_output(['git', 'rev-parse', '--verify', 'HEAD^{commit}'],
                                          cwd=source_root, text=True).strip()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / 'source'
            source.mkdir()
            archive = root / 'source.tar'
            with archive.open('wb') as stream:
                subprocess.run(['git', 'archive', tooling], cwd=source_root, stdout=stream, check=True)
            with tarfile.open(archive) as package:
                package.extractall(source, filter='data')
            self.assertFalse((source / '.git').exists())
            output = root / 'candidate'
            output.mkdir()
            log = root / 'candidate-calls.jsonl'
            binary = root / 'biomcp'
            binary.write_text(f'#!{sys.executable}\nLOG = {str(log)!r}\nFAIL = ""\n' + CANDIDATE)
            binary.chmod(0o755)
            record = {'distribution': 'biomcp-cli', 'version': '1.0.0', 'platform': platform_tag(False),
                      'profile': 'release', 'cargo_profile': {'debug_assertions': False, 'opt_level': '3'},
                      'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(), 'revision': 'a' * 40}
            self.assertNotEqual(record['revision'], tooling)
            write_payloads(output)
            wheel(output, binary, record)
            (output / 'release.json').write_text(json.dumps(record))
            env = dict(os.environ)
            for name in ('BIOMCP_BUILD_REVISION', 'GIT_DIR', 'GIT_WORK_TREE'):
                env.pop(name, None)
            actual_build = os.environ.get('BIOMCP_TEST_ARCHIVE_BOOTSTRAP') == '1'
            cargo_log = root / 'cargo-calls'
            if not actual_build:
                cargo = root / 'cargo'
                cargo.write_text(f'#!{sys.executable}\nimport json, os, sys\n'
                                 f'open({str(cargo_log)!r}, "a").write("called\\n")\n'
                                 f'assert os.environ.get("BIOMCP_BUILD_REVISION") == {tooling!r}\n'
                                 'if sys.argv[1:3] == ["vendor", "--locked"]: sys.exit(0)\n'
                                 f'print(json.dumps({{"reason": "compiler-artifact", "target": '
                                 f'{{"name": sys.argv[sys.argv.index("--test") + 1]}}, '
                                 f'"executable": {str(binary)!r}}}))\n')
                cargo.chmod(0o755)
                env['PATH'] = str(root) + os.pathsep + env['PATH']
            scratch = root / 'proof'
            command = [sys.executable, 'release/gate.py', '--prepare-only',
                       '--artifacts', str(output), '--scratch', str(scratch)]
            for invalid in (None, 'unknown', 'b' * 39):
                rejected = dict(env)
                if invalid is not None:
                    rejected['BIOMCP_BUILD_REVISION'] = invalid
                result = subprocess.run(command, cwd=source, env=rejected,
                                        capture_output=True, text=True)
                self.assertNotEqual(result.returncode, 0, 'archive accepted missing or malformed identity')
                self.assertIn('not a git repository' if invalid is None else
                              'source revision must be a full Git commit', result.stderr)
                self.assertFalse(cargo_log.exists(), 'invalid identity reached Cargo')
            env['BIOMCP_BUILD_REVISION'] = tooling
            result = subprocess.run(command, cwd=source, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            bootstrap = json.loads((scratch / 'bootstrap.json').read_text())
            self.assertEqual(bootstrap['tooling_revision'], tooling)
            self.assertEqual(bootstrap['product_revision'], record['revision'])
            self.assertEqual(bootstrap['python'], sys.executable)
            if actual_build:
                # The copied runners and helpers must stand on their own.
                shutil.rmtree(source)
                from release.smoke import environment
                for name, selection in [('case-runner', ['--list']), ('tool-runner', ['--proofs', '--list'])]:
                    listed = subprocess.run([str(scratch / name), *selection], cwd=scratch,
                                            env={**environment(scratch),
                                                 'BIOMCP_TEST_FIXTURES': str(scratch / 'fixtures')},
                                            capture_output=True, text=True)
                    self.assertEqual(listed.returncode, 0, listed.stdout + listed.stderr)
                    self.assertTrue(listed.stdout.strip())
                installed = subprocess.run([sys.executable, '-c',
                    'from pathlib import Path; import sys; '
                    'from release.artifacts import candidate_record; '
                    'from release.gate import install_wheel, cli_checks; '
                    'output=Path(sys.argv[1]); root=Path(sys.argv[2]); '
                    'record=candidate_record(output, sys.argv[3]); '
                    'binary=install_wheel(next(output.glob("*.whl")), root / "venv", root, sys.executable); '
                    'assert len(cli_checks(binary, record)) == 3',
                    str(output), str(root), record['revision']],
                    cwd=scratch / 'tools', env=env, capture_output=True, text=True)
                self.assertEqual(installed.returncode, 0, installed.stdout + installed.stderr)
                print(json.dumps({'bootstrap_walk': 'pass', **bootstrap,
                                  'installed_cases': 'not-run', 'candidate': 'synthetic-local-bootstrap'}))

    def test_installed_cli_rows_bind_results_and_fail_on_cli_exit(self):
        for fail in ('', 'version', 'health', 'commit', 'LICENSE', 'THIRD-PARTY-NOTICES.txt', 'unexpected'):
            with self.subTest(fail=fail), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                output = root / 'dist'
                output.mkdir()
                log = root / 'executed.jsonl'
                binary = root / 'biomcp'
                binary.write_text(f'#!{sys.executable}\nLOG = {str(log)!r}\nFAIL = {fail!r}\n' + CANDIDATE)
                binary.chmod(0o755)
                record = {'distribution': 'biomcp-cli', 'version': '1.0.0', 'platform': platform_tag(False),
                          'profile': 'release', 'cargo_profile': {'debug_assertions': False, 'opt_level': '3'},
                          'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(), 'revision': 'a' * 40}
                write_payloads(output)
                wheel(output, binary, record)
                binary_archive(output, binary, record['platform'])
                manifest = {'name': 'biomcp', 'version': '1.0.0', 'tools': [{'name': 'biomcp'}],
                            'server': {'entry_point': 'server/biomcp', 'mcp_config': {'command': '${__dirname}/server/biomcp', 'args': ['serve']}}}
                with zipfile.ZipFile(output / 'synthetic.mcpb', 'w') as bundle:
                    bundle.writestr('manifest.json', json.dumps(manifest))
                    bundle.writestr('server/biomcp', binary.read_bytes())
                    for name in ('LICENSE', 'THIRD-PARTY-NOTICES.txt'):
                        if fail != name:
                            bundle.writestr(name, (output / name).read_bytes())
                    if fail == 'unexpected':
                        bundle.writestr('unexpected.txt', 'unexpected')
                registry = {'name': 'io.github.genomoncology/biomcp', 'version': '1.0.0', 'packages': [
                    {'registryType': 'pypi', 'identifier': 'biomcp-cli', 'version': '1.0.0', 'transport': {'type': 'stdio'},
                     'packageArguments': [{'type': 'positional', 'value': 'serve'}]}]}
                (output / 'server.json').write_text(json.dumps(registry))
                scratch = root / 'install'
                (scratch / 'fixtures').mkdir(parents=True)
                selected_python = root / 'selected-python.exe'
                selected_python.write_text(f'#!{sys.executable}\nimport os, sys\nos.execv({sys.executable!r}, [{sys.executable!r}, *sys.argv[1:]])\n')
                selected_python.chmod(0o755)
                runner = scratch / 'case-runner'
                handoff = (f'import os, subprocess\nselected = os.environ.get("BIOMCP_TEST_PYTHON")\n'
                           f'assert selected == {str(selected_python)!r}, selected\n'
                           'subprocess.run([selected, "-c", "pass"], check=True)\n' if not fail else '')
                runner.write_text(f'#!{sys.executable}\n' + handoff + 'print("test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out")\n')
                runner.chmod(0o755)
                tool = runner.with_name("tool-runner")
                tool.write_text(runner.read_text())
                tool.chmod(0o755)
                env = {**os.environ, 'ONCOKB_API_KEY': 'synthetic-must-not-inherit'}
                # Homebrew has separate installation proof; this fixture uses the shared gate on five channels.
                if 'BIOMCP_JOB_WORKERS' in env:
                    env['BIOMCP_TEST_FIRST_OPENS'] = env['BIOMCP_JOB_WORKERS']
                env['PATH'] = os.defpath
                result = subprocess.run([sys.executable, 'release/gate.py', '--prepared', '--artifacts', str(output),
                                         '--scratch', str(scratch), '--python', str(selected_python)], env=env,
                                        capture_output=True, text=True, timeout=machine_wait(120))
                if fail:
                    self.assertNotEqual(result.returncode, 0)
                    message = ('unexpected desktop bundle members' if fail in ('LICENSE', 'THIRD-PARTY-NOTICES.txt', 'unexpected')
                               else 'installed CLI commit differs' if fail == 'commit' else 'installed CLI command failed')
                    self.assertIn(message, result.stderr)
                    continue
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                rows = json.loads((scratch / 'report.json').read_text())
                cli = [row for row in rows if 'command' in row]
                self.assertEqual(len(cli), 15)
                executed = [json.loads(line) for line in log.read_text().splitlines()]
                staged = [call for call in executed if Path(call['binary']).parent.name.startswith('.biomcp-install.')]
                self.assertEqual([call['args'] for call in staged], [['version']])
                self.assertEqual(Path(staged[0]['binary']).parent.parent, (scratch / 'download-installer-bin').resolve())
                for artifact in ('wheel', 'desktop-extension', 'mcp-registry', 'install-script', 'download-install-script'):
                    selected = [row for row in cli if row['artifact'] == artifact]
                    self.assertEqual([row['command'] for row in selected], [['version'], ['version', '--verbose'], ['health', '--offline']])
                    self.assertEqual(selected[0]['output'], 'biomcp 1.0.0\n')
                    self.assertEqual(selected[2]['output']['result']['sources'][0]['reason'], 'disabled')
                    for row in selected:
                        self.assertEqual(row['revision'], record['revision'])
                        self.assertEqual(row['binary_sha256'], record['binary_sha256'])
                        self.assertEqual(row['platform'], record['platform'])
                        self.assertEqual(row['result'], 'pass')
                        self.assertTrue(any(call['args'] == row['command'] and call['binary'] != str(binary) for call in executed))
                suites = [row for row in rows if row.get('result') == 'pass' and 'checks' in row]
                self.assertTrue(suites)
                self.assertTrue(all('all-cases-and-trials' in row['checks'] for row in suites))
                self.assertTrue(all(row['trials'] == 2 for row in suites))



if __name__ == '__main__':
    unittest.main()
