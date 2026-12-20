"""Run the live check with fake cargo and product commands."""
import contextlib
from copy import deepcopy
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import sqlite3
import stat
import subprocess
import sys
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
from hosted_store_age import stale_copies
from nightly_live_check import CHECKS

CARGO = '''#!/usr/bin/env python3
import json, os, sys
if sys.argv[1] == 'test':
    # The help-example runner: live mode only, with its failures as FAIL lines.
    if os.environ.get('BIOMCP_HELP_EXAMPLES') != 'live' or 'schema-discovery/help-examples' not in sys.argv:
        sys.exit(2)
    if os.environ.get('FAKE_HELP') == 'fail':
        print('FAIL help get gene: biomcp get gene BRAF: exit status: 1: hgnc: http-503')
        sys.exit(101)
    if os.environ.get('FAKE_HELP') == 'keyed':
        print('help examples not checked here, each with its reason:')
        print('help get variant: biomcp get variant BRAF V600E oncokb (no-key)')
    print('test result: ok. 1 passed')
    sys.exit(0)
if os.environ.get('FAKE_BUILD') == 'fail':
    print(json.dumps({'reason': 'compiler-message',
                      'message': {'level': 'error', 'message': 'mismatched types'}}))
    sys.exit(101)
print(json.dumps({'reason': 'compiler-artifact', 'target': {'name': 'biomcp'},
                  'executable': os.environ['FAKE_BIOMCP']}))
print(json.dumps({'reason': 'compiler-artifact', 'target': {'name': 'biomcp_query'},
                  'filenames': ['libbiomcp_query.rlib']}))
'''
# The fake compiler installs a reader that lists two hosted bundles; DDInter stays unlisted.
RUSTC = '''#!/usr/bin/env python3
import os, sys
with open(sys.argv[-1], 'w') as reader:
    reader.write('#!/usr/bin/env python3\\nprint("hgnc\\\\thgnc\\\\ngencc\\\\tgencc")\\n')
os.chmod(sys.argv[-1], 0o755)
'''
DAY = 86400
# The columns the product store keeps for each bundle and its acquired content.
STORE = '''CREATE TABLE bundle(name TEXT PRIMARY KEY, fresh_until INTEGER NOT NULL);
CREATE TABLE bundle_content(name TEXT PRIMARY KEY, retrieved_at INTEGER NOT NULL);'''


def write_store(path, copies):
    """Write (name, fresh_until, retrieved_at or None) rows to a WAL store like the product's."""
    with contextlib.closing(sqlite3.connect(path)) as store:
        store.execute('PRAGMA journal_mode=WAL')
        store.executescript(STORE)
        for name, fresh_until, retrieved_at in copies:
            store.execute('INSERT INTO bundle VALUES (?, ?)', (name, fresh_until))
            if retrieved_at is not None:
                store.execute('INSERT INTO bundle_content VALUES (?, ?)', (name, retrieved_at))
        store.commit()


# Replies keep the fields real source, search and usage replies carry.
BIOMCP = '''#!/usr/bin/env python3
import json, os, sys, threading
with open(SEEN, 'a') as seen:
    seen.write(json.dumps({'args': sys.argv[1:], 'env': sorted(os.environ)}) + '\\n')
words = ' '.join(sys.argv[1:])
replies = json.loads(REPLIES)
for key, (code, body, *once) in replies.items():
    tries = sum(json.loads(line)['args'] == sys.argv[1:] for line in open(SEEN))
    if key in words and not (once == ['once'] and tries > 1):
        if once == ['sequence']:
            code, body = body[min(tries - 1, len(body) - 1)]
        if body == 'hang':
            threading.Event().wait()
        print(body if isinstance(body, str) else json.dumps(body))
        print('crash detail', file=sys.stderr) if code == 101 else None
        sys.exit(code)
print(json.dumps({'schema': 'biomcp.article-page/10', 'status': 'complete',
                  'page': {'offset': 0, 'returned': 1, 'total': 193},
                  'result': {'items': [{'pmid': '1'}]},
                  'sources': [{'source': 'pubmed', 'state': 'ok', 'count': 193}],
                  'problems': [{'source': 'pubmed', 'field': 'electronic_date',
                                'code': 'value.unknown'}]}))
'''
FAILED_SOURCE = {'schema': 'biomcp.article-page/10', 'status': 'failed',
                 'sources': [{'source': 'pubmed', 'state': 'failed', 'reason': 'proxy',
                              'term': 'AKT1 E17K'}]}
NO_RESULTS = {'schema': 'biomcp.trial-page/14', 'status': 'complete',
              'page': {'offset': 0, 'returned': 0, 'total': 0},
              'sources': [{'source': 'ctgov', 'state': 'ok', 'count': 0}]}
# Cell line and pathway searches carry no top-level page, and an empty list may be left out.
NO_ITEMS = {'schema': 'biomcp.cell-line-page/1', 'status': 'complete', 'page': None,
            'result': {'release': '53'}, 'sources': [{'source': 'cellosaurus', 'state': 'ok'}]}
EMPTY_ITEMS = {'schema': 'biomcp.pathway-page/1', 'status': 'complete', 'page': None,
               'result': {'items': [], 'page': {'offset': 0, 'returned': 0, 'total': 0}},
               'sources': [{'source': 'reactome', 'state': 'ok'}]}
USAGE = {'schema': 'biomcp.error/5', 'status': 'usage',
         'error': {'code': 'usage.arguments', 'message': 'expected a supported command'}}
PARTIAL = {'schema': 'biomcp.gene-cards/16', 'status': 'partial',
           'sources': [{'source': 'hgnc', 'state': 'ok'},
                       {'source': 'gnomad', 'state': 'failed', 'reason': 'timeout'}]}
DAILYMED_COMMAND = 'get drug Abrysvo label --label-section warnings_and_cautions:5.1'
DAILYMED_COMPLETE = {
    'status': 'complete', 'sources': [{'source': 'dailymed', 'state': 'ok'}],
    'result': {'label': {'source': 'dailymed', 'data': {'text': '5.1 Guillain-Barré Syndrome'}}},
}
CIVIC_COMMAND = 'get variant 12 civic --civic-kind evidence --section-limit 1'
CIVIC_PROFILE_REPLY = {'record': {'id': '12'}, 'statements': [{
    'record': {'id': 'EID79'}, 'statement': {'attribution': {'record': 'EID79'}},
}]}
CIVIC_COMPLETE = {
    'status': 'complete', 'sources': [{'source': 'civic', 'state': 'ok'}],
    'result': {'candidates': [{'sections': {'civic': {
        'state': 'data', 'data': {'profiles': [CIVIC_PROFILE_REPLY]},
    }}}]},
}


class LiveCheck(unittest.TestCase):
    def run_check(self, replies=None, build=None, extra=(), hosted=None, help_examples=None,
                  extra_env=None, remove_binary=False):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            seen = root / 'seen.jsonl'
            # The product sees only the allowed environment, so its settings live in the file.
            replies = {CIVIC_COMMAND: [0, CIVIC_COMPLETE],
                       DAILYMED_COMMAND: [0, DAILYMED_COMPLETE], **(replies or {})}
            settings = 'SEEN = {!r}\nREPLIES = {!r}\n'.format(str(seen), json.dumps(replies))
            for name, body in (('cargo', CARGO), ('rustc', RUSTC),
                               ('biomcp', BIOMCP.replace('\n', '\n' + settings, 1))):
                path = root / name
                path.write_text(body)
                path.chmod(path.stat().st_mode | stat.S_IXUSR)
            if remove_binary:
                (root / 'biomcp').unlink()
            env = {**os.environ, 'PATH': str(root) + os.pathsep + os.environ['PATH'],
                   'FAKE_BIOMCP': str(root / 'biomcp'),
                   'RUSTC': str(root / 'rustc'),
                   'NCBI_API_KEY': 'test-only-value', 'ONCOKB_TOKEN': 'test-only-value'}
            if build:
                env['FAKE_BUILD'] = build
            if help_examples:
                env['FAKE_HELP'] = help_examples
            env.pop('BIOMCP_HOSTED_STORE', None)
            if hosted is not None:
                env['BIOMCP_HOSTED_STORE'] = str(root / 'hosted.sqlite')
                write_store(env['BIOMCP_HOSTED_STORE'], hosted)
            if extra_env:
                env.update(extra_env)
            result = subprocess.run(
                [sys.executable, 'scripts/nightly_live_check.py', '--pause', '0', *extra],
                cwd=ROOT, env=env, capture_output=True, text=True, check=False)
            rows = [json.loads(line) for line in seen.read_text().splitlines()] if seen.exists() else []
        return result, rows

    def test_hosted_copy_past_its_refresh_date_fails_the_run(self):
        now = int(time.time())
        nov3 = int(datetime(2026, 11, 3, tzinfo=timezone.utc).timestamp())
        result, rows = self.run_check(hosted=[('hgnc', now - DAY, nov3), ('ddinter', now - DAY, nov3)])
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        lines = result.stdout.splitlines()
        self.assertEqual(lines[-2], 'FAIL hosted store: hgnc (hgnc) retrieved 2026-11-03 is past its refresh date')
        self.assertNotIn('ddinter', result.stdout)
        self.assertTrue(lines[-1].startswith(
            f'live check: {len(CHECKS)} passed, 0 upstream-outage (unsettled), 0 failed of {len(CHECKS)}'), lines[-1])
        self.assertEqual(len(rows), len(CHECKS))

    def test_hosted_copies_within_their_refresh_date_pass(self):
        now = int(time.time())
        # A publisher 304 advances fresh_until but keeps the old acquisition date.
        result, _ = self.run_check(hosted=[('hgnc', now + DAY, now - 365 * DAY),
                                           ('ddinter', now - DAY, now - 365 * DAY)])
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('hosted store: stored copies are within their refresh periods', result.stdout)

    def test_unset_hosted_store_says_it_was_not_checked(self):
        result, _ = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('hosted store: not checked, set BIOMCP_HOSTED_STORE', result.stdout)

    def test_missing_hosted_store_fails_without_creating_it(self):
        with tempfile.TemporaryDirectory() as folder:
            store = Path(folder) / 'missing.sqlite'
            result, _ = self.run_check(extra=('--hosted-store', str(store)))
            self.assertFalse(store.exists())
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL hosted store: unable to open database file', result.stdout)


    def test_passing_run_checks_every_command_and_exits_zero(self):
        result, rows = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(len(rows), len(CHECKS))
        self.assertIn(
            f'live check: {len(CHECKS)} passed, 0 upstream-outage (unsettled), 0 failed of {len(CHECKS)} commands in ',
            result.stdout.splitlines()[-1])
        self.assertIn('ok biomcp ' + CIVIC_COMMAND, result.stdout)
        self.assertIn('ok biomcp ' + DAILYMED_COMMAND, result.stdout)

    def test_published_help_examples_run_live(self):
        result, _ = self.run_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('help examples: every published example answered live', result.stdout)

    def test_help_examples_not_run_live_are_listed_not_claimed(self):
        result, _ = self.run_check(help_examples='keyed')
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertNotIn('every published example answered live', result.stdout)
        self.assertIn('help examples: the others answered live; 1 not checked:\n'
                      '  help get variant: biomcp get variant BRAF V600E oncokb (no-key)', result.stdout)

    def test_a_failed_help_example_fails_the_run_naming_its_source(self):
        result, _ = self.run_check(help_examples='fail')
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        lines = result.stdout.splitlines()
        self.assertEqual(lines[-2],
                         'FAIL help get gene: biomcp get gene BRAF: exit status: 1: hgnc: http-503')
        self.assertTrue(lines[-1].startswith(
            f'live check: {len(CHECKS)} passed, 0 upstream-outage (unsettled), 0 failed of {len(CHECKS)}'), lines[-1])

    def test_dailymed_requires_section_text_from_the_requested_source(self):
        for source, text in [('openfda-label', 'Other label'), ('dailymed', '  ')]:
            with self.subTest(source=source, text=text):
                reply = deepcopy(DAILYMED_COMPLETE)
                reply['result']['label'] = {'source': source, 'data': {'text': text}}
                result, _ = self.run_check({DAILYMED_COMMAND: [0, reply]})
                self.assertEqual(result.returncode, 1)
                self.assertIn(f'FAIL biomcp {DAILYMED_COMMAND}: missing DailyMed section text',
                              result.stdout)

    def test_civic_requires_a_successful_read_and_the_expected_mapped_claim(self):
        rejected = {'status': 'failed', 'sources': [
            {'source': 'civic', 'state': 'failed', 'reason': 'rejected'}]}
        empty = {**CIVIC_COMPLETE, 'result': {'candidates': []}}
        native_only = deepcopy(CIVIC_COMPLETE)
        profiles = native_only['result']['candidates'][0]['sections']['civic']['data']['profiles']
        claim = profiles[0]['statements'][0]
        del claim['statement']
        claim['statement_unmapped'] = True
        for code, body, reason in (
                (4, rejected, 'civic: rejected'),
                (0, {**CIVIC_COMPLETE, 'sources': []}, 'no successful CIViC source read'),
                (0, empty, 'missing CIViC profile 12 evidence EID79'),
                (0, native_only, 'missing mapped CIViC statement for EID79'),
                (0, {**native_only, 'status': 'partial'}, 'exit 0, status partial')):
            with self.subTest(reason=reason):
                result, _ = self.run_check({CIVIC_COMMAND: [code, body]})
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn(f'FAIL biomcp {CIVIC_COMMAND}: {reason}', result.stdout)

    def test_each_failure_is_one_line_with_command_and_reason_at_the_end(self):
        result, _ = self.run_check({
            'AKT1 E17K': [4, FAILED_SOURCE],
            'NCT04303780': [2, USAGE],
            'melanoma': [0, NO_RESULTS],
            'BRAF': [0, PARTIAL],
            'MOLM13': [101, 'thread panicked'],
        })
        self.assertEqual(result.returncode, 1)
        lines = result.stdout.splitlines()
        self.assertIn(
            f'live check: {len(CHECKS) - 5} passed, 1 upstream-outage (unsettled), 4 failed of {len(CHECKS)} commands in ',
            lines[-1])
        self.assertEqual(lines[-6:-1], [
            'UNSETTLED biomcp get gene BRAF [upstream-outage (unsettled)]: gnomad: timeout',
            "FAIL biomcp search article 'AKT1 E17K': pubmed: proxy",
            'FAIL biomcp search trial --condition melanoma --limit 1: no results',
            'FAIL biomcp get trial NCT04303780: expected a supported command',
            'FAIL biomcp search cell-line MOLM13: exit 101: malformed reply',
        ])

    def test_a_search_with_no_top_level_page_and_no_items_fails(self):
        result, _ = self.run_check({'MOLM13': [0, NO_ITEMS], 'Signaling by EGFR': [0, EMPTY_ITEMS]})
        self.assertEqual(result.returncode, 1)
        self.assertIn("FAIL biomcp search pathway 'Signaling by EGFR': no results", result.stdout)
        self.assertIn('FAIL biomcp search cell-line MOLM13: no results', result.stdout)

    def test_a_hung_command_or_empty_reply_fails_closed_and_the_run_continues(self):
        result, rows = self.run_check(
            {'MOLM13': [0, 'hang']}, extra=('--timeout', '1', '--max-upstream-outages', '3'))
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL biomcp search cell-line MOLM13: no reply in 1.0 seconds', result.stdout)
        self.assertNotIn('UNSETTLED', result.stdout)
        self.assertIn(
            f'live check: {len(CHECKS) - 1} passed, 0 upstream-outage (unsettled), 1 failed of {len(CHECKS)} commands in ',
            result.stdout.splitlines()[-1])
        self.assertEqual(len(rows), len(CHECKS) + 1)

        for code in (0, 4):
            with self.subTest(empty_reply_exit=code):
                result, rows = self.run_check(
                    {'MOLM13': [code, '']}, extra=('--max-upstream-outages', '3'))
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn(
                    f'FAIL biomcp search cell-line MOLM13: exit {code}: malformed reply',
                    result.stdout)
                self.assertNotIn('UNSETTLED', result.stdout)
                self.assertIn(
                    f'live check: {len(CHECKS) - 1} passed, 0 upstream-outage (unsettled), 1 failed of {len(CHECKS)} commands in ',
                    result.stdout.splitlines()[-1])
                self.assertEqual(len(rows), len(CHECKS) + 1)

    def test_upstream_outages_separate_from_product_failures_and_enforce_limit(self):
        chembl_503 = {'status': 'failed', 'sources': [
            {'source': 'chembl', 'state': 'failed', 'reason': 'http-503'}]}
        reactome_down = {'status': 'failed', 'sources': [
            {'source': 'reactome', 'state': 'failed', 'reason': 'unavailable'}]}
        uniprot_slow = {'status': 'failed', 'sources': [
            {'source': 'uniprot', 'state': 'failed', 'reason': 'deadline-exceeded'}]}
        ols_429 = {'status': 'failed', 'sources': [
            {'source': 'ols', 'state': 'failed', 'reason': 'rate-limited'}]}
        # Within default max (3): transient upstream outages report unsettled and exit 0.
        result, _ = self.run_check({
            'CHEMBL941': [4, chembl_503],
            'R-HSA-5673001': [4, reactome_down],
        })
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('UNSETTLED biomcp get drug CHEMBL941 indications --source chembl --section-limit 1 '
                      '[upstream-outage (unsettled)]: chembl: http-503', result.stdout)
        self.assertIn('UNSETTLED biomcp get pathway R-HSA-5673001 summary '
                      '[upstream-outage (unsettled)]: reactome: unavailable', result.stdout)
        self.assertIn(
            f'live check: {len(CHECKS) - 2} passed, 2 upstream-outage (unsettled), 0 failed of {len(CHECKS)} commands in ',
            result.stdout.splitlines()[-1])

        # Exceeding --max-upstream-outages fails closed with exit 1.
        result, _ = self.run_check({
            'CHEMBL941': [4, chembl_503],
            'R-HSA-5673001': [4, reactome_down],
            'P00533': [4, uniprot_slow],
            'breast cancer': [4, ols_429],
        })
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL live check: 4 upstream outages exceed max 3', result.stdout)

        # Strict limit 0 fails on a single upstream outage.
        result, _ = self.run_check({'CHEMBL941': [4, chembl_503]}, extra=('--max-upstream-outages', '0'))
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL live check: 1 upstream outages exceed max 0', result.stdout)

        # A mixed source reply containing a product/contract failure (bad-reply) still hard-fails.
        mixed = {'status': 'failed', 'sources': [
            {'source': 'chembl', 'state': 'failed', 'reason': 'unavailable'},
            {'source': 'openfda-label', 'state': 'failed', 'reason': 'bad-reply'},
        ]}
        result, _ = self.run_check({'CHEMBL941': [4, mixed]})
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL biomcp get drug CHEMBL941 indications --source chembl --section-limit 1: '
                      'chembl: unavailable, openfda-label: bad-reply', result.stdout)

    def test_missing_required_inputs_fail_closed(self):
        # Missing help.json fails closed instead of silently skipping.
        with tempfile.TemporaryDirectory() as folder:
            missing_catalog = Path(folder) / 'missing-help.json'
            result, _ = self.run_check(extra=('--help-catalog', str(missing_catalog)))
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL help examples: missing required help catalog:', result.stdout)

        # --require-hosted-store fails closed when BIOMCP_HOSTED_STORE is unset.
        result, _ = self.run_check(extra=('--require-hosted-store',))
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL hosted store: missing required BIOMCP_HOSTED_STORE', result.stdout)

        # Empty BIOMCP_HOSTED_STORE env var fails closed instead of skipping.
        result, _ = self.run_check(extra_env={'BIOMCP_HOSTED_STORE': '  '})
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL hosted store: hosted store path is empty', result.stdout)

        # Missing built binary fails closed immediately and runs no commands.
        result, rows = self.run_check(remove_binary=True)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(rows, [])
        self.assertIn('missing or non-executable binary:', result.stdout)

    def test_a_command_that_recovers_on_its_second_try_does_not_fail_the_run(self):
        slow = {'schema': 'biomcp.protein-page/1', 'status': 'failed',
                'sources': [{'source': 'uniprot', 'state': 'failed', 'reason': 'deadline-exceeded'}]}
        result, rows = self.run_check({'--reviewed': [4, slow, 'once']})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('ok biomcp search protein --gene EGFR --reviewed on its second try, '
                      'first: uniprot: deadline-exceeded', result.stdout)
        self.assertNotIn('FAIL', result.stdout)
        self.assertEqual(len(rows), len(CHECKS) + 1)

    def attempts(self, result, args):
        return [row for line in result.stdout.splitlines() if line.startswith('{')
                and (row := json.loads(line)).get('command') == args]

    def test_both_attempts_keep_their_distinct_source_failure(self):
        second = {**FAILED_SOURCE, 'sources': [
            {'source': 'pubmed', 'state': 'failed', 'reason': 'rejected'}]}
        result, _ = self.run_check({'AKT1 E17K': [0, [[4, FAILED_SOURCE], [4, second]], 'sequence']})
        attempts = self.attempts(result, ['search', 'article', 'AKT1 E17K'])
        self.assertEqual([row['attempt'] for row in attempts], [1, 2])
        self.assertEqual([row['sources'][0]['reason'] for row in attempts], ['proxy', 'rejected'])
        self.assertEqual([row['exit_code'] for row in attempts], [4, 4])
        self.assertTrue(all(row['elapsed_ms'] >= 0 for row in attempts))
        self.assertEqual(result.returncode, 1)

    def test_recovered_attempt_does_not_replace_failed_diagnostics(self):
        result, _ = self.run_check({'AKT1 E17K': [4, FAILED_SOURCE, 'once']})
        attempts = self.attempts(result, ['search', 'article', 'AKT1 E17K'])
        self.assertEqual([row['status'] for row in attempts], ['failed', 'complete'])
        self.assertEqual([row['exit_code'] for row in attempts], [4, 0])
        self.assertEqual(result.returncode, 0)

    def test_attempt_output_is_bounded_and_omits_payloads(self):
        secret = 'sentinel-must-not-be-logged'
        sources = [{'source': 'pubmed', 'state': 'failed', 'reason': 'tls', 'term': secret,
                    'notices': [{'kind': 'request-guidance', 'message': secret},
                                {'kind': 'request-guidance',
                                 'message': 'TLS verification failed: unknown issuer'}]}] * 200
        body = {**FAILED_SOURCE, 'sources': sources, 'result': {'body': secret},
                'error': {'code': 'request.failed', 'message': secret}, 'headers': {'key': secret}}
        result, _ = self.run_check({'AKT1 E17K': [4, body]})
        attempts = self.attempts(result, ['search', 'article', 'AKT1 E17K'])
        self.assertEqual(len(attempts), 2)
        for row in attempts:
            encoded = json.dumps(row)
            self.assertNotIn(secret, encoded)
            self.assertTrue(row['truncated'])
            self.assertIn('unknown issuer', encoded)
        for line in result.stdout.splitlines():
            if line.startswith('{'):
                self.assertLessEqual(len(line.encode('utf-8')), 8192)

    def test_malformed_and_timeout_attempts_keep_only_fixed_diagnostics(self):
        result, _ = self.run_check({'MOLM13': [0, 'not-json-body-sentinel']})
        self.assertNotIn('not-json-body-sentinel', result.stdout)
        attempts = self.attempts(result, ['search', 'cell-line', 'MOLM13'])
        self.assertEqual(len(attempts), 2)
        for row in attempts:
            self.assertTrue(row['malformed_reply'])
            self.assertNotIn('sentinel', json.dumps(row))
        result, _ = self.run_check({'MOLM13': [0, 'hang']}, extra=('--timeout', '1'))
        attempts = self.attempts(result, ['search', 'cell-line', 'MOLM13'])
        self.assertEqual(len(attempts), 2)
        self.assertTrue(all(row['timeout'] and row['exit_code'] is None for row in attempts))

    def test_a_build_failure_is_one_line_and_runs_nothing(self):
        result, rows = self.run_check(build='fail')
        self.assertEqual(result.returncode, 1)
        self.assertEqual(rows, [])
        self.assertIn(': mismatched types\n', result.stdout)

    def test_no_key_reaches_the_product(self):
        _, rows = self.run_check()
        for row in rows:
            self.assertNotIn('NCBI_API_KEY', row['env'])
            self.assertNotIn('ONCOKB_TOKEN', row['env'])

    def test_kegg_and_litsense_are_never_called(self):
        for row in CHECKS:
            words = ' '.join(row).lower()
            self.assertNotIn('kegg', words)
            self.assertNotIn('litsense', words)


class HostedStoreAge(unittest.TestCase):
    NOW = 1_800_000_000
    HOSTED = [('hgnc', 'hgnc'), ('gencc', 'gencc'), ('orphadata', 'orphadata')]

    def test_unknown_retrieval_date_fails_and_undownloaded_bundles_are_skipped(self):
        with tempfile.TemporaryDirectory() as folder:
            store = Path(folder) / 'hosted.sqlite'
            write_store(store, [('hgnc', self.NOW + DAY, None), ('gencc', self.NOW, self.NOW - DAY)])
            self.assertEqual(stale_copies(store, self.HOSTED, self.NOW), [
                'FAIL hosted store: hgnc (hgnc) has an unknown retrieval date',
                'FAIL hosted store: gencc (gencc) retrieved 2027-01-14 is past its refresh date',
            ])

    def test_reads_beside_an_open_writer_without_changing_the_store(self):
        with tempfile.TemporaryDirectory() as folder:
            store = Path(folder) / 'hosted.sqlite'
            write_store(store, [('hgnc', self.NOW + DAY, self.NOW)])
            before = store.read_bytes()
            with contextlib.closing(sqlite3.connect(store, isolation_level=None)) as server:
                server.execute('BEGIN IMMEDIATE')
                server.execute('UPDATE bundle SET fresh_until = 0')
                self.assertEqual(stale_copies(store, self.HOSTED, self.NOW), [])
                server.execute('ROLLBACK')
            self.assertEqual(store.read_bytes(), before)


if __name__ == '__main__':
    unittest.main()
