"""Repeat every real-time and multi-process check under CPU load; the first failure ends the run."""
import argparse
import concurrent.futures
import hashlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from release.test_wait import machine_wait

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / 'target/stress'
LOAD_PER_CORE = 1.5
ROUNDS = 5
CACHE_PROCESS_ROUNDS = 12
CACHE_PROCESS_AT_ONCE = 4
HANG_GUARD_SECONDS = 3600
CACHE_PROCESS = 'cache::cache_process::concurrent_first_opens_and_distinct_writes_survive_into_a_new_process'
# Each name is a module of its crate's one test program (1454).
FETCH_TESTS = ('cache', 'retries', 'transport', 'quotas', 'grpc_worker', 'grpc_persistence', 'bundle', 'batch', 'double_gzip', 'record', 'post')
QUERY_TESTS = ('article_rights', 'article_search', 'gene_resolution', 'health')
CASE_TRIALS = (
    'adverse-event-get/late-store-lock-keeps-fetched-faers-record',
    'article-fulltext/article/fulltext/pmid-detail-deadline.yaml',
    'article-search/article/search/europepmc-deadline-recovery.yaml',
    'article-search/article/search/pubmed-access-timeout.yaml',
    'article-search/current-store-opens-without-write-lock',
    'article-search/late-store-lock-keeps-fetched-items',
    'bundle-sync-time-limit/drug/sync-time-limit-raised.yaml',
    'bundle-sync-time-limit/drug/sync-time-limit.yaml',
    'cache-resilience/checked-gene-survives-write-contention',
    'cache-resilience/checked-protein-command-survives-write-contention',
    'cache-resilience/late-store-lock-keeps-fetched-application-number',
    'cache-resilience/late-store-lock-keeps-fetched-devices',
    'cache-resilience/late-store-lock-keeps-fetched-drugs',
    'cache-resilience/late-store-lock-keeps-fetched-narrative',
    'cache-resilience/late-store-lock-keeps-fetched-package-ndc',
    'cache-resilience/late-store-lock-keeps-fetched-product-ndc',
    'cache-resilience/late-store-lock-keeps-fetched-reactions',
    'cache-resilience/late-store-lock-keeps-fetched-rxcui',
    'cache-resilience/late-store-lock-keeps-fetched-spl-id',
    'cache-resilience/late-store-lock-keeps-fetched-spl-set-id',
    'cache-resilience/late-store-lock-keeps-fetched-unii',
    'cache-resilience/stale-replies-survive-unrelated-write-until-grace',
    'diagnostic-cdx/first-read-keeps-publisher-retry-after',
    'diagnostic-cdx/first-read-timeout-names-the-wait',
    'disease-gene-validity/first-read-keeps-download-failure',
    'disease-gene-validity/held-mondo-check-keeps-stored-curations',
    'disease-gene-validity/publisher-retry-expiry',
    'disease-gene-validity/timed-out-first-read-asks-for-sync',
    'disease-orphadata/sync-deadline-refetches-expired-download',
    'disease-orphadata/sync-deadline-retains-completed-download',
    'disease-seer/disease/seer-slow.yaml',
    'drug-name-search/search/drug-names/budget-label.yaml',
    'drug-name-search/search/drug-names/budget.yaml',
    'drug-name-search/search/drug-names/chembl-stalled.yaml',
    'drug-name-search/search/drug-names/unknown.yaml',
    'drug-name-search/slow-lookup-stays-complete-at-once',
    'drug-who-medicines/drug/who-pq-chembl-stalled.yaml',
    'fda-document-text/pdf-read-stopped-at-memory-cap',
    'fda-document-text/pdf-read-stopped-at-time-limit',
    'gene-bundle/gene/hgnc-first-read-deadline.yaml',
    'gene-clinvar/gene/sections/clinvar-budget.yaml',
    'gene-constraint/timed-out-first-read-asks-for-sync',
    'gene-protein/gene/sections/sequential-sources.yaml',
    'gene-sections/bundle-etag-refresh',
    'gene-sections/bundle-modified-refresh',
    'gene-sections/bundle-rate-limit-deadline',
    'gene-sections/bundle-rate-limit-short-retry',
    'gene-sections/gencc-first-publisher',
    'gene-sections/gencc-first-publisher-deadline',
    'maude-reports/late-store-lock-keeps-fetched-maude-record',
    'mcp-call-queue/hosted-call-waits-for-held-slot',
    'mcp-call-queue/hosted-client-that-leaves-gives-up-its-place',
    'mcp-call-queue/hosted-wait-ends-at-call-deadline',
    'mcp-call-queue/plain-http-call-waits-for-held-slot',
    'mcp-call-queue/stdio-burst-over-limit-completes',
    'mcp-call-queue/stdio-full-queue-refuses-at-once',
    'mcp-call-queue/stdio-wait-ends-at-call-deadline',
    'mcp-hosted/client-that-leaves-stops-running-call',
    'mcp-hosted/keys/public-wire-fallback',
    'mcp-hosted/served-surface-and-source-policy',
    'mcp-hosted/pacing/full-rate-keyless',
    'mcp-hosted/pacing/whole-call-deadline',
    'mcp-hosted/pdf-read-cap',
    'mcp-hosted/pdf-waits-for-a-short-read',
    'mcp-hosted/replay-partial-at-deadline',
    'mcp-http/catalog-cache-fields',
    'mcp-http/configured-capacity-and-refusals',
    'mcp-http/framing-resource-deadlines-and-shutdown',
    'mcp-http/host-origin-method-and-metadata-boundaries',
    'mcp-http/http-command-refusal-reasons',
    'mcp-http/ignored-interrupt-keeps-serving',
    'mcp-http/local-health-and-discovery',
    'mcp-http/refuse-maintenance-and-fresh-before-effects',
    'mcp-http/revisions-parity-and-concurrent-identities',
    'mcp-http/saved-work-disabled',
    'mcp-http/start-errors',
    'mcp-http/storage-refusal-and-nonlocal-bind',
    'mcp-http/tool-dialects-and-transport-annotations',
    'mcp-parity/cancel-preserves-another-active-call',
    'mcp-parity/cancel-stops-work-and-frees-capacity',
    'mcp-parity/cancellation-suppresses-later-output',
    'mcp-parity/oversized-frame-drains-active-call',
    'protein-domains-complexes/protein/refused-domains.yaml',
    'protein-domains-complexes/protein/slow-domains.yaml',
    'protein-domains-complexes/slow-beside-other-sections',
    'protein-domains-complexes/slow-confirmed-nothing',
    'protein-domains-complexes/slow-refused-copy',
    'protein-domains-complexes/slow-refused-places',
    'protein-domains-complexes/slow-retry-after',
    'protein-domains-complexes/slow-second-question',
    'protein-domains-complexes/slow-short-limit',
    'protein-domains-complexes/slow-stored-copy',
    'protein-domains-complexes/slow-stored-day',
    'protein-search/protein/sequential-sources.yaml',
    'protein-search/protein/slow-uniprot.yaml',
    'protein-search/protein/stalled-uniprot.yaml',
    'source-controls/health-honors-command-timeout',
    'source-data-age/name-recovery/deadline',
    'study-get/count-deadline-marks-the-rest',
    'vaers-summary/adverse-event/vaers-slow-reply-hosted.yaml',
    'vaers-summary/adverse-event/vaers-slow-reply.yaml',
    'variant-identity/sections-share-request-deadline',
    'variant-identity/variant/normalize-transcript-fit-deadline.yaml',
    'variant-identity/variant/normalize-transcript-fit-server-error.yaml',
    'variant-population/variant/population/gnomad-deadline.yaml',
)
TOOL_TRIALS = (
    'cache-resilience/hgnc-first-snapshot-recovers',
    'cache-resilience/hgnc-first-snapshot-wait-is-bounded',
    'cache-resilience/hgnc-trials-after-killed-sync',
    'mcp-http/early-close-is-rejected',
)
# The cases runner registers these exact names only on Linux (runner/pdf_child.rs).
LINUX_ONLY_CHECKS = {
    'cases/fda-document-text/pdf-read-stopped-at-memory-cap',
    'cases/mcp-hosted/pdf-read-cap',
    'cases/mcp-hosted/pdf-waits-for-a-short-read',
}


def checks():
    """Name every concurrency, SQLite, timeout, and resource-limit check; --only selects by prefix."""
    listed = {'first-open': None, 'cache-process': None}
    listed.update({f'fetch/{name}': ('fetch', name) for name in FETCH_TESTS})
    listed.update({f'query/{name}': ('query', name) for name in QUERY_TESTS})
    listed['fetch/dns-deadline'] = ('biomcp_fetch', 'grpc::control::tests::stalled_dns_returns_at_deadline_without_starting_a_stream')
    listed['fetch/cache-contention'] = ('biomcp_fetch', 'cache::contention')
    listed['fetch/quota-expiry'] = ('biomcp_fetch', 'quota::limiter::tests')
    listed['fetch/retry-after-parser'] = ('biomcp_fetch', 'retry_after_boundaries_accept_only_seconds_and_http_dates')
    listed['cases/http-call-unit'] = ('biomcp/unit', 'mcp::http::call::tests')
    listed['query/store-privacy'] = (
        'biomcp_query', 'public_stores_remain_shared_and_legacy_licensed_rows_require_ownership')
    listed['query/sqlite-wait-cap'] = (
        'biomcp_query', 'query_connections_keep_virtual_sqlite_waits_zero_and_live_waits_bounded')
    listed.update({f'cases/{name}': ('cases', name) for name in CASE_TRIALS})
    listed.update({f'tools/{name}': ('tools', name) for name in TOOL_TRIALS})
    return listed


def booked_cores(environ=None):
    """Honor RELAY_JOB_CORES before legacy PM_JOB_CORES, falling back to CPU count."""
    env = os.environ if environ is None else environ
    for key in ('RELAY_JOB_CORES', 'PM_JOB_CORES'):
        raw = env.get(key, '').strip()
        if raw:
            value = float(raw)
            if not math.isfinite(value) or value <= 0:
                raise ValueError(f'{key} must be a positive finite number')
            return value
    return float(os.cpu_count() or 1)


def bounded_threads(cores, environ=None):
    """Bound per-binary Rust test threads to the booked cores and any narrower caller limit."""
    env = os.environ if environ is None else environ
    cap = max(1, math.floor(cores))
    raw = env.get('RUST_TEST_THREADS', '').strip()
    if raw.isascii() and raw.isdecimal() and int(raw) > 0:
        return min(cap, int(raw))
    return cap


def configured_rounds(cli_rounds, environ=None):
    """Return CLI --rounds, else ROUNDS env var when set, else default ROUNDS."""
    if cli_rounds is not None:
        if cli_rounds < 1:
            raise ValueError('--rounds must be at least 1')
        return cli_rounds, True
    env = os.environ if environ is None else environ
    raw = env.get('ROUNDS', '').strip()
    if not raw:
        return ROUNDS, False
    try:
        value = int(raw)
    except ValueError as error:
        raise ValueError('ROUNDS must be an integer >= 1') from error
    if value < 1:
        raise ValueError('ROUNDS must be an integer >= 1')
    return value, True


def executables(build):
    if build is None:
        return {}
    return {executable_key(row): row['executable']
            for line in Path(build).read_text().splitlines()
            if line.startswith('{') and (row := json.loads(line)).get('reason') == 'compiler-artifact'
            and row.get('executable')}


def executable_key(row):
    target = row['target']
    if target['kind'] == ['bin'] and row.get('profile', {}).get('test'):
        return f"{target['name']}/unit"
    return target['name']


def command(name, spec, built, binary, threads=2):
    if name == 'first-open':
        target = Path(binary or built['biomcp']).resolve(strict=True)
        digest = hashlib.sha256(target.read_bytes()).hexdigest()
        source = 'supplied binary' if binary else subprocess.check_output(
            ['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
        return [sys.executable, 'scripts/cache_installed_first_open.py', str(target), digest,
                str(OUTPUT / 'first-open' / str(time.time_ns())), '--artifact', 'stress run',
                '--source', source]
    if name == 'cache-process':
        return [built['fetch'], '--exact', CACHE_PROCESS, '--nocapture']
    if isinstance(spec, list):
        return spec
    kind, value = spec
    if kind in ('fetch', 'query'):
        return [built[kind], '--exact', *module_tests(built[kind], value), '--test-threads', str(threads)]
    if kind == 'cases':
        return [built['cases'], value, '--exact']
    if kind == 'cases-batch':
        return [built['cases'], '--test-threads', str(threads)]
    if kind == 'tools':
        return [built['tools'], '--proofs', value, '--exact']
    return [built[kind], value, '--test-threads', str(threads)]


def execution_plan(selected):
    """Batch multiple cases/* trials into one cases invocation per round via BIOMCP_CASE_FILTERS."""
    case_names = [spec[1] for spec in selected.values()
                  if isinstance(spec, tuple) and spec[0] == 'cases']
    if len(case_names) <= 1:
        return [(name, spec, 1, 1) for name, spec in selected.items()]
    plan, inserted = [], False
    for name, spec in selected.items():
        if isinstance(spec, tuple) and spec[0] == 'cases':
            if not inserted:
                plan.append(('cases/batch', ('cases-batch', tuple(case_names)),
                             len(case_names), len(case_names)))
                inserted = True
        else:
            plan.append((name, spec, 1, 1))
    return plan


def module_tests(program, module):
    """Name every test of one module of a crate's test program; a substring filter such as record::
    would also select bundle::set_record:: (1454). An empty module keeps a filter that runs no test,
    which run_once fails."""
    listed = subprocess.run([program, '--list', '--format', 'terse'], cwd=ROOT, capture_output=True,
                            text=True, check=True).stdout.splitlines()
    names = [line.removesuffix(': test') for line in listed
             if line.startswith(f'{module}::') and line.endswith(': test')]
    return names or [f'{module}::']


def sqlite_steps(log, diagnostics):
    """Return each SQLite operation and code a failed run recorded."""
    text = diagnostics.read_text(errors='replace') + log.read_text(errors='replace')
    steps = set()
    for record in re.findall(r'\{[^{}]*"operation"[^{}]*\}', text):
        row = json.loads(record)
        if 'primary_code' in row:
            steps.add((row['operation'], row['primary_code'], row['extended_code']))
        else:
            steps.add((row['operation'], row['retries'], row['elapsed_ms']))
    return sorted(steps, key=str)


def run_once(name, argv, path, threads=None, extra_env=None, min_tests=1):
    diagnostics = path.with_suffix('.sqlite.jsonl')
    path.parent.mkdir(parents=True, exist_ok=True)
    diagnostics.write_bytes(b'')
    env = dict(os.environ, BIOMCP_SQLITE_DIAGNOSTICS=str(diagnostics))
    if threads is not None:
        env['RUST_TEST_THREADS'] = str(threads)
    if extra_env:
        env.update(extra_env)
    started = time.monotonic()
    with path.open('wb') as output:
        try:
            status = subprocess.run(argv, cwd=ROOT, env=env, stdout=output, stderr=subprocess.STDOUT,
                                    timeout=machine_wait(HANG_GUARD_SECONDS)).returncode
        except subprocess.TimeoutExpired:
            status = 'hang-guard'
    # A libtest filter that matches fewer than min_tests fails closed.
    rust_check = name == 'cache-process' or name.startswith(('fetch/', 'query/', 'cases/', 'tools/'))
    if rust_check and not status:
        match = re.search(r'running ([1-9]\d*) tests?', path.read_text(errors='replace'))
        if not match or int(match.group(1)) < min_tests:
            status = 'no-tests'
    record = {'check': name, 'exit': status, 'elapsed_seconds': round(time.monotonic() - started, 3),
              'host_load': os.getloadavg(), 'log': str(path.relative_to(ROOT))}
    print(json.dumps(record), flush=True)
    if status:
        steps = sqlite_steps(path, diagnostics)
        for operation, primary, extended in steps:
            print(f'FAILED {name}: sqlite operation={operation} code={primary} extended={extended}', flush=True)
        if not steps:
            print(f'FAILED {name}: no SQLite step recorded', flush=True)
        print(''.join(path.read_text(errors='replace').splitlines(True)[-60:]), flush=True)
    return bool(status)


def run_check(name, spec, rounds, built, binary, threads=2, min_tests=1):
    """Run one check, stopping at its first failure: a failure is never retried."""
    at_once = CACHE_PROCESS_AT_ONCE if name == 'cache-process' else 1
    folder = OUTPUT / name
    extra_env = ({'BIOMCP_CASE_FILTERS': ' '.join(spec[1])}
                 if isinstance(spec, tuple) and spec[0] == 'cases-batch' else None)
    with concurrent.futures.ThreadPoolExecutor(max_workers=at_once) as pool:
        for first in range(0, rounds, at_once):
            indexes = range(first, min(first + at_once, rounds))
            runs = [(index, command(name, spec, built, binary, threads=threads)) for index in indexes]
            if any(pool.map(lambda run: run_once(name, run[1], folder / f'{run[0]:02}.log',
                                                 threads=threads, extra_env=extra_env, min_tests=min_tests), runs)):
                return False
    return True


SMALL_HOST_CPU_THRESHOLD = 8
SMALL_HOST_MAX_LOAD_WORKERS = 2


def load_worker_count(cores, host_cpus=None, environ=None):
    """Cap default load burners at 2 on small (<8-core) hosts; allow LOAD_WORKERS override."""
    env = os.environ if environ is None else environ
    raw = env.get('LOAD_WORKERS', '').strip()
    if raw:
        try:
            value = int(raw)
        except ValueError as error:
            raise ValueError('LOAD_WORKERS must be an integer >= 0') from error
        if value < 0:
            raise ValueError('LOAD_WORKERS must be an integer >= 0')
        return value
    cpus = (os.cpu_count() or 1) if host_cpus is None else host_cpus
    count = math.ceil(cores * LOAD_PER_CORE)
    if cpus < SMALL_HOST_CPU_THRESHOLD:
        return min(SMALL_HOST_MAX_LOAD_WORKERS, count)
    return count


def start_load(cores, workers=None):
    """Hold the job's booked cores at the set load, leaving the rest of the machine alone."""
    pinned = None
    if hasattr(os, 'sched_setaffinity'):
        pinned = sorted(os.sched_getaffinity(0))[:max(1, math.floor(cores))]
        os.sched_setaffinity(0, pinned)
    count = load_worker_count(cores) if workers is None else workers
    burners = [subprocess.Popen([sys.executable, '-c', 'while True: pass']) for _ in range(count)]
    return burners, pinned


def main(arguments=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('build', nargs='?', help='Cargo JSON build output naming the executables')
    parser.add_argument('--only', nargs='*', default=[], metavar='NAME',
                        help='whole name or prefix; the cases/ prefix is optional; --list shows the names')
    parser.add_argument('--rounds', type=int, help=f'repeats of each check; default ROUNDS env or {ROUNDS}')
    parser.add_argument('--binary', help='run first-open against this installed binary')
    parser.add_argument('--list', action='store_true', help='print check names and stop')
    args = parser.parse_args(arguments)
    try:
        base_rounds, explicit_rounds = configured_rounds(args.rounds)
    except ValueError as error:
        parser.error(str(error))
    listed = checks()
    if args.list:
        print('\n'.join(listed))
        return 0
    prefixes = tuple(item if any(name.startswith(item) for name in listed) else f'cases/{item}'
                     for item in args.only)
    selected = {name: spec for name, spec in listed.items()
                if not prefixes or name.startswith(prefixes)}
    unknown = [item for item, prefix in zip(args.only, prefixes)
               if not any(name.startswith(prefix) for name in selected)]
    if unknown or not selected:
        parser.error('no check named ' + ', '.join(unknown or ['in this selection']))
    built = executables(args.build)
    if sys.platform != 'linux':
        for name in sorted(selected.keys() & LINUX_ONLY_CHECKS):
            # Skip only what this platform's runner lacks, so the list can't hide a check that exists.
            listing = subprocess.run([*command(name, selected[name], built, args.binary), '--list'],
                                     cwd=ROOT, capture_output=True)
            if listing.returncode == 0:
                print(f'stress: {name} is listed as Linux only but exists on {sys.platform}; '
                      'remove it from LINUX_ONLY_CHECKS', flush=True)
                return 1
            print(f'stress: skipping {name} (Linux only)', flush=True)
            del selected[name]
    try:
        cores = booked_cores()
        workers = load_worker_count(cores)
    except ValueError as error:
        parser.error(str(error))
    threads = bounded_threads(cores)
    burners, pinned = start_load(cores, workers=workers) if selected else ([], None)
    print(json.dumps({'checks': len(selected), 'rounds': base_rounds, 'cores': cores,
                      'test_threads': threads, 'burners': len(burners), 'pinned': pinned,
                      'host_load': os.getloadavg()}), flush=True)
    finished = 0
    try:
        for name, spec, count, min_tests in execution_plan(selected):
            # first-open repeats fifty rounds of eight processes itself.
            rounds = 1 if name == 'first-open' else (
                base_rounds if explicit_rounds else (
                    CACHE_PROCESS_ROUNDS if name == 'cache-process' else base_rounds))
            if not run_check(name, spec, rounds, built, args.binary, threads=threads, min_tests=min_tests):
                print(f'stress: failed at {name} after {finished} passed checks', flush=True)
                return 1
            finished += count
    finally:
        for burner in burners:
            burner.terminate()
        for burner in burners:
            burner.wait()
    print(f'stress: {finished}/{len(selected)} checks passed', flush=True)
    return 0


if __name__ == '__main__':
    sys.exit(main())
