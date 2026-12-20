"""Hosted release contracts preserve candidate checks and truthful summaries."""
import ast
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from release import gate, smoke
from release.test_wait import machine_wait
from release.workflow import PLATFORMS

ROOT = Path(__file__).resolve().parents[1]


class HostedWorkflow(unittest.TestCase):
    def test_native_gate_names_actual_tooling_after_retaining_the_producer(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        qualify = workflow.split('\n  qualify:\n')[1].split('\n  source-checks:\n')[0]
        producer = qualify.index('python release/artifacts.py build --revision "$GITHUB_SHA" --output dist')
        retained = qualify.index('name: producer-${{ matrix.platform }}')
        gate = qualify.index('python release/gate.py --artifacts dist')
        self.assertLess(producer, retained)
        self.assertLess(retained, gate)
        step, = [step for step in qualify.split('\n      - ')
                 if 'python release/gate.py --artifacts dist' in step]
        self.assertIn('BIOMCP_BUILD_REVISION: ${{ github.sha }}', step)
        self.assertIn('INSTALLED_SCOPE: ${{ matrix.installed_scope }}', step)
        self.assertIn('--installed-scope "$INSTALLED_SCOPE"', step)
        self.assertIn('r.get("installed_scope") == os.environ["INSTALLED_SCOPE"]', step)
        self.assertIn('r["artifact"] == "homebrew-formula" and r["result"] == "pass"', step)
        linux_step, = [step for step in qualify.split('\n      - ')
                       if 'run: make release-linux' in step]
        self.assertIn('BIOMCP_BUILD_REVISION: ${{ github.sha }}', linux_step)
        linux_verify, = [step for step in qualify.split('\n      - ')
                         if 'name: Verify Linux install report scope' in step]
        self.assertIn('INSTALLED_SCOPE: ${{ matrix.installed_scope }}', linux_verify)
        self.assertIn('test "$INSTALLED_SCOPE" = full', linux_verify)
        self.assertIn('r.get("installed_scope") == os.environ["INSTALLED_SCOPE"]', linux_verify)
        self.assertNotIn('BIOMCP_BUILD_REVISION: ${{ github.sha }}', qualify[:retained])
        linux = Path('release/linux.sh').read_text()
        self.assertIn('BIOMCP_BUILD_REVISION="$BIOMCP_TOOLING_REVISION" python release/gate.py', linux)
        self.assertIn('--installed-scope full', linux)
        self.assertIn('export BIOMCP_EVIDENCE_DIR=/output/fixture-evidence', linux)

    def test_qualify_scope_split_keeps_linux_and_apple_arm_full_and_preserves_os_checks(self):
        scopes = {(row['os'], row['platform']): row['installed_scope'] for row in PLATFORMS}
        self.assertEqual(scopes[('ubuntu-24.04', 'manylinux_2_28_x86_64')], 'full')
        self.assertEqual(scopes[('ubuntu-24.04-arm', 'manylinux_2_28_aarch64')], 'full')
        self.assertEqual(scopes[('macos-15', 'macosx_11_0_arm64')], 'full')
        self.assertEqual(scopes[('macos-15-intel', 'macosx_11_0_x86_64')], 'os-smoke')
        self.assertEqual(scopes[('windows-2022', 'win_amd64')], 'os-smoke')
        # Windows CRT check and macOS Homebrew enforcement remain unconditional across scopes.
        gate_source = (ROOT / 'release/gate.py').read_text()
        self.assertIn('check_runtime(native.read_bytes(), record["platform"])', gate_source)
        self.assertIn('if sys.platform == "darwin":\n            raise ValueError("Homebrew is required on macOS")',
                      gate_source)

    def test_selected_main_section_qualifies_only_its_product_sources(self):
        workflow = Path('.github/workflows/recover-section.yml').read_text()
        self.assertIn('PRODUCT_REVISION: ${{ inputs.main_revision }}', workflow)
        self.assertIn('PRODUCT_TREE: ${{ inputs.main_tree }}', workflow)
        self.assertNotIn('1bb97e64', workflow)
        gate, = [step for step in workflow.split('\n      - ')
                 if 'python release/gate.py --artifacts' in step]
        self.assertIn('working-directory: product', gate)
        self.assertIn('BIOMCP_BUILD_REVISION: ${{ env.PRODUCT_REVISION }}', gate)
        self.assertIn('--artifacts dist', gate)
        linux, = [step for step in workflow.split('\n      - ')
                  if 'sh release/linux.sh' in step]
        self.assertIn('BIOMCP_TOOLING_REVISION: ${{ env.PRODUCT_REVISION }}', linux)
        self.assertIn('BIOMCP_RELEASE_TOOLING_SOURCE="$GITHUB_WORKSPACE/product"', linux)
        self.assertLess(workflow.index('name: producer-${{ inputs.section }}'),
                        workflow.index('python release/gate.py --artifacts'))
        self.assertNotIn('original_run', Path('release/section.py').read_text())

    def test_native_sections_keep_room_above_the_slowest_platform(self):
        # Intel Mac qualified at 119m44s, and all five platforms share these jobs.
        qualify = Path('.github/workflows/release.yml').read_text().split('\n  qualify:\n')[1].split('\n  source-checks:\n')[0]
        recover = Path('.github/workflows/recover-section.yml').read_text()
        self.assertEqual(re.findall(r'timeout-minutes: (\d+)', qualify), ['180'])
        self.assertEqual(re.findall(r'^    timeout-minutes: (\d+)', recover, re.M), ['180'])

    def test_staged_wheels_and_installer_are_checked_before_any_channel(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        job = workflow.split('\n  staged-payload:\n')[1].split('\n  publish-github:\n')[0]
        self.assertIn('python -m twine check --strict staged/*.whl', job)
        self.assertIn('python release/check_pypi.py staged', job)
        self.assertIn('published.py installer-bytes', job)
        # Third-party install steps stay out of the job that can sign.
        self.assertNotIn('id-token', job)
        for name in ['github', 'ghcr', 'pypi', 'homebrew', 'registry']:
            job = workflow.split('\n  publish-' + name + ':\n', 1)[1]
            self.assertIn('staged-payload', re.search(r'^    needs: (.*)$', job, re.M)[1])

    def test_security_checks_install_pinned_cargo_deny_first(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        install = 'cargo install cargo-deny --version "${{ steps.tools.outputs.cargo_deny }}" --locked'
        checked = []
        for step in workflow.split('\n      - ')[1:]:
            run = re.search(r'^        run: (.*)$', step, re.M)
            if not run:
                continue
            body = step[run.end():] if run[1] == '|' else run[1]
            commands = '\n'.join(line.strip() for line in body.splitlines()
                                 if line.strip() and not line.lstrip().startswith('#'))
            checks = re.search(r'make audit|make [^\n]*docs-check|(?:release[/.]test_security)', commands)
            if checks:
                checked.append(step)
                self.assertIn(install, commands[:checks.start()].splitlines(),
                              'security checks need an active pinned cargo-deny install first in the same run block')
        self.assertTrue(checked, 'the release workflow must run security checks')

    def test_release_uses_supported_apple_arm_runner(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        self.assertNotIn('macos-14', workflow)
        arm, = [row for row in PLATFORMS if row['platform'] == 'macosx_11_0_arm64']
        self.assertEqual(arm['os'], 'macos-15')
        self.assertIn('os: macos-15\n            platform: macosx_11_0_arm64', workflow)
        self.assertIn('channel: homebrew\n            os: macos-15\n', workflow)

    def test_every_python_check_follows_setup_python_under_the_same_condition(self):
        for path in sorted(Path('.github/workflows').glob('*.yml')):
            jobs = re.split(r'\n  (?=[a-z][a-z-]*:\n)', path.read_text().split('\njobs:\n')[1])
            for job in jobs:
                steps = job.split('\n      - ')
                for i, step in enumerate(steps):
                    if 'toolchain.py python-check' not in step:
                        continue
                    setups = [s for s in steps[:i] if s.startswith('uses: actions/setup-python@')]
                    self.assertTrue(setups, f'{path} job {job.splitlines()[0]} runs python-check without setup-python')
                    condition = lambda text: re.findall(r'^\s+if: (.*)$', text, re.M)
                    self.assertEqual(condition(setups[-1]), condition(step),
                                     f'{path} job {job.splitlines()[0]} setup-python condition differs from python-check')

    def test_release_has_no_environment_inspection_or_manual_pause(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        self.assertNotIn('release/workflow.py protection', workflow)
        self.assertNotIn('/environments/', workflow)
        self.assertIn('      rehearsal:\n', workflow)
        result = subprocess.run([sys.executable, 'release/workflow.py', '--help'],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn('protection', result.stdout)

    def test_native_bootstrap_quality_and_staged_formula_are_exercised(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        self.assertIn("  CARGO_BUILD_JOBS: '4'\n", workflow)
        self.assertIn("  RUST_TEST_THREADS: '4'\n", workflow)
        self.assertIn("  BIOMCP_JOB_WORKERS: '4'\n", workflow)
        qualify = workflow.split('\n  qualify:\n')[1].split('\n  source-checks:\n')[0]
        source_checks = workflow.split('\n  source-checks:\n')[1].split('\n  stage:\n')[0]
        stage = workflow.split('\n  stage:\n')[1].split('\n  staged-homebrew:\n')[0]
        bootstrap = qualify.split('uses: actions/setup-python@')[0]
        self.assertIn("runner.os == 'Windows' && 'python' || 'python3'", bootstrap)
        self.assertIn('run: make release-linux', qualify)
        self.assertNotIn('make fmt lint test', qualify)
        self.assertNotIn('schema-release-exact', qualify)
        self.assertIn('needs: candidate', source_checks)
        self.assertIn('runs-on: ubuntu-24.04', source_checks)
        self.assertIn('fetch-depth: 2147483647', source_checks)
        self.assertIn('make fmt lint test', source_checks)
        checks = source_checks.split('make fmt lint test docs-check', 1)[1]
        # The MCP client check and exact release schema check run before cleaning dev artifacts.
        self.assertTrue(checks.startswith(' plain-cli-build mcp-interop schema-release-exact\n'), checks[:100])
        self.assertIn('python -m pip install "uv==${{ steps.tools.outputs.uv }}"', source_checks)
        self.assertLess(source_checks.index('schema-release-exact'), source_checks.index('cargo clean --profile dev'))
        self.assertIn('needs: [candidate, qualify, source-checks]', stage)
        self.assertIn('--staged-formula staged/biomcp.rb', workflow)
        self.assertIn('needs: [candidate, stage, staged-homebrew, staged-payload]', workflow)
        self.assertNotIn('Ian approved BioMCP', workflow)
        self.assertIn('Rehearsal reached; no channel authentication or publication attempted.', workflow)

    def test_backstop_workflow_uses_pinned_actions_caches_and_no_coverage(self):
        workflow = Path('.github/workflows/backstop.yml').read_text()
        uses_refs = re.findall(r'^\s*(?:-\s*)?uses:\s*(\S+)', workflow, re.M)
        self.assertTrue(uses_refs, 'backstop.yml must use GitHub Actions')
        for ref in uses_refs:
            self.assertRegex(ref, r'^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+@[0-9a-f]{40}$',
                             f'backstop.yml action must be pinned by 40-char commit SHA: {ref}')
        # Pinned setup-node uses toolchain.py node pin and zero live nodejs.org downloads.
        self.assertTrue(any(ref.startswith('actions/setup-node@') for ref in uses_refs))
        self.assertIn('node-version: ${{ steps.tools.outputs.node }}', workflow)
        self.assertNotIn('nodejs.org', workflow)
        # LLVM coverage is standalone and does not run or install inside backstop.yml.
        self.assertNotIn('cargo-llvm-cov', workflow)
        self.assertNotIn('llvm-tools', workflow)
        self.assertIn('run: make full-suite', workflow)
        # Separate actions/cache steps cover Cargo, npm node_modules, and pinned tools/uv.
        caches = re.findall(r'uses: actions/cache@[0-9a-f]{40}.*?(?=\n      - |\Z)', workflow, re.S)
        self.assertGreaterEqual(len(caches), 3, 'backstop.yml must cache Cargo, npm, and pinned tools')
        joined = '\n'.join(caches)
        for expected in (
            '~/.cargo/registry',
            '~/.cargo/git',
            'target',
            "hashFiles('Cargo.lock', 'rust-toolchain.toml')",
            'site/node_modules',
            'tests/interop/node_modules',
            "hashFiles('site/package-lock.json', 'tests/interop/package-lock.json')",
            '~/.cache/biomcp-tools',
            '~/.cache/uv',
            'tests/interop/.venv',
            'restore-keys:',
        ):
            self.assertIn(expected, joined)
        self.assertIn("BIOMCP_NPM_CACHE_DIR: 'off'", workflow)
        # Pinned Rust/Go tools check cached binaries before compiling from source.
        self.assertIn('cargo-deny --version', workflow)
        self.assertIn('cargo-machete --version', workflow)
        self.assertIn('actionlint -version', workflow)

    def test_local_install_script_gate_passes_installer_environment(self):
        tree = ast.parse((ROOT / 'release/gate.py').read_text())
        install_calls = [
            node for node in ast.walk(tree)
            if isinstance(node, ast.Call)
            and isinstance(node.func, ast.Attribute)
            and node.func.attr == 'run'
            and 'release/install.sh' in ast.unparse(node.args[0])
        ]
        self.assertEqual(len(install_calls), 2, 'gate.py must run local and download install.sh checks')
        for call in install_calls:
            keywords = {kw.arg: kw.value for kw in call.keywords}
            self.assertIn('env', keywords, 'every install.sh invocation must pass env=')
        local_call = next(call for call in install_calls if '--version' not in ast.unparse(call.args[0]))
        local_env = {kw.arg: ast.unparse(kw.value) for kw in local_call.keywords}['env']
        self.assertEqual(local_env, 'installer_environment(root, bash)')

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git_root = root / 'Git'
            usr_bin = git_root / 'usr/bin'
            git_bin = git_root / 'bin'
            mingw_bin = git_root / 'mingw64/bin'
            sys_root = root / 'Windows'
            system32 = sys_root / 'System32'
            scratch = root / 'scratch'
            for path in (usr_bin, git_bin, mingw_bin, system32, scratch):
                path.mkdir(parents=True)
            bash_variants = [usr_bin / 'bash.EXE', git_bin / 'bash.exe']
            for bash in bash_variants:
                bash.write_text('')
            fake_os = SimpleNamespace(
                name='nt',
                defpath=os.defpath,
                pathsep=os.pathsep,
                environ={**os.environ, 'SystemRoot': str(sys_root)},
            )
            with patch.object(gate, 'os', fake_os), patch.object(smoke, 'os', fake_os):
                for bash in bash_variants:
                    with self.subTest(bash=bash.relative_to(root).as_posix()):
                        env = gate.installer_environment(scratch, str(bash))
                        entries = env['PATH'].split(os.pathsep)
                        self.assertEqual(len(entries), len(set(entries)))
                        self.assertIn(str(usr_bin.resolve()), entries)
                        self.assertIn(str(mingw_bin.resolve()), entries)
                        self.assertIn(str(system32.resolve()), entries)

    def test_release_cache_is_ignored_by_git_and_source_revision(self):
        self.assertIn('/.release-cache/', (ROOT / '.gitignore').read_text().splitlines())
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / 'source'
            root.mkdir()
            git_env = {**os.environ, 'GIT_CONFIG_NOSYSTEM': '1', 'GIT_CONFIG_COUNT': '1',
                       'GIT_CONFIG_KEY_0': 'core.excludesFile', 'GIT_CONFIG_VALUE_0': '',
                       'HOME': str(Path(directory))}
            for name in ('BIOMCP_BUILD_REVISION', 'GIT_DIR', 'GIT_WORK_TREE'):
                git_env.pop(name, None)
            subprocess.run(['git', 'init', '--quiet', str(root)], env=git_env, check=True)
            shutil.copy2(ROOT / '.gitignore', root / '.gitignore')
            subprocess.run(['git', '-C', str(root), 'add', '.gitignore'], env=git_env, check=True)
            subprocess.run(['git', '-C', str(root), '-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid',
                            'commit', '--quiet', '-m', 'Add gitignore'], env=git_env, check=True)
            cache = root / '.release-cache/cargo'
            cache.mkdir(parents=True)
            (cache / 'sentinel').write_text('cached\n')
            status = subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all'],
                                             cwd=root, env=git_env, text=True)
            self.assertEqual(status, '')
            result = subprocess.run([sys.executable, str(ROOT / 'release/source_revision.py')],
                                    cwd=root, env=git_env, capture_output=True, text=True, timeout=machine_wait(30))
            self.assertEqual(result.returncode, 0, result.stderr)
            head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, env=git_env, text=True).strip()
            self.assertEqual(result.stdout.strip(), head)


if __name__ == '__main__':
    unittest.main()
