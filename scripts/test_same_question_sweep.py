"""Judge saved same-question sweep logs through the script's --log entry point."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def gene(*symbols, resolution='resolved'):
    """A gene card reply in the shape `get gene` prints."""
    if resolution == 'resolved':
        answer = {'resolution': 'resolved', 'gene': {'hgnc_id': symbols[0], 'symbol': 'X'},
                  'match': {'kind': 'symbol', 'text': 'X'}}
    else:
        answer = {'resolution': resolution,
                  'candidates': [{'gene': {'hgnc_id': symbol}} for symbol in symbols]}
    return {'schema': 'biomcp.gene-cards/16', 'status': 'complete', 'query': {'input': ['X']},
            'result': {'items': [{'input': 'X', 'status': 'complete', 'answer': answer}]}}


def page(total):
    """A search page reply in the shape `search trial --count-only` prints."""
    return {'schema': 'biomcp.trial-page/21', 'status': 'complete', 'page': {'total': total},
            'result': {'items': []}}


def variant(*records, resolution='resolved', ids=(), status='complete'):
    return {'schema': 'biomcp.variant-card/19', 'status': status, 'page': {'total': len(records)},
            'result': {'resolution': resolution, 'source': 'myvariant',
                       'candidates': [{'identity': {'ids': list(ids)},
                                       'record': {'namespace': 'unknown', 'id': record}}
                                      for record in records]}}


def counts(*values):
    """An aggregate reply in the shape `search adverse-event --aggregate reactions` prints."""
    return {'schema': 'biomcp.adverse-event-page/9', 'status': 'complete',
            'result': {'reaction_counts': {'items': [{'term': f'R{n}', 'count': value}
                                                     for n, value in enumerate(values)]}}}


def drug(record, name_input, status='complete', offered=()):
    alternatives = [{'kind': 'disambiguate', 'args': ['get', 'drug', other, '--source', 'mychem']}
                    for other in offered]
    return {'schema': 'biomcp.drug-card/9', 'status': status, 'query': {'input': record},
            'result': {'header': {'name_resolution': {'input': name_input, 'basis': 'brand',
                                                      'alternatives': alternatives},
                                  'id': record, 'source': 'mychem'}}}


def disease(record, total=None, failed=None):
    """A disease card in the shape `get disease` prints; failed names a source that ran out of time."""
    result = {'returned_id': record} if total is None else {'page': {'total': total}}
    sources = [{'source': 'ols', 'state': 'ok'}]
    if failed:
        sources.append({'source': failed, 'state': 'failed', 'reason': 'deadline-exceeded'})
    return {'schema': 'biomcp.disease-card/8', 'status': 'partial' if failed else 'complete',
            'query': {'id': record}, 'result': result, 'sources': sources}


def offers(*records, mcp=False, failed=False):
    """The reply to a name that is no disease's label: no result, and a next step for each disease."""
    steps = [{'kind': 'disambiguate', 'name': 'disease', 'arguments': {'action': 'get', 'get': {'id': record}}}
             if mcp else {'kind': 'disambiguate', 'args': ['get', 'disease', record, '--limit', '5']}
             for record in records]
    return {'schema': 'biomcp.disease-card/8', 'status': 'partial', 'query': {'id': 'x'}, 'next': steps,
            'incomplete': [{'at': '/sources/0', 'source': 'ols'}],
            'sources': [{'source': 'ols', 'state': 'failed' if failed else 'ok'}]}


BRCA1 = [{**variant('CA003783', ids=['clinvar:17662'], status='partial'),
          'sources': [{'source': 'myvariant', 'state': 'failed', 'reason': 'deadline-exceeded'}]},
         variant('chr17:g.43124028CT[1]', ids=['rs80357914']),
         variant('CA003783', ids=['rs80357914'])]
ABSENT = {'schema': 'biomcp.variant-card/19', 'status': 'absent', 'result': {}}
PARTIAL = {'schema': 'biomcp.drug-label-history/2', 'status': 'partial',
           'incomplete': [{'at': '/result/not_opened', 'source': 'drugsfda'}], 'result': {}}
RATE_LIMITED = {'schema': 'biomcp.article-page/9', 'status': 'partial',
                'incomplete': [{'source': 'pubmed', 'reason': 'rate-limited'}], 'result': {}}
TIMED_OUT = {'schema': 'biomcp.error/5', 'status': 'failed', 'error': {'code': 'source.timeout'}}
USAGE = {'schema': 'biomcp.error/5', 'status': 'usage',
         'error': {'code': 'usage.retired', 'message': 'search diseases by name'}}

# Each group, what its ways must agree on, its replies in way order, the sweep's verdict, and
# optionally the ways the group lists as refused and as absent.
REFUSED_2 = {'2': 'get disease takes an ID'}
GROUPS = {
    'gene.agree': ('record', [gene('HGNC:1097'), gene('HGNC:1097'), USAGE], 'agree', REFUSED_2),
    # A refusal the group does not list is a disagreement: get protein B3GAT1 hid this way (1415 review).
    'gene.unlisted-refusal': ('record', [gene('HGNC:1097'), gene('HGNC:1097'), USAGE], 'disagree'),
    # A source that failed on a way listed as refused says nothing about BioMCP (1710), records beside it do.
    'variant.listed-source-failed': ('total', [
        {'schema': 'biomcp.variant-assertions/12', 'status': 'failed', 'sources': [
            {'source': 'myvariant', 'state': 'ok'}, {'source': 'clinvar', 'state': 'failed', 'reason': 'rate-limited'}]},
        page(48), page(48)], 'agree', {'0': 'several alleles'}),
    'variant.listed-refused-partial': ('total', [
        {'schema': 'biomcp.variant-assertions/12', 'status': 'partial', 'page': {'total': 48}, 'result': {'items': [{}]},
         'sources': [{'source': 'clinvar', 'state': 'ok'}, {'source': 'myvariant', 'state': 'failed'}]},
        page(48)], 'disagree', {'0': 'several alleles'}),
    'disease.listed-refused-answers': ('record', [disease('MONDO:1', failed='mydisease'), disease('MONDO:1')],
                                       'disagree', {'0': 'several'}),
    # A way listed as refused that answers fails until it leaves the list.
    'gene.listed-refusal-answers': ('record', [gene('HGNC:1097'), USAGE, gene('HGNC:1097')], 'disagree',
                                    REFUSED_2),
    'gene.alias-candidates': ('record', [gene('HGNC:7133', 'HGNC:15840', resolution='candidates'),
                                         gene('HGNC:7133')], 'agree'),
    'gene.wrong-candidates': ('record', [gene('HGNC:1', 'HGNC:2', resolution='candidates'),
                                         gene('HGNC:3')], 'disagree'),
    'trial.totals': ('total', [page(238), page(238), page(262)], 'disagree'),
    'trial.same-totals': ('total', [page(3792), page(3792)], 'agree'),
    'trial.zero-against-absent': ('total', [page(0), ABSENT], 'disagree'),
    'variant.absent': ('record', [variant('chr1:g.1A>G'), ABSENT], 'disagree'),
    'variant.both-absent': ('record', [ABSENT, ABSENT], 'agree'),
    'variant.candidates-overlap': ('record', [variant('chr7:g.1A>T', 'chr7:g.1A>G', resolution='candidates'),
                                              variant('chr7:g.1A>T')], 'agree'),
    # A record is the same when two replies share any of its IDs, here the ClinVar ID.
    'variant.other-ids': ('record', [variant('chr7:g.55181378C>T', ids=['rs121434569', 'clinvar:16613']),
                                     variant('CA090928', ids=['CA090928', 'clinvar:16613'])], 'agree'),
    # An rsID names a position: KRAS G12V and G12D share rs121913529 but not their ClinGen IDs.
    'variant.rsid-other-allele': ('record', [variant('CA122540', ids=['rs121913529']),
                                             variant('CA122538', ids=['rs121913529'])], 'disagree'),
    # A shared rsID still counts when nothing else tells the records apart.
    'variant.rsid-only': ('record', [variant('chr17:g.43124028CT[1]', ids=['rs80357914']),
                                     variant('CA003783', ids=['clinvar:17662', 'rs80357914'])], 'agree'),
    # One reply links CA118639 to clinvar:7105, so a reply naming only clinvar:7105 agrees.
    'variant.linked-ids': ('record', [variant('CA118639', ids=['rs113993960'], resolution='candidates'),
                                      variant('CA118639', ids=['clinvar:7105']),
                                      variant('chr7:g.117199645_117199647del', ids=['clinvar:7105'])], 'agree'),
    'variant.vcf-form': ('record', [variant('1-11796321-G-A'), variant('CA170990', ids=['chr1:g.11796321G>A'])],
                         'agree'),
    'variant.both-agree': ('both', [variant('chr7:g.1A>T'), variant('chr7:g.1A>T')], 'agree'),
    'variant.both-other-total': ('both', [variant('chr7:g.1A>T'),
                                          variant('chr7:g.1A>T', 'chr7:g.1A>G')], 'disagree'),
    'drug.records': ('record', [drug('5384HK7574', 'trastuzumab deruxtecan'), drug('65597-406', 'Enhertu')],
                     'disagree'),
    'drug.partial': ('record', [PARTIAL, PARTIAL], 'unsettled'),
    # A partial reply still names the record it opened: Humira opened a biosimilar (1415 review).
    'drug.partial-other-record': ('record', [drug('CHEMBL1201580', 'adalimumab', status='partial'),
                                             drug('50090-8032', 'Abrilada', status='partial')], 'disagree'),
    'drug.partial-same-record': ('record', [drug('CHEMBL1201580', 'adalimumab', status='partial'),
                                            drug('CHEMBL1201580', 'Humira')], 'agree'),
    # A partial reply also offers its name lookup's alternatives: amlodipine opens Norvasc as one
    # of several reference products and offers NORLIQVA (1422).
    'drug.partial-offers-record': ('record', [drug('norvasc-set', 'amlodipine', status='partial',
                                                   offered=['norliqva-set']),
                                              drug('norliqva-set', 'NORLIQVA')], 'agree'),
    # Two partial replies agree only when each opened record is among the other's opened or
    # offered records; one shared alternative hides no disagreement (1422 review).
    'drug.partial-both-offer-opened': ('record', [drug('norvasc-set', 'amlodipine', status='partial',
                                                       offered=['norliqva-set']),
                                                  drug('norliqva-set', 'amlodipine besylate', status='partial',
                                                       offered=['norvasc-set'])], 'agree'),
    'drug.partial-share-only-offer': ('record', [drug('norvasc-set', 'amlodipine', status='partial',
                                                      offered=['norliqva-set']),
                                                 drug('katerzia-set', 'amlodipine besylate', status='partial',
                                                      offered=['norliqva-set'])], 'disagree'),
    # A complete reply's alternatives are not its answer.
    'drug.complete-offers-record': ('record', [drug('norvasc-set', 'Norvasc', offered=['norliqva-set']),
                                               drug('norliqva-set', 'NORLIQVA')], 'disagree'),
    'drug.page-names-no-record': ('record', [page(5), drug('DPT0O3T46P', 'x')], 'disagree'),
    'drug.unreadable': ('record', ['thread panicked', drug('DPT0O3T46P', 'x')], 'disagree'),
    'drug.names-nothing': ('record', [{'status': 'complete', 'result': {'note': 'x'}},
                                      drug('DPT0O3T46P', 'x')], 'disagree'),
    # A synonym is offered, not opened, on the command line or over MCP (1665).
    'disease.offers': ('record', [disease('MONDO:1'), offers('MONDO:1'), offers('MONDO:2', 'MONDO:1', mcp=True)],
                       'agree'),
    'disease.offers-other': ('record', [disease('MONDO:1'), offers('MONDO:2')], 'disagree'),
    'disease.offers-other-mcp': ('record', [disease('MONDO:1'), offers('MONDO:2', mcp=True)], 'disagree'),
    'disease.opens-other': ('record', [disease('MONDO:1'), disease('MONDO:2')], 'disagree'),
    'disease.offers-against-absent': ('record', [offers('MONDO:1'), ABSENT], 'disagree'),
    # A total names no disease, so the offer is compared with the disease the total was asked for.
    'disease.total-offers': ('total', [disease('MONDO:1', total=81), offers('MONDO:1')], 'agree'),
    'disease.total-offers-other': ('total', [disease('MONDO:1', total=81), offers('MONDO:2')], 'disagree'),
    # A way listed as absent must find nothing: it fails when it answers and when it is refused.
    'disease.listed-absent': ('record', [disease('MONDO:1'), ABSENT], 'agree', {}, {'1': 'no such name'}),
    'disease.listed-absent-offers': ('record', [disease('MONDO:1'), offers('MONDO:1')], 'disagree', {},
                                     {'1': 'no such name'}),
    'disease.listed-absent-refused': ('record', [disease('MONDO:1'), USAGE], 'disagree', {},
                                      {'1': 'no such name'}),
    'disease.listed-refusal-absent': ('record', [disease('MONDO:1'), ABSENT], 'disagree', {'1': 'takes an ID'}),
    # BRCA1 185delAG: MyVariant.info ran out of time, so the first way lacks the rsID that links it to the
    # second; the third agrees with both. The group is unsettled (1668) ...
    'variant.source-failed': ('record', BRCA1, 'unsettled'),
    'variant.source-answered': ('record', [{**BRCA1[0], 'sources': []}, *BRCA1[1:]], 'disagree'),
    # ... but a way that agrees with none of the others is wrong, whatever source failed beside it.
    'disease.source-failed': ('record', [disease('MONDO:1'), disease('MONDO:1'),
                                         disease('MONDO:2', failed='mydisease')], 'disagree'),
    'disease.source-failed-twice': ('record', [disease('MONDO:1'), disease('MONDO:1'),
                                               disease('MONDO:2', failed='mydisease'),
                                               disease('MONDO:2', failed='mydisease')], 'disagree'),
    'disease.offer-source-failed': ('record', [disease('MONDO:1'), offers('MONDO:2', failed=True)], 'disagree'),
    # Nor does a failed source hide a disagreement between two other ways.
    'disease.source-failed-elsewhere': ('record', [disease('MONDO:1'), disease('MONDO:2'),
                                                   disease('MONDO:1', failed='mydisease')], 'disagree'),
    'ae.counts': ('total', [counts(5, 3), counts(5, 3)], 'agree'),
    'ae.other-counts': ('total', [counts(5, 3), counts(6, 3)], 'disagree'),
}


class SameQuestionSweep(unittest.TestCase):
    def judge(self, groups, known=None, ways=None, flags=()):
        with tempfile.TemporaryDirectory() as folder:
            log, path = Path(folder) / 'sweep.log', Path(folder) / 'sweep.json'
            lines = ['   Compiling biomcp']
            for name, (_, replies, *_) in groups.items():
                for index, reply in enumerate(replies):
                    lines.append('SQ ' + json.dumps({'g': name, 'i': index, 'args': ['get'], 'exit': 0,
                                                     'reply': reply}))
            log.write_text('\n'.join(lines) + '\n')
            path.write_text(json.dumps({name: {'agree': rule, **dict(zip(('refused', 'absent'), listed)),
                                               'ways': ways or [['get', str(n)] for n in range(len(replies))]}
                                        for name, (rule, replies, _, *listed) in groups.items()}))
            if known is not None:
                (Path(folder) / 'same-question-known.json').write_text(json.dumps(known))
            return subprocess.run([sys.executable, str(ROOT / 'scripts/same_question_sweep.py'), *flags,
                                   '--log', str(log), str(path)], capture_output=True, text=True)

    def verdicts(self, stdout):
        found = {}
        for line in stdout.splitlines():
            if line.startswith('SQ-GROUP '):
                _, verdict, name = line.split(' ')[:3]
                found[name] = verdict
        return found

    def test_each_group_gets_its_verdict_and_the_last_line_names_the_failures(self):
        result = self.judge(GROUPS)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(self.verdicts(result.stdout),
                         {name: verdict for name, (_, _, verdict, *_) in GROUPS.items()})
        failed = [name for name, (_, _, verdict, *_) in GROUPS.items() if verdict == 'disagree']
        unsettled = sum(group[2] == 'unsettled' for group in GROUPS.values())
        self.assertEqual(result.stdout.splitlines()[-1],
                         f'same-question sweep: {len(failed)} of {len(GROUPS)} groups fail, '
                         f'0 on the allow list, {unsettled} unsettled: ' + ', '.join(failed))
        self.assertIn('SQ-GROUP disagree trial.totals (total): #0 total 238; #1 total 238; #2 total 262',
                      result.stdout)
        self.assertIn('#2 usage usage.retired', result.stdout)

    def test_agreeing_groups_pass(self):
        groups = {name: group for name, group in GROUPS.items() if group[2] != 'disagree'}
        unsettled = sum(group[2] == 'unsettled' for group in groups.values())
        result = self.judge(groups)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(result.stdout.splitlines()[-1],
                         f'same-question sweep: 0 of {len(groups)} groups fail, 0 on the allow list, '
                         f'{unsettled} unsettled')

    def test_a_known_disagreement_passes_until_its_ticket_fixes_it(self):
        groups = {name: GROUPS[name] for name in ('trial.totals', 'trial.same-totals')}
        known = {name: {'ticket': '1420', 'why': 'names widen differently'} for name in groups}
        result = self.judge(groups, known=known)
        self.assertEqual(self.verdicts(result.stdout),
                         {'trial.totals': 'known-1420', 'trial.same-totals': 'stale-1420'})
        # A listed group that now agrees fails, so its entry leaves the list when its ticket lands.
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertTrue(result.stdout.splitlines()[-1].endswith('2 on the allow list, 0 unsettled: trial.same-totals'))
        result = self.judge({'trial.totals': GROUPS['trial.totals']}, known={'trial.totals': known['trial.totals']})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_a_listed_group_with_a_way_not_settled_stays_unsettled_not_stale(self):
        # One way hit PubMed's rate limit and the other answered: the group was not asked every way,
        # so it cannot show the disagreement has gone (1411 review: hydrocortisone reported stale).
        groups = {'article.rate-limited': ('total', [RATE_LIMITED, page(4668)], ''),
                  'article.timed-out': ('total', [page(4668), TIMED_OUT, page(4668)], ''),
                  'drug.partial-same-record': GROUPS['drug.partial-same-record']}
        known = {name: {'ticket': '1411', 'why': 'a synonym breaks the term'} for name in groups}
        result = self.judge(groups, known=known)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(self.verdicts(result.stdout), {name: 'unsettled-1411' for name in groups})
        self.assertIn('#0 partial rate-limited; #1 total 4668', result.stdout)
        self.assertEqual(result.stdout.splitlines()[-1],
                         'same-question sweep: 0 of 3 groups fail, 3 on the allow list, 3 unsettled')
        # Release still fails every listed group not accepted for release, unsettled or not.
        result = self.judge(groups, known=known, flags=['--release'])
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(self.verdicts(result.stdout), {name: 'unsettled-1411-unaccepted' for name in groups})
        # Flags go in any order, so SWEEP_FLAGS may set the pace beside --release.
        result = self.judge(groups, known=known, flags=['--pace', '{}', '--release'])
        self.assertEqual(self.verdicts(result.stdout), {name: 'unsettled-1411-unaccepted' for name in groups},
                         result.stderr)

    def test_a_listed_group_whose_offers_now_agree_is_stale(self):
        # An offer is a whole answer, so the entry must leave the list, unless a source failed.
        known = {'disease.offers': {'ticket': '1669', 'why': 'offers a broader disease'}}
        result = self.judge({'disease.offers': GROUPS['disease.offers']}, known=known)
        self.assertEqual(self.verdicts(result.stdout), {'disease.offers': 'stale-1669'})
        failed = ('record', [disease('MONDO:1'), offers('MONDO:1', failed=True)], '')
        result = self.judge({'disease.offers': failed}, known=known)
        self.assertEqual(self.verdicts(result.stdout), {'disease.offers': 'unsettled-1669'})

    def test_release_fails_every_listed_group_not_accepted_for_release(self):
        groups = {name: GROUPS[name] for name in ('trial.totals', 'ae.other-counts')}
        known = {name: {'ticket': '1420', 'why': 'names widen differently'} for name in groups}
        known['ae.other-counts']['release'] = {'accepted_by': 'PM', 'reason': 'a count off by one'}
        result = self.judge(groups, known=known, flags=['--release'])
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(self.verdicts(result.stdout),
                         {'trial.totals': 'known-1420-unaccepted', 'ae.other-counts': 'known-1420'})
        self.assertTrue(result.stdout.splitlines()[-1].endswith(': trial.totals'), result.stdout)
        # Without --release, as nightly runs it, the listed group passes.
        self.assertEqual(self.judge(groups, known=known).returncode, 0)
        known['ae.other-counts']['release'] = {'accepted_by': 'PM'}
        result = self.judge(groups, known=known, flags=['--release'])
        self.assertIn('release needs "accepted_by" and "reason"', result.stderr)

    def test_an_allow_list_entry_needs_its_ticket_and_reason(self):
        groups = {'trial.totals': GROUPS['trial.totals']}
        result = self.judge(groups, known={'trial.totals': {'why': 'no ticket'}})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('needs a sweep group, a ticket number and a why', result.stderr)

    def test_a_way_without_a_reply_fails_its_group(self):
        groups = {'trial.same-totals': GROUPS['trial.same-totals']}
        result = self.judge(groups, ways=[['a'], ['b'], ['c']])
        self.assertEqual(result.returncode, 1)
        self.assertIn('SQ-GROUP disagree trial.same-totals (total): 2 of 3 ways replied', result.stdout)

    def test_the_default_pace_runs_one_article_way_at_a_time(self):
        # Four PubMed ways at once draw NCBI's per-address rate limit (1411 review), so every way
        # that asks an article command, on the command line or over MCP, passes the one NCBI gate.
        sys.path.insert(0, str(ROOT / 'scripts'))
        import same_question_sweep as sweep_script
        gates = sweep_script.lanes(sweep_script.PACE)
        ways = [['search', 'article', '--drug', 'x'], ['get', 'article', '1'], ['article', 'text', '1'],
                {'mcp': {'name': 'article', 'arguments': {'action': 'get', 'get': {'id': '1'}}}},
                {'mcp': {'name': 'biomcp', 'arguments': {'args': ['search', 'article', '-g', 'BRAF']}},
                 'mode': 'single'},
                {'mcp': {'name': 'search', 'arguments': {'query': 'BRAF V600E'}}},
                {'mcp': {'name': 'search', 'arguments': {'query': 'article -g BRAF'}}},
                {'mcp': {'name': 'fetch', 'arguments': {'id': 'article 22663011'}}}]
        self.assertEqual({sweep_script.command_of(way) for way in ways}, {'article'})
        self.assertEqual(sweep_script.command_of({'mcp': {'name': 'search', 'arguments': {'query': 'gene BRAF'}}}),
                         'gene')
        self.assertEqual(sweep_script.command_of({'mcp': {'name': 'adverse_event', 'arguments': {}}}),
                         'adverse-event')
        self.assertEqual(len(gates['article']), 1)
        self.assertNotIn(sweep_script.command_of(['search', 'drug', 'article']), gates)
        with self.assertRaises(SystemExit):
            sweep_script.lanes({'ncbi-eutils': {'commands': ['article'], 'at_once': 0}})

    def test_a_named_catalog_syncs_once_into_the_shared_home_before_the_ways(self):
        # Without a stored GTR catalog every GTR way only offered `sync gtr`, so its groups never
        # settled (1429).
        sys.path.insert(0, str(ROOT / 'scripts'))
        import same_question_sweep as sweep_script
        with tempfile.TemporaryDirectory() as folder:
            binary, calls = Path(folder) / 'biomcp', Path(folder) / 'calls'
            binary.write_text(f'#!/bin/sh\necho "$HOME $*" >> {calls}\n')
            binary.chmod(0o755)
            home = str(Path(folder) / 'home')
            sweep = {'diag.a': {'sync': ['gtr']}, 'diag.b': {'sync': ['gtr']}, 'gene.c': {}}
            lines = sweep_script.sync_catalogs(str(binary), home, sweep)
            self.assertEqual(calls.read_text(), f'{home} sync gtr\n')
            self.assertEqual(len(lines), 1)
            self.assertEqual({key: value for key, value in json.loads(lines[0][8:]).items() if key != 'seconds'},
                             {'sync': 'gtr', 'exit': 0})
            # A failed sync says why, so its unsettled groups are explained.
            failed = {'sources': [{'reason': 'deadline-exceeded', 'notices': [{'message': 'stopped'}]}]}
            binary.write_text(f"#!/bin/sh\necho '{json.dumps(failed)}'\nexit 4\n")
            line = json.loads(sweep_script.sync_catalogs(str(binary), home, sweep)[0][8:])
            self.assertEqual((line['exit'], line['why']), (4, 'deadline-exceeded stopped'))
            path = Path(folder) / 'sweep.json'
            path.write_text(json.dumps({'g': {'agree': 'total', 'sync': 'gtr', 'ways': [['a'], ['b']]}}))
            with self.assertRaises(SystemExit):
                sweep_script.load(str(path), [])

    def test_sweep_file_states_what_each_group_must_agree_on(self):
        sweep = json.loads((ROOT / 'tests/same-question-sweep.json').read_text())
        known = json.loads((ROOT / 'tests/same-question-known.json').read_text())
        for name, group in sweep.items():
            with self.subTest(group=name):
                self.assertIn(group['agree'], ('record', 'total', 'both'))
                self.assertGreaterEqual(len(group['ways']), 2, 'a group compares at least two ways')
                self.assertEqual(len({json.dumps(way) for way in group['ways']}), len(group['ways']),
                                 'repeated way')
        for name, entry in known.items():
            with self.subTest(known=name):
                self.assertIn(name, sweep)
                self.assertTrue(list((ROOT / 'sdlc/tickets').glob(entry['ticket'] + '-*.md')),
                                f'ticket {entry["ticket"]} has no ticket file')


if __name__ == '__main__':
    unittest.main()
