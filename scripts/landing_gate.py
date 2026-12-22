"""Run the landing, handoff or full-suite checks and report stage costs."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import check_paths

# Additional stages selected by path. True marks stages that also run at handoff.
# QUICK runs for every working tree, even when the change has no merge base.
LANDING = (
    ('docs-text-check', False),
    ('rights', False),
    ('audit', False),
    ('secrets', True),
    ('workflow-lint', False),
    ('shell-check', False),
    # First of the long stages: a stale baseline shows in seconds, and failed last after 24 minutes.
    ('changed-schema-release-check', False),
    ('script-tests', True),
    ('pre-job', False),
    ('ratchets-proofs', True),
    ('release-tests', True),
    ('cases', True),
    ('changed-tool-proofs', False),
    ('changed-library-tests', True),
    ('site-build', True),
)
HYGIENE = frozenset(('docs-text-check', 'rights', 'audit', 'secrets', 'workflow-lint', 'shell-check', 'fmt'))
PRECHECKS = ('fmt', 'ratchets', 'lint-workspace')
QUICK = (*PRECHECKS, 'reference-check', 'schema-check', 'compatibility-check', 'first-read-check')
FULL = ('audit', 'secrets-full', 'pre-job', 'mcp-interop', 'workflow-lint', 'docs-check',
        'tensor-proto-check', 'library-tests', 'schema-release-check', 'compatibility-check', 'tool-proofs',
        'reach-check', 'site-build', 'cases')
# Every change runs these, whatever its paths (1453). At landing docs-text-check runs once in the
# hygiene wave so pre-job and first-read-check do not repeat static docs checks (1542).
ALWAYS = ('docs-text-check', 'rights', 'audit', 'secrets')
DOCS = 'docs-text-check'
DOCS_TESTS = 'docs-tests'
HOLD_DOCS_TESTS = {'script-tests', 'release-tests'}
DEDUP_ENV_KEYS = (
    'BIOMCP_QUICK_CHECKED', 'BIOMCP_DOCS_CHECKED', 'BIOMCP_SHELL_CHECKED', 'BIOMCP_FMT_CHECKED',
    'BIOMCP_PLAIN_CLI_BUILT', 'BIOMCP_GRAMMAR_CHECKED', 'BIOMCP_SCHEMAS_MATCHED',
    'BIOMCP_REACH_CHECKED', 'BIOMCP_SKIP_README_CASES', 'BIOMCP_GATE_STATE',
)


def chosen(listed, landing, stages, filters, secret_base=None):
    """(stage, make arguments) to run: every listed stage, or those the change's paths select (1453)."""
    secret_args = [f'SECRET_SCAN_BASE={secret_base}'] if secret_base else []
    if stages is None:
        docs_tests = [DOCS_TESTS] if not landing and not HOLD_DOCS_TESTS <= set(listed) else []
        run = list(listed) if landing else [DOCS, *docs_tests, *listed]
        return [(stage, secret_args if stage == 'secrets' else []) for stage in run]
    prechecks = bool(stages.intersection(PRECHECKS))
    wants_pre_job = landing and ('pre-job' in stages or prechecks)
    run = [stage for stage in listed if stage in ALWAYS or stage in stages
           or (wants_pre_job and stage in ('pre-job', 'shell-check'))]
    docs_tests = [DOCS_TESTS] if DOCS_TESTS in stages and not HOLD_DOCS_TESTS <= set(run) else []
    if landing:
        # Keep leading hygiene stages contiguous so they run together in one parallel wave.
        insert_at = 0
        while insert_at < len(run) and run[insert_at] in HYGIENE:
            insert_at += 1
        run[insert_at:insert_at] = docs_tests
    else:
        run[0:0] = [*([DOCS] if DOCS not in run else []), *docs_tests]
    # The landing gate's cases target runs the reach check after every case; a narrowed run adds it on its own.
    if landing and filters is not None and 'reach-check' in stages and 'cases' in run:
        run.insert(run.index('cases') + 1, 'reach-check')
    cases = ['CASE_FILTERS=' + ' '.join(filters)] if filters is not None else []
    return [(stage, cases if stage == 'cases' else secret_args if stage == 'secrets' else []) for stage in run]


def waves(stages):
    """Group contiguous fast hygiene stages into parallel waves; keep other stages sequential."""
    grouped = []
    batch = []
    for item in stages:
        if item[0] in HYGIENE:
            batch.append(item)
        else:
            if batch:
                grouped.append(batch)
                batch = []
            grouped.append([item])
    if batch:
        grouped.append(batch)
    return grouped


def plain_cli_binary():
    target = os.environ.get('CARGO_TARGET_DIR') or 'target'
    return Path(target) / 'debug' / 'biomcp'


def hygiene_workers(wave_size):
    raw = os.environ.get('BIOMCP_JOB_WORKERS', '').strip()
    if raw.isascii() and raw.isdecimal() and int(raw) > 0:
        cap = int(raw)
    else:
        cap = os.cpu_count() or 4
    return min(wave_size, max(1, cap))


def stage_command(stage, arguments):
    # The script tests run gate commands of their own, which must not run in landing mode,
    # as when pre-job ran them.
    options = ['BIOMCP_LANDING_GATE='] if stage == 'script-tests' else []
    return [sys.executable, 'scripts/timed_stage.py', stage,
            'make', '--no-print-directory', *options, *arguments, stage]


def stage_env(stage, done, is_full, state_file):
    env = dict(os.environ)
    for key in DEDUP_ENV_KEYS:
        env.pop(key, None)
    env.pop('UPDATE_SCHEMAS', None)
    if stage in ('script-tests', 'release-tests'):
        return env
    if stage == 'pre-job' and not is_full:
        env['BIOMCP_QUICK_CHECKED'] = '1'
    if is_full:
        env.pop('BIOMCP_LANDING_GATE', None)
    if done['docs_checked'] or (stage == 'first-read-check' and not is_full):
        env['BIOMCP_DOCS_CHECKED'] = '1'
    if done['shell_checked']:
        env['BIOMCP_SHELL_CHECKED'] = '1'
    if done['fmt_checked']:
        env['BIOMCP_FMT_CHECKED'] = '1'
    if done['plain_cli_built'] and plain_cli_binary().is_file():
        env['BIOMCP_PLAIN_CLI_BUILT'] = '1'
    if done['grammar_checked']:
        env['BIOMCP_GRAMMAR_CHECKED'] = '1'
    if done['schemas_matched']:
        env['BIOMCP_SCHEMAS_MATCHED'] = '1'
    if done['reach_checked']:
        env['BIOMCP_REACH_CHECKED'] = '1'
    if is_full and stage == 'docs-check':
        env['BIOMCP_SKIP_README_CASES'] = '1'
    if stage == 'changed-library-tests':
        env['BIOMCP_GATE_STATE'] = str(state_file)
    return env


def record_done(stage, done, state_file):
    if stage == 'docs-text-check':
        done['docs_checked'] = True
    elif stage == 'shell-check':
        done['shell_checked'] = True
    elif stage == 'fmt':
        done['fmt_checked'] = True
    elif stage == 'pre-job':
        done['docs_checked'] = True
        done['shell_checked'] = True
        done['fmt_checked'] = True
        done['plain_cli_built'] = True
    elif stage == 'schema-check':
        done['schemas_matched'] = True
    elif stage in ('docs-generate', 'ratchets', 'ratchets-proofs', 'first-read-check', 'site-build'):
        done['plain_cli_built'] = True
    elif stage == 'docs-check':
        done['docs_checked'] = True
        done['grammar_checked'] = True
        done['plain_cli_built'] = True
    elif stage == 'library-tests':
        done['grammar_checked'] = True
        done['schemas_matched'] = True
    elif stage == 'reach-check':
        done['reach_checked'] = True
    elif stage == 'changed-library-tests' and state_file.is_file():
        facts = set(state_file.read_text(encoding='utf-8').splitlines())
        if 'grammar_checked' in facts:
            done['grammar_checked'] = True
        if 'schemas_matched' in facts:
            done['schemas_matched'] = True


def run_wave(wave, done, is_full, state_file):
    def invoke(item):
        stage, arguments = item
        env = stage_env(stage, done, is_full, state_file)
        capture = dict(stdout=subprocess.PIPE, stderr=subprocess.STDOUT) if len(wave) > 1 else {}
        result = subprocess.run(stage_command(stage, arguments), env=env, **capture, text=True, errors='replace')
        return stage, result.returncode, result.stdout

    if len(wave) == 1:
        results = [invoke(wave[0])]
    else:
        with ThreadPoolExecutor(max_workers=hygiene_workers(len(wave))) as pool:
            results = list(pool.map(invoke, wave))
    failures = {}
    for stage, code, output in results:
        if output:
            print(output, end='', flush=True)
        if code:
            failures[stage] = code
        else:
            record_done(stage, done, state_file)
    return failures


def generated_files():
    # Compare bytes in the working tree, including uncommitted edits and new schemas.
    paths = [Path(name) for name in ('skills/SKILL.md', 'docs/reference/commands.md',
                                     'docs/reference/source-pacing.md', 'site/src/data/help.json', 'docs/recipes.md')]
    paths.extend(Path('crates/biomcp-types/schemas').glob('*.json'))
    return {path: path.read_bytes() for path in paths if path.is_file()}


def handoff_history():
    head = subprocess.run(['git', 'rev-parse', '--verify', 'HEAD'], capture_output=True, text=True)
    if head.returncode:
        return False
    print(f'handoff commit={head.stdout.strip()}', flush=True)
    # The sync helper initializes an empty repository with a single empty commit.
    return bool(check_paths.git('ls-tree', 'HEAD') or check_paths.git('rev-list', '-1', '--skip=1', 'HEAD'))


def plan(handoff):
    if handoff and not handoff_history():
        print('Skipping secret scan: no Git history in this copy. Landing still scans history.', flush=True)
        selected = [(DOCS, [])]
    else:
        listed = [stage for stage, at_handoff in LANDING if not handoff or at_handoff]
        selected = chosen(listed, not handoff, *check_paths.select_with_base())

    # Path rules select additional checks. Always cover the working tree before any long stage.
    quick = [item for item in selected if item[0] in HYGIENE]
    quick.extend((stage, []) for stage in QUICK)
    return quick, [item for item in selected if item[0] not in HYGIENE]


def regenerate(done, state_file):
    before = generated_files()
    failures = {}
    # Build the CLI used by docs-generate only after its embedded schemas are current.
    for stage in ('schema-generate', 'docs-generate'):
        failures.update(run_wave([(stage, [])], done, False, state_file))
    after = generated_files()
    changed = sorted(path for path in before.keys() | after.keys() if before.get(path) != after.get(path))
    if changed:
        print(f'Generated files changed in {Path.cwd()}. Copy these files before syncing again:', flush=True)
        for path in changed:
            print(f'  {path}', flush=True)
        failures['stale-generated-files'] = 1
    return failures


def run_checks(handoff, is_full, state_file):
    done = dict(docs_checked=False, shell_checked=False, fmt_checked=False, plain_cli_built=False,
                grammar_checked=False, schemas_matched=False, reach_checked=False)
    if is_full:
        later = [(stage, []) for stage in FULL]
    else:
        quick, later = plan(handoff)
        failures = regenerate(done, state_file) if handoff else {}
        for wave in waves(quick):
            failures.update(run_wave(wave, done, False, state_file))
        if failures:
            print(f"gate failed stages={','.join(failures)}", file=sys.stderr, flush=True)
            return next(iter(failures.values()))

    for wave in waves(later):
        failures = run_wave(wave, done, is_full, state_file)
        if failures:
            return next(iter(failures.values()))
    return 0


def main():
    started = time.monotonic()
    status = 1
    try:
        with tempfile.TemporaryDirectory(prefix='biomcp-gate-') as scratch:
            status = run_checks(sys.argv[1:] == ['--handoff'], sys.argv[1:] == ['--full'], Path(scratch) / 'state.txt')
            return status
    finally:
        print(f'gate total_seconds={time.monotonic() - started:.3f} exit={status}', flush=True)


if __name__ == '__main__':
    raise SystemExit(main())
