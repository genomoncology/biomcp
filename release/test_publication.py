"""Publication contracts keep channel credentials behind production tag guards and check installs."""
import json
import hashlib
import io
import os
import re
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from release.test_wait import machine_wait


class Publication(unittest.TestCase):
    def test_every_channel_keeps_its_environment_and_dispatch_cannot_publish(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        for name in ['github', 'ghcr', 'pypi', 'homebrew', 'registry', 'latest']:
            job = workflow.split('\n  publish-' + name + ':\n', 1)[1]
            job = re.split(r'\n  [a-z-]+:\n', job, maxsplit=1)[0]
            environment = 'pypi' if name == 'pypi' else 'release-publication'
            self.assertRegex(job, rf'(?m)^    environment: {environment}$')
            if name == 'pypi':
                self.assertIn('needs: [candidate, stage, staged-homebrew, staged-payload, publish-ghcr, publish-github]', job)
                self.assertIn('id-token: write', job)
                self.assertEqual(job.count('attestations: true'), 2)
                self.assertLess(job.index('packages-dir: pypi/'), job.index('packages-dir: pypi-python/'))
            self.assertIn("github.event_name == 'push' && github.repository == 'genomoncology/biomcp') || inputs.rehearsal", job)
            self.assertIn('if: inputs.rehearsal', job)
            for step in job.split('      - name: ')[1:]:
                if 'Report the rehearsal boundary' not in step:
                    self.assertIn("if: github.event_name == 'push' && github.repository == 'genomoncology/biomcp'", step)
        self.assertIn('attestations: true', workflow)
        self.assertIn('subject-digest: ${{ steps.image.outputs.digest }}', workflow)
        self.assertIn('push-to-registry: true', workflow)
        self.assertIn('make fmt lint test docs-check', workflow)
        post = workflow.split('\n  post-publish:\n')[1]
        self.assertIn("if: (github.event_name == 'push' && github.repository == 'genomoncology/biomcp') || inputs.rehearsal", post)
        self.assertIn("if: github.event_name == 'push' && github.repository == 'genomoncology/biomcp'", post)
        self.assertIn('if: inputs.rehearsal', post)
        for channel in ['pypi', 'biomcp-python', 'ghcr', 'homebrew', 'installer', 'registry']:
            self.assertIn('channel: ' + channel, post)
        # biomcp.org serves the installer; the release checks it but never commits it.
        self.assertNotIn('publish-installer', workflow)
        self.assertNotIn('gh-pages', workflow)
        for channel in ['pypi', 'ghcr', 'homebrew', 'registry']:
            self.assertIn('publish-' + channel, post)

    def test_published_registry_record_names_the_package_and_the_hosted_service(self):
        from release.published import registry
        record = json.loads(Path('server.json').read_text())
        record['version'] = record['packages'][0]['version'] = '1.0.1'
        without_remote = {key: value for key, value in record.items() if key != 'remotes'}
        with patch('release.published.pypi', return_value=['biomcp']) as install, \
                patch('release.published.fetch') as fetched:
            fetched.return_value = json.dumps({'server': without_remote})
            with self.assertRaisesRegex(ValueError, 'hosted service differs'):
                registry(Path('.'), '1.0.1')
            install.assert_not_called()
            fetched.return_value = json.dumps({'server': record})
            self.assertEqual(registry(Path('.'), '1.0.1'), ['biomcp'])

    def test_pypi_selection_requires_both_versions_and_separates_uploads(self):
        from contextlib import chdir
        from release.publication import wheels
        from release.workflow import PLATFORMS
        with tempfile.TemporaryDirectory() as directory, chdir(directory):
            staged = Path('staged')
            staged.mkdir()
            native = {f"biomcp_cli-1.0.0-py3-none-{row['platform']}.whl" for row in PLATFORMS}
            for name in native:
                (staged / name).touch()
            old = staged / 'biomcp_python-0.7.3-py3-none-any.whl'
            old.touch()
            with self.assertRaisesRegex(ValueError, 'matching biomcp-python'):
                wheels(staged, '1.0.0')
            package = old.rename(staged / 'biomcp_python-1.0.0-py3-none-any.whl')
            wheels(staged, '1.0.0')
            self.assertEqual({p.name for p in Path('pypi').iterdir()}, native)
            self.assertEqual([p.name for p in Path('pypi-python').iterdir()], [package.name])

    def test_publication_command_refuses_unapproved_repository_event_or_source(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'candidate.json').write_text(json.dumps({'version': '1.0.0', 'revision': 'a' * 40}))
            base = {**os.environ, 'GITHUB_REPOSITORY': 'genomoncology/biomcp',
                    'GITHUB_EVENT_NAME': 'push', 'GITHUB_REF': 'refs/tags/v1.0.0', 'GITHUB_SHA': 'a' * 40}
            for name, value in [('GITHUB_REPOSITORY', 'example/scratch'), ('GITHUB_EVENT_NAME', 'workflow_dispatch'),
                                ('GITHUB_REF', 'refs/heads/main'), ('GITHUB_SHA', 'b' * 40)]:
                result = subprocess.run([sys.executable, 'release/publication.py', 'wheels', '--staged', str(root)],
                                        env={**base, name: value}, capture_output=True, text=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('publication identity', result.stderr)

    def test_container_publication_never_re_points_a_published_version(self):
        # A fake docker keeps a registry in a state file: pushes add tags, and imagetools reads them.
        program = r'''import hashlib, json, os, sys
path = os.environ['DOCKER_STATE']
state = json.load(open(path))
args = sys.argv[1:]
state['calls'].append(args)
def digest(text):
    return 'sha256:' + hashlib.sha256(text.encode()).hexdigest()
def save():
    json.dump(state, open(path, 'w'))
registry = state['registry']
if args[:2] == ['image', 'inspect']:
    print(state['local'][args[-1].split(':')[1]])
elif args[0] == 'tag':
    state['tags'][args[2]] = state['local'][args[1].split(':')[1]]
elif args[0] == 'push':
    config = state['tags'][args[1]]
    entry = {'digest': digest('manifest ' + config), 'raw': {'config': {'digest': config}}}
    registry[args[1]] = registry[args[1].rsplit(':', 1)[0] + '@' + entry['digest']] = entry
elif args[:2] == ['manifest', 'create']:
    state['index'] = args[3:]
elif args[:2] == ['manifest', 'push']:
    manifests = [{'digest': registry[name]['digest'], 'platform': {'architecture': name.rsplit('-', 1)[1]}}
                 for name in state['index']]
    registry[args[2]] = {'digest': digest(json.dumps(manifests)), 'raw': {'manifests': manifests}}
    print(registry[args[2]]['digest'])
elif args[:3] == ['buildx', 'imagetools', 'inspect']:
    entry = registry.get(args[3])
    if entry is None:
        save()
        sys.exit('ERROR: ' + args[3] + ': not found')
    if state.get('unreadable'):
        save()
        sys.exit('ERROR: denied')
    print(json.dumps({'digest': entry['digest']} if '--format' in args else entry['raw']))
save()
'''
        image = 'ghcr.io/genomoncology/biomcp:1.0.0'
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            staged = root / 'staged'
            staged.mkdir()
            (staged / 'candidate.json').write_text(json.dumps({'version': '1.0.0', 'revision': 'a' * 40}))
            tools = root / 'tools'
            tools.mkdir()
            (tools / 'docker').write_text('#!' + sys.executable + '\n' + program)
            (tools / 'docker').chmod(0o700)
            state = root / 'state.json'
            env = {**os.environ, 'PATH': str(tools) + os.pathsep + os.defpath, 'DOCKER_STATE': str(state),
                   'GITHUB_REPOSITORY': 'genomoncology/biomcp', 'GITHUB_EVENT_NAME': 'push',
                   'GITHUB_REF': 'refs/tags/v1.0.0', 'GITHUB_SHA': 'a' * 40}
            first = {'amd64': 'sha256:' + '1' * 64, 'arm64': 'sha256:' + '2' * 64}

            def publish(local, registry, unreadable=False):
                state.write_text(json.dumps({'local': local, 'registry': registry, 'tags': {},
                                             'calls': [], 'unreadable': unreadable}))
                result = subprocess.run([sys.executable, 'release/publication.py', 'ghcr', '--staged', str(staged)],
                                        env=env, capture_output=True, text=True, timeout=machine_wait(30))
                after = json.loads(state.read_text())
                pushes = [call for call in after['calls'] if call[0] == 'push' or call[:2] == ['manifest', 'push']]
                return result, after['registry'], pushes

            result, published, pushes = publish(first, {})
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(len(pushes), 3)
            digest = published[image]['digest']
            self.assertEqual(result.stdout, 'digest=' + digest + '\n')

            # A rerun of the same staged images reuses the published digest and pushes nothing.
            result, after, pushes = publish(first, published)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual((result.stdout, pushes, after), ('digest=' + digest + '\n', [], published))

            changed = {**first, 'arm64': 'sha256:' + '3' * 64}
            for name, registry, unreadable in [
                    ('different images under the version', published, False),
                    ('different image under one architecture tag',
                     {key: value for key, value in published.items() if key != image}, False),
                    # The absent amd64 tag must not be pushed before the arm64 refusal.
                    ('different image under a later architecture tag',
                     {key: value for key, value in published.items() if key not in (image, image + '-amd64')},
                     False),
                    ('registry unreadable', published, True)]:
                with self.subTest(name):
                    result, after, pushes = publish(changed, registry, unreadable)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn('denied' if unreadable else 'never re-points a version tag', result.stderr)
                    self.assertEqual((pushes, after), ([], registry))

    def test_installer_bytes_compare_a_served_file_with_the_staged_file(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'site').mkdir()
            (root / 'staged').mkdir()
            (root / 'staged/install.sh').write_bytes(b'#!/bin/sh\necho staged\n')
            command = [sys.executable, 'release/published.py', 'installer-bytes', '--version', '1.0.0',
                       '--served', str(root / 'site'), '--artifacts', str(root / 'staged')]
            (root / 'site/install.sh').write_bytes(b'#!/bin/sh\necho staged\n')
            result = subprocess.run(command, capture_output=True, text=True, timeout=machine_wait(30))
            self.assertEqual(result.returncode, 0, result.stderr)
            (root / 'site/install.sh').write_bytes(b'#!/bin/sh\necho changed\n')
            result = subprocess.run(command, capture_output=True, text=True, timeout=machine_wait(30))
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('differs from the staged install.sh', result.stderr)

    def test_pre_tag_check_reports_both_installer_hashes_on_mismatch(self):
        from release.local_server import server
        from release.smoke import environment
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            site = root / 'site'
            site.mkdir()
            candidate = root / 'install.sh'
            expected = b'#!/bin/sh\nexit 99\n'
            candidate.write_bytes(expected)
            with server(site) as base:
                command = [sys.executable, 'release/check_installer.py', str(candidate),
                           '--url', base + '/install.sh']
                for served in (expected, expected.replace(b'\n', b'\r\n')):
                    with self.subTest(served=served):
                        (site / 'install.sh').write_bytes(served)
                        result = subprocess.run(command, env=environment(root), capture_output=True, text=True, timeout=machine_wait(30))
                        if served == expected:
                            self.assertEqual(result.returncode, 0, result.stderr)
                        else:
                            self.assertNotEqual(result.returncode, 0)
                            self.assertIn('served SHA-256 ' + hashlib.sha256(served).hexdigest(), result.stderr)
                            self.assertIn('candidate SHA-256 ' + hashlib.sha256(expected).hexdigest(), result.stderr)

    def test_public_installer_stops_before_running_different_bytes(self):
        from release.published import installer
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'install.sh').write_bytes(b'#!/bin/sh\necho staged\n')
            with patch('release.published.fetch', return_value=b'#!/bin/sh\necho changed\n') as fetched, \
                    patch('release.published.time.sleep'), patch('release.published.subprocess.run') as ran:
                with self.assertRaisesRegex(ValueError, 'differs from the staged'):
                    installer(root / 'run', '1.0.0', root)
            self.assertEqual(fetched.call_count, 12)
            ran.assert_not_called()

    def test_publisher_install_verifies_checksum_and_signature_before_writing_executable(self):
        from release.toolchain import install_mcp_publisher
        archive = io.BytesIO()
        with tarfile.open(fileobj=archive, mode='w:gz') as package:
            entry = tarfile.TarInfo('mcp-publisher')
            entry.size = 9
            package.addfile(entry, io.BytesIO(b'publisher'))
        data = archive.getvalue()
        pins = {'mcp-publisher': {'version': 'v1.8.1', 'archives': {
            'linux_amd64': hashlib.sha256(data).hexdigest()}}}
        for defect in ['checksum', 'signature', 'none']:
            with self.subTest(defect=defect), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                def download(url, timeout):
                    return io.BytesIO(b'wrong' if defect == 'checksum' else data)
                def verify(command, check):
                    self.assertEqual(command[:2], ['cosign', 'verify-blob'])
                    self.assertIn('--certificate-identity', command)
                    self.assertIn('https://github.com/modelcontextprotocol/registry/.github/workflows/release.yml@refs/tags/v1.8.1', command)
                    if defect == 'signature':
                        raise subprocess.CalledProcessError(1, command)
                with patch('release.toolchain.manifest', return_value=pins), patch('release.toolchain.platform.system', return_value='Linux'), patch('release.toolchain.platform.machine', return_value='x86_64'), patch('release.toolchain.Path.home', return_value=root), patch('release.toolchain.urllib.request.urlopen', side_effect=download), patch('release.toolchain.subprocess.run', side_effect=verify) as verifier, patch.dict(os.environ, {'GITHUB_PATH': str(root / 'path')}):
                    if defect == 'none':
                        install_mcp_publisher()
                        self.assertEqual((root / '.local/bin/mcp-publisher').read_bytes(), b'publisher')
                        self.assertEqual((root / 'path').read_text(), str(root / '.local/bin') + '\n')
                    else:
                        with self.assertRaises((ValueError, subprocess.CalledProcessError)):
                            install_mcp_publisher()
                        self.assertFalse((root / '.local/bin/mcp-publisher').exists())
                    self.assertEqual(verifier.call_count, 0 if defect == 'checksum' else 1)

    def test_version_checker_rejects_successful_wrong_version(self):
        from release.published import check_version
        for output in ['biomcp 0.9.3\n', 'biomcp 1.0.0\nextra\n', '']:
            with self.assertRaises(ValueError):
                check_version(output, '1.0.0')
        check_version('biomcp 1.0.0\n', '1.0.0')


if __name__ == '__main__':
    unittest.main()
