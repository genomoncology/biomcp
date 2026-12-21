"""Exercise the mutation command against native-shaped cargo subprocess replies."""
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest

from release.test_wait import machine_wait

ROOT = Path(__file__).resolve().parents[1]
CARGO = r'''import json, os, pathlib, re, sys, threading
args = sys.argv[1:]
with open('cargo-calls.jsonl', 'a') as stream:
    stream.write(json.dumps(dict(args=args, build=os.environ.get('CARGO_BUILD_JOBS'),
                                tests=os.environ.get('RUST_TEST_THREADS'),
                                cargo_home=os.environ.get('CARGO_HOME'),
                                revision=os.environ.get('BIOMCP_BUILD_REVISION'))) + '\n')
if '--version' in args:
    if os.environ.get('FAKE_MODE') == 'version-hang':
        threading.Event().wait()
    print('cargo-mutants ' + os.environ.get('FAKE_VERSION', '27.1.0'))
    sys.exit(0)
if args[0] == 'install':
    sys.exit(0)
mode = os.environ.get('FAKE_MODE', 'mixed')
names = json.loads(pathlib.Path('native-inventory.json').read_text())
if '--exclude-re' in args:
    names = [row for row in names if not re.search(args[args.index('--exclude-re') + 1], row['name'])]
files = [args[i + 1] for i, arg in enumerate(args) if arg == '--file']
selected = ([row for row in names if re.search(args[args.index('--re') + 1], row['name'])]
            if '--re' in args else names)
if '--re' in args and mode.startswith('structfield-'):
    if mode == 'structfield-missing-planned' and selected:
        selected = selected[1:]
    if mode == 'structfield-altered-planned' and selected:
        selected = json.loads(json.dumps(selected))
        selected[0]['span']['end']['column'] += 1
    leaked_names = {row['name'] for row in selected}
    for row in names:
        if row['name'] in leaked_names or row.get('genre') != 'StructField':
            continue
        if mode == 'structfield-out-of-scope' or not files or row.get('file') in files:
            selected.append(row)
            leaked_names.add(row['name'])
    if mode == 'structfield-plus-fnvalue':
        for row in names:
            if row['name'] not in leaked_names and row.get('genre') != 'StructField':
                selected.append(row)
                break
if '--list' in args:
    if os.environ.get('FAKE_LIST_STDERR'):
        print(os.environ['FAKE_LIST_STDERR'], file=sys.stderr)
    rows = names if mode == 'selection-drift' else list(selected)
    if mode == 'selection-collision' and '--re' in args and rows:
        mutated = json.loads(json.dumps(rows[0]))
        mutated['span']['end']['column'] += 1
        rows.append(mutated)
    print(json.dumps(rows))
    sys.exit(0)
output = pathlib.Path(args[args.index('--output') + 1]) / 'mutants.out'
output.mkdir()
phase = lambda duration: dict(phase='Test', duration=duration, process_status='Success',
                             argv=['cargo', 'test', '--package=biomcp', '--test=cases'])
baseline = dict(scenario='Baseline', summary='Success', phase_results=[phase(40)])
if mode == 'nested-group':
    import subprocess, signal
    child = subprocess.Popen([sys.executable, '-c',
        'import signal,threading; signal.signal(signal.SIGTERM, signal.SIG_IGN); '
        'open("nested-ready", "w").write("ready"); threading.Event().wait()'], start_new_session=True)
    pathlib.Path('nested-pid.tmp').write_text(str(child.pid))
    pathlib.Path('nested-pid.tmp').replace('nested-pid')
    child.wait()
if mode == 'baseline-failure':
    baseline['summary'] = 'Failure'
    outcomes = [baseline]
else:
    outcomes = [baseline]
    if mode == 'structfield-survivors':
        for mutant in selected:
            is_sf = mutant.get('genre') == 'StructField'
            outcomes.append(dict(scenario=dict(Mutant=mutant),
                                 summary='MissedMutant' if is_sf else 'CaughtMutant',
                                 phase_results=[phase(99 if is_sf else 2)]))
    else:
        if mode == 'caught-only':
            summaries = ['CaughtMutant'] * len(selected)
        elif mode == 'all-unviable':
            summaries = ['Unviable'] * len(selected)
        elif mode == 'calibration-survivor':
            summaries = ['CaughtMutant', 'MissedMutant', 'Unviable']
            summaries.extend(['CaughtMutant'] * max(0, len(selected) - len(summaries)))
        else:
            summaries = ['CaughtMutant', 'MissedMutant', 'Unviable', 'Timeout']
            if mode not in ('interrupted', 'omitted'):
                summaries.extend(['CaughtMutant'] * (len(selected) - len(summaries)))
        for mutant, summary in zip(selected, summaries):
            outcomes.append(dict(scenario=dict(Mutant=mutant), summary=summary,
                                 phase_results=[phase(2)]))
(output / 'outcomes.json.tmp').write_text(json.dumps(dict(outcomes=outcomes)))
(output / 'outcomes.json.tmp').replace(output / 'outcomes.json')
if mode == 'interrupted':
    threading.Event().wait()
sys.exit(4 if mode == 'baseline-failure' else 0 if mode == 'caught-only' else 2)
'''

DEADLINE_RUNNER = r'''import json, os, pathlib, runpy, subprocess, sys, time
sys.path.insert(0, str(pathlib.Path(sys.argv[1]).parent))
from test_wait import machine_wait
sys.argv = sys.argv[1:]
state = runpy.run_path(sys.argv[0])['main'].__globals__
execute = state['execute']
current = {}
def record(value):
    with open('deadline-waits.jsonl', 'a') as stream:
        stream.write(json.dumps(value) + '\n')
def observed_execute(command, deadline, log, extra_env=None, stderr_log=None):
    current.update(deadline=deadline, before=time.time())
    record(dict(kind='execute', **current))
    return execute(command, deadline, log, extra_env, stderr_log)
state['execute'] = observed_execute
class ReadyChild(subprocess.Popen):
    expired = False
    def wait(self, timeout=None):
        if not self.expired and self.args[0] == 'cargo' and '--shard' in self.args:
            self.expired = True
            ready = [pathlib.Path(path) for path in json.loads(os.environ['DEADLINE_READY'])]
            guard = time.monotonic() + machine_wait(15)
            while not all(path.exists() for path in ready):
                if self.poll() is not None or time.monotonic() >= guard:
                    raise RuntimeError('Native child never became ready')
                time.sleep(0.01)
            record(dict(kind='wait', timeout=timeout, **current))
            raise subprocess.TimeoutExpired(self.args, timeout)
        return super().wait(timeout)
subprocess.Popen = ReadyChild
try:
    sys.exit(state['main']())
except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
    sys.exit(str(error))
'''


@unittest.skipIf(os.name != 'posix', 'native mutation jobs use POSIX process groups')
class MutationCommands(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        release = self.root / 'release'
        release.mkdir()
        for name in ('mutations.py', 'toolchain.py', 'toolchain.json', 'rehearse.py', 'test_wait.py'):
            shutil.copyfile(ROOT / 'release' / name, release / name)
        binary = self.root / 'bin'
        binary.mkdir()
        cargo = binary / 'cargo'
        cargo.write_text('#!' + sys.executable + '\n' + CARGO)
        cargo.chmod(0o755)
        self.env = dict(os.environ, HOME=str(self.root), XDG_CONFIG_HOME=str(self.root),
                        PATH=str(binary) + os.pathsep + os.environ['PATH'],
                        GIT_CONFIG_NOSYSTEM='1')
        self.env.pop('FAKE_MODE', None)
        self.env.pop('FAKE_VERSION', None)
        self.env.pop('FAKE_LIST_STDERR', None)
        self.script = str(release / 'mutations.py')
        self.output = self.root / 'result'
        self.plan = self.output / 'plan.json'
        (self.root / '.gitignore').write_text('native-inventory.json\ncargo-calls.jsonl\n')
        self.source('crates/biomcp-query/src/status.rs', 'fn status() {}\n')
        self.source('crates/biomcp-adapters/src/mapped.rs', 'fn mapped() {}\n')
        self.git('init', '--quiet')
        self.commit('initial')
        self.previous = self.git('rev-parse', 'HEAD').stdout.strip()
        self.source('crates/biomcp-adapters/src/mapped.rs', 'fn mapped() { return; }\n')
        self.commit('change product')
        # Native output is deliberately rule-first. The changed file must take priority.
        inventory = []
        for file in ('crates/biomcp-query/src/status.rs', 'crates/biomcp-adapters/src/mapped.rs'):
            for line in range(12):
                inventory.append(dict(name=f'{file}:{line + 1}:5: replace x -> bool with false',
                                      file=file, package='biomcp-query', genre='FnValue',
                                      span=dict(start=dict(line=line + 1, column=5),
                                                end=dict(line=line + 1, column=6))))
        (self.root / 'native-inventory.json').write_text(json.dumps(inventory))

    def source(self, name, value):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value)

    def git(self, *args):
        return subprocess.run(['git', *args], cwd=self.root, env=self.env,
                              capture_output=True, text=True, check=True)

    def commit(self, subject):
        self.git('add', '.')
        self.git('-c', 'user.name=Test', '-c', 'user.email=test@example.test',
                 'commit', '--quiet', '-m', subject)

    def call(self, *args, ok=True):
        result = subprocess.run([sys.executable, self.script, *map(str, args)], cwd=self.root,
                                env=self.env, capture_output=True, text=True, timeout=machine_wait(15))
        if ok:
            self.assertEqual(result.returncode, 0, result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0, result.stdout)
        return result

    def prepare(self, *options, started=None):
        self.call('plan', '--previous', self.previous, '--output', self.output,
                  '--started', started if started is not None else time.time(), *options)
        return json.loads(self.plan.read_text())

    def report(self):
        return json.loads((self.output / 'mutation-report.json').read_text())

    def deadline_runner(self, *ready):
        runner = self.root / 'deadline-runner.py'
        runner.write_text(DEADLINE_RUNNER)
        self.env['DEADLINE_READY'] = json.dumps([str(path) for path in ready])
        return [sys.executable, str(runner), self.script]

    def assert_shared_deadline_wait(self):
        deadline = json.loads(self.plan.read_text())['deadline']
        calls = [json.loads(line) for line in (self.root / 'deadline-waits.jsonl').read_text().splitlines()]
        self.assertTrue(calls)
        self.assertTrue(all(call['deadline'] == deadline for call in calls))
        waits = [call for call in calls if call['kind'] == 'wait']
        self.assertEqual(len(waits), 1)
        self.assertGreater(waits[0]['timeout'], 0)
        self.assertLessEqual(waits[0]['timeout'], deadline - waits[0]['before'])

    def assert_owned_children_stop(self, cancel=False):
        self.prepare('--measure')
        self.env['FAKE_MODE'] = 'nested-group'
        command = ([sys.executable, self.script] if cancel else
                   self.deadline_runner(self.root / 'nested-ready', self.root / 'nested-pid'))
        runner = subprocess.Popen([*command, 'shard', '--plan', str(self.plan),
                                   '--index', '0'], cwd=self.root, env=self.env,
                                  stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
        self.addCleanup(runner.stderr.close)
        self.addCleanup(lambda: runner.poll() is None and runner.kill())
        deadline = time.monotonic() + machine_wait(15)
        while not all((self.root / name).exists() for name in ('nested-ready', 'nested-pid')):
            if runner.poll() is not None or time.monotonic() >= deadline:
                self.fail('Native descendant never became ready')
            time.sleep(0.01)
        child = int((self.root / 'nested-pid').read_text())
        def cleanup():
            try:
                os.killpg(child, signal.SIGKILL)
            except ProcessLookupError:
                pass
        self.addCleanup(cleanup)
        if cancel:
            runner.terminate()
        _, error = runner.communicate(timeout=machine_wait(15))
        self.assertEqual(runner.returncode, 143 if cancel else 0, error)
        if not cancel:
            self.assert_shared_deadline_wait()
        # A separate native Cargo group must not outlive its runner.
        deadline = time.monotonic() + machine_wait(15)
        while time.monotonic() < deadline:
            try:
                os.kill(child, 0)
            except ProcessLookupError:
                return
            time.sleep(0.01)
        self.fail('Native descendant outlived the mutation runner')

    def test_cap_stops_separate_native_child_groups(self):
        self.assert_owned_children_stop()

    def test_cancellation_stops_separate_native_child_groups(self):
        self.assert_owned_children_stop(cancel=True)

    def test_calibration_requires_one_shard_of_twenty_mutants(self):
        result = self.call('plan', '--previous', self.previous, '--output', self.output,
                           '--started', time.time(), '--measure', '--shards', 2, ok=False)
        self.assertIn('one shard', result.stderr)

    def test_install_uses_the_manifest_pin_in_the_owned_job(self):
        self.env['CARGO_HOME'] = str(self.root / 'shared-cargo')
        self.call('install', '--output', self.root / 'setup', '--started', time.time())
        calls = [json.loads(line) for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        pin = json.loads((ROOT / 'release/toolchain.json').read_text())['cargo-mutants']
        self.assertEqual(calls[0]['args'], ['install', 'cargo-mutants', '--locked', '--version', pin,
                                               '--root', str(self.root / 'setup' / 'tool')])
        self.assertEqual(calls[0]['cargo_home'], str(self.root / 'setup' / 'cargo-home'))

    def test_calibration_survivors_do_not_fail_and_scope_preserves_all_unrun_mutants(self):
        self.env['FAKE_MODE'] = 'calibration-survivor'
        value = self.prepare('--measure')
        self.assertEqual(len(value['selected']), 20)
        self.assertIn('mapped.rs', value['selected'][0])
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.call('collect', '--plan', self.plan)
        report = self.report()
        self.assertEqual([len(report[k]) for k in ('caught', 'survivors', 'unviable', 'timeouts', 'unrun')],
                         [18, 1, 1, 0, 4])
        self.assertEqual(report['completed'], 20)
        self.assertTrue(report['calibration_complete'])
        self.assertEqual(report['baseline_seconds'], 40)
        self.assertEqual(report['candidate'], self.git('rev-parse', 'HEAD').stdout.strip())
        self.assertEqual(set(report['unrun']), set(value['inventory']) - set(
            report['caught'] + report['survivors'] + report['unviable'] + report['timeouts']))
        calls = [json.loads(line) for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        run = next(row for row in calls if '--shard' in row['args'])
        native_calls = [row['args'] for row in calls
                        if '--list' in row['args'] or '--shard' in row['args']]
        self.assertEqual(len(native_calls), 3)  # Planning, shard discovery and execution.
        for args in native_calls:
            self.assertEqual([args[i + 1] for i, arg in enumerate(args)
                              if arg == '--test-package'],
                             ['biomcp', 'biomcp-fetch', 'biomcp-query',
                              'biomcp-adapters', 'biomcp-types', 'biodata-convert-example'])
            self.assertEqual([arg.removeprefix('--cargo-arg=') for arg in args
                              if arg.startswith('--cargo-arg=')],
                             ['--locked', '--lib',
                              '--test=cases', '--test=fetch', '--test=query',
                              '--test=query_refusals', '--test=adapters', '--test=mapped_refusals',
                              '--test=types', '--test=convert_example',
                              '--package=biomcp', '--package=biomcp-fetch', '--package=biomcp-query',
                              '--package=biomcp-adapters', '--package=biomcp-types',
                              '--package=biodata-convert-example'])
        self.assertEqual(run['args'][run['args'].index('--baseline') + 1], 'run')
        self.assertEqual((run['build'], run['tests']), ('2', '2'))
        self.assertEqual(run['revision'], value['candidate'])

    def varied_inventory(self):
        first = 'crates/biomcp-adapters/src/aaa.rs'
        second = 'crates/biomcp-adapters/src/bbb.rs'
        empty = 'crates/biomcp-query/src/no_mutants.rs'
        mapped = 'crates/biomcp-adapters/src/mapped.rs'
        self.source(first, '\n'.join(f'fn row{line}() {{}}' for line in range(1, 101)) + '\n')
        self.source(second, 'one\ntwo\nthree\nfour\n')
        self.source(empty, 'old\n')
        self.commit('baseline for several changed files')
        self.previous = self.git('rev-parse', 'HEAD').stdout.strip()
        self.source(first, (self.root / first).read_text().replace('row90()', 'changed90()'))
        self.source(second, 'one\ntwo\nchanged\nfour\n')
        self.source(empty, 'new\n')
        self.source(mapped, 'fn mapped() { false; }\n')
        self.commit('change several product files')
        def mutant(file, line, end=None):
            return dict(name=f'{file}:{line}:5: replace x -> bool with false', file=file,
                        span=dict(start=dict(line=line, column=5),
                                  end=dict(line=end or line, column=6)),
                        function=dict(span=dict(start=dict(line=1), end=dict(line=100))))
        rule = 'crates/biomcp-query/src/status.rs'
        rows = [mutant(rule, line) for line in range(1, 13)]
        rows += [mutant(first, line) for line in [*range(1, 51), 90]]
        rows += [mutant(second, 1), mutant(second, 2, 4), mutant(second, 4)]
        rows += [mutant(mapped, 1), mutant(mapped, 6)]
        (self.root / 'native-inventory.json').write_text(json.dumps(rows))
        return first, second, mapped, empty, rule

    def test_selection_prioritizes_changed_spans_and_round_robins_changed_files(self):
        first, second, mapped, empty, rule = self.varied_inventory()
        value = self.prepare('--measure')
        expected = [f'{file}:{line}:5: replace x -> bool with false'
                    for file, line in [(first, 90), (second, 2), (mapped, 1)]]
        self.assertEqual(value['selected'][:3], expected)
        self.assertEqual(len(value['selected']), 20)
        self.assertEqual(len(set(value['selected'])), 20)
        summary = value['selection']
        by_file = {row['file']: row for row in summary['files']}
        self.assertEqual([by_file[file]['selected_overlapping'] for file in
                          (first, second, mapped)], [1, 1, 1])
        self.assertEqual(by_file[rule]['selected'], 0)
        self.assertEqual(summary['no_eligible_changed_files'], [empty])
        self.assertEqual(summary['unrepresented_changed_files'], [])
        other = self.root / 'deterministic'
        self.call('plan', '--previous', self.previous, '--output', other,
                  '--started', value['started'], '--measure')
        self.assertEqual(json.loads((other / 'plan.json').read_text())['selected'],
                         value['selected'])
        self.env['FAKE_MODE'] = 'calibration-survivor'
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.call('collect', '--plan', self.plan)
        report = self.report()
        self.assertEqual(report['selection'], summary)
        self.assertEqual(set(report['unrun']), set(value['inventory']) - set(value['selected']))

    def test_plan_excludes_test_support_crate_from_product_scope(self):
        helper = 'crates/biomcp-test-support/src/helper.rs'
        types_file = 'crates/biomcp-types/src/lib.rs'
        converter = 'crates/biodata-convert-example/src/main.rs'
        self.source(helper, 'pub fn stub() {}\n')
        self.source(types_file, 'pub fn kind() {}\n')
        self.source(converter, 'fn main() {}\n')
        self.commit('add support, types and converter sources')
        self.previous = self.git('rev-parse', 'HEAD').stdout.strip()
        self.source(helper, 'pub fn stub() -> bool { true }\n')
        self.source(types_file, 'pub fn kind() -> bool { true }\n')
        self.source(converter, 'fn main() { let _ = true; }\n')
        self.commit('change support, types and converter sources')
        value = self.prepare('--measure')
        self.assertNotIn(helper, value['files'])
        self.assertIn(types_file, value['files'])
        self.assertIn(converter, value['files'])
        self.assertNotIn(helper, [row['file'] for row in value['selection']['files']])
        self.assertNotIn(helper, value['selection']['no_eligible_changed_files'])
        calls = [json.loads(line)['args'] for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        list_call = next(args for args in calls if '--list' in args)
        planned_files = [list_call[i + 1] for i, arg in enumerate(list_call) if arg == '--file']
        self.assertNotIn(helper, planned_files)
        self.assertIn(types_file, planned_files)
        self.assertIn(converter, planned_files)

    def test_short_selection_reports_unrepresented_files_without_widening_limit(self):
        first, second, mapped, empty, _ = self.varied_inventory()
        value = self.prepare('--cost-seconds', '2000', '--baseline-seconds', '1')
        self.assertEqual(len(value['selected']), 2)
        self.assertTrue(value['selected'][0].startswith(first + ':90:'))
        self.assertTrue(value['selected'][1].startswith(second + ':2:'))
        self.assertEqual(value['selection']['unrepresented_changed_files'], [mapped])
        self.assertEqual(value['selection']['no_eligible_changed_files'], [empty])

    def test_deletion_only_changes_do_not_prioritize_neighboring_or_function_lines(self):
        path = 'crates/biomcp-adapters/src/deletion.rs'
        self.source(path, 'one\nremove\nthree\n')
        self.commit('deletion baseline')
        self.previous = self.git('rev-parse', 'HEAD').stdout.strip()
        self.source(path, 'one\nthree\n')
        self.commit('delete a line')
        rows = json.loads((self.root / 'native-inventory.json').read_text())
        rows += [dict(name=f'{path}:1:5: replace x -> bool with false', file=path,
                      span=dict(start=dict(line=1), end=dict(line=2)),
                      function=dict(span=dict(start=dict(line=1), end=dict(line=3))))]
        (self.root / 'native-inventory.json').write_text(json.dumps(rows))
        value = self.prepare('--measure')
        self.assertTrue(value['selected'][0].startswith(path + ':1:'))
        self.assertIn('status.rs', value['selected'][1])
        row = next(row for row in value['selection']['files'] if row['file'] == path)
        self.assertEqual(row['changed_lines'], [])
        self.assertEqual(row['overlapping'], 0)
        self.assertEqual(row['selected_overlapping'], 0)

    def test_only_the_exact_equivalent_flags_mutation_is_excluded_from_inventory_and_shards(self):
        name = 'crates/biomcp-fetch/src/cache.rs:76:47: replace | with ^ in Cache::owned_connection'
        nearby = [name.replace(':76:', ':77:'), name.replace('with ^', 'with &')]
        inventory = json.loads((self.root / 'native-inventory.json').read_text())
        inventory.extend(dict(name=value, file=inventory[0]['file'], span=inventory[0]['span'])
                         for value in [name, *nearby])
        (self.root / 'native-inventory.json').write_text(json.dumps(inventory))
        value = self.prepare('--cost-seconds', '1', '--baseline-seconds', '1')
        self.assertNotIn(name, value['inventory'])
        self.assertTrue(set(nearby) <= set(value['selected']))
        self.call('shard', '--plan', self.plan, '--index', 0)
        calls = [json.loads(line)['args'] for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        exclusions = [args[args.index('--exclude-re') + 1] for args in calls if '--exclude-re' in args]
        self.assertEqual(len(exclusions), 3)  # Planning, shard discovery, shard execution.
        self.assertEqual(len(set(exclusions)), 1)

    def test_candidate_survivors_fail_collection_and_stay_in_the_report(self):
        value = self.prepare('--measure')
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.plan.write_text(json.dumps(dict(value, calibration=False)))
        self.call('collect', '--plan', self.plan, ok=False)
        self.assertTrue(self.report()['survivors'])
        self.assertFalse(self.report()['errors'])

    def test_candidate_cut_off_by_the_deadline_fails_collection(self):
        value = self.prepare('--measure')
        self.plan.write_text(json.dumps(dict(value, calibration=False)))
        self.env['FAKE_MODE'] = 'interrupted'
        command = self.deadline_runner(self.output / 'shard-0/mutants.out/outcomes.json')
        subprocess.run([*command, 'shard', '--plan', str(self.plan), '--index', '0'],
                       cwd=self.root, env=self.env, capture_output=True, text=True, timeout=machine_wait(15))
        outcomes = self.output / 'shard-0/mutants.out/outcomes.json'
        rows = json.loads(outcomes.read_text())['outcomes']
        outcomes.write_text(json.dumps(dict(outcomes=[
            row for row in rows if row['summary'] in ('Success', 'CaughtMutant')])))
        self.call('collect', '--plan', self.plan, ok=False)
        self.assertFalse(self.report()['errors'] or self.report()['survivors'])

    def test_native_exit_cannot_hide_missing_selected_outcomes(self):
        self.prepare('--measure')
        self.env['FAKE_MODE'] = 'omitted'
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.call('collect', '--plan', self.plan, ok=False)
        self.assertIn('omitted selected', ' '.join(self.report()['errors']))

    def test_wider_native_selection_stops_before_any_build_or_mutation(self):
        self.prepare('--measure')
        self.env['FAKE_MODE'] = 'selection-drift'
        result = self.call('shard', '--plan', self.plan, '--index', 0, ok=False)
        self.assertIn('exact plan', result.stderr)
        calls = [json.loads(line) for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        self.assertFalse(any('--shard' in row['args'] for row in calls))
        check = json.loads((self.output / 'shard-0/selection-check.json').read_text())
        self.assertEqual((check['expected'], check['observed'], check['exact']), (20, 24, False))
        self.assertIn('--file', check['argv'])

    def test_rehearsal_records_calibration_survivors_and_collection_errors(self):
        self.env['FAKE_MODE'] = 'calibration-survivor'
        self.prepare('--measure')
        self.call('shard', '--plan', self.plan, '--index', 0)
        stage = self.root / 'stage.json'
        command = [sys.executable, str(self.root / 'release/rehearse.py'), 'mutation',
                   '--report', str(stage), '--', 'collect', '--plan', str(self.plan)]
        for broken in (False, True):
            if broken:
                (self.output / 'shard-0/command.json').unlink()
            result = subprocess.run(command, cwd=self.root, env=self.env,
                                    capture_output=True, text=True, timeout=machine_wait(15))
            self.assertEqual(result.returncode, int(broken), result.stderr)
            self.assertEqual(json.loads(stage.read_text()),
                             [dict(stage='mutation', exit=int(broken))])
            self.assertTrue(self.report()['errors'] if broken else self.report()['survivors'])

    def test_failed_baseline_and_missing_shards_are_errors(self):
        self.prepare('--cost-seconds', 200, '--baseline-seconds', 600, '--shards', 2)
        self.env['FAKE_MODE'] = 'baseline-failure'
        self.call('shard', '--plan', self.plan, '--index', 0, ok=False)
        self.call('collect', '--plan', self.plan, ok=False)
        report = self.report()
        self.assertEqual(report['completed'], 0)
        self.assertEqual(len(report['unrun']), 24)
        self.assertIsNone(report['seconds_per_viable_mutant'])
        self.assertTrue(any('baseline' in error for error in report['errors']))
        self.assertTrue(any('Shard 1' in error for error in report['errors']))

    def test_deadline_preserves_partial_native_outcomes_without_fresh_budget(self):
        self.prepare('--measure')
        self.env['FAKE_MODE'] = 'interrupted'
        command = self.deadline_runner(self.output / 'shard-0/mutants.out/outcomes.json')
        result = subprocess.run([*command, 'shard', '--plan', str(self.plan), '--index', '0'],
                                cwd=self.root, env=self.env, capture_output=True, text=True, timeout=machine_wait(15))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assert_shared_deadline_wait()
        self.call('collect', '--plan', self.plan, ok=False)
        report = self.report()
        self.assertEqual(report['completed'], 3)
        self.assertFalse(report['calibration_complete'])
        self.assertEqual(len(report['unrun']), 20)
        command = json.loads((self.output / 'shard-0/command.json').read_text())
        self.assertIsNone(command['exit'])

    def test_version_check_obeys_the_shared_deadline(self):
        self.env['FAKE_MODE'] = 'version-hang'
        for remaining in (2, -1):
            with self.subTest(remaining=remaining):
                output = self.root / f'version-deadline-{remaining}'
                log = self.root / 'cargo-calls.jsonl'
                log.unlink(missing_ok=True)
                result = self.call('plan', '--previous', self.previous, '--output', output,
                                   '--started', time.time() - 90 * 60 + remaining,
                                   '--measure', ok=False)
                self.assertIn('Install the pinned cargo-mutants before planning', result.stderr)
                self.assertFalse((output / 'plan.json').exists())
                calls = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
                self.assertIn(len(calls), (0, 1) if remaining > 0 else (0,))
                for call in calls:
                    self.assertEqual(call['args'], ['mutants', '--version'])

    def test_expired_shard_lists_every_mutant_as_unrun(self):
        self.prepare('--measure')
        value = json.loads(self.plan.read_text())
        value['deadline'] = time.time() - 1
        self.plan.write_text(json.dumps(value))
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.call('collect', '--plan', self.plan, ok=False)
        self.assertEqual(len(self.report()['unrun']), 24)
        self.assertEqual(self.report()['completed'], 0)
        self.assertFalse(self.report()['calibration_complete'])

    def test_candidate_scope_reserves_setup_and_baseline_cost(self):
        value = self.prepare('--cost-seconds', 100, '--baseline-seconds', 4000,
                             started=time.time() - 600)
        self.assertIn(len(value['selected']), (7, 8))
        self.assertLessEqual(len(value['selected']) * 100 + 4000 + 600, 90 * 60)

    def test_tool_drift_and_changed_source_reject_execution(self):
        self.prepare('--measure')
        self.env['FAKE_VERSION'] = '0.0.0'
        result = self.call('shard', '--plan', self.plan, '--index', 0, ok=False)
        self.assertIn('pinned', result.stderr)
        self.env.pop('FAKE_VERSION')
        self.source('crates/biomcp-query/src/status.rs', 'fn broken() {}\n')
        result = self.call('shard', '--plan', self.plan, '--index', 0, ok=False)
        self.assertIn('source differs', result.stderr)

    def test_list_stderr_warnings_stay_out_of_json_and_go_to_stderr_log(self):
        warning = ' WARN referent of mod not found definition_site="crates/biomcp-adapters/src/civic/conversions.rs:3:1"'
        self.env['FAKE_LIST_STDERR'] = warning
        value = self.prepare('--measure')
        self.assertEqual(len(value['selected']), 20)
        self.assertIsInstance(json.loads((self.output / 'inventory.json').read_text()), list)
        self.assertIn(warning, (self.output / 'inventory.stderr.log').read_text())
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.assertIsInstance(json.loads((self.output / 'shard-0/selection.json').read_text()), list)
        self.assertIn(warning, (self.output / 'shard-0/selection.stderr.log').read_text())
        calls = [json.loads(line)['args'] for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        list_calls = [args for args in calls if '--list' in args]
        self.assertEqual(len(list_calls), 2)
        for args in list_calls:
            self.assertIn('--level', args)
            self.assertEqual(args[args.index('--level') + 1], 'error')

    def test_exact_duplicate_mutants_deduplicate_across_plan_shard_and_collect(self):
        inventory = json.loads((self.root / 'native-inventory.json').read_text())
        for row in inventory:
            row.update(replacement='false', diff='--- a\n+++ b\n',
                       function=dict(function_name='x', return_type='-> bool',
                                     span=dict(start=dict(line=1, column=1), end=dict(line=2, column=1))))
        # Repeat four rows identically, as cargo-mutants emits for cfg-gated #[path] modules.
        with_duplicates = inventory + [json.loads(json.dumps(row)) for row in inventory[:4]]
        (self.root / 'native-inventory.json').write_text(json.dumps(with_duplicates))
        value = self.prepare('--measure')
        self.assertEqual(len(value['inventory']), 24)
        self.assertEqual(len(set(value['inventory'])), 24)
        self.assertEqual(len(value['selected']), 20)
        by_file = {row['file']: row for row in value['selection']['files']}
        self.assertEqual(by_file['crates/biomcp-query/src/status.rs']['eligible'], 12)
        self.assertEqual(by_file['crates/biomcp-adapters/src/mapped.rs']['eligible'], 12)
        self.env['FAKE_MODE'] = 'caught-only'
        self.call('shard', '--plan', self.plan, '--index', 0)
        check = json.loads((self.output / 'shard-0/selection-check.json').read_text())
        self.assertEqual((check['expected'], check['observed'], check['exact']), (20, 20, True))
        self.call('collect', '--plan', self.plan)
        report = self.report()
        self.assertEqual(len(report['caught']), 20)
        self.assertEqual(report['completed'], 20)
        self.assertTrue(report['calibration_complete'])
        self.assertEqual(len(report['unrun']), 4)
        self.assertFalse(report['errors'])

    def test_duplicate_name_with_differing_fields_still_fails_plan_and_shard(self):
        base = json.loads((self.root / 'native-inventory.json').read_text())
        for field, mutate in (
            ('span', lambda row: row['span']['end'].__setitem__('column', row['span']['end']['column'] + 1)),
            ('replacement', lambda row: row.__setitem__('replacement', 'true')),
        ):
            with self.subTest(field=field):
                rows = json.loads(json.dumps(base))
                conflict = json.loads(json.dumps(rows[0]))
                mutate(conflict)
                rows.append(conflict)
                (self.root / 'native-inventory.json').write_text(json.dumps(rows))
                result = self.call('plan', '--previous', self.previous,
                                   '--output', self.root / f'conflict-{field}',
                                   '--started', time.time(), '--measure', ok=False)
                self.assertIn('Native mutation inventory has duplicate names', result.stderr)
        (self.root / 'native-inventory.json').write_text(json.dumps(base))
        self.prepare('--measure')
        self.env['FAKE_MODE'] = 'selection-collision'
        result = self.call('shard', '--plan', self.plan, '--index', 0, ok=False)
        self.assertIn('Native mutation inventory has duplicate names', result.stderr)
        calls = [json.loads(line) for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        self.assertFalse(any('--shard' in row['args'] for row in calls))

    def test_collect_handles_duplicate_outcomes_without_hiding_failures_or_conflicts(self):
        value = self.prepare('--cost-seconds', '10', '--baseline-seconds', '10', '--shards', '2')
        self.plan.write_text(json.dumps(dict(value, calibration=False)))
        self.env['FAKE_MODE'] = 'caught-only'
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.call('shard', '--plan', self.plan, '--index', 1)
        outcomes_0 = self.output / 'shard-0/mutants.out/outcomes.json'
        outcomes_1 = self.output / 'shard-1/mutants.out/outcomes.json'
        original_0 = json.loads(outcomes_0.read_text())['outcomes']
        original_1 = json.loads(outcomes_1.read_text())['outcomes']

        # Identical duplicate CaughtMutant within a shard and across shards succeeds without double counting.
        dup_row = json.loads(json.dumps(original_0[1]))
        dup_row['phase_results'][0]['duration'] = 3
        outcomes_0.write_text(json.dumps(dict(outcomes=original_0 + [dup_row])))
        self.call('collect', '--plan', self.plan)
        report = self.report()
        self.assertEqual(len(report['caught']), len(value['selected']))
        self.assertEqual(report['completed'], len(value['selected']))
        self.assertFalse(report['errors'] or report['survivors'] or report['timeouts'] or report['unrun'])

        # Identical duplicate MissedMutant still fails candidate collection and stays in survivors once.
        survivor_rows = json.loads(json.dumps(original_0))
        survivor_rows[1]['summary'] = 'MissedMutant'
        survivor_dup = json.loads(json.dumps(survivor_rows[1]))
        outcomes_0.write_text(json.dumps(dict(outcomes=survivor_rows + [survivor_dup])))
        survivor_1 = json.loads(json.dumps(original_1))
        survivor_1[1]['summary'] = 'MissedMutant'
        outcomes_1.write_text(json.dumps(dict(outcomes=survivor_1)))
        self.call('collect', '--plan', self.plan, ok=False)
        report = self.report()
        self.assertEqual(report['survivors'], [survivor_rows[1]['scenario']['Mutant']['name']])
        self.assertFalse(report['errors'])

        # Identical duplicate Timeout still fails candidate collection and stays in timeouts once.
        timeout_rows = json.loads(json.dumps(original_0))
        timeout_rows[1]['summary'] = 'Timeout'
        timeout_dup = json.loads(json.dumps(timeout_rows[1]))
        outcomes_0.write_text(json.dumps(dict(outcomes=timeout_rows + [timeout_dup])))
        timeout_1 = json.loads(json.dumps(original_1))
        timeout_1[1]['summary'] = 'Timeout'
        outcomes_1.write_text(json.dumps(dict(outcomes=timeout_1)))
        self.call('collect', '--plan', self.plan, ok=False)
        report = self.report()
        self.assertEqual(report['timeouts'], [timeout_rows[1]['scenario']['Mutant']['name']])
        self.assertFalse(report['errors'])

        # Conflicting duplicate outcomes (CaughtMutant vs MissedMutant, CaughtMutant vs Timeout) must fail.
        for other_summary in ('MissedMutant', 'Timeout'):
            with self.subTest(conflict=other_summary):
                outcomes_0.write_text(json.dumps(dict(outcomes=original_0)))
                conflict_1 = json.loads(json.dumps(original_1))
                conflict_1[1]['summary'] = other_summary
                outcomes_1.write_text(json.dumps(dict(outcomes=conflict_1)))
                result = self.call('collect', '--plan', self.plan, ok=False)
                self.assertIn('Conflicting native outcomes', result.stderr)

        # Duplicate name with differing mutant metadata must still fail.
        outcomes_0.write_text(json.dumps(dict(outcomes=original_0)))
        diff_mutant = json.loads(json.dumps(original_1))
        diff_mutant[1]['scenario']['Mutant']['span']['end']['column'] += 1
        outcomes_1.write_text(json.dumps(dict(outcomes=diff_mutant)))
        result = self.call('collect', '--plan', self.plan, ok=False)
        self.assertIn('Unexpected or repeated native mutant', result.stderr)

        # Duplicate outcome for one mutant cannot hide an unrun selected mutant.
        missing_rows = json.loads(json.dumps(original_0[:-1])) + [dup_row]
        outcomes_0.write_text(json.dumps(dict(outcomes=missing_rows)))
        outcomes_1.write_text(json.dumps(dict(outcomes=missing_rows)))
        self.call('collect', '--plan', self.plan, ok=False)
        report = self.report()
        self.assertIn(original_0[-1]['scenario']['Mutant']['name'], report['unrun'])
        self.assertIn('omitted selected', ' '.join(report['errors']))

    def struct_field_mutant(self, file, line, field):
        return dict(
            name=f'{file}:{line}:9: delete field {field} from struct Config expression',
            file=file,
            package='biomcp-query',
            genre='StructField',
            span=dict(start=dict(line=line, column=9), end=dict(line=line, column=20)),
        )

    def test_structfield_filter_bypass_succeeds_in_shard_and_collect_without_distorting_metrics(self):
        mapped = 'crates/biomcp-adapters/src/mapped.rs'
        inventory = json.loads((self.root / 'native-inventory.json').read_text())
        extra_b = self.struct_field_mutant(mapped, 50, 'beta')
        extra_a = self.struct_field_mutant(mapped, 40, 'alpha')
        inventory.extend([extra_b, extra_a])
        (self.root / 'native-inventory.json').write_text(json.dumps(inventory))
        # Select 4 mutants from mapped.rs so the two trailing StructField mutants stay unselected.
        value = self.prepare('--cost-seconds', '1000', '--baseline-seconds', '1000')
        self.assertEqual(len(value['selected']), 4)
        self.assertNotIn(extra_a['name'], value['selected'])
        self.assertNotIn(extra_b['name'], value['selected'])
        self.env['FAKE_MODE'] = 'structfield-survivors'
        self.call('shard', '--plan', self.plan, '--index', 0)
        check = json.loads((self.output / 'shard-0/selection-check.json').read_text())
        self.assertEqual(check['exact'], True)
        self.assertEqual(check['expected'], 4)
        self.assertEqual(check['observed'], 6)
        self.assertEqual(check['extra_struct_field'], sorted([extra_a['name'], extra_b['name']]))
        # Candidate run passes even though leaked unselected StructField mutants survived.
        self.call('collect', '--plan', self.plan)
        report = self.report()
        self.assertEqual(len(report['caught']), 4)
        self.assertEqual(report['survivors'], [])
        self.assertEqual(report['timeouts'], [])
        self.assertEqual(report['errors'], [])
        self.assertEqual(report['completed'], 4)
        self.assertEqual(report['seconds_per_viable_mutant'], 2.0)
        self.assertEqual(len(report['phases']), 4)
        self.assertEqual(set(report['unrun']), set(value['inventory']) - set(value['selected']))
        self.assertEqual(
            report['extra_unfilterable'],
            [
                dict(name=extra_b['name'], summary='MissedMutant'),
                dict(name=extra_a['name'], summary='MissedMutant'),
            ],
        )
        # Calibration completeness also remains exact when 20 planned mutants complete alongside extras.
        cal_output = self.root / 'calibration-structfield'
        cal_plan = cal_output / 'plan.json'
        status = 'crates/biomcp-query/src/status.rs'
        cal_extra = self.struct_field_mutant(status, 40, 'gamma')
        (self.root / 'native-inventory.json').write_text(json.dumps(inventory[:-2] + [cal_extra]))
        self.call('plan', '--previous', self.previous, '--output', cal_output,
                  '--started', time.time(), '--measure')
        cal_value = json.loads(cal_plan.read_text())
        self.assertNotIn(cal_extra['name'], cal_value['selected'])
        self.call('shard', '--plan', cal_plan, '--index', 0)
        self.call('collect', '--plan', cal_plan)
        cal_report = json.loads((cal_output / 'mutation-report.json').read_text())
        self.assertEqual(cal_report['completed'], 20)
        self.assertTrue(cal_report['calibration_complete'])
        self.assertEqual(cal_report['seconds_per_viable_mutant'], 2.0)
        self.assertEqual(cal_report['extra_unfilterable'],
                         [dict(name=cal_extra['name'], summary='MissedMutant')])

    def test_structfield_bypass_still_rejects_non_structfield_out_of_scope_missing_or_altered(self):
        mapped = 'crates/biomcp-adapters/src/mapped.rs'
        # status.rs is in the plan scope, but all 4 selected mutants come from mapped.rs,
        # so status.rs is outside the shard's selected files.
        out_of_scope = 'crates/biomcp-query/src/status.rs'
        base = json.loads((self.root / 'native-inventory.json').read_text())
        in_scope_sf = self.struct_field_mutant(mapped, 40, 'alpha')
        out_of_scope_sf = self.struct_field_mutant(out_of_scope, 10, 'remote')
        cases = (
            ('structfield-plus-fnvalue', [in_scope_sf]),
            ('structfield-out-of-scope', [out_of_scope_sf]),
            ('structfield-missing-planned', [in_scope_sf]),
            ('structfield-altered-planned', [in_scope_sf]),
        )
        for mode, extra_rows in cases:
            with self.subTest(mode=mode):
                (self.root / 'native-inventory.json').write_text(json.dumps(base + extra_rows))
                output = self.root / f'reject-{mode}'
                plan = output / 'plan.json'
                log = self.root / 'cargo-calls.jsonl'
                log.unlink(missing_ok=True)
                self.env.pop('FAKE_MODE', None)
                self.call('plan', '--previous', self.previous, '--output', output,
                          '--started', time.time(), '--cost-seconds', '1000', '--baseline-seconds', '1000')
                self.env['FAKE_MODE'] = mode
                result = self.call('shard', '--plan', plan, '--index', 0, ok=False)
                self.assertIn('exact plan', result.stderr)
                calls = [json.loads(line) for line in log.read_text().splitlines()]
                self.assertFalse(any('--shard' in row['args'] for row in calls))
                check = json.loads((output / 'shard-0/selection-check.json').read_text())
                self.assertFalse(check['exact'])

    def test_collect_structfield_enforcement_dedup_conflicts_unrecorded_and_selected_survivor(self):
        mapped = 'crates/biomcp-adapters/src/mapped.rs'
        base = json.loads((self.root / 'native-inventory.json').read_text())
        selected_sf = self.struct_field_mutant(mapped, 1, 'chosen')
        unselected_sf = self.struct_field_mutant(mapped, 40, 'extra')
        unrecorded_sf = self.struct_field_mutant(mapped, 50, 'unrecorded')
        # Put selected_sf first in mapped.rs on the changed line so it is selected.
        inventory = [selected_sf] + base + [unselected_sf]
        (self.root / 'native-inventory.json').write_text(json.dumps(inventory))
        value = self.prepare('--cost-seconds', '1000', '--baseline-seconds', '1000')
        self.assertIn(selected_sf['name'], value['selected'])
        self.assertNotIn(unselected_sf['name'], value['selected'])

        # Selected StructField surviving still fails candidate collection; unselected goes to extra_unfilterable.
        self.env['FAKE_MODE'] = 'structfield-survivors'
        self.call('shard', '--plan', self.plan, '--index', 0)
        check_path = self.output / 'shard-0/selection-check.json'
        check = json.loads(check_path.read_text())
        self.assertEqual(check['extra_struct_field'], [unselected_sf['name']])
        self.call('collect', '--plan', self.plan, ok=False)
        report = self.report()
        self.assertEqual(report['survivors'], [selected_sf['name']])
        self.assertEqual(report['extra_unfilterable'],
                         [dict(name=unselected_sf['name'], summary='MissedMutant')])
        self.assertEqual(report['errors'], [])

        outcomes_path = self.output / 'shard-0/mutants.out/outcomes.json'
        original = json.loads(outcomes_path.read_text())['outcomes']
        # Flip the selected StructField mutant to CaughtMutant so candidate collection can pass.
        passing = json.loads(json.dumps(original))
        for row in passing:
            if row['scenario'] != 'Baseline' and row['scenario']['Mutant']['name'] == selected_sf['name']:
                row['summary'] = 'CaughtMutant'
        extra_outcome = next(
            row for row in passing
            if row['scenario'] != 'Baseline' and row['scenario']['Mutant']['name'] == unselected_sf['name']
        )

        # Identical duplicate extra_struct_field outcome deduplicates cleanly.
        outcomes_path.write_text(json.dumps(dict(outcomes=passing + [json.loads(json.dumps(extra_outcome))])))
        self.call('collect', '--plan', self.plan)
        report = self.report()
        self.assertEqual(report['extra_unfilterable'],
                         [dict(name=unselected_sf['name'], summary='MissedMutant')])
        self.assertEqual(report['completed'], len(value['selected']))

        # Conflicting duplicate extra_struct_field outcome fails collection.
        conflict = json.loads(json.dumps(extra_outcome))
        conflict['summary'] = 'CaughtMutant'
        outcomes_path.write_text(json.dumps(dict(outcomes=passing + [conflict])))
        result = self.call('collect', '--plan', self.plan, ok=False)
        self.assertIn('Conflicting native outcomes', result.stderr)

        # Differing metadata on repeated extra_struct_field outcome fails collection.
        altered = json.loads(json.dumps(extra_outcome))
        altered['scenario']['Mutant']['span']['end']['column'] += 1
        outcomes_path.write_text(json.dumps(dict(outcomes=passing + [altered])))
        result = self.call('collect', '--plan', self.plan, ok=False)
        self.assertIn('Unexpected or repeated native mutant', result.stderr)

        # Unrecorded StructField outcome fails collection.
        unrecorded_row = json.loads(json.dumps(extra_outcome))
        unrecorded_row['scenario']['Mutant'] = unrecorded_sf
        outcomes_path.write_text(json.dumps(dict(outcomes=passing + [unrecorded_row])))
        result = self.call('collect', '--plan', self.plan, ok=False)
        self.assertIn('Unexpected or repeated native mutant', result.stderr)

        # Non-StructField unexpected outcome still fails even if its name is listed in extra_struct_field.
        non_sf = next(row for row in base if row['name'] not in value['selected'])
        non_sf_row = json.loads(json.dumps(extra_outcome))
        non_sf_row['scenario']['Mutant'] = non_sf
        tampered_check = json.loads(json.dumps(check))
        tampered_check['extra_struct_field'].append(non_sf['name'])
        check_path.write_text(json.dumps(tampered_check))
        outcomes_path.write_text(json.dumps(dict(outcomes=passing + [non_sf_row])))
        result = self.call('collect', '--plan', self.plan, ok=False)
        self.assertIn('Unexpected or repeated native mutant', result.stderr)

        # Absent selection-check.json defaults extra_struct_field to empty and rejects extra StructField.
        check_path.unlink()
        outcomes_path.write_text(json.dumps(dict(outcomes=passing)))
        result = self.call('collect', '--plan', self.plan, ok=False)
        self.assertIn('Unexpected or repeated native mutant', result.stderr)

    def test_incomplete_calibration_and_zero_viable_mutants_exit_nonzero(self):
        # A calibration with a Timeout mutant leaves calibration_complete false and must exit non-zero.
        self.prepare('--measure')
        self.env['FAKE_MODE'] = 'mixed'
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.call('collect', '--plan', self.plan, ok=False)
        report = self.report()
        self.assertEqual(report['completed'], 19)
        self.assertFalse(report['calibration_complete'])

        # A calibration where all mutants are Unviable has 0 viable mutants and must exit non-zero.
        unviable_cal = self.root / 'unviable-cal'
        self.call('plan', '--previous', self.previous, '--output', unviable_cal,
                  '--started', time.time(), '--measure')
        self.env['FAKE_MODE'] = 'all-unviable'
        self.call('shard', '--plan', unviable_cal / 'plan.json', '--index', 0)
        self.call('collect', '--plan', unviable_cal / 'plan.json', ok=False)
        cal_report = json.loads((unviable_cal / 'mutation-report.json').read_text())
        self.assertEqual(cal_report['completed'], 20)
        self.assertIsNone(cal_report['seconds_per_viable_mutant'])
        self.assertFalse(cal_report['calibration_complete'])

        # A candidate run with 0 viable mutants must also fail closed instead of exiting 0.
        unviable_cand = self.root / 'unviable-cand'
        self.call('plan', '--previous', self.previous, '--output', unviable_cand,
                  '--started', time.time(), '--cost-seconds', '1000', '--baseline-seconds', '1000')
        self.call('shard', '--plan', unviable_cand / 'plan.json', '--index', 0)
        self.call('collect', '--plan', unviable_cand / 'plan.json', ok=False)
        cand_report = json.loads((unviable_cand / 'mutation-report.json').read_text())
        self.assertEqual(cand_report['errors'], [])
        self.assertEqual(cand_report['survivors'], [])
        self.assertEqual(cand_report['timeouts'], [])
        self.assertEqual(len(cand_report['unviable']), 4)

    def test_crate_local_scope_targets_only_mutated_crates_without_cases(self):
        # Select 4 mutants from mapped.rs only, with --crate-local (alias for --scope crate).
        value = self.prepare('--cost-seconds', '1000', '--baseline-seconds', '1000', '--crate-local')
        self.assertEqual(value['scope'], 'crate')
        self.env['FAKE_MODE'] = 'caught-only'
        self.call('shard', '--plan', self.plan, '--index', 0)
        self.call('collect', '--plan', self.plan)
        self.assertEqual(self.report()['scope'], 'crate')
        calls = [json.loads(line)['args'] for line in (self.root / 'cargo-calls.jsonl').read_text().splitlines()]
        shard_run = next(args for args in calls if '--shard' in args)
        self.assertEqual([shard_run[i + 1] for i, arg in enumerate(shard_run) if arg == '--test-package'],
                         ['biomcp-adapters'])
        cargo_args = [arg.removeprefix('--cargo-arg=') for arg in shard_run if arg.startswith('--cargo-arg=')]
        self.assertEqual(cargo_args, ['--locked', '--lib', '--test=adapters',
                                      '--test=mapped_refusals', '--package=biomcp-adapters'])
        self.assertNotIn('--test=cases', cargo_args)

        # Direct arg construction for bin-only and mixed crates omits --test=cases.
        sys.path.insert(0, str(ROOT / 'release'))
        try:
            import mutations as mod
            bin_args = mod.native_args('crate', ['crates/biomcp/src/spell.rs'])
            self.assertEqual([bin_args[i + 1] for i, a in enumerate(bin_args) if a == '--test-package'], ['biomcp'])
            self.assertEqual([a.removeprefix('--cargo-arg=') for a in bin_args if a.startswith('--cargo-arg=')],
                             ['--locked', '--bin=biomcp', '--package=biomcp'])
            example_args = mod.native_args('crate', ['crates/biodata-convert-example/src/main.rs'])
            self.assertEqual([a.removeprefix('--cargo-arg=') for a in example_args if a.startswith('--cargo-arg=')],
                             ['--locked', '--bin=biodata-convert-example', '--test=convert_example',
                              '--package=biodata-convert-example'])
            full_args = mod.native_args('full', ['crates/biomcp-adapters/src/mapped.rs'])
            self.assertIn('--cargo-arg=--test=cases', full_args)
        finally:
            sys.path.remove(str(ROOT / 'release'))


if __name__ == '__main__':
    unittest.main()
