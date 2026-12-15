"""Check stage diagnostics and incremental secret history against real Git."""
import json
import os
import shutil
import re
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from release.secrets import inputs
from release.smoke import environment
from release.test_security import github_token

ROOT = Path(__file__).resolve().parents[1]
MAKE_SCRUB = ('MAKEFLAGS', 'MFLAGS', 'MAKELEVEL', 'MAKEOVERRIDES')


def clean_make_env(*drop, **extra):
    env = {k: v for k, v in os.environ.items() if k not in MAKE_SCRUB and k not in drop}
    return {**env, **extra}


class GateStages(unittest.TestCase):
    def test_ticket_launchers_submit_configured_gate_and_preserve_exit(self):
        launchers = (('tls_cause_job.sh', 'gate'), ('hgnc_sync_proof_job.sh', 'routine'),
                     ('check_nightly_tests.sh', 'routine'))
        configured = json.loads((ROOT / 'sdlc/pm.json').read_text())['ticketsGate']
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for directory in ('scripts', 'sdlc', 'bin', 'elsewhere'):
                (root / directory).mkdir()
            for name, _ in launchers:
                shutil.copy2(ROOT / 'scripts' / name, root / 'scripts' / name)
            for name in ('python3', 'python3.13'):
                (root / 'bin' / name).symlink_to(sys.executable)
            capture = 'import json, sys\nprint(json.dumps(sys.argv[1:]))\nsys.exit(23)\n'
            for name, body in {'sh': capture, 'make': capture, 'git': '',
                               'uv': 'print(' + repr(str(root / 'bin/python3')) + ')',
                               'cargo': "print('0.9.2')"}.items():
                tool = root / 'bin' / name
                tool.write_text('#!' + sys.executable + '\n' + body)
                tool.chmod(0o755)
            env = {**environment(root), 'PATH': str(root / 'bin') + os.pathsep + os.defpath}
            for command in (configured, "printf 'quoted \"value\"';\nexit 23\n"):
                (root / 'sdlc/pm.json').write_text(json.dumps({'ticketsGate': command}))
                for name, mode in launchers:
                    with self.subTest(launcher=name, command=command):
                        result = subprocess.run(['/bin/sh', str(root / 'scripts' / name), mode],
                                                cwd=root / 'elsewhere', env=env,
                                                capture_output=True, text=True)
                        self.assertEqual(result.returncode, 23, result.stdout + result.stderr)
                        self.assertEqual(json.loads(result.stdout.splitlines()[-1]), ['-c', command])

    def test_stage_reports_failure_and_stops(self):
        result = subprocess.run([sys.executable, str(ROOT / 'scripts/timed_stage.py'),
                                 'fixture', sys.executable, '-c', 'raise SystemExit(7)'],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 7)
        self.assertRegex(result.stdout, r'gate stage=fixture elapsed_seconds=\d+\.\d+ exit=7')

    def test_pre_job_reports_all_cheap_failures(self):
        with tempfile.TemporaryDirectory() as temporary:
            tools = Path(temporary)
            cargo = tools / 'cargo'
            cargo.write_text('#!/bin/sh\nprintf "cargo %s\\n" "$*"\nexit 7\n')
            cargo.chmod(0o755)
            env = clean_make_env(PATH=str(tools) + os.pathsep + os.environ['PATH'])
            result = subprocess.run([sys.executable, str(ROOT / 'scripts/timed_stage.py'), 'pre-job',
                                     'make', '--no-print-directory', 'pre-job'],
                                    cwd=ROOT, env=env, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('cargo fmt --all -- --check', result.stdout, result.stderr)
            self.assertIn('cargo clippy --keep-going --workspace', result.stdout)
            self.assertNotIn('cargo clippy --keep-going --locked -p biomcp --test cases --test tools', result.stdout)
            self.assertIn('plain-cli-build', result.stderr)
            self.assertIn('gate stage=pre-job', result.stdout)

    def test_gate_runs_its_stages_in_order_and_stops_on_a_failing_stage(self):
        hygiene = ['docs-text-check', 'rights', 'audit', 'secrets', 'workflow-lint', 'shell-check', 'fmt']
        landing = [*hygiene, 'script-tests', 'pre-job', 'ratchets-proofs', 'release-tests',
                   'first-read-check', 'cases', 'changed-tool-proofs', 'changed-library-tests',
                   'changed-schema-release-check', 'site-build']
        full = ['audit', 'secrets-full', 'pre-job', 'mcp-interop', 'workflow-lint', 'docs-check',
                'tensor-proto-check', 'library-tests', 'schema-release-check', 'tool-proofs', 'reach-check',
                'site-build', 'cases']
        self.assertNotIn('coverage', full)
        with tempfile.TemporaryDirectory() as temporary:
            tools = Path(temporary)
            make = tools / 'make'
            make.write_text('#!/bin/sh\nfor goal; do :; done\n'
                            '[ "$goal" != script-tests ] || printf "script-tests make %s\\n" "$*"\n'
                            '[ "$goal" != "$FAIL_GOAL" ] || exit 7\n')
            make.chmod(0o755)
            # No base narrows the change, so every stage runs (1453).
            env = {**os.environ, 'PATH': str(tools) + os.pathsep + os.environ['PATH'],
                   'CHECK_PATHS_BASE': 'refs/heads/no-such-base'}
            for arguments, stages, failing in (([], landing, 'none'), ([], landing, 'cases'),
                                               ([], landing, 'changed-tool-proofs'),
                                               ([], landing, 'secrets'), ([], landing, 'pre-job'),
                                               ([], landing, 'site-build'),
                                               (['--full'], full, 'none')):
                with self.subTest(arguments=arguments, failing=failing):
                    result = subprocess.run([sys.executable, 'scripts/landing_gate.py', *arguments],
                                            cwd=ROOT, env={**env, 'FAIL_GOAL': failing},
                                            capture_output=True, text=True)
                    if not arguments and failing in hygiene:
                        # The leading hygiene wave runs in parallel and stops before script-tests/pre-job (1542).
                        expected = hygiene
                        self.assertIn(f'gate failed stages={failing}', result.stderr)
                    else:
                        expected = stages[:stages.index(failing) + 1] if failing in stages else stages
                    self.assertEqual(re.findall(r'gate stage=(\S+)', result.stdout), expected)
                    self.assertEqual(result.returncode, 7 if failing in stages else 0)
                    if 'script-tests' in expected:
                        # The script tests run gate commands of their own, outside landing mode (1481).
                        self.assertIn('script-tests make --no-print-directory BIOMCP_LANDING_GATE= script-tests',
                                      result.stdout)

    def test_landing_gate_deduplicates_docs_build_grammar_and_schemas(self):
        # workflow-lint runs actionlint alone, without repeating check-no-default-features (1542).
        makefile = (ROOT / 'Makefile').read_text()
        workflow_lint = re.search(r'^workflow-lint:\n((?:\t.*\n)+)', makefile, re.M)
        self.assertIsNotNone(workflow_lint)
        self.assertIn('actionlint', workflow_lint.group(1))
        self.assertNotIn('--no-default-features', workflow_lint.group(1))
        # Deduplication flags skip repeated static docs, plain-cli-build, grammar, reach and readme runs.
        dedup_env = clean_make_env('BIOMCP_LANDING_GATE', BIOMCP_DOCS_CHECKED='1', BIOMCP_SHELL_CHECKED='1',
                                   BIOMCP_FMT_CHECKED='1', BIOMCP_PLAIN_CLI_BUILT='1', BIOMCP_GRAMMAR_CHECKED='1',
                                   BIOMCP_REACH_CHECKED='1', BIOMCP_SKIP_README_CASES='1')
        for goal, absent, present in (
            ('check-cheap', ('check_docs.py', 'check_shell.py', 'cargo fmt'), ('lint-workspace',)),
            ('first-read-check', ('--timings',), ('--examples-only',)),
            ('site-build', ('--timings', 'reference_matches_grammar'), ('scripts/npm_sync.py',)),
            ('library-tests', (), ('--skip grammar::reference::reference_matches_grammar',)),
            ('docs-check', ('--test cases readme/',), ('--examples-only',)),
            ('cases', ('reach-check',), ('--skip reach/',)),
        ):
            with self.subTest(goal=goal):
                plan = subprocess.run(['make', '--no-print-directory', '-n', goal],
                                      cwd=ROOT, env=dedup_env, capture_output=True, text=True)
                self.assertEqual(plan.returncode, 0, plan.stderr)
                for text in absent:
                    self.assertNotIn(text, plan.stdout)
                for text in present:
                    self.assertIn(text, plan.stdout)
        # check_docs.py --examples-only requires --executable.
        bad = subprocess.run([sys.executable, str(ROOT / 'scripts/check_docs.py'), '--examples-only'],
                             cwd=ROOT, capture_output=True, text=True)
        self.assertNotEqual(bad.returncode, 0)
        self.assertIn('--examples-only requires --executable', bad.stderr)
        # landing_gate propagates dedup env vars across stages and clears them for script/release tests.
        with tempfile.TemporaryDirectory() as temporary:
            tools = Path(temporary)
            target = tools / 'target'
            (target / 'debug').mkdir(parents=True)
            (target / 'debug' / 'biomcp').write_text('')
            log = tools / 'env.log'
            make = tools / 'make'
            make.write_text(
                '#!/bin/sh\nfor goal; do :; done\n'
                f'printf "%s docs=%s shell=%s fmt=%s cli=%s gram=%s sch=%s upd=%s readme=%s reach=%s land=%s\\n" '
                '"$goal" "${BIOMCP_DOCS_CHECKED:-}" "${BIOMCP_SHELL_CHECKED:-}" "${BIOMCP_FMT_CHECKED:-}" '
                '"${BIOMCP_PLAIN_CLI_BUILT:-}" "${BIOMCP_GRAMMAR_CHECKED:-}" "${BIOMCP_SCHEMAS_MATCHED:-}" '
                '"${UPDATE_SCHEMAS:-}" "${BIOMCP_SKIP_README_CASES:-}" "${BIOMCP_REACH_CHECKED:-}" '
                f'"${{BIOMCP_LANDING_GATE:-}}" >> "{log}"\n'
                'if [ "$goal" = changed-library-tests ] && [ -n "${BIOMCP_GATE_STATE:-}" ]; then\n'
                '  printf "grammar_checked\\nschemas_matched\\n" >> "$BIOMCP_GATE_STATE"\n'
                'fi\n'
            )
            make.chmod(0o755)
            env = {**os.environ, 'PATH': str(tools) + os.pathsep + os.environ['PATH'],
                   'CHECK_PATHS_BASE': 'refs/heads/no-such-base', 'CARGO_TARGET_DIR': str(target),
                   'UPDATE_SCHEMAS': '1'}
            run = subprocess.run([sys.executable, 'scripts/landing_gate.py'],
                                 cwd=ROOT, env=env, capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            seen = {line.split()[0]: line for line in log.read_text().splitlines()}
            self.assertIn('docs=1 shell=1 fmt=1 cli= ', seen['pre-job'])
            self.assertIn('docs= shell= fmt= cli= gram= sch=', seen['script-tests'])
            self.assertIn('docs= shell= fmt= cli= gram= sch=', seen['release-tests'])
            self.assertIn('docs=1 shell=1 fmt=1 cli=1', seen['first-read-check'])
            self.assertNotIn('upd=1', seen['changed-library-tests'])
            self.assertIn('sch=1', seen['changed-schema-release-check'])
            self.assertIn('cli=1 gram=1', seen['site-build'])
            # full-suite runs plain cases (not coverage), skips readme/ in docs-check and reach/ in cases.
            log.unlink()
            full_run = subprocess.run([sys.executable, 'scripts/landing_gate.py', '--full'],
                                      cwd=ROOT, env={**env, 'BIOMCP_LANDING_GATE': '1'},
                                      capture_output=True, text=True)
            self.assertEqual(full_run.returncode, 0, full_run.stdout + full_run.stderr)
            full_seen = {line.split()[0]: line for line in log.read_text().splitlines()}
            self.assertNotIn('coverage', full_seen)
            self.assertIn('readme=1', full_seen['docs-check'])
            self.assertIn('reach=1 land=', full_seen['cases'])
            self.assertNotIn('land=1', full_seen['cases'])
            plain_env = clean_make_env('BIOMCP_LANDING_GATE', 'BIOMCP_REACH_CHECKED', 'CASE_FILTERS')
            plain = subprocess.run(['make', '--no-print-directory', '-n', 'cases'],
                                   cwd=ROOT, env=plain_env, capture_output=True, text=True)
            self.assertEqual(plain.returncode, 0, plain.stderr)
            self.assertNotIn('--skip reach/', plain.stdout)
            # BIOMCP_PLAIN_CLI_BUILT=1 fails closed when the binary is absent.
            missing = subprocess.run(['make', '--no-print-directory', 'plain-cli-build'],
                                     cwd=ROOT, env=clean_make_env(BIOMCP_PLAIN_CLI_BUILT='1',
                                                                  CARGO_TARGET_DIR=str(tools / 'empty-target')),
                                     capture_output=True, text=True)
            self.assertNotEqual(missing.returncode, 0)

    def test_pre_job_leaves_the_script_and_release_tests_to_their_own_stages(self):
        # Otherwise a landing would run them twice, or whatever its paths (1481).
        recipe = re.search(r'^pre-job:\n((?:\t.*\n|ifeq.*\n|endif\n)+)', (ROOT / 'Makefile').read_text(), re.M)
        self.assertIsNotNone(recipe)
        self.assertIn('check-cheap', recipe.group(1))
        self.assertNotIn('script-tests', recipe.group(1))
        self.assertNotIn('release-tests', recipe.group(1))

    def test_release_qualification_names_the_full_suite_stages_and_live_runs(self):
        """The release checklist lists the suite's stages and the runs the suite leaves out (1415)."""
        sys.path.insert(0, str(ROOT / 'scripts'))
        from landing_gate import FULL
        text = (ROOT / 'release/qualification.md').read_text()
        listed = re.search(r'Its stages are (.+?), in that order', text).group(1)
        self.assertEqual(re.findall(r'`([^`]+)`', listed), list(FULL))
        for command in ('make coverage', 'make plain-cli-build mcp-interop', 'make stress',
                        'make same-question-sweep SWEEP_FLAGS=--release'):
            self.assertIn(f'| `{command}` |', text)

    def test_handoff_names_the_commit_and_stops_at_failed_workspace_lint_or_cases(self):
        with tempfile.TemporaryDirectory() as temporary:
            tools = Path(temporary)
            make = tools / 'make'
            make.write_text('#!/bin/sh\nfor goal; do :; done\n[ "$goal" != "$FAIL_GOAL" ] || exit 7\n')
            make.chmod(0o755)
            env = {**environment(tools), 'PATH': str(tools) + os.pathsep + os.environ['PATH'],
                   'CHECK_PATHS_BASE': 'refs/heads/no-such-base'}
            commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
            for failing in ('lint-workspace', 'cases'):
                with self.subTest(failing=failing):
                    result = subprocess.run([shutil.which('make'), '--no-print-directory', 'handoff-check'],
                                            cwd=ROOT, env={**env, 'FAIL_GOAL': failing},
                                            capture_output=True, text=True)
                    output = result.stdout + result.stderr
                    self.assertNotEqual(result.returncode, 0, output)
                    self.assertIn(f'handoff commit={commit}', output)
                    self.assertRegex(output, rf'gate stage={failing} elapsed_seconds=\d+\.\d+ exit=7')
                    if failing == 'lint-workspace':
                        self.assertNotIn('gate stage=cases', output)

    def test_changed_library_tests_run_and_name_the_branch_crates(self):
        with tempfile.TemporaryDirectory() as temporary:
            root, tools = Path(temporary) / 'repo', Path(temporary) / 'bin'
            root.mkdir(); tools.mkdir()
            cargo = tools / 'cargo'
            cargo.write_text('#!/bin/sh\nif [ "$1" = metadata ]; then exec cat "$CARGO_METADATA"; fi\n'
                             'printf "cargo %s\\n" "$*"\n[ -z "$CARGO_FAIL" ] || exit 9\n')
            cargo.chmod(0o755)
            # The workspace's real crate graph: every crate builds on biomcp-types and tests with biomcp-test-support.
            graph = {'biomcp-types': ([], ['biomcp-test-support']),
                     'biomcp-fetch': (['biomcp-types'], ['biomcp-test-support']),
                     'biomcp-test-support': (['biomcp-fetch', 'biomcp-types'], []),
                     'biomcp-adapters': (['biomcp-types', 'biomcp-fetch'], ['biomcp-test-support']),
                     'biomcp-query': (['biomcp-types', 'biomcp-fetch', 'biomcp-adapters'], ['biomcp-test-support']),
                     'biomcp': (['biomcp-types', 'biomcp-fetch', 'biomcp-query'],
                                ['biomcp-test-support', 'biomcp-adapters', 'serde'])}
            metadata = Path(temporary) / 'metadata.json'
            metadata.write_text(json.dumps({'packages': [
                {'name': name, 'manifest_path': f'/repo/crates/{name}/Cargo.toml',
                 'dependencies': [{'name': dep, 'kind': None} for dep in normal] +
                                 [{'name': dep, 'kind': 'dev'} for dep in dev]}
                for name, (normal, dev) in graph.items()]}))
            env = {**environment(Path(temporary)), 'PATH': str(tools) + os.pathsep + os.defpath,
                   'GIT_CONFIG_NOSYSTEM': '1', 'RUST_TEST_THREADS': '3', 'CARGO_METADATA': str(metadata)}
            def git(*args):
                subprocess.run(['git', '-C', str(root), *args], env=env, check=True, capture_output=True)
            def commit(path, content='x'):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(content)
                git('add', '.'); git('commit', '-qm', 'Change ' + path)
            git('init', '-q', '-b', 'main')
            git('config', 'user.name', 'Fixture'); git('config', 'user.email', 'fixture@example.invalid')
            for name in graph:
                commit(f'crates/{name}/Cargo.toml')
            commit('Cargo.lock')
            commit('tests/replies/gene/main/hgnc/reply.json')
            every = 'crates=biomcp,biomcp-adapters,biomcp-fetch,biomcp-query,biomcp-test-support,biomcp-types\n'
            def run(base='main', **extra):
                return subprocess.run([sys.executable, str(ROOT / 'scripts/changed_library_tests.py')],
                                      cwd=root, env={**env, 'LIBRARY_TESTS_BASE': base, **extra},
                                      capture_output=True, text=True)
            def branch(name, *paths):
                git('checkout', '-q', 'main'); git('checkout', '-qb', name)
                for path in paths:
                    commit(path, name)
                return run()
            # A commit that is its own base, as main is at release, has no branch to narrow by.
            result = branch('ticket')
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn('HEAD is main itself', result.stdout)
            self.assertIn(every, result.stdout)
            commit('docs/notes.md')
            result = run()
            self.assertIn('crates=none', result.stdout)
            self.assertNotIn('cargo test', result.stdout)
            # A crate near the top selects only itself and the crates built on it.
            result = branch('query', 'crates/biomcp-query/tests/gene_resolution.rs')
            self.assertIn('crates=biomcp,biomcp-query\n', result.stdout)
            self.assertIn('cargo test --locked --no-fail-fast --features biomcp-types/schema -p biomcp-query -- --test-threads 3',
                          result.stdout)
            self.assertIn('cargo test --locked --no-fail-fast -p biomcp --bin biomcp -- --test-threads 3', result.stdout)
            self.assertEqual(run(CARGO_FAIL='1').returncode, 9)
            self.assertIn('crates=biomcp,biomcp-adapters,biomcp-query\n',
                          branch('adapters', 'crates/biomcp-adapters/src/lib.rs').stdout)
            # A shared crate alone selects every crate that depends on it, and the log names them.
            self.assertIn(every, branch('types', 'crates/biomcp-types/src/lib.rs').stdout)
            self.assertIn(every, branch('fetch', 'crates/biomcp-fetch/tests/record/command_budget.rs').stdout)
            self.assertIn(every, branch('support', 'crates/biomcp-test-support/src/fixtures.rs').stdout)
            # Shared test data selects the crates whose tests read it through the test-support helper.
            for data in ('tests/replies/gene/main/hgnc/reply.json', 'tests/fixtures/a.json', 'tests/native/b.json'):
                self.assertIn(every, branch('data-' + data.split('/')[1], data).stdout)
            self.assertIn('crates=biomcp\n', branch('top', 'crates/biomcp/src/main.rs').stdout)
            # Files outside crates/ that a crate's build script or library tests read select that crate.
            for path in ('skills/SKILL.md', 'tests/cases/gene/case.yaml', 'docs/reference/commands.md',
                         'docs/recipes.md', 'docs/reference/source-pacing.md'):
                self.assertIn('crates=biomcp\n', branch('reads-' + path.replace('/', '-'), path).stdout)
            self.assertIn(every, branch('reviews', 'release/schema-reviews.json').stdout)
            result = run(CARGO_METADATA=str(Path(temporary) / 'missing.json'))
            self.assertIn('no crate graph from cargo metadata', result.stdout)
            self.assertIn(every, result.stdout)
            self.assertIn(every, branch('makefile', 'Makefile').stdout)
            commit('Cargo.lock', 'y')
            self.assertIn(every, run().stdout)
            git('checkout', '-q', 'main')
            result = run(base='ticket')
            self.assertIn('HEAD is ticket itself', result.stdout)
            self.assertIn(every, result.stdout)
            result = run(base='missing')
            self.assertIn('running every crate', result.stdout)
            self.assertIn(every, result.stdout)

    def test_changed_tool_proofs_run_the_proofs_the_branch_changed(self):
        with tempfile.TemporaryDirectory() as temporary:
            root, tools = Path(temporary) / 'repo', Path(temporary) / 'bin'
            root.mkdir(); tools.mkdir()
            cargo = tools / 'cargo'
            cargo.write_text('#!/bin/sh\nprintf "cargo %s python=%s\\n" "$*" "$BIOMCP_TEST_PYTHON"\n'
                             '[ -z "$CARGO_FAIL" ] || exit 9\n')
            cargo.chmod(0o755)
            env = {**environment(Path(temporary)), 'PATH': str(tools) + os.pathsep + os.defpath,
                   'GIT_CONFIG_NOSYSTEM': '1', 'RUST_TEST_THREADS': '3'}
            def git(*args):
                subprocess.run(['git', '-C', str(root), *args], env=env, check=True, capture_output=True)
            def commit(path):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(path)
                git('add', '.'); git('commit', '-qm', 'Change ' + path)
            git('init', '-q', '-b', 'main')
            git('config', 'user.name', 'Fixture'); git('config', 'user.email', 'fixture@example.invalid')
            commit('README.md')
            def run(base='main', **extra):
                return subprocess.run([sys.executable, str(ROOT / 'scripts/changed_tool_proofs.py')],
                                      cwd=root, env={**env, 'TOOL_PROOFS_BASE': base, **extra},
                                      capture_output=True, text=True)
            def cargo_line(name=''):
                return ('cargo test --locked -p biomcp --test tools -- --proofs ' + (name + ' ' if name else '')
                        + f'--test-threads 3 python={sys.executable}')
            every = cargo_line()
            hgnc, article = 'cache-resilience/hgnc-', 'article-semantic-sections/'
            native = 'schema-discovery/persistent-native-evidence'
            help_proof = 'schema-discovery/catalog-and-help-reply-discovery'
            future_fields = 'schema-discovery/recorded-reply-accepts-future-fields-and-enum-names'
            for number, (paths, shown, ran) in enumerate((
                    (['docs/charter.md', 'tests/replies/gene/x.json', 'scripts/landing_gate.py'], 'none', []),
                    (['crates/biomcp/build/schema_metadata.rs'], 'all', [every]),
                    (['tests/replies/gene/main/hgnc/0887a33cc809657a2a564d65e8cbfcddf45adc3810a8bfb0653e03b418cf2953.json'],
                     future_fields, [cargo_line(future_fields)]),
                    (['tests/replies/trial/gene/hgnc/reply.json'], hgnc, [cargo_line(hgnc)]),
                    (['tests/replies/article/edges/live/pubmed/a.json', 'tests/fixtures/drug/civic/a.body'],
                     f'{article},{native}', [cargo_line(article), cargo_line(native)]),
                    (['tests/cases/gene/hgnc.yaml'], f'{help_proof},{native}',
                     [cargo_line(help_proof), cargo_line(native)]),
                    *[([path], help_proof, [cargo_line(help_proof)]) for path in (
                        'skills/SKILL.md', 'docs/reference/commands.md',
                        'docs/reference/source-pacing.md', 'docs/recipes.md')],
                    *[([path], 'all', [every]) for path in (
                        '.cargo/config.toml', 'crates/biomcp/Cargo.toml', 'crates/biomcp/build.rs',
                        'scripts/changed_tool_proofs.py', 'sdlc/features.md', 'Cargo.toml',
                        'rust-toolchain', 'rust-toolchain.toml')],
                    (['tests/fixtures/drug/civic/caf\u00e9 \u00e9.body'], native, [cargo_line(native)]),
                    (['crates/biomcp-adapters/src/ctgov/search.rs'], 'all', [every]),
                    (['crates/biomcp-adapters/src/gtr/map.rs'], 'all', [every]),
                    (['crates/biomcp-adapters/src/raw.rs'], 'all', [every]),
                    (['crates/biomcp/src/main.rs'], 'all', [every]),
                    (['crates/biomcp-types/src/lib.rs'], 'all', [every]),
                    (['crates/biomcp-types/schemas/gene-card.json'], 'all', [every]),
                    (['crates/biomcp-query/src/sources/terms.rs'], 'all', [every]),
                    (['crates/biomcp-fetch/src/lib.rs'], 'all', [every]),
                    (['crates/biomcp-decode/src/lib.rs'], 'all', [every]),
                    (['crates/biomcp/src/main.rs', 'tests/replies/trial/gene/hgnc/reply.json'],
                     'all', [every]),
                    (['crates/biomcp/src/main.rs', 'crates/biomcp/tests/runner/proof.rs'], 'all', [every]),
                    (['crates/biomcp/tests/runner/assertions/offsets.rs'], 'all', [every]),
                    (['crates/biomcp-test-support/src/lib.rs'], 'all', [every]),
                    (['Makefile'], 'all', [every]),
                    (['Cargo.lock'], 'all', [every]))):
                with self.subTest(paths=paths):
                    git('checkout', '-q', '-b', f'ticket-{number}', 'main')
                    for path in paths:
                        commit(path)
                    result = run()
                    self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                    self.assertRegex(result.stdout, rf'tool-proofs base=[0-9a-f]{{40}} proofs={re.escape(shown)}\n')
                    self.assertEqual([line for line in result.stdout.splitlines() if line.startswith('cargo ')], ran)
            result = run(CARGO_FAIL='1')
            self.assertEqual(result.returncode, 9)
            git('checkout', '-q', 'main')
            result = run()
            self.assertIn('tool-proofs: HEAD is main itself', result.stdout)
            self.assertIn(every, result.stdout)
            result = run(base='missing')
            self.assertIn('tool-proofs: no base from missing', result.stdout)
            self.assertIn('proofs=all', result.stdout)
            self.assertIn(every, result.stdout)

    def test_cheap_check_parses_tracked_shell_scripts_by_shebang(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'scripts').mkdir()
            for name in ('Makefile', 'scripts/check_shell.py'):
                (root / name).write_bytes((ROOT / name).read_bytes())
            # This fixture exercises shell checks, not the separate docs validator.
            (root / 'scripts/check_docs.py').write_text('')
            subprocess.run(['git', 'init', '-q', str(root)], check=True)
            # Neither the extension nor executable permission selects the file.
            script = root / 'release fixture.txt'
            script.write_text('#!/bin/sh\nif true; then\n  :\nfi\n')
            (root / 'untracked.sh').write_text('#!/bin/sh\nif\n')
            (root / 'other.sh').write_text('#!/bin/bash\nif\n')
            subprocess.run(['git', '-C', str(root), 'add', 'release fixture.txt', 'other.sh'], check=True)
            focused = root / 'scripts/check_focused.sh'
            focused.write_text('#!/bin/sh\nmake check-cheap\n')
            subprocess.run(['git', '-C', str(root), 'add', 'scripts/check_focused.sh'], check=True)
            goals = ('fmt', 'unused-dependencies', 'check-no-default-features',
                     'lint-workspace', 'lint-rustdoc', 'ratchets', 'value-proof')
            # check-cheap invokes a recursive make; pass omissions to that child.
            command = ['make', '--no-print-directory', 'check-cheap',
                       'MAKE=make ' + ' '.join('-o ' + goal for goal in goals)]
            for broken, partial in ((False, False), (True, False), (False, True)):
                script.write_text('#!/bin/sh\nif true; then\n' + ('' if broken else ':\nfi\n'))
                focused.write_text('#!/bin/sh\nmake ' +
                                   ('fmt lint-workspace ratchets' if partial else 'check-cheap') + '\n')
                result = subprocess.run(command, cwd=root, capture_output=True, text=True)
                self.assertEqual(result.returncode == 0, not (broken or partial), result.stdout + result.stderr)
                if broken:
                    self.assertIn('release fixture.txt', result.stderr)
                if partial:
                    self.assertIn('scripts/check_focused.sh:2: use make check-cheap', result.stderr)

    def test_coverage_reuses_completed_gate_prerequisites(self):
        env = clean_make_env()
        standalone = subprocess.run(['make', '--no-print-directory', '-n', 'coverage'],
                                    cwd=ROOT, env=env, capture_output=True, text=True)
        self.assertEqual(standalone.returncode, 0, standalone.stderr)
        self.assertIn('scripts/coverage.sh run', standalone.stdout)
        self.assertIn('research-search-fetch-parity', standalone.stdout)
        result = subprocess.run(['make', '--no-print-directory', '-n',
                                 '-o', 'docs-check', '-o', 'library-tests', 'coverage'],
                                cwd=ROOT, env=env, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn('reference_matches_grammar', result.stdout)
        self.assertNotIn('cargo test --workspace --exclude biomcp', result.stdout)
        self.assertIn('scripts/coverage.sh run', result.stdout)
        self.assertIn('research-search-fetch-parity', result.stdout)

    def test_release_workflow_retains_complete_history_scan(self):
        workflow = (ROOT / '.github/workflows/release.yml').read_text()
        self.assertIn('run: make secrets-full\n', workflow)
        self.assertNotIn('run: make secrets\n', workflow)
        result = subprocess.run(['make', '--no-print-directory', '-n', 'secrets-full'],
                                cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('release/secrets.py history .', result.stdout)
        self.assertNotIn('--since', result.stdout)

    def test_release_checkout_scans_complete_candidate_without_unrelated_refs(self):
        workflow = (ROOT / '.github/workflows/release.yml').read_text()
        candidate = workflow.split('\n  candidate:\n', 1)[1].split('\n  qualify:\n', 1)[0]
        checkout = candidate.split('      - uses: actions/checkout@', 1)[1].split('      - name:', 1)[0]
        self.assertIn('ref: ${{ github.sha }}', checkout)
        self.assertIn('persist-credentials: false', checkout)
        self.assertIn('fetch-tags: false', checkout)
        depth = int(re.search(r'fetch-depth: (\d+)', checkout)[1])
        guard = candidate.split('      - name: Check complete candidate history scope\n', 1)[1]
        guard = guard.split('        run: |\n', 1)[1].split('      - ', 1)[0]
        guard = '\n'.join(line[10:] for line in guard.splitlines())
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary).resolve()
            source, checkout = root / 'source', root / 'checkout'
            source.mkdir(); checkout.mkdir()
            env = {**environment(root), 'PATH': os.defpath, 'GIT_CONFIG_NOSYSTEM': '1'}
            def git(repo, *args):
                return subprocess.check_output(['git', '-C', str(repo), *args], env=env,
                                               stderr=subprocess.DEVNULL).decode().strip()
            def commit(name, content):
                (source / name).write_text(content)
                git(source, 'add', '.')
                git(source, 'commit', '-qm', 'Add fixture')
            git(source, 'init', '-q')
            git(source, 'config', 'user.name', 'Fixture')
            git(source, 'config', 'user.email', 'fixture@example.invalid')
            commit('base', 'clean base')
            base = git(source, 'rev-parse', 'HEAD')
            git(source, 'checkout', '-qb', 'side')
            commit('removed', 'complete merged ancestry')
            removed_blob = git(source, 'rev-parse', 'HEAD:removed')
            git(source, 'rm', 'removed'); git(source, 'commit', '-qm', 'Remove fixture')
            git(source, 'checkout', '-qb', 'candidate', base)
            commit('candidate', 'clean candidate')
            git(source, 'merge', '--no-ff', '-qm', 'Merge fixture', 'side')
            revision = git(source, 'rev-parse', 'HEAD')
            expected_commits = git(source, 'rev-list', '--count', revision)
            expected_objects = set(git(source, 'rev-list', '--objects', '--no-object-names', revision).splitlines())
            git(source, 'checkout', '--orphan', 'old-main')
            git(source, 'rm', '-rf', '.')
            token = github_token()
            commit('credential.txt', 'access_token = ' + token + '\n')
            git(source, 'tag', 'v0.9.2')
            remote_refs = git(source, 'show-ref')
            git(checkout, 'init', '-q')
            git(checkout, 'remote', 'add', 'origin', source.as_uri())
            # Match the pinned checkout action's positive-depth, exact-SHA fetch.
            # Its depth-zero branch fetches every head and tag instead.
            if depth == 0:
                git(checkout, 'fetch', 'origin', '+refs/heads/*:refs/remotes/origin/*', '+refs/tags/*:refs/tags/*')
            else:
                git(checkout, 'fetch', '--no-tags', '--depth=' + str(depth), 'origin', revision)
            git(checkout, 'checkout', '--detach', revision)
            def scope(expected):
                result = subprocess.run(['bash', '-e', '-o', 'pipefail', '-c', guard], cwd=checkout,
                                        env={**env, 'GITHUB_SHA': revision}, capture_output=True, text=True)
                self.assertEqual(result.returncode == 0, expected, result.stdout + result.stderr)
            def screen(expected):
                result = subprocess.run([sys.executable, str(ROOT / 'release/secrets.py'), 'history', str(checkout)],
                                        cwd=ROOT, env=env, capture_output=True, text=True)
                # Check for the value first, so a failure message can never carry it.
                # stdout holds only file and rule names; stderr only the fixed
                # category, stage and artifact label of a screening error.
                self.assertNotIn(token, result.stdout + result.stderr)
                self.assertEqual(result.returncode, expected,
                                 'fixture history scan changed: ' + result.stdout + result.stderr)
                return result
            scope(True)
            self.assertEqual(git(checkout, 'rev-parse', '--is-shallow-repository'), 'false')
            self.assertEqual(git(checkout, 'rev-list', '--count', '--all', 'HEAD'), expected_commits)
            self.assertEqual(set(git(checkout, 'rev-list', '--objects', '--no-object-names', '--all', 'HEAD').splitlines()), expected_objects)
            self.assertEqual(git(checkout, 'show-ref', '--head'), revision + ' HEAD')
            self.assertEqual(git(checkout, 'cat-file', '-p', removed_blob), 'complete merged ancestry')
            self.assertEqual(git(checkout, 'status', '--porcelain'), '')
            screen(0)
            # Importing an old ref must trip both the scope guard and real scanner.
            git(checkout, 'fetch', '--no-tags', 'origin', '+refs/heads/old-main:refs/remotes/origin/old-main')
            scope(False)
            self.assertIn('credential.txt', screen(1).stdout)
            self.assertEqual(git(source, 'show-ref'), remote_refs)
            self.assertEqual(git(checkout, 'status', '--porcelain'), '')

    def test_incremental_scan_keeps_removed_and_merge_blobs(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            env = {'PATH': os.defpath, 'HOME': temporary, 'GIT_CONFIG_NOSYSTEM': '1'}
            def git(*args):
                return subprocess.check_output(['git', '-C', str(root), *args], env=env,
                                               stderr=subprocess.DEVNULL).decode().strip()
            git('init', '-q')
            git('config', 'user.name', 'Fixture')
            git('config', 'user.email', 'fixture@example.invalid')
            (root / 'old').write_text('already screened')
            git('add', '.'); git('commit', '-qm', 'Base')
            base = git('rev-parse', 'HEAD')
            git('checkout', '-qb', 'side')
            (root / 'removed').write_text('new historical content')
            git('add', '.'); git('commit', '-qm', 'Add')
            git('rm', 'removed'); git('commit', '-qm', 'Remove')
            git('checkout', '-qb', 'candidate', base)
            (root / 'main').write_text('new main content')
            git('add', '.'); git('commit', '-qm', 'Main')
            unrelated = git('rev-parse', 'HEAD')
            git('merge', '--no-ff', '-qm', 'Merge', 'side')
            rows = dict(inputs('history', root, env, base))
            self.assertEqual(set(rows), {'removed', 'main'})
            self.assertEqual(rows['removed'], b'new historical content')
            git('checkout', '-q', 'side')
            with self.assertRaises(subprocess.CalledProcessError):
                list(inputs('history', root, env, unrelated))
            with self.assertRaises(ValueError):
                list(inputs('history', root, env, 'HEAD'))


if __name__ == '__main__':
    unittest.main()
