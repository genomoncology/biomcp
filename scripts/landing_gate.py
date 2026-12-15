"""Run the landing, handoff or full-suite checks and report stage costs."""
import subprocess
import sys
import time

import check_paths

# Rights, audit and secrets take seconds and need no build, so they stop a bad
# change before the script tests run and pre-job compiles. The script tests and the release
# tests are stages of their own, which run when every check runs or a path rule names them, so a
# landing that changes neither the scripts nor the release inputs skips them; the full suite's
# docs-check runs both (1481). The first-read check proves
# the documented examples and first read against the debug binary. Changed-library-tests
# runs the library tests of the crates the branch changed, so a ticket's own tests run (0914).
# Changed-tool-proofs runs the tooling proofs the branch changed, so a broken proof fails the
# gate; the full suite runs them all (0944). Changed-schema-release-check compares the reply
# schemas with the release baseline when the branch changed their inputs; the full suite
# always compares (0997). The full suite also runs mcp-interop, which the landing gate runs inside
# pre-job, so a release checks the skill the way real MCP clients see it (1415). The full suite
# also runs the landing gate's reach check and site build, so the backstop run, which runs it on
# landed main, covers every landing stage (1455). The handoff check runs the site build too, so a
# change to the site or the text it generates pages from fails before landing (1453).
# In landing order. True marks stages that also run at handoff.
LANDING = (
    ('rights', False),
    ('audit', False),
    ('secrets', True),
    ('script-tests', True),
    ('pre-job', False),
    ('ratchets-proofs', True),
    ('release-tests', True),
    ('first-read-check', False),
    ('workflow-lint', False),
    ('cases', True),
    ('changed-tool-proofs', False),
    ('changed-library-tests', True),
    ('changed-schema-release-check', False),
    ('site-build', True),
)
# At landing these targets run inside pre-job's check-cheap.
HANDOFF_PRECHECKS = ('fmt', 'ratchets', 'lint-workspace')
FULL = ('audit', 'secrets-full', 'pre-job', 'mcp-interop', 'workflow-lint', 'docs-check',
        'tensor-proto-check', 'library-tests', 'schema-release-check', 'tool-proofs', 'reach-check',
        'site-build', 'coverage')
# Every change runs these, whatever its paths (1453). The docs and public-name check
# runs inside pre-job at landing, so it runs on its own when pre-job does not. The docs tests
# run on their own when the change's paths select them, unless the script tests and the release
# tests, which hold them, both run.
ALWAYS = ('rights', 'audit', 'secrets')
DOCS = 'docs-text-check'
DOCS_TESTS = 'docs-tests'
HOLD_DOCS_TESTS = {'script-tests', 'release-tests'}


def chosen(listed, landing, stages, filters, secret_base=None):
    """(stage, make arguments) to run: every listed stage, or those the change's paths select (1453)."""
    secret_args = [f'SECRET_SCAN_BASE={secret_base}'] if secret_base else []
    if stages is None:
        docs_tests = [DOCS_TESTS] if not landing and not HOLD_DOCS_TESTS <= set(listed) else []
        run = list(listed) if landing else [DOCS, *docs_tests, *listed]
        return [(stage, secret_args if stage == 'secrets' else []) for stage in run]
    prechecks = bool(stages & set(HANDOFF_PRECHECKS))
    run = [stage for stage in listed if stage in ALWAYS or stage in stages
           or (landing and stage == 'pre-job' and prechecks)]
    docs_tests = [DOCS_TESTS] if DOCS_TESTS in stages and not HOLD_DOCS_TESTS <= set(run) else []
    run[0:0] = [*([DOCS] if 'pre-job' not in run else []), *docs_tests]
    # The landing gate's cases target runs the reach check after every case; a narrowed run adds it on its own.
    if landing and filters is not None and 'reach-check' in stages and 'cases' in run:
        run.insert(run.index('cases') + 1, 'reach-check')
    cases = ['CASE_FILTERS=' + ' '.join(filters)] if filters is not None else []
    return [(stage, cases if stage == 'cases' else secret_args if stage == 'secrets' else []) for stage in run]


def main():
    mode = sys.argv[1:]
    if mode == ['--handoff']:
        commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
        print(f'handoff commit={commit}', flush=True)
        listed = (*HANDOFF_PRECHECKS, *(stage for stage, at_handoff in LANDING if at_handoff))
        stages = chosen(listed, False, *check_paths.select_with_base())
    elif mode == ['--full']:
        stages = [(stage, []) for stage in FULL]
    else:
        stages = chosen([stage for stage, _ in LANDING], True, *check_paths.select_with_base())
    started = time.monotonic()
    status = 0
    try:
        for stage, arguments in stages:
            # Coverage's prerequisites were timed above in this same run. The script tests run gate
            # commands of their own, which must not run in landing mode, as when pre-job ran them.
            options = ['-o', 'docs-check', '-o', 'library-tests'] if stage == 'coverage' else []
            options += ['BIOMCP_LANDING_GATE='] if stage == 'script-tests' else []
            status = subprocess.run([sys.executable, 'scripts/timed_stage.py', stage,
                                     'make', '--no-print-directory', *options, *arguments, stage]).returncode
            if status:
                return status
        return 0
    finally:
        print(f'gate total_seconds={time.monotonic() - started:.3f} exit={status}', flush=True)


if __name__ == '__main__':
    raise SystemExit(main())
