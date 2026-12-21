"""Check the local append merge in the release session, before its tag is pushed.

Run from the checkout of the local merge, with public main first and the candidate second:

    python3 -m release.append_check --qualified MAIN_REVISION --findings RECEIPT

It refuses unless the merge's files equal its second parent and that parent is the qualified
commit, then scans the complete merged history (`make secrets-full`) and runs the reviewed
public-history ledger tests against it. Every ledger test must run: a skip fails the check.
"""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

from release.workflow import tagged_merge

LEDGER_TESTS = ("release.test_append_history.ReviewedPublicHistory",
                "release.test_append_history.ReviewedSiblingHistory")


def ledger(root, findings, suite=None):
    """Run the ledger tests on the merged history; refuse any failure, error or skip."""
    with patch.dict(os.environ, {"BIOMCP_APPEND_HISTORY": str(root), "BIOMCP_APPEND_FINDINGS": str(findings)}):
        tests = suite if suite is not None else unittest.defaultTestLoader.loadTestsFromNames(LEDGER_TESTS)
        result = unittest.TextTestRunner(verbosity=2).run(tests)
    if not result.wasSuccessful() or result.skipped or not result.testsRun:
        raise ValueError(f"every append-history ledger test must run and pass: {result.testsRun} ran, "
                         f"{len(result.failures) + len(result.errors)} failed, {len(result.skipped)} skipped")
    return result.testsRun


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--qualified", required=True, help="the full qualified commit recorded for this release")
    parser.add_argument("--findings", type=Path, required=True,
                        help="the safe scan receipt of the public history's findings")
    args = parser.parse_args()
    root = Path.cwd()
    findings = args.findings.resolve(strict=True)
    candidate = tagged_merge(root, args.qualified)
    subprocess.run(["make", "secrets-full"], cwd=root, check=True)
    ran = ledger(root, findings)
    print(f"Append merge checked: files equal qualified {candidate}, merged history scanned, "
          f"{ran} ledger tests ran with none skipped")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
