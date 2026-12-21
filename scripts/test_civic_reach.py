"""Keep CIViC release eligibility floors stable as the live release grows."""
import copy
import unittest

from civic_reach import BUCKETS, ROUTES, regressions


class EligibilityFloor(unittest.TestCase):
    def setUp(self):
        self.floor = {
            "buckets": {
                bucket: {"total": 0, **dict.fromkeys(ROUTES, 0)} for bucket in BUCKETS
            }
        }
        self.floor["buckets"]["all"] = {
            "total": 10, "variant": 10, "drug": 6, "profile": 10, "any": 10,
        }
        self.release = copy.deepcopy(self.floor)

    def test_growth_without_therapy_passes_live_but_reduces_pinned_share(self):
        self.release["buckets"]["all"].update(total=11, variant=11, profile=11, any=11)
        self.assertEqual(list(regressions(self.release, self.floor, pinned=False)), [])
        self.assertEqual(
            list(regressions(self.release, self.floor, pinned=True)),
            ["pinned eligibility all/drug: 6/11 below 6/10"],
        )

    def test_live_fails_when_reachable_count_drops_even_if_share_rises(self):
        self.release["buckets"]["all"].update(total=8, variant=8, drug=5, profile=8, any=8)
        self.assertIn(
            "nightly eligibility all/drug: 5 below reachable count 6",
            list(regressions(self.release, self.floor, pinned=False)),
        )


if __name__ == "__main__":
    unittest.main()
