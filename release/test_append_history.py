"""Append-merge public-history ledger tests, invoked only by release/append_check.py."""
from collections import Counter
from contextlib import redirect_stdout
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from release import secrets as history_scan
from release.smoke import environment


class ReviewedPublicHistory(unittest.TestCase):
    """Exercise the real append ancestry when its safe scan receipt is supplied."""

    @classmethod
    def setUpClass(cls):
        target = os.environ.get("BIOMCP_APPEND_HISTORY")
        findings = os.environ.get("BIOMCP_APPEND_FINDINGS")
        if not target or not findings:
            raise AssertionError(
                "BIOMCP_APPEND_HISTORY and BIOMCP_APPEND_FINDINGS are required; "
                "run via python3 -m release.append_check"
            )
        cls.target = Path(target).resolve(strict=True)
        cls.observed = json.loads(Path(findings).read_text())
        cls.rows = [json.loads(line) for line in history_scan.HISTORY_IGNORE.read_text().splitlines()]
        cls.cache = Path(__file__).resolve().parents[1] / "target/security-tools"

    @staticmethod
    def identity(row):
        return row["blob"], row["file"], row["line"], row["rule"]

    def reviewed_rows(self):
        observed = Counter(map(self.identity, self.observed))
        self.assertEqual(len(self.observed), 50, "actual public scan receipt changed")
        self.assertEqual(set(observed.values()), {1}, "one row must not cover several findings")
        selected = [row for row in self.rows if self.identity(row) in observed]
        self.assertEqual(Counter(map(self.identity, selected)), observed,
                         "each actual finding requires exactly one reviewed binding")
        return selected

    def test_each_row_matches_one_actual_finding(self):
        self.reviewed_rows()

    def test_production_history_scan_passes(self):
        with tempfile.TemporaryDirectory() as directory:
            env = {**environment(Path(directory)), "PATH": os.environ["PATH"]}
            result = subprocess.run(
                [sys.executable, history_scan.__file__, "history", str(self.target),
                 "--cache", str(self.cache)], env=env, capture_output=True, text=True)
        print(result.stdout, end="")
        self.assertEqual(result.returncode, 0, "production public history scan failed")

    def test_removing_any_reviewed_row_fails_the_production_scanner(self):
        # The full scan above owns ancestry coverage. Each negative scan selects
        # only that immutable historical blob, without changing scanner policy.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            env = {**environment(root), "PATH": os.defpath, "GIT_CONFIG_NOSYSTEM": "1"}
            ledger = root / "secrets.ignore.jsonl"
            for row in self.reviewed_rows():
                with self.subTest(file=row["file"], blob=row["blob"], line=row["line"]):
                    blob = history_scan.git(self.target, env, "rev-parse",
                                            row["commit"] + ":" + row["file"]).decode().strip()
                    self.assertEqual(blob, row["blob"], "reviewed source blob changed")
                    payload = history_scan.git(self.target, env, "show",
                                               row["commit"] + ":" + row["file"])
                    ledger.write_text("".join(json.dumps(item) + "\n"
                                              for item in self.rows if item != row))
                    output = io.StringIO()
                    with (patch.object(history_scan, "HISTORY_IGNORE", ledger),
                          patch.object(history_scan, "inputs",
                                       return_value=iter([(row["file"], payload)])),
                          redirect_stdout(output)):
                        status = history_scan.scan("history", self.target, self.cache)
                    self.assertEqual(status, 1, "removing a reviewed row must reject its finding")
                    reported = [json.loads(line) for line in output.getvalue().splitlines()
                                if line.startswith("{")]
                    findings = [item for item in reported if item.get("level") != "info"]
                    self.assertEqual(findings, [{"file": row["file"], "rule": row["rule"]}],
                                     "omission must expose exactly its one actual finding")
        print("Reviewed public history row omissions rejected: 50")


class ReviewedSiblingHistory(unittest.TestCase):
    """Check exact public sibling rows against their real immutable blobs."""

    def test_each_reviewed_sibling_row_is_exact_and_required(self):
        target = os.environ.get("BIOMCP_APPEND_HISTORY")
        if not target:
            self.fail("BIOMCP_APPEND_HISTORY is required; run via python3 -m release.append_check")
        target = Path(target)
        path = "src/entities/variant/resolution/coding_oracles/aliases.json"
        sources = [
            ("6c9c2d5995f9b2f2b83fa2625f6f540ae8799e2d", "5b4821ad23375d8096e596c42026e134045ae9bf"),
            ("6d517ab2047dad49695adbe918596d856295c562", "8ce1e9a200985491fa3e6d30aa982bd3d717bff9"),
        ]
        rows = [json.loads(line) for line in history_scan.HISTORY_IGNORE.read_text().splitlines()]
        selected = [row for row in rows if row["file"] == path]
        self.assertEqual(Counter((row["commit"], row["blob"], row["line"], row["rule"]) for row in selected),
                         Counter((sources[0][0], sources[0][1], line, "generic-api-key")
                                 for line in (2306, 2361, 2421)),
                         "the safe two-blob scan receipt requires exactly three reviewed rows")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            env = {**environment(root), "PATH": os.defpath, "GIT_CONFIG_NOSYSTEM": "1"}
            payloads = []
            for commit, blob in sources:
                self.assertEqual(history_scan.git(target, env, "rev-parse", commit + ":" + path).decode().strip(), blob)
                payloads.append((path, history_scan.git(target, env, "cat-file", "blob", blob)))
            ledger = root / "secrets.ignore.jsonl"
            original = history_scan.findings

            def screen(records):
                ledger.write_text("".join(json.dumps(row) + "\n" for row in records))
                observed = []

                def collect(report, mapping, staging):
                    for finding, staged, coordinates in original(report, mapping, staging):
                        observed.append({key: finding[key] for key in ("blob", "file", "line", "rule")})
                        yield finding, staged, coordinates

                with (patch.object(history_scan, "HISTORY_IGNORE", ledger),
                      patch.object(history_scan, "inputs", return_value=iter(payloads)),
                      patch.object(history_scan, "findings", side_effect=collect),
                      redirect_stdout(io.StringIO())):
                    status = history_scan.scan("history", target, Path("target/security-tools"))
                return status, observed

            self.assertEqual(screen(rows), (0, []), "production screening must accept both reviewed sibling blobs")
            for row in selected:
                with self.subTest(blob=row["blob"], line=row["line"]):
                    expected = {key: row[key] for key in ("blob", "file", "line", "rule")}
                    self.assertEqual(screen([item for item in rows if item != row]), (1, [expected]),
                                     "omitting one row must expose exactly its own finding")
        print("Reviewed public sibling row omissions rejected: 3")


if __name__ == "__main__":
    unittest.main()
