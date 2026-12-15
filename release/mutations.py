"""Run bounded native mutation shards. Prints one summary; raw logs stay in output."""
import argparse
from collections import deque
from contextlib import ExitStack
import fnmatch
import json
import math
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

from toolchain import manifest

if __package__:
    from .test_wait import machine_wait
else:
    from test_wait import machine_wait

CAP_SECONDS = 90 * 60
CALIBRATION_SIZE = 20
RULE_FILES = ('crates/biomcp-query/src/status.rs', 'crates/biomcp-query/src/**/next.rs',
              'crates/biomcp-adapters/src/mapped.rs', 'crates/biomcp/src/spell.rs',
              'crates/biomcp/src/grammar*.rs', 'crates/biomcp/src/grammar/*.rs',
              'crates/biomcp-fetch/src/*request*.rs')
CATEGORIES = {'CaughtMutant': 'caught', 'MissedMutant': 'survivors',
              'Unviable': 'unviable', 'Timeout': 'timeouts'}
TEST_PACKAGES = ('biomcp', 'biomcp-fetch', 'biomcp-query',
                 'biomcp-adapters', 'biomcp-types', 'biodata-convert-example')
TEST_PROGRAMS = ('cases', 'fetch', 'query', 'query_refusals',
                 'adapters', 'mapped_refusals', 'types', 'convert_example')
CRATE_TEST_PROGRAMS = {
    'biomcp': (),
    'biomcp-fetch': ('fetch',),
    'biomcp-query': ('query', 'query_refusals'),
    'biomcp-adapters': ('adapters', 'mapped_refusals'),
    'biomcp-types': ('types',),
    'biomcp-decode': (),
    'biodata-convert-example': ('convert_example',),
}
LIB_PACKAGES = frozenset(('biomcp-fetch', 'biomcp-query', 'biomcp-adapters',
                          'biomcp-types', 'biomcp-decode'))
BIN_TARGETS = {'biomcp': 'biomcp', 'biodata-convert-example': 'biodata-convert-example'}


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + '\n')


def read(path):
    return json.loads(path.read_text())


def git(*args):
    return subprocess.check_output(['git', *args], text=True).strip()


def process_rows(columns):
    output = subprocess.check_output(['ps', '-axo', columns], text=True, timeout=machine_wait(2))
    return [line.split() for line in output.splitlines()]


def stop(child):
    """Native Cargo children have their own groups; retain them before parents exit."""
    rows = [tuple(map(int, row)) for row in process_rows('pid=,ppid=,pgid=')]
    owned = {child.pid}
    while True:
        descendants = owned | {pid for pid, parent, _ in rows if parent in owned}
        if descendants == owned:
            break
        owned = descendants
    groups = {group for pid, _, group in rows if pid in owned} | {child.pid}
    groups.discard(os.getpgrp())
    for sig in (signal.SIGTERM, signal.SIGKILL):
        for group in groups:
            try:
                os.killpg(group, sig)
            except ProcessLookupError:
                pass
            except PermissionError:
                # macOS can return EPERM while the last members of a group exit.
                if sys.platform != 'darwin' or any(
                    int(pgid) == group and not state.startswith('Z') and 'E' not in state
                    for pgid, state in process_rows('pgid=,state=')
                ):
                    raise
        if sig == signal.SIGTERM:
            try:
                child.wait(timeout=machine_wait(2))
            except subprocess.TimeoutExpired:
                pass
    child.wait()


def execute(command, deadline, log, extra_env=None, stderr_log=None):
    """Stop every owned child group on the shared cap or caller cancellation."""
    remaining = deadline - time.time()
    if remaining <= 0:
        return None
    def cancel(number, _frame):
        raise SystemExit(128 + number)
    handlers = {number: signal.signal(number, cancel) for number in (signal.SIGTERM, signal.SIGINT)}
    child = None
    try:
        with ExitStack() as stack:
            stream = stack.enter_context(log.open('w'))
            stderr = (stack.enter_context(stderr_log.open('w'))
                      if stderr_log is not None else subprocess.STDOUT)
            env = dict(os.environ, CARGO_BUILD_JOBS='2', RUST_TEST_THREADS='2')
            env.update(extra_env or {})
            child = subprocess.Popen(command, stdout=stream, stderr=stderr,
                                     start_new_session=True, env=env)
            try:
                return child.wait(timeout=remaining)
            except subprocess.TimeoutExpired:
                stop(child)
                child = None
                return None
    except BaseException:
        if child is not None:
            stop(child)
        raise
    finally:
        for number, handler in handlers.items():
            signal.signal(number, handler)


def packages_for_files(files):
    """Map crates/<pkg>/... paths to their workspace package names in stable order."""
    found = set()
    for path in files:
        parts = Path(path).parts
        if len(parts) >= 2 and parts[0] == 'crates':
            found.add(parts[1])
    ordered = [pkg for pkg in CRATE_TEST_PROGRAMS if pkg in found]
    ordered.extend(sorted(found - set(ordered)))
    return tuple(ordered)


def native_args(scope='full', files=()):
    # READ_WRITE and URI have disjoint bits: OR and XOR produce identical flags.
    equivalent = (r'^crates/biomcp-fetch/src/cache\.rs:76:47: replace \| with \^ '
                  r'in Cache::owned_connection$')
    if scope == 'crate':
        packages = packages_for_files(files)
        if not packages:
            raise ValueError('Crate-local mutation scope requires at least one crate file')
        programs = tuple(prog for pkg in packages for prog in CRATE_TEST_PROGRAMS.get(pkg, ()))
        cargo_args = ['--cargo-arg=--locked']
        if any(pkg in LIB_PACKAGES for pkg in packages):
            cargo_args.append('--cargo-arg=--lib')
        for pkg in packages:
            if pkg in BIN_TARGETS:
                cargo_args.append(f'--cargo-arg=--bin={BIN_TARGETS[pkg]}')
        cargo_args.extend(f'--cargo-arg=--test={name}' for name in programs)
        cargo_args.extend(f'--cargo-arg=--package={pkg}' for pkg in packages)
        return ['cargo', 'mutants', '--no-shuffle',
                *[arg for pkg in packages for arg in ('--test-package', pkg)],
                '--exclude-re', equivalent, *cargo_args]
    if scope != 'full':
        raise ValueError(f'Unknown mutation scope: {scope}')
    return ['cargo', 'mutants', '--no-shuffle',
            *[arg for pkg in TEST_PACKAGES for arg in ('--test-package', pkg)],
            '--exclude-re', equivalent,
            # Every mutated crate's integration test programs and library unit tests (1454, 1531).
            '--cargo-arg=--locked', '--cargo-arg=--lib',
            *(f'--cargo-arg=--test={name}' for name in TEST_PROGRAMS),
            *(f'--cargo-arg=--package={pkg}' for pkg in TEST_PACKAGES)]


def tool_version(deadline, log, extra_env=None):
    expected = 'cargo-mutants ' + manifest()['cargo-mutants']
    code = execute(['cargo', 'mutants', '--version'], deadline, log, extra_env)
    if code != 0 or log.read_text().strip() != expected:
        raise ValueError('Install the pinned cargo-mutants before planning')


def install(args):
    args.output.mkdir(parents=True, exist_ok=False)
    args.output = args.output.resolve()
    prefix = args.output / 'tool'
    env = dict(CARGO_HOME=str(args.output / 'cargo-home'),
               PATH=str(prefix / 'bin') + os.pathsep + os.environ['PATH'])
    version = manifest()['cargo-mutants']
    code = execute(['cargo', 'install', 'cargo-mutants', '--locked', '--version', version,
                    '--root', str(prefix)],
                   args.started + CAP_SECONDS, args.output / 'install.log', env)
    if code != 0:
        raise ValueError('cargo-mutants installation failed or reached the cap')
    tool_version(args.started + CAP_SECONDS, args.output / 'version.log', env)


def changed_line_ranges(previous, candidate, files):
    ranges = {}
    for path in files:
        diff = git('diff', '--no-ext-diff', '--no-color', '--unified=0',
                   previous, candidate, '--', path)
        ranges[path] = []
        for start, count in re.findall(r'^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@', diff, re.M):
            start, count = int(start), int(count) if count else 1
            if count:
                ranges[path].append([start, start + count - 1])
    return ranges


def dedupe_mutants(rows):
    """Collapse exact-duplicate rows from cfg-gated double-mounted files; reject collisions."""
    unique = []
    seen = {}
    for row in rows:
        name = row['name']
        canonical = json.dumps(row, sort_keys=True)
        previous = seen.get(name)
        if previous is None:
            seen[name] = canonical
            unique.append(row)
        elif previous != canonical:
            raise ValueError('Native mutation inventory has duplicate names')
    return unique


def select_mutants(inventory, files, changed, ranges, limit):
    overlapping = set()
    grouped = {path: [] for path in files}
    for row in inventory:
        grouped[row['file']].append(row)
        if row['file'] in ranges:
            span = row['span']
            start, end = span['start']['line'], span['end']['line']
            if any(low <= end and start <= high for low, high in ranges[row['file']]):
                overlapping.add(row['name'])
    queues = [deque(sorted(grouped[path], key=lambda row: row['name'] not in overlapping))
              for path in changed]
    selected = []
    while queues and len(selected) < limit:
        for queue in queues:
            if queue:
                selected.append(queue.popleft()['name'])
                if len(selected) == limit:
                    break
        queues = [queue for queue in queues if queue]
    fallback = [row['name'] for row in inventory if row['file'] not in ranges]
    selected.extend(fallback[:max(0, limit - len(selected))])
    names = set(selected)
    selected_overlapping = names & overlapping
    counts = [dict(file=path, changed=path in ranges, changed_lines=ranges.get(path, []),
                   eligible=len(grouped[path]),
                   overlapping=sum(row['name'] in overlapping for row in grouped[path]),
                   selected=sum(row['name'] in names for row in grouped[path]),
                   selected_overlapping=sum(row['name'] in selected_overlapping
                                            for row in grouped[path])) for path in files]
    summary = dict(policy='changed-line-prioritized-file-round-robin', files=counts,
                   no_eligible_changed_files=[path for path in changed if not grouped[path]],
                   unrepresented_changed_files=[row['file'] for row in counts
                                                if row['changed'] and row['eligible']
                                                and not row['selected']])
    return selected, summary


def plan(args):
    if git('status', '--porcelain', '--untracked-files=no'):
        raise ValueError('Mutation plans require a clean tracked source tree')
    args.output.mkdir(parents=True, exist_ok=False)
    tool_version(args.started + CAP_SECONDS, args.output / 'version.log')
    candidate = git('rev-parse', 'HEAD')
    previous = git('rev-parse', '--verify', args.previous + '^{commit}')
    tracked = git('ls-files', 'crates').splitlines()
    product = [p for p in tracked
               if '/src/' in p and p.endswith('.rs')
               and not p.startswith('crates/biomcp-test-support/')]
    changed = git('diff', '--name-only', previous, candidate, '--', 'crates').splitlines()
    files = [p for p in changed if p in product]
    changed_files = files.copy()
    ranges = changed_line_ranges(previous, candidate, changed_files)
    for pattern in RULE_FILES:
        files.extend(p for p in product if fnmatch.fnmatchcase(p, pattern) and p not in files)
    if not files:
        raise ValueError('Mutation scope has no product files')
    command = native_args(args.scope, files) + [arg for p in files for arg in ('--file', p)]
    code = execute(command + ['--list', '--json', '--level', 'error'],
                   args.started + CAP_SECONDS,
                   args.output / 'inventory.json',
                   stderr_log=args.output / 'inventory.stderr.log')
    if code != 0:
        raise ValueError('Mutation discovery failed or reached the cap')
    inventory = dedupe_mutants(read(args.output / 'inventory.json'))
    inventory.sort(key=lambda row: files.index(row['file']))
    names = [row['name'] for row in inventory]
    remaining = max(0, args.started + CAP_SECONDS - time.time() - args.baseline_seconds)
    limit = CALIBRATION_SIZE if args.measure else math.floor(remaining / args.cost_seconds)
    if args.measure and len(names) < CALIBRATION_SIZE:
        raise ValueError('Calibration scope contains fewer than the required mutants')
    selected, selection = select_mutants(inventory, files, changed_files, ranges, limit)
    if not selected or args.shards > len(selected):
        raise ValueError('Scope has too few mutants for the requested shards')
    value = dict(candidate=candidate, previous=previous, files=files, inventory=names,
                 selected=selected, shards=args.shards, started=args.started,
                 deadline=args.started + CAP_SECONDS, tool=manifest()['cargo-mutants'],
                 calibration=args.measure, scope=args.scope, cost_seconds=args.cost_seconds,
                 baseline_seconds=args.baseline_seconds, selection=selection)
    save(args.output / 'plan.json', value)
    print(json.dumps(dict(candidate=candidate, selected=len(selected), scope=len(names),
                          shards=args.shards, plan=str(args.output / 'plan.json'))))


def shard(args):
    value = read(args.plan)
    if (git('rev-parse', 'HEAD') != value['candidate']
            or git('status', '--porcelain', '--untracked-files=no')):
        raise ValueError('Shard source differs from the mutation plan')
    output = args.plan.parent / ('shard-' + str(args.index))
    output.mkdir(exist_ok=False)
    if time.time() < value['deadline']:
        tool_version(value['deadline'], output / 'version.log')
    if value['tool'] != manifest()['cargo-mutants']:
        raise ValueError('Shard tool differs from the mutation plan')
    if not 0 <= args.index < value['shards']:
        raise ValueError('Shard index is outside the plan')
    # Rust regex does not accept every Python re.escape escape; escape its metacharacters only.
    escaped = [re.sub(r'([\\.^$|?*+()\[\]{}])', r'\\\1', name) for name in value['selected']]
    inventory = {row['name']: row for row in dedupe_mutants(read(args.plan.parent / 'inventory.json'))}
    expected = {name: inventory[name] for name in value['selected']}
    files = sorted({row['file'] for row in expected.values()})
    command = native_args(value.get('scope', 'full'), files) + [arg for path in files for arg in ('--file', path)]
    command += ['--re', '^(' + '|'.join(escaped) + ')$']
    if time.time() < value['deadline']:
        discovery = command + ['--list', '--json', '--level', 'error']
        code = execute(discovery, value['deadline'], output / 'selection.json',
                       stderr_log=output / 'selection.stderr.log')
        if code != 0:
            raise ValueError('Shard discovery failed or reached the cap')
        rows = dedupe_mutants(read(output / 'selection.json'))
        observed = {row['name']: row for row in rows}
        # Upstream cargo-mutants 27.1.0 bug: genre == "StructField" mutants bypass
        # --re and --exclude-re, so unselected StructField rows in selected files leak.
        extras = {name: row for name, row in observed.items() if name not in expected}
        extra_struct_field = sorted(
            name for name, row in extras.items()
            if row.get('genre') == 'StructField' and row.get('file') in files
        )
        exact = (all(observed.get(name) == row for name, row in expected.items())
                 and len(extra_struct_field) == len(extras))
        save(output / 'selection-check.json', dict(argv=discovery, exact=exact,
             expected=len(expected), observed=len(rows),
             extra_struct_field=extra_struct_field))
        if not exact:
            raise ValueError('Native shard selection differs from the exact plan')
    command += ['--shard', f"{args.index}/{value['shards']}",
                              '--jobs', '1', '--jobserver-tasks', '2',
                              '--baseline', 'run', '--timeout', str(CAP_SECONDS),
                              '--output', str(output.resolve())]
    started = time.time()
    # Native scratch trees omit Git metadata; bind the existing build contract to this plan.
    code = execute(command, value['deadline'], output / 'command.log',
                   {'BIOMCP_BUILD_REVISION': value['candidate']})
    save(output / 'command.json', dict(argv=command, exit=code, started=started, ended=time.time(),
                                     candidate=value['candidate']))
    print(json.dumps(dict(shard=args.index, exit=code, output=str(output))))
    # Survivors and native timeouts are evidence. Baseline and tool errors fail.
    return int(code not in (None, 0, 2, 3))


def collect(args):
    value = read(args.plan)
    report = dict(candidate=value['candidate'], previous=value['previous'],
                  tool=value['tool'], calibration=value['calibration'],
                  scope=value.get('scope', 'full'),
                  started=value['started'], deadline=value['deadline'],
                  caught=[], survivors=[], unviable=[], timeouts=[], errors=[], phases=[],
                  baseline_phases=[], extra_unfilterable=[])
    if 'selection' in value:
        report['selection'] = value['selection']
    seen = {}
    seen_extra = {}
    elapsed = []
    interrupted = False
    for index in range(value['shards']):
        output = args.plan.parent / ('shard-' + str(index))
        command = output / 'command.json'
        if not command.exists():
            report['errors'].append(f'Shard {index} has no completed command record')
            continue
        invocation = read(command)
        if invocation['candidate'] != value['candidate']:
            raise ValueError('Shard candidate differs from plan')
        elapsed.append(invocation['ended'])
        interrupted |= invocation['exit'] is None
        if invocation['exit'] not in (None, 0, 2, 3):
            report['errors'].append(f"Shard {index} exited {invocation['exit']}")
        selection_check = output / 'selection-check.json'
        extra_struct_field = (set(read(selection_check).get('extra_struct_field', ()))
                              if selection_check.exists() else set())
        outcomes = output / 'mutants.out/outcomes.json'
        if outcomes.exists():
            rows = read(outcomes)['outcomes']
            if invocation['exit'] is not None and not any(r['scenario'] == 'Baseline' for r in rows):
                report['errors'].append(f'Shard {index} has no native baseline result')
            add_outcomes(rows, value, report, seen, extra_struct_field, seen_extra)
        elif invocation['exit'] is not None:
            report['errors'].append(f'Shard {index} has no native outcomes')
    if not interrupted and not report['errors'] and set(value['selected']) - set(seen):
        report['errors'].append('Native shards omitted selected mutant outcomes')
    report['unrun'] = [name for name in value['inventory'] if name not in seen]
    report['completed'] = sum(len(report[key]) for key in ('caught', 'survivors', 'unviable'))
    report['elapsed_seconds'] = max(0, max(elapsed, default=value['started']) - value['started'])
    viable = len(report['caught']) + len(report['survivors'])
    report['wall_seconds_per_completed'] = (report['elapsed_seconds'] / report['completed']
                                             if report['completed'] else None)
    phase_cost = sum(p['duration'] for row in report['phases'] for p in row['results'])
    report['seconds_per_viable_mutant'] = phase_cost / viable if viable else None
    report['baseline_seconds'] = sum(p['duration'] for p in report['baseline_phases'])
    report['calibration_complete'] = (value['calibration'] and report['completed'] == CALIBRATION_SIZE
                                      and viable > 0 and not report['timeouts'] and not report['errors'])
    save(args.plan.parent / 'mutation-report.json', report)
    print(json.dumps({key: len(report[key]) for key in
                      ('caught', 'survivors', 'unviable', 'timeouts', 'unrun', 'errors')}))
    # Fail closed on incomplete calibration, zero viable mutants, errors, or missed candidate mutants.
    incomplete_calibration = value['calibration'] and not report['calibration_complete']
    no_viable = viable == 0
    missed = not value['calibration'] and (report['survivors'] or report['timeouts']
                                           or set(value['selected']) - set(seen))
    return int(bool(report['errors'] or incomplete_calibration or no_viable or missed))


def add_outcomes(outcomes, plan_value, report, seen, extra_struct_field=(), seen_extra=None):
    if seen_extra is None:
        seen_extra = {}
    for row in outcomes:
        scenario = row['scenario']
        if scenario == 'Baseline':
            report['baseline_phases'].extend(row['phase_results'])
            if row['summary'] != 'Success':
                report['errors'].append('Native baseline did not pass')
            continue
        mutant = scenario['Mutant']
        name = mutant['name']
        canonical = json.dumps(mutant, sort_keys=True)
        summary = row['summary']
        if name not in plan_value['selected']:
            # Record leaked StructField outcomes separately without distorting planned counts.
            if mutant.get('genre') == 'StructField' and name in extra_struct_field:
                previous = seen_extra.get(name)
                if previous is not None:
                    if previous[0] != canonical:
                        raise ValueError('Unexpected or repeated native mutant: ' + name)
                    if previous[1] != summary:
                        raise ValueError('Conflicting native outcomes for repeated mutant: ' + name)
                    continue
                if summary not in CATEGORIES:
                    report['errors'].append('Unrecognized native outcome: ' + name)
                    continue
                seen_extra[name] = (canonical, summary)
                report['extra_unfilterable'].append(dict(name=name, summary=summary))
                continue
            raise ValueError('Unexpected or repeated native mutant: ' + name)
        previous = seen.get(name)
        if previous is not None:
            if previous[0] != canonical:
                raise ValueError('Unexpected or repeated native mutant: ' + name)
            if previous[1] != summary:
                raise ValueError('Conflicting native outcomes for repeated mutant: ' + name)
            continue
        category = CATEGORIES.get(summary)
        if category is None:
            report['errors'].append('Unrecognized native outcome: ' + name)
            continue
        seen[name] = (canonical, summary)
        report[category].append(name)
        report['phases'].append(dict(mutant=name, results=row['phase_results']))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    setup = commands.add_parser('install', help='Install the manifest pin in an owned native job')
    prepare = commands.add_parser('plan', help='Discover scope and save one candidate deadline')
    for command in (setup, prepare):
        command.add_argument('--started', type=float, required=True, help='Shared job start, Unix seconds')
        command.add_argument('--output', type=Path, required=True)
    prepare.add_argument('--previous', required=True, help='Previous candidate commit')
    size = prepare.add_mutually_exclusive_group(required=True)
    size.add_argument('--measure', action='store_true', help='Select the initial calibration shard')
    size.add_argument('--cost-seconds', type=float, help='Measured wall seconds per viable mutant')
    prepare.add_argument('--shards', type=int, default=1)
    prepare.add_argument('--scope', choices=('full', 'crate'), default='full',
                         help='Test scope per mutant: full workspace tests or crate-local tests')
    prepare.add_argument('--crate-local', action='store_const', const='crate', dest='scope',
                         help='Shorthand for --scope crate (run only mutated crate unit/integration tests)')
    prepare.add_argument('--baseline-seconds', type=float, default=0,
                         help='Measured baseline overhead reserved across all shards')
    run = commands.add_parser('shard', help='Run a planned shard; baseline always runs')
    run.add_argument('--index', type=int, required=True)
    gather = commands.add_parser('collect', help='Attach survivors and every unrun mutant to candidate')
    for command in (run, gather):
        command.add_argument('--plan', type=Path, required=True)
    args = parser.parse_args()
    if args.command == 'plan' and args.measure and args.shards != 1:
        parser.error('initial calibration requires one shard')
    if args.command == 'plan' and (args.shards < 1 or not math.isfinite(args.baseline_seconds)
                                   or args.baseline_seconds < 0
                                   or not args.measure and args.baseline_seconds <= 0
                                   or args.cost_seconds is not None
                                   and (not math.isfinite(args.cost_seconds) or args.cost_seconds <= 0)):
        parser.error('shards and measured cost must be positive and finite')
    if args.command in ('install', 'plan') and (not math.isfinite(args.started)
                                               or args.started > time.time()):
        parser.error('shared start must be finite and cannot be in the future')
    return {'install': install, 'plan': plan, 'shard': shard, 'collect': collect}[args.command](args) or 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(str(error))
