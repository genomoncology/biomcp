"""Unit tests for how replies are compared: two ways to ask (scripts/same_question_compare.py) and two
programs (scripts/name_table.py)."""
import contextlib
import copy
import io
import json
from pathlib import Path
import sqlite3
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import name_table  # noqa: E402
from same_question_compare import agree, answer, same_record  # noqa: E402


def drug(record, status='complete', offered=()):
    alternatives = [{'kind': 'disambiguate', 'args': ['get', 'drug', other, '--source', 'openfda-label']}
                    for other in offered]
    return {'status': status, 'result': {'identity': {'id': record, 'name_resolution': {
        'input': 'x', 'alternatives': alternatives}}}}


def agrees(first, second):
    return agree(answer(first, 'record'), answer(second, 'record'))


class Compare(unittest.TestCase):
    def test_a_partial_reply_agrees_with_a_way_whose_record_it_opened_or_offers(self):
        amlodipine = drug('norvasc', 'partial', offered=['norliqva'])
        self.assertTrue(agrees(amlodipine, drug('norliqva')))
        self.assertTrue(agrees(drug('norvasc'), amlodipine))
        self.assertFalse(agrees(amlodipine, drug('katerzia')))

    def test_a_complete_reply_offers_nothing(self):
        self.assertFalse(agrees(drug('norvasc', offered=['norliqva']), drug('norliqva')))

    def test_two_partial_replies_agree_only_when_each_opened_record_is_in_the_other(self):
        self.assertTrue(agrees(drug('norvasc', 'partial', offered=['norliqva']),
                               drug('norliqva', 'partial', offered=['norvasc'])))
        # One shared alternative hides no disagreement (1422 review).
        self.assertFalse(agrees(drug('norvasc', 'partial', offered=['norliqva']),
                                drug('katerzia', 'partial', offered=['norliqva'])))

    def test_a_shared_rsid_alone_does_not_make_different_alleles_one_record(self):
        self.assertFalse(same_record(frozenset({'rs121913529', 'CA1'}), frozenset({'rs121913529', 'CA2'})))
        self.assertTrue(same_record(frozenset({'rs121913529'}), frozenset({'rs121913529', 'CA2'})))


BOOK = {'status': 'complete', 'page': {'offset': 0, 'returned': 0, 'total': 0}, 'result': {'total': 0, 'items': []},
        'sources': [{'source': 'purple-book', 'state': 'ok', 'notices': []}]}
FOUND = {**BOOK, 'page': {'offset': 0, 'returned': 1, 'total': 1},
         'result': {'total': 1, 'items': [{'bla': 'BLA761291', 'name': 'Tecvayli'}]}}
CHECKED = {'kind': 'request-guidance', 'message': 'DailyMed lists these sets as current: 694e258d.'}
LOST = {'status': 'failed', 'sources': [{'source': 'purple-book', 'state': 'failed', 'reason': 'deadline-exceeded'}]}


class CompareRuns(unittest.TestCase):
    """Shortened release replies and the changes planted during review."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.old, self.new = [Path(folder.name) / side for side in ('old run', 'new run')]
        for run in (self.old, self.new):
            run.mkdir()
            (run / 'run.json').write_text(json.dumps({'program': {'version': '1.0.3'}, 'started': '2026-12-28'}))

    def put(self, run, reply, place='purple-book', name='teclistamab', **more):
        path = name_table.path_of(run, place, {'name': name})
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({'ours': {'reply': reply}, **more}))

    def output(self, expected, command, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = command(*args)
        self.assertEqual(code, expected, out.getvalue())
        return out.getvalue()

    def compare(self, code, *only):
        return self.output(code, name_table.compare, self.old, self.new, only)

    def test_records_and_added_fields(self):
        self.put(self.old, BOOK)
        self.put(self.new, FOUND)
        self.assertIn('BLA761291', self.compare(1))
        self.put(self.old, FOUND)
        self.assertIn('0 answers changed', self.compare(0))
        self.put(self.new, {**FOUND, 'page': {**FOUND['page'], 'truncated': True}})
        self.assertIn('Fields only added', self.compare(1))

    def test_nested_changes(self):
        studies = [{'nct_id': 'NCT05276726', 'status': 'RECRUITING'}, {'nct_id': 'NCT06008288'}]
        alleles = [{'record': {'id': 'chr11:g.5227002T>' + base}, 'sections': {'clinvar': {'data': {
            'assertions': [{'record': vcv}]}}}} for base, vcv in [('A', 'VCV000446730'), ('G', 'VCV000015175')]]
        swapped = copy.deepcopy(alleles)
        swapped[0]['sections'], swapped[1]['sections'] = swapped[1]['sections'], swapped[0]['sections']
        for place, name, key, left, right in [
            ('trials', 'glecirasib', 'items', studies, [studies[1]]),
            ('trials', 'glecirasib', 'items', studies, [{**studies[0], 'status': 'TERMINATED'}, studies[1]]),
            ('who-eml', 'abacavir lamivudine', 'items', [{'id': '947'}, {'id': '316'}], [{'id': '947'}]*2),
            ('purple-book', 'trastuzumab', 'references', [{'bla': 'BLA103792'}], [{'bla': 'BLA761073'}]),
            ('ddinter', 'warfarin', 'interactions', {'data': {'records': [{'partner': {'id': 'DDInter9001'}}]}}, {'data': {'records': []}}),
            ('clinvar', 'rs334', 'candidates', alleles, swapped),
        ]:
            self.put(self.old, {'status': 'complete', 'result': {key: left}}, place, name)
            self.put(self.new, {'status': 'complete', 'result': {key: right}}, place, name)
            self.assertNotIn('NCT06008288', self.compare(1, place, name))

    def test_notices_and_choices(self):
        self.put(self.old, BOOK)
        for notice in [CHECKED, {'kind': 'request-guidance', 'message': 'Left out: Phesgo'},
                       {'kind': 'drug-name-search', 'names': ['warfarin', 'Coumadin']}]:
            self.put(self.new, {**BOOK, 'sources': [{**BOOK['sources'][0], 'notices': [notice]}]})
            self.assertIn('Notices', self.compare(1))
        choices = [{'kind': 'disambiguate', 'args': ['get', 'gene', g]} for g in ['HGNC:7133', 'HGNC:15840']]
        self.put(self.old, {'status': 'partial', 'next': choices}, 'hgnc', 'MLL2')
        self.put(self.new, {'status': 'partial', 'next': choices[:1]}, 'hgnc', 'MLL2')
        self.assertIn('HGNC:15840', self.compare(1))

    def test_refusal_and_deadline(self):
        refused = {'status': 'failed', 'sources': [{'source': 'mychem', 'state': 'failed', 'reason': 'rejected'}]}
        self.put(self.old, refused)
        self.put(self.new, refused)
        self.compare(0)
        self.put(self.old, BOOK)
        self.assertIn('rejected', self.compare(2))
        self.put(self.new, LOST)
        self.assertIn('deadline-exceeded', self.compare(2))

    def test_stopped_run_and_explicit_subset(self):
        for run in (self.old, self.new):
            self.put(run, BOOK)
            (run / 'run.json').write_text(json.dumps({'questions': [['purple-book', 'teclistamab'], ['hgnc', 'MLL2']]}))
        self.put(self.old, {'status': 'partial'}, 'hgnc', 'MLL2')
        self.assertIn('MLL2', self.compare(2))
        self.assertIn('teclistamab', self.compare(0, 'teclistamab', 'purple-book').splitlines()[0])

    def test_counts_and_manual_checks(self):
        drug = {'status': 'complete', 'page': {'total': 21}}
        self.put(self.old, drug, 'drugsfda', 'warfarin', count=21)
        self.put(self.new, drug, 'drugsfda', 'warfarin', count=22)
        self.assertIn('21 → 22', self.compare(1))
        self.put(self.new, drug, 'drugsfda', 'warfarin', count_error='timeout')
        self.assertIn('timeout', self.compare(2))
        self.put(self.new, BOOK, 'who-pq', 'Truvada', count_error='timeout')
        self.put(self.new, BOOK, 'fda-cdx', 'amivantamab', count=4)
        table = self.output(2, name_table.table, self.new)
        self.assertIn('who-pq: timeout', table)
        self.assertIn('0/4 **not found** (hand 3, checked against 1, check by hand again)', table)

    def test_population_records_and_essential_medicines(self):
        missing = {'sections': {'population': {'state': 'unavailable', 'reason': 'no-join-id'}}}
        data = {'sections': {'population': {'state': 'data', 'data': {'variant': '7-140753336-A-T'}}}}
        self.put(self.new, {**BOOK, 'result': {'candidates': [missing]*3}}, 'gnomad', 'rs334')
        self.put(self.new, {**BOOK, 'result': {'candidates': [missing, data]}}, 'gnomad', 'BRAF V600E')
        table = self.output(0, name_table.table, self.new)
        for phrase in ['0 retrieved, 3 unavailable', '1 retrieved, 1 unavailable', 'BRAF[gene] AND V600E', 'brand and ingredient']:
            self.assertIn(phrase, table)
        _, asked = name_table.questions(['who-eml', 'abacavir lamivudine'])[0]
        self.assertEqual(name_table.counts.who_eml(asked, self.new), 2)

    def test_failed_page_is_retried_and_old_roles_are_discarded(self):
        _, asked = name_table.questions(['trials', 'glecirasib'])[0]
        ids = ['NCT06008288']
        reply = {'status': 'complete', 'result': {'items': [{'nct_id': ids[0]}]}}
        self.put(self.old, reply, 'trials', 'glecirasib', count=ids, with_code=ids,
                 roles={'NCT05276726': ['tested', 'A Study of JAB-21822']})
        more = {'kind': 'page', 'args': ['search', 'trial', '--offset', '100']}
        page = {'status': 'failed', 'sources': [{'source': 'ctgov', 'state': 'failed', 'reason': 'deadline-exceeded'}]}
        with patch.object(name_table, 'call', side_effect=[{'reply': {**reply, 'next': [more]}}, {'reply': page}, {'reply': reply}]):
            name_table.answer('', self.new, 'trials', asked, True, self.old)
            self.assertIn('deadline-exceeded', self.compare(2))
            name_table.answer('', self.new, 'trials', asked, True, self.old)
        self.assertIn('| 1 | 1 | 1 | none | none |', self.output(0, name_table.table, self.new))

    def test_article_pool_clock_and_handle_only(self):
        # HER2 with the same ten rows from the release cache, before and after rebuilding its pool.
        for run, handle, created in [(self.old, 'a6cd262b47c4ed077b56b6401d344d75', 1798499687),
                                     (self.new, 'b2187eac510d956363ff3af766969c46', 1798503882)]:
            pool = {'id': handle, 'size': 9999, 'created': created, 'expires': created + 86400}
            reply = {'status': 'complete', 'page': {'total': 27153, 'pool': pool},
                     'next': [{'kind': 'page', 'args': ['search', 'article', '--gene', 'HER2', '--pool', handle]}]}
            self.put(run, reply, 'pubmed gene', 'HER2')
        self.compare(0)
        reply['next'][0]['args'][3] = 'ERBB2'
        self.put(self.new, reply, 'pubmed gene', 'HER2')
        self.assertIn('ERBB2', self.compare(1))
        pool.pop('size')
        self.put(self.new, reply, 'pubmed gene', 'HER2')
        self.assertIn('size', self.compare(1))

    def test_release_record_distinguishes_background_treatment_and_refusals(self):
        text = (name_table.ROOT / 'sdlc/records/2026-12-28-names-found-1-0-3.md').read_text()
        for nct, title in [('NCT07203378', 'Nurturing Exercise Routine'), ('NCT07254416', 'A Study on Nausea')]:
            line = next(line for line in text.splitlines() if nct in line)
            self.assertIn('every patient', line, title)
        self.assertIn('3 failed and 2 usage', text)
        for name in ['sacubitril/valsartan', 'nivolumab/relatlimab', 'trimethoprim/sulfamethoxazole']:
            self.put(self.new, {'status': 'failed'}, 'mychem', name)
        self.put(self.new, {'status': 'complete', 'page': {'total': 4}}, 'mychem',
                 'elexacaftor/tezacaftor/ivacaftor', count=4)
        table = self.output(0, name_table.table, self.new)
        self.assertEqual(table.count('mychem: refused'), 3)
        self.assertIn('mychem 4', table)

    def test_only_http_replies_cross_runs(self):
        for run in (self.old, self.new):
            folder = run / 'home/.cache/biomcp'
            folder.mkdir(parents=True)
            with sqlite3.connect(folder / 'cache-1-5.sqlite') as db:
                db.executescript('CREATE TABLE reply(body); CREATE TABLE pool_item(header); CREATE TABLE bundle_row(row);')
                if run == self.old:
                    db.executescript("""INSERT INTO reply VALUES ('29967253');
                        INSERT INTO pool_item VALUES ('PLANTED'); INSERT INTO bundle_row VALUES ('PLANTED');""")
        name_table.seed(self.old, self.new)
        with sqlite3.connect(folder / 'cache-1-5.sqlite') as db:
            self.assertEqual(db.execute('SELECT body FROM reply').fetchall(), [('29967253',)])
            for table in ['pool_item', 'bundle_row']:
                self.assertEqual(db.execute(f'SELECT * FROM {table}').fetchall(), [])


if __name__ == '__main__':
    unittest.main()
