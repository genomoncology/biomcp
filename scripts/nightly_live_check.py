"""Run a few real commands against live sources and print one line per failure."""
import argparse
import json
import os
import re
import shlex
import subprocess
import sqlite3
import sys
import tempfile
import time

from hosted_store_age import hosted_bundles, stale_copies

# BRAF V600E profile 12 returns the mapped diagnostic evidence EID79.
CIVIC_PROFILE = '12'
CIVIC_EVIDENCE = 'EID79'
CIVIC_CHECK = ('get', 'variant', CIVIC_PROFILE, 'civic', '--civic-kind', 'evidence',
               '--section-limit', '1')

DAILYMED_CHECK = ('get', 'drug', 'Abrysvo', 'label', '--label-section', 'warnings_and_cautions:5.1')

# Distinct endpoints the basic searches and record lookups below do not reach.
NEW_ENDPOINT_CHECKS = (
    ('get', 'protein', 'P09874', 'chembl', '--section-limit', '1'),
    ('get', 'disease', 'ORPHA:119', 'xrefs', '--source', 'orphadata'),
    ('variant', 'normalize', '--source', 'variantvalidator', '--hgvs',
     'ENST00000397752.8:c.3028G>A', '--build', 'GRCh38'),
    ('search', 'drug', 'tolebrutinib', '--source', 'fda-crl', '--limit', '1'),
    ('get', 'drug', 'Keytruda', 'label', '--source', 'ema', '--label-section', '4.1'),
)

# Public, keyless commands only. Keep KEGG and LitSense out.
CHECKS = (
    ('get', 'gene', 'BRAF'),
    ('search', 'gene', 'KRAS'),
    ('search', 'variant', '--gene', 'EGFR', '--protein', 'L858R', '--build', 'GRCh37'),
    CIVIC_CHECK,
    ('search', 'article', 'AKT1 E17K'),
    ('article', 'citations', '17611497'),
    ('article', 'recommendations', '34096690', '--limit', '5'),
    ('search', 'trial', '--condition', 'melanoma', '--limit', '1'),
    ('get', 'trial', 'NCT04303780'),
    ('search', 'drug', 'imatinib', '--source', 'openfda-label', '--limit', '3'),
    ('get', 'drug', 'CHEMBL941', 'indications', '--source', 'chembl', '--section-limit', '1'),
    ('search', 'disease', 'breast cancer', '--source', 'ols', '--ontology', 'mondo', '--limit', '1'),
    ('get', 'disease', 'MONDO:0007254', 'synonyms', '--source', 'mydisease', '--section-limit', '2'),
    ('search', 'pathway', 'Signaling by EGFR'),
    ('search', 'grant', '--investigator', 'Pasi Janne', '--limit', '2'),
    ('get', 'pathway', 'R-HSA-5673001', 'summary'),
    ('search', 'protein', '--gene', 'EGFR', '--reviewed'),
    ('get', 'protein', 'P00533', '--section', 'function', '--section-limit', '2'),
    ('search', 'adverse-event', 'pembrolizumab', '--source', 'faers', '--limit', '1'),
    ('search', 'diagnostic', '--source', 'fda-device-recall', '--initiated-from', '2024-01-01',
     '--initiated-to', '2024-12-31', '--limit', '1'),
    ('search', 'cell-line', 'MOLM13'),
    ('get', 'cell-line', 'CVCL_0004', 'identity', '--section-limit', '2'),
    ('search', 'phenotype', 'headache', '--source', 'monarch'),
    ('search', 'gwas', '--variant', 'rs2981582'),
    DAILYMED_CHECK,
    *NEW_ENDPOINT_CHECKS,
    ('search', 'pgx', '--gene', 'DPYD', '--source', 'cpic'),
)
BUILD = ('cargo', 'build', '--locked', '-p', 'biomcp', '--message-format=json')
# Every published help example, run live page by page; docs-check replays the same examples.
HELP_EXAMPLES = ('cargo', 'test', '--locked', '-p', 'biomcp', '--test', 'cases',
                 'schema-discovery/help-examples', '--', '--exact', '--ignored')
HELP_CATALOG = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                            'site', 'src', 'data', 'help.json')
# Only these reach the product, so no source key can enter a check or its output.
PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')
ATTEMPT_LIMIT = 8192
TLS_MESSAGES = {
    "TLS verification failed: " + cause for cause in
    ("unknown issuer", "CA used as end entity", "name mismatch", "expired",
     "not yet valid", "revoked", "other")
}
REASON_LIMIT = 200
RETRY_WAIT = 30  # Pauses to wait before the second try.
DEFAULT_MAX_UPSTREAM_OUTAGES = 3
OUTAGE_REASONS = frozenset((
    'unavailable',
    'deadline-exceeded',
    'rate-limited',
    'timeout',
    'connection-reset',
    'connection-refused',
    'connection-error',
))
HTTP_5XX = re.compile(r'^http-5\d\d$')


def is_outage_reason(value):
    """Return True when a source failure reason reflects a transient upstream outage or timeout."""
    if not isinstance(value, str):
        return False
    token = value.strip().lower()
    return token in OUTAGE_REASONS or bool(HTTP_5XX.fullmatch(token))


def one_line(text):
    return ' '.join(str(text).split())[:REASON_LIMIT] or 'no output'


def build():
    """Return the built executable, or raise with the compiler's first error."""
    return build_products()[0]


def build_products():
    result = subprocess.run(BUILD, capture_output=True, text=True, check=False)
    executable, error = None, None
    libraries = {}
    for line in result.stdout.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        target = message.get('target') or {}
        if message.get('executable') and target.get('name') == 'biomcp':
            executable = message['executable']
        if message.get('reason') == 'compiler-artifact':
            for path in message.get('filenames', ()):
                if path.endswith('.rlib'):
                    libraries[target['name']] = path
        details = message.get('message') or {}
        if error is None and details.get('level') == 'error':
            error = details.get('message')
    if result.returncode or not executable:
        lines = result.stderr.strip().splitlines()
        raise ValueError(error or (lines[-1] if lines else 'exit ' + str(result.returncode)))
    if not os.path.isfile(executable) or not os.access(executable, os.X_OK):
        raise ValueError('missing or non-executable binary: ' + executable)
    return executable, libraries


def civic_reason(reply):
    if not any(row.get('source') == 'civic' and row.get('state') == 'ok'
               for row in reply.get('sources', [])):
        return 'no successful CIViC source read'
    missing_record = f'missing CIViC profile {CIVIC_PROFILE} evidence {CIVIC_EVIDENCE}'
    try:
        section = reply['result']['candidates'][0]['sections']['civic']
        profile = section['data']['profiles'][0]
        claim = profile['statements'][0]
        if (section['state'] != 'data' or profile['record']['id'] != CIVIC_PROFILE
                or claim['record']['id'] != CIVIC_EVIDENCE):
            return missing_record
    except (IndexError, KeyError, TypeError):
        return missing_record
    try:
        if (not claim.get('statement_unmapped')
                and claim['statement']['attribution']['record'] == CIVIC_EVIDENCE):
            return None
    except (KeyError, TypeError):
        pass
    return f'missing mapped CIViC statement for {CIVIC_EVIDENCE}'


def classify(result, args):
    """Classify one command reply as ('ok', None), ('outage', reason), or ('fail', reason)."""
    try:
        reply = json.loads(result.stdout)
    except ValueError:
        reply = None
    if not isinstance(reply, dict):
        return 'fail', 'exit {}: malformed reply'.format(result.returncode)
    status = reply.get('status')
    error = reply.get('error')
    if status == 'usage':
        if isinstance(error, dict):
            return 'fail', error.get('message', error.get('code', 'error reply'))
        return 'fail', 'exit {}, status usage'.format(result.returncode)
    failed_rows = [row for row in reply.get('sources', [])
                   if isinstance(row, dict) and row.get('state') == 'failed']
    if failed_rows:
        detail = ', '.join(row.get('source', 'unknown') + ': ' + row.get('reason', 'failed')
                           for row in failed_rows)
        if (status in ('failed', 'partial') and result.returncode in (0, 4)
                and all(is_outage_reason(row.get('reason')) for row in failed_rows)):
            return 'outage', detail
        return 'fail', detail
    if isinstance(error, dict):
        return 'fail', error.get('message', error.get('code', 'error reply'))
    if result.returncode or status != 'complete':
        return 'fail', 'exit {}, status {}'.format(result.returncode, status)
    page = reply.get('page')
    if isinstance(page, dict) and page.get('returned') == 0:
        return 'fail', 'no results'
    # Some searches have no top-level page, and an empty list may be left out of the reply.
    body = reply.get('result')
    if args[0] == 'search' and not (isinstance(body, dict) and body.get('items')):
        return 'fail', 'no results'
    if args == DAILYMED_CHECK:
        try:
            label = body['label']
            text = label['data']['text']
            if label['source'] == 'dailymed' and isinstance(text, str) and text.strip():
                return 'ok', None
        except (KeyError, TypeError):
            pass
        return 'fail', 'missing DailyMed section text'
    if args == CIVIC_CHECK:
        detail = civic_reason(reply)
        return ('fail', detail) if detail is not None else ('ok', None)
    return 'ok', None


def reason(result, args):
    """Name why a command failed from its reply, or return None when it answered."""
    kind, detail = classify(result, args)
    return None if kind == 'ok' else detail


def source_diagnostic(source):
    """Keep fixed status fields and recognized guidance, never source text."""
    row = {key: source[key][:128] for key in ('source', 'state', 'reason')
           if isinstance(source.get(key), str)}
    notices = source.get('notices', [])
    for notice in notices if isinstance(notices, list) else []:
        if not isinstance(notice, dict) or notice.get('kind') != 'request-guidance':
            continue
        if isinstance(notice.get('message'), str) and notice['message'] in TLS_MESSAGES:
            row['tls_guidance'] = notice['message']
        delay = notice.get('retry_after_seconds')
        if type(delay) is int and 0 <= delay <= 2**32:
            row['retry_after_seconds'] = delay
    return row


def attempt_record(args, attempt, started, result=None, failure=None):
    """Flush a bounded JSON record before any retry can replace the evidence."""
    row = {'kind': 'live-check-attempt', 'command': list(args), 'attempt': attempt,
           'elapsed_ms': round((time.monotonic() - started) * 1000),
           'exit_code': result.returncode if result is not None else None,
           'timeout': failure == 'timeout', 'malformed_reply': False, 'truncated': False,
           'sources': []}
    if result is not None:
        try:
            reply = json.loads(result.stdout)
        except ValueError:
            reply = None
        row['malformed_reply'] = not isinstance(reply, dict)
        if isinstance(reply, dict):
            if isinstance(reply.get('status'), str):
                row['status'] = reply['status'][:128]
                row['truncated'] |= len(reply['status']) > 128
            error = reply.get('error')
            if isinstance(error, dict) and isinstance(error.get('code'), str):
                row['error_code'] = error['code'][:128]
                row['truncated'] |= len(error['code']) > 128
            sources = reply.get('sources', [])
            if isinstance(sources, list):
                row['truncated'] |= len(sources) > 64
                row['truncated'] |= any(
                    isinstance(source, dict) and any(
                        isinstance(source.get(key), str) and len(source[key]) > 128
                        for key in ('source', 'state', 'reason')) for source in sources[:64])
                row['sources'] = [source_diagnostic(source) for source in sources[:64]
                                  if isinstance(source, dict)]
    if failure:
        row['process_error'] = failure
    encoded = json.dumps(row, separators=(',', ':'))
    while len(encoded.encode('utf-8')) > ATTEMPT_LIMIT:
        row['truncated'] = True
        row['sources'].pop()
        encoded = json.dumps(row, separators=(',', ':'))
    print(encoded, flush=True)


def check(executable, args, environment, timeout, attempt):
    started = time.monotonic()
    try:
        result = subprocess.run([executable, '--format', 'json', *args], env=environment,
                                capture_output=True, text=True, timeout=timeout, check=False)
    except subprocess.TimeoutExpired:
        attempt_record(args, attempt, started, failure='timeout')
        # A hung process returning no reply is always a hard failure, never an upstream outage.
        return 'fail', 'no reply in {} seconds'.format(timeout)
    except OSError as error:
        attempt_record(args, attempt, started, failure=type(error).__name__)
        return 'fail', str(error)
    attempt_record(args, attempt, started, result=result)
    return classify(result, args)


def check_hosted_store(path, libraries, required=False):
    """Return the hosted store's failure lines and a note when it has none."""
    if path is None:
        if required:
            return ['FAIL hosted store: missing required BIOMCP_HOSTED_STORE'], None
        return [], 'hosted store: not checked, set BIOMCP_HOSTED_STORE or pass --hosted-store'
    if not str(path).strip():
        return ['FAIL hosted store: hosted store path is empty'], None
    try:
        with tempfile.TemporaryDirectory(prefix='biomcp-store-check-') as folder:
            failures = stale_copies(path, hosted_bundles(libraries, folder), time.time())
    except (OSError, ValueError, subprocess.SubprocessError, sqlite3.Error) as error:
        return ['FAIL hosted store: ' + one_line(error)], None
    return failures, None if failures else 'hosted store: stored copies are within their refresh periods'


def check_help_examples(timeout, catalog=HELP_CATALOG):
    """Return one failure line per published help example that failed live, and a note."""
    if not catalog or not os.path.isfile(catalog):
        return ['FAIL help examples: missing required help catalog: ' + str(catalog)], None
    environment = {**os.environ, 'BIOMCP_HELP_EXAMPLES': 'live'}
    try:
        result = subprocess.run(HELP_EXAMPLES, env=environment, capture_output=True, text=True,
                                timeout=timeout, check=False)
    except subprocess.TimeoutExpired:
        return ['FAIL help examples: no result in {:.0f} seconds'.format(timeout)], None
    except OSError as error:
        return ['FAIL help examples: ' + one_line(error)], None
    # The runner prints each live failure as one line starting with FAIL and naming its sources.
    failures = [one_line(line) for line in result.stdout.splitlines() if line.startswith('FAIL ')]
    if result.returncode and not failures:
        lines = (result.stderr or result.stdout).strip().splitlines()
        failures = ['FAIL help examples: exit {}: {}'.format(
            result.returncode, one_line(lines[-1] if lines else 'no output'))]
    # Examples refused for want of a key or by a keyless rate limit follow this header.
    lines = result.stdout.splitlines()
    header = 'help examples not checked here, each with its reason:'
    skipped = []
    if header in lines:
        for line in lines[lines.index(header) + 1:]:
            if not line.startswith('help '):
                break
            skipped.append('  ' + one_line(line))
    if failures:
        return failures, '\n'.join(skipped) or None
    if skipped:
        return [], '\n'.join(['help examples: the others answered live; {} not checked:'.format(
            len(skipped)), *skipped])
    return [], 'help examples: every published example answered live'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pause', type=float, default=1.0, help='Seconds between commands')
    parser.add_argument('--timeout', type=float, default=120.0, help='Seconds for one command')
    parser.add_argument('--hosted-store', default=os.environ.get('BIOMCP_HOSTED_STORE'),
                        help='Hosted store SQLite file (or set BIOMCP_HOSTED_STORE)')
    parser.add_argument('--require-hosted-store', action='store_true',
                        help='Fail closed when BIOMCP_HOSTED_STORE / --hosted-store is not set')
    parser.add_argument('--help-catalog', default=HELP_CATALOG,
                        help='Path to site help.json required for live help examples')
    parser.add_argument('--max-upstream-outages', type=int, default=DEFAULT_MAX_UPSTREAM_OUTAGES,
                        help='Maximum transient upstream outages allowed before exiting non-zero')
    parser.add_argument('--help-timeout', type=float, default=3600.0,
                        help='Seconds to build and run every published help example')
    args = parser.parse_args()
    if args.max_upstream_outages < 0:
        parser.error('--max-upstream-outages must be >= 0')
    try:
        executable, libraries = build_products()
    except (OSError, ValueError) as error:
        print('FAIL {}: {}'.format(shlex.join(BUILD), one_line(error)))
        print('live check: not run, the build failed')
        return 1
    passed, outages, failures, retries, started = 0, [], [], [], time.monotonic()
    with tempfile.TemporaryDirectory(prefix='biomcp-live-check-') as home:
        environment = {name: os.environ[name] for name in PASSED_ENVIRONMENT if name in os.environ}
        environment.update(HOME=home, XDG_CACHE_HOME=home + '/cache', XDG_CONFIG_HOME=home + '/config')
        for index, row in enumerate(CHECKS):
            if index:
                time.sleep(args.pause)
            kind, problem = check(executable, row, environment, args.timeout, 1)
            if kind == 'ok':
                passed += 1
                print('ok ' + shlex.join(('biomcp', *row)), flush=True)
            else:
                retries.append((row, problem))
        # One slow reply is not an outage: only a command that fails twice is reported.
        if retries:
            time.sleep(args.pause * RETRY_WAIT)
        for row, first in retries:
            command = shlex.join(('biomcp', *row))
            kind, problem = check(executable, row, environment, args.timeout, 2)
            if kind == 'ok':
                passed += 1
                print('ok {} on its second try, first: {}'.format(command, one_line(first)), flush=True)
            elif kind == 'outage':
                outages.append('UNSETTLED {} [upstream-outage (unsettled)]: {}'.format(
                    command, one_line(problem)))
            else:
                failures.append('FAIL {}: {}'.format(command, one_line(problem)))
    command_failures = len(failures)
    if len(outages) > args.max_upstream_outages:
        failures.append('FAIL live check: {} upstream outages exceed max {}'.format(
            len(outages), args.max_upstream_outages))
    # Failures come last because the failure mail carries only the end of the log.
    help_failures, help_note = check_help_examples(args.help_timeout, args.help_catalog)
    if help_note:
        print(help_note)
    store_failures, store_note = check_hosted_store(
        args.hosted_store, libraries, required=args.require_hosted_store)
    if store_note:
        print(store_note)
    for line in (*outages, *help_failures, *store_failures, *failures):
        print(line)
    print('live check: {} passed, {} upstream-outage (unsettled), {} failed of {} commands in {:.0f} seconds'.format(
        passed, len(outages), command_failures, len(CHECKS), time.monotonic() - started))
    return int(bool(help_failures or store_failures or failures))


if __name__ == '__main__':
    sys.exit(main())
