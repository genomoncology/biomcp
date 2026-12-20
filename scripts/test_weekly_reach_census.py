"""The weekly job fails with the source and class when measured reach drops."""
from contextlib import redirect_stdout
import gzip
from io import StringIO
import json
import subprocess
import unittest
from unittest.mock import patch

from reach_census_common import Census, CensusError, Measurement
import reach_census_providers as providers
from weekly_reach_census import (
    CHEMBL, CHEMBL_CLASSES, CLINVAR_ALLELES, CLINVAR_INCLUDED, FLOORS, NCBI, compare,
    mychem, run,
)


NON_HUMAN = "This UniProt accession is non-human. BioMCP covers reviewed human proteins only."


def usage(message):
    return 2, {"status": "usage", "error": {"code": "usage.arguments", "message": message}}


class FakeBinary(Census):
    """Runs the real census transport against canned BioMCP exits and envelopes."""

    def __init__(self, answer):
        super().__init__("biomcp", "/nonexistent-census-home")
        self.answer = answer

    def pace(self):
        pass

    def native(self, url, params, headers=None, payload=None):
        if url == providers.OPEN_TARGETS:
            return {"data": {"search": {"total": 1, "hits": [{"id": "CHEMBL941"}]}}}, {}
        if url.startswith(CHEMBL + "/"):
            endpoint = url.removeprefix(CHEMBL + "/").removesuffix(".json")
            child = {"molecule_chembl_id": "CHEMBL941",
                     "parent_molecule_chembl_id": "CHEMBL942", "mec_id": 1}
            rows = [] if endpoint == "molecule" else [child]
            return {"page_meta": {"total_count": len(rows), "offset": params["offset"]},
                    endpoint + "s": rows}, {}
        if "uniprot" in url:
            rows = [{"primaryAccession": f"{params['query']}-{index}"} for index in range(3)]
            return {"results": rows}, {"x-total-results": "3"}
        rows = [{"variant_id": "X-10-CT-C", "exome": {"ac": 1}, "genome": None}]
        return {"data": {"gene": {"variants": rows}}}, {}

    def read_reply(self, args, *options):
        code, envelope = self.answer(args)
        result = subprocess.CompletedProcess(args, code, json.dumps(envelope).encode(), b"")
        with patch("reach_census_common.subprocess.run", return_value=result):
            return super().read_reply(args, *options)


def protein(reviewed, refusal):
    def answer(args):
        accession = args[-1]
        if accession.startswith(reviewed):
            return 0, {"status": "complete", "result": {"items": [
                {"header": {"protein": {"accession": accession}}}]}}
        return refusal
    return answer


class WeeklyReachCensusTest(unittest.TestCase):
    def test_clinvar_samples_interpreted_haplotypes_and_included_only_records(self):
        def native(url, params, *, raw=False):
            if url == CLINVAR_ALLELES:
                self.assertTrue(raw)
                return gzip.compress(
                    b"##Variation to allele report\n#VariationID\tType\tAlleleID\tInterpreted\n"
                    b"15762\tHaplotype\t15041\tyes\n15762\tHaplotype\t15043\tyes\n"
                    b"32\tHaplotype\t15045\tno\n34\tVariant\t15049\tyes\n"
                ), {}
            self.assertEqual(url, NCBI)
            self.assertEqual(params["term"], '"no classification for the single variant"[revstat]')
            return {"esearchresult": {"count": "1", "idlist": ["242709"]}}, {}

        def answer(args):
            if args[2] == "clinvar:242709":
                self.assertEqual(args[6], "vcv")
                return 0, {"status": "complete", "result": {"assertions": [], "included_only": {
                    "record": "VCV000242709", "included_in": ["VCV000015762.3"]}}}
            self.assertEqual(args[2], "clinvar:15762")
            self.assertEqual(args[6], "scv")
            return 0, {"status": "complete", "result": {"assertions": [{"id": "SCV000053726"}]}}

        census = FakeBinary(answer)
        output = StringIO()
        with (patch.object(census, "native", side_effect=native),
              patch("weekly_reach_census.CLINVAR_TYPES", ()),
              patch("weekly_reach_census.CLINVAR_REVIEWS", (CLINVAR_INCLUDED,)),
              redirect_stdout(output)):
            self.assertEqual(run(census, ["clinvar"], None), 0)
        rows = {row["class"]: (row["reached"], row["sampled"], row["total"])
                for row in map(json.loads, output.getvalue().splitlines())}
        self.assertEqual(rows, {"review status/no classification for the single variant": (1, 1, 1),
                                "variation type/Haplotype (directly interpreted)": (1, 1, 1)})

    def test_orphadata_groups_are_the_same_in_both_file_layouts(self):
        plain = ("<JDBOR><DisorderList><Disorder><OrphaCode>58</OrphaCode>"
                 "<DisorderType><Name>Disease</Name></DisorderType>{}</Disorder></DisorderList></JDBOR>")
        layouts = {
            "before December 2026": (
                "<PrevalenceList><Prevalence/></PrevalenceList>",
                "<AverageAgeOfOnsetList><AverageAgeOfOnset/></AverageAgeOfOnsetList>"),
            "December 2026": (
                "<DisorderPrevalenceAssociationList><DisorderPrevalenceAssociation><Prevalence/>"
                "</DisorderPrevalenceAssociation></DisorderPrevalenceAssociationList>",
                "<DisorderAverageAgeOfOnsetAssociationList><DisorderAverageAgeOfOnsetAssociation>"
                "<AverageAgeOfOnset/></DisorderAverageAgeOfOnsetAssociation>"
                "</DisorderAverageAgeOfOnsetAssociationList>"),
        }

        def answer(args):
            return 0, {"status": "complete", "result": {"items": [
                {"prevalence": [{"id": "1"}], "onset": ["All ages"]}]}}

        for name, lists in layouts.items():
            bodies = [("", plain.format(records)) for records in lists]
            with (self.subTest(name),
                  patch.object(providers, "recorded_bodies", return_value=bodies)):
                self.assertEqual(dict(providers.orphadata(FakeBinary(answer))), {
                    "onset/Disease": Measurement(1, 1, 1),
                    "prevalence/Disease": Measurement(1, 1, 1)})

    def test_trial_intervention_on_a_later_arms_page_is_reached(self):
        """The arms byte budget can leave a trial's interventions on its next page (1515)."""
        trial = "NCT00000001"
        later = ["get", "trial", trial, "arms", "--pool", "synthetic-token"]

        def page(kinds, more):
            arms = [{"data": {"kind": kind}} for kind in kinds]
            data = {"items": arms}
            reply = {"status": "complete", "result": {"items": [{
                "card": {"id": {"id": trial}}, "sections": {"arms": {"state": "data", "data": data}}}]}}
            if more:
                data["continuation"] = {"input": [trial], "section": ["arms"], "offset": len(kinds),
                                        "pool": "synthetic-token"}
                reply["next"] = [{"kind": "page", "args": later}]
            return reply

        asked = []

        def answer(args):
            asked.append(list(args))
            return 0, page(["DIAGNOSTIC_TEST"], False) if list(args) == later else page(["ARM"] * 8, True)

        class Trials(FakeBinary):
            def native(self, url, params, headers=None, payload=None):
                return {"totalCount": 1, "studies": [
                    {"protocolSection": {"identificationModule": {"nctId": trial}}}]}, {}

        with patch.dict(providers.TRIAL_CLASSES, {"InterventionType": ("DIAGNOSTIC_TEST", "DRUG")},
                        clear=True):
            measured = dict(providers.ctgov(Trials(answer)))
        self.assertEqual(measured["InterventionType/DIAGNOSTIC_TEST"], Measurement(1, 1, 1))
        self.assertEqual(measured["InterventionType/DRUG"], Measurement(1, 0, 1))
        self.assertEqual(asked.count(later), 2, "each probe follows the next arms page once")

    def test_raised_floors_reject_a_lost_sampled_record(self):
        floors = json.loads(FLOORS.read_text())
        for source, group, sampled in (
            ("clinvar", "review status/no classification for the single variant", 8),
            ("clinvar", "variation type/Haplotype (directly interpreted)", 8),
            ("fda", "biosimilar-name", 1),
            ("fda", "cell-therapy-label", 1),
            ("fda", "large-pma", 1),
            ("gnomad", "sex-chromosome/other-small-variant/genome-only", 8),
            ("gnomad", "sex-chromosome/other-small-variant/joint", 8),
            ("gwas", "unpublished-studies", 8),
        ):
            label = f"{source}/{group}"
            floor = floors[source][group]
            with self.subTest(label=label):
                self.assertIsNone(compare(label, Measurement(sampled, sampled, sampled), floor))
                self.assertIn(f"reached {sampled - 1}/{sampled}, below floor", compare(
                    label, Measurement(sampled, sampled - 1, sampled), floor) or "")

    def test_same_floor_passes_then_lower_reach_names_the_class(self):
        floors = {"example": {"rare records": [3, 4]}}
        measured = Measurement(total=40, reached=3, sampled=4)

        def provider(_):
            yield "rare records", measured

        output = StringIO()
        with patch.dict("weekly_reach_census.SOURCES", example=provider), redirect_stdout(output):
            self.assertEqual(run(None, ["example"], floors), 0)
            measured = Measurement(total=40, reached=2, sampled=4)
            self.assertEqual(run(None, ["example"], floors), 1)

        self.assertIn("FAIL example/rare records: reached 2/4, below floor 3/4",
                      output.getvalue())

    def test_out_of_scope_protein_refusal_counts_as_unreached(self):
        census = FakeBinary(protein("reviewed:true", usage(NON_HUMAN)))
        measured = dict(providers.uniprot(census))

        self.assertEqual(sorted(measured), ["mouse", "reviewed-human",
                                            "reviewed-human-no-gene", "unreviewed-human"])
        self.assertEqual(measured["reviewed-human"], Measurement(3, 3, 3))
        self.assertEqual(measured["reviewed-human-no-gene"], Measurement(3, 3, 3))
        self.assertEqual(measured["unreviewed-human"], Measurement(3, 0, 3))
        self.assertEqual(measured["mouse"], Measurement(3, 0, 3))

    def test_other_usage_errors_still_reject_census_arguments(self):
        for refusal in (usage("unknown command; use the suggested help command"),
                        (2, {"status": "usage", "error": {"code": "usage.other",
                                                          "message": NON_HUMAN}}),
                        (2, {"status": "complete", "result": {"items": []}})):
            census = FakeBinary(protein("reviewed:true", refusal))
            output = StringIO()
            with (patch.dict("weekly_reach_census.SOURCES", uniprot=providers.uniprot),
                  redirect_stdout(output)):
                self.assertEqual(run(census, ["uniprot"], None), 1)
            self.assertIn("FAIL uniprot: census incomplete (BioMCP rejected census arguments)",
                          output.getvalue())

    def test_failed_source_request_is_an_outage_not_a_miss(self):
        def answer(args):
            return 4, {"status": "failed", "sources": [
                {"source": "car", "state": "failed", "reason": "rejected"}],
                "result": {"population": {"state": "unavailable", "reason": "rejected"}}}

        output = StringIO()
        with (patch.dict("weekly_reach_census.SOURCES", gnomad=providers.gnomad),
              patch("reach_census_common.time.sleep"), redirect_stdout(output)):
            self.assertEqual(run(FakeBinary(answer), ["gnomad"], None), 1)

        self.assertIn("FAIL gnomad: census incomplete (BioMCP could not observe the source: "
                      "exit 4)", output.getvalue())
        self.assertNotIn('"class"', output.getvalue())

    def test_every_source_answered_not_found_is_a_miss_with_either_exit(self):
        sources = [{"source": name, "state": "failed", "reason": "not-found"}
                   for name in ("mychem", "chembl", "unii")]
        for code, status in ((1, "absent"), (4, "failed")):
            with self.subTest(code=code):
                reply = {"status": status, "sources": sources}
                census = FakeBinary(lambda args: (code, reply))
                self.assertEqual(census.reply(("get", "drug", "NELARABINE")), reply)

        sources = [*sources, {"source": "ndc", "state": "failed", "reason": "bad-reply"}]
        census = FakeBinary(lambda args: (4, {"status": "failed", "sources": sources}))
        with patch("reach_census_common.time.sleep"):
            with self.assertRaisesRegex(CensusError, "could not observe the source: exit 4"):
                census.reply(("get", "drug", "NELARABINE"))

    def test_population_miss_names_its_stage(self):
        def answer(args):
            return 1, {"status": "absent", "sources": [{"source": "gnomad", "state": "ok"}],
                       "result": {"population": {"state": "empty", "source": "gnomad"}}}

        output = StringIO()
        with redirect_stdout(output):
            measured = dict(providers.gnomad(FakeBinary(answer)))

        self.assertEqual(measured["sex-chromosome/other-small-variant/exome-only"],
                         Measurement(1, 0, 1))
        self.assertIn('"miss": "X-10-CT-C", "status": "absent", "section": "empty"',
                      output.getvalue())

    def test_partial_indications_miss_with_relevant_failure_is_an_outage(self):
        failure = {"source": "opentargets", "reason": "bad-reply"}
        for result, sources in (
            ({}, [dict(failure, state="failed")]),
            ({"indications": dict(failure, state="unavailable")}, []),
        ):
            reply = {"status": "partial", "result": result, "sources": sources}
            output = StringIO()
            with self.subTest(reply=reply), redirect_stdout(output):
                self.assertEqual(run(FakeBinary(lambda _: (0, reply)), ["opentargets"], None), 1)
                self.assertIn("FAIL opentargets: census incomplete "
                              "(BioMCP could not observe the source: partial section)",
                              output.getvalue())
                self.assertNotIn('"class"', output.getvalue())

    def test_partial_indications_checks_ignore_unrelated_failures(self):
        failed = {"source": "opentargets", "state": "failed", "reason": "bad-reply"}
        unrelated = {"source": "mychem", "state": "failed", "reason": "unavailable"}
        for result, relevant, reached in (
            ({"identity": {"id": "CHEMBL941"}}, failed, 1),
            ({}, dict(failed, reason="not-found"), 0),
            ({}, {"source": "opentargets", "state": "ok"}, 0),
        ):
            reply = {"status": "partial", "result": result, "sources": [relevant, unrelated]}
            with self.subTest(reply=reply), patch("reach_census_common.time.sleep"):
                measured = dict(providers.opentargets(FakeBinary(lambda _: (0, reply))))
                self.assertEqual(measured["antibody"], Measurement(1, reached, 1))

    def test_chembl_section_checks_report_outages_in_place_of_misses(self):
        for identifier, section, label in (
            ("CHEMBL941", "targets", "mechanism"),
            ("CHEMBL941", "indications", "drug_indication"),
            ("CHEMBL942", "targets", "child-only mechanisms"),
        ):
            def answer(args):
                if args[2:4] == (identifier, section):
                    return 0, {"status": "partial", "sources": [
                        {"source": "chembl", "state": "failed", "reason": "bad-reply"}]}
                return 0, {"status": "complete", "result": {args[3]: {"state": "data"}}}

            output = StringIO()
            with self.subTest(label=label), redirect_stdout(output):
                self.assertEqual(run(FakeBinary(answer), ["chembl"], None), 1)
                self.assertIn("FAIL chembl: census incomplete "
                              "(BioMCP could not observe the source: partial section)",
                              output.getvalue())
                self.assertNotIn(f'"class": "{label}"', output.getvalue())

    def test_mychem_reaches_phase_3_drug_by_its_code_name(self):
        molecule = {"molecule_chembl_id": "CHEMBL1738699", "pref_name": "N6022"}

        def answer(args):
            self.assertEqual(args, ("get", "drug", "N6022"))
            return 0, {"status": "complete", "result": {
                "header": {"id": "YVPGZQLRPAGKLA-UHFFFAOYSA-N", "name": "N-6022"},
                "alternate_names": ["N-6022"],
                "code_names": ["N6022"],
            }}

        census = FakeBinary(answer)
        census.native = lambda *_: ({"page_meta": {"total_count": 1},
                                     "molecules": [molecule]}, {})
        with patch.dict(CHEMBL_CLASSES, {"phase-3": {"max_phase": 3}}, clear=True):
            self.assertEqual(dict(mychem(census)), {"phase-3": Measurement(1, 1, 1)})

    def test_name_check_misses_are_outages_only_when_mychem_failed(self):
        molecule = {"molecule_chembl_id": "CHEMBL941", "pref_name": "IMATINIB"}
        unrelated = {"source": "unii", "state": "failed", "reason": "unavailable"}
        for name, reason, reached in (
            ("IMATINIB", "bad-reply", 1),
            ("OTHER", "not-found", 0),
            ("OTHER", "bad-reply", None),
        ):
            reply = {"status": "partial", "result": {"header": {"id": "CHEMBL941", "name": name}},
                     "sources": [{"source": "mychem", "state": "failed", "reason": reason},
                                 unrelated]}
            census = FakeBinary(lambda _: (0, reply))
            census.native = lambda *_: ({"page_meta": {"total_count": 1},
                                         "molecules": [molecule]}, {})
            with self.subTest(name=name, reason=reason), patch("reach_census_common.time.sleep"):
                if reached is None:
                    with self.assertRaisesRegex(CensusError, "partial section"):
                        dict(mychem(census))
                else:
                    for measured in dict(mychem(census)).values():
                        self.assertEqual(measured, Measurement(1, reached, 1))


if __name__ == "__main__":
    unittest.main()
