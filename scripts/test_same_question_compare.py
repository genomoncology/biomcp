"""Unit tests for how the same-question sweep compares replies (scripts/same_question_compare.py)."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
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


if __name__ == '__main__':
    unittest.main()
