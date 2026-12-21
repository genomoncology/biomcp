"""Check CIViC replay reach and pinned or live release eligibility."""
import argparse
from collections import Counter
import csv
from email.utils import parsedate_to_datetime
import gzip
import io
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from release.test_wait import machine_wait

NIGHTLY = "https://civicdb.org/downloads/nightly/nightly-"
PINNED = ROOT / "tests/fixtures/civic-reach"
KINDS = ("gene_with_caid", "gene_without_caid", "factor", "fusion", "region")
ROUTES = ("variant", "drug", "profile", "any")
BUCKETS = ("all", "with_therapy", "without_therapy") + tuple(
    name for kind in KINDS for name in (kind, f"{kind}/with_therapy", f"{kind}/without_therapy")
)

VARIANT_IDS = "/result/candidates/0/sections/civic/data/profiles/0/statements/*/record/id"
DRUG_IDS = "/result/civic/data/evidence/records/*/claim/record/id"
# Each case pins its evidence IDs from retained CIViC replies. Keep class names here,
# and keep the ID lists in the ordinary cases so both checks use the same cohort.
PROBES = {
    "variant/native-civic": (
        (0, "variant/gene_with_caid", VARIANT_IDS),
    ),
    "drug/civic-evidence-public": (
        (0, "drug/accepted_level_a", DRUG_IDS),
    ),
    "reach/civic/profiles": (
        (0, "profile/factor", VARIANT_IDS),
        (1, "profile/factor", VARIANT_IDS),
        (2, "profile/region_submitted", VARIANT_IDS),
        (3, "profile/fusion", VARIANT_IDS),
        (5, "profile/gene_without_caid", VARIANT_IDS),
        (7, "profile/gene_without_caid", VARIANT_IDS),
        (8, "profile/factor_submitted", VARIANT_IDS),
        (9, "profile/factor", VARIANT_IDS),
        (10, "drug/factor", DRUG_IDS),
    ),
}


def nightly(name):
    with urlopen(f"{NIGHTLY}{name}Summaries.tsv", timeout=30) as response:
        date = parsedate_to_datetime(response.headers["Last-Modified"]).date().isoformat()
        with io.TextIOWrapper(response, encoding="utf-8") as text:
            rows = list(csv.DictReader(text, delimiter="\t"))
    if not rows:
        raise ValueError(f"empty CIViC {name} export")
    return date, rows


def pinned(name, release):
    with gzip.open(release / f"{name}.tsv.gz", "rt", encoding="utf-8", newline="") as text:
        return release.name, list(csv.DictReader(text, delimiter="\t"))


def index(rows, key):
    result = {int(row[key]): row for row in rows}
    if len(result) != len(rows):
        raise ValueError(f"duplicate {key}")
    return result


def pointer_values(root, pointer):
    nodes = [root]
    for part in pointer[1:].split("/"):
        values = []
        for node in nodes:
            if part == "*" and isinstance(node, list):
                values.extend(node)
            elif isinstance(node, list) and part.isdecimal() and int(part) < len(node):
                values.append(node[int(part)])
            elif isinstance(node, dict) and part in node:
                values.append(node[part])
        nodes = values
    return nodes


def evidence_ids(values):
    return {value for value in values if re.fullmatch(r"EID[0-9]+", value)}


def replay(binary, env, path, args):
    result = subprocess.run(
        [binary, "--format", "json", "--replay", str(path),
         "--case-cache", str(Path(env["HOME"]) / "case-cache"), *args],
        env=env, capture_output=True, check=False, timeout=machine_wait(30),
    )
    try:
        return json.loads(result.stdout), result.returncode
    except ValueError as error:
        raise ValueError(f"{args}: expected BioMCP JSON (exit {result.returncode})") from error


def observe_case(binary, env, name, probes, counts):
    case = json.loads((ROOT / "tests/cases" / f"{name}.yaml").read_text())
    path = ROOT / "tests/replies" / case["replay"]
    reply = {}
    failures = []
    for index, group, pointer in probes:
        step = case["steps"][index]
        expected = evidence_ids(step["expect"][pointer])
        if not expected:
            raise ValueError(f"{name} step {index + 1}: empty observed-reach cohort")
        args = step.get("run")
        if args is None:
            args = next(
                (action["args"] for action in reply.get("next", []) if action["kind"] == step["follow"]),
                None,
            )
        reply, exit_code = replay(binary, env, path, args) if args else ({}, -1)
        observed = evidence_ids(pointer_values(reply, pointer))
        tally = counts.setdefault(group, {"expected": set(), "returned": set()})
        tally["expected"].update(expected)
        tally["returned"].update(expected & observed)
        missing = sorted(expected - observed)
        unexpected = sorted(observed - expected)
        if missing or unexpected or exit_code != step.get("exit", 0):
            failures.append(
                f"{name} step {index + 1} ({group}): missing {missing}; "
                f"unexpected {unexpected}; exit {exit_code}"
            )
    return failures


def observe_reach(binary):
    counts = {}
    failures = []
    for name, probes in PROBES.items():
        with tempfile.TemporaryDirectory() as root:
            env = {"HOME": root, **{
                f"XDG_{kind}_HOME": str(Path(root) / kind.lower())
                for kind in ("CONFIG", "CACHE", "DATA", "STATE")
            }}
            failures.extend(observe_case(binary, env, name, probes, counts))
    measurements = {
        group: {kind: len(ids) for kind, ids in items.items()}
        for group, items in counts.items()
    }
    for route in ROUTES:
        groups = [
            items for group, items in counts.items()
            if route == "any" or group.startswith(f"{route}/")
        ]
        measurements[route] = {
            kind: len(set().union(*(items[kind] for items in groups)))
            for kind in ("expected", "returned")
        }
    return measurements, failures


def profile_class(members):
    kinds = set()
    allele = False
    for member in members:
        kind = member["feature_type"].lower()
        caid = re.fullmatch(r"CA[0-9]+", member["allele_registry_id"]) is not None
        if kind == "gene":
            kind = "gene_with_caid" if caid else "gene_without_caid"
        if kind not in KINDS:
            raise ValueError(f"unknown CIViC feature type {kind!r}")
        kinds.add(kind)
        allele |= caid
    return kinds, allele


def eligibility(load):
    releases = [load(name) for name in ("ClinicalEvidence", "MolecularProfile", "Variant")]
    dates = {date for date, _ in releases}
    if len(dates) != 1:
        raise ValueError(f"CIViC exports have different dates {sorted(dates)}")
    evidence = index(releases[0][1], "evidence_id")
    profiles = index(releases[1][1], "molecular_profile_id")
    variants = index(releases[2][1], "variant_id")
    counts = {bucket: Counter(total=0, **dict.fromkeys(ROUTES, 0)) for bucket in BUCKETS}
    for row in evidence.values():
        if row["evidence_status"] != "accepted":
            continue
        profile = profiles[int(row["molecular_profile_id"])]
        members = [variants[int(variant)] for variant in profile["variant_ids"].split(",")]
        kinds, allele = profile_class(members)
        therapy = bool(row["therapies"].strip())
        grouping = "with_therapy" if therapy else "without_therapy"
        eligible = (allele, therapy, True)
        for bucket in {"all", grouping, *kinds, *(f"{kind}/{grouping}" for kind in kinds)}:
            counts[bucket]["total"] += 1
            counts[bucket].update(route for route, ok in zip(ROUTES, (*eligible, any(eligible))) if ok)
    if not counts["all"]["total"]:
        raise ValueError("CIViC export contains no accepted evidence")
    return {"release_date": dates.pop(), "buckets": counts}


def regressions(current, floor, *, pinned):
    for bucket in BUCKETS:
        measured = current["buckets"][bucket]
        minimum = floor["buckets"][bucket]
        for route in ROUTES:
            count, target = measured[route], minimum[route]
            total, baseline_total = measured["total"], minimum["total"]
            if pinned:
                if count < target or count * baseline_total < target * total:
                    yield f"pinned eligibility {bucket}/{route}: {count}/{total} below {target}/{baseline_total}"
            elif count < target:
                yield f"nightly eligibility {bucket}/{route}: {count} below reachable count {target}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--biomcp", type=Path, required=True)
    parser.add_argument("--report-only", action="store_true", help="measure without applying a floor")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--replay-only", action="store_true", help="check only the observed cohort offline")
    mode.add_argument("--pinned", action="store_true", help="check the recorded release offline")
    args = parser.parse_args()
    observed, failures = observe_reach(args.biomcp.resolve())
    result = {"observed_reach": observed}
    if not args.replay_only and (not failures or args.report_only):
        floor = json.loads(Path(__file__).with_name("civic_reach_floor.json").read_text())
        if args.pinned:
            folder = PINNED / floor["release_date"]
            current = eligibility(lambda name: pinned(name, folder))
            result["pinned_eligibility"] = current
        else:
            current = eligibility(nightly)
            result["nightly_eligibility"] = current
        failures.extend(regressions(current, floor, pinned=args.pinned))
    print(json.dumps(result, separators=(",", ":")))
    if failures and not args.report_only:
        parser.exit(1, "\n".join(failures) + "\n")


if __name__ == "__main__":
    main()
