"""Run the landing, handoff or full-suite checks and report stage costs."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import check_paths

# Fast independent hygiene stages (no Cargo build or target/ writes) run first as one parallel
# wave so a bad change fails in seconds before script tests, builds or case runs start (1542).
# Rights, audit and secrets take seconds and need no build; docs-text-check runs check_docs.py
# once per gate so pre-job skips static docs checks and first-read-check runs --examples-only.
# workflow-lint runs actionlint alone (check-no-default-features lives once in pre-job).
# The script tests and release tests run when every check runs or a path rule names them (1481).
# Changed-library-tests runs the library tests of changed crates (0914); when it checks biomcp or
# biomcp-types it records that fact so later stages skip duplicate grammar and schema checks.
# plain-cli-build runs once and is reused by later stages in the same gate run (1542).
# In landing order. True marks stages that also run at handoff.
LANDING = (
    ('docs-text-check', False),
    ('rights', False),
    ('audit', False),
    ('secrets', True),
    ('workflow-lint', False),
    ('shell-check', False),
    ('fmt', False),
    ('script-tests', True),
    ('pre-job', False),
    ('ratchets-proofs', True),
    ('release-tests', True),
    ('first-read-check', False),
    ('cases', True),
    ('changed-tool-proofs', False),
    ('changed-library-tests', True),
    ('changed-schema-release-check', False),
    ('site-build', True),
)
HYGIENE = frozenset(('docs-text-check', 'rights', 'audit', 'secrets', 'workflow-lint', 'shell-check', 'fmt'))
# At landing shell-check and fmt run in the leading hygiene wave when pre-job runs;
# at handoff fmt, ratchets and lint-workspace run directly.
HANDOFF_PRECHECKS = ('fmt', 'ratchets', 'lint-workspace')
PREJOB_HYGIENE = frozenset(('shell-check', 'fmt'))
FULL = ('audit', 'secrets-full', 'pre-job', 'mcp-interop', 'workflow-lint', 'docs-check',
        'tensor-proto-check', 'library-tests', 'schema-release-check', 'tool-proofs', 'reach-check',
        'site-build', 'cases')
# Every change runs these, whatever its paths (1453). At landing docs-text-check runs once in the
# hygiene wave so pre-job and first-read-check do not repeat static docs checks (1542).
ALWAYS = ('docs-text-check', 'rights', 'audit', 'secrets')
DOCS = 'docs-text-check'
DOCS_TESTS = 'docs-tests'
HOLD_DOCS_TESTS = {'script-tests', 'release-tests'}
DEDUP_ENV_KEYS = (
    'BIOMCP_DOCS_CHECKED', 'BIOMCP_SHELL_CHECKED', 'BIOMCP_FMT_CHECKED',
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
    prechecks = bool(stages & set(HANDOFF_PRECHECKS))
    wants_pre_job = landing and ('pre-job' in stages or prechecks)
    run = [stage for stage in listed if stage in ALWAYS or stage in stages
           or (wants_pre_job and (stage == 'pre-job' or stage in PREJOB_HYGIENE))]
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
    if stage in ('script-tests', 'release-tests'):
        return env
    env.pop('UPDATE_SCHEMAS', None)
    if is_full:
        env.pop('BIOMCP_LANDING_GATE', None)
    if done['docs_checked']:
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
    elif stage in ('ratchets', 'ratchets-proofs', 'first-read-check', 'site-build'):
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
    if len(wave) == 1 or hygiene_workers(len(wave)) == 1:
        for stage, arguments in wave:
            env = stage_env(stage, done, is_full, state_file)
            status = subprocess.run(stage_command(stage, arguments), env=env).returncode
            if status:
                return status
            record_done(stage, done, state_file)
        return 0

    def invoke(item):
        stage, arguments = item
        env = stage_env(stage, done, is_full, state_file)
        result = subprocess.run(stage_command(stage, arguments), env=env,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace')
        return stage, result.returncode, result.stdout

    with ThreadPoolExecutor(max_workers=hygiene_workers(len(wave))) as pool:
        results = list(pool.map(invoke, wave))
    first_failure = 0
    failed_stages = []
    for stage, code, output in results:
        if output:
            sys.stdout.write(output)
            sys.stdout.flush()
        if code:
            failed_stages.append(stage)
            if not first_failure:
                first_failure = code
        else:
            record_done(stage, done, state_file)
    if failed_stages:
        sys.stderr.write(f"gate failed stages={','.join(failed_stages)}\n")
        sys.stderr.flush()
    return first_failure


def main():
    mode = sys.argv[1:]
    is_full = mode == ['--full']
    if mode == ['--handoff']:
        commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
        print(f'handoff commit={commit}', flush=True)
        listed = (*HANDOFF_PRECHECKS, *(stage for stage, at_handoff in LANDING if at_handoff))
        stages = chosen(listed, False, *check_paths.select_with_base())
    elif is_full:
        stages = [(stage, []) for stage in FULL]
    else:
        stages = chosen([stage for stage, _ in LANDING], True, *check_paths.select_with_base())
    done = {
        'docs_checked': False, 'shell_checked': False, 'fmt_checked': False,
        'plain_cli_built': False, 'grammar_checked': False, 'schemas_matched': False,
        'reach_checked': False,
    }
    started = time.monotonic()
    status = 0
    try:
        with tempfile.TemporaryDirectory(prefix='biomcp-gate-') as scratch:
            state_file = Path(scratch) / 'state.txt'
            for wave in waves(stages):
                status = run_wave(wave, done, is_full, state_file)
                if status:
                    return status
        return 0
    finally:
        print(f'gate total_seconds={time.monotonic() - started:.3f} exit={status}', flush=True)


if __name__ == '__main__':
    raise SystemExit(main())
